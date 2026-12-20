//! Synthetic offers and the common scorer's block selection.
#[path = "panel_draw/random.rs"]
mod random;
#[path = "../support/sha512.rs"]
mod sha512;
use random::Random;

pub(super) type Minutes = Vec<(u32, u32)>;
const DAY: u32 = 1440;
const END: u32 = 20 * DAY;
pub(super) const BLOCK: u32 = 120;
pub(super) const FAMILIES: [(&str, f64); 5] = [
    ("steady", 1.),
    ("bursty", 2.),
    ("shifting", 1.),
    ("heavy-tailed", 0.5),
    ("daily", 2.),
];

fn add(counts: &mut Minutes, minute: u32) {
    if let Some((last, count)) = counts.last_mut()
        && *last == minute
    {
        *count += 1;
    } else {
        counts.push((minute, 1));
    }
}
fn spread(r: &mut Random, lo: f64, hi: f64) -> f64 {
    lo * (hi / lo).powf(r.random())
}
fn steady(r: &mut Random, counts: &mut Minutes, mut at: f64, end: f64, gap: f64) {
    // Keep the reference expovariate's division by rate, not a multiplication by mean.
    let rate = 1. / gap;
    loop {
        at -= (1. - r.random()).ln() / rate;
        if at >= end {
            break;
        }
        add(counts, at as u32);
    }
}
fn spells(r: &mut Random, counts: &mut Minutes, scale: f64) {
    let busy = spread(r, 8., 64.);
    let gap = spread(r, 1., 8.);
    let quiet = scale * spread(r, 16., 512.);
    let length =
        |rng: &mut Random, mean: f64| 1 + ((1. - rng.random()).ln() / (1. - 1. / mean).ln()) as u32;
    let mut at = 0;
    while at < END {
        let stop = at + length(r, busy);
        steady(r, counts, at.into(), stop.min(END).into(), gap);
        at = stop + length(r, quiet);
    }
}

pub(super) fn generated(family: &str, scale: f64, seed: u32) -> Minutes {
    let mut r = Random::label(&format!("{family} {seed}"));
    let mut counts = Vec::new();
    match family {
        "steady" => {
            let gap = scale * spread(&mut r, 2., 240.);
            steady(&mut r, &mut counts, 0., END.into(), gap);
        }
        "bursty" => spells(&mut r, &mut counts, scale),
        "shifting" => {
            let mut cuts: [f64; 3] = std::array::from_fn(|_| f64::from(END) * r.random());
            cuts.sort_unstable_by(f64::total_cmp);
            let mut at = 0.;
            for end in cuts.into_iter().chain([END.into()]) {
                let gap = scale * spread(&mut r, 2., 240.);
                steady(&mut r, &mut counts, at, end, gap);
                at = end;
            }
        }
        "heavy-tailed" => {
            let shape = spread(&mut r, 1.1, 1.9);
            let least = scale * spread(&mut r, 1., 8.);
            let mut at = 0;
            loop {
                at += ((least / (1. - r.random()).powf(1. / shape)).ceil() as u32).min(2 * DAY);
                if at >= END {
                    break;
                }
                add(&mut counts, at);
            }
        }
        "daily" => {
            let window = 60. * spread(&mut r, 6., 14.);
            let opens = r.below(DAY);
            spells(&mut r, &mut counts, scale);
            counts.retain(|&(t, _)| f64::from((t + DAY - opens) % DAY) < window);
        }
        "regular" | "jittered" => {
            let period = spread(&mut r, 2., 240.).round_ties_even() as u32;
            let mut at = r.below(period);
            while at < END {
                counts.push((at, 1));
                at += if family == "jittered" {
                    period - 1 + r.below(3)
                } else {
                    period
                };
            }
        }
        _ => panic!("unknown hold family: {family}"),
    }
    counts
}

pub(super) fn gap_shuffler() -> impl FnMut(&mut [u32]) {
    let mut r = Random::label("the same gaps in another order");
    move |gaps| {
        for i in (1..gaps.len()).rev() {
            gaps.swap(i, r.below(i as u32 + 1) as usize);
        }
    }
}

/// Nonempty complete two-hour blocks after the initial four hours, aligned to the
/// first offer. Each item is (absolute start, skipped quiet minutes, occupied bins).
pub(super) fn scored(row: &[(u32, u32)]) -> impl Iterator<Item = (u32, u32, &[(u32, u32)])> {
    let first = u64::from(row.first().map_or(0, |p| p.0)) + u64::from(2 * BLOCK);
    let end = u64::from(row.last().map_or(0, |p| p.0)) + 1;
    let mut rest = &row[row.partition_point(|p| u64::from(p.0) < first)..];
    let mut prev = None;
    std::iter::from_fn(move || {
        let t = u64::from(rest.first()?.0);
        let start = t - (t - first) % u64::from(BLOCK);
        let stop = start + u64::from(BLOCK);
        if stop > end {
            return None;
        }
        let n = rest.partition_point(|p| u64::from(p.0) < stop);
        let (bins, tail) = rest.split_at(n);
        rest = tail;
        let skip = prev.map_or(0, |last| (start - last) as u32);
        prev = Some(stop);
        Some((start as u32, skip, bins))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scored_blocks_skip_empty_and_partial_blocks() {
        let row = [(3, 1), (242, 4), (243, 3), (605, 2), (722, 1), (725, 5)];
        let blocks: Vec<_> = scored(&row).collect();
        assert_eq!(blocks, [(243, 0, &row[2..3]), (603, 240, &row[3..5])]);
        assert_eq!(scored(&[]).next(), None);
        assert_eq!(scored(&[(7, 3)]).next(), None);
    }
}

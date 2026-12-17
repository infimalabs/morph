//! All carried setting families on eleven streams with an externally requested service range.

use crate::plant::Size;
use crate::shop::Crew;
use crate::week::{DAY, Stream};

// Base bill and workers moved. Keeping prices outside the plant lets every
// price score exactly the same trajectory without repeating its simulation.
pub(crate) type Day = [u64; 2];

// A common inherited reserve lets even the thinnest stream retain real work
// after a whole week at capacity. It is an explicit stress case, not evidence
// that so much work was waiting at the beginning of the recorded week.
fn stock(minutes: usize) -> u64 {
    1 + 10 * minutes as u64
}

pub(crate) fn print_stock(minutes: usize) {
    println!(
        "Supplied starting stock: {} queued jobs per stream, not observed arrivals.",
        stock(minutes)
    );
}

pub(crate) fn simulate(jobs: &[u64], grants: &[(u64, u64)], warm: u64, rule: Size) -> Vec<Day> {
    let Size::Follow(rule) = rule else {
        unreachable!()
    };
    let buffer = stock(jobs.len());
    let (mut q, mut held) = (buffer, 8);
    let mut crew = Crew::default();
    crew.hold(held, 0, 0);
    let mut days = vec![[0, 0]; jobs.len().div_ceil(DAY)];
    let mut departed = 0;
    for (t, &jobs) in jobs.iter().enumerate() {
        let (lo, hi) = grants[t / 60];
        let next = rule.size(held, lo).unwrap().min(hi);
        let ready = crew.hold(next, t as u64, t as u64 + warm);
        let accepted = jobs.min(buffer - q);
        let refused = jobs - accepted;
        q += accepted;
        let served = ready.min(q);
        q -= served;
        let d = &mut days[t / DAY];
        d[0] += next + q + 60 * refused;
        d[1] += next.abs_diff(held);
        departed += served + refused;
        held = next;
    }
    assert!(q > 0);
    assert_eq!(buffer + jobs.iter().sum::<u64>(), q + departed);
    days
}

pub(crate) fn grants(jobs: &[u64]) -> Vec<(u64, u64)> {
    std::iter::once((6, 8))
        .chain(jobs.chunks_exact(60).map(|hour| {
            if hour.iter().sum::<u64>() >= 900 {
                (9, 10)
            } else {
                (6, 8)
            }
        }))
        .collect()
}

pub(crate) fn print(
    streams: &[Stream],
    settings_per_horizon: usize,
    size: impl Fn(usize) -> Size,
    prices: &[u64],
    finite: impl Fn(&Stream, u64) -> Vec<Vec<Day>>,
) {
    // The parent broadcasts the whole stream's range to every child, not a
    // different target selected with future knowledge on each thin stream.
    let grants = grants(&streams[0].jobs);
    print_stock(streams[0].jobs.len());
    println!(
        "All {} streams and four warm-ups. Score yesterday's best held setting on today's row against the cheapest held setting today. This scores choices on independently carried paths, not a trajectory that switches settings. In the open host all five horizons agree because the host request replaces ceil(queue/horizon).",
        streams.len()
    );
    let mut totals = vec![[(0_u64, 0_u64, 0_usize, 0_usize, 0_u64); 2]; prices.len()];
    for stream in streams {
        for warm in [0, 1, 3, 10] {
            // A slack wider than the largest open interval is indistinguishable
            // from its width. Still exercise all growth/release alternatives.
            let mut runs = Vec::new();
            for k in 0..settings_per_horizon {
                let Size::Follow(rule) = size(k) else {
                    unreachable!()
                };
                if rule.slack > 2 {
                    continue;
                }
                runs.push(simulate(&stream.jobs, &grants, warm, Size::Follow(rule)));
            }
            let old = finite(stream, warm);
            for (&price, records) in prices.iter().zip(&mut totals) {
                let cost = |[base, moved]: Day| base + price * moved;
                for (table, record) in [old.as_slice(), runs.as_slice()].into_iter().zip(records) {
                    let best = |d: usize| {
                        table
                            .iter()
                            .enumerate()
                            .min_by_key(|(_, r)| cost(r[d]))
                            .unwrap()
                            .0
                    };
                    let mut yesterday = best(0);
                    for (d, _) in table[0].iter().enumerate().skip(1) {
                        let today = best(d);
                        let held = cost(table[yesterday][d]);
                        let least = cost(table[today][d]);
                        yesterday = today;
                        record.0 += held;
                        record.1 += least;
                        record.2 += usize::from(held == least);
                        record.3 += 1;
                        record.4 = record.4.max(held - least);
                    }
                }
            }
        }
    }
    for (&price, pair) in prices.iter().zip(totals) {
        for (name, (held, least, tied, cases, worst)) in ["finite", "open"].into_iter().zip(pair) {
            println!(
                "{name} move price {price}: yesterday {held}, least held {least}, exact in {tied}/{cases}; largest daily excess {worst}"
            );
        }
    }
}

//! Phase-only openings against the receiver's admissible old charts.
use super::{Details, Four, check, predict};

pub(super) const MASS: Four = [28, 20, 10, 6];
pub(super) const PERIOD: u8 = 32;
pub(super) const WITNESS: [Four; 2] = [[-1, 0, 0, 0], [6, 5, 2, 2]];
const LOW: u8 = PERIOD / 2;
const LABELS: usize = 13;
const MIN_OFFSET: i64 = -3;
const BALANCED: [[usize; 3]; 3] = check::OTHERS[3];

pub(super) fn offset(total: i64) -> i64 {
    7 * predict(total, 3, 4) - 12 * predict(total, 7, 16)
}

fn offset_label(phase: u8) -> u8 {
    (offset(i64::from(phase)) - MIN_OFFSET) as u8
}

type Groups = [u32; LABELS];

fn groups() -> Groups {
    let mut groups = [0; LABELS];
    for phase in 0..PERIOD {
        groups[usize::from(offset_label(phase))] |= 1 << phase;
    }
    groups
}

// Common charts: incompatible roots separate; each bucket has distinct suffix responses.
fn first_labels(groups: &Groups, suffixes: u32) -> u32 {
    groups
        .iter()
        .map(|g| g.count_ones().div_ceil(suffixes))
        .sum()
}

#[derive(Clone, Copy, Debug)]
enum Scheme {
    Offset,
    LowResidue,
    Upfront,
}

impl Scheme {
    fn widths(self) -> (u8, u8) {
        match self {
            Self::Offset => (4, 2),
            Self::LowResidue => (4, 1),
            Self::Upfront => (5, 0),
        }
    }

    fn encode(self, total: i64, groups: &Groups) -> (First, Option<u8>) {
        let phase = total.rem_euclid(i64::from(PERIOD)) as u8;
        let (label, held) = match self {
            Self::Offset => {
                let label = offset_label(phase);
                let rank = (groups[usize::from(label)] & ((1 << phase) - 1)).count_ones();
                (label, Some(rank as u8))
            }
            Self::LowResidue => (phase % LOW, Some(phase / LOW)),
            Self::Upfront => (phase, None),
        };
        (
            First {
                scheme: self,
                label,
            },
            held,
        )
    }

    fn bill(self, attempted: bool) -> (u8, u8) {
        let (first, extra) = self.widths();
        let extra = if attempted { extra } else { 0 };
        (first + extra, first.div_ceil(8) + extra.div_ceil(8))
    }
}

#[derive(Clone, Copy)]
struct First {
    scheme: Scheme,
    label: u8,
}

#[derive(Debug, PartialEq, Eq)]
enum Unanswered {
    NoReply,
    Late,
}

impl First {
    fn root(self, [v, u, _]: Details) -> i64 {
        let h = match self.scheme {
            Scheme::Offset => i64::from(self.label) + MIN_OFFSET,
            _ => offset(i64::from(self.label)),
        };
        v + (7 * u + h).div_euclid(12)
    }

    fn inner(
        self,
        old: Details,
        reply: Option<(u8, u64)>,
        deadline: u64,
        groups: &Groups,
    ) -> Result<i64, Unanswered> {
        let suffix = || match reply {
            None => Err(Unanswered::NoReply),
            Some((_, t)) if t > deadline => Err(Unanswered::Late),
            Some((value, _)) => Ok(value),
        };
        let phase = match self.scheme {
            Scheme::Upfront => self.label,
            Scheme::Offset => {
                let mut group = groups[usize::from(self.label)];
                for _ in 0..suffix()? {
                    group &= group - 1;
                }
                group.trailing_zeros() as u8
            }
            Scheme::LowResidue => self.label + LOW * suffix()?,
        };
        Ok(-(-contrast(i64::from(phase), old)).div_euclid(3))
    }
}

// A period adds 10 to B and 5 to C. Keep the exact numerator for voltage.
pub(super) fn contrast(phase: i64, [v, u, w]: Details) -> i64 {
    let ab = predict(phase, 3, 4) + u;
    let b = ab - predict(ab, 7, 12) - v;
    let c = predict(phase - ab, 5, 8) + w;
    b - 2 * c
}

const TOTALS: [i64; 5] = [24, 26, 35, 53, 57];

#[derive(Clone, Copy)]
struct Band {
    lo: i64,
    hi: i64,
    root: i64,
    exact: i64, // subtract 2w at chart w
}

fn bounded(s: i64) -> Band {
    let u = 6;
    let cd = s - predict(s, 3, 4) - u;
    let base = predict(cd, 5, 8);
    Band {
        lo: (cd - 2).max(0) - base,
        hi: cd.min(7) - base,
        root: (7 * u + offset(s)).div_euclid(12),
        exact: contrast(s, [0, u, 0]),
    }
}

// The prefix holds the latest component per suffix color. Merge a live
// equal response, otherwise reuse an expired color or start a new one.
fn suffixes(bands: &mut [Band]) -> Option<usize> {
    bands.sort_unstable_by_key(|b| b.lo);
    let mut used = 0;
    for i in 0..bands.len() {
        let band = bands[i];
        let colors = &mut bands[..used];
        if colors
            .iter()
            .any(|c| c.hi >= band.lo && c.root != band.root)
        {
            return None;
        }
        if let Some(c) = colors
            .iter_mut()
            .find(|c| c.hi >= band.lo && c.exact == band.exact)
        {
            c.hi = c.hi.max(band.hi);
        } else if let Some(c) = colors.iter_mut().find(|c| c.hi < band.lo) {
            *c = band;
        } else {
            bands[used] = band;
            used += 1;
        }
    }
    Some(used)
}

fn bounded_layout() -> [usize; 3] {
    let [a, b, c, d, e] = TOTALS.map(bounded);
    [&mut [a, e][..], &mut [b, c][..], &mut [d][..]].map(|group| suffixes(group).unwrap())
}

const SCHEMES: [Scheme; 3] = [Scheme::Offset, Scheme::LowResidue, Scheme::Upfront];

pub(super) fn report() {
    let groups = groups();
    let small = groups.iter().filter(|g| g.count_ones() == 2).count();
    let large = groups.iter().filter(|g| g.count_ones() == 4).count();
    let split = first_labels(&groups, 2);
    println!(
        "{small} size-two groups and {large} size-four groups: {LABELS}..{} first labels still need two later bits; {split} labels need one.",
        split - 1
    );
    for scheme in SCHEMES {
        let (first, extra) = scheme.widths();
        let (_, start_bytes) = scheme.bill(false);
        let (both, end_bytes) = scheme.bill(true);
        println!(
            "{scheme:?}: {first}+{extra} packed bits ({both} for both), {start_bytes} initial/{end_bytes} completed separately aligned bytes"
        );
        for sums in WITNESS {
            let total = sums.iter().sum();
            let old = check::encode(MASS, sums, BALANCED);
            let (packet, held) = scheme.encode(total, &groups);
            let root = packet.root(old);
            let read = |time| packet.inner(old, held.map(|s| (s, time)), 1, &groups);
            let timely = read(1);
            let missing = packet.inner(old, None, 1, &groups);
            let late = read(2);
            println!(
                "  S={total}: label={} root={root}; no reply {missing:?}, late {late:?}, timely {timely:?}",
                packet.label
            );
        }
    }
    println!(
        "Bounded totals {TOTALS:?}: three opening labels with {:?} suffix symbols; 2+1 packed bits, two separately aligned bytes.",
        bounded_layout()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const NESTED: [[usize; 3]; 3] = check::OTHERS[1];
    const RIGHT: [[usize; 3]; 3] = check::OTHERS[2];

    #[test]
    fn staged_phase_matches_direct_signed_leaf_reads() {
        let groups = groups();
        for total in -32..32 {
            for x in [-19, -1, 0, 7, 32] {
                for y in [-8, 0, 1, 18] {
                    let sums = [x, y, y - x, total - 2 * y];
                    let old = check::encode(MASS, sums, BALANCED);
                    assert_eq!(contrast(total, old), y - 2 * (y - x));
                    let root = check::encode(MASS, sums, RIGHT)[0];
                    let bc = check::encode(MASS, sums, NESTED)[1];
                    for scheme in SCHEMES {
                        let (packet, held) = scheme.encode(total, &groups);
                        assert_eq!(packet.root(old), root);
                        assert_eq!(packet.inner(old, held.map(|r| (r, 1)), 1, &groups), Ok(bc));
                    }
                }
            }
        }
    }

    #[test]
    fn staged_phase_group_boundary_and_deadline_change_the_price() {
        let groups = groups();
        let mask = |a: u32, b: u32| (3 << a) | (3 << b);
        assert!(groups.iter().copied().filter(|g| g.count_ones() == 4).eq([
            mask(0, 16),
            mask(12, 28),
            mask(8, 24)
        ]));
        assert_eq!(groups.iter().filter(|g| g.count_ones() == 2).count(), 10);
        assert_eq!([4, 2, 1].map(|m| first_labels(&groups, m)), [13, 16, 32]);
        for scheme in SCHEMES {
            let labels = WITNESS.map(|sums| {
                let old = check::encode(MASS, sums, BALANCED);
                let (packet, held) = scheme.encode(sums.iter().sum(), &groups);
                let timely = check::encode(MASS, sums, NESTED)[1];
                assert_eq!(old, [0; 3]);
                assert_eq!(packet.root(old), check::encode(MASS, sums, RIGHT)[0]);
                let late = held.map(|r| (r, 2));
                assert_eq!(
                    packet.inner(old, held.map(|r| (r, 1)), 1, &groups),
                    Ok(timely)
                );
                assert_eq!(
                    packet.inner(old, None, 1, &groups),
                    held.map_or(Ok(timely), |_| Err(Unanswered::NoReply))
                );
                assert_eq!(
                    packet.inner(old, late, 1, &groups),
                    held.map_or(Ok(timely), |_| Err(Unanswered::Late))
                );
                packet.label
            });
            assert_eq!(labels[0] == labels[1], scheme.widths().1 != 0);
        }
        assert_eq!(SCHEMES.map(|s| s.bill(false)), [(4, 1), (4, 1), (5, 1)]);
        assert_eq!(SCHEMES.map(|s| s.bill(true)), [(6, 2), (5, 2), (5, 1)]);
    }

    #[test]
    fn rounded_inner_cannot_settle_a_voltage_threshold() {
        // Move one count from A to B in both histories.
        let values = WITNESS.map(|[a, b, c, d]| {
            let sums = [a - 1, b + 1, c, d];
            assert_eq!(check::encode(MASS, sums, NESTED)[1], 1);
            contrast(sums.iter().sum(), check::encode(MASS, sums, BALANCED))
        });
        assert_eq!(values, [1, 2]);
    }

    fn literal_charts(s: i64) -> [Option<[i64; 3]>; 3] {
        let mut rows = [None; 3];
        for a in 0..=60 {
            for c in 0..=7 {
                for d in 0..=2 {
                    let b = s - a - c - d;
                    let sums = [a, b, c, d];
                    let [v, u, w] = check::encode(MASS, sums, BALANCED);
                    if (0..=60).contains(&b) && (v, u) == (0, 6) {
                        let value = [
                            check::encode(MASS, sums, RIGHT)[0],
                            check::encode(MASS, sums, NESTED)[1],
                            b - 2 * c,
                        ];
                        assert!(
                            rows[w as usize]
                                .replace(value)
                                .is_none_or(|old| old == value)
                        );
                    }
                }
            }
        }
        rows
    }

    #[test]
    fn staged_phase_bounded_charts_need_a_common_opening() {
        let rows = TOTALS.map(literal_charts);
        for (row, band) in rows.iter().zip(TOTALS.map(bounded)) {
            assert!(
                row.iter()
                    .zip(0..)
                    .filter_map(|(r, w)| r.map(|[root, _, exact]| (w, root, exact)))
                    .eq((band.lo..=band.hi).map(|w| (w, band.root, band.exact - 2 * w)))
            );
        }
        assert_eq!(bounded_layout(), [1, 2, 1]);

        // Try actual codeword assignments against direct leaf replies, not interval colors.
        let fits = |openings: usize,
                    suffix: usize,
                    query: usize,
                    omit,
                    charts: std::ops::Range<usize>| {
            let radix = openings * suffix;
            (0..radix.pow(TOTALS.len() as u32)).any(|mut word| {
                let codes = TOTALS.map(|_| {
                    let tag = word % radix;
                    word /= radix;
                    tag
                });
                charts.clone().all(|w| {
                    (0..TOTALS.len()).filter(|&i| Some(i) != omit).all(|i| {
                        (0..i)
                            .filter(|&j| Some(j) != omit && codes[i] / suffix == codes[j] / suffix)
                            .all(|j| {
                                rows[i][w].zip(rows[j][w]).is_none_or(|(a, b)| {
                                    a[0] == b[0] && (codes[i] != codes[j] || a[query] == b[query])
                                })
                            })
                    })
                })
            })
        };
        assert!(!fits(2, 2, 2, None, 0..3));
        assert!(fits(3, 2, 2, None, 0..3));
        assert!(fits(3, 1, 2, None, 0..3));
        assert!(fits(2, 2, 1, None, 0..3));
        for (i, _) in TOTALS.iter().enumerate() {
            assert!(fits(2, 2, 2, Some(i), 0..3));
        }
        assert!((0..3).all(|w| fits(2, 2, 2, None, w..w + 1)));
        assert!(!fits(1, 2, 2, None, 1..2));
        let band = |lo, hi, exact| Band {
            lo,
            hi,
            root: 0,
            exact,
        };
        // Equal-response runs can bridge at an endpoint without taking a third color.
        let mut overlap = [band(0, 1, 0), band(1, 2, 0), band(0, 2, 1)];
        assert_eq!(suffixes(&mut overlap), Some(2));
    }
}

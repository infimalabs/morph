//! The encoder sees only the total; the decoder already has the balanced chart.
use super::{Details, Four, check, predict};

const MASS: Four = [28, 20, 10, 6];
const PERIOD: u8 = 32;
const LOW: u8 = PERIOD / 2;
const LABELS: usize = 13;
const MIN_OFFSET: i64 = -3;
const NESTED: [[usize; 3]; 3] = check::OTHERS[1];
const RIGHT: [[usize; 3]; 3] = check::OTHERS[2];
const BALANCED: [[usize; 3]; 3] = check::OTHERS[3];

fn offset(total: i64) -> i64 {
    7 * predict(total, 3, 4) - 12 * predict(total, 7, 16)
}

fn offset_label(phase: u8) -> u8 {
    (offset(i64::from(phase)) - MIN_OFFSET) as u8
}

#[derive(Clone, Copy, Default)]
struct Group {
    phases: [u8; 4],
    count: usize,
}

type Groups = [Group; LABELS];

fn groups() -> Groups {
    let mut groups = [Group::default(); LABELS];
    for phase in 0..PERIOD {
        let group = &mut groups[usize::from(offset_label(phase))];
        group.phases[group.count] = phase;
        group.count += 1;
    }
    groups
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
                let group = &groups[usize::from(label)];
                let rank = group.phases[..group.count]
                    .iter()
                    .position(|&s| s == phase)
                    .unwrap();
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
        let phase = match self.scheme {
            Scheme::Upfront => self.label,
            scheme => {
                let (suffix, arrival) = reply.ok_or(Unanswered::NoReply)?;
                if arrival > deadline {
                    return Err(Unanswered::Late);
                }
                match scheme {
                    Scheme::Offset => groups[usize::from(self.label)].phases[usize::from(suffix)],
                    _ => self.label + LOW * suffix,
                }
            }
        };
        Ok(inner(i64::from(phase), old))
    }
}

fn inner(phase: i64, [v, u, w]: Details) -> i64 {
    let [a, b, c, d] = MASS;
    let ab = predict(phase, a + b, a + b + c + d) + u;
    let a_sum = predict(ab, a, a + b) + v;
    let c_sum = predict(phase - ab, c, c + d) + w;
    let b_sum = ab - a_sum;
    b_sum - predict(b_sum + c_sum, b, b + c)
}

const WITNESS: [Four; 2] = [[-1, 0, 0, 0], [6, 5, 2, 2]];
const SCHEMES: [Scheme; 3] = [Scheme::Offset, Scheme::LowResidue, Scheme::Upfront];

pub(super) fn report() {
    let groups = groups();
    let small = groups.iter().filter(|g| g.count == 2).count();
    let large = groups.iter().filter(|g| g.count == 4).count();
    println!(
        "{small} size-two groups and {large} size-four groups: {LABELS}..{} first labels still need two later bits; {} labels need one.",
        LABELS + large - 1,
        LABELS + large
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
            let timely = packet.inner(old, held.map(|label| (label, 1)), 1, &groups);
            assert_eq!(root, check::encode(MASS, sums, RIGHT)[0]);
            assert_eq!(timely, Ok(check::encode(MASS, sums, NESTED)[1]));
            println!(
                "  S={total}: label={} root={root}; no reply {:?}, late {:?}, timely {timely:?}",
                packet.label,
                packet.inner(old, None, 1, &groups),
                packet.inner(old, held.map(|label| (label, 2)), 1, &groups)
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staged_phase_matches_direct_signed_leaf_reads() {
        let groups = groups();
        for total in -32..32 {
            for x in [-19, -1, 0, 7, 32] {
                for y in [-8, 0, 1, 18] {
                    let sums = [x, y, y - x, total - 2 * y];
                    let old = check::encode(MASS, sums, BALANCED);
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
        let large = groups.iter().filter(|g| g.count == 4).collect::<Vec<_>>();
        assert_eq!(
            large.iter().map(|g| g.phases).collect::<Vec<_>>(),
            [[0, 1, 16, 17], [12, 13, 28, 29], [8, 9, 24, 25]]
        );
        assert_eq!(groups.iter().filter(|g| g.count == 2).count(), 10);
        for scheme in [Scheme::Offset, Scheme::LowResidue] {
            let [x, y] = WITNESS.map(|sums| {
                let old = check::encode(MASS, sums, BALANCED);
                assert_eq!(old, [0; 3]);
                let (first, held) = scheme.encode(sums.iter().sum(), &groups);
                assert_eq!(first.root(old), 0);
                let held = held.unwrap();
                assert_eq!(first.inner(old, None, 1, &groups), Err(Unanswered::NoReply));
                assert_eq!(
                    first.inner(old, Some((held, 2)), 1, &groups),
                    Err(Unanswered::Late)
                );
                (
                    first.label,
                    first.inner(old, Some((held, 1)), 1, &groups).unwrap(),
                )
            });
            assert_eq!(x.0, y.0);
            assert_eq!((x.1, y.1), (0, 1));
        }
        assert_eq!(SCHEMES.map(|s| s.bill(false)), [(4, 1), (4, 1), (5, 1)]);
        assert_eq!(SCHEMES.map(|s| s.bill(true)), [(6, 2), (5, 2), (5, 1)]);
    }
}

//! The encoder sees only the total; the decoder already has the balanced chart.
use super::{Details, Four, check, predict};

pub(super) const MASS: Four = [28, 20, 10, 6];
pub(super) const PERIOD: u8 = 32;
pub(super) const WITNESS: [Four; 2] = [[-1, 0, 0, 0], [6, 5, 2, 2]];
const LOW: u8 = PERIOD / 2;
const LABELS: usize = 13;
const MIN_OFFSET: i64 = -3;
const NESTED: [[usize; 3]; 3] = check::OTHERS[1];
const RIGHT: [[usize; 3]; 3] = check::OTHERS[2];
const BALANCED: [[usize; 3]; 3] = check::OTHERS[3];

pub(super) fn offset(total: i64) -> i64 {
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

// Each phase in a root class has a different joint response.
fn first_labels(groups: &Groups, suffixes: usize) -> usize {
    groups.iter().map(|g| g.count.div_ceil(suffixes)).sum()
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
        let suffix = || match reply {
            None => Err(Unanswered::NoReply),
            Some((_, t)) if t > deadline => Err(Unanswered::Late),
            Some((value, _)) => Ok(value),
        };
        let phase = match self.scheme {
            Scheme::Upfront => self.label,
            Scheme::Offset => groups[usize::from(self.label)].phases[usize::from(suffix()?)],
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

const SCHEMES: [Scheme; 3] = [Scheme::Offset, Scheme::LowResidue, Scheme::Upfront];

pub(super) fn report() {
    let groups = groups();
    let small = groups.iter().filter(|g| g.count == 2).count();
    let large = groups.iter().filter(|g| g.count == 4).count();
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
        let labels = WITNESS.map(|sums| {
            let total = sums.iter().sum();
            let old = check::encode(MASS, sums, BALANCED);
            let (packet, held) = scheme.encode(total, &groups);
            let root = packet.root(old);
            let read = |time| packet.inner(old, held.map(|s| (s, time)), 1, &groups);
            let timely = read(1);
            let missing = packet.inner(old, None, 1, &groups);
            let late = read(2);
            assert_eq!(old, [0; 3]);
            assert_eq!(root, 0);
            assert_eq!(root, check::encode(MASS, sums, RIGHT)[0]);
            assert_eq!(timely, Ok(check::encode(MASS, sums, NESTED)[1]));
            if held.is_some() {
                assert_eq!(missing, Err(Unanswered::NoReply));
                assert_eq!(late, Err(Unanswered::Late));
            } else {
                assert_eq!(missing, timely);
                assert_eq!(late, timely);
            }
            println!(
                "  S={total}: label={} root={root}; no reply {missing:?}, late {late:?}, timely {timely:?}",
                packet.label
            );
            packet.label
        });
        assert_eq!(labels[0] == labels[1], extra != 0);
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
        assert!(
            groups
                .iter()
                .filter(|g| g.count == 4)
                .map(|g| g.phases)
                .eq([[0, 1, 16, 17], [12, 13, 28, 29], [8, 9, 24, 25]])
        );
        assert_eq!(groups.iter().filter(|g| g.count == 2).count(), 10);
        assert_eq!([4, 2, 1].map(|m| first_labels(&groups, m)), [13, 16, 32]);
        report();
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
}

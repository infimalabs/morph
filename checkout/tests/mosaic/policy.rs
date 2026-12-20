//! Adapter compiled inside the pinned consumer, not a public Morph API.

use super::{Candidate, Geometry, MIN_CARD_ROWS, candidate_for_height};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Policy {
    Original,
    Never,
    Always,
    Direct,
    Morph,
}

fn can_improve(geometry: &Geometry, observed: &[i32]) -> bool {
    let (rows, shape) = geometry
        .normal_spans()
        .zip(observed)
        .map(|(span, &px)| candidate_for_height(geometry, span, f64::from(px)))
        .fold((i32::MAX, i64::MAX), |(rows, shape), candidate| {
            (rows.min(candidate.rows), shape.min(candidate.shape_cost))
        });
    rows > MIN_CARD_ROWS || shape > 0
}

/// `false` from a frontier floor is a proof. `true` is permission to find out,
/// not a prediction that either objective improves at the next width.
impl Policy {
    pub(crate) fn measure(self, geometry: &Geometry, observed: &[i32]) -> bool {
        match self {
            Self::Original => f64::from(observed[0]) >= super::TALL_THRESHOLD_PX,
            Self::Never => false,
            Self::Always => true,
            Self::Direct => can_improve(geometry, observed),
            Self::Morph => {
                #[cfg(not(feature = "morph-probe"))]
                unreachable!("the direct build has no Morph dependency");
                #[cfg(feature = "morph-probe")]
                {
                    use crate::admission::{Offer, Room, Window, choose};
                    const READ: u64 = 1;
                    // Host preference: resolve uncertainty if one legal read fits.
                    let saving = if can_improve(geometry, observed) {
                        READ + 1
                    } else {
                        0
                    };
                    let budget = Window {
                        ceiling: 1,
                        active: 0,
                        room: Room::Fresh(1),
                        progress: false,
                    };
                    let read = Offer {
                        starts: 1,
                        demand: 1,
                        saving,
                        transition: READ,
                    };
                    choose(budget, &[read]).selected.is_some()
                }
            }
        }
    }
}

/// Apply the consumer's strict record rule to the already purchased prefix.
/// A mandatory latched-span remeasurement is separate, not a frontier read.
pub(crate) fn admitted(geometry: &Geometry, observed: &[i32]) -> Vec<Candidate> {
    let mut rows = i32::MAX;
    let mut shape = i64::MAX;
    geometry
        .normal_spans()
        .zip(observed)
        .filter_map(|(span, &height)| {
            let next = candidate_for_height(geometry, span, f64::from(height));
            let improves = next.rows < rows || next.shape_cost < shape;
            rows = rows.min(next.rows);
            shape = shape.min(next.shape_cost);
            improves.then_some(next)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(policy: Policy, geometry: &Geometry, source: &[i32]) -> (usize, Vec<Candidate>) {
        let legal = geometry.normal_spans().len();
        assert_eq!(legal, source.len());
        let count = (1..legal)
            .find(|&count| !policy.measure(geometry, &source[..count]))
            .unwrap_or(legal);
        let candidates = if policy == Policy::Original {
            super::super::span_candidates(geometry, |span| {
                f64::from(
                    source[geometry
                        .normal_spans()
                        .position(|legal| legal == span)
                        .unwrap()],
                )
            })
        } else {
            admitted(geometry, &source[..count])
        };
        (count, candidates)
    }

    fn full_oracle(geometry: &Geometry, source: &[i32]) -> Vec<Candidate> {
        let all = geometry
            .normal_spans()
            .zip(source)
            .map(|(span, &px)| candidate_for_height(geometry, span, f64::from(px)))
            .collect::<Vec<_>>();
        all.iter()
            .enumerate()
            .filter_map(|(i, &next)| {
                let earlier = &all[..i];
                (earlier.iter().all(|old| next.rows < old.rows)
                    || earlier.iter().all(|old| next.shape_cost < old.shape_cost))
                .then_some(next)
            })
            .collect()
    }

    #[test]
    fn probe_plateau_and_floor() {
        use Policy::*;
        let geometry = Geometry::new(16.0, 1800.0);
        let flat = [320; 5];
        let improves = [320, 320, 170, 170, 170];
        let below_trigger = [220, 220, 160, 160, 160];
        assert_eq!(
            admitted(&geometry, &flat[..1]),
            admitted(&geometry, &flat[..2])
        );
        assert_eq!(admitted(&geometry, &flat).len(), 1);
        assert_eq!(admitted(&geometry, &improves).len(), 2);
        for input in [flat, improves, below_trigger] {
            let oracle = full_oracle(&geometry, &input);
            assert_eq!(run(Always, &geometry, &input).1, oracle);
            let direct = run(Direct, &geometry, &input);
            assert_eq!(direct, run(Morph, &geometry, &input));
            assert_eq!(direct.1, oracle);
            println!(
                "{input:?}: {:?}",
                [Original, Never, Always, Direct, Morph].map(|policy| {
                    let (reads, choices) = run(policy, &geometry, &input);
                    (
                        reads,
                        choices
                            .into_iter()
                            .map(|c| (c.span, c.rows, c.shape_cost))
                            .collect::<Vec<_>>(),
                    )
                })
            );
        }
        assert_eq!(run(Morph, &geometry, &flat).0, 5);
        assert_eq!(run(Morph, &geometry, &improves).0, 3);
        assert_eq!(run(Original, &geometry, &below_trigger).0, 1);
        assert!(run(Morph, &geometry, &below_trigger).1.len() > 1);
        assert_eq!(
            run(Never, &geometry, &flat).1,
            run(Morph, &geometry, &flat).1
        );
    }
}

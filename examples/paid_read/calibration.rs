use morph::paid_read::{ReadValue, price_read};

#[path = "drift.rs"]
pub(super) mod drift;

type Point = [i32; 2];
const DEADLINE: u64 = 4;
const PILOT_DOMAIN: u64 = 1;
const HOLD_COST: u64 = 2;
const WRONG_COST: u64 = 8;

#[derive(Clone, Copy)]
struct Stamp {
    exposure: u64,
    arrival: u64,
    domain: u64,
}

#[derive(Clone, Copy)]
struct Receipt<const N: usize> {
    stamp: Stamp,
    counts: [Point; N],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Hold,
    Clockwise,
    Counterclockwise,
}

const ACTIONS: [Action; 3] = [Action::Hold, Action::Clockwise, Action::Counterclockwise];

fn loss(action: Action, truth: Action) -> u64 {
    match action {
        Action::Hold => HOLD_COST,
        _ if action == truth => 0,
        _ => WRONG_COST,
    }
}

fn difference(point: Point, zero: Point) -> [i64; 2] {
    std::array::from_fn(|i| i64::from(point[i]) - i64::from(zero[i]))
}

fn det([a, b]: [i64; 2], [c, d]: [i64; 2]) -> i128 {
    i128::from(a) * i128::from(d) - i128::from(b) * i128::from(c)
}

fn enclosed_sign(u: [i64; 2], v: [i64; 2], radius: i64) -> Option<bool> {
    let corners = |[x, y]: [i64; 2]| {
        [
            [x - radius, y - radius],
            [x - radius, y + radius],
            [x + radius, y - radius],
            [x + radius, y + radius],
        ]
    };
    let u = corners(u);
    let v = corners(v);
    let nominal = det(u[0], v[0]);
    (nominal != 0
        && u.iter().all(|&a| {
            v.iter().all(|&b| {
                let d = det(a, b);
                d != 0 && (d > 0) == (nominal > 0)
            })
        }))
    .then_some(nominal > 0)
}

// Each coordinate was measured within `error` counts. Subtracting a measured
// origin doubles the bound; ignoring its shared error is conservative.
fn turn(
    scene: Receipt<2>,
    pilots: Option<Receipt<3>>,
    deadline: u64,
    error: u32,
) -> Option<Action> {
    let pilots = pilots?;
    if pilots.stamp.exposure != scene.stamp.exposure
        || pilots.stamp.domain != PILOT_DOMAIN
        || pilots.stamp.arrival > deadline
        || scene.stamp.arrival > deadline
    {
        return None;
    }
    let [zero, e1, e2] = pilots.counts;
    let [x, y] = scene.counts;
    let radius = 2 * i64::from(error);
    let chart = enclosed_sign(difference(e1, zero), difference(e2, zero), radius)?;
    let image = enclosed_sign(difference(x, zero), difference(y, zero), radius)?;
    Some(if chart == image {
        Action::Counterclockwise
    } else {
        Action::Clockwise
    })
}

#[derive(Clone, Copy)]
struct Chart {
    matrix: [Point; 2],
    offset: Point,
}

impl Chart {
    fn apply(self, [x, y]: Point) -> Point {
        std::array::from_fn(|i| self.matrix[i][0] * x + self.matrix[i][1] * y + self.offset[i])
    }

    fn receipts(self, marks: [Point; 2], arrival: u64) -> (Receipt<2>, Receipt<3>) {
        let scene = Stamp {
            exposure: 0,
            arrival: 0,
            domain: 0,
        };
        (
            Receipt {
                stamp: scene,
                counts: marks.map(|p| self.apply(p)),
            },
            Receipt {
                stamp: Stamp {
                    arrival,
                    domain: PILOT_DOMAIN,
                    ..scene
                },
                counts: [[0, 0], [1, 0], [0, 1]].map(|p| self.apply(p)),
            },
        )
    }
}

#[derive(Clone, Copy)]
struct Case {
    scene: Receipt<2>,
    pilots: Receipt<3>,
    truth: Action,
}

fn cases() -> [Case; 4] {
    std::array::from_fn(|i| {
        let sign = if i < 2 { 1 } else { -1 };
        let chart = Chart {
            matrix: [[8, 0], [0, sign * 8]],
            offset: [-3, 5],
        };
        let arrival = DEADLINE + (i % 2) as u64;
        let (scene, pilots) = chart.receipts([[1, 0], [0, sign]], arrival);
        let truth = if sign > 0 {
            Action::Counterclockwise
        } else {
            Action::Clockwise
        };
        Case {
            scene,
            pilots,
            truth,
        }
    })
}

fn reply_index(reply: Option<Action>) -> usize {
    match reply {
        None | Some(Action::Hold) => 0,
        Some(Action::Clockwise) => 1,
        Some(Action::Counterclockwise) => 2,
    }
}

struct Plan {
    value: ReadValue,
    actions: [Action; 3],
}

impl Plan {
    fn issue(
        &self,
        scene: Receipt<2>,
        delivered: Option<Receipt<3>>,
        acquire: impl FnOnce() -> Option<Receipt<3>>,
    ) -> Action {
        if let Some(action) = turn(scene, delivered, DEADLINE, 0) {
            return action;
        }
        let reply = self.value.buy.then(acquire).flatten();
        self.actions[reply_index(turn(scene, reply, DEADLINE, 0))]
    }
}

fn plan(cases: &[Case], fee: u64) -> Plan {
    let mut table = [[0; 3]; 3];
    for case in cases {
        let i = reply_index(turn(case.scene, Some(case.pilots), DEADLINE, 0));
        for (cost, action) in table[i].iter_mut().zip(ACTIONS) {
            *cost += loss(action, case.truth);
        }
    }
    let best = |row: [u64; 3]| ACTIONS[(0..3).min_by_key(|&i| row[i]).unwrap()];
    let value = price_read(&table, cases.len() as u64, fee).unwrap();
    let actions = if value.buy {
        table.map(best)
    } else {
        [best(std::array::from_fn(|i| table.iter().map(|r| r[i]).sum())); 3]
    };
    Plan { value, actions }
}

pub(super) fn demo() {
    let worlds = cases();
    println!("Synthetic counts, one settled chart per exposure; deadline {DEADLINE}.");
    println!("Equal-weight outcomes: ordinary or reflected handedness, pilot timely or late.");
    println!(
        "Costs: {WRONG_COST} wrong turn, {HOLD_COST} hold; a pilot attempt pays even if late."
    );
    for fee in 0..=2 {
        let plan = plan(&worlds, fee);
        let actions = worlds.map(|case| plan.issue(case.scene, None, || Some(case.pilots)));
        println!(
            "fee {fee}: buy {} / stop {}, informed {} before fee (loss numerators over {}) / {actions:?}",
            plan.value.buy,
            plan.value.stop,
            plan.value.informed,
            worlds.len(),
        );
    }
    let [ordinary, _, reflected, _] = worlds;
    let fallback = plan(&worlds, 0);
    let mut attempts = 0;
    let direct = [ordinary, reflected].map(|case| {
        fallback.issue(case.scene, Some(case.pilots), || {
            attempts += 1;
            Some(case.pilots)
        })
    });
    println!("Matching pilots already delivered: {direct:?}, new attempts {attempts}.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn affine_turn_matches_the_inverse_and_refuses_unproved_signs() {
        let offset = [13, -9];
        for matrix in [[[8, 0], [0, 6]], [[8, 3], [0, 6]], [[8, 3], [0, -6]]] {
            let [[a, b], [c, d]] = matrix;
            let scale = a * d - b * c;
            let chart = Chart { matrix, offset };
            for marks in [[[1, 0], [0, 1]], [[1, 0], [0, -1]], [[1, 0], [2, 0]]] {
                let (scene, pilots) = chart.receipts(marks, DEADLINE);
                let [x, y] = scene.counts.map(|[x, y]| {
                    let (u, v) = (x - offset[0], y - offset[1]);
                    [(d * u - b * v) / scale, (a * v - c * u) / scale]
                });
                assert_eq!([x, y], marks);
                let area = x[0] * y[1] - x[1] * y[0];
                let expected = match area.cmp(&0) {
                    std::cmp::Ordering::Greater => Some(Action::Counterclockwise),
                    std::cmp::Ordering::Less => Some(Action::Clockwise),
                    std::cmp::Ordering::Equal => None,
                };
                assert_eq!(turn(scene, Some(pilots), DEADLINE, 0), expected);
            }
        }
        for (height, error, expected) in [
            (0, 0, None),
            (2, 1, None), // Exact lower corner reaches zero.
            (3, 1, Some(Action::Counterclockwise)),
        ] {
            let chart = Chart {
                matrix: [[8, 0], [0, height]],
                offset,
            };
            let (scene, pilots) = chart.receipts([[1, 0], [0, 1]], DEADLINE);
            assert_eq!(turn(scene, Some(pilots), DEADLINE, error), expected);
        }
        let [straight, late, reflected, _] = cases();
        assert_eq!(straight.scene.counts, reflected.scene.counts);
        assert_eq!(straight.pilots.counts[..2], reflected.pilots.counts[..2]);
        assert_ne!(straight.truth, reflected.truth);
        let mut stale = straight.pilots;
        stale.stamp.exposure += 1;
        let mut wrong_domain = straight.pilots;
        wrong_domain.stamp.domain = straight.scene.stamp.domain;
        for reply in [None, Some(stale), Some(late.pilots), Some(wrong_domain)] {
            assert_eq!(turn(straight.scene, reply, DEADLINE, 0), None);
        }
    }

    #[test]
    fn affine_calibration_price_matches_literal_policies() {
        let worlds = cases();
        // Direct scorer knows which physical chart generated each case. It
        // does not classify the reply or use the table from `plan`.
        let bill = |actions: [Action; 3]| {
            worlds
                .iter()
                .zip([2, 0, 1, 0])
                .map(|(case, i)| loss(actions[i], case.truth))
                .sum::<u64>()
        };
        let stop = ACTIONS.map(|a| bill([a; 3])).into_iter().min().unwrap();
        let informed = (0..27)
            .map(|i| bill([ACTIONS[i / 9], ACTIONS[i / 3 % 3], ACTIONS[i % 3]]))
            .min()
            .unwrap();
        assert_eq!((stop, informed), (8, 4));
        for fee in 0..=2 {
            let plan = plan(&worlds, fee);
            let buy = informed + fee * (worlds.len() as u64) < stop;
            assert_eq!(
                plan.value,
                ReadValue {
                    stop,
                    informed,
                    buy,
                }
            );
            for case in worlds {
                let mut issued = 0;
                let action = plan.issue(case.scene, None, || {
                    issued += 1;
                    Some(case.pilots)
                });
                assert_eq!(issued, usize::from(buy));
                let expected = if buy && case.pilots.stamp.arrival <= DEADLINE {
                    case.truth
                } else {
                    Action::Hold
                };
                assert_eq!(action, expected);
            }
        }
    }

    #[test]
    fn delivered_pilots_settle_the_turn_before_buying() {
        let worlds = cases();
        let [ordinary, late, reflected, _] = worlds;
        assert_eq!(ordinary.scene.counts, reflected.scene.counts);
        let mut stale = ordinary.pilots;
        stale.stamp.exposure += 1;
        let mut unauthorized = ordinary.pilots;
        unauthorized.stamp.domain = ordinary.scene.stamp.domain;
        for fee in 0..=2 {
            let plan = plan(&worlds, fee);
            for case in [ordinary, reflected] {
                let action = plan.issue(case.scene, Some(case.pilots), || panic!("duplicate read"));
                assert_eq!(action, case.truth);
                assert_eq!(loss(action, case.truth), 0);
            }
            // An invalid ordinary bundle must not override the reflected scene.
            for delivered in [None, Some(stale), Some(unauthorized), Some(late.pilots)] {
                let mut attempted = false;
                let action = plan.issue(reflected.scene, delivered, || {
                    attempted = true;
                    Some(reflected.pilots)
                });
                assert_eq!(attempted, fee == 0);
                let expected = if attempted {
                    reflected.truth
                } else {
                    Action::Hold
                };
                assert_eq!(action, expected);
            }
        }
    }
}

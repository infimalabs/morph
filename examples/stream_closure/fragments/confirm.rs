use super::{Fragment, IntegerImage, Model, Point, Refusal, Row, Stamp, dot, int, point};

const BASE: Row = [1, 0];
const CROSS: Row = [1, 2];
const ECHO: Row = [2, 0];
const TICKS: usize = 3;
const REFUSAL_PRICE: usize = 6;
const CHECK_CREDIT: usize = 6;
const OLD: usize = 0;
const IMPULSE: usize = 1;
const LIFT: usize = 2;
const ALL: u8 = 0b111;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Policy {
    Wait,
    FixedRow,
    Priced,
}

#[derive(Clone, Copy, Debug)]
struct Offer {
    row: Row,
    price: usize,
}

#[derive(Clone, Copy, Debug)]
struct Case {
    name: &'static str,
    source: usize,
    offer: Offer,
    stale_tick: Option<usize>,
}

const CHEAP: Offer = Offer {
    row: CROSS,
    price: 1,
};
const CASES: [Case; 6] = [
    Case {
        name: "view artifact",
        source: OLD,
        offer: CHEAP,
        stale_tick: None,
    },
    Case {
        name: "transient impulse",
        source: IMPULSE,
        offer: CHEAP,
        stale_tick: None,
    },
    Case {
        name: "lasting lift",
        source: LIFT,
        offer: CHEAP,
        stale_tick: None,
    },
    Case {
        name: "echo-only alias",
        source: LIFT,
        offer: Offer {
            row: ECHO,
            price: 1,
        },
        stale_tick: None,
    },
    Case {
        name: "expensive view",
        source: LIFT,
        offer: Offer {
            row: CROSS,
            price: 30,
        },
        stale_tick: None,
    },
    Case {
        name: "stale view",
        source: LIFT,
        offer: CHEAP,
        stale_tick: Some(1),
    },
];

struct Models {
    old: Model,
    lift: Model,
}

impl Models {
    fn new() -> Result<Self, Refusal> {
        let fit = |coordinates: [[i128; 2]; 4]| -> Result<Model, Refusal> {
            Ok(Model::fit(&coordinates.map(point), &mut 0)?.expect("exact fixture law"))
        };
        Ok(Self {
            old: fit([[0, 0], [1, 0], [2, 0], [3, 0]])?,
            lift: fit([[0, 2], [1, -2], [2, 2], [3, -2]])?,
        })
    }

    fn edge() -> [Point; 3] {
        [point([4, 0]), point([4, 2]), point([4, 2])]
    }

    fn next(&self, p: [Point; 3]) -> Result<[Point; 3], Refusal> {
        let old = |x| self.old.predict([x, int(0)]);
        Ok([
            old(p[OLD][0])?.expect("line fixture"),
            old(p[IMPULSE][0])?.expect("impulse resets to line"),
            self.lift.predict(p[LIFT])?.expect("plane fixture"),
        ])
    }
}

fn candidates(mask: u8) -> impl Iterator<Item = usize> {
    (0..3).filter(move |&i| mask & (1 << i) != 0)
}

fn unanimous(mask: u8, next: [Point; 3]) -> Option<i128> {
    let mut seen = candidates(mask).map(|i| next[i][1]);
    let y = seen.next()?;
    seen.all(|other| other == y).then(|| y.parts().0)
}

fn reading(row: Row, p: Point) -> Result<i128, Refusal> {
    let (n, d) = dot(row, p)?.parts();
    assert_eq!(d, 1, "integer-count fixture");
    Ok(n)
}

fn deliver(stamp: Stamp, row: Row, p: Point) -> Result<Fragment, Refusal> {
    Ok(Fragment {
        stamp,
        row,
        value: reading(row, p)?,
    })
}

#[derive(Default)]
struct Work {
    rows: usize,
    reads: usize,
    price: usize,
}

#[derive(Debug, PartialEq, Eq)]
struct Decision {
    buy: bool,
    surviving: u8,
    fresh_exits: usize,
    target: Option<i128>,
    fault: Option<Refusal>,
}

struct Trial {
    models: Models,
    possible: u8,
    states: [Point; 3],
    fresh_exits: usize,
    work: Work,
}

impl Trial {
    fn new() -> Result<Self, Refusal> {
        Ok(Self {
            models: Models::new()?,
            possible: ALL,
            states: Models::edge(),
            fresh_exits: 0,
            work: Work::default(),
        })
    }

    fn examine(&mut self, row: Row) -> Result<[i128; 3], Refusal> {
        self.work.rows += self.possible.count_ones() as usize;
        let mut values = [0; 3];
        for i in candidates(self.possible) {
            values[i] = reading(row, self.states[i])?;
        }
        Ok(values)
    }

    // Before delivery, partition feasible models by the advertised sensor
    // response. Equal weights are a declared decision rule, not learned odds.
    fn gain(&self, values: [i128; 3], next: [Point; 3], fresh: bool) -> usize {
        let unresolved = unanimous(self.possible, next).is_none();
        candidates(self.possible)
            .map(|i| {
                let group = candidates(self.possible)
                    .filter(|&j| values[j] == values[i])
                    .fold(0, |mask, j| mask | (1 << j));
                let forecast = unresolved && unanimous(group, next).is_some();
                let check = fresh && group == (1 << LIFT) && self.fresh_exits < 2;
                usize::from(forecast) * REFUSAL_PRICE + usize::from(check) * CHECK_CREDIT
            })
            .sum()
    }

    fn step(
        &mut self,
        policy: Policy,
        tick: usize,
        base: Fragment,
        offer: Offer,
        read: impl FnOnce(Row) -> Result<Fragment, Refusal>,
    ) -> Result<Decision, Refusal> {
        let stamp = Stamp::count(tick as u64 + 8);
        let base_values = self.examine(BASE)?;
        if base.stamp != stamp || base.row != BASE {
            return Err(Refusal::WrongStamp);
        }
        self.filter(base_values, base.value)?;
        let next = self.models.next(self.states)?;
        let mut fault = None;
        let buy = if policy == Policy::Wait && tick == 0 {
            false
        } else {
            let values = self.examine(offer.row)?;
            let buy = policy != Policy::Priced
                || self.gain(values, next, tick > 0 && offer.row[1] != 0)
                    > self.possible.count_ones() as usize * offer.price;
            if buy {
                self.work.reads += 1;
                self.work.price += offer.price;
                let extra = read(offer.row)?;
                if extra.stamp != stamp || extra.row != offer.row {
                    fault = Some(Refusal::WrongStamp);
                } else {
                    let image = IntegerImage::new([base.row, extra.row])?;
                    match image.lift([base.value, extra.value]) {
                        Ok(_) => match self.filter(values, extra.value) {
                            Ok(()) => {
                                // An echo can agree with a singleton hypothesis
                                // but supplies no fresh evidence for its y.
                                if tick > 0 && extra.row[1] != 0 && self.possible == 1 << LIFT {
                                    self.fresh_exits += 1;
                                }
                            }
                            Err(reason) => fault = Some(reason),
                        },
                        Err(reason) => fault = Some(reason.into()),
                    }
                }
            }
            buy
        };
        self.states = next;
        Ok(Decision {
            buy,
            surviving: self.possible,
            fresh_exits: self.fresh_exits,
            target: if fault == Some(Refusal::NotInImage) {
                None
            } else {
                unanimous(self.possible, next)
            },
            fault,
        })
    }

    fn filter(&mut self, values: [i128; 3], reading: i128) -> Result<(), Refusal> {
        let next = candidates(self.possible)
            .filter(|&i| values[i] == reading)
            .fold(0, |mask, i| mask | (1 << i));
        if next == 0 {
            return Err(Refusal::NotInImage);
        }
        self.possible = next;
        Ok(())
    }
}

struct Score {
    decisions: Vec<Decision>,
    confirmed: Option<usize>,
    wrong: usize,
    refused: usize,
    work: Work,
}

fn replay(case: Case, policy: Policy) -> Result<Score, Refusal> {
    let mut trial = Trial::new()?;
    let mut truth = Models::edge();
    let mut previous_truth = truth;
    let mut score = Score {
        decisions: Vec::with_capacity(TICKS),
        confirmed: None,
        wrong: 0,
        refused: 0,
        work: Work::default(),
    };
    for tick in 0..TICKS {
        let stamp = Stamp::count(tick as u64 + 8);
        let decision = trial.step(
            policy,
            tick,
            deliver(stamp, BASE, truth[case.source])?,
            case.offer,
            |row| {
                if case.stale_tick == Some(tick) {
                    deliver(
                        Stamp::count(stamp.tick - 1),
                        row,
                        previous_truth[case.source],
                    )
                } else {
                    deliver(stamp, row, truth[case.source])
                }
            },
        )?;
        if decision.fresh_exits >= 2 {
            score.confirmed.get_or_insert(tick);
        }
        // Outcome only enters the scorer after the forecast has been issued.
        previous_truth = truth;
        truth = trial.models.next(truth)?;
        if let Some(y) = decision.target {
            score.wrong += usize::from(int(y) != truth[case.source][1]);
        } else {
            score.refused += 1;
        }
        score.decisions.push(decision);
    }
    score.work = trial.work;
    Ok(score)
}

pub(crate) fn run() -> Result<(), String> {
    println!(
        "Three slots, at most one optional read per slot and at most 18 hypothesis-row checks; refusal price {REFUSAL_PRICE}."
    );
    for case in CASES {
        for policy in [Policy::Wait, Policy::FixedRow, Policy::Priced] {
            let s =
                replay(case, policy).map_err(|e| format!("confirmation replay refused: {e:?}"))?;
            println!("{} {policy:?}: {:?}", case.name, s.decisions);
            let first_target = s
                .decisions
                .iter()
                .position(|decision| decision.target.is_some());
            println!(
                "  false lifts={} lift lag={:?} first forecast={first_target:?} wrong={} refused={} optional reads={} cost={} row checks={} read+refusal bill={}",
                usize::from(case.source != LIFT && s.confirmed.is_some()),
                s.confirmed,
                s.wrong,
                s.refused,
                s.work.reads,
                s.work.price,
                s.work.rows,
                s.work.price + REFUSAL_PRICE * s.refused
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independent_view_can_pay_without_confirming_a_rank_at_the_edge() {
        let priced = replay(CASES[0], Policy::Priced).unwrap();
        let wait = replay(CASES[0], Policy::Wait).unwrap();
        assert_eq!(priced.decisions[0].target, Some(0));
        assert_eq!(wait.decisions[0].target, None);
        assert!(
            priced.work.price + REFUSAL_PRICE * priced.refused
                < wait.work.price + REFUSAL_PRICE * wait.refused
        );
        assert_eq!(priced.confirmed, None);
    }

    #[test]
    fn full_edge_receipt_cannot_distinguish_a_transient_from_a_lift() {
        for policy in [Policy::Wait, Policy::FixedRow, Policy::Priced] {
            let transient = replay(CASES[1], policy).unwrap();
            let lift = replay(CASES[2], policy).unwrap();
            assert_eq!(transient.decisions[0], lift.decisions[0]);
            assert_eq!(transient.confirmed, None);
            assert_eq!(lift.confirmed, Some(2));
            assert_eq!(lift.wrong, 0);
        }
    }

    #[test]
    fn alias_high_price_and_stale_view_do_not_validate_promotion() {
        for case in &CASES[3..5] {
            let s = replay(*case, Policy::Priced).unwrap();
            assert_eq!(s.work.reads, 0);
            assert_eq!(s.confirmed, None);
            assert_eq!(s.refused, TICKS);
        }
        let stale = replay(CASES[5], Policy::Priced).unwrap();
        assert_eq!(stale.decisions[1].fault, Some(Refusal::WrongStamp));
        assert_eq!(stale.decisions[1].fresh_exits, 0);
        assert_eq!(stale.confirmed, None);
        assert_eq!(stale.wrong, 0);
    }
}

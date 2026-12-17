#[path = "fragments/confirm.rs"]
mod confirm;
pub(super) use confirm::run as confirm_rank;

use super::chart::{Model, Point, point, sub};
use super::exact::{Arithmetic, Q, int};
use super::runner::{Mode, Runner};
use morph::experimental::integer_lift::{IntegerImage, LiftError};

// A read is a declared row in the common calibrated count basis.
type Row = [i128; 2];
const BASE: Row = [1, 0];
const EXTRA: [Row; 2] = [[2, 0], [1, 2]];
const CALIBRATION: u8 = 1;
const TRAIN: u64 = 8;
const GRANT: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unit {
    Count,
    HalfCount,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stamp {
    tick: u64,
    calibration: u8,
    unit: Unit,
}

impl Stamp {
    fn count(tick: u64) -> Self {
        Self {
            tick,
            calibration: CALIBRATION,
            unit: Unit::Count,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Fragment {
    stamp: Stamp,
    row: Row,
    value: i128,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fault {
    None,
    Stale,
    WrongCalibration,
    WrongUnit,
    Conflict,
}

struct Sensor {
    stamp: Stamp,
    hidden: [i128; 2],
    fault: Fault,
    reads: usize,
}

impl Sensor {
    fn read(&mut self, row: Row) -> Fragment {
        assert!(self.reads < GRANT);
        self.reads += 1;
        let mut fragment = Fragment {
            stamp: self.stamp,
            row,
            value: observe(row, self.hidden),
        };
        if self.reads == 2 {
            match self.fault {
                Fault::None => (),
                Fault::Stale => {
                    fragment.stamp.tick -= 1;
                    fragment.value = observe(row, source(fragment.stamp.tick));
                }
                Fault::WrongCalibration => fragment.stamp.calibration += 1,
                Fault::WrongUnit => fragment.stamp.unit = Unit::HalfCount,
                Fault::Conflict => fragment.value += 1,
            }
        }
        fragment
    }
}

#[derive(Clone, Copy)]
enum Policy {
    Adaptive,
    Fixed(usize),
    Hold,
}

const POLICIES: [(&str, Policy); 4] = [
    ("adaptive", Policy::Adaptive),
    ("fixed echo", Policy::Fixed(0)),
    ("fixed cross", Policy::Fixed(1)),
    ("no extra read", Policy::Hold),
];

#[derive(Debug, PartialEq, Eq)]
enum Refusal {
    Ambiguous,
    WrongStamp,
    NotInImage,
    Exhausted,
}

impl From<LiftError> for Refusal {
    fn from(error: LiftError) -> Self {
        match error {
            LiftError::NotInImage => Self::NotInImage,
            LiftError::Overflow => Self::Exhausted,
        }
    }
}

impl From<Arithmetic> for Refusal {
    fn from(_: Arithmetic) -> Self {
        Self::Exhausted
    }
}

#[derive(Debug)]
struct Issued {
    target: Stamp,
    receipts: [Option<Fragment>; GRANT],
    unresolved: usize,
    value: Result<Q, Refusal>,
}

struct Reader {
    base: IntegerImage<1, 2>,
    pairs: [IntegerImage<2, 2>; 2],
    offset: Point,
    columns: [Point; 2],
}

fn dot(row: Row, p: Point) -> Result<Q, Arithmetic> {
    int(row[0])
        .try_mul(p[0])?
        .try_add(int(row[1]).try_mul(p[1])?)
}

// Evaluate the transported row on a vector in the base row's kernel.
fn separates(row: Point) -> Result<bool, Arithmetic> {
    Ok(dot([-BASE[1], BASE[0]], row)? != int(0))
}

impl Reader {
    fn new(model: Model) -> Result<Self, Refusal> {
        // Here the calibrated chart spans both source coordinates. A smaller
        // chart would need its own membership constraint on each completion.
        assert_eq!(model.chart.rank, 2);
        let at = |p| {
            model
                .predict(point(p))
                .map(|value| value.expect("full chart"))
        };
        let offset = at([0, 0])?;
        Ok(Self {
            base: IntegerImage::new([BASE])?,
            pairs: [
                IntegerImage::new([BASE, EXTRA[0]])?,
                IntegerImage::new([BASE, EXTRA[1]])?,
            ],
            offset,
            columns: [sub(at([1, 0])?, offset)?, sub(at([0, 1])?, offset)?],
        })
    }

    fn issue(
        &self,
        current: Stamp,
        row: Row,
        policy: Policy,
        mut read: impl FnMut(Row) -> Fragment,
    ) -> Issued {
        let mut issued = Issued {
            target: Stamp {
                tick: current.tick + 1,
                ..current
            },
            receipts: [None; GRANT],
            unresolved: 2,
            value: Err(Refusal::Ambiguous),
        };
        issued.value = (|| {
            let base = read(BASE);
            issued.receipts[0] = Some(base);
            if base.stamp != current {
                return Err(Refusal::WrongStamp);
            }
            assert_eq!(base.row, BASE);
            let mut lift = self.base.lift([base.value])?;
            assert_eq!(observe(base.row, lift), base.value);
            issued.unresolved = 1;
            let transported = [dot(row, self.columns[0])?, dot(row, self.columns[1])?];
            let mut open = separates(transported)?;
            let extra = match policy {
                Policy::Adaptive if open => EXTRA
                    .iter()
                    .position(|&r| separates(point(r)).expect("bounded read rows")),
                Policy::Fixed(i) => Some(i),
                _ => None,
            };
            if let Some(i) = extra {
                let fragment = read(EXTRA[i]);
                issued.receipts[1] = Some(fragment);
                if fragment.stamp != current {
                    return Err(Refusal::WrongStamp);
                }
                assert_eq!(fragment.row, EXTRA[i]);
                lift = self.pairs[i].lift([base.value, fragment.value])?;
                assert_eq!(observe(base.row, lift), base.value);
                assert_eq!(observe(fragment.row, lift), fragment.value);
                if separates(point(fragment.row))? {
                    issued.unresolved = 0;
                    open = false;
                }
            }
            if open {
                return Err(Refusal::Ambiguous);
            }
            dot(row, self.offset)?
                .try_add(int(lift[0]).try_mul(transported[0])?)?
                .try_add(int(lift[1]).try_mul(transported[1])?)
                .map_err(Into::into)
        })();
        issued
    }
}

// Bounded integer fixture: x advances by one, y doubles until the last
// unseen target, where y doubles plus one. No policy sees this law or change.
fn source(tick: u64) -> [i128; 2] {
    [
        i128::from(tick),
        (1 << tick) + i128::from(tick == TRAIN + CASES.len() as u64),
    ]
}

fn observe([a, b]: Row, [x, y]: [i128; 2]) -> i128 {
    a * x + b * y
}

fn calibrated() -> Result<Model, Refusal> {
    let mut runner = Runner::new(Mode::Full);
    for tick in 0..TRAIN {
        runner.receive(runner.issue()?, tick, point(source(tick)))?;
    }
    Ok(runner
        .active
        .expect("the calibration has a validated full chart"))
}

const Y: Row = [0, 1];
const CASES: [(&str, Row, Fault); 7] = [
    ("invariant next x", BASE, Fault::None),
    ("unresolved next y", Y, Fault::None),
    ("stale extra", Y, Fault::Stale),
    ("foreign calibration", Y, Fault::WrongCalibration),
    ("different units", Y, Fault::WrongUnit),
    ("contradictory extra", Y, Fault::Conflict),
    ("fresh dynamics change", Y, Fault::None),
];

#[derive(Default)]
struct Score {
    reads: usize,
    correct: usize,
    wrong: usize,
    refused: usize,
}

impl Score {
    fn mark(&mut self, acquired: usize, predicted: Option<Q>, actual: Q) -> Option<Q> {
        self.reads += acquired;
        let Some(value) = predicted else {
            self.refused += 1;
            return None;
        };
        let residual = actual - value;
        self.correct += usize::from(residual == int(0));
        self.wrong += usize::from(residual != int(0));
        Some(residual)
    }

    fn print(&self, name: &str) {
        println!(
            "{name}: {} reads, {} correct, {} wrong, {} abstained",
            self.reads, self.correct, self.wrong, self.refused
        );
    }
}

pub(super) fn run() -> Result<(), String> {
    let model = calibrated().map_err(|e| format!("fragment calibration refused: {e:?}"))?;
    let reader = Reader::new(model).map_err(|e| format!("fragment chart refused: {e:?}"))?;
    let mut scores = POLICIES.map(|_| Score::default());
    let mut oracle = Score::default();
    println!(
        "{TRAIN} shared full calibration receipts; then at most {GRANT} scalar reads per arm and tick. Truth and the full-vector oracle are separate from the read grant."
    );
    for (i, (case, row, fault)) in CASES.into_iter().enumerate() {
        let tick = TRAIN + i as u64;
        let stamp = Stamp::count(tick);
        let current = source(tick);
        let issued = POLICIES.map(|(_, policy)| {
            let mut sensor = Sensor {
                stamp,
                hidden: current,
                fault,
                reads: 0,
            };
            reader.issue(stamp, row, policy, |r| sensor.read(r))
        });
        let oracle_value = model
            .predict(point(current))
            .and_then(|p| dot(row, p.expect("full chart")))
            .map_err(|e| format!("oracle arithmetic refused: {e:?}"))?;
        let actual = int(observe(row, source(tick + 1)));
        println!("{case}: target {:?}, row {row:?}", Stamp::count(tick + 1));
        for (((name, _), pending), score) in POLICIES.into_iter().zip(issued).zip(&mut scores) {
            let mut reads = 0;
            print!("  {name}:");
            for receipt in pending.receipts.into_iter().flatten() {
                reads += 1;
                print!(
                    " read {:?} row {:?} = {};",
                    receipt.stamp, receipt.row, receipt.value
                );
            }
            let residual = score.mark(reads, pending.value.as_ref().ok().copied(), actual);
            println!(
                " unresolved={} forecast={:?} at {:?}; original-unit residual={:?}",
                pending.unresolved,
                pending.value.map(Q::parts),
                pending.target,
                residual.map(Q::parts)
            );
        }
        oracle.mark(2, Some(oracle_value), actual);
    }
    for ((name, _), score) in POLICIES.into_iter().zip(scores) {
        score.print(name);
    }
    oracle.print("full-vector oracle");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decision(
        reader: &Reader,
        hidden: [i128; 2],
        target: Row,
        policy: Policy,
        fault: Fault,
    ) -> Issued {
        let stamp = Stamp::count(TRAIN);
        let mut sensor = Sensor {
            stamp,
            hidden,
            fault,
            reads: 0,
        };
        reader.issue(stamp, target, policy, |row| sensor.read(row))
    }

    #[test]
    fn opposite_completions_can_agree_on_x_but_not_on_y() {
        let reader = Reader::new(calibrated().unwrap()).unwrap();
        for (hidden, y) in [([8, 1], 2), ([8, 37], 74)] {
            let x = decision(&reader, hidden, BASE, Policy::Adaptive, Fault::None);
            assert_eq!(x.value, Ok(int(9)));
            assert_eq!(x.unresolved, 1);
            assert!(x.receipts[1].is_none());
            let echo = decision(&reader, hidden, Y, Policy::Fixed(0), Fault::None);
            assert_eq!(echo.value, Err(Refusal::Ambiguous));
            assert_eq!(echo.unresolved, 1);
            let lifted = decision(&reader, hidden, Y, Policy::Adaptive, Fault::None);
            assert_eq!(lifted.value, Ok(int(y)));
            assert_eq!(lifted.unresolved, 0);
        }
    }

    #[test]
    fn bad_extra_cannot_remove_the_original_ambiguity() {
        let reader = Reader::new(calibrated().unwrap()).unwrap();
        for (fault, expected) in [
            (Fault::Stale, Refusal::WrongStamp),
            (Fault::WrongCalibration, Refusal::WrongStamp),
            (Fault::WrongUnit, Refusal::WrongStamp),
            (Fault::Conflict, Refusal::NotInImage),
        ] {
            let bad = decision(&reader, source(TRAIN), Y, Policy::Adaptive, fault);
            assert_eq!(bad.value, Err(expected));
            assert_eq!(bad.unresolved, 1);
            assert!(bad.receipts.iter().all(Option::is_some));
        }
    }

    #[test]
    fn fresh_read_can_refute_a_forecast_from_a_unique_lift() {
        let model = calibrated().unwrap();
        let reader = Reader::new(model).unwrap();
        let stamp = Stamp::count(TRAIN + CASES.len() as u64 - 1);
        let mut sensor = Sensor {
            stamp,
            hidden: source(stamp.tick),
            fault: Fault::None,
            reads: 0,
        };
        let issued = reader.issue(stamp, Y, Policy::Adaptive, |r| sensor.read(r));
        assert_eq!(issued.target.tick, stamp.tick + 1);
        assert_eq!(issued.unresolved, 0);
        let actual = int(observe(Y, source(issued.target.tick)));
        assert_eq!(actual - issued.value.unwrap(), int(1));
    }
}

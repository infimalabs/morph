use super::*;
use crate::{Sample, Session};

pub(super) const PHASE: usize = 32;
pub(super) const HORIZON: usize = 3 * PHASE;
pub(super) const MISSING: usize = 19;
const FIRST_DELAY: usize = 9;
const LATENCY: usize = 2;
const LEVEL: i64 = 4;
const AMPLITUDE: i64 = 12;
const LOW_PRICE: u64 = 1;
const HIGH_PRICE: u64 = 24;
pub(super) const METER: Meter<'static> = Meter {
    source: "arrivals",
    unit: "count",
    cadence: "slot",
    span: 1,
};
const EPOCH: u16 = 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Tape {
    Quiet,
    Change,
    Hidden,
    #[cfg(test)]
    HiddenPrefix,
}

impl Tape {
    pub(super) fn truth(self, target: usize) -> i64 {
        #[cfg(test)]
        if self == Self::HiddenPrefix {
            return if target == MISSING {
                LEVEL + AMPLITUDE
            } else {
                LEVEL
            };
        }
        if self == Self::Hidden && target == PHASE + MISSING {
            LEVEL
        } else if self != Self::Quiet && (PHASE..2 * PHASE).contains(&target) && target % 2 == 1 {
            LEVEL + AMPLITUDE
        } else {
            LEVEL
        }
    }

    pub(super) fn arrival(target: usize) -> Option<usize> {
        match target % PHASE {
            MISSING => None,
            FIRST_DELAY => Some(target + LATENCY),
            slot if slot == PHASE - 1 => Some(target + LATENCY),
            _ => Some(target),
        }
    }

    fn receipt(self, target: usize) -> Option<Receipt> {
        Some(Receipt {
            stamp: Stamp {
                meter: METER,
                epoch: EPOCH,
                target,
            },
            arrival: Self::arrival(target)?,
            value: self.truth(target),
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Tick {
    pub issue: Issued,
    pub retained: usize,
    pub settlements: usize,
    on_time: Option<i64>,
}

pub(super) fn run(
    tape: Tape,
    policy: Policy,
    price: u64,
    len: usize,
    mut record: impl FnMut(Tick),
) -> [usize; KEEP_FOR] {
    let mut desk = Desk::new(policy, price, METER, EPOCH);
    let mut stream = Session::new(METER);
    let mut drained = [0; KEEP_FOR];
    for now in 0..len + KEEP_FOR {
        desk.begin(now);
        let delayed = now
            .checked_sub(LATENCY)
            .filter(|&target| target < len)
            .and_then(|target| tape.receipt(target))
            .filter(|label| label.arrival == now);
        let arrived = usize::from(delayed.is_some_and(|label| desk.receive(label, now)));
        if now >= len {
            drained[now - len] = desk.carry();
            continue;
        }
        let forecast = stream.forecast();
        let issue = desk.issue(
            now,
            Pair {
                persist: forecast.persistence,
                law: forecast.value,
            },
        );
        let retained = desk.carry();
        let on_time = tape.receipt(now).filter(|label| label.arrival == now);
        let settled_now = usize::from(on_time.is_some_and(|label| desk.receive(label, now)));
        let value = on_time.map(|label| label.value);
        record(Tick {
            issue,
            retained,
            settlements: arrived + settled_now,
            on_time: value,
        });
        stream
            .push(Sample {
                meter: METER,
                tick: now,
                value,
            })
            .unwrap();
    }
    drained
}

#[derive(Debug, Default, Eq, PartialEq)]
pub(super) struct Bill {
    pub observed_loss: u64,
    pub oracle_loss: u64,
    pub no_receipt_by_deadline: usize,
    pub missing: usize,
    pub forecasts: u64,
    pub review: u64,
    pub switch: u64,
    pub carry: u64,
}

impl Bill {
    pub(super) fn charge(&mut self, tape: Tape, price: u64, tick: Tick) {
        let loss = self.record(price, tick);
        self.oracle_loss += loss.unwrap_or_else(|| {
            let id = tick.issue.stamp.target;
            self.missing += usize::from(Tape::arrival(id).is_none());
            cost(tick.issue.pair.select(tick.issue.mode), tape.truth(id))
        });
    }

    // The selector can see the receipt and the effort, never the truth tape.
    fn record(&mut self, price: u64, tick: Tick) -> Option<u64> {
        let issued = tick.issue.pair.select(tick.issue.mode);
        let loss = tick.on_time.map(|value| cost(issued, value));
        if let Some(error) = loss {
            self.observed_loss += error;
        } else {
            self.no_receipt_by_deadline += 1;
        }
        self.forecasts += u64::from(issued.is_some()) * POINT;
        self.review += u64::from(tick.issue.reviewed) * price;
        self.switch += u64::from(tick.issue.switched) * SWITCH;
        self.carry += tick.retained as u64 * CARRY;
        loss
    }

    fn effort(&self) -> u64 {
        self.forecasts + self.review + self.switch + self.carry
    }

    pub(super) fn total(&self) -> u64 {
        self.oracle_loss + self.effort()
    }
}

pub(super) fn training_costs(tape: Tape, price: u64) -> impl Iterator<Item = (Policy, u64)> {
    const REVIEW_PERIODS: [usize; 3] = [0, 4, 8];
    [Mode::Persist, Mode::Law]
        .into_iter()
        .flat_map(|mode| REVIEW_PERIODS.map(|period| Policy::Fixed(mode, period)))
        .map(move |policy| {
            let mut bill = Bill::default();
            let drained = run(tape, policy, price, PHASE, |tick| {
                bill.record(price, tick);
            });
            bill.carry += drained.into_iter().sum::<usize>() as u64 * CARRY;
            (policy, bill.observed_loss + bill.effort())
        })
}

pub(super) fn trained(tape: Tape, price: u64) -> Policy {
    training_costs(tape, price)
        .min_by_key(|&(_, cost)| cost)
        .unwrap()
        .0
}

pub(super) fn demo() {
    println!(
        "Per point {POINT}; per retained pair-slot {CARRY}; per switch {SWITCH}. Oracle loss includes late and missing counts hidden from the policies."
    );
    for (tape, price) in [
        (Tape::Quiet, LOW_PRICE),
        (Tape::Change, LOW_PRICE),
        (Tape::Change, HIGH_PRICE),
    ] {
        println!("{tape:?} review_price={price}");
        for policy in [
            Policy::Persist,
            trained(Tape::Quiet, price),
            Policy::Every,
            Policy::Paid,
        ] {
            let mut bills: [Bill; 3] = std::array::from_fn(|_| Bill::default());
            let drained = run(tape, policy, price, HORIZON, |tick| {
                bills[tick.issue.stamp.target / PHASE].charge(tape, price, tick)
            });
            let terminal = drained.into_iter().sum::<usize>() as u64 * CARRY;
            for (phase, bill) in bills.iter().enumerate() {
                println!("  {policy:?} phase={phase} {bill:?} total={}", bill.total());
            }
            println!(
                "  {policy:?} drain={terminal} total={}",
                terminal + bills.iter().map(Bill::total).sum::<u64>()
            );
        }
    }
}

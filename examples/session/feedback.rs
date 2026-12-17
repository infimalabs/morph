//! A paired simulation can score an action that changes the readings.
//! One historical arm cannot supply the other one's outcomes.
use super::{Forecast, Meter, Sample, Session};

const PREFIX: [i64; 3] = [1, 2, 3];
const DISTURBANCE: [i64; 2] = [0, 2];
const FEE: u64 = 2;
const TARGET: i64 = 1;
const THRESHOLD: i64 = 4;

enum Future<'a> {
    Plant { effect: i64, disturbances: [i64; 2] },
    Historical(&'a [i64]),
}

#[derive(Debug, PartialEq, Eq)]
struct Unsupported {
    recorded_ticks: usize,
}

#[derive(Debug, PartialEq, Eq)]
struct Branch {
    receipts: [i64; 2],
    act: bool,
    prediction: Option<i64>,
    residual: Option<u64>,
    tracking: u64,
    fee: u64,
}

impl Branch {
    fn bill(&self) -> u64 {
        self.tracking + self.fee
    }
}

fn loss(receipts: &[i64]) -> u64 {
    receipts.iter().map(|&word| word.abs_diff(TARGET)).sum()
}

fn score(forecast: &Forecast, command: bool, effect: i64, disturbances: [i64; 2]) -> Branch {
    let shift = if command { effect } else { 0 };
    let prediction = forecast.value.map(|word| word - shift);
    let initial = forecast
        .persistence
        .expect("the fixed common prefix has a sample");
    // Both arms receive the same shocks after deciding. The action subtracts once.
    let [first_shock, second_shock] = disturbances;
    let first = initial + (first_shock - shift);
    let receipts = [first, first + second_shock];
    Branch {
        receipts,
        act: command,
        prediction,
        residual: prediction.map(|word| word.abs_diff(receipts[0])),
        tracking: loss(&receipts),
        fee: if command { FEE } else { 0 },
    }
}

fn compare(future: Future<'_>, budget: u64) -> Result<[Branch; 2], Unsupported> {
    let (effect, disturbances) = match future {
        Future::Plant {
            effect,
            disturbances,
        } => (effect, disturbances),
        Future::Historical(words) => {
            return Err(Unsupported {
                recorded_ticks: words.len(),
            });
        }
    };
    let meter = Meter {
        source: "simulated stock",
        unit: "count",
        cadence: "one tick",
        span: 1,
    };
    let mut session = Session::new(meter);
    for (tick, value) in PREFIX.into_iter().enumerate() {
        session
            .push(Sample {
                meter,
                tick,
                value: Some(value),
            })
            .unwrap();
    }
    // Hold and responsive use the same three samples, cutoff and fee schedule.
    // The responsive policy doesn't receive either candidate trajectory or the
    // next shock. Even a correct prediction cannot authorize an over-budget write.
    let forecast = session.forecast();
    let act = budget >= FEE && forecast.value.is_some_and(|word| word >= THRESHOLD);
    Ok([
        score(&forecast, false, effect, disturbances),
        score(&forecast, act, effect, disturbances),
    ])
}

pub(super) fn run() {
    println!(
        "common prefix={PREFIX:?}; cutoff={}; target={TARGET}; one act at fee/budget={FEE}/{FEE}; responsive forecast threshold={THRESHOLD}",
        PREFIX.len()
    );
    for (name, effect) in [("intervention", 2), ("no effect", 0)] {
        let [hold, responsive] = compare(
            Future::Plant {
                effect,
                disturbances: DISTURBANCE,
            },
            FEE,
        )
        .unwrap();
        println!("{name}: shared scorer-only disturbance={DISTURBANCE:?}, effect={effect}");
        for (policy, b) in [("hold", &hold), ("responsive", &responsive)] {
            println!(
                "  {policy}: act={} receipts={:?} first forecast={:?} absolute error={:?}; tracking={} fee={} bill={}",
                b.act,
                b.receipts,
                b.prediction,
                b.residual,
                b.tracking,
                b.fee,
                b.bill()
            );
        }
        println!(
            "  reuse responsive receipts as passive (assumption): hold bill={} responsive bill={}",
            loss(&responsive.receipts),
            responsive.bill()
        );
        println!(
            "  unconditioned passive forecast error on responsive arm={:?} (wrong estimand when the action has an effect)",
            hold.prediction
                .map(|word| word.abs_diff(responsive.receipts[0]))
        );
        if effect != 0 {
            let refused = compare(Future::Historical(&responsive.receipts), FEE).unwrap_err();
            println!(
                "  historical log: {} observed ticks; comparison refused (no alternative trajectory)",
                refused.recorded_ticks
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feedback_reusing_the_acted_arm_reverses_the_policy_ranking() {
        let [hold, act] = compare(
            Future::Plant {
                effect: 2,
                disturbances: DISTURBANCE,
            },
            2,
        )
        .unwrap();
        assert_eq!((hold.receipts, act.receipts), ([3, 5], [1, 3]));
        assert_eq!((hold.prediction, act.prediction), (Some(4), Some(2)));
        assert_eq!((hold.residual, act.residual), (Some(1), Some(1)));
        assert_eq!((hold.tracking, act.tracking, act.fee), (6, 2, 2));
        assert_eq!((hold.bill(), act.bill()), (6, 4));
        assert_eq!(loss(&act.receipts), 2);
        assert!(loss(&act.receipts) < act.bill() && act.bill() < hold.bill());
        assert_eq!(
            compare(Future::Historical(&act.receipts), 2),
            Err(Unsupported { recorded_ticks: 2 })
        );
    }

    #[test]
    fn feedback_without_an_effect_the_same_receipts_are_a_fair_comparison() {
        let [hold, act] = compare(
            Future::Plant {
                effect: 0,
                disturbances: DISTURBANCE,
            },
            2,
        )
        .unwrap();
        assert_eq!((hold.receipts, act.receipts), ([3, 5], [3, 5]));
        assert_eq!(loss(&act.receipts), hold.bill());
        assert_eq!((hold.bill(), act.bill()), (6, 8));
        let [hold, response] = compare(
            Future::Plant {
                effect: 2,
                disturbances: DISTURBANCE,
            },
            1,
        )
        .unwrap();
        assert_eq!(response, hold); // A one-unit budget cannot pay the two-unit fee.
    }
}

use super::{replay::*, *};

fn full(tape: Tape, policy: Policy, price: u64) -> (Vec<Tick>, Bill) {
    let mut trace = Vec::new();
    let mut bill = Bill::default();
    let drain = run(tape, policy, price, HORIZON, |tick| {
        bill.charge(tape, price, tick);
        trace.push(tick);
    });
    bill.carry += drain.into_iter().sum::<usize>() as u64 * CARRY;
    (trace, bill)
}

// Independent closed form for occupancy: at the instant charged on frame n,
// a paired record occupies a slot iff issued and not yet received or expired.
fn independently_bill(tape: Tape, policy: Policy, price: u64, trace: &[Tick]) -> Bill {
    let mut bill = Bill::default();
    for tick in trace {
        let n = tick.issue.stamp.target;
        let target = tape.truth(n);
        let prediction = match tick.issue.mode {
            Mode::Persist => tick.issue.pair.persist,
            Mode::Law => tick.issue.pair.law,
        };
        let loss = match prediction {
            None => 8,
            Some(point) => (i128::from(point) - i128::from(target))
                .unsigned_abs()
                .min(16) as u64,
        };
        match Tape::arrival(n) {
            None => {
                bill.missing += 1;
                bill.no_receipt_by_deadline += 1;
            }
            Some(at) if at == n => bill.observed_loss += loss,
            Some(_) => bill.no_receipt_by_deadline += 1,
        }
        bill.oracle_loss += loss;
        bill.forecasts += u64::from(prediction.is_some()) * POINT;
        bill.review += u64::from(tick.issue.reviewed) * price;
        bill.switch += u64::from(tick.issue.switched) * SWITCH;
        let prior = if n == 0 {
            match policy {
                Policy::Fixed(start, _) => start,
                _ => Mode::Persist,
            }
        } else {
            trace[n - 1].issue.mode
        };
        assert_eq!(tick.issue.switched, prior != tick.issue.mode);
        assert!(!tick.issue.switched || tick.issue.reviewed);
    }
    if !matches!(policy, Policy::Persist | Policy::Fixed(_, 0)) {
        for i in trace
            .iter()
            .map(|tick| tick.issue)
            .filter(|i| i.pair.persist.is_some() && i.pair.law.is_some())
        {
            let target = i.stamp.target;
            let release = Tape::arrival(target).unwrap_or(target + KEEP_FOR);
            bill.carry += (release.saturating_sub(target).max(1)) as u64 * CARRY;
        }
    }
    bill
}

#[test]
fn forecast_review_bills_all_arms_and_the_quiet_losing_control() {
    for (tape, price) in [(Tape::Quiet, 1), (Tape::Change, 1), (Tape::Change, 24)] {
        let fixed = trained(Tape::Quiet, price);
        let policies = [Policy::Persist, fixed, Policy::Every, Policy::Paid];
        let [(persist, baseline), (_, _fixed), (_, every), (paid, tuned)] =
            policies.map(|policy| {
                let (trace, bill) = full(tape, policy, price);
                assert_eq!(bill, independently_bill(tape, policy, price, &trace));
                assert_eq!(bill.missing, HORIZON / PHASE);
                assert_eq!(bill.no_receipt_by_deadline, 3 * bill.missing);
                (trace, bill)
            });
        assert!(
            persist
                .iter()
                .zip(&paid)
                .all(|(a, b)| a.issue.pair == b.issue.pair)
        );
        if tape == Tape::Quiet {
            assert!(tuned.total() > baseline.total());
            assert_eq!(tuned.review, 0);
        } else if price == 1 {
            assert!(
                paid[PHASE..2 * PHASE]
                    .iter()
                    .any(|tick| tick.issue.switched && tick.issue.mode == Mode::Law)
            );
            assert!(tuned.review < every.review);
            assert!(tuned.total() < every.total() && tuned.total() < baseline.total());
        }
    }
}

#[test]
fn forecast_review_training_cannot_charge_hidden_errors() {
    let [quiet, hidden] = [Tape::Quiet, Tape::HiddenPrefix];
    assert_eq!(Tape::arrival(MISSING), None);
    assert!(training_costs(quiet, 1).eq(training_costs(hidden, 1)));
    let fixed = trained(quiet, 1);
    assert_eq!(fixed, trained(hidden, 1));
    let oracle = |tape| {
        let mut bill = Bill::default();
        run(tape, fixed, 1, PHASE, |tick| bill.charge(tape, 1, tick));
        bill.oracle_loss
    };
    assert_ne!(oracle(quiet), oracle(hidden));
}

#[test]
fn forecast_review_cannot_infer_unreceived_errors() {
    let (visible, actual) = full(Tape::Change, Policy::Paid, 1);
    let (indistinguishable, different) = full(Tape::Hidden, Policy::Paid, 1);
    assert_eq!(visible, indistinguishable);
    assert_eq!(actual.observed_loss, different.observed_loss);
    assert_ne!(actual.oracle_loss, different.oracle_loss);
    let target = PHASE + MISSING;
    assert_eq!(Tape::arrival(target), None);
    let Pair {
        persist: Some(p),
        law: Some(l),
    } = visible[target].issue.pair
    else {
        panic!("hidden target must have two frozen predictions");
    };
    let y = Tape::Change.truth(target);
    let z = Tape::Hidden.truth(target);
    assert_ne!(y, z);
    assert_eq!((l, p), (y, z));
}

#[test]
fn forecast_review_settles_each_pair_once_by_its_exact_stamp() {
    let mut desk = Desk::new(Policy::Paid, 1, METER, 1);
    let pair = Pair {
        persist: Some(0),
        law: Some(10),
    };
    let old = desk.issue(0, pair);
    desk.begin(1);
    let newer = desk.issue(1, pair);
    let late = Receipt {
        stamp: old.stamp,
        arrival: 2,
        value: 0,
    };
    assert!(!desk.receive(late, 1));
    assert!(desk.receive(
        Receipt {
            stamp: newer.stamp,
            arrival: 1,
            value: 10
        },
        1
    ));
    desk.begin(2);
    let switched = desk.issue(2, pair);
    assert!(switched.switched && switched.mode == Mode::Law);
    let mut wrong = late;
    wrong.stamp.epoch += 1;
    assert!(!desk.receive(wrong, 2));
    wrong.stamp = late.stamp;
    wrong.stamp.meter.source = "another meter";
    assert!(!desk.receive(wrong, 2));
    assert!(desk.receive(late, 2));
    assert!(!desk.receive(Receipt { value: 10, ..late }, 2));
    desk.begin(3);
    let restored = desk.issue(3, pair);
    assert!(restored.switched && restored.mode == Mode::Persist);
    assert_eq!(
        [old, newer, switched, restored].map(|i| i.pair.select(i.mode)),
        [Some(0), Some(0), Some(10), Some(0)]
    );
    desk.begin(2 + KEEP_FOR);
    assert!(!desk.receive(
        Receipt {
            stamp: switched.stamp,
            arrival: 2 + KEEP_FOR,
            value: 10
        },
        2 + KEEP_FOR
    ));
}

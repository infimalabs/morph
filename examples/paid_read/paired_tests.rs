use super::{replay::play, *};

const HEADER: &str = "desk sealed 20 3 1 1 -\n";

fn case(rows: &str) -> Case {
    input::read(&format!("{HEADER}{rows}"))
        .unwrap()
        .pop()
        .unwrap()
}

#[test]
fn paired_same_single_log_opposite_value() {
    // Uniform slots crossed with two delivery states. The second marginal
    // is also identical; its association with the first is hidden.
    let mut bills = [0; 2];
    let mut hold = 0;
    for age in ["1", "-"] {
        for old in [0, 1] {
            for urgent in [0, 1] {
                let mut logs = Vec::new();
                for (side, bill) in bills.iter_mut().enumerate() {
                    let priority = if (age == "1") == (side == 0) {
                        "2"
                    } else {
                        "-"
                    };
                    let mut row = format!("run pair {age} {priority} -");
                    for i in 0..2 {
                        row.push_str(if old == i { " 16:" } else { " 20:" });
                        row.push_str(if urgent == i { "urgent" } else { "normal" });
                    }
                    let desk = case(&row);
                    let jobs = &desk.trials[0].1;
                    let mut single = Meter::new(2);
                    logs.push(play(&mut single, &desk, Plan::Age, jobs));
                    let mut paired = Meter::new(2);
                    play(&mut paired, &desk, Plan::Pair, jobs);
                    let joint = usize::from(side == 0 && age == "1");
                    assert_eq!(
                        paired.counts[2],
                        Bounds {
                            yes: joint,
                            possible: joint
                        }
                    );
                    assert_eq!(paired.counts[1].yes, usize::from(priority == "2"));
                    let mut ask = Meter::new(2);
                    let answer = play(&mut ask, &desk, Plan::Ask, jobs);
                    *bill += ask.fees
                        + u128::from(answer.review() != (old == urgent)) * u128::from(MISTAKE);
                }
                assert_eq!(logs[0], logs[1]);
                hold += u128::from(old == urgent) * u128::from(MISTAKE);
            }
        }
    }
    assert_eq!(bills, [hold / 2 + 12, hold + 12]);
    assert_eq!(hold, 4 * u128::from(MISTAKE));
}

#[test]
fn paired_credit_and_reserved_second_slot_survive_redelivery() {
    let desk = case("run pair - 2 - 16:normal 20:urgent");
    let clock = desk.desk.clock;
    let jobs = &desk.trials[0].1;
    let mut clean = Meter::new(5);
    let expected = play(&mut clean, &desk, Plan::Pair, jobs);
    let [Some(age), Some(priority)] = expected.slots else {
        panic!("pair must survive age timeout")
    };
    let mut before = Meter::new(5);
    before.open(Plan::Pair);
    before.accept(age, 1);
    assert_eq!((before.remaining, before.bank), (3, 0));
    let mut restored = before.clone();
    restored.accept(age, 1);
    assert_eq!(
        restored.pending.unwrap().priority_at(clock),
        Some(clock.epoch + SECOND)
    );
    restored.accept(priority, 1);
    restored.accept(priority, 1);
    assert_eq!(restored.close(), expected);
    restored.accept(priority, 1);
    assert_eq!(restored, clean);
    // Credit grants just one on the next request. The whole pair is refused.
    assert_eq!(clean.open(Plan::Pair), Plan::Skip);
    assert_eq!(restored.open(Plan::Pair), Plan::Skip);
    restored.accept(age, 1);
    assert_eq!(clean.close(), restored.close());
    for plan in [Plan::Pair, Plan::Pair, Plan::Age] {
        assert_eq!(
            play(&mut clean, &desk, plan, jobs),
            play(&mut restored, &desk, plan, jobs)
        );
        assert_eq!(clean, restored);
    }
    assert_eq!((clean.remaining, clean.fees), (0, 5));
    assert_eq!(clean.counts[2].possible, 2);
    assert!(!expected.review()); // quiet: two fees over skipping
}

#[test]
fn paired_counts_do_not_invent_unattempted_slots() {
    for (plan, lags, yes, possible) in [
        (Plan::Pair, "1 2", 1, 1),
        (Plan::Pair, "1 3", 0, 0),
        (Plan::Early, "1 3", 0, 1),
        (Plan::Pair, "1 1@19", 0, 0),
        (Plan::Ask, "2 1", 0, 0),
        (Plan::Age, "1 -", 0, 1),
        (Plan::Skip, "- -", 0, 1),
    ] {
        let desk = case(&format!("run pair {lags} - 16:urgent 20:normal"));
        let mut meter = Meter::new(2);
        let order = play(&mut meter, &desk, plan, &desk.trials[0].1);
        assert_eq!(meter.counts[2], Bounds { yes, possible });
        if plan == Plan::Ask {
            assert_eq!((meter.fees, meter.remaining), (1, 1));
            assert_eq!(
                meter.counts[1],
                Bounds {
                    yes: 0,
                    possible: 1
                }
            );
        }
        assert_eq!(order.review(), yes == 1 || plan == Plan::Early);
    }
}

use super::{replay::*, *};

fn read_case(text: &str) -> Case {
    input::read(text).unwrap().pop().unwrap()
}

fn literal_ports(case: &Case, jobs: &Snapshot, order: Order, bill: &mut Bill) -> (u64, [bool; 2]) {
    let clock = case.desk.clock;
    let mut used = 0;
    let mut delivered = [false; 2];
    for (p, receipt) in order.slots.into_iter().enumerate() {
        let tried = if p == 0 {
            order.plan != Plan::Skip
        } else {
            order.plan == Plan::Pair || (order.plan == Plan::Ask && delivered[0])
        };
        assert_eq!(receipt.is_some(), tried);
        let Some(receipt) = receipt else { continue };
        used += 1;
        let issued = clock.epoch + p as Tick;
        let raw = jobs.ports[p].map(|(lag, stamp)| (issued + lag, stamp));
        let due = if p == 0 {
            clock.epoch + 1
        } else {
            clock.deadline
        };
        delivered[p] = raw.is_some_and(|(at, stamp)| at <= due && stamp == clock.epoch);
        let answer = if p == 0 {
            jobs.jobs
                .iter()
                .position(|job| clock.epoch - job.submitted >= 4)
        } else {
            jobs.jobs.iter().position(|job| job.urgent)
        };
        let expected = match raw {
            None => ResultAtCut::Missing,
            Some((at, _)) if at > due => ResultAtCut::Late,
            Some((_, stamp)) if stamp != clock.epoch => ResultAtCut::Stale,
            Some(_) => ResultAtCut::Fresh(Mark::Slot(answer)),
        };
        assert_eq!(
            receipt,
            Receipt {
                id: order.id,
                tap: [Tap::Age, Tap::Priority][p],
                issue: issued,
                arrival: raw.map(|(at, _)| at),
                result: expected
            }
        );
        bill.arrivals += usize::from(raw.is_some());
        bill.late += usize::from(matches!(expected, ResultAtCut::Late));
        bill.fees += u128::from(case.desk.fees[p].unwrap());
    }
    (used, delivered)
}

fn literal(case: &Case, attempts: &[(Plan, Order)], cap: u64, rule: Rule) -> Bill {
    let mut balance = 0;
    let mut left = cap;
    let mut bill = Bill::default();
    let mut label_ticks = BTreeMap::new();
    let mut window = BTreeMap::new();
    let learning = matches!(rule, Rule::Causal | Rule::Matched | Rule::Reuse);
    let mut ask = learning || matches!(rule, Rule::Trained | Rule::Patrol);
    let clock = case.desk.clock;
    for (index, ((_, jobs), &(want, actual))) in case.trials.iter().zip(attempts).enumerate() {
        let id = index + 1;
        if let Some(labels) = label_ticks.remove(&id) {
            for (key, slots) in labels {
                window.insert(key, slots);
                bill.reviews += 1;
            }
        }
        let reserved = match want {
            Plan::Skip => 0,
            Plan::Age => 1,
            _ => 2,
        };
        let block = (index / 8) % 4;
        let polling = [block * 2, block * 2 + 1].contains(&(index % 8));
        if learning && !polling && jobs.jobs.len() == 2 {
            if window.len() >= 4 {
                let value: i32 = window
                    .values()
                    .rev()
                    .take(4)
                    .map(|&(a, b)| 4 * i32::from(a && b) - i32::from(a))
                    .sum();
                let next = value > 4;
                bill.switches += u128::from(next != ask);
                ask = next;
            }
            assert_eq!(want, if ask { Plan::Ask } else { Plan::Skip });
        }
        balance += if index.is_multiple_of(2) { 2 } else { 1 };
        let survey = want == Plan::Pair;
        let plan = if jobs.jobs.len() != 2 || reserved > left.min(balance) {
            Plan::Skip
        } else if survey && matches!(rule, Rule::Matched | Rule::Reuse) {
            Plan::Ask
        } else {
            want
        };
        assert_eq!((actual.id, actual.plan), (id, plan));
        let (used, delivered) = literal_ports(case, jobs, actual, &mut bill);
        if survey && used == 1 {
            bill.canceled_surveys += 1;
        }
        // Count the compulsory reservation on the matched shadow budget;
        // the physical fee ledger counts only actual reads.
        let debit = if survey && used == 1 && rule == Rule::Matched {
            bill.withheld += 1;
            2
        } else {
            used
        };
        balance -= debit;
        left -= debit;
        bill.attempts += used;
        let good = jobs
            .jobs
            .iter()
            .any(|j| j.urgent && clock.epoch - j.submitted >= 4);
        let action = delivered[0] && delivered[1] && good;
        assert_eq!(actual.review(), action);
        bill.mistakes += u64::from(action != good);
        if survey && plan != Plan::Skip {
            let due = id + if index.is_multiple_of(2) { 3 } else { 1 };
            label_ticks
                .entry(due)
                .or_insert_with(Vec::new)
                .push((id, (delivered[0], delivered[1])));
        }
    }
    bill.drain_audits = label_ticks.values().map(Vec::len).sum();
    bill.reviews += bill.drain_audits as u128;
    bill
}

#[test]
fn paired_tune_uses_only_settled_issued_pairs_through_drain() -> Result<(), Box<dyn Error>> {
    for tape in [Tape::Change, Tape::Quiet, Tape::Shuffled] {
        let case = read_case(&fixture(tape));
        let mut costs = Vec::new();
        for rule in RULES {
            let mut ledger = Vec::new();
            let bill = play(&case, CAP, rule, &mut io::sink(), |want, order| {
                ledger.push((want, order))
            })?;
            assert_eq!(
                bill,
                literal(&case, &ledger, CAP, rule),
                "{tape:?} {rule:?}"
            );
            if matches!(tape, Tape::Change) && rule == Rule::Causal {
                let plan = |range: std::ops::Range<usize>, expected| {
                    ledger[range].iter().any(|&(want, _)| want == expected)
                };
                assert!(plan(0..32, Plan::Ask));
                assert!(plan(48..64, Plan::Skip));
                assert!(plan(80..96, Plan::Ask));
                assert!(bill.switches >= 2);
                assert_eq!(bill.drain_audits, 2);
            }
            costs.push(bill.total());
        }
        if matches!(tape, Tape::Quiet) {
            assert!(costs[Rule::Trained as usize] < costs[Rule::Causal as usize]);
        }
        if matches!(tape, Tape::Change | Tape::Shuffled) {
            assert!(costs[Rule::Hold as usize] < costs[Rule::Causal as usize]);
        }
        println!("{tape:?} totals {costs:?}");
    }
    Ok(())
}

#[test]
fn paired_tune_restarts_mid_issue_and_accepts_each_late_label_once() {
    let case = read_case(&fixture(Tape::Change));
    let clock = case.desk.clock;
    let mut live = Tuner::new(5, clock.epoch, true);
    assert_eq!(live.open(Plan::Pair, Rule::Causal), Plan::Pair);
    let jobs = &case.trials[0].1;
    let age = read(jobs, clock, 1, Tap::Age, clock.epoch);
    let priority = read(jobs, clock, 1, Tap::Priority, clock.epoch + 1);
    live.meter.accept(age, 1);
    let mut resumed = live.clone();
    resumed.meter.accept(age, 1);
    live.meter.accept(priority, 1);
    resumed.meter.accept(priority, 1);
    let closed = live.close();
    assert_eq!(closed, resumed.close());
    let older = closed.1.unwrap();
    for desk in [&mut live, &mut resumed] {
        assert_eq!(desk.open(Plan::Skip, Rule::Causal), Plan::Skip);
        assert_eq!(desk.close().1, None);
        assert_eq!(desk.open(Plan::Pair, Rule::Causal), Plan::Pair);
        desk.meter.issue(&case.desk, &case.trials[1].1);
        let (_, later) = desk.close();
        let later = later.unwrap();
        assert!(!desk.settle(Audit {
            epoch: clock.epoch - 1,
            ..later
        }));
        assert!(desk.settle(later));
        assert!(desk.settle(older));
        assert!(!desk.settle(later));
        assert!(!desk.settle(Audit { id: 2, ..older }));
    }
    assert_eq!(live, resumed);
    assert_eq!((live.meter.fees, live.reviews), (4, 2));
    assert_eq!(live.choose(Rule::Causal, 1, [1, 1]), Plan::Skip);
    assert_eq!(resumed.choose(Rule::Causal, 2, [1, 1]), Plan::Ask);
    assert_eq!(resumed.open(Plan::Ask, Rule::Causal), Plan::Skip); // one funded slot remains
}

#[test]
fn paired_tune_training_and_live_orders_agree_at_the_cut() {
    for (ports, oldest, delivered, first, both) in [
        ("- 1", 16, false, false, false),
        ("1 -", 16, true, true, false),
        ("1 1", 16, true, true, true),
        ("1 1", 20, true, false, false),
        ("1@19 1", 16, false, false, false),
        ("2 1", 16, false, false, false),
        ("1 1@19", 16, true, true, false),
        ("1 2", 16, true, true, false),
    ] {
        let row = format!("{ports} - {oldest}:urgent 20:normal");
        let case = read_case(&format!(
            "desk profile 20 2 1 1 -\ntrain 1 {row}\nrun r {row}"
        ));
        assert_eq!(trained(&case, [1, 1]), both);
        let jobs = &case.trials[0].1;
        let mut desk = Tuner::new(2, case.desk.clock.epoch, false);
        desk.open(Plan::Pair, Rule::Matched);
        desk.meter.issue(&case.desk, jobs);
        let (order, audit) = desk.close();
        literal_ports(&case, jobs, order, &mut Bill::default());
        assert_eq!(order.slots[1].is_some(), delivered);
        assert_eq!(order.review(), both);
        assert_eq!(audit.unwrap().signal, Signal { first, both });
    }
}

#[test]
fn paired_tune_literal_price_profiles_split_only_live_history() {
    // Axis fees in twelfths include every intercept for a four-label window.
    const WINDOWS: usize = 3usize.pow(4);
    let profiles: [Vec<bool>; WINDOWS] = std::array::from_fn(|window| {
        let labels = [27, 9, 3, 1].map(|place| window / place % 3);
        (0..=48)
            .flat_map(|fee| [[fee, 0], [0, fee]])
            .map(|[u, v]| labels.iter().map(|&n| [0, -v, 48 - v][n] - u).sum::<i32>() > 0)
            .collect()
    });
    for (horizon, expected) in [11, 26, 48, 73, 73].into_iter().enumerate() {
        let observe = |window| {
            (0..=horizon)
                .map(|n| 3usize.pow(n as u32))
                .flat_map(|k| (0..k).map(move |next| (window * k + next) % WINDOWS))
                .map(|w| &profiles[w])
                .collect::<Vec<_>>()
        };
        assert_eq!(
            (0..WINDOWS).map(observe).collect::<BTreeSet<_>>().len(),
            expected
        );
        assert_eq!(observe(0), observe(27)); // The oldest first-only label expires unseen.
        if horizon > 0 {
            assert_ne!(observe(2), observe(54)); // Same totals; only the older joint label expires.
        }
    }
}

#[test]
fn paired_tune_charges_equality_and_abstains_outside_count() -> Result<(), Box<dyn Error>> {
    assert!(!profitable(8, 4, 3, [1, 1]));
    assert!(profitable(8, 4, 4, [1, 1]));
    assert!(!profitable(8, 4, 4, [1, 2]));
    let outside = read_case("desk test 20 2 1 1 -\nrun unlike 1 1 - 16:urgent");
    let bill = play(
        &outside,
        CAP,
        Rule::Causal,
        &mut io::sink(),
        |want, order| {
            assert_eq!(
                (want, order.plan, order.slots),
                (Plan::Skip, Plan::Skip, [None; 2])
            );
        },
    )?;
    assert_eq!(
        bill,
        Bill {
            mistakes: 1,
            ..Bill::default()
        }
    );
    Ok(())
}

#[path = "paired_contingent_tests.rs"]
mod contingent;

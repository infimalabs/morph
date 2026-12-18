use super::*;

#[test]
fn paired_tune_matched_preserves_the_audit_stream_and_verdicts() -> io::Result<()> {
    for tape in [Tape::Change, Tape::Quiet, Tape::Shuffled] {
        let case = read_case(&fixture(tape));
        for cap in [0, 1, 3, 31, CAP] {
            let run = |rule| -> io::Result<_> {
                let mut journal = Vec::new();
                let mut trace = Vec::new();
                let bill = play(&case, cap, rule, &mut trace, |want, order| {
                    journal.push((want, order));
                })?;
                assert_eq!(bill, literal(&case, &journal, cap, rule));
                let audits: Vec<_> = String::from_utf8(trace)
                    .unwrap()
                    .lines()
                    .filter(|line| line.starts_with("audit at row"))
                    .map(str::to_owned)
                    .collect();
                Ok((bill, journal, audits))
            };
            let (paid, pairs, original) = run(Rule::Causal)?;
            let (saved, asks, replacement) = run(Rule::Matched)?;
            assert_eq!(original, replacement);
            let mut canceled = 0;
            for ((a, pair), (b, ask)) in pairs.into_iter().zip(asks) {
                assert_eq!(a, b);
                assert_eq!(pair.slots[0], ask.slots[0]);
                assert_eq!(pair.review(), ask.review());
                if pair.plan == Plan::Pair && ask.slots[1].is_none() {
                    assert!(pair.slots[1].is_some());
                    canceled += 1;
                } else {
                    assert_eq!(pair.slots[1], ask.slots[1]);
                }
            }
            assert_eq!(
                (saved.withheld, saved.canceled_surveys),
                (canceled, canceled)
            );
            assert_eq!(paid.attempts, saved.attempts + canceled);
            assert_eq!(paid.total() - saved.total(), u128::from(canceled));
            assert_eq!(
                (paid.switches, paid.reviews),
                (saved.switches, saved.reviews)
            );
        }
    }
    Ok(())
}

#[test]
fn paired_tune_cancellation_identifies_both_not_priority() {
    for age in ["-", "3", "1@19"] {
        let run = |priority, rule| {
            let case = read_case(&format!(
                "desk fork 20 2 1 1 -\nrun r {age} {priority} - 16:urgent 20:normal"
            ));
            let mut desk = Tuner::new(2, case.desk.clock.epoch, true);
            desk.open(Plan::Pair, rule);
            issue(&mut desk, &case, &case.trials[0].1, [1, 1]);
            let result = desk.close();
            (desk, result)
        };
        let (desk, observation) = run("1", Rule::Matched);
        assert_eq!((desk.clone(), observation), run("-", Rule::Matched));
        assert_eq!(
            desk.meter.counts[1],
            Bounds {
                yes: 0,
                possible: 1
            }
        );
        assert_eq!(
            desk.meter.counts[2],
            Bounds {
                yes: 0,
                possible: 0
            }
        );
        assert_eq!(run("1", Rule::Causal).0.meter.counts[1].yes, 1);
        assert_eq!(run("-", Rule::Causal).0.meter.counts[1].possible, 0);
    }
}

#[test]
fn paired_tune_reuse_can_spend_the_last_slot_and_lose() -> io::Result<()> {
    let case = read_case(
        "desk tight 20 2 1 1 -\nrun a - 1 - 16:normal 20:urgent\nrun b 1 1 - 16:normal 20:urgent",
    );
    let run = |rule| play(&case, 3, rule, &mut io::sink(), |_, _| {});
    let reuse = run(Rule::Reuse)?;
    assert_eq!(
        (reuse.attempts, reuse.drain_audits, reuse.mistakes),
        (3, 2, 0)
    );
    assert_eq!(reuse.total(), 5);
    assert_eq!(run(Rule::Matched)?.total(), 2);
    assert_eq!(run(Rule::Causal)?.total(), 3);
    assert_eq!(run(Rule::Hold)?.total(), 0);
    let mut live = Tuner::new(3, case.desk.clock.epoch, false);
    live.open(Plan::Pair, Rule::Reuse);
    issue(&mut live, &case, &case.trials[0].1, [1, 1]);
    let first = live.close().1.unwrap();
    assert_eq!((live.meter.remaining, live.meter.bank), (2, 1));
    let mut resumed = live.clone();
    for desk in [&mut live, &mut resumed] {
        assert_eq!(desk.open(Plan::Pair, Rule::Reuse), Plan::Ask);
        issue(desk, &case, &case.trials[1].1, [1, 1]);
        let second = desk.close().1.unwrap();
        assert_eq!(desk.meter.remaining, 0);
        assert_eq!(mature(desk, 3, vec![second], &mut io::sink())?, 1);
        assert_eq!(mature(desk, 4, vec![first], &mut io::sink())?, 1);
        assert_eq!(mature(desk, 5, vec![second], &mut io::sink())?, 0);
        assert_eq!(desk.open(Plan::Pair, Rule::Reuse), Plan::Skip);
        assert!(desk.close().1.is_none());
        assert_eq!((desk.meter.fees, desk.reviews), (3, 2));
    }
    assert_eq!(live, resumed);
    Ok(())
}

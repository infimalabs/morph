use super::*;

#[test]
fn dated_loan_two_pins_match_every_permitted_release_pair() {
    let mut tape = tape::parse("return 5 4\n2 1 A 1 1 0 1 0\n2 2 A 1 1 0 1 0").unwrap();
    let limits = || (1..=3).flat_map(|busy| (0..=2).map(move |lag| (busy, lag)));
    for first in limits() {
        for second in limits() {
            for (job, (busy, lag)) in tape.jobs.iter_mut().zip([first, second]) {
                job.bounds = Bounds {
                    busy: Some(busy),
                    lag: Some(lag),
                };
            }
            for deadline in 3..=7 {
                tape.deadline = deadline;
                let mut always_safe = true;
                let mut starts_both = true;
                for (b, l) in limits().filter(|&(b, l)| b <= first.0 && l <= first.1) {
                    for (c, d) in limits().filter(|&(c, d)| c <= second.0 && d <= second.1) {
                        tape.jobs[0].busy = b;
                        tape.jobs[0].lag = l;
                        tape.jobs[1].busy = c;
                        tape.jobs[1].lag = d;
                        // Literal occupied ticks: neither A seat can be removed early.
                        let free = (3..).find(|&t| t >= 2 + b + l && t >= 2 + c + d).unwrap();
                        always_safe &= free <= deadline;
                        assert_eq!(
                            play(&tape, Rule::AdmitAll, true).returned,
                            Return::Installed(free)
                        );
                        let dated = play(&tape, Rule::Dated, true);
                        starts_both &= dated.jobs.iter().all(|j| j.start == Some(2));
                        assert!(matches!(dated.returned, Return::Installed(at) if at <= deadline));
                        if dated.jobs[0].start.is_none() {
                            assert_eq!(dated.jobs[1].start, None); // FIFO, even if the tail fits.
                        }
                    }
                }
                assert_eq!(starts_both, always_safe, "{first:?} {second:?} {deadline}");
            }
        }
    }
}

#[test]
fn dated_loan_identical_decisions_distinct_receipts() {
    let mut tape = tape::parse("return 4 4\n2 1 A 3 2 1 2 0").unwrap();
    let early = play(&tape, Rule::Dated, true);
    assert_eq!(early.jobs[0].start, None);
    assert_eq!(
        play(&tape, Rule::AdmitAll, true).returned,
        Return::Installed(4)
    );
    tape.jobs[0].lag = 1;
    assert_eq!(play(&tape, Rule::Dated, true), early);
    assert_eq!(
        play(&tape, Rule::AdmitAll, true).returned,
        Return::Installed(5)
    );
    tape.jobs[0].bounds.lag = Some(0); // A declared deadline is not a release.
    let breach = play(&tape, Rule::Dated, true);
    assert_eq!(breach.returned, Return::Installed(5));
    assert_eq!(breach.committed, 0);
    assert_eq!(breach.jobs[0].ack, Some(5));
    for (busy, lag) in [(None, Some(0)), (Some(2), None)] {
        tape.jobs[0].bounds = Bounds { busy, lag };
        assert_eq!(play(&tape, Rule::Dated, true), early);
    }
    tape.cap = 3;
    let refused = play(&tape, Rule::Dated, true);
    assert_eq!(refused.returned, Return::Refused(4));
    assert_eq!(refused.changes, [0; 3]);
    assert_eq!(refused.jobs[0].ack, Some(5)); // Still served on the old allocation.
}

#[test]
fn dated_loan_restart_rejects_wrong_epoch_and_reused_id() {
    let mut desk = Desk::new(Policy::Install);
    for total in [1, 2, 4] {
        replay::apply(&mut desk, Decision::Supply(total), OPENING, |_| {});
    }
    for id in [17, 19] {
        desk.release(2, id, Crew::A, 1, &mut |_| {});
    }
    assert_eq!(
        replay::receipt(&mut desk, 1, 17),
        Note::Completed(17, Crew::A, 1)
    );
    desk = desk.step(3, Event::Restart(2), |_| {});
    for (epoch, id) in [(1, 19), (2, 17)] {
        assert!(matches!(
            replay::receipt(&mut desk, epoch, id),
            Note::Rejected(..)
        ));
        assert_eq!(
            supply_leg(desk.saved.installed, OPENING, desk.busy, 0..=4),
            Decision::Pinned([1, 0])
        );
    }
    assert_eq!(
        replay::receipt(&mut desk, 2, 19),
        Note::Completed(19, Crew::A, 1)
    );
    assert_eq!(
        supply_leg(desk.saved.installed, OPENING, desk.busy, 0..=4),
        Decision::Supply(2)
    );
}

#[test]
fn dated_loan_serves_b_without_holding_a_past_return() {
    let tape = tape::parse(tape::DEMO).unwrap();
    for (rule, at, committed, wait, drain) in [
        (Rule::AdmitAll, 6, 6, 0, 6),
        (Rule::Drain, 6, 0, 15, 7),
        (Rule::BlockA, 3, 1, 2, 6),
        (Rule::Dated, 5, 6, 2, 6),
        (Rule::Transfer, 2, 1, 0, 6),
    ] {
        let out = play(&tape, rule, true);
        assert_eq!(out, play(&tape, rule, false));
        assert_eq!(out.returned, Return::Installed(at));
        assert_eq!(
            (out.committed, out.wait, out.drain),
            (committed, wait, drain),
            "{rule:?}"
        );
        assert_eq!(
            out.changes,
            if rule == Rule::Transfer {
                [0, 0, 1]
            } else {
                [2, 2, 0]
            }
        );
        assert_eq!(out.loan_ticks, at - 2);
        if rule == Rule::Dated {
            assert_eq!(
                out.jobs.iter().map(|j| j.ack).collect::<Vec<_>>(),
                [Some(6), Some(5), Some(3), Some(3), None]
            );
            assert_eq!(out.cost(&tape), 4 + 6 + 2 + 4 + 5 * 8);
        }
    }
    let quiet = tape::parse("return 5 4\n2 1 B 1 ? ? 1 0").unwrap();
    let direct = play(&quiet, Rule::Transfer, true);
    let dated = play(&quiet, Rule::Dated, true);
    assert_eq!(direct.jobs, dated.jobs);
    assert!(direct.cost(&quiet) < dated.cost(&quiet));
}

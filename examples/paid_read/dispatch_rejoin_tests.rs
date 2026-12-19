use super::super::tests::ledger;
use super::replay::{Policy, admit, overlap, play, release};
use super::*;

fn check(trace: &[[Tick; 2]], jobs: &[Job], first_a: bool, trial: Trial) {
    let (expected, _) = ledger::<END>(
        ALTERNATES[usize::from(!first_a)],
        trial,
        usize::from(!first_a),
        |t| if t == 0 { jobs } else { &[] },
        |_, r| r,
    );
    for ([live, base], tick) in trace.iter().zip(&expected[END - trace.len()..]) {
        assert_eq!(live.observed, tick.observed);
        assert_eq!(live.delivered, tick.delivered);
        assert_eq!(base.observed.sent, tick.observed.sent);
        assert_eq!(base.delivered, tick.delivered);
        if trial == Trial::Never {
            assert_eq!(live.credit, tick.credit);
            assert_eq!(base.credit, tick.credit);
            assert_eq!(base.observed, tick.observed);
        }
    }
}

fn fork(first_a: bool) -> Pair {
    let start = if first_a { Credit::EVEN } else { LOW };
    let tape = ALTERNATES[usize::from(!first_a)];
    let mut p = Pair::new(start);
    check(
        &p.phase(tape, Trial::Side),
        &burst(0, !first_a),
        first_a,
        Trial::Side,
    );
    assert_eq!(p.live.desk.credit, start);
    assert_ne!(p.live.desk.credit, p.comparator.desk.credit);
    assert_eq!(p.excess(), FEE as i64);
    p
}

#[test]
fn dispatch_rejoin_matches_literal_fifo_in_both_directions_and_after_restart() {
    for first_a in [true, false] {
        let mut p = fork(first_a);
        p.bridge_start(false);
        let ticket = agree(true, None, [&p]).unwrap();
        let mut no_restart = p.clone();
        let resumed = p.bridge_finish(Some(ticket), true);
        assert_eq!(resumed, no_restart.bridge_finish(Some(ticket), false));
        check(&resumed, &bridge_jobs(), !first_a, Trial::Never);
        assert_eq!(p.live.desk.credit, p.comparator.desk.credit);
        check(
            &p.phase(EARLY_A, Trial::Never),
            &burst(0, false),
            first_a,
            Trial::Never,
        );
        assert_eq!(p.excess(), FEE as i64);
    }
}

#[test]
fn dispatch_rejoin_refuses_an_unmatched_queue_flight_or_comparator() {
    let (mut a, mut b) = (fork(true), fork(false));
    a.bridge_start(false);
    b.bridge_start(false);
    assert_eq!(agree(false, None, [&a]), Err(Refusal::Denied));
    assert_eq!(agree(true, None, [&a, &b]), Err(Refusal::Disagree));

    let mut single = fork(true);
    single.bridge_start(true);
    assert_eq!(agree(true, None, [&single]), Err(Refusal::NoTie));
    let send = a
        .live
        .step_with(EARLY_A, Trial::Never, REPLY_TICK, &[], |_| Some(false));
    assert_eq!(send.observed.sent.unwrap().id, 1);
    // The remaining live B head matches the next ordinary B, but an extra
    // earlier A packet is now in flight and the queue is not the same.
    assert_eq!(a.live.desk.lanes[1].front().map(|job| job.id), Some(2));
    assert_eq!(
        a.comparator.desk.lanes[1].front().map(|job| job.id),
        Some(2)
    );
    assert_eq!(agree(true, Some(ACK), [&a]), Err(Refusal::Outstanding));
    assert!(agree(true, Some(ACK), [&b]).is_ok());
    let mut flight = b.clone();
    flight.comparator.desk.receive(ACK);
    assert_eq!(flight.live.desk.lanes, flight.comparator.desk.lanes);
    assert_eq!(flight.live.desk.credit, b.live.desk.credit);
    assert_eq!(flight.comparator.desk.credit, b.comparator.desk.credit);
    for settles in [None, Some(REPLY_TICK), Some(ACK)] {
        assert_eq!(agree(true, settles, [&flight]), Err(Refusal::Outstanding));
    }
    b.bridge_finish(None, false);
    assert_ne!(b.live.desk.credit, b.comparator.desk.credit);
}

#[test]
fn dispatch_rejoin_requotes_remaining_exposure_without_refunding_the_fork() {
    let changed = ALTERNATES[1];
    let repaired = play(Policy::Rejoin, false, true, 1, true, changed);
    assert_eq!(
        repaired,
        play(Policy::Rejoin, false, true, 1, false, changed)
    );
    assert!(repaired.alignment.is_ok() && repaired.bought);
    assert_eq!(
        (
            repaired.fallback,
            repaired.proposal,
            repaired.effort,
            repaired.peak,
            repaired.excess
        ),
        (5, 7, 3, 7, -5)
    );
    let wait = play(Policy::SameShare, false, true, 1, false, changed);
    assert!(!wait.bought);
    assert_eq!(wait.proposal, 17);
    let fixed = play(Policy::FixedLast, false, true, 1, false, changed);
    assert!(fixed.excess < repaired.excess);
    for tape in ALTERNATES {
        let run = play(Policy::Rejoin, false, true, 1, true, tape);
        assert!(run.bought && run.peak <= repaired.proposal);
    }
    // The actual no-rejoin miss occurs on the A-tight continuation;
    // selection didn't see either the hidden deadline or absent reply.
    let missing = ALTERNATES[2];
    let wait = play(Policy::SameShare, false, true, 1, true, missing);
    let repaired = play(Policy::Rejoin, false, true, 1, true, missing);
    assert_eq!((wait.peak, wait.excess), (14, 14));
    assert_eq!((repaired.peak, repaired.excess), (7, 7));
    for (quiet, right, cost, reason) in [
        (true, true, 1, Some(Refusal::NoTie)),
        (false, false, 1, Some(Refusal::Denied)),
        (false, true, 7, None),
    ] {
        let refused = play(Policy::Rejoin, quiet, right, cost, true, changed);
        assert_eq!(refused.alignment.err(), reason);
        assert!(!refused.bought);
        assert!(refused.applied.is_none());
    }
}

fn two_burst_excess(lanes: [bool; 2], repair: bool, advisory: bool, cap: i64) -> Option<i64> {
    match (lanes, repair, advisory) {
        ([true, false], false, _) => Some(-(2 * MISS as i64 - FEE as i64)),
        ([false, true], _, false) => Some(if repair { 4 } else { cap }),
        _ => None,
    }
}

#[test]
fn dispatch_rejoin_prices_the_first_commitment_before_the_old_delivery() {
    const SPAN: usize = 1 + 3 * 3 + ACK;
    for (second, third, rights, advisory, projected, cap) in [
        (3, false, &[true][..], false, false, 4),
        (3, false, &[false][..], false, false, 14),
        (3, false, &[true, false][..], false, false, 14),
        (3, false, &[true, false][..], true, false, 2),
        (4, false, &[true][..], false, false, 4),
        (3, true, &[true][..], false, false, 14),
        (3, true, &[true, false][..], false, false, 26),
        (4, true, &[true][..], false, false, 4),
        (3, false, &[true][..], false, true, 4),
        (3, false, &[true, false][..], true, true, 2),
        (3, true, &[true][..], false, true, 4),
        (3, true, &[true, false][..], false, true, 26),
    ] {
        if second == 3 && !third {
            assert_eq!(admit(rights, advisory, projected, cap), (cap, Trial::Side));
            assert_eq!(
                admit(rights, advisory, projected, cap - 1),
                (cap, Trial::Never)
            );
        }
        let mut peak = 0;
        for last in [false, true].into_iter().take(if third { 2 } else { 1 }) {
            let tail = &std::slice::from_ref(&last)[..usize::from(third)];
            for &right in rights {
                for first in [EARLY_A, EARLY_B] {
                    let forks = overlap(first, right, advisory, true, second, projected, tail);
                    assert_eq!(
                        forks,
                        overlap(first, right, advisory, false, second, projected, tail)
                    );
                    let repair =
                        right && !advisory && (projected || second == 4 || !first.urgent_b);
                    for (i, fork) in forks.iter().enumerate() {
                        let now = [0, second, second + 3];
                        let jobs = std::array::from_fn::<_, 3, _>(|group| {
                            let tight = [first.urgent_b, i == 1, last][group];
                            release(now[group], group, tight)
                        });
                        let releases = |t| match now.iter().position(|&at| at == t) {
                            Some(group) if group < 2 || third => &jobs[group][..],
                            _ => &[],
                        };
                        let (live, _) = ledger::<SPAN>(first, Trial::Side, A, releases, |t, r| {
                            if t == second + 1 && repair {
                                Some(true)
                            } else {
                                r.filter(|&b| !advisory || b)
                            }
                        });
                        let (base, _) =
                            ledger::<SPAN>(first, Trial::Never, A, releases, |_, _| None);
                        let excess = |t: usize| {
                            live[t].bill.cost() - base[t].bill.cost()
                                + if repair && t >= second { 2 } else { 0 }
                        };
                        let worst = (0..fork.trace.len()).map(excess).max().unwrap();
                        assert_eq!(fork.ticket.map(|t| t.packet.id), repair.then_some(5));
                        assert_eq!(fork.sealed, excess(second));
                        assert_eq!(fork.peak, worst);
                        for (t, pair) in fork.trace.iter().enumerate() {
                            assert_eq!((&pair[0], &pair[1]), (&live[t], &base[t]));
                        }
                        peak = peak.max(worst);
                        assert_eq!(base[3].bill.misses, 0);
                        assert_eq!(base[4].bill.misses, usize::from(first.urgent_b));
                        assert_eq!(live[4].bill.misses, 0);
                        assert_eq!(live[4].delivered == base[4].delivered, !first.urgent_b);
                        if repair && first.urgent_b {
                            let before = second == 3;
                            assert_eq!(
                                (fork.sealed, fork.peak),
                                if before { (4, 4) } else { (-8, 2) }
                            );
                        }
                        if !third
                            && second == 3
                            && let Some(expected) =
                                two_burst_excess([first.urgent_b, i == 1], repair, advisory, cap)
                        {
                            assert_eq!(excess(fork.trace.len() - 1), expected);
                        }
                    }
                }
            }
        }
        assert_eq!(peak, cap);
    }
}

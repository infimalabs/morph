use super::super::tests::ledger;
use super::replay::{Policy, admit, overlap, play};
use super::*;

fn check(trace: &[[Tick; 2]], jobs: &[Job], first_a: bool, trial: Trial) {
    let (expected, _) = ledger(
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
        let ticket = agree(true, [&p]).unwrap();
        let mut no_restart = p.clone();
        let resumed = p.bridge_finish::<{ END - 1 }>(Some(ticket), true);
        assert_eq!(resumed, no_restart.bridge_finish(Some(ticket), false));
        let mut jobs = burst(0, false);
        for job in &mut jobs[1..] {
            job.due = END - 1;
        }
        check(&resumed, &jobs, !first_a, Trial::Never);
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
    assert_eq!(agree(false, [&a]), Err(Refusal::Denied));
    assert_eq!(agree(true, [&a, &b]), Err(Refusal::Disagree));

    let mut single = fork(true);
    single.bridge_start(true);
    assert_eq!(agree(true, [&single]), Err(Refusal::NoTie));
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
    assert!(!same_pending(&a.live, &a.comparator));
    assert_eq!(agree(true, [&a]), Err(Refusal::Outstanding));
    let mut flight = b.clone();
    flight.comparator.desk.receive(ACK);
    assert_eq!(flight.live.desk.lanes, flight.comparator.desk.lanes);
    assert_eq!(agree(true, [&flight]), Err(Refusal::Outstanding));
    b.bridge_finish::<{ END - 1 }>(None, false);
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

#[test]
fn dispatch_rejoin_prices_the_first_commitment_before_the_old_delivery() {
    for (rights, advisory, cap) in [
        (&[true][..], false, 4),
        (&[false], false, 14),
        (&[true, false], false, 14),
        (&[true, false], true, 2),
    ] {
        assert_eq!(admit(rights, advisory, cap), (cap, Trial::Side));
        assert_eq!(admit(rights, advisory, cap - 1), (cap, Trial::Never));
        let mut peak = 0;
        for &right in rights {
            for first in [EARLY_A, EARLY_B] {
                let forks = overlap(first, right, advisory, true);
                assert_eq!(forks, overlap(first, right, advisory, false));
                for (i, fork) in forks.iter().enumerate() {
                    let repair = right && !advisory && !first.urgent_b;
                    assert_eq!(fork.ticket.map(|t| t.packet.id), repair.then_some(5));
                    assert_eq!(fork.sealed, if repair { 4 } else { 2 });
                    let old = burst(0, first.urgent_b);
                    let mut new = burst(3, i == 1);
                    for (id, job) in (3..).zip(&mut new) {
                        job.id = id;
                    }
                    let releases = |t| match t {
                        0 => &old[..],
                        3 => &new[..],
                        _ => &[],
                    };
                    let (live, _) = ledger(first, Trial::Side, A, releases, |t, reply| match t {
                        1 if advisory && !first.urgent_b => None,
                        4 if repair => Some(true),
                        _ => reply,
                    });
                    let (base, _) = ledger(first, Trial::Never, A, releases, |_, _| None);
                    let mut worst = 0;
                    for (t, pair) in fork.prefix.iter().chain(&fork.suffix).enumerate() {
                        assert_eq!((&pair[0], &pair[1]), (&live[t], &base[t]));
                        let misses = live[t].bill.misses as i64 - base[t].bill.misses as i64;
                        let excess = 2 + 12 * misses + if repair && t >= 3 { 2 } else { 0 };
                        worst = worst.max(excess);
                    }
                    assert_eq!(worst, fork.peak);
                    peak = peak.max(worst);
                    assert_eq!(base[3].bill.misses, 0);
                    assert_eq!(base[4].bill.misses, usize::from(first.urgent_b));
                    assert_eq!(live[4].bill.misses, 0);
                    assert_eq!(live[4].delivered == base[4].delivered, !first.urgent_b);
                    let excess = live[END - 1].bill.cost() - base[END - 1].bill.cost();
                    if i == 0 && first.urgent_b {
                        assert_eq!(excess, -22);
                    } else if !first.urgent_b && i == 1 {
                        assert_eq!(excess, if advisory || repair { 2 } else { 14 });
                    }
                }
            }
        }
        assert_eq!(peak, cap);
    }
}

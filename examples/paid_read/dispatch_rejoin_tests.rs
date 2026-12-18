use super::replay::{Policy, play};
use super::*;

fn literal(mut lanes: [VecDeque<Job>; 2], mut first_a: bool, force_b: Option<bool>) -> Vec<Job> {
    let mut order = Vec::new();
    let mut force = force_b;
    loop {
        let lane = match (lanes[0].front(), lanes[1].front()) {
            (None, None) => return order,
            (Some(_), None) => 0,
            (None, Some(_)) => 1,
            (Some(a), Some(_)) if a.express => 0,
            (Some(_), Some(_)) => match force.take() {
                Some(b) => usize::from(b),
                None => {
                    let lane = usize::from(!first_a);
                    first_a = !first_a;
                    lane
                }
            },
        };
        order.push(lanes[lane].pop_front().unwrap());
    }
}

fn check(trace: &[[Tick; 2]], start: usize, orders: [&[Job]; 2]) {
    for (arm, order) in orders.into_iter().enumerate() {
        for (offset, pair) in trace.iter().enumerate() {
            let tick = &pair[arm];
            let now = start + offset;
            assert_eq!(
                tick.observed.sent,
                order.get(now).copied().map(Packet::from)
            );
            assert_eq!(
                tick.delivered,
                now.checked_sub(ACK).and_then(|i| order.get(i)).copied()
            );
            let ack = tick
                .observed
                .receipts
                .iter()
                .find_map(|receipt| match receipt {
                    Receipt::Ack {
                        id,
                        delivered,
                        late,
                    } => Some((*id, *delivered, *late)),
                    Receipt::Probe(_) => None,
                });
            assert_eq!(ack, tick.delivered.map(|job| (job.id, now, now > job.due)));
        }
    }
}

fn opening(jobs: [Job; 3]) -> [VecDeque<Job>; 2] {
    [
        VecDeque::from([jobs[0], jobs[1]]),
        VecDeque::from([jobs[2]]),
    ]
}

fn fork(first_a: bool) -> Pair {
    let start = if first_a { Credit::EVEN } else { LOW };
    let tape = ALTERNATES[usize::from(!first_a)];
    let mut p = Pair::new(start);
    let expected = literal(opening(burst(0, !first_a)), first_a, None);
    check(&p.phase(tape, Trial::Side), 0, [&expected, &expected]);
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
        let resumed = p.bridge_finish(Some(ticket), true);
        assert_eq!(resumed, no_restart.bridge_finish(Some(ticket), false));
        let mut jobs = burst(0, false);
        for job in &mut jobs[1..] {
            job.due = END - 1;
        }
        let expected = literal(opening(jobs), !first_a, None);
        check(&resumed, REPLY_TICK, [&expected, &expected]);
        assert_eq!(p.live.desk.credit, p.comparator.desk.credit);
        let next = literal(opening(burst(0, false)), first_a, None);
        check(&p.phase(BASE, Trial::Never), 0, [&next, &next]);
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
        .step_with(BASE, Trial::Never, REPLY_TICK, &[], Some(false));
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
    assert!(!wait.bought && wait.proposal > repaired.proposal);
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

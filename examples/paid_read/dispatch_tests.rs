use super::*;
use replay::{BURSTS, OPENING, play};

fn tick(desk: &mut Desk, t: usize, urgent_b: bool) -> Events {
    if t.is_multiple_of(ROUND) {
        desk.step(t, &burst(t, urgent_b), None)
    } else {
        desk.step(t, &[], None)
    }
}

// The second ordinary half grant goes to B, leaving A late. Both sensors
// therefore want the same read when the next burst arrives.
fn opening(rule: Rule) -> Desk {
    let mut desk = Desk::new(rule);
    for t in 0..2 * ROUND {
        assert!(!tick(&mut desk, t, false).requested);
    }
    desk
}

#[test]
fn dispatch_slot_changes_both_the_bill_and_the_next_quote() {
    let t = 2 * ROUND;
    let [side, shared, half] = [Rule::Side, Rule::Shared, Rule::Half].map(|rule| {
        let mut desk = opening(rule);
        std::array::from_fn::<_, { ROUND + 1 }, _>(|i| tick(&mut desk, t + i, true))
    });
    assert!(side[0].requested && shared[0].requested);
    assert_eq!(side[1].answer, shared[1].answer);
    assert_eq!(side[0].sent, half[0].sent);
    assert_eq!(shared[0].sent, None);
    assert_eq!(side[1].sent, Some(burst(t, true)[2]));
    assert_eq!(half[1].sent, Some(burst(t, true)[1]));
    let literal = |events: &[Events]| {
        let mut cost = 0;
        for (i, e) in events[..ROUND].iter().enumerate() {
            if e.requested {
                cost += FEE;
            }
            if let Some(job) = e.accepted {
                cost += i - ACK;
                if t + i > job.due {
                    cost += MISS;
                }
            }
        }
        cost
    };
    assert!(literal(&side) < literal(&half) && literal(&half) < literal(&shared));
    // Scoring shared from the side channel's frozen successes would skip a read.
    assert_eq!(side[ROUND].quote, Some(0));
    assert_eq!(shared[ROUND].quote, Some(MISS));
    assert!(!side[ROUND].requested && shared[ROUND].requested);
}

#[test]
fn dispatch_rejects_revoked_and_old_answers_without_recalling_a_send() {
    let t = 2 * ROUND;
    let [express, a, b] = burst(t, true);
    let mut desk = opening(Rule::Side);
    assert_eq!(tick(&mut desk, t, true).sent, Some(express));
    assert_eq!(desk.cancel(express.id), None);
    assert_eq!(desk.accept(t, express.id), None);
    assert_eq!(desk.accept(t + ACK, b.id), None);
    let mut stale = desk.clone();
    stale.pending.as_mut().unwrap().sampled -= ROUND;
    let stale_event = stale.step(t + 1, &[], None);
    assert!(!stale_event.applied);
    assert_eq!(stale_event.sent, Some(a));

    let revoked = desk.step(t + 1, &[], Some(b.id));
    assert_eq!(revoked.cancelled, Some(b.id));
    assert!(!revoked.applied);
    assert_eq!(revoked.sent, Some(a));
    assert_eq!(desk.step(t + 2, &[], None).accepted, Some(express));
    assert_eq!(desk.accept(t + ACK, express.id), None);
    assert_eq!(desk.step(t + 3, &[], None).accepted, Some(a));
    assert_eq!(desk.step(t + 4, &[], None), Events::default());
    assert_eq!(desk.receiver, [None; ACK]);
    assert!(desk.lanes.iter().all(VecDeque::is_empty));
}

#[test]
fn dispatch_restart_preserves_the_live_slots_and_next_half_grant() {
    let mut live = Desk::new(Rule::Side);
    let start = (OPENING + 2) * ROUND;
    for t in 0..=start {
        tick(&mut live, t, t >= OPENING * ROUND);
    }
    assert!(live.pending.is_some());
    assert_eq!(
        live.receiver[start % ACK],
        Some((start + ACK, burst(start, true)[0]))
    );
    let mut resumed = Desk {
        rule: live.rule,
        lanes: live.lanes.clone(),
        credit: Credit::from_bits(live.credit.bits()),
        receiver: live.receiver,
        pending: live.pending,
        missed: live.missed,
    };
    let mut reset = resumed.clone();
    reset.credit = Credit::EVEN;
    for t in start + 1..start + 2 * ROUND {
        let expected = tick(&mut live, t, true);
        assert_eq!(tick(&mut resumed, t, true), expected);
        let erased = tick(&mut reset, t, true);
        if t == start + ROUND + 1 {
            assert_eq!(expected.sent, Some(burst(t - 1, true)[2]));
            assert_eq!(erased.sent, Some(burst(t - 1, true)[1]));
        }
    }
    assert_eq!(live, resumed);
}

#[test]
fn dispatch_reconciles_each_phase_against_the_input_and_wire() {
    let [fifo, earliest, half, side, shared] = [
        Rule::Fifo,
        Rule::Earliest,
        Rule::Half,
        Rule::Side,
        Rule::Shared,
    ]
    .map(|rule| play(rule, false));
    for (i, rounds) in BURSTS.into_iter().enumerate() {
        assert_eq!(earliest[i].hits, 3 * rounds);
        assert_eq!(fifo[i].hits, (if i == 1 { 2 } else { 3 }) * rounds);
        if i == 0 {
            assert_eq!(side[i], half[i]);
            assert_eq!(shared[i], half[i]);
        } else {
            assert!(side[i].bill() < half[i].bill());
            assert!(half[i].bill() < shared[i].bill());
        }
        for arm in [&fifo, &earliest, &half, &side, &shared] {
            let score = arm[i];
            assert_eq!(score.sends, 3 * rounds);
            assert_eq!(score.messages, 2 * (score.reads + score.sends));
        }
    }
}

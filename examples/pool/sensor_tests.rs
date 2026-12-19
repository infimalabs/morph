use super::*;
use crate::control::Signal;

#[test]
fn bottleneck_identical_windows_need_both_fresh_bits_and_can_still_alias() {
    let cases = family();
    for (i, case) in cases.iter().enumerate() {
        let trace = Trace::new(
            i >= 3,
            if i == 6 { 3 } else { i % 3 + 1 },
            if i == 6 { 1 } else { 3 },
        );
        let load = trace.load(1);
        let mut pool = Pool::new(Arm::AddOne, 1);
        for t in 0..ISSUE {
            let due = (t == 2 * WINDOW).then_some(Signal::default());
            assert_eq!(pool.tick(&load, None), (due, 1));
        }
        assert_eq!(pool.live, 1);
        assert_eq!(pool.window, Signal::default());
        assert_eq!(
            pool.tick(&load, None),
            (Some(Signal { waste: 2, waits: 0 }), 2)
        );
        assert_eq!(pool.past, [Signal::default()]);
        let bills = match i {
            2 => (12, 15), // no funds: both miss
            5 => (12, 7),  // only the extra worker makes the deadline
            _ => (4, 7),
        };
        assert_eq!((case.hold, case.add), bills);
    }
    let both = Port::Queue as u8 | Port::Funds as u8;
    for mask in 0..=ALL {
        assert_eq!(sufficient(&cases[..6], mask), mask & both == both);
        assert!(!sufficient(&cases, mask));
    }
    assert_eq!(cases[5].flags, cases[6].flags);
    assert_eq!(cheapest(&cases[..6]), Some(both));
    assert_eq!(cheapest(&cases), None);
}

#[test]
fn bottleneck_only_matching_replies_arriving_by_issue_count() {
    let trace = Trace::new(true, 3, 3);
    let load = trace.load(1);
    let pool = prefix(&load);
    let stamp = Stamp {
        epoch: 7,
        observed: ISSUE - 1,
        command: 91,
    };
    let queue = pool.sample(&load, stamp, Port::Queue, ISSUE - 1);
    let funds = pool.sample(&load, stamp, Port::Funds, ISSUE);
    let both = Port::Queue as u8 | Port::Funds as u8;
    let read_pair = |replies: &[Reply]| read(stamp, ISSUE, both, replies);
    assert_eq!(read_pair(&[funds, queue]), Some(both));
    assert_eq!(read_pair(&[queue, queue, funds]), Some(both));
    assert_eq!(read_pair(&[queue, queue]), None);
    assert_eq!(read_pair(&[]), None);
    assert_eq!(
        read_pair(&[
            queue,
            Reply {
                arrival: ISSUE + 1,
                ..funds
            }
        ]),
        None
    );
    assert_eq!(
        read_pair(&[
            queue,
            funds,
            Reply {
                yes: false,
                ..funds
            }
        ]),
        None
    );
    for wrong in [
        Stamp {
            command: 90,
            ..stamp
        },
        Stamp { epoch: 6, ..stamp },
        Stamp {
            observed: ISSUE - 2,
            ..stamp
        },
        Stamp {
            observed: DEADLINE,
            ..stamp
        },
    ] {
        let foreign = Reply {
            stamp: wrong,
            ..funds
        };
        assert_eq!(read_pair(&[queue, foreign]), None);
        assert_eq!(read_pair(&[foreign, funds, queue]), Some(both));
    }
}

// Hand ledger after each tick. Counts of released jobs include those already done.
// released, queued, warming, idle ready, busy, reserved, bank, paid, spilled, completed, denied
fn ledger(pool: &Pool, load: &Load) -> [u64; 11] {
    let released = load.calls.iter().filter(|c| c.released < pool.now).count();
    let mut counts = [0; 3];
    for worker in pool.workers {
        match worker {
            Worker::Off => (),
            Worker::Warming(_) => counts[0] += 1,
            Worker::Ready => counts[1] += 1,
            Worker::Busy { .. } => counts[2] += 1,
        }
    }
    let row = &pool.row;
    [
        released as u64,
        (released - pool.issued) as u64,
        counts[0],
        counts[1],
        counts[2],
        pool.reserved,
        row.bank,
        row.spent,
        row.waste,
        row.completed as u64,
        row.waits as u64,
    ]
}

#[test]
fn bottleneck_a_queued_job_is_not_a_denied_worker_tick() {
    for funded in [false, true] {
        let trace = Trace::new(funded, 3, 3);
        let load = trace.load(1);
        let mut pool = Pool::new(Arm::AddOne, 1);
        let bank = if funded { 4 } else { 2 };
        for t in 0..END {
            pool.tick(&load, (t == END - 1).then_some(1));
            let expected = match t {
                0..8 => [0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0],
                8 => [1, 0, 0, 0, 1, 2, 4, 0, 2, 0, 0],
                9..23 => [1, 0, 0, 1, 0, 0, bank, 2, 2, 1, 0],
                23 => [3, 1, 0, 0, 1, 2, bank, 2, 2, 1, 0],
                24 => [3, 1, 1, 0, 1, 2, bank, 2, 2, 1, 0],
                25 if funded => [3, 0, 0, 0, 2, 4, 4, 2, 2, 1, 0],
                25 => [3, 1, 0, 1, 1, 2, 2, 2, 2, 1, 1],
                26 if funded => [3, 0, 0, 2, 0, 0, 4, 4, 2, 3, 0],
                26 => [3, 0, 0, 1, 1, 2, 3, 3, 2, 2, 1],
                27 if funded => [3, 0, 0, 1, 0, 0, 4, 4, 2, 3, 0],
                27 => [3, 0, 0, 1, 0, 0, 2, 4, 2, 3, 1],
                _ => unreachable!(),
            };
            assert_eq!(ledger(&pool, &load), expected, "funded={funded} tick={t}");
        }
    }
}

#[test]
fn bottleneck_restart_preserves_pending_start_and_delayed_denial() {
    let trace = Trace::new(false, 3, 3);
    let mut rates = [0; 5 * WINDOW + 1];
    rates[..END].copy_from_slice(&trace.rates);
    let load = Load {
        rates: &rates,
        ..trace.load(1)
    };
    let mut uninterrupted = prefix(&load);
    uninterrupted.tick(&load, None);
    let mut resumed = uninterrupted.clone();
    assert_eq!(ledger(&resumed, &load)[2], 1);
    for t in ISSUE + 1..rates.len() {
        let command = uninterrupted.tick(&load, None);
        assert_eq!(resumed.tick(&load, None), command);
        assert_eq!(ledger(&resumed, &load), ledger(&uninterrupted, &load));
        if t == 5 * WINDOW {
            assert_eq!(command, (Some(Signal { waste: 0, waits: 1 }), 1));
        }
    }
    assert_eq!(resumed.row, super::super::replay(&load, Arm::AddOne, 1));

    let trace = Trace::new(true, 3, 3);
    for warm in [0, 1] {
        let load = trace.load(warm);
        let mut pool = prefix(&load);
        pool.tick(&load, None);
        assert_eq!(pool.live, 2);
        assert_eq!(pool.row.busy, 2 - warm);
        assert_eq!(pool.issued, 3 - warm);
    }
}

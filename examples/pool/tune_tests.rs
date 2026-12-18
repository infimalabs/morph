use super::*;
use cli::{Tape, fixture, replay};

const FIRST: usize = 2 * WINDOW + 1;
const READY: usize = FIRST + WARM;

fn burst(duration: usize) -> Tape {
    let mut text = "4\n".repeat(2 * WINDOW);
    text.push_str(&format!("4 24 2 {duration} 2\n"));
    text.push_str(&"4\n".repeat(2 * WINDOW + 2));
    Tape::parse(&text).unwrap()
}

#[test]
fn worker_tune_waits_for_the_matching_service() {
    let tape = burst(1);
    let load = tape.load();
    let mut run = Run::new(Rule::Gated);
    for _ in 0..FIRST {
        run.step(&load);
    }
    assert_eq!(run.pool.live, 1);
    assert_eq!(run.policy.target, 2);
    run.step(&load);
    let trial = Trial {
        command: FIRST,
        slot: 1,
    };
    assert_eq!(run.policy.pending, Some(trial));
    assert!(matches!(run.pool.workers[1], Worker::Warming(READY)));
    let mut resumed = run.clone();
    for stale in [
        Trial {
            command: 9,
            ..trial
        },
        Trial { slot: 0, ..trial },
    ] {
        resumed.policy.finish(stale, false);
        assert_eq!(resumed.policy, run.policy);
    }
    for t in FIRST + 1..load.rates.len() {
        run.step(&load);
        resumed.step(&load);
        if t == READY {
            assert_eq!((run.pool.row.busy, run.pool.reserved), (2, 8));
            assert_eq!(run.policy.pending, Some(trial));
        }
        if t == READY + 1 {
            assert_eq!(run.pool.row.completed, 1);
            assert_eq!(run.policy.pending, None);
            resumed.policy.finish(trial, false); // duplicate cannot reverse a kept change
            assert_eq!(resumed.policy.target, 2);
        }
        assert_eq!(resumed.policy, run.policy);
        assert_eq!(resumed.pool.row, run.pool.row);
    }
    assert_eq!(resumed.drain(&load), run.drain(&load));
}

#[test]
fn worker_tune_timeout_does_not_revoke_a_busy_reservation() {
    // Both jobs finish on tick 40, after the trial expires.
    const FINISH: usize = 40;
    let tape = burst(FINISH - READY);
    let load = tape.load();
    let mut run = Run::new(Rule::Gated);
    for _ in 0..load.rates.len() {
        run.step(&load);
    }
    assert_eq!(run.policy.target, 1);
    assert_eq!(run.pool.live, 2);
    assert_eq!(run.pool.reserved, 8);
    let out = run.drain(&load);
    assert_eq!((out.row.completed, out.row.spent, out.row.busy), (2, 4, 0));
    assert_eq!((out.ticks, out.bill.needless), (FINISH + 1, 1));
    assert_eq!(out.bill.busy, 44);
}

#[test]
fn worker_tune_refusal_is_not_a_negative_bit() {
    let mut policy = Policy::new(Rule::Gated);
    policy.target = 2;
    let denial = Signal { waits: 1, waste: 0 };
    policy.review(FIRST, denial, || None);
    assert_eq!((policy.target, policy.reads), (2, 3));
    policy.review(FIRST + WINDOW, denial, || Some(Port::Ready as u8));
    assert_eq!((policy.target, policy.reads), (1, 6));
}

#[test]
fn worker_tune_restart_while_denied_reconciles_terminal_release() {
    let tape = Tape::parse("4 3 2\n0 1 4\n0\n0\n").unwrap();
    let load = tape.load();
    let mut run = Run::new(Rule::Gated);
    for _ in 0..4 {
        run.step(&load);
    }
    assert_eq!((run.pool.row.bank, run.pool.row.waits), (2, 1));
    let out = run.clone().drain(&load);
    assert_eq!(out, replay(&load, Rule::Gated, false));
    assert_eq!((out.blocked, out.bill.timely), (1, 1));
    // Three busy ticks, idle denial, release, spending, one missed deadline.
    assert_eq!(out.bill.loss, 6 + 1 + 1 + 1 + 2 + 32);

    let tape = Tape::parse("0 1 4\n4\n").unwrap();
    let load = tape.load();
    let mut run = Run::new(Rule::Gated);
    run.step(&load);
    let mut resumed = run.clone();
    resumed.step(&load);
    let out = resumed.drain(&load);
    assert_eq!(out, replay(&load, Rule::Gated, false));
    assert_eq!(
        (out.horizon.busy, out.row.completed, out.row.bank),
        (1, 1, 0)
    );
}

#[test]
fn worker_tune_prices_each_policy_on_its_own_tape() {
    for name in ["quiet", "load", "rate", "return", "shuffled"] {
        let tape = fixture(name);
        let load = tape.load();
        let hold = replay(&load, Rule::Hold, false);
        if name == "quiet" {
            assert_eq!((hold.bill.timely, hold.bill.loss), (24, 217));
        }
        for rule in [Rule::Prefix, Rule::AddOne, Rule::Fresh, Rule::Gated] {
            let out = replay(&load, rule, false);
            assert_eq!(out.row.completed + out.blocked, load.calls.len());
            assert_eq!(
                out.row.spent + out.row.bank + out.row.waste,
                load.rates.iter().sum()
            );
            if name == "quiet" {
                assert!(hold.bill.loss < out.bill.loss);
            }
        }
    }
    for bad in ["", "1 2", "4 0 2", "4 1 5", "65"] {
        assert!(Tape::parse(bad).is_err());
    }
}

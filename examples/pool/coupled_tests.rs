use super::*;
use score::{Trace, fixture, score};

fn replay(tape: &Tape, rule: Rule, offset: usize) -> Run {
    let mut run = Run::new(tape, rule);
    run.finish(tape, offset);
    run
}

#[test]
fn single_branch_matches_the_original_fifo_tick_for_tick() {
    let mut tape = fixture(Trace::Single);
    for (id, job) in tape.jobs.iter_mut().enumerate() {
        job.call.duration = 1 + id % 4;
    }
    tape.rates.fill(1);
    let calls: Vec<_> = tape.jobs.iter().map(|j| j.call).collect();
    let load = Load {
        calls: &calls,
        ..tape.load()
    };
    let mut original = Pool::new(Arm::Fixed, START);
    let mut run = Run::new(&tape, Rule::Fixed);
    for _ in &tape.rates {
        original.tick(&load, None);
        run.step(&tape, 0);
        assert_eq!(run.pool.row, original.row);
        assert_eq!(run.pool.issued, original.issued);
    }
    run.finish(&tape, 0);
    assert_eq!(score(&tape, &run).stranded, 0);
}

#[test]
fn a_delivered_split_moves_the_first_free_slot_not_a_busy_one() {
    let tape = fixture(Trace::Reverse);
    let fixed = replay(&tape, Rule::Fixed, 0);
    let both = replay(&tape, Rule::Both, 0);
    let offset = replay(&tape, Rule::Both, 1);
    assert_eq!(fixed.ticks[..LAG], both.ticks[..LAG]);
    assert_eq!(fixed.ticks[LAG].report.units, [0, 1]);
    assert_eq!(both.ticks[LAG].report.units, [1, 0]);
    assert_eq!(both.ticks[LAG].starts[1], Some(2));
    assert_eq!(offset.ticks[LAG], fixed.ticks[LAG]);
    assert_eq!(both.ticks[SLOW].warm, 1);
    assert!(!both.ticks[SLOW].report.installed);
    for run in [&both, &offset, &fixed] {
        for tick in &run.ticks[..tape.rates.len()] {
            let units = tick.report.units;
            if units.iter().sum::<usize>() >= 2 {
                assert!(units.into_iter().all(|n| n > 0));
            }
        }
    }
}

#[test]
fn restart_keeps_funded_jobs_and_in_flight_observations() {
    for trace in [Trace::Quiet, Trace::Starve, Trace::Reverse] {
        let tape = fixture(trace);
        for rule in score::ARMS {
            for offset in [0, 1] {
                let mut run = Run::new(&tape, rule);
                for _ in 0..=SLOW {
                    run.step(&tape, offset);
                }
                let mut resumed = run.clone();
                resumed.finish(&tape, offset);
                let full = replay(&tape, rule, offset);
                assert_eq!(resumed.ticks, full.ticks);
                let bill = score(&tape, &full);
                assert_eq!(score(&tape, &resumed), bill);
                if matches!(trace, Trace::Starve) {
                    assert_eq!(bill.refused, 1);
                    assert!(bill.blocked > 0);
                    let covered = (0..2).all(|q| {
                        let offered = tape.jobs.iter().filter(|j| j.eligible && j.queue == q);
                        bill.misses[q] < offered.count()
                    });
                    assert_eq!(bill.safe, covered);
                }
            }
        }
    }
}

#[test]
fn one_funded_start_cannot_meet_two_service_floors() {
    let mut tape = fixture(Trace::Starve);
    tape.rates.fill(0);
    tape.rates[0] = RESERVE;
    let run = replay(&tape, Rule::Both, 0);
    let bill = score(&tape, &run);
    assert_eq!(run.pool.row.completed, 1);
    assert!(!bill.safe);
    assert_eq!(bill.blocked, tape.jobs.len() - 2);
}

#[test]
fn quiet_reviews_buy_no_deadlines() {
    let tape = fixture(Trace::Quiet);
    let fixed = score(&tape, &replay(&tape, Rule::Fixed, 0));
    let both = score(&tape, &replay(&tape, Rule::Both, 0));
    assert_eq!(fixed.misses, [0, 0]);
    assert_eq!(fixed.misses, both.misses);
    assert!(both.loss > fixed.loss);
}

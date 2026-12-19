//! Schedule the next review from the result of the current one, not future demand.
use super::daily::{BASE, Case, history};
use super::throttle::{STATIONS, band};
use crate::carried::cost;
use crate::{DAY, Did, MOVES, Pool, WARM};
use std::ops::Range;

const MEMORY: usize = 240;
const GAPS: [usize; 5] = [1, 5, 15, 60, 240];

#[path = "clock_retune.rs"]
pub(crate) mod retune;

fn backoff_gap(gap: usize, changed: bool) -> usize {
    if changed { 1 } else { (2 * gap).min(MEMORY) }
}

#[derive(Clone, Copy)]
enum Clock {
    Hold(u64),
    Once,
    Fixed(usize),
    Backoff,
}

#[derive(Default)]
struct Bill {
    did: Did,
    served: u64,
    first: u64,
    inner: usize,
    outer: usize,
    changes: usize,
}

fn run(case: &Case, mut pool: Pool, range: Range<usize>, clock: Clock) -> Bill {
    let opening = pool.held;
    let mut bill = Bill::default();
    let mut spare = BASE.slack;
    let mut due = range.start.max(1);
    let mut gap = 1;
    if let Clock::Hold(held) = clock {
        bill.changes = usize::from(spare != held);
        spare = held;
    }
    let end = range.end;
    for t in range.start.. {
        if t >= end && pool.waiting == 0 {
            break;
        }
        if t < end && t == due && !matches!(clock, Clock::Hold(_)) {
            let winner = case.winner(t, MEMORY);
            let changed = winner != spare;
            bill.inner += 1;
            bill.changes += usize::from(changed);
            gap = match clock {
                Clock::Once => end - t,
                Clock::Fixed(g) => g,
                Clock::Backoff => {
                    bill.outer += 1;
                    backoff_gap(gap, changed)
                }
                Clock::Hold(_) => unreachable!(),
            };
            due = t + gap;
            spare = winner;
        }
        if t == range.start {
            bill.first = spare;
        }
        let jobs = if t < end { case.jobs[t] } else { 0 };
        let ready_work = pool.waiting + jobs;
        pool.minute(band(spare), case.warm, t as u64, jobs, &mut bill.did);
        bill.served += ready_work - pool.waiting;
    }
    // Release every remaining worker: all arms end with zero jobs and zero crew.
    bill.did.stopped += u128::from(pool.held);
    assert_eq!(bill.did.stopped, u128::from(opening) + bill.did.started);
    bill
}

pub(crate) fn print() -> Result<(), String> {
    let jobs = crate::google_minutes()?;
    let helios = super::reserves::helios()?;
    println!(
        "trace warm move trained-gap policy first served paid waited moved changes inner outer choose-wait bill-at-1 bill-at-2"
    );
    recording("Google", &jobs);
    recording("Helios", &helios);
    Ok(())
}

fn recording(trace: &str, jobs: &[u64]) {
    let split = 3 * DAY;
    assert_eq!(jobs.len(), 7 * DAY);
    for warm in WARM {
        let prefix = history(jobs, warm);
        let mut entry = Pool::default();
        for (t, &n) in jobs[..split].iter().enumerate() {
            entry.minute(band(BASE.slack), warm, t as u64, n, &mut Did::default());
        }
        let work = entry.waiting + jobs[split..].iter().sum::<u64>();
        for price in MOVES {
            let case = Case {
                jobs,
                warm,
                price,
                wait_price: 1,
                prefix: &prefix,
            };
            let score = |case: &Case, clock| {
                let bill = run(case, entry.clone(), split..jobs.len(), clock);
                assert_eq!(bill.served, work);
                bill
            };
            // Train the original controls only at the original waiting price.
            let best = |clock| {
                let train = run(&case, Pool::default(), 0..split, clock);
                cost(train.did, price.into())
            };
            let gap = GAPS
                .into_iter()
                .min_by_key(|&g| best(Clock::Fixed(g)))
                .unwrap();
            let held = STATIONS
                .into_iter()
                .min_by_key(|&s| best(Clock::Hold(s)))
                .unwrap();
            let show = |name: &str, wait: u64, bill: &Bill| {
                let d = bill.did;
                let total = cost(d, price.into());
                println!(
                    "{trace} {warm} {price} {gap} {name} {} {} {} {} {} {} {} {} {wait} {total} {}",
                    bill.first,
                    bill.served,
                    d.paid,
                    d.waited,
                    d.moved(),
                    bill.changes,
                    bill.inner,
                    bill.outer,
                    total + d.waited,
                );
            };
            for (name, clock) in [
                ("hold15", Clock::Hold(BASE.slack)),
                ("trained-hold", Clock::Hold(held)),
                ("fixed", Clock::Fixed(gap)),
            ] {
                show(name, 1, &score(&case, clock));
            }
            for wait_price in [1, 2] {
                let priced = Case { wait_price, ..case };
                let once = score(&priced, Clock::Once);
                let adaptive = score(&priced, Clock::Backoff);
                assert_eq!(once.first, adaptive.first);
                show("once", wait_price, &once);
                show("backoff", wait_price, &adaptive);
            }
        }
    }
}

#[test]
fn changing_the_price_before_review_breaks_a_tie_without_changing_the_entry_pool() {
    // Minute 0 leaves 30 waiting. In minute 1 each active worker trades
    // one worker-minute for one fewer job-minute. At equal prices all tie.
    let jobs = [60, 0, 0, 20];
    let prefix = history(&jobs, 0);
    let mut entry = Pool::default();
    for (t, &n) in jobs[..2].iter().enumerate() {
        entry.minute(band(BASE.slack), 0, t as u64, n, &mut Did::default());
    }
    for (wait_price, expected) in [(1, 7), (2, 15)] {
        let case = Case {
            jobs: &jobs,
            warm: 0,
            price: 0,
            wait_price,
            prefix: &prefix,
        };
        let play = |clock| run(&case, entry.clone(), 2..jobs.len(), clock);
        let once = play(Clock::Once);
        assert_eq!((once.first, once.inner, once.outer), (expected, 1, 0));
        assert_eq!(once.did, play(Clock::Hold(expected)).did);
        assert_eq!(once.served, 20);
        assert_eq!(play(Clock::Backoff).first, expected);
    }
}

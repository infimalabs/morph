//! The unattended rule sizing a pool of real threads, the clock an input.
use super::replay::run;
use super::thread_host::{
    Arm, CROWDED, Clock, Decide, GRANT, Host, INSTANT, JOB, Run, SESSION, Starts, TABLE, checksum,
    day_one_sizes, live, menu, once,
};
use super::throttle::{Reading, START, STATIONS};
use crate::DAY;
use std::{thread, time::Duration};
/// Ticks by which the late case delays every reading.
pub(super) const LATE: usize = 16;

/// Thread-free reference for a host whose jobs last one tick: the bill,
/// and the size asked for at each tick. Begun starts form a prefix of the
/// held seats; the rest are still in the host's start queue.
pub(super) fn queued_bill(
    arrivals: &[u64],
    delay: usize,
    host: Host,
    decide: Decide,
) -> ([u64; 3], Vec<u64>) {
    let mut sizes = Vec::with_capacity(arrivals.len());
    let bill = queued_cost(arrivals, delay, host, decide, |n| sizes.push(n));
    (bill, sizes)
}

pub(super) fn queued_cost(
    arrivals: &[u64],
    delay: usize,
    host: Host,
    decide: impl FnMut(usize, u64, Option<Reading>, Starts) -> u64,
    record_size: impl FnMut(u64),
) -> [u64; 3] {
    let mut bill = [0; 3];
    queued_ticks(arrivals, delay, host, decide, record_size, |_, tick| {
        for (sum, part) in bill.iter_mut().zip(tick) {
            *sum += part;
        }
    });
    bill
}

/// [`queued_cost`] a tick at a time: `billed` is given each billed tick
/// and what it paid for workers ready, workers starting and jobs waiting.
pub(super) fn queued_ticks(
    arrivals: &[u64],
    delay: usize,
    host: Host,
    decide: impl FnMut(usize, u64, Option<Reading>, Starts) -> u64,
    record_size: impl FnMut(u64),
    mut billed: impl FnMut(usize, [u64; 3]),
) {
    queued_starts(arrivals, delay, host, decide, record_size, |t, tick, _| {
        billed(t, tick)
    });
}

/// [`queued_ticks`], with the starts the host began in each billed tick.
pub(super) fn queued_starts(
    arrivals: &[u64],
    delay: usize,
    host: Host,
    mut decide: impl FnMut(usize, u64, Option<Reading>, Starts) -> u64,
    mut record_size: impl FnMut(u64),
    mut billed: impl FnMut(usize, [u64; 3], u64),
) {
    observe_queue(
        arrivals,
        delay,
        host,
        &mut decide,
        &mut record_size,
        |t, tick| {
            if t >= DAY {
                billed(t, tick.cost, tick.started);
            }
        },
    );
}

/// Physical tick after service, independent of what the (possibly late) sensor delivered.
pub(super) struct QueueTick {
    pub(super) cost: [u64; 3],
    pub(super) started: u64,
    pub(super) stopped: u64,
    pub(super) delivered_count: bool,
}

pub(super) fn observe_queue(
    arrivals: &[u64],
    delay: usize,
    host: Host,
    mut decide: impl FnMut(usize, u64, Option<Reading>, Starts) -> u64,
    mut record_size: impl FnMut(u64),
    mut observed: impl FnMut(usize, QueueTick),
) {
    let mut held = 0;
    let mut waiting = 0;
    let (mut asked, mut due) = (Vec::<Option<usize>>::new(), Vec::<usize>::new());
    let (mut started, mut timed) = (Starts::default(), 0);
    let mut line = vec![None; delay + 1];
    for t in 0.. {
        if t >= arrivals.len() && waiting == 0 {
            break;
        }
        waiting += arrivals.get(t).copied().unwrap_or(0);
        // A shorter later start can become ready before an older one. Skip
        // the settled prefix, but do not wait for it to grow before reporting.
        for (i, &ready_at) in due.iter().enumerate().skip(timed) {
            if ready_at <= t {
                if let Some(request) = asked[i].take() {
                    started.last = (ready_at - request) as u64;
                    started.ticks += started.last;
                    started.count += 1;
                }
                if i == timed {
                    timed += 1;
                }
            }
        }
        let n = line.len();
        let reading = Reading {
            waiting,
            previous: (1..arrivals.len()).contains(&t).then(|| arrivals[t - 1]),
        };
        line[t % n] = Some((reading, started));
        let (reading, starts) = line[(t + 1) % n].unzip();
        held = decide(t, held, reading, starts.unwrap_or_default()).min(GRANT);
        record_size(held);
        // Dropping the newest seats cancels unbegun starts first. Never
        // advance a queued seat's clock until a start actually begins.
        let seats = held as usize;
        asked.truncate(seats);
        asked.resize(seats, Some(t));
        let stopped = due.len().saturating_sub(seats);
        due.truncate(seats);
        timed = timed.min(seats);
        let begin = (seats - due.len()).min(host.at_once);
        due.resize(due.len() + begin, host.ready_at(t));
        let ready = (timed + due[timed..].iter().filter(|&&at| at <= t).count()) as u64;
        waiting = waiting.saturating_sub(ready);
        observed(
            t,
            QueueTick {
                cost: [ready, held - ready, waiting],
                started: begin as u64,
                stopped: stopped as u64,
                delivered_count: reading.and_then(|r| r.previous).is_some(),
            },
        );
    }
}

/// Each arm on the work clock, side by side: no figure depends on the
/// machine.
pub(super) fn side_by_side(series: &[u64], delay: usize, host: Host, arms: &[Arm]) -> Vec<Run> {
    thread::scope(|scope| {
        let play = |(_, arm): &Arm| live(series, delay, host, Clock::Work, arm());
        let runs: Vec<_> = arms
            .iter()
            .map(|arm| scope.spawn(move || play(arm)))
            .collect();
        runs.into_iter().map(|run| run.join().unwrap()).collect()
    })
}

/// Every arm on two days of `series`, a row each. On the work clock the
/// arms run side by side, since no figure depends on the machine; every
/// arm must do the same work and agree with its thread-free replay,
/// including on a host with a queued starter. On
/// the wall clock each arm then runs alone, its row is what that clock
/// billed, and the last figure is its bill on the work clock.
fn contest(series: &[u64], delay: usize, host: Host, clock: Clock, arms: &[Arm]) -> Vec<Run> {
    let done = (series.iter().sum(), checksum(series));
    let wall = matches!(clock, Clock::Wall(_));
    println!(
        "arm | bill | holding growing waiting | starts stops | most workers{}",
        if wall {
            " | bill on the work clock"
        } else {
            ""
        }
    );
    let exact = side_by_side(series, delay, host, arms);
    let rows = arms.iter().zip(exact).map(|((name, arm), exact)| {
        assert_eq!((exact.served, exact.digest), done, "{name}: the work");
        if host.at_once == usize::MAX {
            let mut same = arm();
            let replay = run(series, host.ticks as u64, delay, |t, held, r| {
                same(t, held, r, Starts::default()).min(GRANT)
            });
            assert_eq!(u128::from(exact.bill()), replay.base, "{name}: the bill");
        } else {
            let (bill, sizes) = queued_bill(series, delay, host, arm());
            assert_eq!(
                ([exact.holding, exact.growing, exact.waiting], &exact.sizes),
                (bill, &sizes),
                "{name}: queued-start bill and sizes"
            );
        }
        let agreed = exact.bill();
        let shown = if wall {
            let shown = live(series, delay, host, clock, arm());
            assert_eq!((shown.served, shown.digest), done, "{name}: the work");
            shown
        } else {
            exact
        };
        println!(
            "  {name} | {} | {} {} {} | {} {} | {}{}",
            shown.bill(),
            shown.holding,
            shown.growing,
            shown.waiting,
            shown.starts,
            shown.stops,
            shown.peak,
            if wall {
                format!(" | {agreed}")
            } else {
                String::new()
            }
        );
        shown
    });
    rows.collect()
}

/// The rule's bill against `other`, in percent.
fn gap(runs: &[Run], other: u64) -> f64 {
    (runs[0].bill() as f64 / other as f64 - 1.0) * 100.0
}

/// A contest of the rule and the bands, with `more` arms after them.
/// Returns the runs and the rule's gap to the best band.
fn case(series: &[u64], delay: usize, host: Host, clock: Clock, more: Vec<Arm>) -> (Vec<Run>, f64) {
    let mut arms = menu(host.ticks as u64, delay);
    arms.extend(more);
    let runs = contest(series, delay, host, clock, &arms);
    let bands = &runs[1..=STATIONS.len()];
    let best = gap(&runs, bands.iter().map(Run::bill).min().unwrap());
    println!(
        "  rule against the best band known afterwards {best:+.2}%, against the start held {:+.2}%",
        gap(&runs, bands[START].bill())
    );
    (runs, best)
}

/// What the wall clock adds: how long deciding took and how punctual the
/// ticks were on the machine running the replay.
fn timings(runs: &[Run], tick: Duration) {
    let mut decided = runs[0].decided.clone();
    decided.sort_unstable();
    let mut late: Vec<u64> = runs.iter().flat_map(|run| &run.late).copied().collect();
    late.sort_unstable();
    println!(
        "  one decision took a median {} ns and at most {} ns, {:.3}% of a tick; a tick began a median {} ns after it was due and at worst {:.2} ticks",
        decided[decided.len() / 2],
        decided[decided.len() - 1],
        decided[decided.len() - 1] as f64 * 100.0 / tick.as_nanos() as f64,
        late[late.len() / 2],
        late[late.len() - 1] as f64 / tick.as_nanos() as f64
    );
}

pub(crate) fn print(jobs: &[u64], clock: Clock) {
    let days = &jobs[..2 * DAY];
    println!(
        "Real threads doing real work. Each job hashes {} KiB out of a {} KiB table its worker built as it started; a ready worker is handed at most one job a tick. A worker costs one for each tick it is held, ready or not; a job costs one for each tick it ends not yet done; a stop is free from its tick. Both days are played and the second is billed. The level above grants at most {GRANT} workers. Numbers a caller set for the rule: 0.",
        JOB >> 10,
        TABLE >> 10
    );
    match clock {
        Clock::Work => println!(
            "The clock is the work: a tick ends when its work is done, so every figure below is the same on every run, however busy this machine is. Every arm's bill is checked against a thread-free replay of its host."
        ),
        Clock::Wall(tick) => println!(
            "The clock is real: a tick ends after {} microseconds, its work done or not, {:.0} times faster than the minute it stands for. These figures belong to this machine today, {} cores; the last column is the same arm on the work clock, which never moves. About five minutes.",
            tick.as_micros(),
            60e6 / tick.as_micros() as f64,
            thread::available_parallelism().map_or(0, usize::from)
        ),
    }
    println!(
        "Two recorded days: {} jobs, {} of them on the second; busiest minute {}. Work checksum {:016x}.",
        days.iter().sum::<u64>(),
        days[DAY..].iter().sum::<u64>(),
        days.iter().max().unwrap(),
        checksum(days)
    );

    let (sized, hour) = day_one_sizes(&days[..DAY], 1);
    println!(
        "Starts that take {} ticks, any number at once; then pools sized once from day one and never moved on day two",
        SESSION.ticks
    );
    let (runs, most) = case(days, 0, SESSION, clock, sized);
    let mut worst = (most, "starts that take three ticks");
    println!(
        "  rule against the pool sized for the busiest hour {:+.2}%",
        gap(&runs, runs[STATIONS.len() + 2].bill())
    );
    if let Clock::Wall(tick) = clock {
        timings(&runs, tick);
    }

    println!("Instant starts");
    let instant = case(days, 0, INSTANT, clock, vec![]).1;
    let level = days.iter().sum::<u64>().div_ceil(2 * DAY as u64);
    println!(
        "Still: {level} jobs every tick, starts that take {} ticks",
        SESSION.ticks
    );
    let still = case(&vec![level; 2 * DAY], 0, SESSION, clock, vec![]).1;
    println!("Too fast: 0 and {} jobs on alternate ticks", 2 * level);
    let fast: Vec<_> = (0..2 * DAY as u64).map(|t| (t % 2) * 2 * level).collect();
    let fast = case(&fast, 0, SESSION, clock, vec![]).1;
    println!("Late: the recorded days, every reading {LATE} ticks old");
    let late = case(days, LATE, SESSION, clock, vec![]).1;
    println!(
        "Crowded starts: the recorded days on a host that begins only {} start a tick; the rule is still told {}",
        CROWDED.at_once, CROWDED.ticks
    );
    let (runs, crowded) = case(
        days,
        0,
        CROWDED,
        clock,
        vec![once(hour, "day one's busiest hour, sized once")],
    );
    println!(
        "  rule against that pool {:+.2}%",
        gap(&runs, runs[STATIONS.len() + 1].bill())
    );
    for case in [
        (instant, "instant starts"),
        (still, "still"),
        (fast, "too fast"),
        (late, "late readings"),
        (crowded, "crowded starts"),
    ] {
        if case.0 > worst.0 {
            worst = case;
        }
    }
    println!(
        "Worst gap of the rule to the best band known afterwards, over every case: {:+.2}% ({}).",
        worst.0, worst.1
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_job_is_done_once_whatever_the_pool_or_the_clock() {
        let arrivals: Vec<u64> = (0..40).map(|t| t * 7 % 5).collect();
        let done = (arrivals.iter().sum(), checksum(&arrivals));
        let wall = Clock::Wall(Duration::from_micros(200));
        for clock in [Clock::Work, wall] {
            for size in [1, 3] {
                let run = live(&arrivals, 0, INSTANT, clock, |_, _, _, _| size);
                assert_eq!((run.served, run.digest), done);
            }
            // A pool that keeps changing on a host slow to start, with
            // workers still starting at the end.
            let run = live(&arrivals, 2, CROWDED, clock, |t, _, _, _| 1 + t as u64 % 5);
            assert_eq!((run.served, run.digest), done);
        }
    }

    #[test]
    fn canceled_queued_starts_do_not_age_while_absent() {
        let mut arrivals = vec![0; DAY];
        arrivals.extend([1; 6]);
        let resize = || -> Decide {
            Box::new(|t, _, _, _| match t.checked_sub(DAY) {
                None => 0,
                Some(0) => 4,
                Some(1) => 1,
                Some(_) => 2,
            })
        };
        // The second surviving worker starts at tick 2, not tick 1.
        // Two jobs remain after tick 5, and both are served in the drain.
        let expected = [6, 9, 14];
        assert_eq!(queued_bill(&arrivals, 0, CROWDED, resize()).0, expected);
        let run = live(&arrivals, 0, CROWDED, Clock::Work, resize());
        assert_eq!([run.holding, run.growing, run.waiting], expected);
    }

    #[test]
    fn the_newest_stop_first_and_a_crowded_host_makes_starts_queue() {
        let arrivals = vec![0; DAY + 8];
        let grow = |t: usize, _, _, _| if t < DAY { 0 } else { 4 };
        // Four asked for at once: one begins each tick and is ready three
        // ticks later, so 4+4+4+3+2+1 worker-ticks are spent not ready.
        let run = live(&arrivals, 0, CROWDED, Clock::Work, grow);
        assert_eq!((run.growing, run.holding), (18, 14));
        let run = live(&arrivals, 0, SESSION, Clock::Work, grow);
        assert_eq!((run.growing, run.holding), (12, 20));
        // Two, then two more a tick later, then two again: the newest
        // leave, so the first two are ready three ticks after they began.
        let shrink = |t: usize, _, _, _| match t.checked_sub(DAY) {
            None => 0,
            Some(1) => 4,
            Some(_) => 2,
        };
        let run = live(&arrivals, 0, SESSION, Clock::Work, shrink);
        assert_eq!((run.growing, run.holding), (2 + 4 + 2, 2 * 5));
    }

    #[test]
    fn a_start_is_timed_from_the_tick_it_was_asked_for() {
        let arrivals = vec![0; DAY + 8];
        let grow = |t: usize| if t < DAY { 0 } else { 4 };
        // Four asked for at once on a host that begins one a tick: they
        // can serve 3, 4, 5 and 6 ticks after the asking.
        let run = live(&arrivals, 0, CROWDED, Clock::Work, |t, _, _, _| grow(t));
        assert_eq!((run.started.ticks, run.started.count), (18, 4));
        // A decision is told so as late as its readings are, and the
        // thread-free replay tells it the same.
        let mut told = Vec::new();
        live(&arrivals, 2, CROWDED, Clock::Work, |t, _, _, starts| {
            told.push((starts.ticks, starts.count));
            grow(t)
        });
        assert_eq!(told[DAY + 4..], [(0, 0), (3, 1), (7, 2), (12, 3)]);
        let replayed = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let theirs = std::rc::Rc::clone(&replayed);
        let decide: Decide = Box::new(move |t, _, _, starts| {
            theirs.borrow_mut().push((starts.ticks, starts.count));
            grow(t)
        });
        queued_bill(&arrivals, 2, CROWDED, decide);
        assert_eq!(*replayed.borrow(), told);
    }
}

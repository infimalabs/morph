//! Which worker dates can a cut expose after the fourth bill?
use super::live::observe_queue;
use super::thread_host::{Host, INSTANT};
use crate::shop::Crew;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};

type Four = [usize; 4];
type Response = [[u64; 4]; 4]; // held prefix, then tick after restart

// Keep individual dates, not Crew's cohort counts. Only a cut needs to
// distinguish the retirement orders. At the checkpoint, normalize for the
// first possible cut, not for service on the tick just billed.
fn records(sizes: Four, delays: Four) -> [Four; 2] {
    let mut hire = [0; 4];
    let mut protected = [0; 4];
    let mut held = 0;
    for (t, size) in sizes.into_iter().enumerate() {
        if size < held {
            protected[..held].sort_by_key(|&due| due > t);
        } else {
            hire[held..size].fill(t + delays[t]);
            protected[held..size].fill(t + delays[t]);
        }
        held = size;
    }
    protected.sort_by_key(|&due| due > 4);
    [hire, protected].map(|dates| dates.map(|due| due.max(4) - 3))
}

fn responses(sizes: Four, delays: Four, limits: Four) -> [Response; 2] {
    // Host takes a function pointer. Isolate this schedule from parallel tests.
    thread_local! { static DELAYS: Cell<Four> = const { Cell::new([0; 4]) }; }
    DELAYS.set(delays);
    let host = Host {
        schedule: Some(|t| DELAYS.get().get(t).copied().unwrap_or(0)),
        ..INSTANT
    };
    let mut rows = [[[0; 4]; 4]; 2];
    for k in 1..=4 {
        let mut crew = Crew::with_warmup(4);
        // After the checkpoint, cut as fast as permitted down to k, then hold.
        observe_queue(
            &[0; 8],
            0,
            host,
            |t, held, _, _| {
                if t < 4 {
                    sizes[t] as u64
                } else {
                    (k as u64).max(held.saturating_sub(limits[t - 4] as u64))
                }
            },
            |_| {},
            |t, tick| {
                let delay = delays.get(t).copied().unwrap_or(0);
                let ready = crew.hold(tick.cost[0] + tick.cost[1], t as u64, (t + delay) as u64);
                if t >= 4 {
                    rows[0][k - 1][t - 4] = tick.cost[0];
                    rows[1][k - 1][t - 4] = ready;
                }
            },
        );
    }
    rows
}

#[test]
fn no_cut_hides_which_pair_will_serve() {
    let sizes = [0, 0, 2, 4];
    let early = responses(sizes, [0, 0, 3, 3], [4; 4]);
    let late = responses(sizes, [0, 0, 4, 2], [4; 4]);
    for (a, b) in early.into_iter().zip(late) {
        assert_eq!(a[3], [0, 2, 4, 4]);
        assert_eq!(a[3], b[3]);
        assert_eq!(a[1], [0, 2, 2, 2]);
        assert_eq!(b[1], [0, 0, 2, 2]);
    }
}

#[test]
fn every_held_prefix_recovers_its_dates() {
    let mut uncut = HashSet::new();
    let mut hire = HashSet::new();
    let mut protected = HashSet::new();
    let histories = 5usize.pow(7);
    for mut code in 0..histories {
        let mut digit = || {
            let d = code % 5;
            code /= 5;
            d
        };
        let sizes = [digit(), digit(), digit(), 4];
        let delays = std::array::from_fn(|_| digit());
        let observed = responses(sizes, delays, [4; 4]);
        for (dates, rows) in records(sizes, delays).into_iter().zip(&observed) {
            for (i, row) in rows.iter().enumerate() {
                let expected = std::array::from_fn(|j| {
                    dates[..=i].iter().filter(|&&date| date <= j + 1).count() as u64
                });
                assert_eq!(
                    *row,
                    expected,
                    "{sizes:?} {delays:?} {dates:?} prefix {}",
                    i + 1
                );
            }
        }
        uncut.insert(observed[0][3]);
        hire.insert(observed[0]);
        protected.insert(observed[1]);
    }
    let counts = (uncut.len(), hire.len(), protected.len());
    println!("{histories} histories; distinct responses (host uncut, host, Crew): {counts:?}");
    assert_eq!(counts, (35, 73, 45));
}

#[test]
fn bounded_cuts_price_the_missing_hire_order() {
    // By tick four even the latest date is due. A cut to zero adds
    // nothing to a cut to one: the empty prefix always serves zero.
    for code in 0usize..64 {
        let limits = [code % 4, code / 4 % 4, code / 16, 0];
        let constant = limits[..3] == [limits[0]; 3];
        let mut answers = HashMap::new();
        let mut migrations = HashMap::<Four, HashSet<Response>>::new();
        for word in 0..=u8::MAX {
            let dates = [0, 2, 4, 6].map(|shift| 1 + usize::from((word >> shift) & 3u8));
            // Hire each run as late as possible. No past cuts: both rules
            // really have the same workers, not just the same headcount.
            let mut sizes = [0; 4];
            let mut delays = [0; 4];
            let mut held = 4;
            for (age, run) in dates.chunk_by(|a, b| a == b).rev().enumerate() {
                sizes[3 - age] = held;
                delays[3 - age] = run[0] + age;
                held -= run.len();
            }
            if delays.iter().any(|&d| d > 4) {
                continue;
            }
            let [hire, crew] = records(sizes, delays);
            assert_eq!(hire, dates);
            let [rows, _] = responses(sizes, delays, limits);
            let mut sorted = dates;
            sorted.sort_unstable();
            let mut visible = dates;
            for (i, date) in visible.iter_mut().enumerate() {
                if limits[..*date - 1].iter().sum::<usize>() < 4 - i {
                    *date = 0; // cannot cut this worker before it matures
                }
            }
            let previous = answers.entry((sorted, visible)).or_insert(rows);
            assert_eq!(*previous, rows, "{limits:?}");
            if constant {
                migrations.entry(crew).or_default().insert(rows);
            }
        }
        let distinct = answers.values().collect::<HashSet<_>>().len();
        assert_eq!(distinct, answers.len(), "{limits:?}");
        if constant {
            let limit = limits[0];
            let largest = migrations.values().map(HashSet::len).max().unwrap();
            let expected = [(35, 1), (56, 3), (66, 4), (73, 5)][limit];
            println!("cut limit {limit}: {distinct} responses, at most {largest} per Crew record");
            assert_eq!((distinct, largest), expected);
        }
    }
}

#[test]
fn one_more_release_changes_the_next_command() {
    use super::throttle::station;

    let a = [0, 2, 3, 4];
    let b = [0, 1, 2, 4];
    let delays = [0, 1, 3, 1];
    // Both schedules allow four departures by tick two, but only the
    // second can remove two workers before the slow one matures.
    let late = [1, 3, 0, 0];
    assert_eq!(responses(a, delays, late)[0], responses(b, delays, late)[0]);
    let early = [2, 2, 0, 0];
    assert_eq!(responses(a, delays, early)[0][1], [2; 4]);
    assert_eq!(responses(b, delays, early)[0][1], [1, 2, 2, 2]);
    for (sizes, expected) in [(a, 0), (b, 1)] {
        let host = Host {
            schedule: Some(|t| if t == 2 { 3 } else { 1 }),
            ..INSTANT
        };
        let mut issued = None;
        observe_queue(
            &[0, 0, 0, 0, 2, 0],
            0,
            host,
            |t, held, reading, _| match t {
                0..=3 => sizes[t] as u64,
                4 => 2,
                _ => station(0, held, reading.unwrap().waiting),
            },
            |n| issued = Some(n),
            |t, tick| {
                if t == 4 {
                    assert_eq!(tick.cost[2], expected);
                }
            },
        );
        assert_eq!(issued, Some(expected));
    }
}

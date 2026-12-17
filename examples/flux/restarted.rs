//! Price the same five bands over the same selected window, but from the
//! measured working point rather than each band's separate carried state.
use super::live_facts::{add_bands, checked, fresh, gap, opened, opening, with_cases};
use super::live_rule::{Changes, LANDED};
use super::thread_host::{Arm, Decide, Run, rule};
use super::throttle::{Cursor, SHADOWS, START, STATIONS, station};
use crate::{DAY, Pool, step};
use std::{cell::Cell, collections::VecDeque, rc::Rc};

const NAMES: [&str; 3] = [
    "landed",
    "reset at external opening",
    "restart each ranking",
];

/// The landed rule, except that every ranking replays the window it
/// selects from the real pool's size and backlog. `charge` is told the
/// shadow pool-ticks spent.
fn replaying(warm: u64, mut charge: impl FnMut(usize) + 'static) -> Decide {
    let mut cursor = Cursor::new(warm);
    let mut tape = VecDeque::with_capacity(DAY);
    let mut scratch = Pool::with_warmup(warm as usize);
    let mut spare = STATIONS[START];
    Box::new(move |_, held, reading, _| {
        let Some(r) = reading else { return held };
        if let Some(arrived) = r.previous {
            cursor.observe(arrived, warm, 0);
            charge(SHADOWS);
            if tape.len() == DAY {
                tape.pop_front();
            }
            tape.push_back(arrived);
            if cursor.now >= DAY {
                let span = cursor.window();
                charge(span * STATIONS.len());
                let mut score = |spare: &u64| {
                    scratch.reseat(held, r.waiting);
                    // The first pre-service backlog already includes arrivals.
                    // Subsequent samples replay the rest of the selected window.
                    let mut bill = step(&mut scratch, *spare, warm, 0, 0).cost(0);
                    for (i, &jobs) in tape.range(tape.len() - span + 1..).enumerate() {
                        bill += step(&mut scratch, *spare, warm, i + 1, jobs).cost(0);
                    }
                    bill
                };
                spare = STATIONS.into_iter().min_by_key(&mut score).unwrap();
            }
        }
        station(spare, held, r.waiting)
    })
}

pub(crate) fn print(jobs: &[u64]) {
    println!(
        "Numbers a caller set: 0. All five backlog bands, the same six lookbacks and the same start time as landed. Restart uses the window the landed ranking selects, held size and latest delivered pre-service backlog; held workers are modelled as ready. Shadow pool-ticks include day one; they are separate from the service bill."
    );
    with_cases(jobs, |cases, level, _| {
        let mut worst = [(f64::NEG_INFINITY, ""); 3];
        let mut dearer = 0;
        for (name, series, delay, host, told, first) in cases {
            let (warm, first) = (*told, *first);
            // The rule is not told of the command that opens the billed day.
            // It sees that the pool is not the size it last asked for.
            let reset = Changes {
                reset: true,
                ..LANDED
            };
            let mut arms: Vec<Arm> = vec![
                (
                    NAMES[0].into(),
                    opening(first, Box::new(move || rule(warm))),
                ),
                (NAMES[1].into(), opening(first, fresh(warm, reset))),
                (
                    NAMES[2].into(),
                    opening(first, Box::new(move || replaying(warm, |_| {}))),
                ),
            ];
            add_bands(&mut arms, first, *delay);
            let count = Rc::new(Cell::new(0usize));
            let runs = checked(series, *delay, *host, &arms, |i, arm| {
                if i == 2 {
                    let count = Rc::clone(&count);
                    opened(first, replaying(warm, move |n| count.set(count.get() + n)))
                } else {
                    arm()
                }
            });
            let bands: [u64; 10] = std::array::from_fn(|i| runs[i + NAMES.len()].bill());
            let best = *bands.iter().min().unwrap();
            let landed = runs[0].bill();
            // Readings delivered with an earlier tick's arrivals, day one included.
            let delivered = |run: &Run| {
                run.sizes
                    .len()
                    .saturating_sub(delay + 1)
                    .min(series.len() - 1)
            };
            let costs = [
                delivered(&runs[0]) * SHADOWS,
                delivered(&runs[1]) * SHADOWS,
                count.get(),
            ];
            println!(
                "{name}\n  fixed bills (five backlog, then five with arrivals due): {bands:?}\n  rule | service bill | landed | best fixed | shadow pool-ticks"
            );
            for (i, (label, run)) in NAMES.iter().zip(&runs).enumerate() {
                let bill = run.bill();
                println!("  {label} | {bill} | {landed} | {best} | {}", costs[i]);
                let over = gap(bill, best);
                if over > worst[i].0 {
                    worst[i] = (over, name.trim());
                }
                if first == Some(level) {
                    let held = run.sizes[DAY..].iter().all(|&n| n == level);
                    let floor = DAY as u64 * level;
                    println!(
                        "    held {level} throughout billed day and drain: {held}; gap to {floor}: {:+.2}%",
                        gap(bill, floor)
                    );
                }
            }
            let bill = runs[2].bill();
            if bill > landed {
                dearer += 1;
                println!(
                    "  restarted is dearer on {}: +{} ({:+.2}%)",
                    name.trim(),
                    bill - landed,
                    gap(bill, landed)
                );
            }
        }
        println!(
            "Restarted dearer than landed: {dearer} of {} cases. Worst gaps to the best fixed band:",
            cases.len()
        );
        for (name, (gap, case)) in NAMES.into_iter().zip(worst) {
            println!("  {name} | {gap:+.2}% | {case}");
        }
    });
}

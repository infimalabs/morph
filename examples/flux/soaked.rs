//! An open service window on the recorded arrivals. A queue limit is not a worker target.

use super::oracle::Least;
use super::oracle::open::{Host, Oracle, short};
use super::ranking::{case, least};
use super::saturated::{BUFFER, CAP, HOUR, Run, SHED, Target, measure, run};
use super::throttle::{START, STATIONS};
use crate::{DAY, MOVES, WARM, Week};

// Every one of these actions must return to the same state on this tick.
// This covers all interleavings, not just the particular random or chosen
// settings run on the finite host. Horizon is unused once demand is supplied.
fn same_command(jobs: &[u64]) {
    use crate::plant::{Follow, Ratio};
    let limits = [None, Some((1, 1)), Some((5, 4)), Some((3, 2)), Some((2, 1))]
        .map(|r| r.map(|(up, per)| Ratio { up, per }));
    let mut checked = 0;
    measure(jobs, jobs, 0, 0, |_, held, _, (lo, hi)| {
        let command = held.clamp(lo, hi);
        for slack in STATIONS {
            for grow in limits {
                for shrink in limits {
                    let rule = Follow {
                        slack,
                        grow,
                        shrink,
                        ..Follow::at(1)
                    };
                    assert_eq!(command, rule.size(held, lo).unwrap().min(hi));
                    checked += 1;
                }
            }
        }
        command
    });
    println!(
        "Checked {checked} candidate commands on reached open states. Finite vs open service advantage before lookup fees:"
    );
    println!(
        "  Single, reversed, staged or repeated station changes: finite switches can cost or save; open stitched excess 0 for every sequence."
    );
    println!(
        "  Restrained reviews and adaptive memory: 8/96 finite past-only plans beat hold before switch fees; open 0 beat hold, all tie."
    );
    println!(
        "  Daily spare / release choice: cheaper in 11/16 and 13/16 finite cases; 0/16 in either open comparison."
    );
    println!(
        "  Random plans, wrong shadow prices and bin lengths can still change requests and decision work; no station request changes open service."
    );
}

pub(crate) fn print_stock() {
    println!(
        "Recorded minute arrivals; open arms start with {BUFFER} jobs and 8 ready workers, cap {CAP}, buffer {BUFFER}, shed price {SHED}. No terminal drain or retirement."
    );
}

pub(crate) fn print(jobs: &[u64]) {
    same_command(jobs);
    print_stock();
    println!(
        "After day one. Original: chooser / starting station / hindsight best. Open: cheapest vs dearest of five stations under clearance and external range; identical paths make shadow selection irrelevant."
    );
    println!("warm move | original (finite) | open clearance min/max | open range min/max");
    for warm in WARM {
        let week = Week::new(warm, jobs, &[]);
        let clear = STATIONS.map(|s| run(jobs, warm, DAY, Target::Clear(s)));
        let range = STATIONS.map(|s| run(jobs, warm, DAY, Target::Range(s)));
        // CAP and the external range force the same action, not merely the
        // same aggregate cost: q >= 20 and slack >= range width at every tick.
        assert!(clear.iter().all(|r| r.minimum >= CAP * crate::HORIZON));
        assert!(STATIONS.iter().all(|&s| s >= CAP - 6));
        for moving in MOVES {
            let old = case(&week, moving);
            let extrema = |runs: &[Run]| {
                let costs = runs.iter().map(|r| r.bill.total(moving));
                (costs.clone().min().unwrap(), costs.max().unwrap())
            };
            println!(
                "{warm:>4} {moving:>4} | {} {} {} | {:?} | {:?}",
                old.chosen,
                old.stations[START],
                least(old.stations).1,
                extrema(&clear),
                extrema(&range)
            );
        }
    }
    println!(
        "One capped minute without arrivals, three-minute warm-up, free moves: {}. Holding eight or ten serves eight; the extra two only add rent.",
        Least::Exact(short(Host::Capped, &[0], 3, 0, 0))
    );
    println!(
        "Per-minute oracle on the same start, actions, bills and horizon. Capped host: 0..={CAP}; ranged host: the hourly grant."
    );
    println!("warm move | capped oracle | clearance regret | ranged oracle | range-arm regret");
    for warm in WARM {
        let capped = Oracle::new(Host::Capped, jobs, warm, DAY);
        let ranged = Oracle::new(Host::Ranged, jobs, warm, DAY);
        // Every station ties within each open arm (table above).
        let clear = run(jobs, warm, DAY, Target::Clear(STATIONS[START])).bill;
        let range = run(jobs, warm, DAY, Target::Range(STATIONS[START])).bill;
        for moving in MOVES {
            let clear_least = capped.between(moving);
            let Least::Exact(minimum) = clear_least else {
                unreachable!("the capped plan attains its lower bound after day one")
            };
            let range_least = ranged.between(moving);
            let (low, high) = range_least.bounds();
            let arm = range.total(moving);
            println!(
                "{warm:>4} {moving:>4} | {clear_least} | {} | {range_least} | {}..={}",
                clear.total(moving) - minimum,
                arm - high,
                arm - low
            );
        }
    }
    // Locate the first completed post-calibration hour that fell relative to
    // its predecessor. Closing begins only AFTER observing that fall.
    let hours: Vec<u64> = jobs.chunks_exact(HOUR).map(|h| h.iter().sum()).collect();
    let dip = (DAY / HOUR..hours.len() - 2)
        .find(|&h| hours[h] < hours[h - 1])
        .unwrap();
    assert!(hours[dip + 1] > hours[dip]); // report the rebound, never use it to choose the dip
    let at = (dip + 1) * HOUR;
    let jobs = &jobs[..at + 2 * HOUR];
    println!(
        "Contraction then rebound: hourly arrivals {:?}. At minute {at}, after observing the decline, close for 60 minutes or keep running. Score those 60 minutes and 60 after reopening, warm-up 3, start/stop price 4 each.",
        &hours[dip - 1..=dip + 1]
    );
    println!(
        "policy | rent growth shrink wait refusals total | served shed | queue start/end/min | last workers"
    );
    for (name, target) in [
        ("running", Target::Upper),
        ("retire/rebuild", Target::Close(at)),
    ] {
        let r = run(jobs, 3, at, target);
        let b = r.bill;
        println!(
            "{name} | {} {} {} {} {} {} | {} {} | {}/{}/{} | {}",
            b.work.rent,
            4 * b.work.grow,
            4 * b.work.shrink,
            b.work.wait,
            SHED * b.shed,
            b.total(4),
            b.served,
            b.shed,
            r.start,
            r.end,
            r.minimum,
            r.last
        );
    }
}

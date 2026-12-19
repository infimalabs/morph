//! Size an unattended worker pool using two delayed signals from its spending throttle.
#[path = "pool/control.rs"]
mod control;
#[path = "pool/plant.rs"]
mod plant;
#[path = "support/snapshot.rs"]
pub mod snapshot;
use control::{ARMS, Arm, MAX, START};
use plant::{Call, Load, replay};
use std::error::Error;

fn report(label: &str, load: &Load) {
    println!(
        "\n{label}: {} ticks, {} offered calls, reserve {}, burst {}, extra delay {} windows",
        load.rates.len(),
        load.calls.len(),
        load.largest,
        load.burst,
        load.delay_windows
    );
    let mut baseline = None;
    let (std::cmp::Reverse(done), waste, size) = (1..=MAX)
        .map(|h| {
            let r = replay(load, Arm::Fixed, h);
            let key = (std::cmp::Reverse(r.completed), r.waste, h);
            if h == START {
                baseline = Some(r);
            }
            key
        })
        .min()
        .unwrap();
    println!(
        "Fixed hindsight 1..={MAX}: size {size}, finished {done}, minimum waste {waste}; bank holds {} simultaneous reservations.",
        load.burst / load.largest
    );
    println!(
        "policy         waste  excess    waits   alive   live  early min  changes rev   done  missed  busy  spent   bank"
    );
    for (arm, name) in ARMS {
        let r = if matches!(arm, Arm::Fixed) {
            baseline.take().unwrap()
        } else {
            replay(load, arm, START)
        };
        println!(
            "{name:<12} {:7} {:7} {:7} {:7} {:2}..{:<2} {:8} {:7} {:3} {:6} {:7} {:5} {:6} {:6}",
            r.waste,
            r.waste - waste,
            r.waits,
            r.worker_ticks,
            r.low,
            r.high,
            r.early_low,
            r.changes,
            r.tail_reversals,
            r.completed,
            done - r.completed,
            r.busy,
            r.spent,
            r.bank
        );
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut paths: Vec<_> = std::env::args_os().skip(1).collect();
    if paths.as_slice() == ["--coupled"] {
        plant::coupled::demo();
        return Ok(());
    }
    if paths.first().is_some_and(|arg| arg == "--tune") {
        return plant::sensor::tune::cli::run(&paths[1..]);
    }
    const T: usize = 256;
    println!(
        "Waste = allowance rejected by a full bank. Waiting = ready worker-ticks with queued work but insufficient free allowance. Live includes warming and in-flight workers. Changes count ticks of actual headcount change; reversals count direction changes within the last half. Spent = completed call cost."
    );
    for name in [
        "steady",
        "cost doubles",
        "rate halves",
        "bursts",
        "late sensor",
    ] {
        let mut calls = Vec::new();
        let mut rates = [32; T];
        for (t, rate) in rates.iter_mut().enumerate() {
            if name == "rate halves" && t >= T / 2 {
                *rate = 16;
            }
            let n = if name == "bursts" {
                if t % 32 == 0 { 80 } else { 0 }
            } else {
                8
            };
            // Price the arrival cohort, not the dispatch. Every arm reaches
            // this boundary within the observation horizon, even with a queue.
            let cost = if name == "cost doubles" && t >= 32 {
                16
            } else {
                8
            };
            calls.extend((0..n).map(|_| Call {
                released: t,
                cost,
                duration: 2,
            }));
        }
        report(
            name,
            &Load {
                calls: &calls,
                rates: &rates,
                largest: 16,
                burst: 128,
                warm: 3,
                delay_windows: if name == "late sensor" { 3 } else { 0 },
            },
        );
    }
    if paths.is_empty() {
        paths.push("examples/support/snapshot/field-records.txt".into());
    }
    let mut calls = Vec::new();
    for path in paths {
        let bytes = snapshot::read(path)?;
        calls.extend(bytes.split_inclusive(|&b| b == b'\n').map(|line| Call {
            released: 0,
            cost: line.len() as u64,
            duration: 2,
        }));
    }
    let largest = calls
        .iter()
        .map(|c| c.cost)
        .max()
        .ok_or("no file lines to process")?;
    let rates = [512; T];
    report(
        "file lines (bytes)",
        &Load {
            calls: &calls,
            rates: &rates,
            largest,
            burst: largest.checked_mul(8).ok_or("burst too large")?,
            warm: 3,
            delay_windows: 1,
        },
    );
    plant::sensor::report();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_pool_counts_each_side_of_the_steady_balance_point() {
        // Unit-duration calls exactly fill their reservation. Three calls'
        // worth arrives per tick. One tick's admissions are still in flight.
        let calls = vec![
            Call {
                released: 0,
                cost: 7,
                duration: 1
            };
            300
        ];
        for h in [2, 3, 5] {
            let r = replay(
                &Load {
                    calls: &calls,
                    rates: &[21; 40],
                    largest: 7,
                    burst: 21,
                    warm: 0,
                    delay_windows: 0,
                },
                Arm::Fixed,
                h,
            );
            let served = h.min(3);
            assert_eq!(
                (r.waste, r.waits),
                (39 * 7 * (3 - served) as u64, 40 * (h - served))
            );
            assert_eq!(
                (r.completed, r.busy, r.spent, r.bank),
                (39 * served, served, 39 * 7 * served as u64, 21)
            );
        }
    }

    #[test]
    fn steady_two_tick_plant_and_cold_start() {
        let calls: Vec<_> = (0..2048)
            .map(|i| Call {
                released: i / 8,
                cost: 8,
                duration: 2,
            })
            .collect();
        for t in [12, 31, 128, 256] {
            let rates = vec![32; t];
            let load = Load {
                calls: &calls,
                rates: &rates,
                largest: 16,
                burst: 128,
                warm: 3,
                delay_windows: 0,
            };
            let four = replay(&load, Arm::Fixed, 4);
            assert_eq!((four.completed, four.waits), (2 * t - 4, 2));
            assert_eq!(four.waste, 16 * (t as u64 - 6));
            for (arm, h) in [(Arm::Fixed, 8), (Arm::Fixed, 24), (Arm::GatedHalve, 8)] {
                let r = replay(&load, arm, h);
                assert_eq!((r.completed, r.busy, r.bank), (4 * t - 16, 8, 128));
                assert_eq!((r.waste, r.waits), (0, 20 + (h - 8) * t));
                assert_eq!(r.worker_ticks, h * t);
                assert_eq!(r.spent, (4 * t - 16) as u64 * 8);
            }
        }
    }

    #[test]
    fn downsizing_drains_every_reserved_call_before_its_worker_is_removed() {
        let mut calls = [Call {
            released: 0,
            cost: 1,
            duration: 3,
        }; 20];
        calls[0].duration = 40;
        let load = Load {
            calls: &calls,
            rates: &[4; 200],
            largest: 4,
            burst: 8,
            warm: 1,
            delay_windows: 0,
        };
        for (arm, _) in ARMS {
            let r = replay(&load, arm, MAX);
            assert_eq!((r.completed, r.busy, r.spent), (20, 0, 20));
            assert!(r.low >= 1 && r.high <= MAX);
        }
    }

    #[test]
    fn paced_integer_changes_finish_on_the_last_tick_in_both_directions() {
        use control::{Control, Signal, WINDOW};
        let mut c = Control::new(Arm::Paced, 4);
        for (s, start, end) in [
            (Signal { waste: 8, waits: 0 }, 4_usize, 8_usize),
            (
                Signal {
                    waste: 0,
                    waits: 32,
                },
                8,
                4,
            ),
            (Signal { waste: 2, waits: 0 }, 4, 5),
        ] {
            c.observe(s);
            let mut previous = start;
            for tick in 1..=WINDOW {
                let h = c.target();
                assert!(h.abs_diff(end) <= previous.abs_diff(end));
                assert_eq!(h == end, tick == WINDOW);
                previous = h;
            }
        }
    }
}

//! Limit recruitment, not releases, using only starts already observed to finish.
use super::live::queued_bill;
use super::thread_host::{
    CROWDED, Clock, GRANT, Host, SESSION, Starts, TABLE, checksum, hourly_size, live,
};
use super::throttle::{Decision, Reading};
use crate::DAY;
use std::time::Duration;

pub(crate) const WALL: Clock = Clock::Wall(Duration::from_micros(500));
const PASSES: usize = 3;
const LARGE: usize = 4 << 20;

#[derive(Clone, Copy)]
enum Policy {
    Fixed(f64),
    Free,
    Measured,
    Hold,
}
use Policy::*;
const MENU: [(&str, Policy); 8] = [
    ("unlimited", Free),
    ("5/4", Fixed(1.25)),
    ("plastic", Fixed(morph::ring::Plastic::RHO)),
    ("3/2", Fixed(1.5)),
    ("golden", Fixed(morph::ring::Golden::PHI)),
    ("double", Fixed(2.0)),
    ("measured", Measured),
    ("hold", Hold),
];

fn excess(s: Starts) -> u64 {
    if s.count == 0 {
        return 0;
    }
    ((s.ticks + s.count / 2) / s.count).saturating_sub(SESSION.ticks as u64)
}

struct Stack {
    lower: Decision,
    excess: u64,
    // Counts of decisions that increased/decreased the band or permitted growth rate.
    band: [u64; 2],
    rate: [u64; 2],
    bound: u64,
}

fn changes(count: &mut [u64; 2], old: u64, new: u64) {
    if old != new {
        count[usize::from(new < old)] += 1;
    }
}

impl Stack {
    fn new() -> Self {
        Self {
            lower: Decision::new(SESSION.ticks as u64),
            excess: 0,
            band: [0; 2],
            rate: [0; 2],
            bound: 0,
        }
    }

    fn tick(
        &mut self,
        policy: Policy,
        opening: u64,
        t: usize,
        held: u64,
        r: Option<Reading>,
        starts: Starts,
    ) -> u64 {
        if t >= DAY && matches!(policy, Hold) {
            return opening;
        }
        let old = self.lower.spare;
        let ask = self.lower.tick(held, r, SESSION.ticks as u64, 0).min(GRANT);
        if t < DAY {
            return if t + 1 == DAY { opening } else { ask };
        }
        changes(&mut self.band, old, self.lower.spare);
        let cap = match policy {
            // Round an upper bound down, except every nonempty request may grow by one.
            Fixed(ratio) => ((held as f64 * ratio) as u64).max(held + 1),
            Measured => {
                let new = excess(starts);
                // Longer spread = lower growth rate; zero spread = unrestricted.
                changes(&mut self.rate, new, self.excess);
                self.excess = new;
                if new == 0 {
                    GRANT
                } else {
                    held + held.div_ceil(new).max(1)
                }
            }
            Free => GRANT,
            Hold => unreachable!(),
        };
        self.bound += u64::from(ask > cap);
        ask.min(cap)
    }
}

pub(crate) fn print(jobs: &[u64], clock: Clock) {
    let jobs = &jobs[..2 * DAY];
    let done = (jobs.iter().sum::<u64>(), checksum(jobs));
    let opening = hourly_size(jobs[..DAY].iter(), 1);
    let hosts = match clock {
        Clock::Work => [("3 ticks", SESSION), ("queued, one start/tick", CROWDED)],
        Clock::Wall(_) => [
            (
                "3 ticks + 64 KiB build",
                Host {
                    measured_table: Some(TABLE),
                    ..SESSION
                },
            ),
            (
                "3 ticks + 4 MiB build",
                Host {
                    measured_table: Some(LARGE),
                    ..SESSION
                },
            ),
        ],
    };
    println!(
        "Growth limits only, no release limit. Same two recorded days, {} jobs, checksum {:016x}, grant {GRANT}. Day one uses the initial band, then requests {opening} seats on its last tick for every arm. Day two through drain: ready + warming + unfinished job-ticks; no fee for starts/stops. Caller settings 0.",
        done.0, done.1
    );
    match clock {
        Clock::Work => println!(
            "Work clock: declared host queue, not physical contention. First pass checked against the thread-free replay."
        ),
        Clock::Wall(tick) => println!(
            "Wall clock: {} us/tick. Both hosts require the completed build AND three ticks. One workstation today; no wall bill or ranking is an automated check.",
            tick.as_micros()
        ),
    }
    println!(
        "Each row: host | pass | arm | ready warming unfinished = bill | workers +/- | band up/down | rate up/down | cap bound ticks | mean ticks/observed start (both days) | ticks at least one interval late / worst intervals late (both days)"
    );
    let mut bills = [[[0u64; MENU.len()]; 2]; PASSES];
    for (pass, by_host) in bills.iter_mut().enumerate() {
        for h in 0..hosts.len() {
            let h = (h + pass) % hosts.len();
            let (name, host) = hosts[h];
            let row = &mut by_host[h];
            compare_arms(jobs, clock, (name, host), done, opening, pass, row);
            let best = (0..6).min_by_key(|&i| row[i]).unwrap();
            print!(
                "{name} pass {}: least fixed (including unlimited) {} at",
                pass + 1,
                row[best]
            );
            for (i, (label, _)) in MENU[..6].iter().enumerate() {
                if row[i] == row[best] {
                    print!(" {label}");
                }
            }
            println!(
                "; measured {} ({:+} vs best, {:+} vs unlimited); hold {}",
                row[6],
                row[6] as i64 - row[best] as i64,
                row[6] as i64 - row[0] as i64,
                row[7]
            );
        }
    }
    print_spreads(hosts.map(|(name, _)| name), &bills);
}

fn compare_arms(
    jobs: &[u64],
    clock: Clock,
    (name, host): (&str, Host),
    done: (u64, u64),
    opening: u64,
    pass: usize,
    row: &mut [u64; MENU.len()],
) {
    for j in 0..MENU.len() {
        let i = (j + 3 * pass) % MENU.len();
        let (label, policy) = MENU[i];
        let mut stack = Stack::new();
        let run = live(jobs, 0, host, clock, |t, held, r, s| {
            stack.tick(policy, opening, t, held, r, s)
        });
        assert_eq!((run.served, run.digest), done, "{name} {label}: lost work");
        if matches!(clock, Clock::Work) && pass == 0 {
            let mut other = Stack::new();
            let (bill, sizes) = queued_bill(
                jobs,
                0,
                host,
                Box::new(move |t, held, r, s| other.tick(policy, opening, t, held, r, s)),
            );
            assert_eq!(
                (bill, &sizes),
                ([run.holding, run.growing, run.waiting], &run.sizes)
            );
        }
        let (late, worst) = match clock {
            Clock::Work => (0, 0.0),
            Clock::Wall(tick) => {
                let ns = tick.as_nanos() as u64;
                (
                    run.late.iter().filter(|&&v| v >= ns).count(),
                    *run.late.iter().max().unwrap() as f64 / ns as f64,
                )
            }
        };
        row[i] = run.bill();
        println!(
            "{name} | {} | {label} | {} {} {} = {} | {}/{} | {}/{} | {}/{} | {} | {:.2} | {late} / {worst:.2}",
            pass + 1,
            run.holding,
            run.growing,
            run.waiting,
            run.bill(),
            run.starts,
            run.stops,
            stack.band[0],
            stack.band[1],
            stack.rate[0],
            stack.rate[1],
            stack.bound,
            run.started.ticks as f64 / run.started.count.max(1) as f64
        );
    }
}

fn print_spreads(hosts: [&str; 2], bills: &[[[u64; MENU.len()]; 2]; PASSES]) {
    for (h, host) in hosts.into_iter().enumerate() {
        println!("{host} | arm | bills by pass | min..max | paired differences vs unlimited");
        for (i, (label, _)) in MENU.iter().enumerate() {
            let values = bills.each_ref().map(|r| r[h][i]);
            let diffs = bills.each_ref().map(|r| r[h][i] as i64 - r[h][0] as i64);
            println!(
                "{host} | {label} | {values:?} | {}..{} | {diffs:?}",
                values.iter().min().unwrap(),
                values.iter().max().unwrap()
            );
        }
    }
}

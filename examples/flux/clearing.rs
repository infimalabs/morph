//! Two frozen tests of clearing horizons. Only the second observes startup delay.
use super::kept::RECOMMENDED;
use super::live_rule::{Changes, clearing_rule, rule};
use super::prices::{alternatives, did};
use super::sizes::{AGES, HOSTS};
use super::thread_host::{Decide, Host};
use super::{generated, shifts, sizes};
use crate::Did;
use std::{f64::consts::PI, thread};

fn gain_limit(d: u64) -> f64 {
    2.0 * (PI / (4.0 * d as f64 + 2.0)).sin()
}

fn horizon(d: u64) -> u64 {
    // At d=1 the reciprocal limit is exactly 1, not just below it.
    if d == 1 {
        2
    } else {
        gain_limit(d).recip() as u64 + 1
    }
}

// Finite simulation, independent of the analytic gain: constant unit history.
fn swing(d: usize, gain: f64) -> i8 {
    let mut ring = [1.0_f64; 9];
    let mut x = 1.0;
    let mut peaks = [0.0_f64; 3];
    let window = 32 * (4 * d + 2);
    for (block, peak) in peaks.iter_mut().enumerate() {
        for j in 0..window {
            let i = (block * window + j) % (d + 1);
            x -= gain * ring[i];
            ring[i] = x;
            if x.abs() > 1e30 {
                return 1;
            }
            *peak = peak.max(x.abs());
        }
        if *peak < 1e-30 {
            return -1;
        }
    }
    if peaks[2] < 0.99 * peaks[1] {
        -1
    } else if peaks[2] > 1.01 * peaks[1] {
        1
    } else {
        0
    }
}

fn limits() {
    println!(
        "Bare scalar loop x[t+1] = x[t] - g*x[t-d]. Strict stability: 0 < g < 2*sin(pi/(4d+2)). H is the first integer strictly above 1/g_limit.\nd | critical gain | critical H | H | largest decaying / smallest growing gain observed on the 0.001 grid"
    );
    for d in 0..=8 {
        let mut last = 0.0;
        let mut first = f64::INFINITY;
        for i in 1..=2001 {
            let gain = f64::from(i) / 1000.0;
            match swing(d, gain) {
                -1 => last = gain,
                1 => first = first.min(gain),
                _ => (),
            }
        }
        let g = gain_limit(d as u64);
        println!(
            "  {d} | {g:.6} | {:.6} | {} | {last:.3} / {first:.3}",
            g.recip(),
            horizon(d as u64)
        );
    }
    println!("Reading-age probe (no startup delay added):");
    for d in [0, 1, 2, 4, 16] {
        println!(
            "  age {d}: H must exceed {:.6}; use {}",
            gain_limit(d).recip(),
            horizon(d)
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Plan {
    Fixed(u64),
    Age,
    PlusOne,
    Both,
    Project,
}
use Plan::*;
const ARMS: [Plan; 11] = [
    Fixed(1),
    Fixed(2),
    Fixed(3),
    Fixed(4),
    Fixed(8),
    Fixed(11),
    Fixed(16),
    Age,
    PlusOne,
    Both,
    Project,
];
const BASE: usize = 1;
const AGE: usize = 7;
const PLUS: usize = 8;
const BOTH: usize = 9;
const MAIN: [usize; 8] = [BASE, BOTH, 0, 2, 3, 4, 6, 10];
const PROBE: [usize; 6] = [BASE, AGE, PLUS, 0, 2, 5];
const DELAYS: [usize; 5] = [0, 1, 2, 4, 16];
const N: usize = ARMS.len();

impl std::fmt::Display for Plan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Fixed(h) => write!(f, "fixed {h}"),
            Age => f.write_str("age only"),
            PlusOne => f.write_str("age + 1"),
            Both => f.write_str("age + start"),
            Project => f.write_str("fixed 2, projected backlog"),
        }
    }
}

impl Plan {
    fn decide(self, told: u64) -> Decide {
        match self {
            Fixed(h) => clearing_rule(told, move |_, _| h),
            PlusOne => clearing_rule(told, |age, _| age as u64 + 1),
            Project => rule(
                told,
                Changes {
                    project: true,
                    ..RECOMMENDED
                },
            ),
            Age | Both => {
                let mut cached = (u64::MAX, 0);
                clearing_rule(told, move |age, warm| {
                    let d = age as u64 + if self == Both { warm } else { 0 };
                    if d != cached.0 {
                        cached = (d, horizon(d));
                    }
                    cached.1
                })
            }
        }
    }
}

fn matched(mut a: Decide, mut b: Decide) -> Decide {
    Box::new(move |t, held, reading, starts| {
        let ask = a(t, held, reading, starts);
        assert_eq!(
            ask,
            b(t, held, reading, starts),
            "requested size at tick {t}"
        );
        ask
    })
}

#[derive(Default)]
struct Totals {
    arms: [Did; N],
    best: u128,
}
impl Totals {
    fn add(&mut self, other: &Self) {
        for (sum, &did) in self.arms.iter_mut().zip(&other.arms) {
            *sum = sum.then(did);
        }
        self.best += other.best;
    }
    fn bill(&self, i: usize) -> u128 {
        bill(self.arms[i])
    }
}
fn bill(d: Did) -> u128 {
    d.paid + d.waited
}
fn gap(cost: u128, best: u128) -> f64 {
    (cost as f64 / best as f64 - 1.0) * 100.0
}

fn case(jobs: &[u64], host: Host, age: usize, main: bool, probe: bool) -> Totals {
    let told = host.ticks as u64;
    let best = alternatives(age)
        .map(|(_, arm)| bill(did(jobs, age, host, arm)))
        .min()
        .unwrap();
    let mut result = Totals {
        best,
        ..Totals::default()
    };
    for (i, plan) in ARMS.into_iter().enumerate() {
        if !(main && MAIN.contains(&i) || probe && PROBE.contains(&i)) {
            continue;
        }
        let mut arm = plan.decide(told);
        if i == BASE {
            arm = matched(arm, rule(told, RECOMMENDED));
        }
        if plan == Age {
            arm = matched(arm, Fixed(horizon(age as u64)).decide(told));
        }
        if plan == PlusOne && PROBE.iter().any(|&j| ARMS[j] == Fixed(age as u64 + 1)) {
            arm = matched(arm, Fixed(age as u64 + 1).decide(told));
        }
        result.arms[i] = did(jobs, age, host, arm);
    }
    if probe {
        for (i, h) in [(AGE, horizon(age as u64)), (PLUS, age as u64 + 1)] {
            if let Some(&j) = PROBE.iter().find(|&&j| ARMS[j] == Fixed(h)) {
                assert_eq!(result.arms[i], result.arms[j]);
            }
        }
    }
    result
}

#[derive(Default)]
struct Panel {
    all: Totals,
    ages: [Totals; 5],
    worst: [f64; N],
    worst_run: [f64; N],
    cases: usize,
}
impl Panel {
    fn new() -> Self {
        Self {
            worst: [f64::NEG_INFINITY; N],
            worst_run: [f64::NEG_INFINITY; N],
            ..Self::default()
        }
    }
    fn record(&mut self, result: &Totals, a: usize, arms: &[usize]) {
        self.all.add(result);
        self.ages[a].add(result);
        self.cases += 1;
        for &i in arms {
            self.worst_run[i] = self.worst_run[i].max(gap(result.bill(i), result.best));
        }
    }
    fn stream(&mut self, totals: &Totals, arms: &[usize]) {
        for &i in arms {
            self.worst[i] = self.worst[i].max(gap(totals.bill(i), totals.best));
        }
    }
    fn show(&self, arms: &[usize]) {
        println!(
            "{} cases; plan | horizon numbers configured | bill | starts | largest stream gap / single-run gap to hindsight",
            self.cases
        );
        for &i in arms {
            println!(
                "  {} | {} | {} | {} | {:+.2}% / {:+.2}%",
                ARMS[i],
                usize::from(matches!(ARMS[i], Fixed(_) | Project)),
                self.all.bill(i),
                self.all.arms[i].started,
                self.worst[i],
                self.worst_run[i]
            );
        }
        println!("  age | plan | held worker-ticks | waiting job-ticks | starts begun | bill");
        for (&age, sums) in DELAYS.iter().zip(&self.ages) {
            if sums.best == 0 {
                continue;
            }
            for &i in arms {
                let d = sums.arms[i];
                println!(
                    "  {age} | {} | {} | {} | {} | {}",
                    ARMS[i],
                    d.paid,
                    d.waited,
                    d.started,
                    bill(d)
                );
            }
        }
    }
}

pub(crate) fn print(classes: &[Vec<u64>]) {
    println!(
        "Test A, fixed before scoring: age alone must beat the cheapest single fixed horizon in total over 45 cases and be no dearer than fixed 2 on each of three streams. Compare age+1 separately.\nTest B: age plus observed startup earns preference only if its set bill is never more than 1% above fixed 2 and is more than 1% below on at least one of three sets. Compare whole bills; no default change.\nEach replay has its own pool and drains all arrivals. Day one trains; held plus waiting ticks cost one each through drain. Starts are counted, not charged separately. Hindsight: cheapest actual run among the ten fixed bands, sizes 1..256 and backlog spare counts 0..160, unchanged from --live-prices."
    );
    limits();
    let total: Vec<u64> = classes.iter().map(|row| row.iter().sum()).collect();
    let mut probe = Panel::new();
    let mut probe_losses = 0;
    let mut worst_probe = (0, String::new());
    let mut pass_ceiling = true;
    let mut saved = false;
    for (set, streams) in [
        ("changing", shifts::streams(&total)),
        ("generated", generated::streams()),
        ("steady", sizes::streams(classes)),
    ] {
        let mut main = Panel::new();
        for (name, jobs) in streams {
            let diagnose = matches!(
                name.as_str(),
                "No change: the total as recorded" | "even, step up" | "even, step down"
            );
            let mut stream = Totals::default();
            let mut diagnostic = Totals::default();
            thread::scope(|s| {
                let tasks = HOSTS.map(|(_, host)| {
                    DELAYS.map(|age| {
                        let jobs = jobs.as_slice();
                        let primary = AGES.contains(&age);
                        (primary || diagnose)
                            .then(|| s.spawn(move || case(jobs, host, age, primary, diagnose)))
                    })
                });
                for ((host, _), row) in HOSTS.iter().zip(tasks) {
                    for (a, task) in row.into_iter().enumerate() {
                        let Some(task) = task else { continue };
                        let result = task.join().unwrap();
                        if AGES.contains(&DELAYS[a]) {
                            main.record(&result, a, &MAIN);
                            stream.add(&result);
                        }
                        if diagnose {
                            probe.record(&result, a, &PROBE);
                            diagnostic.add(&result);
                            let loss = result.bill(AGE).saturating_sub(result.bill(BASE));
                            if loss > worst_probe.0 {
                                worst_probe = (loss, format!("{name}, {host}, age {}", DELAYS[a]));
                            }
                        }
                    }
                }
            });
            main.stream(&stream, &MAIN);
            if diagnose {
                probe.stream(&diagnostic, &PROBE);
                probe_losses += usize::from(diagnostic.bill(AGE) > diagnostic.bill(BASE));
                println!(
                    "Test A stream {name}: fixed 2 {}, age only {}, age+1 {}",
                    diagnostic.bill(BASE),
                    diagnostic.bill(AGE),
                    diagnostic.bill(PLUS)
                );
            }
        }
        println!("\nTest B: {set}");
        main.show(&MAIN);
        let base = main.all.bill(BASE);
        let law = main.all.bill(BOTH);
        pass_ceiling &= law * 100 <= base * 101;
        saved |= law * 100 < base * 99;
        print!(
            "  Age + start vs fixed 2: {:+.2}%; fixed horizons cheaper than both:",
            gap(law, base)
        );
        let mut found = false;
        for &i in &MAIN {
            if matches!(ARMS[i], Fixed(_)) && main.all.bill(i) < base.min(law) {
                print!(" {}", ARMS[i]);
                found = true;
            }
        }
        println!("{}", if found { "" } else { " none" });
    }
    assert_eq!(probe.cases, 45);
    println!("\nTest A: three streams, five ages, three hosts");
    probe.show(&PROBE);
    let fixed = PROBE
        .into_iter()
        .filter(|&i| matches!(ARMS[i], Fixed(_)))
        .min_by_key(|&i| probe.all.bill(i))
        .unwrap();
    println!(
        "  Cheapest single fixed horizon in hindsight: {} ({}). Age only vs age+1: {:+.2}%. Largest age-only loss against fixed 2 (bill units): {} {}",
        ARMS[fixed],
        probe.all.bill(fixed),
        gap(probe.all.bill(AGE), probe.all.bill(PLUS)),
        worst_probe.0,
        worst_probe.1
    );
    println!(
        "Test A (cheaper than best fixed and no stream dearer than fixed 2): {}. Test B (no set over +1%, at least one below -1%): {}.",
        if probe.all.bill(AGE) < probe.all.bill(fixed) && probe_losses == 0 {
            "pass"
        } else {
            "fail"
        },
        if pass_ceiling && saved {
            "pass"
        } else {
            "fail"
        }
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_horizon_strictly_inside_the_scalar_boundary() {
        assert_eq!(
            (0..=20).map(horizon).collect::<Vec<_>>(),
            [
                1, 2, 2, 3, 3, 4, 5, 5, 6, 7, 7, 8, 8, 9, 10, 10, 11, 12, 12, 13, 14
            ]
        );
    }
}

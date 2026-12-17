//! Test whether pricing each candidate's own queued starts fixes a bad ranking.
use super::kept::ALL;
use super::live::{LATE, queued_cost};
use super::live_facts::{Case, gap, opened, sized_on, with_cases};
use super::live_rule::{BOTH, Changes, Launcher, Law, Rule, Sizing, backlog, due};
use super::thread_host::{CROWDED, Clock, SESSION, Starts, checksum, live};
use super::throttle::{Reading, STATIONS};
use crate::DAY;

// With a fixed build time, completions per tick measure begins per tick,
// shifted by that time. Equal durations alone cannot reveal an unused cap.
#[derive(Default)]
struct Meter {
    previous: Starts,
    peak: u64,
    shortest: Option<u64>,
    spread: bool,
}

impl Meter {
    fn read(&mut self, starts: Starts) -> Option<Launcher> {
        let n = starts.count - self.previous.count;
        if n > 0 {
            let elapsed = starts.ticks - self.previous.ticks;
            self.spread |=
                self.shortest.is_some_and(|s| s != starts.last) || elapsed != n * starts.last;
            self.shortest = Some(self.shortest.unwrap_or(starts.last).min(starts.last));
            self.peak = self.peak.max(n);
            self.previous = starts;
        }
        self.shortest.filter(|_| self.spread).map(|ticks| Launcher {
            rate: self.peak,
            ticks,
        })
    }
}

#[derive(Clone, Copy)]
enum Price {
    Mean,
    Learn,
    Known(Option<Launcher>),
}

const LABELS: [&str; 6] = [
    "wide/mean",
    "wide/inferred",
    "wide/known",
    "narrow/mean",
    "narrow/inferred",
    "narrow/known",
];

#[derive(Default)]
struct Row {
    parts: [u64; 3],
    due_ticks: u64,
    launch: Option<Launcher>,
    detected: Option<usize>,
}

impl Row {
    fn bill(&self) -> u64 {
        self.parts.iter().sum()
    }
}

fn controller<const B: usize>(
    told: u64,
    first: Option<u64>,
    price: Price,
    row: &mut Row,
) -> impl FnMut(usize, u64, Option<Reading>, Starts) -> u64 + '_ {
    let sizing = if B == BOTH {
        Sizing::Both
    } else {
        Sizing::Backlog
    };
    let mut rule = Rule::<B>::new(told, Changes { sizing, ..ALL });
    let mut meter = Meter::default();
    move |t, held, reading, starts| {
        row.launch = match price {
            Price::Mean => None,
            Price::Known(queue) => queue,
            Price::Learn => meter.read(starts),
        };
        if row.launch.is_some() && row.detected.is_none() {
            row.detected = Some(t);
        }
        let next = rule.tick(held, reading, starts, row.launch);
        row.due_ticks += u64::from(t >= DAY && rule.on_due());
        // An outside resize belongs to the harness, not to the rule's inputs.
        if t == DAY {
            first.unwrap_or(next)
        } else {
            next
        }
    }
}

fn run_menu<const B: usize>(case: &Case<'_>, work: Option<(u64, u64)>) -> [Row; 3] {
    let (name, days, delay, host, told, first) = case;
    let truth = (host.at_once != usize::MAX).then_some(Launcher {
        rate: host.at_once as u64,
        ticks: host.ticks as u64,
    });
    let mut parallel_sizes = Vec::with_capacity(if truth.is_none() { days.len() } else { 0 });
    [Price::Mean, Price::Learn, Price::Known(truth)].map(|price| {
        let threaded = work.map(|done| {
            let mut row = Row::default();
            let decide = controller::<B>(*told, *first, price, &mut row);
            let run = live(days, *delay, *host, Clock::Work, decide);
            assert_eq!((run.served, run.digest), done, "{name}: work");
            run
        });
        let mut row = Row::default();
        let mut t = 0;
        let decide = controller::<B>(*told, *first, price, &mut row);
        row.parts = queued_cost(days, *delay, *host, decide, |size| {
            if let Some(run) = &threaded {
                assert_eq!(run.sizes[t], size, "{name}: live size at {t}");
            }
            if truth.is_none() {
                if matches!(price, Price::Mean) {
                    parallel_sizes.push(size);
                } else {
                    assert_eq!(parallel_sizes[t], size, "{name}: parallel host at {t}");
                }
            }
            t += 1;
        });
        if let Some(run) = threaded {
            assert_eq!(run.sizes.len(), t);
            assert_eq!(row.parts, [run.holding, run.growing, run.waiting]);
        }
        if truth.is_none() {
            assert_eq!(t, parallel_sizes.len());
        }
        row
    })
}

#[derive(Default)]
struct Scores {
    fixed: u64,
    sum: [u64; 6],
    worst: [Option<(f64, String)>; 6],
}

impl Scores {
    fn case(&mut self, case: &Case<'_>, threads: bool, detail: bool) {
        let (name, days, delay, host, _, first) = case;
        let band = |law, spare| {
            let arm = opened(*first, sized_on(law, spare, *delay));
            queued_cost(days, *delay, *host, arm, |_| {}).iter().sum()
        };
        let best = [backlog as Law, due]
            .into_iter()
            .flat_map(|law| STATIONS.map(|s| band(law, s)))
            .min()
            .unwrap();
        let work = threads.then(|| (days.iter().sum(), checksum(days)));
        let wide = run_menu::<BOTH>(case, work);
        let narrow = run_menu::<{ STATIONS.len() }>(case, work);
        let name = name.trim();
        self.fixed += best;
        println!("{name}; best fixed {best}");
        for (i, row) in wide.iter().chain(&narrow).enumerate() {
            let bill = row.bill();
            let over = gap(bill, best);
            self.sum[i] += bill;
            if self.worst[i].as_ref().is_none_or(|(old, _)| over > *old) {
                self.worst[i] = Some((over, name.into()));
            }
            println!("  {} | {bill} | {over:+.2}%", LABELS[i]);
            if i % 3 == 1 {
                if let Some(q) = row.launch {
                    print!(
                        "    inferred {} starts/tick, {} ticks to build; detected at tick {}",
                        q.rate,
                        q.ticks,
                        row.detected.unwrap()
                    );
                } else {
                    print!("    inferred parallel (no queue detected)");
                }
                if host.at_once == usize::MAX {
                    println!("; true rate: parallel");
                } else {
                    println!("; true rate: {} starts/tick", host.at_once);
                }
            }
            if detail {
                let [ready, growing, waiting] = row.parts;
                println!(
                    "    ready {ready}, not ready {growing}, waiting {waiting}; arrivals-due band {} billed ticks",
                    row.due_ticks
                );
            }
        }
    }

    fn report(&self, label: &str) {
        println!(
            "{label}: best fixed bills added {}, rule | total | aggregate gap | worst gap and case",
            self.fixed
        );
        for (i, arm) in LABELS.iter().enumerate() {
            let (worst, name) = self.worst[i].as_ref().unwrap();
            println!(
                "  {arm} | {} | {:+.2}% | {worst:+.2}% {name}",
                self.sum[i],
                gap(self.sum[i], self.fixed)
            );
        }
    }
}

pub(crate) fn print(jobs: &[u64]) {
    println!(
        "Numbers a caller set: 0. Each menu: measured mean, inferred launcher, known launcher. Inferred parallel means no queue detected, not proof of unlimited capacity. Bills exclude shadow computation. Per case: rule | bill | gap to best of ten fixed bands."
    );
    let mut live = Scores::default();
    with_cases(jobs, |cases, _, _| {
        for case in cases {
            live.case(case, true, false);
        }
    });
    live.report("Eleven live cases");
    let mut week = Scores::default();
    for (host, label) in [(SESSION, "parallel"), (CROWDED, "queued")] {
        for (i, days) in jobs.windows(2 * DAY).step_by(DAY).enumerate() {
            for delay in [0, 1, 4, LATE] {
                let name = format!("{label} starts, scored day {}, age {delay}", i + 2);
                let detail = host.at_once == 1 && i == 0 && delay == LATE;
                let case = (name, days, delay, host, SESSION.ticks as u64, None);
                week.case(&case, false, detail);
            }
        }
    }
    week.report("48 replay cases");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shrinking_a_queue_does_not_cancel_the_oldest_build() {
        let launcher = Launcher { rate: 1, ticks: 2 };
        let mut pool = crate::Pool::default();
        let mut pending = 0;
        // Four jobs arrive once. At tick one cancel three unbegun starts,
        // then grow again. The first worker must still serve at tick two.
        let expected = [(4, 8, 4), (1, 5, 4), (3, 6, 3), (3, 5, 2), (3, 3, 0)];
        for (t, (size, bill, waiting)) in expected.into_iter().enumerate() {
            let jobs = if t == 0 { 4 } else { 0 };
            let paid = launcher.bill(&mut pool, &mut pending, size, t as u64, jobs);
            assert_eq!((paid, pool.waiting), (bill, waiting));
        }
    }
}

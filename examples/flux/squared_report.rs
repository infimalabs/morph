//! Independent runs and the two comparisons fixed before the first bill.
use super::kept::THREE;
use super::live::queued_cost;
use super::live_facts::{checked, gap};
use super::live_rule::{Changes, rule, shadows};
use super::squared::{N, Parent, SCORES, menu};
use super::thread_host::{Arm, Host, SESSION};
use super::throttle::DWELLS;
use super::{shifts, sizes};
use crate::DAY;
use std::thread;

const ARMS: usize = N + SCORES;

fn label(i: usize) -> String {
    match i {
        0 => "built-in".into(),
        1 => "RMS all".into(),
        i if i < N => format!("RMS {}", DWELLS[i - 2]),
        N => "top all/daily".into(),
        i => format!("top last {}", DWELLS[i - N - 1]),
    }
}

struct Row {
    place: String,
    anchors: [u64; 4],
    bills: [u64; ARMS],
    work: [u64; ARMS],
}

fn run(jobs: &[u64], name: &str, host: Host, age: usize) -> Row {
    let anchors = sizes::run(jobs, name, host, age, &[]);
    let mut work = [0; ARMS];
    let inner = shadows(THREE) as u64;
    let bills = std::array::from_fn(|i| {
        let parts = if i < N {
            let mut candidate = rule(
                host.ticks as u64,
                Changes {
                    menu: menu(i),
                    ..THREE
                },
            );
            queued_cost(
                jobs,
                age,
                host,
                |t, h, r, s| {
                    if r.is_some_and(|r| r.previous.is_some()) {
                        work[i] += inner;
                    }
                    candidate(t, h, r, s)
                },
                |_| {},
            )
        } else {
            let mut parent = Parent::new(host, i - N);
            let parts = queued_cost(
                jobs,
                age,
                host,
                |t, h, r, s| parent.tick(t, h, r, s),
                |_| {},
            );
            work[i] = parent.settled as u64 * N as u64 * (1 + inner);
            parts
        };
        parts.iter().sum()
    });
    Row {
        anchors: [anchors.band, anchors.once.0, anchors.any(), anchors.daily()],
        place: anchors.place,
        bills,
        work,
    }
}

#[derive(Default)]
struct Summary {
    total: u64,
    work: u64,
    // None until the first observation: a winning gap can be negative.
    stream: Option<(f64, String)>,
    run: Option<(f64, String)>,
}

fn stream(name: &str, jobs: &[u64], all: &mut [Summary; ARMS]) -> u64 {
    let rows: Vec<Row> = thread::scope(|scope| {
        let handles: Vec<_> = sizes::HOSTS
            .into_iter()
            .flat_map(|(kind, host)| {
                sizes::AGES.map(|age| scope.spawn(move || run(jobs, kind, host, age)))
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let fixed = (0..N)
        .min_by_key(|&i| rows.iter().map(|r| r.bills[i]).sum::<u64>())
        .unwrap();
    println!(
        "\n{name}; fixed governor selected afterwards for these twelve runs: {}",
        label(fixed)
    );
    let mut best = 0;
    let mut sums = [0; ARMS];
    for row in rows {
        let [band, once, spare, daily] = row.anchors;
        let fifth = row.bills[fixed];
        let reference = band.min(once).min(spare).min(daily).min(fifth);
        best += reference;
        print!("{} | {band} {once} {spare} {daily} {fifth} |", row.place);
        for (i, s) in all.iter_mut().enumerate() {
            let bill = row.bills[i];
            print!(" {bill}");
            let g = gap(bill, reference);
            if s.run.as_ref().is_none_or(|old| g > old.0) {
                s.run = Some((g, format!("{name}, {}", row.place)));
            }
            sums[i] += bill;
            s.work += row.work[i];
        }
        println!();
    }
    for (s, sum) in all.iter_mut().zip(sums) {
        s.total += sum;
        let g = gap(sum, best);
        if s.stream.as_ref().is_none_or(|old| g > old.0) {
            s.stream = Some((g, name.into()));
        }
    }
    best
}

pub(crate) fn print(classes: &[Vec<u64>]) {
    let mut streams = sizes::streams(classes);
    let mut changes = shifts::streams(&streams[0].1);
    let first_shift = streams.len();
    streams.append(&mut changes);
    println!(
        "Governors choosing governors: {} week streams (the recorded total is deliberately present in both panels), {} runs per stream. Days after the first and the drain are billed: one unit per worker held and per job left waiting each tick. Numbers a caller set: 0.",
        streams.len(),
        sizes::HOSTS.len() * sizes::AGES.len()
    );
    println!(
        "Candidates: built-in spare counts {:?}, or those counts as proportions of the starting count applied to root mean square (RMS) arrivals. The seven measured menus use all delivered arrivals or one of the lookbacks {DWELLS:?}. Each of the {N} has its own band rankings, workers and waiting jobs. It uses the real pool's delivered start-time reports; its outer pool uses the declared host starter. Advice is archived as issued. Only a delivered previous arrival settles an outer tick. Applying the winner changes the real command, not its workers or backlog.",
        super::throttle::STATIONS
    );
    println!(
        "Start in built-in until {DAY} ticks are priced. Ties keep the earliest candidate in menu order. Top all ranks lifetime bills each delivered day; the other six rank their last indicated ticks after every settlement. Named before scoring: all/daily and last {DAY}. Per delivered count: {} internal shadow pool-ticks per candidate alone; {} per parent (those inner pools plus one imagined service tick for each whole governor). Shadow work is counted, not given a service price.",
        shadows(THREE),
        N * (shadows(THREE) + 1)
    );
    println!(
        "Columns: run | best fixed band, fixed pool, fixed spare count, sum of best daily spare bills, fixed governor chosen on this stream's twelve-run total | {}",
        (0..ARMS).map(label).collect::<Vec<_>>().join("; ")
    );
    println!(
        "All five alternatives are known afterwards. The daily sum splices days of different runs; no pool ran that schedule. Each gap uses the cheapest of the five on that run, added before division for a stream or total."
    );
    let mut all = std::array::from_fn(|_| Summary::default());
    let mut base = 0;
    for (name, jobs) in &streams {
        base += stream(name.split(':').next().unwrap(), jobs, &mut all);
    }
    println!(
        "\narm | largest stream gap, where | worst single run, where | total bill | total gap to {base} | shadow pool-ticks"
    );
    let worst = all.each_ref().map(|s| s.stream.as_ref().unwrap().0);
    for (i, s) in all.iter().enumerate() {
        let (sg, sn) = s.stream.as_ref().unwrap();
        let (rg, rn) = s.run.as_ref().unwrap();
        println!(
            "{} | {sg:+.2}% {sn} | {rg:+.2}% {rn} | {} | {:+.2}% | {}",
            label(i),
            s.total,
            gap(s.total, base),
            s.work
        );
    }
    let ord = |a: &usize, b: &usize| worst[*a].total_cmp(&worst[*b]);
    let best = (0..N).min_by(ord).unwrap();
    let high = (0..N).max_by(ord).unwrap();
    let low_top = (N..ARMS).min_by(ord).unwrap();
    let high_top = (N..ARMS).max_by(ord).unwrap();
    let named_day = N + 1 + DWELLS.iter().position(|&n| n == DAY).unwrap();
    let keep = worst[N].min(worst[named_day]) < worst[best];
    println!(
        "Predeclared keep test: {}. All/daily {:+.2}%, last day {:+.2}%, best candidate {} {:+.2}% (strictly smaller required).",
        if keep { "KEEP" } else { "DROP" },
        worst[N],
        worst[named_day],
        label(best),
        worst[best]
    );
    let (top, alone) = (worst[high_top] - worst[low_top], worst[high] - worst[best]);
    println!(
        "Predeclared spread test: {}. Range of largest stream gaps: top {top:.2} points, candidates {alone:.2} points including the built-in counts.",
        if top < alone {
            "NARROWER"
        } else {
            "NOT NARROWER"
        }
    );
    let (name, jobs) = &streams[first_shift];
    let arms: Vec<Arm> = [N, named_day]
        .into_iter()
        .map(|i| {
            let fresh: super::thread_host::Fresh = Box::new(move || {
                let mut parent = Parent::new(SESSION, i - N);
                Box::new(move |t, h, r, s| parent.tick(t, h, r, s))
            });
            (label(i), fresh)
        })
        .collect();
    println!(
        "Real threads, work clock: {name}, parallel {} ticks, readings on time. Count, hash, every headcount and each bill component checked against replay.",
        SESSION.ticks
    );
    for ((name, _), r) in arms
        .iter()
        .zip(checked(jobs, 0, SESSION, &arms, |_, arm| arm()))
    {
        println!(
            "{name}: {} jobs, checksum {:016x}, bill {} = {} ready + {} starting + {} waiting",
            r.served,
            r.digest,
            r.bill(),
            r.holding,
            r.growing,
            r.waiting
        );
    }
}

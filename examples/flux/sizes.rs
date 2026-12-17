//! The unattended rule on streams of other sizes. Its bands hold fixed
//! counts of spare workers, and every other live trial runs on one stream.
use super::kept::{Rules, THREE, Tally, arm, judged};
use super::live::{LATE, queued_ticks};
use super::live_facts::{add_bands, checked, gap, sized_on};
use super::live_rule::{Changes, backlog};
use super::thread_host::{Arm, CROWDED, Decide, GRANT, Host, INSTANT, Run, SESSION, once};
use super::throttle::STATIONS;
use crate::DAY;
use crate::week::{THIN, thin};
use std::thread;

/// The most spare workers tried when asking which count a stream wanted.
pub(super) const WIDEST: u64 = 160;
pub(super) const HOSTS: [(&str, Host); 3] = [
    ("parallel", SESSION),
    ("queued", CROWDED),
    ("instant", INSTANT),
];
pub(super) const AGES: [usize; 4] = [0, 1, 4, LATE];

/// One week-long run, judged afterwards.
pub(super) struct Judged {
    pub(super) place: String,
    /// The best of the ten fixed bands.
    pub(super) band: u64,
    /// The best pool sized once, and its size.
    pub(super) once: (u64, u64),
    /// Each rule's bill.
    pub(super) bills: Vec<u64>,
    /// Each rule's bill by billed day.
    pub(super) days: Vec<Vec<u64>>,
    /// The bill of the backlog band at each spare count up to [`WIDEST`],
    /// by billed day.
    spares: Vec<Vec<u64>>,
}

impl Judged {
    /// What the backlog band at each spare count paid over the run.
    fn held(&self) -> impl Iterator<Item = u64> {
        self.spares.iter().map(|days| days.iter().sum())
    }

    /// The best backlog band at any spare count up to [`WIDEST`].
    pub(super) fn any(&self) -> u64 {
        self.held().min().unwrap()
    }

    /// The spare count that paid least on billed day `day`, and its bill
    /// that day in the run that held that count throughout.
    pub(super) fn day(&self, day: usize) -> (usize, u64) {
        let bills = self.spares.iter().map(|days| days[day]).enumerate();
        bills.min_by_key(|&(_, bill)| bill).unwrap()
    }

    /// Each billed day's [`Judged::day`], added. Nothing ran this: a band
    /// that changed count would carry another pool and backlog into each
    /// day.
    pub(super) fn daily(&self) -> u64 {
        (0..self.spares[0].len()).map(|day| self.day(day).1).sum()
    }
}

pub(super) fn run(jobs: &[u64], name: &str, host: Host, delay: usize, rules: &Rules) -> Judged {
    let (band, once) = judged(jobs, delay, host, &|arm| arm);
    // A backlog left when the arrivals end is paid on the last billed day.
    let last = jobs.len() / DAY - 2;
    let by_day = |decide: Decide| {
        let mut by_day = vec![0; last + 1];
        let billed = |t: usize, tick: [u64; 3]| {
            by_day[(t / DAY - 1).min(last)] += tick.iter().sum::<u64>();
        };
        queued_ticks(jobs, delay, host, decide, |_| {}, billed);
        by_day
    };
    let rule =
        |(_, changes): &(String, Option<Changes>)| by_day(arm(host.ticks as u64, *changes)());
    let days: Vec<_> = rules.iter().map(rule).collect();
    Judged {
        place: format!("{name} {}, age {delay}", host.ticks),
        band,
        once,
        bills: days.iter().map(|days| days.iter().sum()).collect(),
        days,
        spares: (0..=WIDEST)
            .map(|spare| by_day(sized_on(backlog, spare, delay)))
            .collect(),
    }
}

/// The week on each host at each age of reading: twelve runs. They share
/// nothing, so each takes a thread; no bill depends on which finishes first.
pub(super) fn runs(jobs: &[u64], rules: &Rules) -> Vec<Judged> {
    thread::scope(|scope| {
        let each = HOSTS.iter().flat_map(|&(host, at)| {
            AGES.map(|delay| scope.spawn(move || run(jobs, host, at, delay, rules)))
        });
        let started: Vec<_> = each.collect();
        started
            .into_iter()
            .map(|run| run.join().expect("a run that finishes"))
            .collect()
    })
}

/// What a stream's twelve runs showed.
struct Shown {
    /// Jobs a tick.
    mean: f64,
    /// Each rule's bills added against the cheaper of the two alternatives.
    gaps: Vec<f64>,
    /// The same when a band at any spare count is a third alternative.
    any: Vec<f64>,
    /// The spare count that paid least held through all twelve runs.
    wanted: u64,
}

/// Jobs a tick, over the whole of `jobs`.
pub(super) fn mean(jobs: &[u64]) -> f64 {
    jobs.iter().sum::<u64>() as f64 / jobs.len() as f64
}

/// Gaps as they are printed.
pub(super) fn percents(gaps: &[f64], between: &str) -> String {
    let shown: Vec<_> = gaps.iter().map(|gap| format!("{gap:+.2}%")).collect();
    shown.join(between)
}

fn stream(name: &str, jobs: &[u64], rules: &Rules) -> Shown {
    let mean = mean(jobs);
    println!(
        "\n{name}: {mean:.2} jobs a tick.\nrun | best fixed band | best pool sized once (its size) | each rule's bill (gap to the cheaper of the two)"
    );
    let mut all = Tally::new(rules.len());
    let (mut bands, mut sized, mut cheapest) = (0, 0, 0);
    let mut spares = vec![0u64; WIDEST as usize + 1];
    for run in &runs(jobs, rules) {
        let (once, size) = run.once;
        let best = run.band.min(once);
        let bill = |bill: &u64| format!("{bill} ({:+.2}%)", gap(*bill, best));
        let shown: Vec<_> = run.bills.iter().map(bill).collect();
        println!(
            "{} | {} | {once} ({size}) | {}",
            run.place,
            run.band,
            shown.join(" | ")
        );
        all.case(&run.place, best, &run.bills);
        bands += run.band;
        sized += once;
        cheapest += best.min(run.any());
        for (sum, bill) in spares.iter_mut().zip(run.held()) {
            *sum += bill;
        }
    }
    println!(
        "  The cheaper alternative of each run, known afterwards, added: {} (best fixed bands alone {bands}, best pools sized once alone {sized})",
        all.best
    );
    println!(
        "  rule | bills added | against those alternatives added | worst gap to a run's cheaper alternative, and where | runs cheaper, the same, dearer than landed"
    );
    all.rows(rules.iter().map(|(name, _)| name.as_str()));
    let (bill, wanted) = (0..)
        .zip(&spares)
        .map(|(n, &bill)| (bill, n))
        .min()
        .unwrap();
    let [least, .., greatest] = STATIONS;
    let built = [least, greatest].map(|n| {
        let bill = spares[n as usize];
        format!("{n} spare {bill} ({:+.2}%)", gap(bill, all.best))
    });
    println!(
        "  One count of spare workers held through all twelve runs, tried from 0 to {WIDEST}: {wanted} paid least, {bill} ({:+.2}% against those alternatives added). The least and greatest built in: {}.",
        gap(bill, all.best),
        built.join(", ")
    );
    let against = |best| -> Vec<f64> { all.total.iter().map(|&bill| gap(bill, best)).collect() };
    let any = against(cheapest);
    println!(
        "  With a backlog band at any spare count from 0 to {WIDEST}, picked afterwards for each run, as a third alternative, the cheapest of each run added: {cheapest}. Each rule's bills added against that: {}.",
        percents(&any, ", ")
    );
    Shown {
        mean,
        gaps: against(all.best),
        any,
        wanted,
    }
}

/// One run on real threads on the work clock, beside the pool sized once
/// that was cheapest afterwards.
pub(super) fn threads(name: &str, jobs: &[u64], rules: &Rules) {
    let told = SESSION.ticks as u64;
    let (_, (_, size)) = judged(jobs, 0, SESSION, &|arm| arm);
    let mut arms: Vec<Arm> = rules
        .iter()
        .map(|(name, changes)| (name.clone(), arm(told, *changes)))
        .collect();
    arms.push(once(size, "sized once, the best size known afterwards"));
    let shown = arms.len();
    add_bands(&mut arms, None, 0);
    let runs = checked(jobs, 0, SESSION, &arms, |_, arm| arm());
    println!(
        "\nOne run on real threads on the work clock: {name}, on the host whose starts take {told} ticks, readings on time. Every arm finished the same jobs by count and combined hash and matched its thread-free replay size for size."
    );
    println!("  arm | bill | of it: workers ready, workers starting, jobs waiting | starts stops");
    for ((name, _), run) in arms.iter().zip(&runs).take(shown) {
        println!(
            "  {name} | {} | {} {} {} | {} {}",
            run.bill(),
            run.holding,
            run.growing,
            run.waiting,
            run.starts,
            run.stops
        );
    }
    let best = runs[shown..].iter().map(Run::bill).min().unwrap();
    println!("  best of the ten fixed bands known afterwards | {best}");
}

/// The recorded total, then nine streams of other sizes made from it.
pub(super) fn streams(classes: &[Vec<u64>]) -> Vec<(String, Vec<u64>)> {
    let total: Vec<u64> = classes.iter().map(|row| row.iter().sum()).collect();
    let mut streams = vec![("The total".to_string(), total.clone())];
    for class in 0..classes[0].len() {
        let alone = classes.iter().map(|row| row[class]).collect();
        streams.push((format!("Scheduling class {class} alone"), alone));
    }
    for every in THIN {
        streams.push((
            format!("One job in {every} of the total"),
            thin(&total, every),
        ));
    }
    for times in [2, 4] {
        let more = total.iter().map(|jobs| jobs * times).collect();
        streams.push((
            format!("Every job of the total counted {times} times"),
            more,
        ));
    }
    streams
}

/// The stream every trial runs on real threads: one job in sixteen.
pub(super) fn small(classes: &[Vec<u64>]) -> (String, Vec<u64>) {
    let total: Vec<u64> = classes.iter().map(|row| row.iter().sum()).collect();
    let [_, sixteenth, _] = THIN;
    (
        format!("one job in {sixteenth} of the total"),
        thin(&total, sixteenth),
    )
}

pub(crate) fn print(classes: &[Vec<u64>]) {
    let rules: Vec<(String, Option<Changes>)> = vec![
        ("landed".into(), None),
        ("three".into(), Some(THREE)),
        (
            "three without the reset".into(),
            Some(Changes {
                reset: false,
                ..THREE
            }),
        ),
    ];
    let names: Vec<_> = rules.iter().map(|(name, _)| name.as_str()).collect();
    let counts = STATIONS.map(|spare| spare.to_string()).join(", ");
    println!(
        "The unattended rule on streams of other sizes. Its five bands hold these counts of spare workers: {counts}. They were fitted to one stream: the recorded week's total. Each stream below is run over the whole week without a break on three hosts (starts take 3 ticks in parallel, 3 ticks through a queue, or none) with readings 0, 1, 4 and {LATE} ticks old. Days two to seven are billed. Each run is judged against the cheaper of the best of the ten fixed bands and the best pool sized once, every size from 1 to {GRANT} tried, both picked afterwards. Rules in order: {}. Numbers a caller set: 0.",
        names.join(", ")
    );
    let streams = streams(classes);
    let mut table: Vec<_> = streams
        .iter()
        .map(|(name, jobs)| (name, stream(name, jobs, &rules)))
        .collect();
    table.sort_by(|(_, a), (_, b)| a.mean.total_cmp(&b.mean));
    println!(
        "\nAll {} streams, twelve runs each, the smallest first.\nstream | jobs a tick | each rule's bills added against the cheaper of the two alternatives added | the same with a band at any spare count as a third alternative | spare count that paid least | that count over jobs a tick",
        table.len()
    );
    for (name, shown) in table {
        println!(
            "  {name} | {:.2} | {} | {} | {} | {:.2}",
            shown.mean,
            percents(&shown.gaps, " "),
            percents(&shown.any, " "),
            shown.wanted,
            shown.wanted as f64 / shown.mean
        );
    }
    let (name, jobs) = small(classes);
    threads(&name, &jobs, &rules);
}

//! How close a setting picked beforehand lands to each day's best, on a
//! real week read as job streams of very different size.
//!
//! ```sh
//! cargo run --release --example day_ahead
//! ```

#[allow(dead_code)]
#[path = "day_ahead/charge.rs"]
mod charge;
#[allow(dead_code)]
#[path = "day_ahead/landed.rs"]
mod landed;
#[allow(dead_code)]
#[path = "follow/plant.rs"]
mod plant;
#[allow(dead_code)]
#[path = "classes/pool.rs"]
mod pool;
#[allow(dead_code)]
#[path = "redivide/rules.rs"]
mod rules;
#[allow(dead_code)]
#[path = "hunt/shop.rs"]
mod shop;
#[path = "day_ahead/soaked.rs"]
mod soaked;
#[cfg(test)]
#[path = "day_ahead/tests.rs"]
mod tests;
#[allow(dead_code)]
#[path = "day_ahead/week.rs"]
mod week;

use charge::{factor, ratio};
use landed::{COUNTS, Case, over, print_counts, print_worst, rung, tally};
use plant::{Follow, Ratio, Size};
use pool::{Divide, End};
use rules::Rule;
use week::{DAY, Stream, streams};

/// Minutes a new worker takes to become ready.
const WARM: [u64; 4] = [0, 1, 3, 10];
/// Minutes in which a following pool would clear the jobs waiting.
const HORIZONS: [u64; 5] = [1, 2, 4, 8, 16];
/// The most spare workers a setting keeps; every whole number up to it is
/// run.
const SPARES: usize = 48;
/// Charges whose forward factor is the most a pool may release by in a
/// minute; the last two are the plastic and golden stations.
const CHARGES: [f64; 7] = [0.031_25, 0.062_5, 0.125, 0.25, 0.5, 1.0, 2.0];
/// Charges of the five stations, whose forward factors run from 0.453 to
/// 1.618: a spare may be one of them times a stream's jobs a minute.
const STATIONS: [f64; 5] = [-2.0, -1.0, 0.0, 1.0, 2.0];
/// The settings at one horizon: every spare, then every release rate.
const HOLDS: usize = SPARES + 1 + CHARGES.len();
/// Every setting has a place: by horizon, then by how it holds.
const SETTINGS: usize = HORIZONS.len() * HOLDS;
/// What a job waiting a minute costs in worker-minutes, as a fraction.
const PRICES: [(u128, u128); 3] = [(1, 4), (1, 1), (4, 1)];
/// The price whose cases are printed stream by stream.
const UNIT: (u128, u128) = (1, 1);
/// Minutes just before a day from which a stream's own pick is made.
const BEFORE: [(usize, &str); 3] = [
    (90, "own last 90 minutes"),
    (360, "own last 360 minutes"),
    (DAY, "own day before"),
];

/// How a pool gives up workers it no longer needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hold {
    /// Keep up to this many workers above demand.
    Spare(u64),
    /// Keep at least floor(previous size / represented factor), or more
    /// if demand requires it. The factor is selected from CHARGES.
    Release(usize),
}

/// One way for a pool to follow the jobs waiting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Setting {
    horizon: u64,
    hold: Hold,
}

/// The setting at a place.
fn setting(place: usize) -> Setting {
    let hold = place % HOLDS;
    let hold = match hold.checked_sub(SPARES + 1) {
        Some(charge) => Hold::Release(charge),
        None => Hold::Spare(hold as u64),
    };
    Setting {
        horizon: HORIZONS[place / HOLDS % HORIZONS.len()],
        hold,
    }
}

/// The place of a setting; None when it is not one of those run.
fn place(setting: Setting) -> Option<usize> {
    let horizon = HORIZONS.iter().position(|&run| run == setting.horizon)?;
    let hold = match setting.hold {
        Hold::Spare(spare) => usize::try_from(spare)
            .ok()
            .filter(|&spare| spare <= SPARES)?,
        Hold::Release(charge) => (charge < CHARGES.len()).then_some(SPARES + 1 + charge)?,
    };
    Some(horizon * HOLDS + hold)
}

/// How fast a charge's forward factor m moves as the charge q moves: from
/// m^3 = 1 + q m, it is m / (3 m^2 - q).
fn moved(charge: f64) -> f64 {
    let factor = factor(charge);
    factor / (3.0 * factor * factor - charge)
}

/// The size a setting gives a pool.
fn size(setting: Setting) -> Size {
    let follow = Follow::at(setting.horizon);
    Size::Follow(match setting.hold {
        Hold::Spare(slack) => Follow { slack, ..follow },
        Hold::Release(charge) => Follow {
            shrink: Some(ratio(CHARGES[charge])),
            ..follow
        },
    })
}

/// One row for each minute of a stream, as the pool reads it.
fn rows(jobs: &[u64]) -> Vec<Vec<u64>> {
    jobs.iter().map(|&jobs| vec![jobs]).collect()
}

/// What the setting at a place paid and waited on a stream replayed alone
/// from an empty pool until no job is left.
fn ran(place: usize, warm: u64, rows: &[Vec<u64>]) -> [u128; 2] {
    let divide = Divide::Strict(Rule::Remainders);
    match pool::run(size(setting(place)), warm, divide, rows) {
        Some(End::Done(out)) => [out.paid, out.waited],
        _ => unreachable!("one class under a valid rule always ends"),
    }
}

/// What every setting paid and waited on a stream, by place.
fn sweep(warm: u64, jobs: &[u64]) -> Vec<[u128; 2]> {
    let rows = rows(jobs);
    (0..SETTINGS).map(|place| ran(place, warm, &rows)).collect()
}

/// One stream swept at one warm-up.
struct Swept {
    /// Each day.
    days: Vec<Vec<[u128; 2]>>,
    /// For each stretch in BEFORE, those minutes just before each day after
    /// the first.
    before: Vec<Vec<Vec<[u128; 2]>>>,
}

fn swept(warm: u64, jobs: &[u64]) -> Swept {
    let days: Vec<_> = jobs.chunks(DAY).map(|day| sweep(warm, day)).collect();
    let before = BEFORE.map(|(stretch, _)| {
        if stretch == DAY {
            return days[..days.len().saturating_sub(1)].to_vec();
        }
        let starts = (1..days.len()).map(|day| day * DAY);
        let stretches = starts.map(|start| sweep(warm, &jobs[start - stretch..start]));
        stretches.collect()
    });
    Swept {
        days,
        before: before.into(),
    }
}

/// Every stream at every warm-up, a thread for each stream.
fn tables(streams: &[Stream]) -> Vec<Vec<Swept>> {
    std::thread::scope(|scope| {
        let sweeps = |stream: &Stream| WARM.map(|warm| swept(warm, &stream.jobs)).into();
        let threads: Vec<_> = streams
            .iter()
            .map(|stream| scope.spawn(move || sweeps(stream)))
            .collect();
        let tables = threads.into_iter().map(|thread| thread.join());
        tables.map(|table| table.expect("runs that end")).collect()
    })
}

/// Worker-minutes paid plus job-minutes waited at a price, in units of one
/// worker-minute over the price's denominator.
fn cost(run: [u128; 2], price: (u128, u128)) -> u128 {
    run[0] * price.1 + run[1] * price.0
}

fn any(_: Hold) -> bool {
    true
}

fn spare(hold: Hold) -> bool {
    matches!(hold, Hold::Spare(_))
}

fn release(hold: Hold) -> bool {
    matches!(hold, Hold::Release(_))
}

/// The place of the least cost among the settings `keep` allows, the first
/// on a tie.
fn least(runs: &[[u128; 2]], price: (u128, u128), keep: fn(Hold) -> bool) -> usize {
    let kept = (0..runs.len()).filter(|&place| keep(setting(place).hold));
    kept.min_by_key(|&place| cost(runs[place], price))
        .expect("a setting of each kind")
}

/// How the whole's spare becomes a whole number of workers for a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Round {
    /// Times the part's share of the jobs, to the nearest, a half going up.
    Nearest,
    /// Times the share, up to the next.
    Up,
    /// Times the square root of the share, to the nearest, a half going up.
    Root,
}

/// `spare` workers scaled by `part` jobs over `whole` jobs. None when
/// `whole` is zero.
fn scaled(spare: u64, part: u128, whole: u128, round: Round) -> Option<u64> {
    let spare = u128::from(spare);
    let scaled = match round {
        Round::Nearest => (2 * spare * part + whole).checked_div(2 * whole)?,
        Round::Up => (spare * part + whole.checked_sub(1)?) / whole,
        Round::Root => {
            whole.checked_sub(1)?;
            // n is reached when n - 1/2 is no more than spare times the root.
            let reached = |n: &u128| (2 * n - 1).pow(2) * whole <= 4 * spare * spare * part;
            (1..).take_while(reached).count() as u128
        }
    };
    u64::try_from(scaled).ok()
}

/// A charge's factor times `jobs` over `minutes`, to the nearest whole
/// worker, a half going up. None when there are no minutes.
fn stationed(charge: f64, jobs: u128, minutes: u128) -> Option<u64> {
    let Ratio { up, per } = ratio(charge);
    let (up, per) = (u128::from(up) * jobs, u128::from(per) * minutes);
    u64::try_from((2 * up + per).checked_div(2 * per)?).ok()
}

/// The place of a horizon with the spare a station gives a stream of
/// `jobs` in `minutes`. None when that spare is past those run.
fn stood(horizon: u64, charge: f64, jobs: u128, minutes: u128) -> Option<usize> {
    let hold = Hold::Spare(stationed(charge, jobs, minutes)?);
    place(Setting { horizon, hold })
}

/// The horizon and station of least cost on `runs`, each station's spare
/// being its factor times `jobs` over `minutes`: the first on a tie, by
/// horizon and then from the least station.
fn station(
    runs: &[[u128; 2]],
    price: (u128, u128),
    jobs: u128,
    minutes: u128,
) -> Option<(u64, f64)> {
    let pairs = HORIZONS
        .into_iter()
        .flat_map(|horizon| STATIONS.map(|charge| (horizon, charge)));
    let costed = pairs.filter_map(|(horizon, charge)| {
        let run = runs[stood(horizon, charge, jobs, minutes)?];
        Some((cost(run, price), (horizon, charge)))
    });
    costed.min_by_key(|&(cost, _)| cost).map(|(_, pair)| pair)
}

/// How a setting is picked for a day before the day comes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pick {
    /// The least cost on the stream's own stretch at this place in BEFORE.
    Own(usize),
    /// The spare setting of least cost on the whole stream's day before.
    AsIs,
    /// That setting with its spare scaled by the two streams' earlier jobs.
    BySize(Round),
    /// The release setting of least cost on the whole stream's day before.
    Rate,
    /// The least cost on the stream's own day before among the horizons
    /// with a spare of a station factor times its jobs a minute.
    Stations,
    /// The horizon and station of least cost on the whole stream's day
    /// before, the station times the stream's own jobs a minute.
    WholeStation,
    /// A horizon with a spare of a charge's factor times the stream's own
    /// jobs a minute, the charge in quarters, held on every stream, warm-up
    /// and day.
    Dial(u64, i32),
    /// One setting of those run, held on every stream, warm-up and day.
    Held(Setting),
}

/// Whether a pick looks only at the stream it is made for.
fn own(pick: Pick) -> bool {
    use Pick::{Dial, Held, Own, Stations};
    matches!(pick, Own(_) | Stations | Dial(..) | Held(_))
}

const PICKS: [Pick; 10] = [
    Pick::Own(0),
    Pick::Own(1),
    Pick::Own(2),
    Pick::Stations,
    Pick::AsIs,
    Pick::BySize(Round::Nearest),
    Pick::BySize(Round::Up),
    Pick::BySize(Round::Root),
    Pick::WholeStation,
    Pick::Rate,
];

fn label(pick: Pick) -> &'static str {
    match pick {
        Pick::Own(stretch) => BEFORE[stretch].1,
        Pick::AsIs => "whole's spare, as is",
        Pick::BySize(Round::Nearest) => "whole's spare, by size",
        Pick::BySize(Round::Up) => "whole's spare, by size, up",
        Pick::BySize(Round::Root) => "whole's spare, by root",
        Pick::Rate => "whole's release rate",
        Pick::Stations => "own stations",
        Pick::WholeStation => "whole's station",
        Pick::Dial(..) | Pick::Held(_) => "held",
    }
}

/// What a pick may look at for one stream on one day.
struct Past<'a> {
    own: &'a Swept,
    whole: &'a Swept,
    /// The day picked for, counted from zero; never the first.
    day: usize,
    price: (u128, u128),
    /// The jobs of the stream and of the whole in the days before.
    jobs: [u128; 2],
}

/// The place a pick chooses.
fn picked(pick: Pick, past: &Past) -> usize {
    let learnt = |keep| least(&past.whole.days[past.day - 1], past.price, keep);
    match pick {
        Pick::Own(stretch) => least(&past.own.before[stretch][past.day - 1], past.price, any),
        Pick::AsIs => learnt(spare),
        Pick::Rate => learnt(release),
        Pick::BySize(round) => {
            let from = setting(learnt(spare));
            let Hold::Spare(whole) = from.hold else {
                unreachable!("a spare setting was asked for");
            };
            let hold = scaled(whole, past.jobs[0], past.jobs[1], round).map(Hold::Spare);
            let to = hold.and_then(|hold| place(Setting { hold, ..from }));
            to.expect("a part has no more jobs than the whole")
        }
        Pick::Stations | Pick::WholeStation => {
            let minutes = (past.day * DAY) as u128;
            let from = usize::from(pick == Pick::WholeStation);
            let runs = [&past.own.days, &past.whole.days][from];
            let found = station(&runs[past.day - 1], past.price, past.jobs[from], minutes);
            let to =
                found.and_then(|(horizon, charge)| stood(horizon, charge, past.jobs[0], minutes));
            to.expect("a station's spare among those run")
        }
        Pick::Dial(horizon, quarters) => {
            let minutes = (past.day * DAY) as u128;
            let to = stood(horizon, f64::from(quarters) / 4.0, past.jobs[0], minutes);
            to.expect("a charge's spare among those run")
        }
        Pick::Held(setting) => place(setting).expect("a setting that is run"),
    }
}

/// The jobs of a stream in the days before a day counted from zero.
fn earlier(stream: &Stream, day: usize) -> u128 {
    let before = &stream.jobs[..day * DAY];
    before.iter().map(|&jobs| u128::from(jobs)).sum()
}

/// Every case of a pick at a price, in stream, warm-up and day order. The
/// whole stream has cases only for a pick made from a stream's own past.
fn cases(pick: Pick, streams: &[Stream], tables: &[Vec<Swept>], price: (u128, u128)) -> Vec<Case> {
    let jobs = |stream: usize, day: usize| earlier(&streams[stream], day);
    let mut cases = Vec::new();
    for stream in usize::from(!own(pick))..streams.len() {
        for (at, warm) in WARM.into_iter().enumerate() {
            let own = &tables[stream][at];
            for day in 1..own.days.len() {
                let past = Past {
                    own,
                    whole: &tables[0][at],
                    day,
                    price,
                    jobs: [jobs(stream, day), jobs(0, day)],
                };
                let today = &own.days[day];
                let place = picked(pick, &past);
                cases.push(Case {
                    stream,
                    warm,
                    day: day + 1,
                    place,
                    cost: cost(today[place], price),
                    best: cost(today[least(today, price, any)], price),
                });
            }
        }
    }
    cases
}

/// Every case of every pick in PICKS at a price, by pick.
fn judge(streams: &[Stream], tables: &[Vec<Swept>], price: (u128, u128)) -> Vec<Vec<Case>> {
    PICKS.map(|pick| cases(pick, streams, tables, price)).into()
}

/// First minimizing spare in selection order, and largest spare attaining
/// the same minimum across all horizons. Release policies are not candidates.
fn spare_limits(runs: &[[u128; 2]], price: (u128, u128)) -> [usize; 2] {
    let mut best = u128::MAX;
    let mut limits = [0, 0];
    for horizon in runs.chunks_exact(HOLDS) {
        for (spare, &run) in horizon[..=SPARES].iter().enumerate() {
            let score = cost(run, price);
            if score < best {
                best = score;
                limits = [spare, spare];
            } else if score == best {
                limits[1] = limits[1].max(spare);
            }
        }
    }
    limits
}

/// Maxima over all streams, training windows, days, warm-ups and prices.
fn most(tables: &[Vec<Swept>]) -> [usize; 2] {
    let mut maxima = [0, 0];
    for swept in tables.iter().flatten() {
        // Full-day training windows are already present in days.
        let short = swept
            .before
            .iter()
            .zip(BEFORE)
            .filter(|(_, (n, _))| *n != DAY);
        for runs in swept
            .days
            .iter()
            .chain(short.flat_map(|(windows, _)| windows))
        {
            for price in PRICES {
                let [selected, tied] = spare_limits(runs, price);
                maxima = [maxima[0].max(selected), maxima[1].max(tied)];
            }
        }
    }
    maxima
}

fn print_streams(streams: &[Stream]) {
    let jobs = |stream: &Stream| stream.jobs.iter().sum::<u64>();
    let Some(whole) = streams.first() else { return };
    println!(
        "{} jobs arrive minute by minute for {} minutes. They are read as {} streams, each",
        jobs(whole),
        whole.jobs.len(),
        streams.len()
    );
    println!(
        "served by a pool of its own: the whole week; every 4th, 16th and 64th of its jobs, counted"
    );
    println!(
        "from the first minute; one job in 4, 16 and 64 kept by a repeatable lot; and each of its"
    );
    println!("classes alone.\n");
    println!("  stream        jobs");
    for stream in streams {
        println!("  {:<10}  {:>6}", stream.name, jobs(stream));
    }
    println!(
        "
A pool follows the jobs waiting: each minute it takes the workers that would clear them
in a horizon of 1, 2, 4, 8 or 16 minutes. The spare policy allows s extra workers,
for each s from 0 through {SPARES}. The release policy takes the larger of demand and floor(previous size / m);
one worker can drop to zero. Here m is the forward factor rounded to the nearest multiple
of 2^-20, for charges 1/32, 1/16, 1/8, 1/4, 1/2, 1 or 2 (plastic and golden last). That is {SETTINGS}
settings. A new worker is ready after the warm-up and a ready worker finishes one job a
minute, which is a model and not a measurement.

A day is its own {DAY} minutes of arrivals replayed alone from an empty pool until no job is
left, and the minutes after the last arrival count. Cost is worker-minutes paid plus
job-minutes waited times a price; prices of 1/4, 1 and 4 are run. A case is one stream on
one of days 2 to 7 at one warm-up.

Each pick is made before the day. A stream's own pick is the setting of least cost on its
last 90 or 360 minutes or its day before, replayed alone the same way. A pick from the
whole week takes the whole week's day before. `as is` is its spare setting of least cost,
unchanged. `by size` multiplies that spare by the stream's share of the jobs of all
earlier days, to the nearest whole worker, and `by size, up` rounds up instead. `by root`
multiplies it by the square root of that share, to the nearest. `release rate` is its
release setting of least cost, unchanged.

Two picks use only the five station factors, {:.3}, {:.3}, {:.3}, {:.3} and {:.3}. A
station's spare is its factor times the stream's own jobs a minute over all earlier days,
to the nearest whole worker. `own stations` is the least cost on the stream's day before
among the five horizons with those five spares. `whole's station` takes the horizon and
station of least cost on the whole week's day before, the station then multiplying the
stream's own jobs a minute.

The whole week has cases only for picks made from a stream's own past. Ties go to the
shorter horizon, then spares in ascending order before release rates in charge order.
Each case is measured against the
least cost any setting reaches on that day, which is known only after it.",
        factor(STATIONS[0]),
        factor(STATIONS[1]),
        factor(STATIONS[2]),
        factor(STATIONS[3]),
        factor(STATIONS[4])
    );
}

/// The whole stream's picks from each day for the next, at the unit price.
fn print_learnt(tables: &[Vec<Swept>]) {
    let Some(whole) = tables.first() else { return };
    println!("\nWhat the whole week's day before picks at a price of 1:\n");
    println!("  warm-up  for day  horizon  spare    horizon  release");
    for (warm, swept) in WARM.into_iter().zip(whole) {
        for day in 1..swept.days.len() {
            let pick = |keep| setting(least(&swept.days[day - 1], UNIT, keep));
            let (kept, freed) = (pick(spare), pick(release));
            let (Hold::Spare(spare), Hold::Release(charge)) = (kept.hold, freed.hold) else {
                unreachable!("one setting of each kind was asked for");
            };
            println!(
                "  {warm:>7}  {:>7}  {:>7}  {spare:>5}    {:>7}  {:>7.3}",
                day + 1,
                kept.horizon,
                freed.horizon,
                factor(CHARGES[charge])
            );
        }
    }
}

/// Each pick's cases at the unit price, stream by stream and together.
fn print_unit(streams: &[Stream], cases: &[Vec<Case>]) {
    println!(
        "
At a price of 1, each pick on each stream. `best` counts cases at the least cost; `5%`,
`10%` and `25%` count cases within that much above it, each including the ones before;
`further` counts the rest. `cost` and `least` are sums over the cases in worker-minutes
plus job-minutes, `over` is how far the first sum is above the second, and `worst` is the
case furthest above its own least cost."
    );
    for (pick, cases) in PICKS.into_iter().zip(cases) {
        println!(
            "\n  {}\n  stream      {COUNTS}     cost    least     over     worst  at",
            label(pick)
        );
        let own = |stream: usize| cases.iter().filter(move |case| case.stream == stream);
        let each = streams.iter().enumerate();
        let each = each.map(|(at, stream)| (stream.name.as_str(), tally(own(at))));
        for (name, tally) in each.chain([("all", tally(cases))]) {
            if tally.worst.is_none() {
                continue;
            }
            print!("  {name:<10}");
            print_counts(&tally);
            print!("  {:>7}  {:>7}", tally.cost, tally.best);
            print_worst(&tally, streams);
        }
    }
}

/// Every case at the unit price in which the spare scaled to the nearest
/// worker lands more than 25 percent above the least cost.
fn print_far(streams: &[Stream], tables: &[Vec<Swept>], cases: &[Vec<Case>]) {
    let by_size = PICKS
        .iter()
        .position(|&pick| pick == Pick::BySize(Round::Nearest));
    let Some(cases) = by_size.and_then(|at| cases.get(at)) else {
        return;
    };
    let far: Vec<&Case> = cases
        .iter()
        .filter(|case| rung(case.cost, case.best) == 4)
        .collect();
    println!(
        "\nEvery case at a price of 1 in which the whole's spare scaled to the nearest worker lands
more than 25% above the least cost:\n"
    );
    println!("  stream      warm-up  day  whole's spare  scaled    cost   least     over");
    let mut none = 0;
    for case in &far {
        let at = WARM.iter().position(|&warm| warm == case.warm);
        let at = at.expect("a warm-up that was run");
        let learnt = least(&tables[0][at].days[case.day - 2], UNIT, spare);
        let (Hold::Spare(whole), Hold::Spare(part)) =
            (setting(learnt).hold, setting(case.place).hold)
        else {
            unreachable!("spare settings were asked for");
        };
        none += usize::from(part == 0);
        let far = over(case.cost, case.best);
        println!(
            "  {:<10}  {:>7}  {:>3}  {whole:>13}  {part:>6}  {:>6}  {:>6}  {:>5}.{}%",
            streams[case.stream].name,
            case.warm,
            case.day,
            case.cost,
            case.best,
            far / 10,
            far % 10
        );
    }
    let warm = WARM.map(|warm| far.iter().filter(|case| case.warm == warm).count());
    println!(
        "\n  {} cases: {}, {}, {} and {} at warm-ups of 0, 1, 3 and 10 minutes; {none} with no scaled spare worker",
        far.len(),
        warm[0],
        warm[1],
        warm[2],
        warm[3]
    );
}

/// Where each case's spare setting of least cost at the unit price falls
/// against the spares the least and greatest stations give its stream.
fn print_range(streams: &[Stream], tables: &[Vec<Swept>]) {
    println!(
        "\nWhere the selected least-cost spare falls against the station range at price 1:
below, within or above. On a tie, classify the shortest horizon's smallest minimizing
spare, not every equally good spare.\n"
    );
    println!("  warm-up  cases  below  within  above");
    for (at, warm) in WARM.into_iter().enumerate() {
        let mut counts = [0usize; 3];
        for (stream, swept) in streams.iter().zip(tables) {
            let days = &swept[at].days;
            for (day, today) in days.iter().enumerate().skip(1) {
                let (jobs, minutes) = (earlier(stream, day), (day * DAY) as u128);
                let ends = [STATIONS[0], STATIONS[4]].map(|end| stationed(end, jobs, minutes));
                let ([Some(low), Some(high)], Hold::Spare(best)) =
                    (ends, setting(least(today, UNIT, spare)).hold)
                else {
                    continue;
                };
                counts[usize::from(best >= low) + usize::from(best > high)] += 1;
            }
        }
        let [below, within, above] = counts;
        println!(
            "  {warm:>7}  {:>5}  {below:>5}  {within:>6}  {above:>5}",
            below + within + above
        );
    }
}

/// The spare scaled to the nearest worker against each other pick, case
/// by case at the unit price, on the streams both have cases for.
fn print_against(cases: &[Vec<Case>]) {
    let by_size = PICKS
        .iter()
        .position(|&pick| pick == Pick::BySize(Round::Nearest));
    let Some(scaled) = by_size.and_then(|at| cases.get(at)) else {
        return;
    };
    println!(
        "\nThe whole's spare scaled to the nearest worker against each other pick, case by case
at a price of 1, on the streams other than the whole week:\n"
    );
    println!("  against                     cases  costs less  the same  costs more");
    for (pick, others) in PICKS.into_iter().zip(cases) {
        if pick == Pick::BySize(Round::Nearest) {
            continue;
        }
        let others = others.iter().filter(|case| case.stream != 0);
        let mut counts = [0usize; 3];
        for (ours, theirs) in scaled.iter().zip(others) {
            let at = match ours.cost.cmp(&theirs.cost) {
                std::cmp::Ordering::Less => 0,
                std::cmp::Ordering::Equal => 1,
                std::cmp::Ordering::Greater => 2,
            };
            counts[at] += 1;
        }
        let [less, same, more] = counts;
        println!(
            "  {:<26}  {:>5}  {less:>10}  {same:>8}  {more:>10}",
            label(pick),
            less + same + more
        );
    }
}

/// The name of a held row: no spare, a charge's spare with its charge, or
/// a release rate.
fn print_name(row: Pick) {
    match row {
        Pick::Dial(_, quarters) => {
            let charge = f64::from(quarters) / 4.0;
            print!("  spare x {:.3}  {charge:>6.2}", factor(charge));
        }
        Pick::Held(Setting {
            hold: Hold::Release(charge),
            ..
        }) => print!("  release {:.3}        ", factor(CHARGES[charge])),
        _ => print!("  no spare             "),
    }
}

/// The summed cost of some cases above their summed least cost.
fn print_over<'a>(cases: impl IntoIterator<Item = &'a Case>) {
    let tally = tally(cases);
    let over = over(tally.cost, tally.best.max(1));
    print!("  {:>5}.{}%", over / 10, over % 10);
}

/// One setting held on every stream, warm-up and day at the unit price: no
/// spare, a spare of each quarter charge's factor times the stream's jobs
/// a minute, and each release rate; by horizon, then by warm-up.
fn print_held(streams: &[Stream], tables: &[Vec<Swept>]) {
    println!(
        "
One setting held on every stream, warm-up and day, at a price of 1: no spare; a spare of
a charge's factor times the stream's own jobs a minute, for every quarter charge from -2
to 2, the stations being the charges -2, -1, 0, 1 and 2; or a release rate. Each figure
is the summed cost above the summed least cost over every case, at a horizon of 1, 2, 4,
8 and 16.\n"
    );
    println!("  held           charge         1         2         4         8        16");
    let held = |hold| Pick::Held(Setting { horizon: 1, hold });
    let dial = (-8..=8).map(|quarters| Pick::Dial(1, quarters));
    let releases = (0..CHARGES.len()).map(|charge| held(Hold::Release(charge)));
    let rows = [held(Hold::Spare(0))]
        .into_iter()
        .chain(dial)
        .chain(releases);
    let mut kept = Vec::new();
    for row in rows {
        print_name(row);
        for horizon in HORIZONS {
            let pick = match row {
                Pick::Dial(_, quarters) => Pick::Dial(horizon, quarters),
                Pick::Held(setting) => Pick::Held(Setting { horizon, ..setting }),
                other => other,
            };
            let cases = cases(pick, streams, tables, UNIT);
            print_over(&cases);
            kept.push((row, horizon, cases));
        }
        println!();
    }
    print_warmth(&kept, streams);
    print_stations(&kept);
}

type HeldRow = (Pick, u64, Vec<Case>);

fn print_warmth(kept: &[HeldRow], streams: &[Stream]) {
    let at = |cases: &[Case], warm: u64| tally(cases.iter().filter(|case| case.warm == warm));
    let split = |(row, horizon, cases): &HeldRow| {
        print_name(*row);
        print!("  {horizon:>7}");
        for warm in WARM {
            print_over(cases.iter().filter(|case| case.warm == warm));
        }
    };
    println!(
        "
Each held setting at the horizon whose sum is least, the shorter on a tie: its summed
cost above the summed least cost at each warm-up apart, then over every case.\n"
    );
    println!(
        "  held           charge  horizon      at 0      at 1      at 3     at 10  {COUNTS}     over     worst  at"
    );
    for horizons in kept.chunks(HORIZONS.len()) {
        let least = horizons
            .iter()
            .min_by_key(|(_, _, cases)| tally(cases).cost);
        let Some(least) = least else { continue };
        split(least);
        let tally = tally(&least.2);
        print_counts(&tally);
        print_worst(&tally, streams);
    }
    println!(
        "
The held setting, at any horizon, of least summed cost at one warm-up, the first in the
table's order on a tie, and what it costs at the others: where a setting is most at home
against what it costs to be caught with it somewhere else. Then the held setting of least
summed cost over every case, and the one whose greatest of the four figures is least.\n"
    );
    println!(
        "  least at          held           charge  horizon      at 0      at 1      at 3     at 10       all"
    );
    let greatest = |cases: &[Case]| {
        let overs = WARM.map(|warm| {
            let tally = at(cases, warm);
            over(tally.cost, tally.best.max(1))
        });
        overs.into_iter().max()
    };
    let homes = WARM.map(|warm| {
        let least = kept.iter().min_by_key(|(_, _, cases)| at(cases, warm).cost);
        (warm, least)
    });
    for (warm, least) in homes {
        let Some(least) = least else { continue };
        print!("  warm-up {warm:<8}");
        split(least);
        print_over(&least.2);
        println!();
    }
    let overall = kept.iter().min_by_key(|(_, _, cases)| tally(cases).cost);
    let level = kept.iter().min_by_key(|(_, _, cases)| greatest(cases));
    for (name, least) in [("every case      ", overall), ("least greatest  ", level)] {
        let Some(least) = least else { continue };
        print!("  {name}");
        split(least);
        print_over(&least.2);
        println!();
    }
}

fn print_stations(kept: &[HeldRow]) {
    println!(
        "
Each station held throughout its own replay, at horizon 2. Below and above subtract this
station's displayed excess cost from its neighbour's, in percentage points. No run switches
stations. The slope dm/dq = m / (3 m^2 - q) is analytic; its printed value is rounded.\n"
    );
    println!("  charge  factor  dm/dq      over    below    above");
    let overs = STATIONS.map(|charge| {
        let row = Pick::Dial(1, (charge * 4.0) as i32);
        let mut held = kept.iter();
        let found = held.find(|(held, horizon, _)| *horizon == 2 && *held == row)?;
        let tally = tally(&found.2);
        i128::try_from(over(tally.cost, tally.best.max(1))).ok()
    });
    for (at, charge) in STATIONS.into_iter().enumerate() {
        let Some(here) = overs[at] else { continue };
        let (factor, moves) = (factor(charge), moved(charge));
        print!(
            "  {charge:>6}  {factor:.3}  {moves:.3}  {:>6}.{}%",
            here / 10,
            here % 10
        );
        for next in [at.checked_sub(1), Some(at + 1)] {
            let there = next.and_then(|next| overs.get(next).copied().flatten());
            let Some(step) = there.map(|there| there - here) else {
                print!("         ");
                continue;
            };
            print!("  {:>+7.1}", step as f64 / 10.0);
        }
        println!();
    }
}

/// Every pick over all its cases at every price.
fn print_prices(streams: &[Stream], tables: &[Vec<Swept>]) {
    println!(
        "
Every pick over all its cases at each price. `over` compares the summed cost with the
summed least cost.\n"
    );
    println!("  price  pick                        {COUNTS}     over     worst  at");
    for price in PRICES {
        let cases = judge(streams, tables, price);
        for (pick, cases) in PICKS.into_iter().zip(&cases) {
            let tally = tally(cases);
            print!("  {:>3}/{}  {:<26}", price.0, price.1, label(pick));
            print_counts(&tally);
            print_worst(&tally, streams);
        }
    }
}

fn main() -> std::io::Result<()> {
    let mut args = std::env::args_os().skip(1).peekable();
    let soaked = args.next_if(|arg| arg == "--soaked").is_some();
    let input = args.next();
    if args.next().is_some() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "usage: day_ahead [--soaked] [COUNTS.tsv]",
        ));
    }
    let arrivals = if let Some(path) = input {
        let path = std::path::Path::new(&path);
        let rows = week::load(path)?;
        if rows.len() != 7 * DAY {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "day_ahead requires seven days of one-minute counts",
            ));
        }
        if !soaked {
            let mut jobs = 0;
            for (day, chunk) in rows.chunks_exact(DAY).take(6).enumerate() {
                jobs += chunk
                    .iter()
                    .flatten()
                    .copied()
                    .map(u128::from)
                    .sum::<u128>();
                let minutes = ((day + 1) * DAY) as u128;
                if jobs == 0 || stood(1, 2.0, jobs, minutes).is_none() {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        "day_ahead needs nonzero training demand and every station spare within 0..=48",
                    ));
                }
            }
        }
        println!("Caller-supplied minute counts: {}", path.display());
        rows
    } else {
        println!("Generated minute counts: four classes, seven days.");
        week::generated()
    };
    let streams = streams(&arrivals);
    if soaked {
        soaked::print(
            &streams,
            HOLDS,
            |k| size(setting(k)),
            &[0],
            |stream, warm| {
                let days: Vec<_> = stream
                    .jobs
                    .chunks(DAY)
                    .map(|day| sweep(warm, day))
                    .collect();
                (0..SETTINGS)
                    .map(|k| {
                        days.iter()
                            .map(|day| [(day[k][0] + day[k][1]) as u64, 0])
                            .collect()
                    })
                    .collect()
            },
        );
        return Ok(());
    }
    let tables = tables(&streams);
    print_streams(&streams);
    print_learnt(&tables);
    let unit = judge(&streams, &tables, UNIT);
    print_unit(&streams, &unit);
    print_far(&streams, &tables, &unit);
    print_against(&unit);
    print_range(&streams, &tables);
    print_held(&streams, &tables);
    print_prices(&streams, &tables);
    let [selected, tied] = most(&tables);
    println!(
        "\nAmong spare policies on each day or training window at each price: largest spare selected
by the tie rule = {selected}; largest spare attaining the minimum including ties = {tied} (tested 0..={SPARES})."
    );
    Ok(())
}

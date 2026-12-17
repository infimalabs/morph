//! What restraint on a pool's movement is worth on a real week: how far a
//! pool moves, what a price on moving changes, and what changing the
//! setting costs when the pool is carried across the change.
//!
//! ```sh
//! cargo run --release --example restraint
//! ```

#[allow(dead_code)]
#[path = "restraint/carried.rs"]
mod carried;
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
#[path = "restraint/steps.rs"]
mod steps;
#[cfg(test)]
#[path = "restraint/tests.rs"]
mod tests;
#[path = "restraint/timing.rs"]
mod timing;
#[allow(dead_code)]
#[path = "day_ahead/week.rs"]
mod week;

use carried::{Did, Pool, cost};
use charge::{factor, ratio};
use landed::{COUNTS, Case, Tally, over, print_counts, print_worst};
use plant::{Follow, Size};
use week::{DAY, Stream, streams, submits};

/// Minutes a new worker takes to become ready.
const WARM: [u64; 4] = [0, 1, 3, 10];
/// Minutes in which a following pool would clear the jobs waiting.
const HORIZONS: [u64; 5] = [1, 2, 4, 8, 16];
/// The most spare workers a setting keeps; every whole number up to it is
/// run.
const SPARES: usize = 48;
/// Charges whose forward factor limits a pool's change in a minute; the
/// last two are the plastic and golden stations.
const CHARGES: [f64; 7] = [0.031_25, 0.062_5, 0.125, 0.25, 0.5, 1.0, 2.0];
/// The settings at one horizon: every spare, then every release limit, then
/// every limit both ways.
const HOLDS: usize = SPARES + 1 + 2 * CHARGES.len();
/// Every setting has a place: by horizon, then by how it holds.
const SETTINGS: usize = HORIZONS.len() * HOLDS;
/// Prices of one worker started or stopped, in worker-minutes.
const MOVES: [u128; 4] = [0, 1, 4, 16];
/// How far above yesterday's best, in percent, the setting held must have
/// cost before the pool changes to that best; None never changes.
const MARGINS: [Option<u128>; 5] = [Some(0), Some(5), Some(10), Some(25), None];

/// How a following pool is held back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hold {
    /// Up to this many spare workers are kept: the pool does not move while
    /// the workers needed stay within them.
    Spare(u64),
    /// No spare, and no fewer workers than the whole part of the pool over
    /// the factor of the charge at this place in CHARGES.
    Release(usize),
    /// That release limit, and no more workers than the pool times the
    /// factor rounded up, or one more than the pool.
    Both(usize),
}

/// One setting of the family: a horizon and how the pool is held back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Setting {
    horizon: u64,
    hold: Hold,
}

/// The setting at a place.
fn setting(place: usize) -> Setting {
    let hold = place % HOLDS;
    let limit = hold.saturating_sub(SPARES + 1);
    Setting {
        horizon: HORIZONS[place / HOLDS],
        hold: match limit / CHARGES.len() {
            _ if hold <= SPARES => Hold::Spare(hold as u64),
            0 => Hold::Release(limit),
            _ => Hold::Both(limit - CHARGES.len()),
        },
    }
}

/// The place of a setting. None when it is not one of those run.
fn place(setting: Setting) -> Option<usize> {
    let horizon = HORIZONS.iter().position(|&h| h == setting.horizon)?;
    let charge = |charge: usize| (charge < CHARGES.len()).then_some(SPARES + 1 + charge);
    let hold = match setting.hold {
        Hold::Spare(spare) => usize::try_from(spare).ok().filter(|&s| s <= SPARES)?,
        Hold::Release(at) => charge(at)?,
        Hold::Both(at) => charge(at)? + CHARGES.len(),
    };
    Some(horizon * HOLDS + hold)
}

/// The size a setting gives a pool.
fn size(setting: Setting) -> Size {
    let follow = Follow::at(setting.horizon);
    let limit = |charge: usize| Some(ratio(CHARGES[charge]));
    Size::Follow(match setting.hold {
        Hold::Spare(slack) => Follow { slack, ..follow },
        Hold::Release(charge) => Follow {
            shrink: limit(charge),
            ..follow
        },
        Hold::Both(charge) => Follow {
            grow: limit(charge),
            shrink: limit(charge),
            ..follow
        },
    })
}

/// A stream replayed once from an empty pool, the workers and the jobs
/// waiting carried from each day into the next, under the size `size`
/// gives each day counted from zero. One record for each day; the minutes
/// after the last arrival until no job is left belong to the last day.
fn replay(size: impl Fn(usize) -> Size, warm: u64, jobs: &[u64]) -> Vec<Did> {
    let mut days = Vec::with_capacity(jobs.len().div_ceil(DAY));
    visit_days(size, warm, jobs, |did| days.push(did));
    days
}

fn visit_days(size: impl Fn(usize) -> Size, warm: u64, jobs: &[u64], mut record: impl FnMut(Did)) {
    let mut pool = Pool::default();
    for (day, arrivals) in jobs.chunks(DAY).enumerate() {
        let rule = size(day);
        let mut did = Did::default();
        let mut now = (day * DAY) as u64;
        for (offset, &arrived) in arrivals.iter().enumerate() {
            let change = pool.minute(rule, warm, now, arrived, &mut did);
            if offset == 0 {
                did.entry = change;
            }
            now += 1;
        }
        if now == jobs.len() as u64 {
            while pool.waiting != 0 {
                pool.minute(rule, warm, now, 0, &mut did);
                now += 1;
            }
        }
        record(did);
    }
}

/// Each setting held for a whole stream, by place and then by day.
type Held = Vec<Vec<Did>>;

fn held(warm: u64, jobs: &[u64]) -> Held {
    let run = |place| {
        let size = size(setting(place));
        replay(|_| size, warm, jobs)
    };
    (0..SETTINGS).map(run).collect()
}

/// Every stream at every warm-up, a thread for each stream.
fn tables(streams: &[Stream]) -> Vec<Vec<Held>> {
    std::thread::scope(|scope| {
        let sweeps = |stream: &Stream| WARM.map(|warm| held(warm, &stream.jobs)).into();
        let threads: Vec<_> = streams
            .iter()
            .map(|stream| scope.spawn(move || sweeps(stream)))
            .collect();
        let tables = threads.into_iter().map(|thread| thread.join());
        tables.map(|table| table.expect("runs that end")).collect()
    })
}

/// Whether a way of holding back is one of a kind.
type Keep = fn(Hold) -> bool;

fn any(_: Hold) -> bool {
    true
}

fn spare(hold: Hold) -> bool {
    matches!(hold, Hold::Spare(_))
}

fn release(hold: Hold) -> bool {
    matches!(hold, Hold::Release(_))
}

fn both(hold: Hold) -> bool {
    matches!(hold, Hold::Both(_))
}

/// The kinds of setting a pick may be kept to.
const KINDS: [(&str, Keep); 4] = [
    ("any", any),
    ("spare", spare),
    ("release", release),
    ("both ways", both),
];

/// The place of least cost among the settings `keep` allows, the first on
/// a tie: the shorter horizon, then the fewer spare or the lesser charge.
fn least(cost: impl Fn(usize) -> u128, keep: Keep) -> usize {
    let kept = (0..SETTINGS).filter(|&place| keep(setting(place).hold));
    kept.min_by_key(|&place| cost(place))
        .expect("a setting of each kind")
}

/// `cost` over `best` as tenths of a percent above it, below zero when it
/// is less.
fn apart(cost: u128, best: u128) -> i128 {
    let tenths = |cost| i128::try_from(over(cost, best.max(1))).unwrap_or(i128::MAX);
    match cost.cmp(&best) {
        std::cmp::Ordering::Less => -tenths(2 * best - cost),
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => tenths(cost),
    }
}

fn print_setting(setting: Setting) {
    print!("  {:>7}  ", setting.horizon);
    match setting.hold {
        Hold::Spare(spare) => print!("spare {spare:<7}"),
        Hold::Release(charge) => print!("release {:.3}", factor(CHARGES[charge])),
        Hold::Both(charge) => print!("both {:.3}   ", factor(CHARGES[charge])),
    }
}

/// A range widened to hold a value.
fn widen<T: Ord + Copy>(range: Option<(T, T)>, value: T) -> Option<(T, T)> {
    let (low, high) = range.unwrap_or((value, value));
    Some((low.min(value), high.max(value)))
}

/// The whole week under one setting held throughout, at each price on a
/// worker moved: following alone, then the setting of least cost of each
/// kind.
fn print_week(tables: &[Vec<Held>]) {
    println!(
        "
The whole week as one stream, one setting held throughout, at each price on a worker
moved. `no spare` follows at a horizon of 1 and keeps nothing. Each other row is the
setting of its kind whose cost over the week is least, the first on a tie; `tied` counts
the settings of the kind at that cost and `most spare` is the most spare among them.
`over` is its cost above the least of any kind. `largest` is the most workers started or
stopped in one minute.\n"
    );
    println!(
        "  price  warm-up  kind       horizon  hold               cost     over  started  stopped  largest  tied  most spare"
    );
    let alone = place(Setting {
        horizon: 1,
        hold: Hold::Spare(0),
    });
    let (Some(whole), Some(alone)) = (tables.first(), alone) else {
        return;
    };
    let (mut pairs, mut spared) = (0usize, 0usize);
    let (mut steps, mut limits) = (None, None);
    for moving in MOVES {
        for (warm, held) in WARM.into_iter().zip(whole) {
            let weeks: Vec<Did> = held
                .iter()
                .map(|days| days.iter().copied().reduce(Did::then).unwrap_or_default())
                .collect();
            let costed = |place: usize| cost(weeks[place], moving);
            let best = costed(least(costed, any));
            let above = |place: usize| apart(costed(place), best);
            let kinds: [(&str, Keep); 3] =
                [("spare", spare), ("release", release), ("both ways", both)];
            let found = kinds.map(|(name, keep)| (name, least(costed, keep), Some(keep)));
            let [(_, banded, _), _, (_, limited, _)] = found;
            pairs += 1;
            spared += usize::from(costed(banded) == best);
            if setting(banded).hold != Hold::Spare(0) {
                steps = widen(steps, weeks[banded].jump);
            }
            limits = widen(limits, above(limited));
            for (name, at, keep) in [("no spare", alone, None)].into_iter().chain(found) {
                print!("  {moving:>5}  {warm:>7}  {name:<9}");
                print_setting(setting(at));
                let did = weeks[at];
                print!(
                    "  {:>9}  {:>+6.1}%  {:>7}  {:>7}  {:>7}",
                    costed(at),
                    above(at) as f64 / 10.0,
                    did.started,
                    did.stopped,
                    did.jump
                );
                let tied = |keep: Keep| {
                    let kept = (0..SETTINGS).filter(move |&place| keep(setting(place).hold));
                    kept.filter(move |&place| costed(place) == costed(at))
                };
                if let Some(keep) = keep {
                    print!("  {:>4}", tied(keep).count());
                    let spares = tied(keep).filter_map(|place| match setting(place).hold {
                        Hold::Spare(spare) => Some(spare),
                        _ => None,
                    });
                    if let Some(most) = spares.max() {
                        print!("  {most:>10}");
                    }
                }
                println!();
            }
        }
    }
    let (Some((least, most)), Some((low, high))) = (steps, limits) else {
        return;
    };
    println!(
        "
A spare setting is the least of any kind in {spared} of these {pairs} pairs of price and
warm-up. Where it keeps any spare, its largest change in one minute is from {least} to {most}
workers. The least-cost limit both ways is from {:+.1}% to {:+.1}% above the least of any
kind.",
        low as f64 / 10.0,
        high as f64 / 10.0
    );
}

/// The least cost of any setting held all week, on one day.
fn best(held: &Held, day: usize, moving: u128) -> u128 {
    let costed = |place: usize| cost(held[place][day], moving);
    costed(least(costed, any))
}

/// Every case of the setting of least cost on the day before among those
/// `keep` allows, each setting held all week: in stream, warm-up and day
/// order.
fn picked(tables: &[Vec<Held>], moving: u128, keep: Keep) -> Vec<Case> {
    let mut cases = Vec::new();
    for (stream, warms) in tables.iter().enumerate() {
        for (warm, held) in WARM.into_iter().zip(warms) {
            for day in 1..held.first().map_or(0, Vec::len) {
                let place = least(|place| cost(held[place][day - 1], moving), keep);
                cases.push(Case {
                    stream,
                    warm,
                    day: day + 1,
                    place,
                    cost: cost(held[place][day], moving),
                    best: best(held, day, moving),
                });
            }
        }
    }
    cases
}

/// Picks made the day before among each kind of setting, every setting
/// held all week, at each price on a worker moved.
fn print_picked(streams: &[Stream], tables: &[Vec<Held>]) {
    println!(
        "
Picked the day before, every setting held all week, on every stream. A case is one stream
on one of days 2 to 7 at one warm-up; the pick is the setting of least cost on the day
before among one kind, judged on the day against the least cost of any setting. `least`
counts the cases where a setting of the kind reaches that least cost, a tie counting for
each kind. The last three columns compare the pick with the pick among spare settings,
case by case.\n"
    );
    println!("  price  kind       {COUNTS}  least  less  same  more     over     worst  at");
    for moving in MOVES {
        let spared = picked(tables, moving, spare);
        for (name, keep) in KINDS {
            let cases = picked(tables, moving, keep);
            let mut tally = Tally::default();
            cases.iter().for_each(|&case| tally.add(case));
            let reached = tables.iter().flatten().map(|held| {
                let days = 1..held.first().map_or(0, Vec::len);
                let reached = days.filter(|&day| {
                    let costed = |place: usize| cost(held[place][day], moving);
                    costed(least(costed, keep)) == best(held, day, moving)
                });
                reached.count()
            });
            let mut counts = [0usize; 3];
            for (ours, theirs) in cases.iter().zip(&spared) {
                let at = match ours.cost.cmp(&theirs.cost) {
                    std::cmp::Ordering::Less => 0,
                    std::cmp::Ordering::Equal => 1,
                    std::cmp::Ordering::Greater => 2,
                };
                counts[at] += 1;
            }
            let [less, same, more] = counts;
            print!("  {moving:>5}  {name:<9}");
            print_counts(&tally);
            print!(
                "  {:>5}  {less:>4}  {same:>4}  {more:>4}",
                reached.sum::<usize>()
            );
            print_worst(&tally, streams);
        }
    }
    let top = Hold::Spare(SPARES as u64);
    let (mut most, mut all, mut reach, mut still) = (0, 0usize, 0usize, 0usize);
    let cases = tables.iter().flatten().flat_map(|held| {
        let days = 1..held.first().map_or(0, Vec::len);
        days.flat_map(move |day| MOVES.map(|moving| (held, day, moving)))
    });
    for (held, day, moving) in cases {
        let costed = |place: usize| cost(held[place][day], moving);
        let first = least(costed, any);
        if let Hold::Spare(spare) = setting(first).hold {
            most = most.max(spare);
        }
        let tied = |place: usize| setting(place).hold == top && costed(place) == costed(first);
        let reached = (0..SETTINGS).any(tied);
        all += 1;
        reach += usize::from(reached);
        still += usize::from(reached && held[first][day].moved() == 0);
    }
    println!(
        "
Over these {all} cases and prices, the most spare in a first setting of least cost is
{most}; spares up to {SPARES} are run. In {reach} of them a spare of {SPARES} reaches the least cost
too, and in {still} of those the first setting of least cost starts and stops no worker
on the day."
    );
}

/// The setting a pool holds each day when it changes to the day before's
/// best only if the setting held cost more than a margin above that best
/// on that day, both held all week. The first day holds its own best.
fn held_by(held: &Held, moving: u128, margin: Option<u128>) -> Vec<usize> {
    let days = held.first().map_or(0, Vec::len);
    if days == 0 {
        return Vec::new();
    }
    let costed = |place: usize, day: usize| cost(held[place][day], moving);
    let mut holding = least(|place| costed(place, 0), any);
    let mut picks = Vec::with_capacity(days);
    for day in 0..days {
        if let (Some(margin), Some(before)) = (margin, day.checked_sub(1)) {
            let found = least(|place| costed(place, before), any);
            if costed(found, before) * (100 + margin) < costed(holding, before) * 100 {
                holding = found;
            }
        }
        picks.push(holding);
    }
    picks
}

/// One pool carried through the week while its setting changes at the
/// start of a day, under each margin and each price on a worker moved.
fn print_switched(streams: &[Stream], tables: &[Vec<Held>]) {
    println!(
        "
One pool carried through the week, its workers and waiting jobs kept when its setting
changes at the start of a day. It changes to the day before's best setting only when the
setting it holds cost more than a margin above that best on the day before, both as held
all week. Day 1 is run using its own best setting in hindsight; its end state starts day 2.
`never` keeps that initial setting. `changes` counts changes on days 3 to 7. Days 2 to 7
are judged against the least cost of a setting held all week. `best` counts days at or
below that minimum; `below` counts only those strictly below it. `at a change` compares
the sum on switch days with the same days under the entered settings held all week.
`entry` is the most workers started or stopped in the first minute of a switch day.\n"
    );
    println!(
        "  price  margin  changes  {COUNTS}  below     over  at a change  entry     worst  at"
    );
    for moving in MOVES {
        for margin in MARGINS {
            let mut tally = Tally::default();
            let (mut changes, mut below, mut entry) = (0usize, 0usize, 0u64);
            let (mut changed, mut unchanged) = (0u128, 0u128);
            for (stream, (warms, jobs)) in tables.iter().zip(streams).enumerate() {
                for (warm, held) in WARM.into_iter().zip(warms) {
                    let picks = held_by(held, moving, margin);
                    let Some(&last) = picks.last() else { continue };
                    let sized = |day: usize| size(setting(picks.get(day).copied().unwrap_or(last)));
                    let ran = replay(sized, warm, &jobs.jobs);
                    for day in 1..ran.len() {
                        let case = Case {
                            stream,
                            warm,
                            day: day + 1,
                            place: picks[day],
                            cost: cost(ran[day], moving),
                            best: best(held, day, moving),
                        };
                        below += usize::from(case.cost < case.best);
                        tally.add(case);
                        if picks[day] != picks[day - 1] {
                            changes += 1;
                            changed += case.cost;
                            unchanged += cost(held[picks[day]][day], moving);
                            entry = entry.max(ran[day].entry);
                        }
                    }
                }
            }
            match margin {
                Some(margin) => print!("  {moving:>5}  {margin:>5}%  {changes:>7}"),
                None => print!("  {moving:>5}   never  {changes:>7}"),
            }
            print_counts(&tally);
            print!(
                "  {below:>5}  {:>+6.1}%",
                apart(tally.cost, tally.best) as f64 / 10.0
            );
            if changes == 0 {
                print!("                    ");
            } else {
                let above = apart(changed, unchanged) as f64 / 10.0;
                print!("  {above:>+10.1}%  {entry:>5}");
            }
            let Some(worst) = tally.worst else {
                println!();
                continue;
            };
            println!(
                "  {:>+7.1}%  {}, warm-up {}, day {}",
                apart(worst.cost, worst.best) as f64 / 10.0,
                streams[worst.stream].name,
                worst.warm,
                worst.day
            );
        }
    }
}

/// Charges of five stations: the unit station at 0, the plastic and golden
/// stations at 1 and 2, and the two below the unit station.
const STATIONS: [f64; 5] = [-2.0, -1.0, 0.0, 1.0, 2.0];

/// A station as spare workers for a stream: the forward factor of its
/// charge times the stream's jobs a minute, to the nearest worker.
fn stationed(charge: f64, jobs: &[u64]) -> u64 {
    let (sum, minutes) = (jobs.iter().sum::<u64>(), jobs.len().max(1));
    (factor(charge) * sum as f64 / minutes as f64).round() as u64
}

/// What the days of a change did with the pool carried into them, what the
/// same days did under the station entered held all week, and the most
/// workers started or stopped in the first minute of a day of a change.
type Change = (Did, Did, u64);

/// Order the six-day carried/held ratios before rounding. The held costs in
/// this trace are positive, and even their cross products fit in u128.
fn compare_costs(left: Change, right: Change, moving: u128) -> std::cmp::Ordering {
    let lhs = cost(left.0, moving) * cost(right.1, moving);
    let rhs = cost(right.0, moving) * cost(left.1, moving);
    lhs.cmp(&rhs)
}

/// The whole stream changed from each station to each other at the start
/// of each day after the first, at one warm-up: by station left and then
/// by station entered.
fn left(spares: [u64; 5], warm: u64, jobs: &[u64]) -> [[Change; 5]; 5] {
    let at = |spare: u64| {
        size(Setting {
            horizon: 2,
            hold: Hold::Spare(spare),
        })
    };
    let held = spares.map(|spare| replay(|_| at(spare), warm, jobs));
    let cell = |from: usize, to: usize| {
        let mut sums = (Did::default(), Did::default(), 0);
        for change in 1..held[to].len() {
            let station = |day: usize| spares[if day < change { from } else { to }];
            let ran = replay(|day| at(station(day)), warm, jobs);
            sums.0 = sums.0.then(ran[change]);
            sums.1 = sums.1.then(held[to][change]);
            sums.2 = sums.2.max(ran[change].entry);
        }
        sums
    };
    std::array::from_fn(|from| std::array::from_fn(|to| cell(from, to)))
}

/// The whole stream changed from one station to another with its pool
/// carried, against the station entered held all week.
fn print_left(streams: &[Stream]) {
    let Some(whole) = streams.first() else { return };
    let spares = STATIONS.map(|charge| stationed(charge, &whole.jobs));
    println!(
        "
Leaving one station for another, on the whole week as one stream at a horizon of 2. A
station is the forward factor of a charge of -2, -1, 0, 1 or 2 times the stream's jobs a
minute, to the nearest spare worker:
{spares:?}.
The pool holds one station, then changes to another at the start of a day with its
workers and waiting jobs kept. Each cell sums six such changes, one at the start of each
of days 2 to 7: the cost of the day of the change less the cost of that day under the
station entered held all week, in worker-minutes at a price of 16 a worker moved.\n"
    );
    print!("  warm-up  from spare");
    spares
        .iter()
        .for_each(|spare| print!("  {:>5} {spare:<2}", "to"));
    println!();
    let cells = WARM.map(|warm| left(spares, warm, &whole.jobs));
    let added = |(carried, held, _): Change, moving: u128| {
        let whole = |cost: u128| i128::try_from(cost).unwrap_or(i128::MAX);
        whole(cost(carried, moving)) - whole(cost(held, moving))
    };
    for (warm, cells) in WARM.into_iter().zip(&cells) {
        for (from, row) in spares.into_iter().zip(cells) {
            print!("  {warm:>7}  {from:>10}");
            row.iter()
                .for_each(|&cell| print!("  {:>+8}", added(cell, 16)));
            println!();
        }
    }
    println!(
        "
At each price, the change that adds the largest part to the cost of its six days under
the station entered held all week, and the change that adds the least, each also in
worker-minutes. `entry` is the most workers started or stopped in the first minute of a
day of a change, over every change.\n"
    );
    println!(
        "  price   most added  worker-minutes  from  to  warm-up  least added  worker-minutes  from  to  warm-up  entry"
    );
    let all = || {
        let rows = WARM.into_iter().zip(&cells);
        let froms = rows
            .flat_map(|(warm, cells)| spares.into_iter().zip(cells).map(move |row| (warm, row)));
        froms.flat_map(|(warm, (from, row))| {
            let tos = spares
                .into_iter()
                .zip(row)
                .filter(move |&(to, _)| to != from);
            tos.map(move |(to, &cell)| (warm, from, to, cell))
        })
    };
    for moving in MOVES {
        let part = |cell: Change| apart(cost(cell.0, moving), cost(cell.1, moving));
        let most = all().max_by(|a, b| compare_costs(a.3, b.3, moving));
        let fewest = all().min_by(|a, b| compare_costs(a.3, b.3, moving));
        let entry = all().map(|(.., cell)| cell.2).max().unwrap_or(0);
        print!("  {moving:>5}");
        for (warm, from, to, cell) in most.into_iter().chain(fewest) {
            print!(
                "  {:>+10.1}%  {:>+14}  {from:>4}  {to:>2}  {warm:>7}",
                part(cell) as f64 / 10.0,
                added(cell, moving)
            );
        }
        println!("  {entry:>5}");
    }
}

fn main() {
    let option = std::env::args_os().nth(1);
    if option.as_deref() == Some(std::ffi::OsStr::new("--time-sizing")) {
        timing::print();
        return;
    }
    let arrivals = submits();
    let whole = || -> Vec<u64> { arrivals.iter().map(|row| row.iter().sum()).collect() };
    if option.as_deref() == Some(std::ffi::OsStr::new("--soaked-pairs")) {
        steps::soaked(&whole());
        return;
    }
    if option.as_deref() == Some(std::ffi::OsStr::new("--directional")) {
        steps::directional(&whole());
        return;
    }
    if option.as_deref() == Some(std::ffi::OsStr::new("--picked")) {
        steps::picked(&whole());
        return;
    }
    let streams = streams(&arrivals);
    if option.as_deref() == Some(std::ffi::OsStr::new("--soaked")) {
        soaked::print(
            &streams,
            HOLDS,
            |k| size(setting(k)),
            &[0, 1, 4, 16],
            |stream, warm| {
                held(warm, &stream.jobs)
                    .into_iter()
                    .map(|r| {
                        r.into_iter()
                            .map(|d| [(d.paid + d.waited) as u64, d.moved() as u64])
                            .collect()
                    })
                    .collect()
            },
        );
        return;
    }
    let tables = tables(&streams);
    let jobs: u64 = arrivals.iter().flatten().sum();
    println!(
        "{jobs} jobs arrive minute by minute for {} minutes, read as {} streams each served by a
pool of its own: the whole week; every 4th, 16th and 64th of its jobs; one job in 4, 16
and 64 kept by a repeatable lot; and each of its classes alone.

A pool follows the jobs waiting: each minute it needs the workers that would clear them
in a horizon of 1, 2, 4, 8 or 16 minutes, rounded up. It is held back in one of three
ways. `spare` keeps up to a number of spare workers above that, every whole number from 0
to {SPARES}, and does not move while the workers needed stay within them. `release` keeps no
spare and goes no lower in a minute than the whole part of its size divided by a factor,
so one worker may fall to none. `both ways` has that limit and also goes no higher than
its size times the factor rounded up, or one worker more than its size when that is
greater. The factor is the forward factor
of a charge of 1/32, 1/16, 1/8, 1/4, 1/2, 1 or 2, rounded to one part in 1048576; the last
two are the plastic and golden stations. That is {SETTINGS} settings. A new worker is ready
after a warm-up of 0, 1, 3 or 10 minutes and a ready worker finishes one job a minute,
which is a model and not a measurement.

Each stream is replayed once from an empty pool, and the workers and waiting jobs pass
from each day into the next; the minutes after the last arrival until no job is left
belong to the last day. Cost is worker-minutes paid, plus job-minutes waited, plus the
workers started and stopped at a price each of 0, 1, 4 or 16 worker-minutes. Workers still
held when the last job is done are not counted as stopped.",
        arrivals.len(),
        streams.len()
    );
    print_week(&tables);
    print_picked(&streams, &tables);
    print_switched(&streams, &tables);
    print_left(&streams);
    if let (Some(whole), Some(family)) = (streams.first(), tables.first()) {
        steps::print(&whole.jobs, family);
    }
    println!(
        "\nMeasured on this week only. The settings, prices and margins were chosen on it.
Days 2 to 7 use only earlier days to select a setting; the carried pool starts as stated."
    );
}

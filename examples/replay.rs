//! Replay a week of real job submissions through a pool that follows its
//! backlog, and judge the setting chosen on each day by the day after.
//!
//! ```sh
//! cargo run --release --example replay
//! ```

#[allow(dead_code)]
#[path = "stateless/rules.rs"]
mod input;
#[allow(dead_code)]
#[path = "follow/plant.rs"]
mod plant;
#[allow(dead_code)]
#[path = "redivide/rules.rs"]
mod rules;
#[allow(dead_code)]
#[path = "hunt/shop.rs"]
mod shop;
#[cfg(test)]
#[path = "replay/tests.rs"]
mod tests;
#[allow(dead_code)]
#[path = "day_ahead/week.rs"]
mod week;

use plant::{Follow, Plant, Size};
use rules::{Absorb, Rule};
use std::{cmp::Ordering, fmt, ops::RangeInclusive};
use week::{DAY, submits};

/// Jobs one ready worker finishes in a minute. Each job is one unit of work.
const RATE: u64 = 1;
/// Minutes a started worker takes to become ready.
const WARM: [u64; 4] = [0, 1, 3, 10];
const HORIZONS: [u64; 5] = [1, 2, 4, 8, 16];
const SLACKS: [u64; 3] = [0, 4, 16];
/// Every fixed size tried.
const FIXED: RangeInclusive<u64> = 1..=128;
/// The widths the week's demand is held within.
const WIDTHS: [u64; 6] = [1, 2, 4, 8, 16, 32];
/// Dividing afresh by largest remainders, and holding each class until the
/// class whose limit comes soonest must change.
const AFRESH: Rule = Rule::Remainders;
const HELD: Rule = Rule::Hold(Absorb::Soonest);
/// The heads of a following run's columns and of a fixed pool's.
const FOLLOWING: &str = "horizon  slack  ticks    paid   waited   moved  peak";
const POOL: &str = "size  divided  ticks    paid   waited   moved";

/// Totals of one finished run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Totals {
    ticks: u64,
    paid: u128,
    waited: u128,
    moved: u128,
    peak: u64,
}

/// The ticks, paid, waited and moved columns.
impl fmt::Display for Totals {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:>5}  {:>6}  {:>7}  {:>6}",
            self.ticks, self.paid, self.waited, self.moved
        )
    }
}

fn run(plant: Plant, size: Size, divide: Rule, arrivals: &[Vec<u64>]) -> Totals {
    let out = plant
        .run(size, divide, arrivals)
        .expect("a rate, sizes and divisions that can be made");
    Totals {
        ticks: out.ticks(),
        paid: out.paid,
        waited: out.waited(),
        moved: out.moved,
        peak: out.peak,
    }
}

/// A fixed pool and what it did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fixed {
    size: u64,
    divide: Rule,
    totals: Totals,
}

impl fmt::Display for Fixed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let divide = if self.divide == AFRESH {
            "afresh"
        } else {
            "held"
        };
        write!(f, "{:>4}  {divide:<7}  {}", self.size, self.totals)
    }
}

/// Every fixed size on the arrivals, under each of the two divisions.
fn every_fixed(plant: Plant, arrivals: &[Vec<u64>]) -> Vec<Fixed> {
    let one = |size, divide| Fixed {
        size,
        divide,
        totals: run(plant, Size::Fixed(size), divide, arrivals),
    };
    FIXED
        .flat_map(|size| [AFRESH, HELD].map(|divide| one(size, divide)))
        .collect()
}

/// The fixed pool that pays least among those that keep no more waiting;
/// among equals the one that waits less, then the smaller, then the one
/// that moves less.
fn cheapest(fixed: &[Fixed], waited: u128) -> Option<Fixed> {
    let within = fixed.iter().filter(|one| one.totals.waited <= waited);
    within
        .min_by_key(|one| {
            let Totals {
                paid,
                waited,
                moved,
                ..
            } = one.totals;
            (paid, waited, one.size, moved)
        })
        .copied()
}

/// A following setting: the horizon and the slack. The division is held.
type Setting = (u64, u64);

fn settings() -> impl Iterator<Item = Setting> {
    HORIZONS
        .into_iter()
        .flat_map(|horizon| SLACKS.map(|slack| (horizon, slack)))
}

/// A following run beside the fixed pool it is compared with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pair {
    setting: Setting,
    totals: Totals,
    fixed: Option<Fixed>,
}

impl Pair {
    fn of(plant: Plant, setting: Setting, arrivals: &[Vec<u64>], fixed: &[Fixed]) -> Self {
        let (horizon, slack) = setting;
        let follow = Follow {
            slack,
            ..Follow::at(horizon)
        };
        let totals = run(plant, Size::Follow(follow), HELD, arrivals);
        Self {
            setting,
            totals,
            fixed: cheapest(fixed, totals.waited),
        }
    }

    /// Whether this pays a smaller share of its fixed pool than `other`
    /// does of its own. A run no fixed pool matches has no share and is
    /// never the smaller.
    fn beats(&self, other: &Self) -> bool {
        match (self.fixed, other.fixed) {
            (Some(mine), Some(theirs)) => {
                self.totals.paid * theirs.totals.paid < other.totals.paid * mine.totals.paid
            }
            (Some(_), None) => true,
            (None, _) => false,
        }
    }
}

/// The following columns, the fixed pool's, and following's paid as a whole
/// percentage of the pool's, rounded down.
impl fmt::Display for Pair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (horizon, slack) = self.setting;
        write!(
            f,
            "{horizon:>7}  {slack:>5}  {}  {:>4}",
            self.totals, self.totals.peak
        )?;
        match self.fixed {
            Some(fixed) => write!(
                f,
                "   {fixed}  {:>4}%",
                self.totals.paid * 100 / fixed.totals.paid
            ),
            None => write!(f, "   no fixed pool waits this little"),
        }
    }
}

/// The pair that pays the smallest share of its fixed pool; the earliest
/// among equals.
fn best(pairs: &[Pair]) -> Pair {
    let mut best = pairs[0];
    for &pair in &pairs[1..] {
        if pair.beats(&best) {
            best = pair;
        }
    }
    best
}

fn swept(plant: Plant, arrivals: &[Vec<u64>], fixed: &[Fixed]) -> Vec<Pair> {
    settings()
        .map(|setting| Pair::of(plant, setting, arrivals, fixed))
        .collect()
}

/// Every swept setting on the whole week, each beside its fixed pool.
fn week(plant: Plant, arrivals: &[Vec<u64>]) {
    println!(
        "\nwarm-up {}, the whole week\n  {FOLLOWING}   {POOL}  share",
        plant.warm
    );
    let fixed = every_fixed(plant, arrivals);
    for pair in swept(plant, arrivals, &fixed) {
        println!("  {pair}");
    }
}

/// Each day after the first under the setting that paid the smallest share
/// the day before, above that day's own best and the day before's fixed
/// pool.
fn daily(plant: Plant, days: &[&[Vec<u64>]]) {
    let fixed: Vec<Vec<Fixed>> = days.iter().map(|day| every_fixed(plant, day)).collect();
    let pairs: Vec<Vec<Pair>> = days
        .iter()
        .zip(&fixed)
        .map(|(day, fixed)| swept(plant, day, fixed))
        .collect();
    println!(
        "\nwarm-up {}, each day alone\n  day       {FOLLOWING}   {POOL}  share",
        plant.warm
    );
    let (mut judged, mut same, mut cheaper, mut both) = (0, 0, 0, 0);
    let (mut less, mut level, mut more) = (0, 0, 0);
    for today in 1..days.len() {
        let chosen = best(&pairs[today - 1]);
        let find = |setting| pairs[today].iter().find(|pair| pair.setting == setting);
        let kept = find(chosen.setting).expect("the same sweep on every day");
        let hindsight = best(&pairs[today]);
        println!("  {:>3} kept  {kept}\n      best  {hindsight}", today + 1);
        same += u32::from(!hindsight.beats(kept));
        let aged = chosen.fixed.and_then(|old| {
            let same = |one: &&Fixed| (one.size, one.divide) == (old.size, old.divide);
            fixed[today].iter().find(same)
        });
        let Some(aged) = aged else {
            println!("      pool  no fixed pool waited as little the day before");
            continue;
        };
        println!("      pool  {:52}   {aged}", "");
        let pays = kept.totals.paid < aged.totals.paid;
        judged += 1;
        cheaper += u32::from(pays);
        match kept.totals.waited.cmp(&aged.totals.waited) {
            Ordering::Less => less += 1,
            Ordering::Equal => level += 1,
            Ordering::Greater => more += 1,
        }
        both += u32::from(pays && kept.totals.waited <= aged.totals.waited);
    }
    println!(
        "  warm-up {}: the kept setting paid the day's smallest share on {same} of {} days;\n  \
         against the day before's pool it paid less on {cheaper} of {judged}; it waited less \
         on {less}, the same\n  on {level} and more on {more}; it paid less and waited no more \
         on {both}",
        plant.warm,
        days.len() - 1
    );
}

/// The week's demand measured as the stateless study measures an input.
fn demand(arrivals: &[Vec<u64>]) {
    let demands: Vec<u64> = arrivals
        .iter()
        .map(|row| row.iter().sum::<u64>().div_ceil(RATE))
        .collect();
    let (&before, rest) = demands.split_first().expect("a first minute");
    let runs = input::runs(before, rest);
    let moved = |rule| input::moved(rule, before, rest).expect("a rule that can be followed");
    let exact = moved(input::Rule::Exact);
    println!(
        "\nthe workers to finish each minute's submissions within the minute\n  {} minutes; \
         exact following travels {exact} in {} one-way runs, the longest {}\n  width    held   \
         saved  at most",
        demands.len(),
        runs.len(),
        runs.iter().max().expect("a run"),
    );
    for width in WIDTHS {
        let held = moved(input::Rule::Hold {
            under: 0,
            over: width,
        });
        let bound = input::saving_bound(&runs, width);
        assert!(held <= exact && exact - held <= bound);
        println!("  {width:>5}  {held:>6}  {:>6}  {bound:>7}", exact - held);
    }
}

fn main() {
    let arrivals = submits();
    let days: Vec<&[Vec<u64>]> = arrivals.chunks(DAY).collect();
    let jobs = |minutes: &[Vec<u64>]| minutes.iter().flatten().sum::<u64>();
    let busiest = |minutes: &[Vec<u64>]| minutes.iter().map(|row| row.iter().sum::<u64>()).max();
    println!(
        "{} minutes of job submissions in {} scheduling classes from a public trace of a compute \
         cluster:\n{} jobs in {} days. Only submission times are used. Each job is one unit of \
         work and one\nready worker finishes {RATE} a minute; that is a model, not a \
         measurement.",
        arrivals.len(),
        arrivals[0].len(),
        jobs(&arrivals),
        days.len(),
    );
    println!("  day   jobs  most in a minute");
    for (day, minutes) in days.iter().enumerate() {
        println!(
            "  {:>3}  {:>5}  {:>16}",
            day + 1,
            jobs(minutes),
            busiest(minutes).expect("a minute")
        );
    }
    println!(
        "\nFollowing sets the pool to the workers that would clear what is waiting within the \
         horizon,\nkept while it is no lower than that and at most the slack above; its \
         division among the\nclasses is held. Beside each following row is the fixed pool of \
         {} to {} workers, divided\nafresh or held, that pays least among those that keep no \
         more waiting, chosen with the\nwhole stretch known; a fixed pool's peak is its size. \
         Paid is worker-minutes; waited is\nthe jobs left when each minute ended, summed; \
         moved is workers started plus stopped in\nthe classes; share is following's paid \
         over the fixed pool's, rounded down.\n\nEach day is also replayed alone, from an \
         empty pool with nothing waiting. On a day after\nthe first, kept is the setting that \
         paid the smallest share the day before, best is the\nsetting that pays the smallest \
         share on the day itself, and pool is the fixed pool the\nkept setting was compared \
         with the day before, run on the new day.",
        FIXED.start(),
        FIXED.end(),
    );
    for warm in WARM {
        let plant = Plant { rate: RATE, warm };
        week(plant, &arrivals);
        daily(plant, &days);
    }
    demand(&arrivals);
}

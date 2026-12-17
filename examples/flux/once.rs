//! One change of band made midway, and one taken back.

use super::throttle::STATIONS;
use crate::{DAY, MOVES, Price, WARM, Week, hours, percent};

/// Minutes after which a change is taken back.
const GAPS: [usize; 5] = [1, 5, 15, 60, 240];
/// The changes taken back: two neighbouring bands and the two furthest
/// apart, each way.
const PAIRS: [(u64, u64); 4] = [(10, 15), (15, 10), (7, 24), (24, 7)];
/// Minutes a change is felt, counted up to each.
const FELT: [usize; 4] = [0, 15, 60, 240];

/// The minutes a pool is asked for: each hour of days 2 to 7, and each gap
/// after each hour of days 2 to 6.
pub(crate) fn times() -> impl Iterator<Item = usize> {
    let back = hours(6).flat_map(|at| GAPS.map(|gap| at + gap));
    hours(7).chain(back)
}

/// Prices summed over cases.
#[derive(Clone, Copy, Default)]
struct Sum {
    cases: u64,
    paid: i128,
    waited: i128,
    moved: i128,
    felt: usize,
    longest: usize,
    open: u64,
}

impl Sum {
    fn add(&mut self, price: Price) {
        self.cases += 1;
        self.paid += price.paid;
        self.waited += price.waited;
        self.moved += price.moved;
        self.felt += price.felt;
        self.longest = self.longest.max(price.felt);
        self.open += u64::from(price.open);
    }

    fn at(self, moving: u64) -> i128 {
        self.paid + self.waited + i128::from(moving) * self.moved
    }

    /// The mean minutes a change is felt, for display.
    fn felt(self) -> f64 {
        self.felt as f64 / self.cases as f64
    }
}

/// One change: where it was made and what it cost.
#[derive(Clone, Copy, Default)]
struct Made {
    from: u64,
    to: u64,
    at: usize,
    warm: u64,
    price: Price,
}

impl Made {
    fn print(self, label: &str, moving: u64, day: u128) {
        println!(
            "  {label} {} ({:.2}% of the day after): from {} to {} spare, hour {} of day {}, warm-up {}",
            self.price.at(moving),
            percent(self.price.at(moving), day),
            self.from,
            self.to,
            self.at % DAY / 60,
            self.at / DAY + 1,
            self.warm
        );
    }
}

/// How many of `parts` are above zero, zero, and below.
fn signs(parts: impl Iterator<Item = i128>) -> [usize; 3] {
    parts.fold([0; 3], |mut counts, part| {
        counts[(1 - part.signum()) as usize] += 1;
        counts
    })
}

/// The hours with the greatest and the least of `sums`, and how many hours
/// have each sum.
fn ends(sums: &[i128]) -> [(usize, i128, usize); 2] {
    let pick = |best: i128| {
        let first = sums.iter().position(|&sum| sum == best).unwrap_or(0);
        (first, best, sums.iter().filter(|&&sum| sum == best).count())
    };
    let most = sums.iter().copied().max().unwrap_or(0);
    let least = sums.iter().copied().min().unwrap_or(0);
    [pick(most), pick(least)]
}

/// Every change made midway, in the order run: by warm-up, hour of the
/// week, band left and band entered.
fn midway(weeks: &[Week]) -> Vec<Made> {
    let pairs = || {
        STATIONS
            .into_iter()
            .flat_map(|from| STATIONS.map(|to| (from, to)))
    };
    let mut made = Vec::with_capacity(weeks.len() * hours(7).count() * 20);
    for week in weeks {
        for at in hours(7) {
            for (from, to) in pairs().filter(|(from, to)| from != to) {
                made.push(Made {
                    from,
                    to,
                    at,
                    warm: week.warm,
                    price: week.price(from, &[(at, to)]),
                });
            }
        }
    }
    made
}

fn print_midway(weeks: &[Week]) {
    let made = midway(weeks);
    let week = |warm| weeks.iter().find(|week| week.warm == warm);
    let day = |made: &Made, moving| {
        week(made.warm).map_or(0, |week| week.span(made.to, made.at, DAY, moving))
    };
    let mut by_hour = [Sum::default(); 24];
    let mut day_after = [[0u128; MOVES.len()]; 24];
    let mut all = Sum::default();
    for change in &made {
        let hour = change.at % DAY / 60;
        by_hour[hour].add(change.price);
        all.add(change.price);
        for (sum, moving) in day_after[hour].iter_mut().zip(MOVES) {
            *sum += day(change, moving);
        }
    }
    println!();
    println!("One change made midway");
    println!();
    println!("A pool that held one band since the week began changes to another at a");
    println!("stated minute and keeps it. Bands of 7, 10, 15, 20 and 24 spare workers,");
    println!("every ordered pair; each hour of days 2 to 7, counted from the start of the");
    println!(
        "trace's day; each warm-up: {} changes an hour. The price of each is summed",
        by_hour[0].cases
    );
    println!("until its pool agrees with the pool that held the entered band all week.");
    println!("The percent is that sum against the entered band's cost, held all week,");
    println!("over the 1440 minutes after each change, or to the end of its run. `open`");
    println!("counts changes whose pools had not agreed when the run ended. `jobs` is");
    println!("the jobs that arrive in that hour, summed over the six days.");
    println!();
    println!(
        "hour   jobs  felt mean  longest  open | price at 0       at 1       at 4      at 16 |    at 0    at 1    at 4   at 16"
    );
    let jobs = weeks.first().map_or(&[][..], |week| week.jobs);
    let arriving = |hour: usize| -> u64 {
        let begins = hours(7).filter(|at| at % DAY / 60 == hour);
        begins.flat_map(|at| jobs.iter().skip(at).take(60)).sum()
    };
    for (hour, (sum, day)) in by_hour.iter().zip(&day_after).enumerate() {
        print!(
            "{hour:4}  {:5}  {:9.1}  {:7}  {:4} |",
            arriving(hour),
            sum.felt(),
            sum.longest,
            sum.open
        );
        for moving in MOVES {
            print!(" {:10}", sum.at(moving));
        }
        print!(" |");
        for (moving, &day) in MOVES.into_iter().zip(day) {
            print!(" {:6.3}%", percent(sum.at(moving), day));
        }
        println!();
    }
    println!();
    println!(
        "All {} changes: {} worker-minutes paid, {} job-minutes waited and {} workers",
        all.cases, all.paid, all.waited, all.moved
    );
    println!(
        "moved above the entered bands; felt {:.1} minutes on average, {} left open.",
        all.felt(),
        all.open
    );
    let [more, same, fewer] = signs(made.iter().map(|made| made.price.moved));
    println!(
        "Workers moved: more than the entered band in {more} changes, as many in {same}, fewer in {fewer}."
    );
    compare_traffic(&made, jobs);
    print_midway_totals(&made, by_hour, &day_after, all, day);
}

fn print_midway_totals(
    made: &[Made],
    by_hour: [Sum; 24],
    day_after: &[[u128; MOVES.len()]; 24],
    all: Sum,
    day: impl Fn(&Made, u64) -> u128,
) {
    print!("Felt for at most");
    let mut within = 0;
    for most in FELT {
        within = made.iter().filter(|made| made.price.felt <= most).count();
        print!(" {most} minutes in {within} changes,");
    }
    let longest = made.iter().rev().max_by_key(|made| made.price.felt);
    let longest = longest.copied().unwrap_or_default();
    println!(" for longer in {}.", made.len() - within);
    println!(
        "Felt longest: {} minutes, from {} to {} spare at hour {} of day {}, warm-up {}; the first such change in the order run.",
        longest.price.felt,
        longest.from,
        longest.to,
        longest.at % DAY / 60,
        longest.at / DAY + 1,
        longest.warm
    );
    for (at, moving) in MOVES.into_iter().enumerate() {
        let sums = by_hour.map(|sum| sum.at(moving));
        let [(most, dear, most_ties), (least, cheap, least_ties)] = ends(&sums);
        let days: u128 = day_after.iter().map(|day| day[at]).sum();
        let [cost, nothing, saving] = signs(made.iter().map(|made| made.price.at(moving)));
        println!(
            "price {moving:2}: all hours {} ({:.3}%); dearest hour {most} ({dear}, {most_ties} hour at that sum), cheapest hour {least} ({cheap}, {least_ties} hour at that sum)",
            all.at(moving),
            percent(all.at(moving), days),
        );
        println!("  a cost in {cost} changes, nothing in {nothing}, a saving in {saving}");
        // The first of each in the order run.
        let dearest = made.iter().rev().max_by_key(|made| made.price.at(moving));
        let saving = made.iter().min_by_key(|made| made.price.at(moving));
        for (label, change) in [
            ("dearest single change", dearest),
            ("largest saving", saving),
        ] {
            if let Some(change) = change {
                change.print(label, moving, day(change, moving));
            }
        }
    }
}

fn compare_traffic(made: &[Made], jobs: &[u64]) {
    // Each change by the jobs arriving in the hour it begins: the quieter
    // half of those hours of the week against the busier, an hour at the
    // middle count going to the busier.
    let after = |at: usize| -> u64 { jobs.iter().skip(at).take(60).sum() };
    let mut counts: Vec<u64> = hours(7).map(after).collect();
    counts.sort_unstable();
    let middle = counts.get(counts.len() / 2).copied().unwrap_or(0);
    let mut halves = [Sum::default(); 2];
    for change in made {
        halves[usize::from(after(change.at) >= middle)].add(change.price);
    }
    for (half, sum) in ["fewer than", "at least"].into_iter().zip(halves) {
        print!(
            "Made before an hour of {half} {middle} jobs: {} changes, price",
            sum.cases
        );
        for moving in MOVES {
            print!(" {} at {moving},", sum.at(moving));
        }
        println!(" felt {:.1} minutes on average.", sum.felt());
    }
}

fn print_back(weeks: &[Week]) {
    println!();
    println!("A change taken back");
    println!();
    println!("The band changes and after a gap changes back. `taken back` prices the");
    println!("pair against the stitched baseline. `alone` adds the price of the first");
    println!("change made alone to the price of the return made alone, by a pool that");
    println!("had held the other band since the week began. Each hour of days 2 to 6,");
    println!(
        "each warm-up: {} cases a row, summed. `of alone` is shown where the two",
        hours(6).count() * WARM.len()
    );
    println!("alone sum to a cost. `felt` is the mean minutes after the return.");
    println!();
    println!("from  to  gap  price | taken back      alone   of alone   felt");
    for (from, to) in PAIRS {
        for gap in GAPS {
            let (mut pair, mut alone) = (Sum::default(), Sum::default());
            for week in weeks {
                for at in hours(6) {
                    pair.add(week.price(from, &[(at, to), (at + gap, from)]));
                    alone.add(week.price(from, &[(at, to)]));
                    alone.add(week.price(to, &[(at + gap, from)]));
                }
            }
            for moving in MOVES {
                let (back, apart) = (pair.at(moving), alone.at(moving));
                print!("{from:4}  {to:2}  {gap:3}  {moving:5} | {back:10} {apart:10}");
                match u128::try_from(apart) {
                    Ok(apart) if apart > 0 => print!("  {:8.1}%", percent(back, apart)),
                    _ => print!("  {:>9}", "-"),
                }
                println!("  {:5.1}", pair.felt());
            }
        }
    }
}

pub(crate) fn print(weeks: &[Week]) {
    print_midway(weeks);
    print_back(weeks);
}

//! A band that never stops changing: at seeded random times, and chosen
//! again from the minutes just past.

use super::plans::{SEEDS, Share, Weighed, best_held, best_local, drawn, requests, weigh};
use super::throttle::{DWELLS, START, STATIONS};
use super::{lookback, memory, nested};
use crate::{Change, MOVES, Week, percent};
use std::cmp::Ordering;

/// Mean minutes between random changes.
const GAPS: [usize; 5] = [240, 60, 15, 5, 1];
/// A plan chosen from the data. Every `gap` minutes the pool takes the
/// station whose run, held all week, cost least over the `gap` minutes
/// just past at this price on a move: the first such station on a tie.
fn chosen(week: &Week, gap: usize, moving: u64) -> Vec<Change> {
    let mut held = STATIONS[START];
    let mut plan = vec![(0, held)];
    for (at, best) in requests(week, gap, gap, moving) {
        if best != held {
            plan.push((at, best));
            held = best;
        }
    }
    plan
}

fn print_held(weeks: &[Week]) {
    println!();
    println!("A band that never stops changing");
    println!();
    println!("For reference, each station held all week: its cost at each price on a");
    println!("worker moved, the most workers started or stopped in one minute and the");
    println!("most jobs left waiting when a minute ended.");
    println!();
    println!(
        "warm  spare |    cost at 0       at 1       at 4      at 16 | largest step  most waiting"
    );
    for week in weeks {
        for spare in STATIONS {
            print!("{:4}  {spare:5} |", week.warm);
            for moving in MOVES {
                print!(" {:10}", week.span(spare, 0, usize::MAX, moving));
            }
            let line = week.line(spare);
            println!(
                " | {:12}  {:12}",
                line.iter().map(|minute| minute.moved).max().unwrap_or(0),
                line.iter().map(|minute| minute.waiting).max().unwrap_or(0)
            );
        }
    }
}

/// Whether one seed's price is a smaller share of its baseline than
/// another's, on whole numbers.
fn share(moving: u64) -> impl Fn(&(u64, Weighed), &(u64, Weighed)) -> Ordering {
    move |a, b| {
        let left = a.1.price.at(moving) * b.1.base(moving) as i128;
        left.cmp(&(b.1.price.at(moving) * a.1.base(moving) as i128))
    }
}

/// Every seed's plan weighed, with its seed.
type Seeds = Vec<(u64, Weighed)>;

fn smaller(a: &&Share, b: &&Share) -> Ordering {
    (a.0 * b.1 as i128).cmp(&(b.0 * a.1 as i128))
}

/// Print the least and the greatest share among the rows of each gap,
/// ranked on whole numbers, the first of each in row order on a tie.
fn print_ends(what: &str, gaps: &[usize], rows: &[(usize, Share)]) {
    for &gap in gaps {
        let of_gap = || rows.iter().filter(|row| row.0 == gap).map(|row| &row.1);
        let (least, most) = (of_gap().min_by(smaller), of_gap().rev().max_by(smaller));
        let (Some(least), Some(most)) = (least, most) else {
            continue;
        };
        println!(
            "gap {gap:4}: {what} from {:.2}% (warm-up {}, price {}) to {:.2}% (warm-up {}, price {})",
            percent(least.0, least.1),
            least.2,
            least.3,
            percent(most.0, most.1),
            most.2,
            most.3
        );
    }
}

/// Prints the random plans and returns, for each row of gap, warm-up and
/// price, their summed cost over the least-cost station held all week.
fn print_drawn(weeks: &[Week]) -> Vec<(usize, Share)> {
    let cells = GAPS
        .into_iter()
        .flat_map(|gap| weeks.iter().map(move |week| (gap, week)));
    let drawn: Vec<(usize, &Week, Seeds)> = cells
        .map(|(gap, week)| {
            let weighed = |seed| (seed, weigh(week, &drawn(gap, seed, week.jobs.len())));
            (gap, week, (1..=SEEDS).map(weighed).collect())
        })
        .collect();
    println!();
    println!("Changed at random. Outside a burst, each minute after the first begins an");
    println!("event with one chance in the stated gap: a step to a neighbour, a jump to one at");
    println!("least two away, a return to the station before, or a burst of three steps");
    println!("in three minutes, each as likely. Every plan starts at 15 spare. Seeds 1");
    println!("to {SEEDS}, every one counted and summed: the changes made, what they added");
    println!("above the stitched baseline in worker-minutes paid, job-minutes waited");
    println!("and workers moved, and over all seeds the most workers started or");
    println!("stopped in one minute and the most jobs left waiting.");
    println!();
    println!("Single seeds: signed price in worker-minutes above each plan's stitched baseline.");
    println!(" gap  warm  seed  changes  largest step  most waiting | at 0  at 1  at 4  at 16");
    for (gap, week, seeds) in &drawn {
        for (seed, run) in seeds {
            print!(
                "{gap:4}  {:4}  {seed:4}  {:7}  {:12}  {:12} |",
                week.warm, run.changes, run.jump, run.peak
            );
            for moving in MOVES {
                print!("  {}", run.price.at(moving));
            }
            println!();
        }
    }
    println!();
    println!(" gap  warm | changes       paid     waited      moved | largest step  most waiting");
    for (gap, week, seeds) in &drawn {
        let sum = |part: fn(&Weighed) -> i128| seeds.iter().map(|seed| part(&seed.1)).sum::<i128>();
        println!(
            "{gap:4}  {:4} | {:7} {:10} {:10} {:10} | {:12}  {:12}",
            week.warm,
            seeds.iter().map(|seed| seed.1.changes).sum::<u64>(),
            sum(|weighed| weighed.price.paid),
            sum(|weighed| weighed.price.waited),
            sum(|weighed| weighed.price.moved),
            seeds.iter().map(|seed| seed.1.jump).max().unwrap_or(0),
            seeds.iter().map(|seed| seed.1.peak).max().unwrap_or(0)
        );
    }
    let rows = |keep: fn(&Weighed) -> bool| {
        let all = |seeds: &Seeds| seeds.iter().all(|seed| keep(&seed.1));
        drawn.iter().filter(|row| all(&row.2)).count()
    };
    let sums = |part: fn(&Weighed) -> i128, keep: fn(i128) -> bool| {
        let sum = |seeds: &Seeds| seeds.iter().map(|seed| part(&seed.1)).sum::<i128>();
        drawn.iter().filter(|row| keep(sum(&row.2))).count()
    };
    println!();
    println!(
        "Of {} rows the plans in sum moved more workers than the baseline in {}, waited more in {} and paid less in {}; every single seed moved more in {} rows.",
        drawn.len(),
        sums(|weighed| weighed.price.moved, |sum| sum > 0),
        sums(|weighed| weighed.price.waited, |sum| sum > 0),
        sums(|weighed| weighed.price.paid, |sum| sum < 0),
        rows(|weighed| weighed.price.moved > 0)
    );
    println!();
    println!("The same plans at each price on a worker moved. `price` is the summed");
    println!("price of the changes against the summed stitched baseline. `least` and");
    println!("`most` are single seeds, named, ranked on whole numbers, the first on a");
    println!("tie; the most is the worst seed. `over best` is the summed cost against");
    println!("the least-cost station held all week, taken once for each seed.");
    println!();
    println!(" gap  warm  price |   price        least         most | over best");
    let mut prices = Vec::with_capacity(drawn.len() * MOVES.len());
    let mut overs = Vec::with_capacity(drawn.len() * MOVES.len());
    for (gap, week, seeds) in &drawn {
        for moving in MOVES {
            let price: i128 = seeds.iter().map(|seed| seed.1.price.at(moving)).sum();
            let base: u128 = seeds.iter().map(|seed| seed.1.base(moving)).sum();
            let cost: i128 = seeds.iter().map(|seed| seed.1.cost(moving)).sum();
            let best = best_held(week, moving) * u128::from(SEEDS);
            print!(
                "{gap:4}  {:4}  {moving:5} | {:6.2}%",
                week.warm,
                percent(price, base)
            );
            // The first least and the first most.
            let least = seeds.iter().min_by(|a, b| share(moving)(a, b));
            let most = seeds.iter().rev().max_by(|a, b| share(moving)(a, b));
            for (seed, weighed) in [least, most].into_iter().flatten() {
                let part = percent(weighed.price.at(moving), weighed.base(moving));
                print!("  {part:6.2}% ({seed:2})");
            }
            println!(" | {:8.2}%", percent(cost - best as i128, best));
            prices.push((*gap, (price, base, week.warm, moving)));
            overs.push((*gap, (cost - best as i128, best, week.warm, moving)));
        }
    }
    println!();
    print_ends("price", &GAPS, &prices);
    println!();
    print_ends("over best", &GAPS, &overs);
    overs
}

/// Smallest whole fee per switch that consumes the chooser's advantage.
pub(crate) fn whole_fee(margin: i128, changes: u64) -> Option<u128> {
    if margin <= 0 {
        Some(0)
    } else if changes == 0 {
        None
    } else {
        Some((margin as u128).div_ceil(u128::from(changes)))
    }
}

fn print_chosen(weeks: &[Week], random: &[(usize, Share)]) {
    println!();
    println!("Chosen again from the minutes just past. Every station is run beside the");
    println!("pool on the jobs seen so far. At every gap the pool takes the station");
    println!("whose run cost least over the gap just ended at the row's price, the");
    println!("first such station on a tie; it starts at 15 spare. No seed and nothing");
    println!("from later minutes: these are decisions made from the recorded week.");
    println!("`price` is the price of the changes against the stitched baseline. `over");
    println!("best` is the plan's cost against the least-cost station held all week.");
    println!("`over local` is its cost against the least any station's run cost in");
    println!("each gap of the week taken alone, summed. Both marks are known only");
    println!("afterwards, and no pool could run the local one: nothing is charged");
    println!("where one gap's station gives way to the next.");
    println!("The last columns price actual changes of setting, not polls or worker moves.");
    println!("A fraction gives the fee at a tie; the plan wins strictly below it.");
    println!("`whole` is the first integer fee at which holding costs no more.");
    println!();
    println!(
        " gap  warm  price | changes    price | largest step  most waiting  over best  over local | plan  held  held-plan  whole  switch fee"
    );
    let (mut prices, mut overs, mut locals) = (Vec::new(), Vec::new(), Vec::new());
    for gap in DWELLS {
        let mut fees = [0usize; 4];
        for week in weeks {
            for moving in MOVES {
                let weighed = weigh(week, &chosen(week, gap, moving));
                let (best, local) = (best_held(week, moving), best_local(week, gap, moving));
                let (price, cost) = (weighed.price.at(moving), weighed.cost(moving));
                let margin = best as i128 - cost;
                let outcome = match (margin.cmp(&0), weighed.changes) {
                    (Ordering::Greater, _) => 0,
                    (Ordering::Equal, 0) => 1,
                    (Ordering::Less, _) => 2,
                    (Ordering::Equal, _) => 3,
                };
                fees[outcome] += 1;
                print!(
                    "{gap:4}  {:4}  {moving:5} | {:7}  {:6.2}% | {:12}  {:12}  {:8.2}%  {:9.2}% | {cost}  {best}  {margin:9}  ",
                    week.warm,
                    weighed.changes,
                    percent(price, weighed.base(moving)),
                    weighed.jump,
                    weighed.peak,
                    percent(cost - best as i128, best),
                    percent(cost - local as i128, local)
                );
                match whole_fee(margin, weighed.changes) {
                    Some(fee) => print!("{fee}  "),
                    None => print!("none  "),
                }
                match (margin.cmp(&0), weighed.changes) {
                    (Ordering::Less, _) => println!("never wins"),
                    (Ordering::Equal, 0) => println!("always ties"),
                    (Ordering::Equal, _) => println!("ties only at zero"),
                    (Ordering::Greater, 0) => println!("always wins"),
                    (Ordering::Greater, count) => println!("{margin}/{count}"),
                }
                prices.push((gap, (price, weighed.base(moving), week.warm, moving)));
                overs.push((gap, (cost - best as i128, best, week.warm, moving)));
                locals.push((gap, (cost - local as i128, local, week.warm, moving)));
            }
        }
        let [ahead, tied, behind, zero] = fees;
        println!(
            "fee cases {gap}: {ahead} ahead at zero, {tied} tied at every fee, {behind} behind at zero, {zero} tied only at zero"
        );
    }
    println!();
    println!("The plan chosen again beside the random plans at the same gap, warm-up");
    println!("and price, each as its cost over the least-cost station held all week,");
    println!("the random plans summed over their seeds:");
    for gap in GAPS {
        let mut counts = [0usize; 3];
        for (_, mine) in overs.iter().filter(|row| row.0 == gap) {
            let same =
                |row: &&(usize, Share)| row.0 == gap && (row.1.2, row.1.3) == (mine.2, mine.3);
            if let Some((_, theirs)) = random.iter().find(same) {
                counts[(smaller(&mine, &theirs) as i8 + 1) as usize] += 1;
            }
        }
        println!(
            "gap {gap:4}: chosen again is over the best by less in {} of {} rows, by as much in {}, by more in {}",
            counts[0],
            counts.iter().sum::<usize>(),
            counts[1],
            counts[2]
        );
    }
    for (what, rows) in [
        ("price", &prices),
        ("over best", &overs),
        ("over local", &locals),
    ] {
        println!();
        print_ends(what, &DWELLS, rows);
    }
    memory::print(weeks, &overs);
}

pub(crate) fn print(weeks: &[Week]) {
    print_held(weeks);
    let random = print_drawn(weeks);
    print_chosen(weeks, &random);
    nested::print(weeks);
    lookback::print(weeks);
}

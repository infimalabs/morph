//! One change split into equal steps along an interval, and single changes
//! of each size.

use super::change_grid::{ENDS, Sums, add, starts};
use super::spacing;
use crate::{Change, MOVES, WARM, Week, hours, percent};

/// Equal steps a change is made in; one is the change made at once.
const STEPS: [u64; 5] = [1, 2, 4, 8, 16];
/// Minutes the steps are spread across, the first at its start.
const SPANS: [usize; 3] = [16, 64, 256];

/// The steps of the change from one end to the other begun at `at`: more
/// spare when `up`, less when not.
fn plan(up: bool, steps: u64, span: usize, at: usize) -> impl Iterator<Item = Change> {
    let part = (ENDS.1 - ENDS.0) / steps;
    (0..steps).map(move |step| {
        let done = (step + 1) * part;
        let spare = if up { ENDS.0 + done } else { ENDS.1 - done };
        (at + step as usize * span / steps as usize, spare)
    })
}

/// The minutes a pool is asked for: every step of every split change.
pub(crate) fn times() -> impl Iterator<Item = usize> {
    let split = |at| {
        SPANS
            .into_iter()
            .flat_map(move |span| plan(true, 16, span, at))
    };
    starts().flat_map(split).map(|(at, _)| at)
}

/// The price of the whole split change and of its steps each made alone,
/// by a pool that had held that step's band since the week began; summed
/// over every start and warm-up.
fn split(weeks: &[Week], up: bool, steps: u64, span: usize) -> (Sums, Sums) {
    let (mut whole, mut parts) = (Sums::default(), Sums::default());
    let from = if up { ENDS.0 } else { ENDS.1 };
    let mut changes = Vec::with_capacity(steps as usize);
    for week in weeks {
        for at in starts() {
            changes.clear();
            changes.extend(plan(up, steps, span, at));
            add(&mut whole, week.price(from, &changes));
            let mut held = from;
            for &change in &changes {
                add(&mut parts, week.price(held, &[change]));
                held = change.1;
            }
        }
    }
    (whole, parts)
}

fn print_row(way: &str, span: Option<usize>, steps: u64, sums: &(Sums, Sums), once: &Sums) {
    for (at, moving) in MOVES.into_iter().enumerate() {
        let (whole, parts) = (sums.0[at], sums.1[at]);
        match span {
            Some(span) => print!("{way:4}  {span:4}  {steps:5}"),
            None => print!("{way:4}     -  {steps:5}"),
        }
        print!("  {moving:5} | {whole:9}  {parts:9}");
        for under in [parts, once[at]] {
            match u128::try_from(under) {
                Ok(under) if under > 0 => print!("  {:10.1}%", percent(whole, under)),
                _ => print!("  {:>11}", "-"),
            }
        }
        println!();
    }
}

fn print_split(weeks: &[Week]) {
    let cases = starts().count() * WARM.len();
    println!();
    println!("One change split into steps along an interval");
    println!();
    println!(
        "The band goes from {} to {} spare workers (up) or back (down), at once or in",
        ENDS.0, ENDS.1
    );
    println!("2, 4, 8 or 16 equal steps spread across 16, 64 or 256 minutes, the first");
    println!("step at the start. `whole` prices the plan against the stitched baseline.");
    println!("`steps alone` adds the price of each step made alone at its own minute by");
    println!("a pool that had held that step's band since the week began. `of at once`");
    println!("is the whole against the same change made at once at the start. Every");
    println!("fourth hour of days 2 to 6, each warm-up: {cases} cases a row.");
    println!("`spacing` rows give way, span, steps, gap ratio, bunching, exact summed");
    println!("prices at 0/1/4/16 per worker moved, then the actual minute offsets.");
    println!();
    println!(" way  span  steps  price |     whole  steps alone  of alone   of at once");
    // For each way: how the split rows compare with their steps alone and
    // with the change made at once, as rows [below, equal, above].
    let mut counts = [[[0usize; 3]; 2]; 2];
    let mut spacing_counts = spacing::Counts::default();
    for (way, up) in [("up", true), ("down", false)] {
        let once = split(weeks, up, 1, SPANS[0]);
        print_row(way, None, 1, &once, &once.0);
        for span in SPANS {
            for steps in &STEPS[1..] {
                let sums = split(weeks, up, *steps, span);
                print_row(way, Some(span), *steps, &sums, &once.0);
                match (steps, span) {
                    (4, 64 | 256) => {
                        spacing::print::<4>(weeks, up, span, sums.0, &mut spacing_counts)
                    }
                    (8, 64 | 256) => {
                        spacing::print::<8>(weeks, up, span, sums.0, &mut spacing_counts)
                    }
                    _ => {}
                }
                for (at, whole) in sums.0.into_iter().enumerate() {
                    for (kind, under) in [sums.1[at], once.0[at]].into_iter().enumerate() {
                        counts[usize::from(up)][kind][(whole.cmp(&under) as i8 + 1) as usize] += 1;
                    }
                }
            }
        }
    }
    println!();
    for (way, up) in [("up", true), ("down", false)] {
        let [alone, once] = counts[usize::from(up)];
        println!(
            "{way}: of {} split rows the whole is below its steps alone in {}, equal in {}, above in {}; below the change made at once in {}, equal in {}, above in {}",
            alone.iter().sum::<usize>(),
            alone[0],
            alone[1],
            alone[2],
            once[0],
            once[1],
            once[2]
        );
    }
    spacing_counts.show();
}

fn print_sizes(weeks: &[Week]) {
    let cases = hours(7).count() * WARM.len();
    println!();
    println!("One change of each size");
    println!();
    println!(
        "A single change of 1, 2, 4, 8 and 16 spare workers: up from {}, down from {}.",
        ENDS.0, ENDS.1
    );
    println!("Each hour of days 2 to 7, each warm-up: {cases} changes a row. `a worker` is");
    println!("the summed price for each spare worker of the change; `of half` is the");
    println!("summed price against that of the change half as large.");
    println!();
    println!(" way  size  price |     summed   a worker  of half");
    for (way, up) in [("up", true), ("down", false)] {
        let mut half = Sums::default();
        for size in STEPS {
            let (from, to) = if up {
                (ENDS.0, ENDS.0 + size)
            } else {
                (ENDS.1, ENDS.1 - size)
            };
            let mut sums = Sums::default();
            for week in weeks {
                for at in hours(7) {
                    add(&mut sums, week.price(from, &[(at, to)]));
                }
            }
            for (at, moving) in MOVES.into_iter().enumerate() {
                print!(
                    "{way:4}  {size:4}  {moving:5} | {:10}  {:9.1}",
                    sums[at],
                    sums[at] as f64 / size as f64
                );
                match u128::try_from(half[at]) {
                    Ok(under) if under > 0 => println!("  {:6.1}%", percent(sums[at], under)),
                    _ => println!("  {:>7}", "-"),
                }
            }
            half = sums;
        }
    }
}

pub(crate) fn print(weeks: &[Week]) {
    print_split(weeks);
    print_sizes(weeks);
}

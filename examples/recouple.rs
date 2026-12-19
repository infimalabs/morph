//! Rebracket integer sensor summaries without opening their descendants.
//! `cargo run --example recouple -- 2 -1 3 5` (four signed cell readings).

#[path = "stations/grid.rs"]
mod grid;
#[path = "support/snapshot.rs"]
pub mod snapshot;
use morph::cubic::{CubicStep, Orientation};
use morph::partition::Partition;
use morph::split::Weights;
use std::error::Error;

#[path = "recouple/check.rs"]
mod check;
#[path = "recouple/guard.rs"]
mod guard;
#[path = "recouple/plastic.rs"]
mod plastic;
#[path = "recouple/refinement.rs"]
mod refinement;
#[path = "recouple/staged_phase.rs"]
mod staged_phase;
#[path = "recouple/voltage.rs"]
mod voltage;

type Four = [i64; 4];
type Details = [i64; 3]; // indexed by the boundary between consecutive original cells

// Frame mass is at most 64. Even signed i32 sample sums times mass fit i64.
fn predict(sum: i64, left: i64, total: i64) -> i64 {
    (sum * left).div_euclid(total)
}

// Reuse the same two boundary slots. No descendant payload is an argument.
fn turn(sum: i64, [a, b, c]: [i64; 3], [i, j]: [usize; 2], d: &mut Details, right: bool) {
    let w = a + b + c;
    let r = sum.rem_euclid(w);
    if right {
        let ab = predict(r, a + b, w) + d[j];
        let first = predict(ab, a, a + b) + d[i];
        d[i] = first - predict(r, a, w);
        d[j] = ab - first - predict(r - first, b, b + c);
    } else {
        let first = predict(r, a, w) + d[i];
        let ab = first + predict(r - first, b, b + c) + d[j];
        d[i] = first - predict(ab, a, a + b);
        d[j] = ab - predict(r, a + b, w);
    }
}

// The two paths from (((AB)C)D) to (A(B(CD))). Nested rotations must recover
// their local sum from the unchanged enclosing split, not use the root phase.
fn pentagon(sum: i64, mass: Four, initial: Details) -> [Details; 4] {
    let [a, b, c, d] = mass;
    let total = a + b + c + d;
    let abc = predict(sum, a + b + c, total) + initial[2];
    let mut long = initial;
    turn(abc, [a, b, c], [0, 1], &mut long, true);
    let first = long;
    turn(sum, [a, b + c, d], [0, 2], &mut long, true);
    let second = long;
    let bcd = sum - predict(sum, a, total) - long[0];
    turn(bcd, [b, c, d], [1, 2], &mut long, true);
    let mut short = initial;
    turn(sum, [a + b, c, d], [1, 2], &mut short, true);
    let fourth = short;
    turn(sum, [a, b, c + d], [0, 1], &mut short, true);
    assert_eq!(short, long, "two regroupings of the same cells");

    // On return only the target and the root phase are available.
    // Recompute the enclosing child sums, not the forward scratch.
    turn(sum, [a, b, c + d], [0, 1], &mut short, false);
    assert_eq!(short, fourth);
    turn(sum, [a + b, c, d], [1, 2], &mut short, false);
    assert_eq!(short, initial);

    let mut back = long;
    let bcd = sum - predict(sum, a, total) - back[0];
    turn(bcd, [b, c, d], [1, 2], &mut back, false);
    assert_eq!(back, second);
    turn(sum, [a, b + c, d], [0, 2], &mut back, false);
    assert_eq!(back, first);
    let abc = predict(sum, a + b + c, total) + back[2];
    turn(abc, [a, b, c], [0, 1], &mut back, false);
    assert_eq!(back, initial);
    [first, second, long, fourth]
}

fn cell_ends(t: f64, g: f64) -> [u64; 4] {
    let parts = [t.powi(3), t.powi(4), t.powi(5) * g, t.powi(5) * (1.0 - g)];
    let mut ends = Weights::of(&parts).unwrap().ends(64);
    std::array::from_fn(|_| ends.next().unwrap())
}

fn ranges(ends: &[u64; 4]) -> [std::ops::Range<usize>; 4] {
    let cells = Partition::from_ends(ends).unwrap();
    std::array::from_fn(|i| {
        let r = cells.range(i).unwrap();
        r.start as usize..r.end as usize
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    const INPUT: &[u8] = snapshot::FIELD_RECORDS;
    let inverse = |q| {
        CubicStep::new(q, Orientation::Reciprocal)
            .unwrap()
            .scale()
            .factor()
            .unwrap()
    };
    let (t, g) = (inverse(1.0), inverse(2.0));
    if grid::run(
        "frames with tree-dependent rounded means (vary base / vary last cut)",
        |x, _| {
            let changed = |base, cut| {
                let ranges = ranges(&cell_ends(base, cut));
                let mass = ranges.each_ref().map(|r| r.len() as i64);
                (!mass.contains(&0)).then(|| check::frames(INPUT, mass, &ranges).2)
            };
            let base = changed(x, g).expect("all tested base changes preserve four cells");
            let cut = changed(t, x);
            std::fmt::from_fn(move |f| match cut {
                Some(count) => write!(f, "{base}/{count}"),
                None => write!(f, "{base}/empty"),
            })
        },
    ) {
        return Ok(());
    }
    let ends = cell_ends(t, g);
    let ranges = ranges(&ends);
    let mass = ranges.each_ref().map(|r| r.len() as i64);
    let mut levels = [2, -1, 3, 5];
    let mut args = std::env::args().skip(1).peekable();
    if args.next_if(|arg| arg == "--voltage").is_some() {
        return voltage::run(args);
    }
    if args.next_if(|arg| arg == "--voltage-link").is_some() {
        return voltage::link::run(args);
    }
    if args.next_if(|arg| arg == "--plastic").is_some() {
        return plastic::run(args);
    }
    if args.next_if(|arg| arg == "--refine").is_some() {
        if args.next().is_some() {
            return Err("expected no arguments after --refine".into());
        }
        refinement::report();
        return Ok(());
    }
    if args.next_if(|arg| arg == "--phase-cover").is_some() {
        if args.next().is_some() {
            return Err("expected no arguments after --phase-cover".into());
        }
        refinement::phase_cover::run();
        return Ok(());
    }
    if args.next_if(|arg| arg == "--staged-phase").is_some() {
        if args.next().is_some() {
            return Err("expected no arguments after --staged-phase".into());
        }
        staged_phase::report();
        return Ok(());
    }
    if args.next_if(|arg| arg == "--guard").is_some() {
        if args.next().is_some() {
            return Err("expected no arguments after --guard".into());
        }
        guard::report();
        return Ok(());
    }
    if args.peek().is_some() {
        for level in &mut levels {
            *level = i64::from(
                args.next()
                    .ok_or("expected four i16 levels")?
                    .parse::<i16>()?,
            );
        }
        if args.next().is_some() {
            return Err("expected four i16 levels".into());
        }
    }
    let sums = std::array::from_fn(|i| mass[i] * levels[i]);
    let initial = check::encode(mass, sums, check::LEFT);
    let states = pentagon(sums.iter().sum(), mass, initial);
    println!(
        "ends={ends:?} levels={levels:?} total={} left={initial:?} right={:?}",
        sums.iter().sum::<i64>(),
        states[2]
    );
    check::exhaust();
    let (details, left, changed) = check::frames(INPUT, mass, &ranges);
    println!(
        "{} text frames ({} trailing bytes excluded): three details use {details} bytes vs {left} for exact left sums; intermediate rounded means changed on {changed} frames",
        INPUT.len() / 64,
        INPUT.len() % 64,
    );
    Ok(())
}

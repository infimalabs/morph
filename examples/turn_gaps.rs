//! Exact circular gaps of every prefix of the three public turn coordinates.
#[path = "stations/grid.rs"]
mod grid;
use morph::turn::{golden, plastic};
use std::error::Error;

const D: u128 = 1 << 64;

// At n = x+y points there are x gaps of length s and y of length b (s <= b).
// Inserting j of the next y points splits j of the b's into s and b-s.
#[derive(Clone, Copy)]
struct Round {
    s: u128,
    b: u128,
    x: u128,
    y: u128,
}

fn rounds(d: u128, k: u128) -> impl Iterator<Item = Round> {
    let (mut s, mut b, mut x, mut y) = (k, d - k, 1, 1);
    std::iter::from_fn(move || {
        if s == b {
            return None;
        }
        if s > b {
            (s, b, x, y) = (b, s, y, x);
        }
        let r = Round { s, b, x, y };
        b -= s;
        x += y;
        Some(r)
    })
}

// Zero multiplicity means no such gap. When b=2s, the two s terms coincide.
fn gaps(d: u128, k: u128, n: u128) -> [(u128, u128); 3] {
    if n == 1 {
        return [(d, 1), (0, 0), (0, 0)];
    }
    if n == d {
        return [(1, d), (0, 0), (0, 0)];
    }
    for Round { s, b, x, y } in rounds(d, k) {
        let start = x + y;
        if n < start + y {
            let j = n - start;
            if b == 2 * s {
                return [(s, x + 2 * j), (b, y - j), (0, 0)];
            }
            return [(s, x + j), (b, y - j), (b - s, j)];
        }
    }
    unreachable!("a coprime step visits the whole grid")
}

struct Report {
    // Last safe count before the *first* failure, not the last safe prefix.
    decimal: u128,
    phi2: u128,
    worst: (u128, u128),
    span: (u128, u128),
}

fn report(d: u128, k: u128) -> Report {
    let mut r = Report {
        decimal: d,
        phi2: d,
        worst: (1, 1),
        span: (1, 1),
    };
    let mut record = |lo, hi, b, s| {
        if r.decimal == d && b * 10_000 >= s * 26_181 {
            r.decimal = lo - 1;
        }
        // For b/s>=1, b/s > phi^2 iff (b-s)^2 > b*s. No sqrt or f64.
        if r.phi2 == d && (b - s) * (b - s) > b * s {
            r.phi2 = lo - 1;
        }
        if b * r.worst.1 > s * r.worst.0 {
            r.worst = (b, s);
            r.span = (lo, hi);
        } else if b * r.worst.1 == s * r.worst.0 && r.span.1 + 1 == lo {
            r.span.1 = hi;
        }
    };
    for Round { s, b, x, y } in rounds(d, k) {
        let n = x + y;
        record(n, n, b, s);
        if y > 1 {
            record(n + 1, n + y - 1, b, s.min(b - s));
        }
    }
    r
}

fn print_cf(mut a: u128, mut b: u128) {
    print!("  continued fraction: [");
    while b != 0 {
        print!("{}", a / b);
        (a, b) = (b, a % b);
        if b != 0 {
            print!(", ");
        }
    }
    println!("]");
}

fn main() -> Result<(), Box<dyn Error>> {
    if grid::run(
        "turns before first gap ratio >= 2.6181 or duplicate",
        |_, k| {
            // Divide out the power of two: the first repeated point occurs after this period.
            if k == 0 {
                return 1;
            }
            let common = 1u128 << k.trailing_zeros();
            let period = D / common;
            for Round { s, b, x, y } in rounds(period, u128::from(k) / common) {
                if b * 10_000 >= s * 26_181 {
                    return x + y - 1;
                }
                if y > 1 && b * 10_000 >= s.min(b - s) * 26_181 {
                    return x + y;
                }
            }
            period
        },
    ) {
        return Ok(());
    }
    let mut args = std::env::args().skip(1);
    let arg = args.next();
    let cf = arg.as_deref() == Some("--cf");
    let n = if cf {
        None
    } else {
        arg.as_deref().map(str::parse::<u128>).transpose()?
    };
    if args.next().is_some() || n.is_some_and(|v| !(1..=D).contains(&v)) {
        return Err("usage: turn_gaps [COUNT in 1..=2^64 | --cf]".into());
    }
    let g = u128::from(golden(1));
    let (px, py) = plastic(1);
    for (name, k) in [
        ("golden", g),
        ("plastic x", px.into()),
        ("plastic y", py.into()),
    ] {
        let r = report(D, k);
        println!(
            "{name}: ratios below 2.6181 through {}, below phi^2 through {}; maximum {}/{} on {}..={}",
            r.decimal, r.phi2, r.worst.0, r.worst.1, r.span.0, r.span.1
        );
        if cf {
            print_cf(k, D);
        }
        if let Some(n) = n {
            print!("  {n} points, gap length x multiplicity:");
            for (len, count) in gaps(D, k, n) {
                if count > 0 {
                    print!(" {len}x{count}");
                }
            }
            println!();
        }
    }
    let mut best = g;
    let mut best_report = report(D, g);
    for k in ((g - 256)..=(g + 256)).step_by(2) {
        let r = report(D, k);
        if r.worst.0 * best_report.worst.1 < best_report.worst.0 * r.worst.1 {
            best = k;
            best_report = r;
        }
    }
    println!(
        "best worst ratio within ±256 of golden: step {best:#x} (offset {}), {}/{}, below 2.6181 through {}",
        best as i128 - g as i128,
        best_report.worst.0,
        best_report.worst.1,
        best_report.decimal
    );
    Ok(())
}

#[cfg(test)]
#[path = "turn_gaps/check.rs"]
mod check;

#[cfg(test)]
#[path = "turn_gaps/question_mark.rs"]
mod question_mark;

//! Three readings of one two-way split, and the one a drift alarm wants.
//! `cargo run --release --example drift`
//!
//! Margin, log odds and the angle whose sine is the margin all name the same
//! split. Counts drawn at a share scatter each reading differently. Every
//! rate printed is summed from the binomial law, not sampled.

#[path = "stations/grid.rs"]
mod grid;
use morph::LogScale;
use morph::credit::{Credit, Share};
use morph::cubic::{CubicStep, Orientation};
use morph::split;

/// Two-sided 1-in-100 point of the standard normal law.
const SURE: f64 = 2.575_829_303_548_901;
const DRAWS: u64 = 10_000;
const SHARES: [f64; 6] = [0.5, 0.2, 0.05, 0.01, 0.002, 0.0005];

/// Margin, log odds and angle of `first` out of `first + second`.
fn readings(first: f64, second: f64) -> [f64; 3] {
    match split::from_weights(first, second) {
        Some(odds) => {
            let margin = split::margin(odds);
            [margin, odds.ln(), margin.asin()]
        }
        // One side is empty: the margin is at an end and the log odds are unbounded.
        None => {
            let end = if first > 0.0 { 1.0 } else { -1.0 };
            [end, end * f64::INFINITY, end * std::f64::consts::FRAC_PI_2]
        }
    }
}

/// Alarm distance for each reading, from its spread at even shares.
fn thresholds(draws: u64) -> [f64; 3] {
    let root = (draws as f64).sqrt();
    [SURE / root, 2.0 * SURE / root, SURE / root]
}

/// Walk outwards from a mode, stopping each tail below 1e-18 of the mode.
/// Visit unnormalized masses and return their sum; no count array is built.
fn law(draws: u64, share: f64, mut visit: impl FnMut(u64, f64)) -> f64 {
    let mode = (((draws + 1) as f64 * share) as u64).min(draws);
    let mut total = 1.0;
    visit(mode, 1.0);
    let odds = share / (1.0 - share);
    // Ratios are evaluated in binary64; this is not rational summation.
    let (mut count, mut weight) = (mode, 1.0);
    while count < draws && weight > 1e-18 {
        weight *= (draws - count) as f64 / (count + 1) as f64 * odds;
        count += 1;
        visit(count, weight);
        total += weight;
    }
    let (mut count, mut weight) = (mode, 1.0);
    while count > 0 && weight > 1e-18 {
        weight *= count as f64 / (draws - count + 1) as f64 / odds;
        count -= 1;
        visit(count, weight);
        total += weight;
    }
    total
}

/// Chance that each reading of `draws` counts at `actual` lies beyond its
/// threshold from the reading of the `claimed` share.
fn alarms(draws: u64, actual: f64, claimed: f64) -> [f64; 3] {
    let expected = readings(claimed, 1.0 - claimed);
    let limit = thresholds(draws);
    let mut chance = [0.0; 3];
    let total = law(draws, actual, |count, weight| {
        let seen = readings(count as f64, (draws - count) as f64);
        for reading in 0..3 {
            if (seen[reading] - expected[reading]).abs() > limit[reading] {
                chance[reading] += weight;
            }
        }
    });
    chance.map(|p| p / total)
}

/// Standard deviation of the angle reading of `draws` counts at `share`,
/// in units of one over the root of the draws.
fn angle_spread(draws: u64, share: f64) -> f64 {
    let (mut mean, mut square) = (0.0, 0.0);
    let center = readings(share, 1.0 - share)[2];
    let total = law(draws, share, |count, weight| {
        let angle = readings(count as f64, (draws - count) as f64)[2] - center;
        mean += weight * angle;
        square += weight * angle * angle;
    });
    ((square / total - (mean / total).powi(2)) * draws as f64).sqrt()
}

/// The share after one plastic step is composed onto its odds.
fn stepped(share: f64, step: LogScale) -> Option<f64> {
    let odds = split::from_weights(share, 1.0 - share)?.compose(step)?;
    Some(split::shares(odds)[0])
}

// First crossing on the declared grid, not a sequential test. Discreteness
// makes power nonmonotone, so do not bisect the sample size.
fn look_sizes(actual: f64, claimed: f64) -> [[Option<(u64, f64)>; 2]; 3] {
    let mut found = [[None; 2]; 3];
    for rung in 0..=264 {
        let n = (64.0 * 2f64.powf(f64::from(rung) / 12.0)).ceil() as u64;
        let power = alarms(n, actual, claimed);
        let mut null = None;
        for (i, row) in found.iter_mut().enumerate() {
            for (cell, target) in row.iter_mut().zip([0.5, 0.99]) {
                if cell.is_none() && power[i] >= target {
                    *cell = Some((
                        n,
                        null.get_or_insert_with(|| alarms(n, claimed, claimed))[i],
                    ));
                }
            }
        }
        if found.iter().flatten().all(Option::is_some) {
            break;
        }
    }
    found
}

const Q: u128 = 1 << 64;

fn error_ticks(granted: u64, offers: u64, p: u128) -> u128 {
    (u128::from(granted) * Q).abs_diff(u128::from(offers) * p)
}

/// Units an exact dealer at `actual` hands out before the first recipient's
/// count is more than half a unit from the `claimed` entitlement, with the
/// widest such gap an honest dealer at `claimed` shows over a million units.
fn exact_dealer(actual: f64, claimed: f64) -> Option<(u64, f64)> {
    let p = Share::from_fraction(claimed)?.numerator();
    let gap = |share: f64, stop: bool| -> Option<(u64, u128)> {
        let share = Share::from_fraction(share)?;
        let (mut credit, mut granted, mut widest) = (Credit::EVEN, 0u64, 0u128);
        for unit in 1..=1_000_000u64 {
            let (grant, next) = credit.grant(1, share);
            (credit, granted) = (next, granted + grant);
            let gap = error_ticks(granted, unit, p);
            widest = widest.max(gap);
            if stop && gap > Q / 2 {
                return Some((unit, widest));
            }
        }
        Some((0, widest))
    };
    Some((
        gap(actual, true)?.0,
        gap(claimed, false)?.1 as f64 / Q as f64,
    ))
}

fn main() {
    if grid::run(
        "angle alarm probability (10000 draws, claimed 1%, odds multiplied by 1/x)",
        |x, _| {
            let claimed = 0.01;
            let moved = stepped(claimed, LogScale::from_factor(x.recip()).unwrap()).unwrap();
            let power = alarms(DRAWS, moved, claimed)[2];
            std::fmt::from_fn(move |f| write!(f, "{power:.4}"))
        },
    ) {
        return;
    }
    let step = CubicStep::new(1.0, Orientation::Forward)
        .expect("a named charge")
        .scale();
    println!(
        "{DRAWS} random draws per look; one alarm distance per reading, set for 1 in 100 at even shares"
    );
    println!(
        "{:<8} {:^26} {:^26} {:>12}",
        "", "false alarm", "notices one plastic step", "angle spread"
    );
    println!(
        "{:<8} {:>8} {:>8} {:>8} {:>8} {:>8} {:>8} {:>12}",
        "share", "margin", "log odds", "angle", "margin", "log odds", "angle", "x root draws"
    );
    for share in SHARES {
        let quiet = alarms(DRAWS, share, share);
        let moved = alarms(DRAWS, stepped(share, step).expect("finite odds"), share);
        println!(
            "{share:<8} {:>8.4} {:>8.4} {:>8.4} {:>8.4} {:>8.4} {:>8.4} {:>12.4}",
            quiet[0],
            quiet[1],
            quiet[2],
            moved[0],
            moved[1],
            moved[2],
            angle_spread(DRAWS, share)
        );
    }

    println!();
    println!("first grid look reaching power 50% and 99% (draws / actual null alarm probability)");
    for share in SHARES {
        let moved = stepped(share, step).expect("finite odds");
        let (caught, honest) = exact_dealer(moved, share).expect("shares in range");
        println!(
            "share {share}, stepped {moved:.6}; exact dealer {caught}, honest max gap {honest:.6}"
        );
        for (name, crossings) in ["margin", "log odds", "angle"]
            .into_iter()
            .zip(look_sizes(moved, share))
        {
            print!("  {name:<8}");
            for c in crossings {
                if let Some((n, quiet)) = c {
                    print!("  {n:>10} / {quiet:.4}");
                } else {
                    print!("  no crossing through 2^28");
                }
            }
            println!();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn represented_gap_distinguishes_a_half_tie_from_one_grid_tick_over() {
        let half = Share::of(1, 1).unwrap();
        let less = Share::of((1 << 63) - 1, (1 << 63) + 1).unwrap();
        assert_eq!(error_ticks(1, 1, half.numerator()), Q / 2);
        assert_eq!(error_ticks(1, 1, less.numerator()), Q / 2 + 1);
        // Both would compare equal after conversion to f64 at the decision.
        assert_eq!(half.numerator() as f64, less.numerator() as f64);
    }
}

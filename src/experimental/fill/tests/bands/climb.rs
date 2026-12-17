//! Keep every ray and change only its assigned volume.
//! cargo test --release --features experimental --lib climb_beside_rank -- --ignored --nocapture

use super::{Cover, Point, cover, median};
use crate::clocks::Clocks;
use std::{println, vec::Vec};

fn measure(law: u8, dots: impl Iterator<Item = (Point, i128)>) {
    let (mut shares, climbs): (Vec<_>, Vec<_>) = dots.unzip();
    let n = shares.len();
    assert_eq!(climbs[0], 0);
    assert!(climbs.windows(2).all(|pair| pair[0] < pair[1]));
    // The binary grid scale cancels. Unlike a window of prescribed depth,
    // stopping at the last admitted dot keeps exactly the original sites.
    let last = climbs[n - 1] as f64;
    let report = |name: &str, shares: &[Point], difference: f64| {
        let ball = Cover::new(shares);
        let (pair, hole, crowded) = ball.extremes(|_| true);
        let sites = (0..n).step_by((n / 4000).max(1));
        let sampled = sites.len();
        let gaps: Vec<_> = sites.filter_map(|i| ball.gap(i)).collect();
        let kept = gaps.len();
        let sheet = median(gaps);
        println!(
            "{n} {law} {name}: max share {difference:.10e}, pair {pair:.8}, hole {hole:.8}, crowded {crowded}, sheet {sheet:.8} ({kept}/{sampled})"
        );
    };
    report("rank", &shares, 0.);
    let mut difference = 0_f64;
    for (dot, climb) in shares.iter_mut().zip(climbs) {
        let volume = climb as f64 / last;
        difference = difference.max((dot[2] - volume).abs());
        dot[2] = volume;
    }
    report("climb", &shares, difference);
    // Separate putting the end dots at centre and shell from the uneven
    // internal steps. Both controls use those same endpoints.
    for (i, dot) in shares.iter_mut().enumerate() {
        dot[2] = i as f64 / (n - 1) as f64;
    }
    report("endpoints", &shares, 0.5 / n as f64);
}

#[test]
#[ignore = "measures the heptagon by climb and by rank on the same rays"]
fn seven_climb_beside_rank() {
    for n in [100_000, 1_048_576] {
        measure(7, Clocks::crystal_with_climb(n));
    }
}

#[test]
#[ignore = "measures the fourteen-gon by climb and by rank on the same rays"]
fn fourteen_climb_beside_rank() {
    let roots = cover::real_rests([1, -2, -1]).unwrap();
    for n in [100_000, 1_048_576] {
        let mut walk = cover::rests(roots, n).unwrap();
        measure(
            14,
            (0..n).map(|_| {
                let climb = walk.current_climb();
                (walk.next().unwrap(), climb)
            }),
        );
    }
}

//! Compare a pump entry read with a trial tick and an integer projective construction.
use morph::experimental::pump::{Entry, Hold, entry, hold, margin, tick};
use std::f64::consts::PI;

#[cfg(test)]
#[path = "pump_entry/affine_direction.rs"]
mod affine_direction;
#[cfg(test)]
#[path = "pump_entry/affine_fold.rs"]
mod affine_fold;
#[path = "pump_entry/battery.rs"]
mod battery;
#[cfg(test)]
#[path = "pump_entry/beat_windings.rs"]
mod beat_windings;
#[path = "pump_entry/calibration.rs"]
mod calibration;
#[cfg(test)]
#[path = "pump_entry/carrier.rs"]
mod carrier;
#[cfg(test)]
#[path = "pump_entry/channel.rs"]
mod channel;
#[path = "pump_entry/closure.rs"]
mod closure;
#[cfg(test)]
#[path = "pump_entry/commutator.rs"]
mod commutator;
#[path = "pump_entry/companion.rs"]
mod companion;
#[cfg(test)]
#[path = "pump_entry/complex_starts.rs"]
mod complex_starts;
#[path = "pump_entry/composite_laws.rs"]
mod composite_laws;
#[path = "pump_entry/coupled_clocks.rs"]
mod coupled_clocks;
#[cfg(test)]
#[path = "pump_entry/daughter_split.rs"]
mod daughter_split;
#[cfg(test)]
#[path = "pump_entry/defect.rs"]
mod defect;
#[cfg(test)]
#[path = "pump_entry/detectors.rs"]
mod detectors;
#[path = "support/exact.rs"]
pub mod exact;
#[cfg(test)]
#[path = "pump_entry/exceptional_folds.rs"]
mod exceptional_folds;
#[path = "pump_entry/family.rs"]
mod family;
#[cfg(test)]
#[path = "pump_entry/five_centers.rs"]
mod five_centers;
#[path = "pump_entry/golden_clock.rs"]
mod golden_clock;
#[cfg(test)]
#[path = "pump_entry/hermitian_corner.rs"]
mod hermitian_corner;
#[path = "pump_entry/histories.rs"]
mod histories;
#[cfg(test)]
#[path = "pump_entry/hyperbolic_center.rs"]
mod hyperbolic_center;
#[path = "pump_entry/leaf_weight.rs"]
mod leaf_weight;
#[path = "pump_entry/locks.rs"]
mod locks;
#[path = "pump_entry/memory.rs"]
mod memory;
#[path = "pump_entry/mirror.rs"]
mod mirror;
#[cfg(test)]
#[path = "pump_entry/newton_square.rs"]
mod newton_square;
#[path = "pump_entry/octonion.rs"]
mod octonion;
#[cfg(test)]
#[path = "pump_entry/pisot_ladders.rs"]
mod pisot_ladders;
#[path = "pump_entry/probes.rs"]
mod probes;
#[path = "pump_entry/rank_budget.rs"]
mod rank_budget;
#[path = "pump_entry/rank_return.rs"]
mod rank_return;
#[cfg(test)]
#[path = "pump_entry/salem.rs"]
mod salem;
#[cfg(test)]
#[path = "pump_entry/second_centers.rs"]
mod second_centers;
#[cfg(test)]
#[path = "pump_entry/signed_delay.rs"]
mod signed_delay;
#[path = "pump_entry/springs.rs"]
mod springs;
#[cfg(test)]
#[path = "pump_entry/tetrahedra.rs"]
mod tetrahedra;

// The three-turn packet transport used by both the marked ray and the triangle.
fn packet_turn<T: Copy + std::ops::Sub<Output = T>>(
    mut v: [T; 2],
    turns: usize,
    zero: T,
) -> [T; 2] {
    for _ in 0..turns % 3 {
        v = [zero - v[1], v[0] - v[1]];
    }
    v
}

fn cross([x, y, z]: [i64; 3], [a, b, c]: [i64; 3]) -> [i64; 3] {
    [y * c - z * b, z * a - x * c, x * b - y * a]
}

fn check_grid() {
    let (mut count, mut disagreements, mut poles) = (0, 0, 0);
    let d = 16_i64;
    for i in 1..=64 {
        for j in -64..=64 {
            let (x, q) = (i as f64 / d as f64, j as f64 / d as f64);
            // P=[x:f(x):1], D=[1:f'(x):0], each scaled to integers.
            let p = [i * d * d, i * i * i - i * j * d - d.pow(3), d.pow(3)];
            let dir = [d * d, 3 * i * i - j * d, 0];
            let [u, v, w] = cross([0, 1, 0], cross(p, dir));
            assert_eq!(v, 0);
            assert!(u > 0);
            assert_eq!(u * d * (3 * i * i - j * d), w * (2 * i * i * i + d.pow(3)));
            let attempted = tick(x, q);
            let observed = match attempted {
                Some(y) if y > 0.0 => Entry::Safe,
                Some(y) if y < 0.0 => Entry::Thrown,
                None if w == 0 => Entry::Pole,
                _ => panic!("unexpected trial landing {attempted:?} at ({x},{q})"),
            };
            if let Some(y) = attempted {
                assert_eq!(u as f64 / w as f64, y);
            }
            disagreements += usize::from(entry(x, q) != Some(observed));
            poles += usize::from(observed == Entry::Pole);
            count += 1;
        }
    }
    println!("{count} grid entries, {poles} poles, {disagreements} guard/trial disagreements");
    assert_eq!(disagreements, 0);
}

// Bracket the positive root on this dial independently of the Newton stopping
// test: a small last step can leave the start one ulp from the actual pole.
fn rest(q: f64) -> f64 {
    let (mut lo, mut hi) = (0.0_f64, 4.0_f64);
    loop {
        let x = lo.midpoint(hi);
        let f = x * (x * x - q) - 1.0;
        if f == 0.0 || x == lo || x == hi {
            return x;
        }
        if f < 0.0 {
            lo = x;
        } else {
            hi = x;
        }
    }
}

fn switching() {
    use morph::cubic::{
        CubicStep,
        Orientation::{Forward, Reciprocal},
    };
    use morph::experimental::pump::tick_at;

    for (a, count, expected, stays_positive) in [
        (65.0 / 64.0, 2, 1_992_343_616.0 / 2_922_365_761.0, true),
        (33.0 / 32.0, 2, 4_641_376.0 / 6_850_803.0, false),
        (2.0, 1, 3.0 / 5.0, false),
    ] {
        let forward = CubicStep::new(-a, Forward).unwrap();
        let other = CubicStep::new(-a, Reciprocal).unwrap();
        let mut x = 1.0;
        for _ in 0..count {
            x = tick_at(x, forward).unwrap();
        }
        let y = tick_at(x, other).unwrap();
        assert!((x - expected).abs() < 1e-14);
        assert_eq!(x > 2.0 * a / 3.0, stays_positive);
        assert_eq!(y > 0.0, stays_positive);
        if a == 2.0 {
            assert!((y + 89.0 / 165.0).abs() < 1e-14);
        }
        println!(
            "q={:.6}: {count} forward -> {x:.9}, reciprocal -> {y:.9}",
            -a
        );
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mode = args.next();
    if let Some(replay) = fixed_replay(mode.as_deref()) {
        replay();
        return;
    }
    match mode.as_deref() {
        Some(flag @ ("--calibration" | "--golden-clock")) => {
            if args.next().is_some() {
                eprintln!("usage: pump_entry {flag}");
                std::process::exit(2);
            }
            if flag == "--calibration" {
                calibration::run();
            } else {
                golden_clock::run();
            }
        }
        Some("--closure") => {
            if let Err(reason) = closure::input(args) {
                eprintln!("--closure: {reason}");
                std::process::exit(2);
            }
        }
        Some("--memory") => {
            let file = args.next();
            let result = if args.next().is_none() {
                memory::print(file.as_deref().map(std::path::Path::new))
            } else {
                Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "usage: pump_entry --memory [COUNTS.tsv]",
                ))
            };
            if let Err(error) = result {
                eprintln!("--memory: {error}");
                std::process::exit(2);
            }
        }
        Some("--octonion") => octonion::run(args),
        Some("--rank-budget") => rank_budget::run(args),
        Some("--return-gain") => rank_return::run(args),
        Some("--leaf-weight") => leaf_weight::run(args),
        _ => entry_grid(),
    }
}

fn fixed_replay(mode: Option<&str>) -> Option<fn()> {
    Some(match mode? {
        "--composite-laws" => composite_laws::run,
        "--alias-cost" => composite_laws::alias_cost,
        "--coupled-clocks" => coupled_clocks::run,
        "--battery" => battery::print,
        "--family" => family::print,
        "--histories" => histories::print,
        "--switching" => switching,
        "--springs" => springs::print,
        "--mirror" => mirror::print,
        "--probes" => probes::print,
        "--locks" => locks::print,
        "--encounter" => mirror::encounter,
        _ => return None,
    })
}

fn entry_grid() {
    check_grid();
    let charges = [-PI, -3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0, PI];
    println!(
        "old q   new q    margin      entry   held outcome/ticks (last step <= 1e-13*(1+|x|), budget 256)"
    );
    for old in charges {
        let x = rest(old);
        for q in charges {
            let guard = entry(x, q).unwrap();
            let (outcome, ticks) = match hold(x, q, 256) {
                Hold::Rested { state, ticks } if state > 0.0 => ("positive", ticks),
                Hold::Rested { ticks, .. } => ("nonpositive", ticks),
                Hold::Refused { ticks, .. } => ("refused", ticks),
                Hold::NotSettled { ticks, .. } => ("unsettled", ticks),
            };
            println!(
                "{old:+6.3} {q:+6.3} {:+10.6} {guard:>8?} {outcome}/{ticks}",
                margin(x, q).unwrap()
            );
        }
    }
}

/// DIAL.ENTRY.M: the reversal-tape prefix lands negative; holding +2 settles at −1.
#[test]
fn reversal_prefix_then_held_plus_two() {
    let x = [-2.0, -1.0, -2.0].into_iter().try_fold(1.0, tick).unwrap();
    assert!((x - 0.482952).abs() < 5e-7);
    assert!((margin(x, 2.0).unwrap() + 1.300271).abs() < 5e-7);
    let landing = tick(x, 2.0).unwrap();
    assert!((landing + 0.942335).abs() < 5e-7);
    assert_eq!(tick(-1.0, 2.0), Some(-1.0));
    // The tape's actual suffix +1,+2,−2,0: two more negative landings, then release.
    let suffix: Vec<f64> = [1.0, 2.0, -2.0, 0.0]
        .into_iter()
        .scan(landing, |x, q| {
            *x = tick(*x, q)?;
            Some(*x)
        })
        .collect();
    assert_eq!(suffix.len(), 4);
    assert!(suffix[0] < 0.0 && suffix[1] < 0.0 && suffix[2] > 0.0 && suffix[3] > 0.0);
    let Hold::Rested { state, .. } = hold(landing, 2.0, 64) else {
        panic!("held +2 did not settle")
    };
    assert!((state + 1.0).abs() < 1e-12);
}

#[test]
fn measured_value_replays_the_model_not_the_tank() {
    use exact::{Q, int};

    let one = int(1);
    let before = 100;
    let measured = 120;
    let x = Q::new(measured, before);
    assert_eq!(x, Q::new(6, 5));
    let alarm = |litres| litres > 500;
    assert!(!alarm(measured));
    assert!(alarm(1200));
    assert_eq!(Q::new(1200, 1000), x);
    let residual_and_margin = |x: Q, q| {
        let square = x * x;
        (square * x - q * x - one, int(3) * square - q)
    };
    let forward = |x, q| {
        let (residual, margin) = residual_and_margin(x, q);
        x - residual / margin
    };
    let (residual, margin) = residual_and_margin(x, one);
    assert_eq!(x * x - one / x, Q::new(91, 150));
    assert_eq!(residual, Q::new(-59, 125));
    assert_eq!(margin, Q::new(83, 25));
    assert_eq!(forward(x, one), Q::new(557, 415));

    let play = |tape: [i128; 2]| tape.into_iter().fold(one, |x, q| forward(x, int(q)));
    assert_eq!(play([0, 0]), one);
    assert_eq!(play([1, -1]), one);
    assert_eq!(play([1, 2]), Q::new(31, 19));
    assert_eq!(play([2, 1]), Q::new(55, 26));
    assert_eq!(forward(one, int(2)), int(3));
    let reciprocal = |x: Q, q| {
        let square = x * x;
        x - (square * x + q * square - one) / (int(3) * square + int(2) * q * x)
    };
    assert_eq!(reciprocal(one, int(2)), Q::new(5, 7));

    // Recompute the model from each identical prefix, then read the withheld
    // volume. Its growth factor differs even though the model never changes.
    let continuations = [96, 144, 180].map(|next| {
        (
            forward(Q::new(measured, before), one),
            Q::new(next, measured),
        )
    });
    let landing = Q::new(557, 415);
    assert_eq!(
        continuations,
        [
            (landing, Q::new(4, 5)),
            (landing, Q::new(6, 5)),
            (landing, Q::new(3, 2)),
        ]
    );
}

#[test]
fn measured_value_does_not_assume_quadratic_forgetting_at_the_fold() {
    use exact::{Q, int};

    // With t=x/r at the double root r, f_q(rt)/r³ = t³−3t+2.
    // Cancel the common factor only in the error ratio, not in the raw tick.
    let one = int(1);
    let margin = |t: Q| int(3) * (t * t - one);
    let error_ratio = |t| (int(2) * t + one) / (int(3) * (t + one));
    assert_eq!(margin(one), int(0));
    for t in [Q::new(9, 10), Q::new(11, 10)] {
        let landing = t - (t * t * t - int(3) * t + int(2)) / margin(t);
        assert_eq!((landing - one) / (t - one), error_ratio(t));
    }
    assert_eq!(error_ratio(one), Q::new(1, 2));
}

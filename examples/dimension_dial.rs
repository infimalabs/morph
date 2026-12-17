//! Compare a uniform ball's disk shadow with a direction's alignment on its boundary.
#[cfg(test)]
#[path = "dimension_dial/area.rs"]
mod area;
#[path = "stations/grid.rs"]
mod grid;
#[cfg(all(test, feature = "experimental"))]
#[path = "dimension_dial/shells.rs"]
mod shells;
use morph::{
    LogScale,
    cubic::{CubicStep, Orientation},
    cut,
};
use std::f64::consts::{E, FRAC_PI_2, PI, TAU};

const DRAWS: usize = 80_000;

fn transport(area: f64, power: f64) -> f64 {
    cut::transport(area, LogScale::from_factor(power).unwrap()).unwrap()
}

// Simpson integration of sin(x)^(d-2) after x = angle * u^k.
// k tames the integrable polar singularity for the displayed 1 < d < 2 cases.
fn polar_mass(d: f64, angle: f64) -> f64 {
    let k = (6.0 / (d - 1.0)).max(1.0);
    let density = |u: f64| {
        let x = angle * u.powf(k);
        k * angle.powf(d - 1.0) * u.powf(k * (d - 1.0) - 1.0) * (x.sin() / x).powf(d - 2.0)
    };
    const N: usize = 1024;
    let mut sum = density(1.0); // transformed integrand vanishes at zero
    for i in 1..N {
        sum += (if i % 2 == 0 { 2.0 } else { 4.0 }) * density(i as f64 / N as f64);
    }
    sum / (3 * N) as f64
}

fn cap(d: f64, angle: f64) -> f64 {
    polar_mass(d, angle) / (2.0 * polar_mass(d, FRAC_PI_2))
}

// SplitMix64 and Box–Muller. Draw uniform binary midpoints strictly in (0,1).
fn uniform(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_add(0x9e3779b97f4a7c15);
    let mut x = *seed;
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    (((x ^ (x >> 31)) >> 12) as f64 + 0.5) / ((1u64 << 52) as f64)
}

fn sample(d: usize, area: f64, cosine: f64) -> (usize, usize) {
    let mut seed = d as u64;
    let (mut disk, mut aligned) = (0, 0);
    for _ in 0..DRAWS {
        let (mut first, mut plane, mut direction, mut total) = (0.0, 0.0, 0.0, 0.0);
        for i in (0..d + 2).step_by(2) {
            let r = (-2.0 * uniform(&mut seed).ln()).sqrt();
            let (s, c) = (TAU * uniform(&mut seed)).sin_cos();
            for (j, z) in [(i, r * c), (i + 1, r * s)] {
                if j == 0 {
                    first = z;
                }
                if j < 2 {
                    plane += z * z;
                }
                if j < d {
                    direction += z * z;
                }
                if j < d + 2 {
                    total += z * z;
                }
            }
        }
        disk += usize::from(plane <= area * total);
        aligned += usize::from(first >= cosine * direction.sqrt());
    }
    (disk, aligned)
}

fn scale(q: f64) -> f64 {
    CubicStep::new(q, Orientation::Forward)
        .unwrap()
        .scale()
        .factor()
        .unwrap()
}

// Step s toward the upper beacon. Four transverse beacons give this same pair
// of ranges. All lengths are in curvature radii, so the curvature is −1.
fn transverse_ranges(radius: f64, step: f64) -> (f64, f64) {
    ((radius.cosh() * step.cosh()).acosh(), radius + step)
}

fn six_ranges() {
    let radius = std::f64::consts::LN_2;
    println!("Six beacons at radius ln(2); lengths in curvature radii.");
    println!("observer       up (both)  down (both)  four transverse (one room / six sheets)");
    for (position, step) in [
        ("center", 0.0),
        ("step up", 1.25_f64.ln()),
        ("upper beacon", radius),
    ] {
        let (room, sheets) = transverse_ranges(radius, step);
        println!(
            "{position:13} {:9.6}  {:11.6}  {room:.6} / {sheets:.6}",
            radius - step,
            radius + step
        );
    }
    let (room, sheets) = transverse_ranges(radius, radius);
    println!(
        "With exact beacon placement, one lateral reading separates the predictions if its absolute error is below {:.6} (rounded).",
        (sheets - room) / 2.0
    );
}

// From the hyperbolic cosine law: 2 exp(−r) cosh(d) = a + b exp(−2r).
// Solve for exp(d−r) rather than subtracting two long, nearly equal ranges.
fn differential_range(r: f64, s: f64, cosine: f64) -> (f64, f64) {
    let a = s.cosh() - cosine * s.sinh();
    let b = s.cosh() + cosine * s.sinh();
    let z = (-2.0 * r).exp();
    let h = 0.5 * (a + b * z);
    ((h + (h * h - z).max(0.0).sqrt()).ln(), a.ln())
}

fn receding_ranges() {
    let [plastic, golden] = [scale(1.0).ln(), scale(2.0).ln()];
    let step = std::f64::consts::LN_2;
    println!(
        "Step up by ln(2). Positive axes recede at n·ln(plastic), negative axes at n·ln(golden)."
    );
    println!(
        " n  marks          own radius   room d−R   horizon   sheets d−R   room minus plastic radius"
    );
    for n in [2, 32] {
        let common = f64::from(n) * plastic;
        for (marks, rate, cosine) in [
            ("up", plastic, 1.0),
            ("down", golden, -1.0),
            ("right/front", plastic, 0.0),
            ("left/back", golden, 0.0),
        ] {
            let r = f64::from(n) * rate;
            let (read, limit) = differential_range(r, step, cosine);
            let sheet = if cosine == 1.0 {
                (r - step).abs() - r
            } else {
                step
            };
            println!(
                "{n:2}  {marks:11}  {r:10.6}  {read:9.6}  {limit:8.6}  {sheet:11.6}  {:10.6}",
                read + (r - common)
            );
        }
    }
}

#[test]
fn collapsed_boundary_hides_a_direction() {
    // Inputs in halves; outputs in thirty-seconds.
    let patch = |a: i32, u: i32, v: i32| {
        let weight = (4 - u * u) * (4 - v * v);
        (weight * u, weight * a * v)
    };
    let difference = |a| patch(a, 0, 1).1 - patch(a, 0, -1).1;
    for (a, expected) in [(0, 0), (1, 24), (5, 120)] {
        for edge in [-2, 2] {
            for t in -2..=2 {
                assert_eq!(patch(a, edge, t), (0, 0));
                assert_eq!(patch(a, t, edge), (0, 0));
            }
        }
        for u in [-1, 1] {
            assert_eq!(patch(a, u, 0), (12 * u, 0));
        }
        assert_eq!(difference(a), expected);
    }

    // At error 12/32, one report fits both; at 11/32 the ranges are disjoint.
    let report = 12;
    for d in [difference(0), difference(1)] {
        assert!((report - d).abs() <= 12);
    }
    assert!(difference(0) + 11 < difference(1) - 11);
    for (a, modulo, residue) in [(0, 5, 0), (5, 5, 0), (0, 25, 0), (5, 25, 10)] {
        assert_eq!((difference(a) - 32 * residue).rem_euclid(modulo), 0);
    }

    // At v = ±1/2, compare second coordinates in quarters.
    let points = [-1_i32, 1];
    assert_eq!(points.map(|v| v * v), [1, 1]);
    assert_eq!(points.map(|v| v * v.abs()), [-1, 1]);
}

#[test]
fn a_cap_uses_both_sides_of_the_query_direction() {
    for degrees in [5.0_f64, 60.0, 90.0] {
        let theta = degrees.to_radians();
        assert!((cap(2.0, theta) - theta / PI).abs() < 1e-11);
        assert!((cap(3.0, theta) - (1.0 - theta.cos()) / 2.0).abs() < 1e-11);
    }
}

#[test]
fn differential_range_keeps_bearing_not_escape_rate() {
    let step = std::f64::consts::LN_2;
    // At 60° a beacon at the step radius recedes, but a distant one approaches.
    let (near, limit) = differential_range(step, step, 0.5);
    assert!(((step + near).cosh() - 41.0 / 32.0).abs() < 1e-14);
    assert!((limit.exp() - 7.0 / 8.0).abs() < 1e-14);
    assert!(near > 0.0 && limit < 0.0);

    for rate in [scale(1.0).ln(), scale(2.0).ln()] {
        let near = 2.0 * rate;
        for (cosine, horizon) in [(-1.0, step), (0.0, 1.25_f64.ln()), (1.0, -step)] {
            let (read, limit) = differential_range(near, step, cosine);
            let distance = match cosine {
                1.0 => (near - step).abs(),
                -1.0 => near + step,
                _ => transverse_ranges(near, step).0,
            };
            assert!((read - (distance - near)).abs() < 1e-13);
            assert!((limit - horizon).abs() < 1e-14);
            assert!((differential_range(800.0 * rate, step, cosine).0 - horizon).abs() < 1e-14);
            assert!(differential_range(near, 0.0, cosine).0.abs() < 1e-14);
        }
    }
}

#[test]
fn six_ranges_distinguish_the_gluing_but_not_at_the_center() {
    let r = std::f64::consts::LN_2;
    // Hyperboloid coordinates: (5/4, 3/4 e_i) at each beacon,
    // (41/40, 9/40 e_up) after a step of ln(5/4) from the origin.
    for (s, room_cosh, sheets_cosh) in [
        (0.0, 5.0 / 4.0, 5.0 / 4.0),
        (1.25_f64.ln(), 41.0 / 32.0, 29.0 / 20.0),
        (r, 25.0 / 16.0, 17.0 / 8.0),
    ] {
        let (room, sheets) = transverse_ranges(r, s);
        assert!((room.cosh() - room_cosh).abs() < 1e-14);
        assert!((sheets.cosh() - sheets_cosh).abs() < 1e-14);
    }
    let (room, sheets) = transverse_ranges(r, r);
    assert!(room + 0.1 < sheets - 0.1);
    assert!(room + 0.2 >= sheets - 0.2);
    let (room, sheets) = transverse_ranges(12.0, 12.0);
    assert!((sheets - room - std::f64::consts::LN_2).abs() < 1e-9);
}

#[test]
fn integer_ball_size_peaks_move_with_radius_but_normalized_reads_do_not() {
    let volume = |r: f64| {
        let mut v = [1.0; 17]; // Include the zero-ball for the area shift.
        v[1] = 2.0 * r;
        for n in 2..v.len() {
            v[n] = v[n - 2] * (2.0 * PI * r * r) / n as f64;
        }
        v
    };
    let peak = |values: &[f64]| {
        (1..values.len())
            .max_by(|&i, &j| values[i].total_cmp(&values[j]))
            .unwrap()
    };
    for (r, volume_peak, area_peak) in [(1.0, 5, 7), ((2.0 / PI).sqrt(), 3, 5)] {
        let v = volume(r);
        let a = std::array::from_fn::<_, 17, _>(|n| n as f64 * v[n] / r);
        assert_eq!(peak(&v), volume_peak);
        assert_eq!(peak(&a), area_peak);
        for n in 2..a.len() {
            assert!((a[n] - 2.0 * PI * r * v[n - 2]).abs() < 1e-12);
        }
        let mut previous = (0.0, 0.0);
        for (n, &total) in v.iter().enumerate().skip(1) {
            let median = 0.5_f64.powf(1.0 / n as f64);
            let fraction = |radius: f64| volume(radius)[n] / total;
            assert!((fraction(r * median) - 0.5).abs() < 1e-12);
            let shell = 1.0 - fraction(0.75 * r);
            assert!((shell - (1.0 - 0.75_f64.powi(n as i32))).abs() < 1e-12);
            assert!(median > previous.0 && shell > previous.1);
            previous = (median, shell);
        }
    }
}

fn main() -> Result<(), &'static str> {
    if grid::run("one-cap probability (60 degrees, dimension 1/x)", |x, _| {
        std::fmt::from_fn(move |f| {
            if x == 1.0 {
                // S^0 has two equally likely directions; the continuous density needs d > 1.
                f.write_str("0.50000(discrete)")
            } else {
                write!(f, "{:.5}", cap(x.recip(), 60f64.to_radians()))
            }
        })
    }) {
        return Ok(());
    }
    let mut args = std::env::args().skip(1);
    let first = args.next();
    if first.as_deref() == Some("--six-ranges") {
        if args.next().is_some() {
            return Err("--six-ranges takes no additional arguments");
        }
        six_ranges();
        receding_ranges();
        return Ok(());
    }
    let degrees: f64 = first
        .as_deref()
        .unwrap_or("60")
        .parse()
        .map_err(|_| "expected cone half-angle in degrees")?;
    if !(5.0..=90.0).contains(&degrees) || args.next().is_some() {
        return Err("expected one angle from 5 to 90 degrees");
    }
    let theta = degrees.to_radians();
    let area = 0.25; // half-radius footprint; its share of disk area is one quarter
    println!(
        "footprint radius 1/2; one-sided alignment within {degrees} degrees; {DRAWS} independent draws per integer row"
    );
    println!(" dimension    disk mass     cap mass    any of 64     sampled disk/cap");
    for d in [
        scale(1.0),
        scale(2.0),
        2.0,
        E,
        3.0,
        PI,
        6.0,
        TAU,
        7.0,
        16.0,
        32.0,
    ] {
        let disk = transport(area, d / 2.0);
        let hit = cap(d, theta);
        print!(
            "{d:10.6} {disk:12.7} {hit:12.5e} {:12.5e}",
            transport(hit, 64.0)
        );
        if d.fract() == 0.0 {
            let (a, b) = sample(d as usize, area, theta.cos());
            println!("    {a}/{DRAWS}  {b}/{DRAWS}");
        } else {
            println!("    scalar continuation only");
        }
    }
    println!("unit-ball volume ratio V_d / V_(d-2) for arriving dimensions:");
    for d in [6.0, TAU, 7.0] {
        println!("d={d:.7} ratio={:.7}", TAU / d);
    }
    println!(
        "packing distinct oriented directions: estimated reciprocal cap masses at theta and theta/2 (covering lower / packing upper)"
    );
    for d in [2.0, 3.0, 7.0, 16.0, 32.0] {
        println!(
            "d={d:2}: {:.5e} / {:.5e}",
            cap(d, theta).recip(),
            cap(d, theta / 2.0).recip()
        );
    }
    Ok(())
}

#[test]
fn weighted_split_prices_the_occupied_axes() {
    let near = |x: f64, y: f64| assert!((x - y).abs() < 1e-12, "{x} vs {y}");
    for (odds, radii2) in [
        (1.0, [1.0; 4]),
        (2.0, [5.0 / 12.0, 7.0 / 6.0, 7.0 / 6.0, 8.0 / 3.0]),
    ] {
        let [a, b] = morph::split::shares(LogScale::from_factor(odds).unwrap());
        let p = [a * a, a * b, b * a, b * b];
        // Independent branch contrasts X,Y have mean zero and variance one.
        // X, Y and XY are therefore three orthonormal columns under these masses.
        let [left, right] = [(b / a).sqrt(), -(a / b).sqrt()];
        let contrasts = [(left, left), (left, right), (right, left), (right, right)]
            .map(|(x, y)| [x, y, x * y]);
        for radius in [1.0_f64, 0.5] {
            let mut bias = [0.0; 3];
            for d in 1..=3 {
                let scale = radius / (d as f64).sqrt();
                let v = contrasts.map(|row| row.map(|x| scale * x));
                for j in 0..d {
                    near((0..4).map(|i| p[i] * v[i][j]).sum(), 0.0);
                    for k in 0..d {
                        let c: f64 = (0..4).map(|i| p[i] * v[i][j] * v[i][k]).sum();
                        near(c, if j == k { scale * scale } else { 0.0 });
                        bias[d - 1] += c * c;
                    }
                }
                if d == 3 {
                    for i in 0..4 {
                        for j in 0..=i {
                            let gram: f64 = (0..3).map(|k| v[i][k] * v[j][k]).sum();
                            let expected = if i == j { radii2[i] } else { -1.0 / 3.0 };
                            near(gram, radius * radius * expected);
                        }
                    }
                }
            }
            for (price, winners) in [
                (0.0, [false, false, true]),
                (1.0 / 6.0, [false, true, true]),
                (1.0 / 3.0, [false, true, false]),
                (0.5, [true, true, false]),
                (1.0, [true, false, false]),
            ] {
                let cost: [f64; 3] =
                    std::array::from_fn(|i| bias[i] + price * radius.powi(4) * (i + 1) as f64);
                let best = cost.into_iter().fold(f64::INFINITY, f64::min);
                assert_eq!(cost.map(|s| (s - best).abs() < 1e-12), winners);
            }
        }
    }
}

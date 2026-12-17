//! Separate radial reach, directional reach, and mixing for fixed half-turn axes.
//! `cargo run --locked --offline --release --example turn_reach`
#[path = "turn_reach/axis.rs"]
mod axis;

use axis::axis;
use std::f64::consts::PI;

const SEED: u64 = 0x6d6f_7270_682d_7475;
const TURNS: usize = 2_000;
const TOLERANCE: f64 = 1e-11;
const POINTS: [[f64; 3]; 4] = [
    [0.3, 0.0, 0.4],
    [0.301, 0.0, 0.4],
    [0.3, 0.001, 0.4],
    [0.3, 0.0, 0.401],
];

#[derive(Clone, Copy)]
struct Turn {
    odds: f64,
    log_scale: f64,
    azimuth: f64,
}

#[derive(Clone, Copy)]
struct Gaps {
    unique: usize,
    narrowest: f64,
    widest: f64,
}

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
}

fn self_similar(degree: i32) -> f64 {
    let (mut lo, mut hi) = (1.0_f64, 2.0_f64);
    for _ in 0..64 {
        let middle = (lo + hi) / 2.0;
        if middle.powi(degree) < middle + 1.0 {
            lo = middle;
        } else {
            hi = middle;
        }
    }
    (lo + hi) / 2.0
}

fn inverse_orbit(name: &str, degree: i32, base: f64) {
    let inverse = base.recip();
    let radius = (inverse * inverse / (1.0 + inverse)).sqrt();
    let distance = (inverse * inverse * inverse / (1.0 + inverse)).sqrt();
    let radius_power = -f64::from(degree + 1) / 2.0;
    let distance_power = -f64::from(degree + 2) / 2.0;
    near(radius, base.powf(radius_power));
    near(distance, base.powf(distance_power));
    println!(
        "{name:11} | {inverse:.10} | {radius:.9} | {distance:.9} | {radius_power:.1} / {distance_power:.1}"
    );
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn length(v: [f64; 3]) -> f64 {
    dot(v, v).sqrt()
}

fn scale(v: [f64; 3], factor: f64) -> [f64; 3] {
    [v[0] * factor, v[1] * factor, v[2] * factor]
}

fn subtract(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn half_turn(axis: [f64; 3], point: [f64; 3]) -> [f64; 3] {
    let twice_parallel = 2.0 * dot(axis, point);
    [
        twice_parallel * axis[0] - point[0],
        twice_parallel * axis[1] - point[1],
        twice_parallel * axis[2] - point[2],
    ]
}

fn phase(value: f64, step: f64) -> f64 {
    let phase = value.rem_euclid(step) / step;
    if phase < TOLERANCE || 1.0 - phase < TOLERANCE {
        0.0
    } else {
        phase
    }
}

fn circular_gaps(mut values: Vec<f64>) -> Gaps {
    values.sort_by(f64::total_cmp);
    values.dedup_by(|a, b| (*a - *b).abs() <= TOLERANCE);
    if values.len() == 1 {
        return Gaps {
            unique: 1,
            narrowest: 1.0,
            widest: 1.0,
        };
    }
    let wrap = values[0] + 1.0 - values[values.len() - 1];
    let mut narrowest = wrap;
    let mut widest = wrap;
    for pair in values.windows(2) {
        let gap = pair[1] - pair[0];
        narrowest = narrowest.min(gap);
        widest = widest.max(gap);
    }
    Gaps {
        unique: values.len(),
        narrowest,
        widest,
    }
}

fn pair_distances(points: &[[f64; 3]; 4]) -> [f64; 6] {
    let mut distances = [0.0; 6];
    let mut at = 0;
    for i in 0..points.len() {
        for j in i + 1..points.len() {
            distances[at] = length(subtract(points[i], points[j]));
            at += 1;
        }
    }
    distances
}

fn near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= TOLERANCE,
        "{actual} differs from {expected}"
    );
}

fn run(name: &str, ruler: &str, ruler_step: f64, choices: &[Turn]) {
    let mut random = Random(SEED);
    let mut points = POINTS;
    let initial = pair_distances(&points);
    let mut log_scale = 0.0;
    let mut radial = Vec::with_capacity(TURNS + 1);
    let mut directions = Vec::with_capacity(TURNS + 1);
    let mut similarity_residual = 0.0_f64;
    let mut meridian_residual = 0.0_f64;

    let mut record = |point: [f64; 3], log_scale: f64| {
        radial.push(phase(length(point).ln() + log_scale, ruler_step));
        directions.push(phase(point[0].atan2(point[2]), 2.0 * PI));
    };
    record(points[0], log_scale);

    for _ in 0..TURNS {
        let choice = choices[(random.next() as usize) % choices.len()];
        let axis = axis(choice.odds, choice.azimuth);
        for point in &mut points {
            // Work in coordinates divided by the cumulative scale. Apply this
            // turn's scale and divide it back out, so distances can be compared
            // with their starting values without overflowing on growing runs.
            let physical = scale(half_turn(axis, *point), choice.odds);
            *point = scale(physical, choice.odds.recip());
        }
        log_scale += choice.log_scale;
        for (&actual, &started) in pair_distances(&points).iter().zip(&initial) {
            similarity_residual = similarity_residual.max((actual / started - 1.0).abs());
        }
        meridian_residual = meridian_residual.max(points[0][1].abs());
        record(points[0], log_scale);
    }

    assert!(similarity_residual <= TOLERANCE);
    assert!(meridian_residual <= TOLERANCE);
    let radial = circular_gaps(radial);
    let directions = circular_gaps(directions);
    println!(
        "{name:28} | {ruler:7} | {:5} {:.9} {:.9} | {:5} {:.9} {:.9} | {similarity_residual:.3e} | {meridian_residual:.3e}",
        radial.unique,
        radial.narrowest,
        radial.widest,
        directions.unique,
        directions.narrowest,
        directions.widest,
    );
}

fn main() {
    let golden = self_similar(2);
    let plastic = self_similar(3);
    let degree_four = self_similar(4);
    println!("Inverse scaled half-turn orbits");
    println!(
        "base | inverse odds | orbit radius | plane distance | powers of base (radius / distance)"
    );
    inverse_orbit("golden", 2, golden);
    inverse_orbit("plastic", 3, plastic);
    inverse_orbit("degree four", 4, degree_four);

    println!(
        "\nReach and similarity: seed 0x{SEED:016x}; {TURNS} turns plus the initial point; tolerance {TOLERANCE:.0e}"
    );
    println!(
        "start [0.300, 0.000, 0.400], radius 0.500; four-point cloud adds 0.001 on each coordinate axis"
    );
    println!(
        "arrangement | radial ruler | radial unique/min/max circular gap | direction unique/min/max circular gap | max relative pair-distance residual | max meridian residual"
    );
    let golden_log = golden.ln();
    let plastic_log = plastic.ln();
    run(
        "golden/inverse, opposite",
        "golden",
        golden_log,
        &[
            Turn {
                odds: golden,
                log_scale: golden_log,
                azimuth: 0.0,
            },
            Turn {
                odds: golden.recip(),
                log_scale: -golden_log,
                azimuth: PI,
            },
        ],
    );
    run(
        "golden/inverse, same side",
        "golden",
        golden_log,
        &[
            Turn {
                odds: golden,
                log_scale: golden_log,
                azimuth: 0.0,
            },
            Turn {
                odds: golden.recip(),
                log_scale: -golden_log,
                azimuth: 0.0,
            },
        ],
    );
    run(
        "golden/plastic, same side",
        "plastic",
        plastic_log,
        &[
            Turn {
                odds: golden,
                log_scale: golden_log,
                azimuth: 0.0,
            },
            Turn {
                odds: plastic,
                log_scale: plastic_log,
                azimuth: 0.0,
            },
        ],
    );
    run(
        "all four, one meridian",
        "plastic",
        plastic_log,
        &[
            Turn {
                odds: golden,
                log_scale: golden_log,
                azimuth: 0.0,
            },
            Turn {
                odds: golden.recip(),
                log_scale: -golden_log,
                azimuth: PI,
            },
            Turn {
                odds: plastic,
                log_scale: plastic_log,
                azimuth: 0.0,
            },
            Turn {
                odds: plastic.recip(),
                log_scale: -plastic_log,
                azimuth: PI,
            },
        ],
    );
}

#[test]
fn one_mark_restarts_a_turning_three_plane() {
    use std::collections::BTreeSet;

    type Arrow = [i32; 4];
    const HOME: Arrow = [1, 0, 0, 0];
    const X: Arrow = [0, 1, 0, 0];
    const Y: Arrow = [0, 0, 1, 0];
    const Z: Arrow = [0, 0, 0, 1];

    // Shortest arc a → b on the sphere: replace the tangent component
    // along b by the same amount along −a, leaving the common plane fixed.
    fn arc(v: Arrow, a: Arrow, b: Arrow) -> Arrow {
        let dot = |u: Arrow| v.iter().zip(u).map(|(x, y)| x * y).sum::<i32>();
        assert_eq!(dot(a), 0);
        let along = dot(b);
        std::array::from_fn(|i| v[i] - along * (a[i] + b[i]))
    }

    fn visit(v: Arrow, a: Arrow, b: Arrow) -> Arrow {
        arc(arc(arc(v, HOME, a), a, b), b, HOME)
    }

    fn restart(mark: Arrow) -> [Arrow; 3] {
        let read = |label| mark.map(|v| if v.abs() == label { v.signum() } else { 0 });
        let (x, y) = (read(1), read(2));
        let minor = |i: usize, j: usize| x[i] * y[j] - x[j] * y[i];
        [x, y, [0, minor(2, 3), minor(3, 1), minor(1, 2)]]
    }

    let mut seen = BTreeSet::new();
    let mut pending = vec![([X, Y, Z], [0, 1, 2, 0])];
    while let Some((frame, mark)) = pending.pop() {
        assert_eq!(restart(mark), frame);
        if !seen.insert(mark) {
            continue;
        }
        for (a, b) in [(X, Y), (Y, Z), (Z, X)] {
            for b in [b, b.map(|v| -v)] {
                let next = visit(mark, a, b);
                assert_eq!(visit(next, b, a), mark);
                pending.push((frame.map(|v| visit(v, a, b)), next));
            }
        }
    }
    assert_eq!(seen.len(), 24);

    // Same endpoint, same rotation angle. Read the first label after
    // one more common arc: its old normal coordinate is now visible.
    let xy = |v| visit(v, X, Y);
    let yz = |v| visit(v, Y, Z);
    assert_eq!(yz(xy(X)), Z);
    assert_eq!(xy(yz(X)), Y);
    let sample = |v| arc(v, HOME, Z)[0];
    let mark = [0, 1, 2, 0];
    let first = |v| sample(restart(v)[0]);
    assert_eq!((first(yz(xy(mark))), first(xy(yz(mark)))), (-1, 0));

    // Swap x,y and reverse z: the cheaper mark hides that entire trip.
    let swap = |v| visit(visit(xy(v), Z, X), Z, X);
    let cheap = [0, 1, 1, 0];
    assert_eq!(swap(cheap), cheap);
    assert_eq!(sample(swap(Z)), 1);
    assert_eq!(sample(Z), -1);

    // Same plane, opposite normal: z flips without touching the zero label.
    let across = |v| arc(arc(v, HOME, Z), Z, HOME.map(|x| -x));
    assert_eq!(across(mark), mark);
    assert_eq!(across(Z), Z.map(|x| -x));
}

//! Centered, aligned Circle → Sphere: shortest edge path under a radius floor.

use super::{FRAC_1_PI as A, PI, SPHERE as R};
use std::f64::consts::FRAC_PI_2;

type Edge = [f64; 2];
const START: Edge = [A, 0.0];
const END: Edge = [0.0, R];

#[derive(Debug)]
struct BandPath {
    length: f64,
    rim: Option<Rim>,
}

#[derive(Debug)]
struct Rim {
    radius: f64,
    contacts: [Edge; 2],
    entry_angle: f64,
    entry: f64,
    arc_end: f64,
}

#[derive(Debug, PartialEq)]
enum Budget {
    Fits,
    TooSlow,
    AtResolution,
}

impl BandPath {
    fn new(floor: f64) -> Option<Self> {
        if !(0.0..=A).contains(&floor) {
            return None;
        }
        let chord = A.hypot(R);
        if floor <= A * R / chord {
            return Some(Self {
                length: chord,
                rim: None,
            });
        }
        let entry = ((A - floor) * (A + floor)).sqrt();
        let exit = ((R - floor) * (R + floor)).sqrt();
        let entry_angle = entry.atan2(floor);
        let exit_angle = floor.atan2(exit);
        let arc_end = entry + floor * (exit_angle - entry_angle).max(0.0);
        let contacts = [
            [floor * (floor / A), floor * (entry / A)],
            [floor * (exit / R), floor * (floor / R)],
        ];
        Some(Self {
            length: arc_end + exit,
            rim: Some(Rim {
                radius: floor,
                contacts,
                entry_angle,
                entry,
                arc_end,
            }),
        })
    }

    // A floating comparison, not a directed-rounding certificate. Do not
    // decide an equality or a near tie from the last bits of the formula.
    fn budget(&self, speed: f64) -> Option<Budget> {
        if !speed.is_finite() || speed < 0.0 {
            return None;
        }
        let guard = 64.0 * f64::EPSILON * self.length;
        let slack = speed - self.length;
        Some(if slack > guard {
            Budget::Fits
        } else if slack < -guard {
            Budget::TooSlow
        } else {
            Budget::AtResolution
        })
    }

    fn edge(&self, t: f64) -> Edge {
        if t == 0.0 {
            return START;
        }
        if t == 1.0 {
            return END;
        }
        let Some(rim) = &self.rim else {
            return mix(START, END, t);
        };
        let d = t * self.length;
        if d < rim.entry {
            mix(START, rim.contacts[0], d / rim.entry)
        } else if d <= rim.arc_end {
            let (sin, cos) = (rim.entry_angle + (d - rim.entry) / rim.radius).sin_cos();
            [rim.radius * cos, rim.radius * sin]
        } else {
            mix(
                rim.contacts[1],
                END,
                (d - rim.arc_end) / (self.length - rim.arc_end),
            )
        }
    }
}

fn mix(a: Edge, b: Edge, t: f64) -> Edge {
    std::array::from_fn(|i| (1.0 - t) * a[i] + t * b[i])
}

// Fixed longitude: parallel radius and height give the actual distance.
fn band([x, z]: Edge, q: f64) -> Edge {
    [x.hypot(z * ((1.0 - q) * (1.0 + q)).sqrt()), q * z]
}

fn displacement(a: Edge, b: Edge) -> Edge {
    [b[0] - a[0], b[1] - a[1]]
}

fn norm([x, z]: Edge) -> f64 {
    x.hypot(z)
}

fn segment_clearance(a: Edge, b: Edge) -> f64 {
    let [x, z] = displacement(a, b);
    let t = (-(a[0] * x + a[1] * z) / (x * x + z * z)).clamp(0.0, 1.0);
    norm(mix(a, b, t))
}

// Independent polygon bracket. Lower: any route crosses ordered rays;
// joining crossings costs at least the chord joining their radius-b feet.
// Upper: try every visible pair of vertices on circumscribed polygon edges.
fn polygon_bracket(floor: f64, n: usize) -> [f64; 2] {
    let step = FRAC_PI_2 / n as f64;
    let foot_gap = 2.0 * floor * (step / 2.0).sin();
    let chord = norm(displacement(START, END));
    if segment_clearance(START, END) >= floor {
        return [chord, chord];
    }
    let mut lower = chord;
    let mut upper = f64::INFINITY;
    let on_ray = |angle: f64, radius: f64| [radius * angle.cos(), radius * angle.sin()];
    for i in 0..=n {
        let a = i as f64 * step;
        let left = norm(displacement(START, on_ray(a, floor.max(A * a.cos()))));
        for j in i..=n {
            let b = j as f64 * step;
            let right = norm(displacement(END, on_ray(b, floor.max(R * b.sin()))));
            lower = lower.max(left + (j - i) as f64 * foot_gap + right);
        }
    }
    let outer = floor / (step / 2.0).cos();
    let vertex_gap = 2.0 * outer * (step / 2.0).sin();
    for i in 0..n {
        let a = on_ray((i as f64 + 0.5) * step, outer);
        if segment_clearance(START, a) + 1e-14 < floor {
            continue;
        }
        for j in i..n {
            let b = on_ray((j as f64 + 0.5) * step, outer);
            if segment_clearance(b, END) + 1e-14 >= floor {
                let length = norm(displacement(START, a))
                    + (j - i) as f64 * vertex_gap
                    + norm(displacement(b, END));
                upper = upper.min(length);
            }
        }
    }
    [lower, upper]
}

#[test]
fn band_floor_matches_independent_polygon_bounds() {
    let grazing = segment_clearance(START, END);
    let floors = [
        0.0,
        grazing - 1e-6,
        grazing,
        grazing + 1e-6,
        (grazing + A) / 2.0,
        A - 1e-6,
        A,
    ];
    let cap = 0.652;
    let mut previous = 0.0;
    for floor in floors {
        let path = BandPath::new(floor).unwrap();
        let [lower, upper] = polygon_bracket(floor, 256);
        assert!(path.length >= lower - 1e-13 && path.length <= upper + 1e-13);
        assert!(upper - lower < 1e-5, "{floor}: [{lower}, {upper}]");
        assert!(path.length >= previous);
        previous = path.length;
        let min_radius = (0..=2048)
            .map(|i| norm(path.edge(i as f64 / 2048.0)))
            .fold(f64::INFINITY, f64::min);
        assert!(min_radius >= floor - 1e-14);
        assert!((min_radius - floor.max(grazing)).abs() < 1e-6);
    }
    let free = BandPath::new(0.0).unwrap();
    let fixed = BandPath::new(A).unwrap();
    assert_eq!(free.budget(cap), Some(Budget::Fits));
    let middle = BandPath::new((grazing + A) / 2.0).unwrap();
    assert_eq!(middle.budget(cap), Some(Budget::Fits));
    assert_eq!(fixed.budget(cap), Some(Budget::TooSlow));
    assert_eq!(fixed.budget(fixed.length), Some(Budget::AtResolution));
    assert_eq!(
        fixed.budget(fixed.length.next_up()),
        Some(Budget::AtResolution)
    );
    assert_eq!(fixed.budget(f64::NAN), None);
    for invalid in [-1.0, A.next_up(), f64::NAN] {
        assert!(BandPath::new(invalid).is_none());
    }
}

fn assert_join(edge: impl Fn(f64) -> Edge, speed: f64, t: f64, contact: Edge) {
    let h = 1e-6;
    let p = edge(t);
    assert!(norm(displacement(p, contact)) < 1e-14);
    if t < 1.0 {
        let forward = displacement(p, edge(t + h));
        assert!((norm(forward) / h - speed).abs() < 1e-8);
    }
    if t > 0.0 {
        let backward = displacement(edge(t - h), p);
        assert!((norm(backward) / h - speed).abs() < 1e-8);
        if t < 1.0 {
            let forward = displacement(p, edge(t + h));
            assert!(norm(displacement(backward, forward)) / h < 2e-6);
        }
    }
}

#[test]
fn band_floor_joins_and_bounds_each_label_in_both_directions() {
    let grazing = segment_clearance(START, END);
    for floor in [0.0, grazing, (grazing + A) / 2.0, A] {
        let path = BandPath::new(floor).unwrap();
        let out = |t| path.edge(t);
        let back = |t| path.edge(1.0 - t);
        assert_join(out, path.length, 0.0, START);
        assert_join(out, path.length, 1.0, END);
        if let Some(rim) = &path.rim {
            for (d, point) in [(rim.entry, rim.contacts[0]), (rim.arc_end, rim.contacts[1])] {
                let t = d / path.length;
                assert_join(out, path.length, t, point);
                assert_join(back, path.length, 1.0 - t, point);
            }
        }
        assert_tracks(out, path.length, [START, END]);
        assert_tracks(back, path.length, [END, START]);
        if floor == A {
            assert!((0..64).all(|i| norm(path.edge(i as f64 / 64.0))
                <= norm(path.edge((i + 1) as f64 / 64.0)) + 1e-14));
        }
    }
}

fn assert_tracks(edge: impl Fn(f64) -> Edge, speed: f64, ends: [Edge; 2]) {
    let endpoint = 1.0_f64.next_down();
    for q in [-1.0, -endpoint, -0.7, 0.0, 0.7, endpoint, 1.0] {
        for (t, [x, z]) in [0.0, 1.0].into_iter().zip(ends) {
            let expected = [
                if z == 0.0 {
                    x
                } else {
                    z * (1.0 - q * q).sqrt()
                },
                q * z,
            ];
            assert!(norm(displacement(band(edge(t), q), expected)) < 1e-15);
        }
        for i in 0..64 {
            let a = edge(i as f64 / 64.0);
            let b = edge((i + 1) as f64 / 64.0);
            let pa = band(a, q);
            assert!((norm(pa) - norm(a)).abs() < 1e-15);
            assert_eq!(pa[1], q * a[1]);
            let travel = norm(displacement(pa, band(b, q)));
            assert!(travel <= speed / 64.0 + 1e-14);
            if q.abs() >= endpoint {
                assert!((norm(displacement(a, b)) - travel).abs() < 2e-8);
            }
        }
    }
}

fn ellipse(t: f64) -> Edge {
    let (sin, cos) = (FRAC_PI_2 * t).sin_cos();
    [A * cos, R * sin]
}

fn sampled_bills(edge: impl Fn(f64) -> Edge, count: usize) -> [f64; 2] {
    let mut length = 0.0;
    let mut action = 0.0;
    let mut previous = edge(0.0);
    for i in 1..=count {
        let next = edge(i as f64 / count as f64);
        length += norm(displacement(previous, next));
        for j in 0..count {
            let q = (j as f64 + 0.5) / count as f64; // hemisphere symmetry
            action += norm(displacement(band(previous, q), band(next, q))).powi(2);
        }
        previous = next;
    }
    // Each time difference is multiplied by count for the speed integral;
    // the average over the same number of latitudes cancels that factor.
    [length, action]
}

#[test]
fn band_floor_prices_the_original_ellipse_and_population_action() {
    let [ellipse_length, ellipse_action] = sampled_bills(ellipse, 1024);
    assert!((ellipse_length - sampled_bills(ellipse, 512)[0]).abs() < 1e-6);
    assert!((ellipse_action - 0.169_679).abs() < 1e-5);
    let grazing = segment_clearance(START, END);
    for floor in [0.0, (grazing + A) / 2.0, A] {
        let path = BandPath::new(floor).unwrap();
        let [length, action] = sampled_bills(|t| path.edge(t), 1024);
        let coarse = sampled_bills(|t| path.edge(t), 512)[1];
        assert!((length - path.length).abs() < 1e-6);
        assert!((action - coarse).abs() < 1e-4);
        assert!(length < ellipse_length && action > ellipse_action);
        if floor == 0.0 {
            let exact = A * A + R * R - PI * PI * A * R / 8.0;
            assert!((action - exact).abs() < 1e-5);
        }
        println!(
            "floor {floor:.6} radius {:.6} peak {length:.6} mean {action:.6}",
            floor.max(grazing)
        );
    }
    println!(
        "ellipse: radius {A:.6} best peak {ellipse_length:.6} original peak {:.6} mean {ellipse_action:.6}",
        R * FRAC_PI_2
    );
}

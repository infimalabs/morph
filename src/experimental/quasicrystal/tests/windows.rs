//! Keep one physical line; compare unit-measure hidden windows. Search dual
//! waves separately from the finite physical sum used to check their strength.
use super::{frame, readings, sinc2};
use core::f64::consts::{PI, TAU};
use std::vec::Vec;

type Matrix = [[f64; 4]; 4];
type V = [f64; 3];

// Lattice points E m inside a box: bound each integer coordinate of m by
// applying the inverse to the box. Closed bounds here; callers own their cuts.
fn in_box(e: Matrix, inverse: Matrix, n: usize, mid: V, half: V, mut visit: impl FnMut(V)) {
    let range = |i: usize| {
        if i >= n {
            return 0..=0;
        }
        let c: f64 = (0..n).map(|j| inverse[i][j] * mid[j]).sum();
        let r: f64 = (0..n).map(|j| inverse[i][j].abs() * half[j]).sum();
        (c - r - 1e-8).ceil() as i64..=(c + r + 1e-8).floor() as i64
    };
    let [xs, ys, zs] = [0, 1, 2].map(range);
    for a in xs {
        for b in ys.clone() {
            for c in zs.clone() {
                let m = [a as f64, b as f64, c as f64];
                let z: V = core::array::from_fn(|i| (0..n).map(|j| e[i][j] * m[j]).sum());
                if (0..n).all(|i| (z[i] - mid[i]).abs() <= half[i] + 1e-9) {
                    visit(z);
                }
            }
        }
    }
}

// Strips are equal-width intervals centred one pitch apart. Their total
// length is one. The square has unit side in Re and Im (no sqrt(2) scale).
#[derive(Clone, Copy, Debug)]
enum Window {
    Strips(usize),
    Square,
}
impl Window {
    fn box_radius(self) -> V {
        match self {
            Self::Strips(k) => [0., (k - 1) as f64 / 2. + 0.5 / k as f64, 0.],
            Self::Square => [0., 0.5, 0.5],
        }
    }
    fn contains(self, [_, u, v]: V) -> bool {
        match self {
            Self::Strips(k) => (0..k).any(|i| {
                let d = u - (i as f64 - (k - 1) as f64 / 2.);
                (-0.5 / (k as f64)..0.5 / k as f64).contains(&d)
            }),
            Self::Square => (-0.5..0.5).contains(&u) && (-0.5..0.5).contains(&v),
        }
    }
    fn intensity(self, [_, u, v]: V) -> f64 {
        match self {
            Self::Strips(k) => {
                let amp: f64 = (0..k)
                    .map(|i| (TAU * u * (i as f64 - (k - 1) as f64 / 2.)).cos())
                    .sum();
                sinc2(u / k as f64) * (amp / k as f64).powi(2)
            }
            Self::Square => sinc2(u) * sinc2(v),
        }
    }
}

fn measure(window: Window) -> [f64; 4] {
    let (n, e, inv, spacing) = match window {
        Window::Strips(..) => {
            let f = frame::<1>();
            let (mut e, mut inv) = readings::<1>(&f);
            e.swap(0, 1);
            for row in &mut inv {
                row.swap(0, 1);
            }
            (2, e, inv, f.det)
        }
        Window::Square => {
            let f = frame::<2>();
            let (e, inv) = readings::<2>(&f);
            (3, e, inv, f.det)
        }
    };
    let transpose = |a: Matrix| core::array::from_fn(|i| core::array::from_fn(|j| a[j][i]));
    let mut best = 0.;
    let mut freq = 0.;
    in_box(
        transpose(inv),
        transpose(e),
        n,
        [0.; 3],
        [1.25 / spacing, 8., 8.],
        |z| {
            if z[0] > 0. && z[0] * spacing <= 1.25 {
                let s = window.intensity(z);
                if s > best {
                    best = s;
                    freq = z[0];
                }
            }
        },
    );
    // Outside this box, a strip sinc amplitude is at most k/(8π),
    // or one square factor is at most 1/(8π). No tail wave wins.
    let k = match window {
        Window::Strips(k) => k,
        Window::Square => 1,
    };
    assert!(best > (k as f64 / (8. * PI)).powi(2));
    let mut positions = Vec::new();
    for block in 0.. {
        let a = f64::from(block) * spacing * 16.;
        let b = f64::from(block + 1) * spacing * 16.;
        let mut half = window.box_radius();
        half[0] = (b - a) / 2.;
        let start = positions.len();
        in_box(e, inv, n, [a.midpoint(b), 0., 0.], half, |z| {
            if (a..b).contains(&z[0]) && window.contains(z) {
                positions.push(z[0]);
            }
        });
        positions[start..].sort_unstable_by(f64::total_cmp);
        if positions.len() >= 4096 {
            positions.truncate(4096);
            break;
        }
    }
    let (s, c) = positions
        .iter()
        .map(|x| (TAU * freq * x).sin_cos())
        .fold((0., 0.), |(s, c), (y, x)| (s + y, c + x));
    let measured = (s * s + c * c) / (positions.len() as f64).powi(2);
    let gap = positions
        .windows(2)
        .map(|p| (p[1] - p[0]) / spacing)
        .fold(f64::INFINITY, f64::min);
    assert!((best - measured).abs() < 0.0005);
    [freq * spacing, best, measured, gap]
}

#[test]
fn disconnected_and_complex_windows_change_visible_sheets() {
    for (window, expected) in [
        (Window::Strips(1), [1.0000, 0.4928, 0.4929, 0.7236]),
        (Window::Strips(2), [0.6180, 0.2660, 0.2660, 0.4472]),
        (Window::Strips(3), [0.3820, 0.2501, 0.2500, 0.4472]),
        (Window::Square, [0.9867, 0.2091, 0.2095, 0.3148]),
    ] {
        let result = measure(window);
        for (got, want) in result.into_iter().zip(expected) {
            assert!((got - want).abs() <= 0.00005, "{window:?}: {got} vs {want}");
        }
        std::println!("{window:?} [cycles, prediction, finite, closest] {result:.8?}");
    }
}

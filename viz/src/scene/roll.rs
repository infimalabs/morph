//! Open a box or curl it about one or two axes without stopping at a sheet.
//! Each frame reads the same shares. The roll preserves neutral lengths and
//! the ring redistributes the neutral sheet by area. A solid can stretch off
//! that sheet: keeping its labels does not keep its volume as it thins.
//!
//! For roll curvature k, ring curvature w and unrelayed coordinate p, the
//! lift of depth d above the second axis is ℓ = ℓ₀(p) + d cos(kp). The
//! volume factor (1−kd)(1−wℓ) averages to 1 + kw s² sinc(k)/3 on the
//! box: ℓ₀ averages to zero, odd powers of d vanish and mean d² = s²/3.
//! Thus volume is 8hs times that average at height h and half-depth s.
//! Relaying p changes no total. It divides the factor by 1−wℓ₀, keeping
//! area 4h evenly distributed on the neutral sheet, not on every layer.
//! With only the first direction left, the line and circle have length 2.

use core::f64::consts::{FRAC_PI_2, PI};
use morph::experimental::bend::{Bend, Chart, Form, Prepared};
use std::sync::LazyLock;

/// A single prepared layout, including the ring's area inverse.
pub struct Frame(Prepared, f64);

// Write x for roll and s for half-thickness. The first bend has positive
// factor 1 − πx·depth ≥ 1 − πx(1−x) ≥ 1 − π/4. The farthest neutral
// edge above the ring axis has π·lift = (sinc(πx) − cos(πx))/x ≤ 1/x²
// since sin(πx) ≤ π(1−x). Allow another s for the layer. Winding this
// slowly leaves 1 − π·ring·lift ≥ (1−x)/(1+πs x³) until the horn.
// Both arcs turn less than a full turn before closure, so neither can
// wrap around its axis a second time either.
fn winding(x: f64, slab: f64) -> f64 {
    let cube = x * x * x;
    cube / (1.0 + PI * slab * cube)
}

impl Frame {
    /// Forward pairs in the order line, square, cube, circle, cylinder, torus.
    pub fn new(from: Chart, to: Chart, t: f64) -> Option<Self> {
        use Chart::*;
        if !(0.0..=1.0).contains(&t) {
            return None;
        }
        // At fixed area share φ + e sin φ is constant. The largest angular
        // speed per unit e is 1/√(1−e²), at cos φ = −e. Using sin(πt/2)
        // bounds the closed tube's speed by π/2. Keep an open roll open
        // when the last fraction of a turn rounds to a full circle.
        let x = if to == Torus && t < 1.0 {
            (FRAC_PI_2 * t).sin().min(1.0_f64.next_down())
        } else {
            t
        };
        let (roll, ring, slab) = match (from, to) {
            (Line, Square) => (0.0, 0.0, 0.0),
            (Line | Square, Cube) => (0.0, 0.0, t),
            (Line | Square | Cube, Circle | Cylinder | Torus) => {
                let slab = if from == Cube { 1.0 - x } else { 0.0 };
                let ring = if to == Torus { winding(x, slab) } else { 0.0 };
                (x, ring, slab)
            }
            (Circle, Cylinder) => (1.0, 0.0, 0.0),
            (Circle | Cylinder, Torus) => (1.0, x, 0.0),
            _ => return None,
        };
        let height = match (from.reads() > 1, to.reads() > 1) {
            (true, true) => 1.0,
            (false, true) => t,
            (true, false) => 1.0 - t,
            (false, false) => 0.0,
        };
        // The integrated depth correction vanishes unless both bends
        // are active on a solid. It is not the stretch of any one dot.
        let correction = if ring != 0. && slab != 0. {
            PI * ring * (PI * roll).sin() * slab * slab / 3.
        } else {
            0.
        };
        Form::of(Line)
            .bent(Bend::Roll, roll)
            .bent(Bend::Torus, ring)
            .bent(Bend::Sheet, height)
            .bent(Bend::Slab, slab)
            .prepare()
            .map(|form| Self(form, 1. + correction))
    }

    pub(super) fn measure(&self) -> (usize, f64) {
        (self.0.reads(), self.0.measure().unwrap() * self.1)
    }

    /// Place a retained label whose shares are all in the unit interval.
    pub fn place(&self, shares: [f64; 3]) -> [f64; 3] {
        self.0.lay(&shares).unwrap().0
    }
}

/// Fixed camera box in `[min_x, min_y, min_z, max_x, max_y, max_z]` order.
pub fn bounds(from: Chart, to: Chart) -> [f64; 6] {
    use Chart::*;
    static THICK: LazyLock<[f64; 6]> = LazyLock::new(|| envelope(Cube, false));
    static LINE_RING: LazyLock<[f64; 6]> = LazyLock::new(|| envelope(Line, true));
    static SHEET_RING: LazyLock<[f64; 6]> = LazyLock::new(|| envelope(Square, true));
    static THICK_RING: LazyLock<[f64; 6]> = LazyLock::new(|| envelope(Cube, true));
    static LOOP_RING: LazyLock<[f64; 6]> = LazyLock::new(|| envelope(Circle, true));
    match (from, to) {
        (Cube, Torus) => *THICK_RING,
        (Cube, Circle | Cylinder) => *THICK,
        (Line, Torus) => *LINE_RING,
        (Square, Torus) => *SHEET_RING,
        (Circle, Torus) => *LOOP_RING,
        (_, Torus) => Bend::Torus.bounds(),
        (Circle, Cylinder) => Bend::Coil.bounds(),
        (Line, Circle) => Bend::Roll.bounds(),
        (_, Circle | Cylinder) => Bend::Tube.bounds(),
        (_, Cube) => Bend::Slab.bounds(),
        _ => Bend::Sheet.bounds(),
    }
}

// Enclose whole intervals of roll, not a sample of the trajectory. With
// positive bend factors the tip has greatest rise, and the furthest run
// is at the tip or the first quarter turn. Neutral run decreases with
// curvature; the normal offset contributes at most s·sin(min(k,π/2)).
fn envelope(from: Chart, torus: bool) -> [f64; 6] {
    let solid = from == Chart::Cube;
    let closed = from == Chart::Circle;
    let run = |k: f64, end: f64, length: f64, s: f64| {
        let neutral = if k == 0.0 {
            length
        } else {
            length * k.min(FRAC_PI_2).sin() / k
        };
        neutral + s * end.min(FRAC_PI_2).sin()
    };
    // Tip rise ∫₀¹ sin(ku) du has derivative of magnitude at most 1/2.
    let rise = |a: f64, b: f64| {
        let k = a.midpoint(b);
        (1.0 - k.cos()) / k + (b - a) / 4.0
    };
    let mut extent = [0.0_f64; 3];
    const PARTS: u32 = 128;
    for i in 0..PARTS {
        let clock = |j| {
            let t = f64::from(j) / f64::from(PARTS);
            if torus { (FRAC_PI_2 * t).sin() } else { t }
        };
        let (lo, hi) = (clock(i), clock(i + 1));
        let (a, b) = if closed { (PI, PI) } else { (PI * lo, PI * hi) };
        let slab = |x: f64| if solid { 1.0 - x } else { 0.0 };
        let s = slab(lo);
        extent[0] = extent[0].max(run(a, b, 1.0, s));
        let top = rise(a, b) + s * a.cos().abs().max(b.cos().abs());
        if torus {
            // The axis (1−sinc b)/b increases up to π, by tan(b/2) ≥ b/2.
            // Extend both generators to the interval's longest height h.
            // Their turn angles range from w to end. With −s ≤ y ≤ top,
            // tip elevation is h·rise(w) + axis·(1−cos w) + y·cos w.
            let axis = (1.0 - b.sin() / b) / b;
            let h = if from.reads() == 1 {
                f64::from(i + 1) / f64::from(PARTS)
            } else {
                1.0
            };
            let angle = |x| {
                let ring = if closed { x } else { winding(x, slab(x)) };
                PI * h * ring
            };
            let (w, end) = (angle(lo), angle(hi));
            let tip =
                h * rise(w, end) + axis * (1.0 - end.cos()) + (top * w.cos()).max(-s * end.cos());
            extent[1] = extent[1].max(tip);
            extent[2] = extent[2].max(run(w, end, h, axis + s));
        } else {
            extent[1] = extent[1].max(top);
            extent[2] = 1.0;
        }
    }
    let [x, y, z] = extent;
    [-x, if solid { -1.0 } else { 0.0 }, -z, x, y, z]
}

#[cfg(test)]
mod tests {
    use super::Chart::*;
    use super::*;

    const CHARTS: [Chart; 6] = [Line, Square, Cube, Circle, Cylinder, Torus];

    fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
        (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
    }

    #[test]
    fn retained_corners_and_seams_approach_both_charts_inside_one_box() {
        for (i, from) in CHARTS.into_iter().enumerate() {
            for &to in &CHARTS[i + 1..] {
                let box_ = bounds(from, to);
                let mut reached = [f64::INFINITY; 6];
                reached[3..].fill(f64::NEG_INFINITY);
                let dt = 1.0 / 65536.0;
                for t in (0..=64).map(|i| f64::from(i) / 64.0).chain([dt, 1.0 - dt]) {
                    let frame = Frame::new(from, to, t).unwrap();
                    for u in (0..=32)
                        .map(|i| f64::from(i) / 32.0)
                        .chain([1e-9, 1.0 - 1e-9])
                    {
                        for v in [0.0, 1e-9, 0.25, 0.5, 0.75, 1.0 - 1e-9, 1.0] {
                            for d in [0.0, 1.0] {
                                let label = [u, v, d];
                                let point = frame.place(label);
                                for (j, x) in point.into_iter().enumerate() {
                                    assert!(x >= box_[j] - 1e-12 && x <= box_[j + 3] + 1e-12);
                                    reached[j] = reached[j].min(x);
                                    reached[j + 3] = reached[j + 3].max(x);
                                }
                                if t <= dt || t >= 1.0 - dt {
                                    let chart = if t <= dt { from } else { to };
                                    let delta = distance(point, chart.place(&label).unwrap());
                                    assert!(delta <= 1e-11 + 8.0 * t.min(1.0 - t));
                                }
                                if u == 0.0 && matches!(from, Circle | Cylinder) {
                                    assert!(distance(point, frame.place([1.0, v, d])) < 1e-14);
                                }
                            }
                        }
                    }
                }
                for (hit, face) in reached.into_iter().zip(box_) {
                    assert!((hit - face).abs() < 0.1, "{from:?}→{to:?} {hit} vs {face}");
                }
            }
        }
    }

    #[test]
    fn each_transverse_fibre_moves_for_the_whole_trip() {
        // At the middle of the arc the material normal stays on y.
        // In the torus family both ends of the axis turn towards +y.
        for (i, from) in CHARTS.into_iter().enumerate() {
            for &to in &CHARTS[i + 1..] {
                for t in [0.01, 0.25, 0.5, 0.75, 0.99] {
                    let frame = Frame::new(from, to, t).unwrap();
                    let a = frame.place([0.5, 0.0, 0.5]);
                    let b = frame.place([0.5, 1.0, 0.5]);
                    let h = if to == Circle {
                        if from == Line { 0.0 } else { 1.0 - t }
                    } else if matches!(from, Line | Circle) {
                        t
                    } else {
                        1.0
                    };
                    // Along a bent axis the neutral tip sweeps an angle
                    // wh; on the outer generator the radius increases.
                    if to != Torus {
                        assert!((b[2] - a[2] - 2.0 * h).abs() < 1e-14);
                    } else {
                        let angle = 2.0 * b[1].atan2(b[2]);
                        assert!(a[2] < 0.0 && angle > 0.0 && angle < PI);
                        if matches!(from, Circle | Cylinder) {
                            let w = PI * (FRAC_PI_2 * t).sin();
                            assert!((angle - w * h).abs() < 1e-12);
                            let chord = 2.0 * (1.0 / w + 1.0 / PI) * angle.sin();
                            assert!((b[2] - a[2] - chord).abs() < 1e-12);
                        }
                    }
                    let near = frame.place([0.5, 0.5, 0.0]);
                    let far = frame.place([0.5, 0.5, 1.0]);
                    if to == Cube {
                        assert!((near[1] - far[1] - 2.0 * t).abs() < 1e-14);
                    } else if from == Cube {
                        assert!(near[1] > far[1]);
                        if to != Torus {
                            assert!((near[1] - far[1] - 2.0 * (1.0 - t)).abs() < 1e-14);
                        }
                    }
                    if matches!(from, Line | Square | Cube)
                        && matches!(to, Circle | Cylinder | Torus)
                    {
                        let rim = frame.place([1.0, 0.5, 0.5]);
                        assert!(rim[0] > 0.0 && rim[1] > 0.0);
                    }
                }
            }
        }
    }

    // Signed volume per unit share from the placed points alone. At the cube, share
    // directions in order are +x,+z,−y. A folded corner reverses the sign.
    fn density(frame: &Frame, label: [f64; 3]) -> f64 {
        let step = 1e-6;
        let column = |i: usize| {
            let mut lo = label;
            let mut hi = label;
            lo[i] -= step;
            hi[i] = (hi[i] + step).min(1.0);
            let a = frame.place(lo);
            let b = frame.place(hi);
            core::array::from_fn(|j| (b[j] - a[j]) / (hi[i] - lo[i]))
        };
        let [x, y, z] = column(0);
        let [a, b, c] = column(1);
        let [d, e, f] = column(2);
        x * (b * f - c * e) + y * (c * d - a * f) + z * (a * e - b * d)
    }

    #[test]
    fn volume_counts_both_curvatures_but_not_the_area_relabelling() {
        // Integrate in *share* coordinates. The determinant is independent
        // of axial position and quadratic in depth (two Gauss nodes).
        let nodes = [0.5 - 0.5 / 3.0_f64.sqrt(), 0.5 + 0.5 / 3.0_f64.sqrt()];
        for t in [0.25, 0.5, 0.75] {
            for to in [Circle, Cylinder, Torus] {
                let frame = Frame::new(Cube, to, t).unwrap();
                let mut total = 0.0;
                for i in 0..128 {
                    for node in nodes {
                        for d in nodes {
                            let u = (f64::from(i) + node) / 128.0;
                            total += density(&frame, [u, 0.5, d]);
                        }
                    }
                }
                let h = if to == Circle { 1.0 - t } else { 1.0 };
                let x = if to == Torus {
                    (FRAC_PI_2 * t).sin()
                } else {
                    t
                };
                let s = 1.0 - x;
                let w = if to == Torus { PI * winding(x, s) } else { 0.0 };
                let volume = 8.0 * h * s * (1.0 + w * (PI * x).sin() * s * s / 3.0);
                assert!((total / 512.0 - volume).abs() < 1e-7, "{to:?} at {t}");
            }
        }
    }

    #[test]
    fn winding_as_fast_as_roll_turns_the_outer_layer_inside_out() {
        let x = 2.0 / 3.0;
        let naive = Form::of(Cube)
            .bent(Bend::Roll, x)
            .bent(Bend::Slab, 1.0 - x)
            .bent(Bend::Torus, x);
        assert!(density(&Frame(naive.prepare().unwrap(), 1.), [1.0; 3]) < 0.0);
        for i in 1..64 {
            let t = f64::from(i) / 64.0;
            for to in [Circle, Cylinder, Torus] {
                let frame = Frame::new(Cube, to, t).unwrap();
                let volume = density(&frame, [1.0; 3]);
                assert!(volume > 0.0);
                if to == Circle {
                    let s = 1.0 - t;
                    assert!((volume - 8.0 * s * s * (1.0 + PI * t * s)).abs() < 1e-7);
                }
            }
        }
    }

    #[test]
    fn kepler_clock_limits_motion_even_at_the_fastest_seam_labels() {
        let dt = 1e-5;
        for t in [0.0, 0.5, 0.99, 1.0 - dt] {
            let e = (FRAC_PI_2 * t).sin();
            let phi = (-e).acos();
            let u = 0.5 - (phi + e * phi.sin()) / (2.0 * PI);
            for from in [Circle, Cylinder] {
                let a = Frame::new(from, Torus, t).unwrap();
                let b = Frame::new(from, Torus, t + dt).unwrap();
                for label in [[u, 0.5, 0.0], [1.0 - u, 0.5, 1.0], [0.0, 0.5, 0.0]] {
                    // The middle section has radius 1/π: speed ≤ (π/2)/π.
                    assert!(distance(a.place(label), b.place(label)) <= 0.5 * dt + 1e-12);
                }
            }
        }
    }
}

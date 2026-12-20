//! Seven geometric motions rebuilt from two rules: a turn about a centre
//! that comes in from infinity, and a layer of equal measure about a centre.
//! The shadow relabels the radial share of the filled ball. A motor family
//! that rolls every diameter of the disk loses area on the sphere; the
//! chord law the cap uses holds it. The ring holds area because its tube
//! angle is laid by Kepler's equation; laid linearly, it would stretch.

#[path = "motions/ball_cells.rs"]
mod ball_cells;
#[path = "motions/cells.rs"]
mod cells;
#[path = "motions/clock.rs"]
mod clock;
#[path = "motions/geometry.rs"]
mod geometry;
#[path = "motions/middle.rs"]
mod middle;
#[path = "motions/patch_holes.rs"]
mod patch_holes;
#[path = "motions/polar_holes.rs"]
mod polar_holes;
#[path = "motions/radial_order.rs"]
mod radial_order;
#[path = "motions/rigid.rs"]
mod rigid;
#[path = "motions/shadow_clock.rs"]
mod shadow_clock;
#[path = "motions/spin.rs"]
mod spin;

use geometry::{Point, at, distance};
use morph::experimental::bend::{Bend, Chart, Form, QuarterTurn};
use std::f64::consts::{FRAC_1_PI, FRAC_1_SQRT_2, FRAC_2_SQRT_PI, FRAC_PI_2, PI};

/// The radius of the disk of area 4; its sphere has half of it.
const DISK: f64 = FRAC_2_SQRT_PI;

const SHARES: [f64; 5] = [0.0, 0.2, 0.5, 0.8, 1.0];

fn grid() -> impl Iterator<Item = Point> {
    SHARES.into_iter().flat_map(|a| {
        SHARES
            .into_iter()
            .flat_map(move |b| SHARES.map(|c| [a, b, c]))
    })
}

fn amounts() -> impl Iterator<Item = f64> {
    (0..=20).map(|step| f64::from(step) / 20.0)
}

fn norm(u: Point) -> f64 {
    distance(u, [0.0; 3])
}

#[test]
fn same_address_turns_measure_a_chord_not_a_dot_width() {
    use morph::turn::{golden, plastic};
    use std::f64::consts::TAU;

    let whole = (1_u128 << 64) as f64;
    // These addresses include agreement, both orientations and an antipodal tie.
    for i in [0, 1, 4, 7, 233, 1 << 62, u64::MAX] {
        let (p, g) = (plastic(i).0, golden(i));
        let delta = g.wrapping_sub(p) as i64 as f64 / whole;
        let apart = 2.0 * delta.abs();
        if i == 1 << 62 {
            assert_eq!(delta, -0.5);
        }
        let chord = |area, shift: u64| {
            let place = |angle: u64| {
                let longitude = angle.wrapping_add(shift) as f64 / whole;
                Chart::Disk.place(&[longitude, area]).unwrap()
            };
            let (start, end) = (place(p), place(g));
            [0, 1, 2].map(|k| end[k] - start[k])
        };
        let rim = chord(1.0, 0);
        // At longitude zero the disk points down z; it turns toward −x.
        let (sin, cos) = (TAU * (p as f64 / whole + delta / 2.0)).sin_cos();
        let signed = 2.0 * DISK * (PI * delta).sin();
        assert!(distance(rim, [-signed * cos, 0.0, signed * sin]) < 1e-14);
        assert!((norm(rim) - 2.0 * DISK * (PI * apart / 2.0).sin()).abs() < 1e-14);
        assert!(distance(chord(1.0, 1 << 62), [rim[2], rim[1], -rim[0]]) < 1e-14);
        assert!(distance(chord(0.25, 0), rim.map(|v| v / 2.0)) < 1e-14);
        assert_eq!(chord(0.0, 0), [0.0; 3]);
    }
}

fn cross(u: Point, v: Point) -> Point {
    [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ]
}

/// The central-difference derivative of `place` in coordinate `k`.
fn partial(place: &impl Fn(Point) -> Point, point: Point, k: usize) -> Point {
    partial_at(place, point, k, 1e-6)
}

fn partial_at(place: &impl Fn(Point) -> Point, point: Point, k: usize, h: f64) -> Point {
    let (mut up, mut down) = (point, point);
    up[k] += h;
    down[k] -= h;
    let (p, q) = (place(up), place(down));
    [0, 1, 2].map(|axis| (p[axis] - q[axis]) / (2.0 * h))
}

/// The area `place` sweeps per unit of its first two coordinates.
fn area(place: impl Fn(Point) -> Point, point: Point) -> f64 {
    norm(cross(partial(&place, point, 0), partial(&place, point, 1)))
}

/// `sin x / x`, 1 at 0.
fn sinc(x: f64) -> f64 {
    if x.abs() < 1e-8 { 1.0 } else { x.sin() / x }
}

/// A rigid motion of the plane, `z ↦ e^{iθ}z + shift` in complex terms:
/// what geometric algebra calls a motor.
#[derive(Clone, Copy, Debug)]
struct Motor {
    angle: f64,
    shift: [f64; 2],
}

impl Motor {
    /// The motor that runs the origin along the first axis at unit speed
    /// for time `s` while turning at rate `kappa`: the turn by `κs` about
    /// the point `1/κ` up the second axis, a slide by `s` when `κ = 0`.
    /// Its shift is `(e^{iκs} − 1)/(iκ)`.
    fn exp(kappa: f64, s: f64) -> Self {
        let angle = kappa * s;
        let half = angle / 2.0;
        Self {
            angle,
            shift: [s * sinc(angle), s * half.sin() * sinc(half)],
        }
    }

    fn apply(self, [x, y]: [f64; 2]) -> [f64; 2] {
        let (sin, cos) = self.angle.sin_cos();
        [
            cos.mul_add(x, -sin * y) + self.shift[0],
            sin.mul_add(x, cos * y) + self.shift[1],
        ]
    }

    /// This motor followed by `next`.
    fn then(self, next: Self) -> Self {
        Self {
            angle: self.angle + next.angle,
            shift: next.apply(self.shift),
        }
    }
}

/// The turn: the point `b` along the normal from the pole, carried by
/// the motor for arc `s` at curvature `kappa`. Coordinates are along the
/// chart's direction and along the normal toward the centre.
fn turn(kappa: f64, s: f64, b: f64) -> [f64; 2] {
    Motor::exp(kappa, s).apply([0.0, b])
}

/// The layer: the radius between `from` and `to` about a centre at which
/// the fraction `share` of the layer's measure lies inside, where measure
/// grows as the radius to the power `dim`: 1 for parallel planes, whose
/// centre is at infinity, 2 for annuli and 3 for shells.
fn layer(share: f64, from: f64, to: f64, dim: i32) -> f64 {
    if dim == 1 {
        share.mul_add(to - from, from)
    } else {
        let (inner, outer) = (from.powi(dim), to.powi(dim));
        share
            .mul_add(outer - inner, inner)
            .powf(1.0 / f64::from(dim))
    }
}

/// The arc a point at distance `r` from the pole runs on the sphere of
/// curvature `kappa` so the disc it bounds keeps its area: by Archimedes
/// a cap of chord `c` has area `πc²`, so the chord is `r`.
fn chord(kappa: f64, r: f64) -> f64 {
    if kappa == 0.0 {
        r
    } else {
        2.0 / kappa * (kappa * r / 2.0).min(1.0).asin()
    }
}

/// The point at distance `r` in direction `theta` of the disk in the plane
/// of the first and third axes, carried along its own great circle by arc
/// `s` on the sphere of curvature `kappa` standing on the origin.
fn lift(kappa: f64, s: f64, theta: f64) -> Point {
    let [out, up] = turn(kappa, s, 0.0);
    let (sin, cos) = theta.sin_cos();
    [out * sin, up, out * cos]
}

/// How far the fan moves each frame: the centroid of the sector of
/// half-angle `πa` and area 4 whose inner edge has length `2(1 − a)`.
fn fan_centroid(amount: f64) -> f64 {
    if amount == 0.0 || amount == 1.0 {
        return 0.0;
    }
    let k = PI * amount;
    let inner = (1.0 - amount) / k;
    let outer = inner.hypot((4.0 / k).sqrt());
    let reach =
        2.0 * outer.mul_add(outer, inner.mul_add(inner, outer * inner)) / (3.0 * (outer + inner));
    reach * k.sin() / k - inner - (1.0 - amount)
}

/// Each bend's frame from the turn and the layer alone. A leg is its
/// motion's frame at the matching amount.
fn rebuilt(bend: Bend, [first, second, third]: Point, amount: f64) -> Point {
    let across = 2.0f64.mul_add(first, -1.0);
    let up = 2.0f64.mul_add(second, -1.0);
    // The sphere of area 4 has radius 1/√π and the cap curvature 2a/DISK.
    let sphere = DISK / 2.0;
    match bend {
        // The roll: the turn at curvature πa about the line's midpoint.
        Bend::Roll => {
            let [x, y] = turn(PI * amount, across, 0.0);
            [x, y, 0.0]
        }
        Bend::Tube => {
            let [x, y, _] = rebuilt(Bend::Roll, [first; 3], amount);
            [x, y, up]
        }
        // The height: a layer of equal thickness across 2a.
        Bend::Sheet => [across, 0.0, layer(second, -amount, amount, 1)],
        Bend::Coil => {
            let [x, y, _] = rebuilt(Bend::Roll, [first; 3], 1.0);
            [x, y, layer(second, -amount, amount, 1)]
        }
        // The ring: the same turn about the third axis, its tube angle laid
        // by the measure rule.
        Bend::Torus => {
            let tube = (kepler(amount, PI * across) / PI + 1.0) / 2.0;
            linear_ring([tube, second, third], amount)
        }
        // The fan: the roll's turn in the chart's own plane, toward −z,
        // with the height laid in annuli about its centre from the radius
        // (1 − a)/κ out to area 4; the line at radius 1/κ keeps length 2.
        Bend::Fan => {
            if amount == 0.0 {
                return [across, 0.0, up];
            }
            let k = PI * amount;
            let inner = (1.0 - amount) / k;
            let outer = inner.hypot((4.0 / k).sqrt());
            let radius = layer(second, inner, outer, 2);
            let [x, toward] = turn(k, across, 1.0 / k - radius);
            let pole = 1.0 / k - inner - (1.0 - amount);
            [x, 0.0, pole - toward - fan_centroid(amount)]
        }
        // The cap: the turn about the disk's centre along every diameter,
        // the chord held in place of the arc.
        Bend::Cap => {
            let kappa = 2.0 * amount / DISK;
            let r = DISK * second.sqrt();
            lift(kappa, chord(kappa, r), PI * across)
        }
        Bend::Cup => rebuilt(Bend::Cap, [first, second, third], amount * FRAC_1_SQRT_2),
        Bend::Close => {
            let cap = amount.mul_add(1.0 - FRAC_1_SQRT_2, FRAC_1_SQRT_2);
            rebuilt(Bend::Cap, [first, second, third], cap)
        }
        // The slab: a layer of equal thickness across 2a.
        Bend::Slab => [across, layer(third, amount, -amount, 1), up],
        // The fill: shells about the sphere's centre from (1 − a)R to R.
        Bend::Fill => {
            let [x, y, z] = rebuilt(Bend::Cap, [first, second, third], 1.0);
            let scale = layer(third, (1.0 - amount) * sphere, sphere, 3) / sphere;
            [scale * x, scale.mul_add(y - sphere, sphere), scale * z]
        }
        Bend::Project => {
            let d = 1.0 + 3.0 * amount;
            let volume = if d == 1.0 {
                1.0
            } else {
                morph::experimental::bend::shadow(d, third).unwrap()
            };
            rebuilt(Bend::Fill, [first, second, volume], 1.0)
        }
        Bend::Shadow => rebuilt(
            Bend::Fill,
            [
                first,
                second,
                morph::experimental::bend::shadow(3.0 + amount, third).unwrap(),
            ],
            1.0,
        ),
    }
}

#[test]
fn four_bends_are_legs_of_another_bends_motion() {
    // As the library computes it, so the forms agree to the last bit.
    let bowl = |amount: f64| FRAC_1_SQRT_2 + amount * (1.0 - FRAC_1_SQRT_2);
    for amount in amounts() {
        // Each leg moves the same motion of the form as another bend.
        let legs = [
            (Chart::Square, Bend::Tube, Bend::Roll, amount),
            (Chart::Circle, Bend::Coil, Bend::Sheet, amount),
            (Chart::Disk, Bend::Cup, Bend::Cap, amount * FRAC_1_SQRT_2),
            (Chart::Bowl, Bend::Close, Bend::Cap, bowl(amount)),
        ];
        for (chart, leg, motion, matched) in legs {
            let from = Form::of(chart);
            assert_eq!(from.bent(leg, amount), from.bent(motion, matched));
        }
        // And lays out what that motion lays out.
        for shares in grid() {
            let roll = at(Bend::Roll, shares, amount);
            let tube = at(Bend::Tube, shares, amount);
            let up = 2.0f64.mul_add(shares[1], -1.0);
            assert!(distance(tube, [roll[0], roll[1], up]) < 1e-15);
            let circle = at(Bend::Roll, shares, 1.0);
            let sheet = at(Bend::Sheet, shares, amount);
            let coil = at(Bend::Coil, shares, amount);
            assert!(distance(coil, [circle[0], circle[1], sheet[2]]) < 1e-15);
            let cap = Bend::Cap.place(&shares, amount * FRAC_1_SQRT_2);
            assert_eq!(Bend::Cup.place(&shares, amount), cap);
            let cap = Bend::Cap.place(&shares, bowl(amount));
            assert_eq!(Bend::Close.place(&shares, amount), cap);
        }
    }
    // One bend per field. Project sets both fill and shadow.
    let motions = [
        Bend::Roll,
        Bend::Torus,
        Bend::Sheet,
        Bend::Fan,
        Bend::Cap,
        Bend::Slab,
        Bend::Fill,
        Bend::Shadow,
    ];
    let forms = motions.map(|bend| Form::of(Chart::Line).bent(bend, 0.5));
    for (i, form) in forms.iter().enumerate() {
        assert!(forms[..i].iter().all(|other| other != form), "{i}");
    }
}

#[test]
fn every_bend_is_rebuilt_from_a_turn_and_a_layer() {
    // The turn is a one-parameter group of motors.
    for kappa in [0.0, 0.5, PI, 4.0] {
        for (s, t) in [(0.3, 0.9), (-1.0, 0.25), (2.0, -0.7)] {
            let joined = Motor::exp(kappa, s).then(Motor::exp(kappa, t));
            let whole = Motor::exp(kappa, s + t);
            let gap = (joined.angle - whole.angle)
                .abs()
                .max((joined.shift[0] - whole.shift[0]).abs())
                .max((joined.shift[1] - whole.shift[1]).abs());
            assert!(gap < 1e-15, "{kappa} {s} {t} {gap}");
        }
    }
    for bend in Bend::ALL {
        for amount in amounts() {
            for shares in grid() {
                let gap = distance(at(bend, shares, amount), rebuilt(bend, shares, amount));
                assert!(gap < 1e-13, "{bend:?} {amount} {shares:?} {gap}");
            }
        }
    }
}

#[test]
fn a_motor_that_rolls_every_diameter_loses_area_and_the_chord_holds_it() {
    // The roll is the motor family on one diameter, at curvature πa.
    for amount in amounts() {
        for u in [0.0, 0.1, 0.35, 0.5, 0.7, 1.0] {
            let across = 2.0f64.mul_add(u, -1.0);
            let carried = lift(PI * amount, across.abs(), FRAC_PI_2.copysign(across));
            let rolled = at(Bend::Roll, [u, 0.0, 0.0], amount);
            assert!(distance(carried, rolled) < 1e-15, "{amount} {u}");
        }
    }
    // On the disk, three arc laws: the roll's, the cap's chord and the
    // stereographic one. Coordinates are (r, θ).
    let laws: [fn(f64, f64) -> f64; 3] = [
        |_, r| r,
        chord,
        |kappa, r| {
            if kappa == 0.0 {
                r
            } else {
                2.0 / kappa * (kappa * r / 2.0).atan()
            }
        },
    ];
    for amount in [0.3, 0.7, 1.0] {
        let kappa = 2.0 * amount / DISK;
        for r in [0.2, 0.6, 1.0] {
            let x = kappa * r;
            let [arc, held, angles] = laws.map(|law| {
                let place = |[r, theta, _]: Point| lift(kappa, law(kappa, r), theta);
                let along = partial(&place, [r, 0.4, 0.0], 0);
                let round = partial(&place, [r, 0.4, 0.0], 1);
                (area(place, [r, 0.4, 0.0]) / r, norm(along), norm(round) / r)
            });
            // The roll's law keeps meridian lengths and loses area.
            assert!((arc.1 - 1.0).abs() < 1e-9);
            assert!((arc.0 - x.sin() / x).abs() < 1e-9 && arc.0 < 1.0, "{arc:?}");
            // The chord keeps area and stretches meridians.
            let stretch = 1.0 / (1.0 - x * x / 4.0).sqrt();
            assert!((held.0 - 1.0).abs() < 1e-9 && (held.1 - stretch).abs() < 1e-8);
            // The stereographic law keeps angles and loses more area.
            assert!((angles.1 - angles.2).abs() < 1e-9);
            let lost = (1.0 + x * x / 4.0).powi(-2);
            assert!((angles.0 - lost).abs() < 1e-9 && angles.0 < arc.0);
        }
    }
    // Wherever the disk and cap reach, κr ≤ 2, the stereographic law loses
    // more area than the roll's; the two cross between 2.81 and 2.83.
    let gap = |x: f64| x.sin() / x - (1.0 + x * x / 4.0).powi(-2);
    assert!((1..=2000).all(|i| gap(f64::from(i) / 1000.0) > 0.0));
    assert!(gap(2.81) > 0.0 && gap(2.83) < 0.0);
}

/// The tube angle on `[−π, π]` with `φ + e·sin φ = m`, by bisection down
/// to neighbouring floats: the left side rises for `e ≤ 1`. The ends solve
/// it exactly; near them at `e = 1` the root moves by the cube root of a
/// rounding error.
fn kepler(eccentricity: f64, mean: f64) -> f64 {
    if mean.abs() == PI {
        return mean;
    }
    let (mut low, mut high) = (-PI, PI);
    loop {
        let mid = f64::midpoint(low, high);
        if mid <= low || mid >= high {
            return mid;
        }
        if eccentricity.mul_add(mid.sin(), mid) < mean {
            low = mid;
        } else {
            high = mid;
        }
    }
}

/// The turn about the third axis through the rolled circle's centre,
/// carrying each tube point at its lift, with the tube angle linear in the
/// first share.
fn linear_ring([first, second, _]: Point, amount: f64) -> Point {
    let up = 2.0f64.mul_add(second, -1.0);
    let [x, y, _] = rebuilt(Bend::Roll, [first; 3], 1.0);
    let [along, toward] = turn(PI * amount, up, y - FRAC_1_PI);
    [x, FRAC_1_PI + toward, along]
}

#[test]
fn coil_stretch_reads_the_first_share_against_the_second() {
    let ratio = |place: &dyn Fn(Point) -> Point, p| {
        let at = |s| place(s);
        norm(partial(&at, p, 0)) / norm(partial(&at, p, 1))
    };
    for p in [[0.25, 0.2, 0.0], [0.5, 0.75, 0.0], [0.85, 0.6, 0.0]] {
        // Hemisphere height rises by R over one share: r²/R² = 1 − (1−s)².
        let bowl = |s: Point| Chart::Bowl.place(&s).unwrap();
        let expected = 2.0 * PI * p[1] * (2.0 - p[1]);
        assert!((ratio(&bowl, p) - expected).abs() < 1e-8);

        // On the horn R=r, but the angle-laid and area-laid tube speeds differ.
        let mean = PI * (2.0 * p[0] - 1.0);
        let linear = |s| linear_ring(s, 1.0);
        assert!((ratio(&linear, p) - (1.0 + mean.cos()).recip()).abs() < 1e-8);
        let torus = |s: Point| Chart::Torus.place(&s).unwrap();
        let expected = (1.0 + kepler(1.0, mean).cos()).powi(-2);
        assert!((ratio(&torus, p) - expected).abs() < 1e-8);
    }
}

#[test]
fn the_ring_holds_area_by_laying_its_tube_by_keplers_equation() {
    let cylinder = |shares: Point| Chart::Cylinder.place(&shares).unwrap();
    for shares in grid() {
        assert!(distance(at(Bend::Torus, shares, 0.0), cylinder(shares)) < 1e-15);
        // At 1 every point lies on the horn torus about the axis circle.
        let [x, y, z] = at(Bend::Torus, shares, 1.0);
        let axis = (y - 2.0 * FRAC_1_PI).hypot(z) - FRAC_1_PI;
        assert!((x.hypot(axis) - FRAC_1_PI).abs() < 1e-15, "{shares:?}");
    }
    for amount in [0.3, 0.7, 1.0] {
        for first in [0.1, 0.3, 0.5, 0.7, 0.9] {
            for second in [0.2, 0.6] {
                let point = [first, second, 0.0];
                let held = area(|shares| at(Bend::Torus, shares, amount), point);
                assert!((held - 4.0).abs() < 1e-5, "{amount} {first} {held}");
                assert_eq!(Bend::Torus.stretch(&point, amount), Some(1.0));
                // Laid linearly, the same turn stretches area by 1 + a cos φ.
                let phi = PI * 2.0f64.mul_add(first, -1.0);
                let linear = area(|shares| linear_ring(shares, amount), point);
                let stretch = amount.mul_add(phi.cos(), 1.0);
                assert!((linear - 4.0 * stretch).abs() < 1e-5, "{amount} {first}");
                // Lengths along the axis are held by neither.
                let phi = kepler(amount, phi);
                let ring = partial(&|shares| at(Bend::Torus, shares, amount), point, 1);
                let length = 2.0 * amount.mul_add(phi.cos(), 1.0);
                assert!((norm(ring) - length).abs() < 1e-6, "{amount} {first}");
            }
        }
    }
    // The torus chart is relabelled, not joined by a new edge: its share
    // 3/4 sits where φ + sin φ = π/2, φ ≈ 0.8317, not at the linear chart's
    // quarter turn, a chord of about 0.2299 away.
    let point = [0.75, 0.5, 0.0];
    let [x, y, _] = Chart::Torus.place(&point).unwrap();
    let phi = x.atan2(FRAC_1_PI - y);
    assert!((phi - kepler(1.0, FRAC_PI_2)).abs() < 1e-14, "{phi}");
    let moved = distance([x, y, 0.0], linear_ring(point, 1.0));
    assert!((moved - 0.2299).abs() < 1e-4, "{moved}");
    // The quarter turn now takes the share 3/4 + 1/(2π): there the left
    // side of Kepler's equation is π/2 + 1.
    let quarter = Chart::Torus.place(&[0.75 + FRAC_1_PI / 2.0, 0.5]).unwrap();
    assert!(distance(quarter, linear_ring(point, 1.0)) < 1e-14);
}

/// A radius from the equal-volume share, and a unit direction from the
/// equal-area shares. The center is common, so it cancels in differences.
fn polar_fill([turn, height, volume]: Point, fill: f64) -> (f64, Point) {
    let hole = (1.0 - fill).powi(3);
    let radius = DISK / 2.0 * (hole + (1.0 - hole) * volume).cbrt();
    let ring = 2.0 * (height * (1.0 - height)).sqrt();
    let (sin, cos) = (PI * (2.0 * turn - 1.0)).sin_cos();
    (radius, [ring * sin, 2.0 * height - 1.0, ring * cos])
}

#[test]
fn a_marked_dot_keeps_its_ray_but_a_radius_needs_the_count() {
    let radius = DISK / 2.0;
    let from_centre = |i, n| {
        let [x, y, z] = at(Bend::Fill, morph::cover::plastic(i, n), 1.0);
        [x, y - radius, z]
    };
    for i in 0..12 {
        let p = from_centre(i, 12);
        let q = from_centre(i, 96);
        assert!(distance(q, p.map(|x| x / 2.0)) < 1e-14);
        assert_eq!((12.0 * (norm(p) / radius).powi(3)).floor() as u64, i);
    }

    let marked = from_centre(1, 12);
    let other = from_centre(0, 4);
    assert!((norm(marked) - radius / 2.0).abs() < 1e-14);
    assert!((norm(other) - norm(marked)).abs() < 1e-14);
    assert!(distance(marked, other) > radius / 2.0);
}

#[test]
fn longitude_buys_depth_in_either_order_without_losing_a_dot() {
    const SIXTH: [usize; 6] = [0, 3, 4, 1, 2, 5];
    const N: usize = 72;
    let midpoint = |i: usize, bins: usize| (i as f64 + 0.5) / bins as f64;
    // Remainders alone promise disjoint shells to exactly these two dots.
    for (i, &sixth) in SIXTH.iter().enumerate() {
        let conflicts = !(0..6).any(|s| s / 3 == i % 2 && s / 2 == i % 3);
        assert_eq!(conflicts, matches!(i, 2 | 3));
        assert_eq!(sixth / 2, i % 3);
        assert_eq!(sixth / 3 != i % 2, conflicts);
        assert_eq!(SIXTH[sixth], i);
    }

    for height in [0.125, 0.5, 0.875] {
        for shells in [2, 3, 6, 12, 18, 36] {
            let rays = N / shells;
            let mut worst = 0.0_f64;
            for i in 0..N {
                // The low longitude digit supplies the high volume digit.
                let depth = 6 * SIXTH[i % 6] + SIXTH[i / 6 % 6];
                let turn = midpoint(i / shells, rays);
                let volume = midpoint(depth / (36 / shells), shells);
                let [x, y, z] = at(Bend::Fill, [turn, height, volume], 1.0);
                let delta = [x, y - DISK / 2.0, z];
                let radius = norm(delta);
                let old = polar_fill([midpoint(i, N), height, 0.0], 0.0).1;
                worst = worst.max(distance(old, delta.map(|v| v / radius)));

                // Read the actual ball, without the old index or the order of splits.
                let ray = ((x.atan2(z) / (2.0 * PI) + 0.5) * rays as f64) as usize;
                let shell = ((radius / (DISK / 2.0)).powi(3) * shells as f64) as usize;
                assert_eq!((ray, shell), (i / shells, depth / (36 / shells)));

                let split = if shells > 6 { shells / 6 } else { shells };
                let start = split * ray;
                let mut address = (start..start + split)
                    .find(|j| SIXTH[j % 6] / (6 / split) == shell % split)
                    .unwrap();
                if shells > 6 {
                    address = 6 * address + SIXTH[shell / split];
                }
                assert_eq!(address, i);
            }
            let shift = (shells - 1) as f64 / (2 * N) as f64;
            let ring = 2.0 * (height * (1.0 - height)).sqrt();
            assert!((worst - 2.0 * ring * (PI * shift).sin()).abs() < 1e-13);
        }
    }
}

#[test]
fn quarter_turn_prices_the_motion_of_actual_rings() {
    let a = FRAC_1_PI.powi(2) / 2.0;
    let steps = 1024;
    let dt = 1.0 / f64::from(steps);
    for (cap, center, b) in [
        (Chart::Disk, 0.0, FRAC_1_PI),
        (Chart::Bowl, DISK * FRAC_1_SQRT_2 / 2.0, 5.0 / (6.0 * PI)),
        (Chart::Sphere, DISK / 2.0, 2.0 / (3.0 * PI)),
    ] {
        let turn = QuarterTurn::new(a, b).unwrap();
        let reverse = QuarterTurn::new(b, a).unwrap();
        assert_eq!(turn.costs(), reverse.costs());
        let mut motion = [0.0; 3];
        // Two Gauss heights integrate the quadratic transverse moment.
        // Opposite longitudes cancel the cross term and at these angles
        // each contributes half the squared radius about the tilt axis.
        for v in [-1.0, 1.0].map(|h| 0.5 + h / 12.0_f64.sqrt()) {
            for u in [0.125, 0.625] {
                let [x, y, z] = cap.place(&[u, v]).unwrap();
                let radius = x.hypot(z);
                let frames = |t: f64| {
                    let (s, c) = (FRAC_PI_2 * t).sin_cos();
                    let scale = (s * radius).hypot(c * FRAC_1_PI) / radius;
                    let fixed = [scale * x, s * (y - center), scale * z];
                    let rotate = |[x, y, z]: Point, (sin, cos): (f64, f64)| {
                        [x, cos * y - sin * z, sin * y + cos * z]
                    };
                    let even = rotate(fixed, (c, s));
                    let low = rotate(even, turn.correction(t).unwrap());
                    let (sin, cos) = reverse.correction(1.0 - t).unwrap();
                    let limited = rotate(even, turn.peak_correction(t).unwrap());
                    let (ps, pc) = reverse.peak_correction(1.0 - t).unwrap();
                    assert!(distance(limited, rotate(even, (-ps, pc))) < 1e-14);
                    assert!(distance(low, rotate(even, (-sin, cos))) < 1e-14);
                    if t == 0.0 || t == 1.0 {
                        assert_eq!(low, even);
                        assert_eq!(limited, even);
                    }
                    [fixed, even, low]
                };
                let mut last = frames(0.0);
                for i in 1..=steps {
                    let next = frames(f64::from(i) * dt);
                    for j in 0..3 {
                        motion[j] += distance(last[j], next[j]).powi(2) / (4.0 * dt);
                    }
                    last = next;
                }
            }
        }
        let [fixed, even, low] = motion;
        assert!(fixed < low && low < even);
        for (measured, price) in [even - fixed, low - fixed].into_iter().zip(turn.costs()) {
            assert!(
                (measured - price).abs() < 5e-6,
                "{cap:?}: {measured} vs {price}"
            );
        }
    }
}

#[test]
fn quarter_turn_one_more_bisection_admits_a_long_arm() {
    let bisect = |(s, c): (f64, f64), (u, v): (f64, f64)| {
        let length = (s + u).hypot(c + v);
        ((s + u) / length, (c + v) / length)
    };
    for q in [1.0_f64, (2.0 * PI).sqrt(), 16.0] {
        let r = q.sqrt();
        let k = ((r + 1.0 / r) / 2.0).sqrt() + (r - 1.0) / (2.0 * r).sqrt();
        let prepare = |reverse| {
            let [base, hi, lo] = [q, r * k, r / k].map(|p| {
                let (a, b) = if reverse { (p * p, 1.) } else { (1., p * p) };
                QuarterTurn::new(a, b).unwrap()
            });
            move |t| {
                let old = base.peak_correction(t).unwrap();
                let other = bisect(hi.correction(t).unwrap(), lo.correction(t).unwrap());
                [old, other, bisect(old, other)]
            }
        };
        let (forward, backward) = (prepare(false), prepare(true));
        let frame = |t: f64| {
            let corrections = forward(t);
            for ((s, c), (u, v)) in corrections.into_iter().zip(backward(1.0 - t)) {
                assert!((s + u).hypot(c - v) < 1e-14);
                if t == 0.0 || t == 1.0 || q == 1.0 {
                    assert_eq!((s, c), (0., 1.));
                }
            }
            let (s, c) = (FRAC_PI_2 * t).sin_cos();
            let radius = c.hypot(q * s);
            let points =
                corrections.map(|(u, v)| [radius * (c * v + s * u), radius * (s * v - c * u), 0.]);
            (radius, points)
        };
        let a = (1.0 + 1.0 / q) / 2.0;
        let b = 1.0 / r;
        let (lower, upper) = ((a * b).sqrt(), (a + b) / 2.0);
        let steps = 4096;
        let mut peaks = [0.0_f64; 2];
        let (mut radius, mut points) = frame(0.);
        for i in 1..=steps {
            let (next_radius, next) = frame(f64::from(i) / f64::from(steps));
            // Either of two opposite marks. Remove the radial jump from
            // squared displacement to charge only the turn.
            let [old, other, refined] = [0, 1, 2].map(|j| {
                let travel = distance(points[j], next[j]);
                (travel.powi(2) - (next_radius - radius).powi(2)).sqrt() * f64::from(steps)
                    / (FRAC_PI_2 * q)
            });
            assert!((old * other - lower * upper).abs() < 1e-5);
            peaks = [peaks[0].max(old), peaks[1].max(refined)];
            (radius, points) = (next_radius, next);
        }
        assert!((peaks[0] - upper).abs() < 1e-5);
        assert!((peaks[1] - (lower + upper) / 2.0).abs() < 1e-5);
        if q == 16.0 {
            assert!(peaks[1] < 0.38 && 0.38 < peaks[0]);
        }
    }
}

#[test]
fn quarter_turn_needs_the_path_not_just_the_midpoint() {
    let turn = QuarterTurn::new(1.0, 4.0).unwrap();
    for t in [0.0, 0.25, 0.5, 1.0] {
        let (s, c) = (FRAC_PI_2 * t).sin_cos();
        let (sin, cos) = turn.correction(t).unwrap();
        let point = |r: f64| [r * (c * cos + s * sin), r * (s * cos - c * sin), 0.0];
        assert!(distance(point(c.hypot(2.0 * s)), [c, 2.0 * s, 0.0]) < 1e-14);
        // A different radius law admits a straight path with the same
        // endpoints. Bound action by each subchord's squared speed × time.
        let p = point((1.0 - t).hypot(2.0 * t));
        if t == 0.25 {
            let action = distance([1.0, 0.0, 0.0], p).powi(2) / t
                + distance(p, [0.0, 2.0, 0.0]).powi(2) / (1.0 - t);
            assert!(action > 5.0);
        } else {
            assert!(distance(p, [1.0 - t, 2.0 * t, 0.0]) < 1e-14);
        }
    }
}

#[test]
fn quarter_turn_does_not_need_a_representable_ratio() {
    let equal = QuarterTurn::new(4.0, 4.0).unwrap();
    assert_eq!(equal.correction(0.3), Some((0.0, 1.0)));
    assert_eq!(equal.peak_correction(0.3), Some((0.0, 1.0)));
    assert_eq!(equal.costs(), [PI.powi(2); 2]);
    for invalid in [0.0, -1.0, f64::INFINITY, f64::NAN] {
        assert!(QuarterTurn::new(invalid, 1.0).is_none());
        assert!(QuarterTurn::new(1.0, invalid).is_none());
    }
    for invalid in [-0.1, 1.1, f64::NAN] {
        assert!(equal.correction(invalid).is_none());
        assert!(equal.peak_correction(invalid).is_none());
    }
    let tiny = f64::from_bits(1);
    let turn = QuarterTurn::new(tiny, f64::MAX).unwrap();
    let (sin, cos) = turn.correction(0.5).unwrap();
    assert!((sin + FRAC_1_SQRT_2).abs() < 1e-15);
    assert!((cos - FRAC_1_SQRT_2).abs() < 1e-15);
    // At this ratio both elementary directions approach the final axis.
    // The two bisections therefore correct by −3π/16 at half time.
    let (ps, pc) = turn.peak_correction(0.5).unwrap();
    let (s, c) = (-3.0 * PI / 16.0).sin_cos();
    assert!((ps - s).hypot(pc - c) < 1e-15);
    let [even, low] = turn.costs();
    assert!(even.is_infinite());
    assert!((low / (tiny * f64::MAX).sqrt() - FRAC_PI_2.powi(2)).abs() < 1e-14);
}

#[test]
fn inertia_stencil_can_miss_both_zeros_of_the_signed_volume() {
    let frame = Form::of(Chart::Torus)
        .bent(Bend::Slab, 0.5)
        .prepare()
        .unwrap();
    let place = |p: Point| frame.lay(&p).unwrap().0;
    let phi = 2.0 * PI / 3.0;
    let first = 0.5 + (phi + phi.sin()) / (2.0 * PI);
    let stretch = |s| frame.lay(&[first, 0.5, s]).unwrap().1;
    // Same orientation at both sampled layers, opposite in between.
    assert!(stretch(0.125) < 0.0 && stretch(0.875) < 0.0 && stretch(0.5) > 0.0);
    for root in [0.5 - FRAC_1_PI, 0.5 + FRAC_1_PI] {
        assert!(stretch(root).abs() < 1e-13);
        for s in [root - 0.02, root + 0.02] {
            let p = [first, 0.5, s];
            let a = 1.0 + PI * (s - 0.5);
            let exact = [
                [-2.0 * a, 4.0 * a * phi.sin(), 0.0],
                [0.0, 0.0, 2.0 - a],
                [phi.sin(), 0.5, 0.0],
            ];
            assert!((stretch(s) - a * (2.0 - a)).abs() < 1e-13);
            let mut previous = f64::INFINITY;
            for power in 8..=15 {
                let h = 2.0_f64.powi(-power);
                let error: f64 = exact
                    .iter()
                    .enumerate()
                    .map(|(k, &d)| distance(partial_at(&place, p, k, h), d))
                    .sum();
                assert!(error < previous / 3.0, "s={s}, h={h}, error={error}");
                previous = error;
            }
            assert!(previous < 1e-5);
        }
    }
}

/// Axial inertia in units of mass times radius squared. A mass sample
/// keeps its weight; a volume sample needs the placement's local density.
#[test]
fn axial_inertia_distinguishes_carried_mass_from_uniform_density() {
    let sphere = Form::of(Chart::Sphere);
    let half = sphere.bent(Bend::Fill, 0.5);
    let volume = 4.0 / (3.0 * PI.sqrt());
    // Independent moments: two of d+2 equal squared coordinates for the
    // projected laws. For the half fill subtract the missing half-radius
    // ball: it removes 1/32 of inertia but 1/8 of volume.
    for (form, measure, carried, uniform) in [
        (sphere, 4.0, 2.0 / 3.0, 2.0 / 3.0),
        (half, volume * 0.875, 31.0 / 70.0, 31.0 / 70.0),
        (Form::projected(2.0).unwrap(), volume, 0.5, 0.4),
        (Form::projected(3.0).unwrap(), volume, 0.4, 0.4),
        (Form::projected(4.0).unwrap(), volume, 1.0 / 3.0, 0.4),
    ] {
        let frame = form.prepare().unwrap();
        let scale = frame.measure().unwrap();
        let (mut mass_sum, mut space_sum, mut size) = (0.0, 0.0, 0.0);
        let (mut biased, mut biased_size) = (0.0, 0.0);
        // Longitude cancels. The biased response is quartic in height,
        // so use three Gauss nodes there. Two per radial panel suffice
        // with cubic approach to the shadow's singular endpoints.
        let delta = 0.5 * 0.6_f64.sqrt();
        let heights = [
            (0.5 - delta, 5.0 / 18.0),
            (0.5, 4.0 / 9.0),
            (0.5 + delta, 5.0 / 18.0),
        ];
        let offset = 0.5 / 3.0_f64.sqrt();
        let nodes = [0.5 - offset, 0.5 + offset];
        for i in 0..64 {
            for node in nodes {
                let u = (f64::from(i) + node) / 64.0;
                let tail = 0.5 * u.powi(3);
                let radial = 1.5 * u * u / (64.0 * 2.0);
                for s in [tail, 1.0 - tail] {
                    for (height, angular) in heights {
                        let q = 0.5 + 1.5 * (2.0 * height - 1.0).powi(2);
                        let incoming = radial * angular * q;
                        let weight = incoming / q;
                        let ([x, _, z], stretch) = frame.lay(&[0.25, height, s]).unwrap();
                        let response = PI * (x * x + z * z);
                        let density = scale * stretch.abs();
                        let piece = weight * density;
                        biased += incoming * density * response;
                        biased_size += incoming * density;
                        mass_sum += weight * response;
                        space_sum += piece * response;
                        size += piece;
                    }
                }
            }
        }
        assert!((size - measure).abs() < 1e-7, "{form:?}: {size}");
        assert!((mass_sum - carried).abs() < 1e-7, "{form:?}: {mass_sum}");
        assert!((biased_size - measure).abs() < 1e-7);
        assert!((biased / biased_size - 0.8 * uniform).abs() < 1e-7);
        assert!(
            (space_sum - measure * uniform).abs() < 1e-7,
            "{form:?}: {space_sum}"
        );
    }

    // A radial temperature cannot be recovered at the collapsed address.
    let [inner, outer] = [0.125, 1.0].map(|v| [0.25, 0.5, v]);
    let fill = |s, t| at(Bend::Fill, s, t);
    assert!((distance(fill(inner, 1.0), fill(outer, 1.0)) - DISK / 4.0).abs() < 1e-14);
    assert_eq!(fill(inner, 0.0), fill(outer, 0.0));
    assert_eq!(Bend::Fill.stretch(&inner, 0.0), Some(0.0));
}

#[test]
fn radial_and_angular_spacing_during_fill() {
    use morph::cover;
    use morph::experimental::layered::{Round, cover_layered};

    let parts = |(r, n): (f64, Point), (s, m): (f64, Point)| {
        ((r - s).powi(2), r * s * distance(n, m).powi(2))
    };
    for fill in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let placed = Form::of(Chart::Sphere)
            .bent(Bend::Fill, fill)
            .prepare()
            .unwrap();
        let point = |shares: Point| placed.lay(&shares).unwrap().0;
        let a = [0.125, 0.25, 0.125];
        for b in [[0.125, 0.25, 0.875], [0.625, 0.75, 0.125]] {
            let (radial, angular) = parts(polar_fill(a, fill), polar_fill(b, fill));
            assert_eq!(if a[2] == b[2] { radial } else { angular }, 0.0);
            assert!((radial + angular - distance(point(a), point(b)).powi(2)).abs() < 2e-13);
        }
        for count in [64, 256, 512] {
            for layered in [false, true] {
                let dots: Vec<_> = (0..count)
                    .map(|i| {
                        let shares = if layered {
                            let [u, v, radius] =
                                cover_layered(i, count, &[&Round::Ball(3)]).unwrap();
                            [u, v, radius.powi(3)]
                        } else {
                            cover::plastic(i, count)
                        };
                        (polar_fill(shares, fill), point(shares))
                    })
                    .collect();
                // Both covers visit the radii in nondecreasing order.
                let bands = 1 + dots.windows(2).filter(|p| p[0].0.0 != p[1].0.0).count();
                let mut nearest = f64::INFINITY;
                let mut report = (0, 0, 0.0, 0.0);
                for (i, &(a, x)) in dots.iter().enumerate() {
                    for (j, &(b, y)) in dots[..i].iter().enumerate() {
                        let d = distance(x, y);
                        let (radial, angular) = parts(a, b);
                        assert!((radial + angular - d * d).abs() < 2e-13);
                        if d < nearest {
                            nearest = d;
                            report = (j, i, radial, angular);
                        }
                    }
                }
                let (j, i, radial, angular) = report;
                let cover = if layered { "layered" } else { "three" };
                println!(
                    "{count} {cover} t={fill} bands={bands} pair={j},{i} d={nearest:.6} radial²={radial:.8} angular²={angular:.8}"
                );
            }
        }
    }
}

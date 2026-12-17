//! Choose a motion by what must stay fixed.
//!
//! - **Labelled endpoints only.** [`CloudMotion::new`] moves each mark
//!   straight to its target at constant speed.
//! - **Cloud size as well.** [`CloudMotion::with_linear_radius`] varies the
//!   weighted root mean square distance from the moving centroid linearly.
//!   Use [`CloudMotion::with_radius`] for another schedule. Both return
//!   `None` when opposite centred clouds leave the arc's plane ambiguous.
//!   The straight motion still works.
//! - **Intermediate shapes.** Choose a [`Bend`] between charts or a
//!   [`Route`] through several charts.
//!
//! Prescribing size can move a collision without preventing it. Take four
//! equally weighted marks at `(±1, 0, 0)` and `(0, 0, ±1)`. Send each
//! `(x, 0, z)` to `(-x, 1 + 2z, z)`. The first pair meets at time ½ on
//! straight paths, but at `2 / (2 + √3)` when the radius grows linearly
//! from 1 to √3.
//!
//! # Moving between charts
//!
//! A point's shares say where it sits in an order: how far along a line, how
//! far round a turn, how much area or volume lies before it. A [`Chart`]
//! lays those shares out in space. A [`Bend`] is a one-parameter family of
//! layouts from one chart (`amount` 0) to another (`amount` 1) that moves
//! the layout and, where possible, never the shares. Bends agree at their
//! common chart. This does not guarantee continuity in a discarded share:
//! the zero radial quantile of [`Bend::Project`] leaves the sphere at once.
//!
//! These bends hold length or area in every frame:
//!
//! - [`Bend::Roll`] rolls the segment `[-1, 1]` into the circle of
//!   circumference 2 by raising its curvature from 0 to π about the fixed
//!   midpoint. Each frame is an arc of the same length.
//! - [`Bend::Tube`] rolls the square `[-1, 1]²` the same way across, its
//!   second share running up the axis: the cylinder of circumference and
//!   height 2. Rolling preserves intrinsic lengths locally, not chords.
//! - [`Bend::Fan`] opens the square into annular sectors of area 4 whose
//!   inner edge shrinks from length 2 to nothing: the disk of area 4. The
//!   squared radius is linear in the second share, so area holds exactly,
//!   while lengths across and outward trade against each other. Each frame
//!   sits with its centroid at the origin, where both charts have theirs,
//!   so on average over the shares points travel less than with the inner
//!   edge's midpoint running straight to the center.
//! - [`Bend::Cap`] lifts that disk through spherical caps of area 4 to the
//!   sphere of the same area. By Archimedes' hat-box relation a cap's area
//!   is linear in height, so placing a point's area share at that fraction
//!   of the cap's height holds area exactly in every frame;
//!   [`crate::experimental::frame::BallRead`] reads the same relation on the
//!   closed sphere.
//! - [`Bend::Cup`] and [`Bend::Close`] are that lift in two parts, either
//!   side of [`Chart::Bowl`]: the cap that is half its sphere, reached
//!   when the cap has gone `1/√2` of its way. They add no frame of their
//!   own; they make the bowl a chart to leave from and arrive at.
//! - [`Bend::Torus`] bends the closed tube's axis into a circle. Lengths
//!   along the axis are multiplied by `1 + amount · cos φ` at tube angle φ,
//!   and no smooth layout of a flat torus in space holds length. Area it
//!   holds: the first share places φ where `φ + amount · sin φ` is linear
//!   in it, Kepler's equation, so the share is the area before the point,
//!   as on every other chart. [`Chart::Torus`] is laid out the same way,
//!   not by tube angle.
//!
//! A thickening or fill takes one extra share, inactive at the start.
//! Thereafter it divides the measure of the occupied region:
//!
//! - [`Bend::Sheet`], [`Bend::Coil`] and [`Bend::Slab`] thicken the line
//!   into the square, the circle into the cylinder and the square into the
//!   cube `[-1, 1]³`, the new share running across a thickness of
//!   `2 · amount`.
//! - [`Bend::Fill`] fills the sphere inward through shells whose inner
//!   radius shrinks to nothing: the solid ball. The cubed radius is linear
//!   in the third share. Volume per share is uniform, not fixed in time.
//!
//! Every placement refuses non-finite or out-of-range
//! input, or fewer shares than the bend reads, with `None`: a bend cannot
//! lay out a share its points do not have.
//!
//! A [`Form`] tracks roll, ring, height, fan, cap, slab, fill and radial
//! shadow. [`Bend::Project`] sets both fill and shadow. The geometric
//! motions compose as follows:
//!
//! - A height, slab or fill is the higher chart read through a narrowed
//!   share, so it composes with every other motion exactly.
//! - The fan and the cap compose as a sector of a spherical cap resting on
//!   the midpoint of its inner edge, which holds area exactly. This is a
//!   property of each frame, not of the path between frames. At a square or
//!   cube, a continuous departure must recover the flat meridian: as the
//!   fan vanishes, `cap / fan` must tend to zero. Held at `q` instead, the
//!   frame tends to the square narrowed across by `k = √(1 − q²/4π)` and
//!   lengthened outward from its inner edge by `1/k`: the same area, but
//!   not the square. The narrowing follows from the placement and the
//!   lengthening from the held area; a test holds both to within the
//!   order of the fan. The whole form moves with the flat fan's centroid.
//! - A slab or fill on a cap is a shell of equal-volume layers about the
//!   cap's center.
//! - The roll and the ring bend whatever has been laid out about their own
//!   neutral lines. Off those lines they stretch, and [`Form::stretch`]
//!   states the factor, negative where the layout folds through. The ring
//!   lays the across share out where a rolled sheet's area before it is
//!   linear in the share, so a sheet that nothing but the roll, the height
//!   and the ring has moved holds every share. When a partly rolled sheet
//!   is ringed past its own center it folds, and every share then gets the
//!   same area, the folded side counted again.
//!
//! At regular points the length, area or volume per unit of the shares
//! a form reads is [`Form::measure`] times the absolute value of
//! [`Form::stretch`]. With unit stretch this density is constant on the
//! supported shares. It gives the whole measure (counting folds) when the
//! whole unit share domain is supported, not when an overwide cap refuses
//! part of it. At height `h` it is `4h` on two shares, and on three
//!
//! ```text
//! 4h ∫ (1 + 2H t + K t²) dt  =  4h (a + b) (1 + H (b − a) + K (a² − a b + b²) / 3)
//! ```
//!
//! over the depths `−a ≤ t ≤ b`: the skin's area times the shell's
//! thickness times a factor for its curvature. This is Steiner's formula
//! for the layers parallel to a skin of mean curvature `H` and Gaussian
//! curvature `K`, positive on a dome and negative on a saddle (**cited**:
//! J. Steiner, *Über parallele Flächen*, 1840). Exchanging the two sides
//! of the skin changes the sign of `H` alone. Here the skin is part of a
//! sphere of curvature `c = √π · cap`, so `H = c` and `K = c²`; `b = slab`
//! is the depth beyond the skin and `a = slab + fill / √π` the depth
//! within it. The fan is absent: it moves no measure. The cube is the
//! flat shell `a = b = 1` and the ball the shell that reaches its center,
//! `a c = 1`; a shell that would pass its center has no layout.
//!
//! **Proved** where only the height, fan, cap, slab and fill have moved,
//! and the stretch is 1. The fan lays the first share along the sector's
//! angle and the second where the squared radius is linear in it, so the
//! area before a point is linear in both, and the sector's area is `4h`
//! whatever its angle. The cap keeps each point's chord from the pole, so
//! by the hat-box relation it keeps the area within every circle about
//! the pole: the skin still lays out `4h` per unit of its two shares, now
//! on a sphere of curvature `c`. At depth `t` the parallel surface is that
//! sphere scaled by `1 + c t`, with area `(1 + c t)²` times the skin's, and
//! the third share lays `t` where `(1 + c t)³` is linear in it, or `t`
//! itself when flat. So `(1 + c t)² dt` per unit of the third share is the
//! integral above.
//!
//! **Proved** with a roll, ring or shadow as well, wherever the stated
//! stretch is finite. Each bends or re-lays what the motions above laid
//! out, and multiplies its measure by a factor read off the placement:
//!
//! - *Bending about a line.* The roll sends the point at `x` along the
//!   first axis and height `y` above it to `γ(x) + y N(x)`: `γ` the arc of
//!   curvature `κ = π · roll` through the origin, by arc length, `T` its
//!   direction and `N` its unit normal toward its center, the third axis
//!   left alone. Since `γ′ = T` and `N′ = −κ T`, the three axes go to
//!   `(1 − κ y) T`, `N` and the third axis, still at right angles. So the
//!   roll multiplies lengths along the first axis by `1 − κ y`, no others,
//!   and volume by the same: Pappus's centroid theorem in differential
//!   form (**cited**: Pappus, *Collection* VII; P. Guldin,
//!   *Centrobaryca*, 1635–1641). Its neutral line is `y = 0`. The ring is the
//!   same bend of the third axis toward the second at curvature
//!   `w = π · ring`, about the line through the rolled segment's centroid,
//!   at height `(1 − sinc κ)/κ`: its factor is `1 − w ℓ` at lift `ℓ` above
//!   that line, read after the roll.
//! - *Re-laying the first share.* Where both the roll and the ring have
//!   moved, the first share is laid at the place `p` across where the
//!   integral of `|1 − w ℓ₀|` up to `p` is linear in it, `ℓ₀(p)` being the
//!   lift of the rolled neutral line. Places then run `1/held` times as
//!   fast in the share as on the flat sheet, with
//!   `held = |1 − w ℓ₀(p)| / total` and `total` the mean of `|1 − w ℓ₀|`
//!   across the sheet. That mean is 1 until the sheet folds, because the
//!   lift averages to nothing about the centroid's line: Pappus's theorem
//!   itself.
//! - *The shadow* lays the third share at the volume share `v = r³` of
//!   [`shadow`], whose law `s = I(r²; 3/2, b)` with `b = (d − 1)/2` gives
//!   `dv/ds = (3/2) B(3/2, b) (1 − r²)^(1 − b)`.
//!
//! [`Form::stretch`] is their product by the chain rule, taken as the
//! form's dimension allows. On three shares it is
//! `(1 − κ y)(1 − w ℓ) / held` times `dv/ds`. On two, a stretch `s` along
//! the first axis multiplies the area of a piece with unit normal `n` by
//! `√(n₁² + s²(1 − n₁²))`: the length of `(n₁, s n₂, s n₃)`, its normal's
//! image under the cofactors, which points along the new normal. The
//! roll's factor is taken so along the first axis, then the ring's along
//! the third with the new normal, over `held`. On a sheet that only the
//! roll, the height and the ring have moved, `n` is the second axis and
//! `y = 0`: the roll's factor is 1, the ring's is `|1 − w ℓ₀|`, and the
//! stretch is `total` at every share, 1 until the sheet folds. On one
//! share a stretch `s` along the first axis multiplies the length of a
//! piece with unit direction `t` by `√(1 + (s² − 1) t₁²)`, and the same
//! two steps follow, over `held`. A rolled line that is ringed keeps its
//! place and its length, and its stretch `1/held` is how unevenly the
//! relaid share runs along it. A test holds measure times stretch against
//! the differenced placement on forms whose roll and ring each take four
//! values whatever else has moved, to `1e-6` of the measure plus one, a
//! bound on the differencing and not on the identity. The identity is
//! about one frame: it does not say how a frame moves as the motions do.
//!
//! [`Route::together`] moves the fan, the cap as a share of the fan, and
//! the solid layers together. Other routes overlap their legs.
//! [`Route::lean_in_turn`] and
//! [`Route::lean_together`] read how far a route's share directions lean
//! at its worst, and where; see [`Lean`]. For many points at one share of
//! the route, call [`Form::prepare`] once, then [`Prepared::lay`] for each
//! point.
//! To retime a common rotation without changing the underlying layout,
//! see [`QuarterTurn`] for the required moment law.
//! For straight moves with a speed limit use [`leg_durations`]; for
//! the continuous sphere-to-ball fill use [`fill_amount`].
//!
//! [`shadow`] changes only the third share. At integer `d ≥ 3` it projects
//! a uniform d-ball onto three axes; the probability law extends to real
//! `d > 1`. At `d = 3` it is the ball chart, bit for bit, and at `d = 4`
//! the 4-ball of [`crate::clocks::cover_four_rests`] with one axis dropped.
//! No intermediate hollow fill (`0 < t < 1`) has this law.
//! [`Bend::Shadow`] starts at the solid ball and ends at [`Chart::Shadow`],
//! with `d = 3 + amount`. It preserves directions and probability shares,
//! not volume shares: density at relative radius `r` is proportional to
//! `(1 − r²)^((d − 3)/2)`. The sphere still reaches the ball by [`Bend::Fill`].
//! Sphere to shadow instead runs [`Bend::Project`], `d = 1 + 3 · amount`:
//! surface at zero, ordinary ball at two thirds. See [`Form::projected`].
//! Matched by mean squared radius the fill sits at
//! d = 5(1 − h)/(1 − h^(5/3)) − 2 with h = (1 − t)³, which runs from 1 at
//! the sphere to 3 at the ball.
//!
//! [`cantor`] keeps the sphere's directions but leaves gaps between
//! shells. Here 2½ is the dimension of the support, not a shadow parameter.

use core::f64::consts::{FRAC_1_SQRT_2, FRAC_2_SQRT_PI, PI};

mod bounds;
mod cloud;
mod mirrors;
mod pace;
mod quarter_turn;
mod shadows;
mod shell_cube;
pub use cloud::CloudMotion;
pub use mirrors::MirrorDisk;
pub use pace::{fill_amount, leg_durations};
pub use quarter_turn::QuarterTurn;
pub use shadows::{Ordered, shadows};
pub use shell_cube::ShellCube;

/// Ordinary placement arithmetic may round twice on WebAssembly, which
/// has no scalar fused multiply-add. Keep `mul_add` for boundary tests
/// and residuals where the low part of the product matters.
#[inline]
fn placement_sum(a: f64, b: f64, c: f64) -> f64 {
    if cfg!(target_arch = "wasm32") {
        a * b + c
    } else {
        a.mul_add(b, c)
    }
}

/// This sum feeds a domain check. On wasm only bypass fusion for endpoint
/// scales: multiplying a finite coordinate by zero or one is already exact.
#[inline]
fn scaled_boundary(scale: f64, value: f64, offset: f64) -> f64 {
    if cfg!(target_arch = "wasm32") && (scale == 0.0 || scale == 1.0) {
        scale * value + offset
    } else {
        scale.mul_add(value, offset)
    }
}

/// `a² − 1` without cancelling near `a = 1`: fused where that is cheap,
/// and on wasm as `(a − 1)(a + 1)`, whose first factor is exact there.
#[inline]
fn square_less_one(a: f64) -> f64 {
    if cfg!(target_arch = "wasm32") {
        (a - 1.0) * (a + 1.0)
    } else {
        a.mul_add(a, -1.0)
    }
}

/// A layout of shares in space: the ends of the [`Bend`]s.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Chart {
    /// The segment `[-1, 1]` of the first axis.
    Line,
    /// The circle of circumference 2 through the origin, curving toward the
    /// second axis.
    Circle,
    /// The square `[-1, 1]²` of the first and third axes.
    Square,
    /// The cylinder of circumference and height 2 on [`Chart::Circle`].
    Cylinder,
    /// The horn torus of tube circumference 2, its first share laid out by
    /// area round the tube.
    Torus,
    /// The disk of area 4 in the square's plane about the origin.
    Disk,
    /// The bowl of area 4 resting on the origin: the half of a sphere of
    /// radius `√(2/π)` below its center, open toward the second axis.
    Bowl,
    /// The sphere of area 4 standing on the origin.
    Sphere,
    /// The cube `[-1, 1]³`, its third share running from the second axis's
    /// far face to its near one.
    Cube,
    /// The solid ball inside [`Chart::Sphere`].
    Ball,
    /// The solid 4-ball projected onto three axes, inside [`Chart::Sphere`].
    Shadow,
}

/// A one-parameter family of layouts from one chart to another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bend {
    /// The line rolled into the circle.
    Roll,
    /// The line thickened into the square.
    Sheet,
    /// The circle thickened into the cylinder.
    Coil,
    /// The square rolled into the cylinder.
    Tube,
    /// The cylinder's axis bent into a circle: the horn torus at 1.
    Torus,
    /// The square opened through annular sectors into the disk.
    Fan,
    /// The disk lifted through caps of its own area to the sphere.
    Cap,
    /// The disk lifted through caps to the bowl: the first part of
    /// [`Bend::Cap`].
    Cup,
    /// The bowl closed through caps to the sphere: the rest of
    /// [`Bend::Cap`].
    Close,
    /// The square thickened into the cube.
    Slab,
    /// The sphere filled inward through shells to the solid ball.
    Fill,
    /// The solid ball reweighted radially through dimensions 3 to 4.
    Shadow,
    /// The sphere projected through dimensions `d = 1 + 3t` to the
    /// 4-ball shadow. The ordinary ball is the frame at `t = 2/3`.
    Project,
}

/// `sin x / x`, 1 at 0.
fn sinc(x: f64) -> f64 {
    if x.abs() < 1e-8 { 1.0 } else { x.sin() / x }
}

/// `(1 − sinc x) / x`: how far the centroid of an arc of length 2 and
/// curvature `x` lies from the tangent at its midpoint, `x/6` near 0.
fn bow(x: f64) -> f64 {
    if x < 1e-2 {
        x / 6.0 * (1.0 - x * x / 20.0)
    } else {
        (1.0 - sinc(x)) / x
    }
}

/// The point at arc length `s` from the midpoint of an arc of curvature
/// `kappa` tangent to the first axis at the origin, curving toward the
/// second: `(sin κs / κ, (1 − cos κs) / κ)`, written so `κ = 0` is the line.
#[cfg(test)]
fn arc(s: f64, kappa: f64) -> [f64; 2] {
    let angle = kappa * s;
    [s * sinc(angle), rise(s, angle)]
}

/// An arc and the rotation that carries an offset along its normal.
fn turned_arc(s: f64, kappa: f64) -> ([f64; 2], (f64, f64)) {
    let angle = kappa * s;
    let (sin, cos) = angle.sin_cos();
    let run = s * if angle.abs() < 1e-8 { 1.0 } else { sin / angle };
    ([run, rise(s, angle)], (sin, cos))
}

/// The second coordinate of the arc at `angle = κs`,
/// `s · sin(κs/2) · sinc(κs/2)`, from one sine.
fn rise(s: f64, angle: f64) -> f64 {
    let half = angle / 2.0;
    let sine = half.sin();
    s * sine * if half.abs() < 1e-8 { 1.0 } else { sine / half }
}

/// A monotone zero within `[low, high]` and its last Newton divisor. The
/// residual may be positively rescaled if its divisor is rescaled by the
/// same factor.
fn bracketed(
    mut p: f64,
    [mut low, mut high]: [f64; 2],
    read: impl Fn(f64) -> (f64, f64),
) -> (f64, f64) {
    loop {
        let (miss, divisor) = read(p);
        if miss == 0.0 {
            return (p, divisor);
        }
        if miss < 0.0 {
            low = p;
        } else {
            high = p;
        }
        let mut next = p - miss / divisor;
        if !(next > low && next < high) {
            next = f64::midpoint(low, high);
        }
        if !(next > low && next < high) {
            return (p, divisor);
        }
        p = next;
    }
}

/// Tube angle measured *from the seam*. For q = angle / π the area
/// deficit is q (1 − e sinc(πq)). Never subtract this area from one:
/// at the horn the angle is of order the cube root of the area.
fn seam_angle(share: f64, e: f64) -> f64 {
    let area = 2.0 * share.min(1.0 - share);
    if area == 0.0 {
        return 0.0;
    }
    let seed = area.cbrt().min(area / (1.0 - e));
    PI * bracketed(seed, [0.0, 1.0], |q| {
        let x = PI * q;
        // 1 − sinc(x), without cancellation or cubing a tiny number.
        let loss = if x < 0.125 {
            let z = x * x;
            z * (1.0 / 6.0 - z * (1.0 / 120.0 - z * (1.0 / 5040.0 - z / 362880.0)))
        } else {
            1.0 - sinc(x)
        };
        let slope = (2.0 * e).mul_add((0.5 * x).sin().powi(2), 1.0 - e);
        (e.mul_add(loss, 1.0 - e) - area / q, slope / q)
    })
    .0
}

/// A sheet rolled to curvature `bend`, its axis ringed to curvature `wind`
/// about the line at height `axis`: what every point's relay shares. The
/// ring multiplies lengths at lift `ℓ` by `1 − wind · ℓ`, so the signed area
/// before `p ≥ 0`, over the flat sheet's, is
/// `p · (1 + wind · (axis − p · bow(bend · p)))`: odd in `p` and 1 at 1.
/// It rises until a partly rolled sheet folds through the ring's center,
/// where `1 − wind · ℓ` is 0, and falls after. The area laid out counts
/// the folded side again, so it rises throughout, and `p` is placed where
/// it is the fraction `(1 + across) / 2` of the whole. Closed into the
/// torus nothing folds, and this is Kepler's equation
/// `φ + amount · sin φ = π · across`. Newton's steps are kept inside a
/// bracket that shrinks on every step, down to neighbouring floats. A
/// prepared ring starts them from its [`Seeds`].
#[derive(Clone, Copy, Debug)]
struct Ring {
    bend: f64,
    wind: f64,
    axis: f64,
    fold: f64,
    peak: f64,
    total: f64,
    seeds: Option<Seeds>,
}

/// Intervals of the relay's seed table.
const SEEDS: usize = 32;

/// The laid area and its slope at `p = i / SEEDS`. The area rises, so the
/// nodes around a goal bracket its root, and the cubic through them with
/// these slopes starts Newton within about `SEEDS⁻⁴` of it.
#[derive(Clone, Copy, Debug)]
struct Seeds {
    laid: [f64; SEEDS + 1],
    slope: [f64; SEEDS + 1],
}

impl Ring {
    /// The ring of a sheet rolled to `bend` and ringed to `wind`; `seeded`
    /// tabulates its area for many relays.
    fn new(bend: f64, wind: f64, seeded: bool) -> Self {
        let axis = bow(bend);
        let mut ring = Self {
            bend,
            wind,
            axis,
            fold: 1.0,
            peak: 1.0,
            total: 1.0,
            seeds: None,
        };
        if !(bend > 0.0 && wind > 0.0) {
            return ring;
        }
        // The fold is where the rise reaches axis + 1/wind. A closed
        // sheet never folds, though rounding could say it does.
        if bend < PI && ring.slope(1.0) < 0.0 {
            ring.fold = bend.mul_add(-(axis + 1.0 / wind), 1.0).max(-1.0).acos() / bend;
            if ring.fold < 1.0 {
                ring.peak = ring.signed(ring.fold);
                ring.total = 2.0 * ring.peak - 1.0;
            }
        }
        if seeded {
            let mut seeds = Seeds {
                laid: [0.0; SEEDS + 1],
                slope: [0.0; SEEDS + 1],
            };
            for (i, (laid, slope)) in seeds.laid.iter_mut().zip(&mut seeds.slope).enumerate() {
                let p = i as f64 / SEEDS as f64;
                *laid = ring.laid(p);
                *slope = ring.slope(p).abs();
            }
            ring.seeds = Some(seeds);
        }
        ring
    }

    fn signed(&self, p: f64) -> f64 {
        p * placement_sum(self.wind, self.axis - p * bow(self.bend * p), 1.0)
    }

    fn slope(&self, p: f64) -> f64 {
        placement_sum(self.wind, self.axis - rise(p, self.bend * p), 1.0)
    }

    /// The area laid out before `p`, the folded side counted again.
    fn laid(&self, p: f64) -> f64 {
        let signed = self.signed(p);
        if p <= self.fold {
            signed
        } else {
            2.0 * self.peak - signed
        }
    }

    /// Where Newton starts toward the area `goal`, and the bracket it
    /// keeps: the seed table's interval and cubic inverse, or `p` in all
    /// of `[0, 1]` without one.
    fn start(&self, goal: f64, p: f64) -> (f64, [f64; 2]) {
        let Some(Seeds { laid, slope }) = &self.seeds else {
            return (p, [0.0, 1.0]);
        };
        let (mut low, mut high) = (0, SEEDS);
        while high - low > 1 {
            let middle = usize::midpoint(low, high);
            if laid[middle] <= goal {
                low = middle;
            } else {
                high = middle;
            }
        }
        let width = 1.0 / SEEDS as f64;
        let ends = [low as f64 * width, high as f64 * width];
        let span = laid[high] - laid[low];
        if span <= 0.0 {
            return (ends[0], ends);
        }
        // The cubic Hermite area on the interval at `t ∈ [0, 1]`, inverted
        // by two Newton steps from the chord.
        let (left, right) = (width * slope[low], width * slope[high]);
        let mut t = (goal - laid[low]) / span;
        for _ in 0..2 {
            let u = 1.0 - t;
            let value = laid[low] + t * t * (3.0 - 2.0 * t) * span + t * u * (u * left - t * right);
            let slope = 6.0 * t * u * span + u * (u - 2.0 * t) * left + t * (t - 2.0 * u) * right;
            if slope > 0.0 {
                t = (t - (value - goal) / slope).clamp(0.0, 1.0);
            }
        }
        (ends[0] + t * width, ends)
    }

    fn relay(&self, across: f64) -> (f64, f64) {
        let goal = across.abs() * self.total;
        let (seed, ends) = self.start(goal, across.abs());
        let (p, slope) = bracketed(seed, ends, |p| (self.laid(p) - goal, self.slope(p).abs()));
        (p.copysign(across), slope / self.total)
    }
}

/// The radius of the disk of area 4, `2/√π`; its sphere has half of it.
const DISK: f64 = FRAC_2_SQRT_PI;

/// How far the cap has gone when it is half its sphere: [`Chart::Bowl`].
const BOWL: f64 = FRAC_1_SQRT_2;

/// The cap between `from` and `to` at `amount` of the way. An amount off
/// `[0, 1]` is kept as it is, so the layout refuses it as it would the
/// whole cap's.
const fn part(amount: f64, from: f64, to: f64) -> f64 {
    if amount < 0.0 || amount > 1.0 {
        amount
    } else {
        from + amount * (to - from)
    }
}

impl Bend {
    /// Every bend, lower charts first.
    pub const ALL: [Self; 13] = [
        Self::Roll,
        Self::Sheet,
        Self::Coil,
        Self::Tube,
        Self::Torus,
        Self::Fan,
        Self::Cap,
        Self::Cup,
        Self::Close,
        Self::Slab,
        Self::Fill,
        Self::Shadow,
        Self::Project,
    ];

    /// The dimension of this radial projection frame. Other bends, including
    /// the hollow shells of [`Self::Fill`], have no projection dimension.
    #[must_use]
    pub const fn projection_dimension(self, amount: f64) -> Option<f64> {
        if !(amount >= 0.0 && amount <= 1.0) {
            return None;
        }
        match self {
            Self::Project => Some(1.0 + 3.0 * amount),
            Self::Shadow => Some(3.0 + amount),
            _ => None,
        }
    }

    /// The charts at `amount` 0 and 1.
    #[must_use]
    pub const fn ends(self) -> [Chart; 2] {
        match self {
            Self::Roll => [Chart::Line, Chart::Circle],
            Self::Sheet => [Chart::Line, Chart::Square],
            Self::Coil => [Chart::Circle, Chart::Cylinder],
            Self::Tube => [Chart::Square, Chart::Cylinder],
            Self::Torus => [Chart::Cylinder, Chart::Torus],
            Self::Fan => [Chart::Square, Chart::Disk],
            Self::Cap => [Chart::Disk, Chart::Sphere],
            Self::Cup => [Chart::Disk, Chart::Bowl],
            Self::Close => [Chart::Bowl, Chart::Sphere],
            Self::Slab => [Chart::Square, Chart::Cube],
            Self::Fill => [Chart::Sphere, Chart::Ball],
            Self::Shadow => [Chart::Ball, Chart::Shadow],
            Self::Project => [Chart::Sphere, Chart::Shadow],
        }
    }

    /// The larger share count of the two endpoints, even at the lower one.
    /// For example, [`Self::Fill`] needs three shares at the sphere, while
    /// [`Chart::Sphere`] at rest needs only two.
    #[must_use]
    pub const fn reads(self) -> usize {
        let [from, to] = self.ends();
        let a = from.reads();
        let b = to.reads();
        if a > b { a } else { b }
    }

    /// Where the point with `shares` sits at `amount`; each on `[0, 1]`.
    /// The first share runs across the line and square, round the circle,
    /// disk and sphere, and by area round the torus's tube; the second up
    /// the square and cylinder, round the torus's hole, and as area from
    /// the disk's center and the sphere's foot; the third through the cube
    /// from the side the charts curl toward and as volume from the ball's
    /// center. Shares past [`Bend::reads`] are not read; fewer are refused.
    #[must_use]
    pub fn place(self, shares: &[f64], amount: f64) -> Option<[f64; 3]> {
        Some(self.lay(shares, amount)?.0)
    }

    fn lay(self, shares: &[f64], amount: f64) -> Option<([f64; 3], f64)> {
        let read = shares.get(..self.reads())?;
        if !read.iter().all(|share| (0.0..=1.0).contains(share)) {
            return None;
        }
        Form::of(self.ends()[0]).bent(self, amount).lay(read)
    }

    /// Relative length, area or volume factor. It is 1 for bends holding
    /// length or area. Thickenings and [`Bend::Fill`] report the fraction of
    /// the final measure occupied: `amount` and `1 − (1 − amount)³`,
    /// respectively. [`Bend::Shadow`] and [`Bend::Project`] report local
    /// volume per probability share relative to the ordinary ball, except
    /// that the initial sphere of [`Bend::Project`] has area factor 1.
    /// In contrast, [`Form::measure`] already includes any thickness or fill.
    #[must_use]
    pub fn stretch(self, shares: &[f64], amount: f64) -> Option<f64> {
        let (_, local) = self.lay(shares, amount)?;
        Some(match self {
            Self::Roll
            | Self::Tube
            | Self::Torus
            | Self::Fan
            | Self::Cap
            | Self::Cup
            | Self::Close => 1.0,
            Self::Sheet | Self::Coil | Self::Slab => amount,
            Self::Fill => amount * placement_sum(amount - 3.0, amount, 3.0),
            Self::Shadow | Self::Project => local,
        })
    }
}

/// How far each motion of the bends has gone, each on `[0, 1]`: the roll of
/// [`Bend::Roll`] and [`Bend::Tube`], the ring of [`Bend::Torus`], the
/// height of [`Bend::Sheet`] and [`Bend::Coil`], the cap of [`Bend::Cap`],
/// [`Bend::Cup`] and [`Bend::Close`], and the fan, slab, fill and shadow of
/// the bends so named. A [`Chart`] is a form with every motion at 0 or 1, but
/// for the bowl, whose cap rests at `1/√2`; a bend is one motion moving
/// between two charts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Form {
    roll: f64,
    ring: f64,
    height: f64,
    fan: f64,
    cap: f64,
    slab: f64,
    fill: f64,
    shadow: f64,
}

impl Form {
    /// The form of a chart.
    #[must_use]
    pub const fn of(chart: Chart) -> Self {
        let [roll, ring, height, fan, cap, slab, fill] = match chart {
            Chart::Line => [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            Chart::Circle => [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            Chart::Square => [0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
            Chart::Cylinder => [1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
            Chart::Torus => [1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0],
            Chart::Disk => [0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0],
            Chart::Bowl => [0.0, 0.0, 1.0, 1.0, BOWL, 0.0, 0.0],
            Chart::Sphere => [0.0, 0.0, 1.0, 1.0, 1.0, 0.0, 0.0],
            Chart::Cube => [0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0],
            Chart::Ball | Chart::Shadow => [0.0, 0.0, 1.0, 1.0, 1.0, 0.0, 1.0],
        };
        Self {
            roll,
            ring,
            height,
            fan,
            cap,
            slab,
            fill,
            shadow: if matches!(chart, Chart::Shadow) {
                1.0
            } else {
                0.0
            },
        }
    }

    /// Radial projection at real dimension `d` in `[1, 4]`. The named
    /// endpoints are the sphere, ordinary ball (3) and 4-ball shadow.
    /// Equivalent to the sphere-to-shadow [`Bend::Project`] at `(d-1)/3`
    /// up to rounding of the dimension.
    #[must_use]
    pub fn projected(d: f64) -> Option<Self> {
        (1.0..=4.0)
            .contains(&d)
            .then(|| Self::of(Chart::Sphere).project(d))
    }

    const fn project(mut self, d: f64) -> Self {
        if d == 1.0 {
            self.fill = 0.0;
            self.shadow = 0.0;
        } else {
            self.fill = 1.0;
            self.shadow = d - 3.0;
        }
        self
    }

    /// This form with the motion `bend` moves at `amount`.
    #[must_use]
    pub const fn bent(mut self, bend: Bend, amount: f64) -> Self {
        match bend {
            Bend::Roll | Bend::Tube => self.roll = amount,
            Bend::Sheet | Bend::Coil => self.height = amount,
            Bend::Torus => self.ring = amount,
            Bend::Fan => self.fan = amount,
            Bend::Cap => self.cap = amount,
            Bend::Cup => self.cap = part(amount, 0.0, BOWL),
            Bend::Close => self.cap = part(amount, BOWL, 1.0),
            Bend::Slab => self.slab = amount,
            Bend::Fill => self.fill = amount,
            Bend::Shadow => self.shadow = if amount < 0.0 { f64::NAN } else { amount },
            Bend::Project => match bend.projection_dimension(amount) {
                Some(d) => return self.project(d),
                None => self.fill = amount, // refused by geometry
            },
        }
        self
    }

    /// How many shares this form lays out: three with a slab or fill, two
    /// with a height, else one.
    #[must_use]
    pub fn reads(&self) -> usize {
        if self.slab > 0.0 || self.fill > 0.0 {
            3
        } else if self.height > 0.0 {
            2
        } else {
            1
        }
    }

    /// Where the point with `shares` sits.
    #[must_use]
    pub fn place(&self, shares: &[f64]) -> Option<[f64; 3]> {
        Some(self.lay(shares)?.0)
    }

    /// Local measure factor at `shares`, relative to [`Form::measure`].
    /// At regular points, multiply that reference by the absolute factor
    /// to get length, area or volume per unit of share domain. A factor of
    /// 1 does not imply the directions scale alike; see [`Form::pinch`].
    /// The shadow contributes its volume share derivative, which above
    /// dimension 3 is unbounded toward the rim and infinite at third share 1.
    /// A flat sheet laid out by its across-ring share holds area until it
    /// folds. Then the magnitude is the ratio of its full area to the
    /// flat sheet's area, and the sign is negative on the folded side.
    /// At the horn seam a slab reports the signed limit
    /// along its layer; its neutral layer still has factor 1. On one share
    /// it is the factor on length along the line and never negative: where
    /// the ring re-lays a rolled line's share it is how fast places run in
    /// that share, over the flat line's. The [module](self) derives each
    /// factor.
    #[must_use]
    pub fn stretch(&self, shares: &[f64]) -> Option<f64> {
        Some(self.lay(shares)?.1)
    }

    /// Length, area or volume per unit of supported share domain before
    /// [`Form::stretch`]. This does not certify that all shares can be
    /// placed. See [`Prepared::measure`].
    #[must_use]
    pub fn measure(&self) -> Option<f64> {
        self.geometry(false)?.measure()
    }

    /// How narrowly this form squeezes the point with `shares`, as in
    /// [`Prepared::pinch`]; prepare the form for many points.
    #[must_use]
    pub fn pinch(&self, shares: &[f64]) -> Option<f64> {
        self.geometry(false)?.pinch(shares)
    }

    /// How squarely this form's share directions cross at the point with
    /// `shares`, as in [`Prepared::crossing`]; prepare the form for many
    /// points.
    #[must_use]
    pub fn crossing(&self, shares: &[f64]) -> Option<f64> {
        self.geometry(false)?.crossing(shares)
    }

    /// How far this form lets the point with `shares` move at `count`
    /// points, as in [`Prepared::reach`]; prepare the form for many points.
    #[must_use]
    pub fn reach(&self, shares: &[f64], count: u64) -> Option<f64> {
        self.geometry(false)?.reach(shares, count)
    }

    /// Principal stretches at `shares`, as in [`Prepared::singular_values`].
    #[must_use]
    pub fn singular_values(&self, shares: &[f64]) -> Option<[f64; 3]> {
        self.geometry(false)?.singular_values(shares)
    }

    /// [`Form::place`] and [`Form::stretch`] together. `None` for a motion
    /// or read share off `[0, 1]`, fewer shares than [`Form::reads`], a
    /// cap wider than its sphere, or a shell deeper than its center.
    #[must_use]
    pub fn lay(&self, shares: &[f64]) -> Option<([f64; 3], f64)> {
        self.geometry(false)?.lay(shares)
    }

    /// Fix this form's geometry for repeated calls to [`Prepared::lay`],
    /// with a table that starts each ring relay near its root. Refuses
    /// motions outside `[0, 1]` and a shell deeper than its center. A cap
    /// wider than its sphere at a particular point is refused at placement.
    #[must_use]
    pub fn prepare(&self) -> Option<Prepared> {
        self.geometry(true)
    }

    /// The geometry [`Form::lay`] derives on every call when `seeded` is
    /// false, so [`Prepared::lay`] then returns the same bits; the geometry
    /// of [`Form::prepare`] when it is true.
    pub(crate) fn geometry(&self, seeded: bool) -> Option<Prepared> {
        let motions = [
            self.roll,
            self.ring,
            self.height,
            self.fan,
            self.cap,
            self.slab,
            self.fill,
        ];
        if !motions.iter().all(|x| (0.0..=1.0).contains(x)) || !(-2.0..=1.0).contains(&self.shadow)
        {
            return None;
        }
        let k = PI * self.fan;
        let inner = 1.0 - self.fan;
        // With outer and inner radii ρ and σ carried times k, the flat
        // sector's centroid lies (4(2ρ + σ)/(ρ + σ) − 2(ρ² + ρσ + σ²)·bow(k))
        // / (3(ρ + σ)) beyond the inner edge's midpoint. Both charts have
        // it at the origin, so they are left as they are.
        let centroid = if self.fan > 0.0 && self.fan < 1.0 {
            let outer = (4.0 * k + inner * inner).sqrt();
            let sum = outer + inner;
            let square = placement_sum(outer, outer + inner, inner * inner);
            (4.0 * (2.0 * outer + inner) / sum - 2.0 * square * bow(k)) / (3.0 * sum) - inner
        } else {
            0.0
        };
        let dome = self.cap * self.cap;
        // Keep normal-size placements bit-identical. Squaring a tiny cap
        // before dividing can lose the ratio altogether, even when cap=fan.
        let reach = if self.cap == 0.0 {
            0.0
        } else if dome < f64::MIN_POSITIVE {
            (self.cap / self.fan).powi(2) / (4.0 * PI)
        } else {
            dome / (4.0 * PI * self.fan * self.fan)
        };
        let rim = inner * inner * reach;
        let curve = 2.0 * self.cap / DISK;
        let inward = scaled_boundary(self.slab, curve, self.cap * self.fill);
        if inward > 1.0 {
            return None;
        }
        Some(Prepared {
            form: *self,
            reads: self.reads(),
            ring: Ring::new(PI * self.roll, PI * self.ring, seeded),
            k,
            inner,
            centroid,
            dome,
            reach,
            rim,
            edge: (1.0 - rim).sqrt(),
            curve,
            inward,
            outward: curve * self.slab,
            shadow: (3.0 + self.shadow != 3.0 && self.reads() == 3).then(|| {
                let law = ShadowLaw::new(3.0 + self.shadow);
                (law, 1.5 * law.norm.exp() / law.scale.powi(3))
            }),
        })
    }
}

// Keep the public types, intra-doc links and private fields in bend's namespace.
::core::include!("bend/prepared.rs");
::core::include!("bend/route.rs");
::core::include!("bend/radial.rs");

#[cfg(test)]
mod tests;

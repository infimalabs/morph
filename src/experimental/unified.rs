//! Hold a pump law by its two signed coefficients and read its rest through
//! one folded state.
//!
//! Unstable: this module exists only under the `experimental` Cargo feature.
//! Its names and contracts may change or disappear.
//!
//! A [`UnifiedLaw`] with coefficients `a` and `b` is
//! `L(x) = x³ + a x² + b x − 1`. With `a = 0` it is the forward family
//! `x³ − Q x − 1` of [`super::pump`] at drive `Q = −b`; with `b = 0` it is the
//! reciprocal family `x³ + Q x² − 1` at drive `Q = a`. The
//! [`UnifiedLaw::reversed`] law `L̃` has the coefficients `(−b, −a)`:
//! `x³ L(1/x) = −L̃(x)`, so each root `r` of one law is a root `1/r` of the
//! other.
//!
//! In `y = x + 1/x` the product `L L̃` folds into the monic [`UnifiedLaw::trace`]
//! cubic
//!
//! `T(y) = y³ + (a − b) y² − (ab + a − b + 3) y − ((a + 1)² + (b − 1)²)`,
//!
//! whose roots are `r + 1/r` over the roots `r` of `L`. A law and its reversed
//! law share it, and it satisfies `T(2) = −(a + b)²`, `T(−2) = −(a − b − 2)²`
//! and `T′(2) = (a + 3)(3 − b)`. For `a > −3` and `b < 3`,
//! `T″(y) = 6y + 2(a − b)` is positive on `[2, ∞)`, so `T` is increasing and
//! convex there and has exactly one root `y* ≥ 2`. The Newton
//! [`UnifiedLaw::tick`] from `2` first lands at
//! `2 + (a + b)²/((a + 3)(3 − b))`, at or above `y*`, and then decreases to it.
//! [`UnifiedLaw::rest`] runs that entry and refuses outside the quadrant.
//!
//! State to keep: both coefficients. The fold forgets which of `x` and `1/x`
//! is the law's rest; [`UnifiedLaw::rest`] reads it back from the sign of
//! `L(1) = a + b`. On the balance line `a + b = 0` the law has the factor
//! `x − 1` and the rest is exactly unity. Ticking `T` is a new pump on `y`; it
//! is not a conjugate of either family's tick on `x`, because inversion does
//! not conjugate Newton's method. The math sheet is
//! `docs/math/pump/unified.md`.
//!
//! The [`UnifiedLaw::hessian`] `H(x) = (a² − 3b) x² + (9 + ab) x + (b² + 3a)`
//! is the radicand of Laguerre's method: `4L′² − 6L L″ = 4H`. Reversing the
//! law reverses its coefficients, it equals `L′(r)²` at every rest `r`, and
//! its two roots are the points fixed by the 120° Möbius turn that permutes
//! the three rests. [`UnifiedLaw::laguerre`] ticks `x − 3L/(L′ + 2√H)`. On
//! positive states it is its own mirror, `reversed().laguerre(1/x)` is
//! `1/laguerre(x)` over the reals, which Newton's tick is not. On the cyclic
//! line `a − b = 3` the turn is `x ↦ −1/(1 + x)` for every law, and
//! [`UnifiedLaw::cyclic_rests`] reads all three rests in closed form.
//! [`UnifiedLaw::turned`] applies the turn to a complex state, and [`sphere`]
//! reads a state on the sphere whose equator is the real states. For whole
//! coefficients, [`ExactTurn`] keeps the radical symbolic. A positive square
//! discriminant gives an integer matrix and, off the cyclic line, a unique
//! stretch and shift back to a line law.
//!
//! ```
//! use morph::experimental::unified::UnifiedLaw;
//!
//! // Plastic and its reciprocal share one folded rest ρ + 1/ρ.
//! let forward = UnifiedLaw::forward(1.0).unwrap().rest().unwrap();
//! let reciprocal = UnifiedLaw::reciprocal(1.0).unwrap().rest().unwrap();
//! assert_eq!(forward.trace, reciprocal.trace);
//! assert!((forward.root - 1.324_717_957_244_746).abs() < 1e-14);
//! assert!((reciprocal.root * forward.root - 1.0).abs() < 1e-14);
//!
//! // Coefficients that cancel at unity balance there: L(1) = a + b.
//! assert_eq!(UnifiedLaw::new(0.5, -0.5).unwrap().rest().unwrap().root, 1.0);
//! ```

pub mod covers;

/// The law `x³ + a x² + b x − 1`, held by its coefficients `a` and `b`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnifiedLaw {
    a: f64,
    b: f64,
}

/// The rest of a [`UnifiedLaw`] read through its trace cubic.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rest {
    /// The root `y* ≥ 2` of the trace cubic.
    pub trace: f64,
    /// The unfolded pair `[x, 1/x]` with `x ≥ 1`.
    pub pair: [f64; 2],
    /// The law's own positive root: `x` when `a + b < 0`, `1/x` when
    /// `a + b > 0`, and exactly 1 when `a + b = 0`.
    pub root: f64,
}

impl UnifiedLaw {
    /// The law `x³ + a x² + b x − 1`, or `None` for a non-finite coefficient.
    pub fn new(a: f64, b: f64) -> Option<Self> {
        (a.is_finite() && b.is_finite()).then_some(Self { a, b })
    }

    /// The forward family at drive `Q`, `x³ − Q x − 1`: the coefficients
    /// `(0, −Q)`.
    pub fn forward(drive: f64) -> Option<Self> {
        Self::new(0.0, -drive)
    }

    /// The reciprocal family at drive `Q`, `x³ + Q x² − 1`: the coefficients
    /// `(Q, 0)`.
    pub fn reciprocal(drive: f64) -> Option<Self> {
        Self::new(drive, 0.0)
    }

    /// The coefficients `[a, b]`.
    pub fn coefficients(&self) -> [f64; 2] {
        [self.a, self.b]
    }

    /// The reversed law, whose roots are the reciprocals of these: the
    /// coefficients `(−b, −a)`.
    pub fn reversed(self) -> Self {
        Self {
            a: -self.b,
            b: -self.a,
        }
    }

    /// The law's value `L(x)`.
    pub fn at(&self, x: f64) -> f64 {
        ((x + self.a) * x + self.b) * x - 1.0
    }

    /// Reciprocal and forward drives. Reversal swaps them, so the
    /// fold is symmetric and only `L(1) = p − q` changes sign.
    fn drives(&self) -> [f64; 2] {
        [self.a, -self.b]
    }

    /// The lower coefficients `[t₂, t₁, t₀]` of the monic trace cubic
    /// `T(y) = y³ + t₂ y² + t₁ y + t₀`. Each is evaluated so that a law and
    /// its [`reversed`](Self::reversed) law share the trace bit for bit.
    pub fn trace(&self) -> [f64; 3] {
        let [p, q] = self.drives();
        let sum = p + q;
        [
            sum,
            p * q - sum - 3.0,
            -((p + 1.0) * (p + 1.0) + (q + 1.0) * (q + 1.0)),
        ]
    }

    /// One Newton step on the trace cubic, or `None` when its derivative is
    /// zero or the result is not finite.
    pub fn tick(&self, y: f64) -> Option<f64> {
        let [t2, t1, t0] = self.trace();
        let value = ((y + t2) * y + t1) * y + t0;
        let slope = (3.0 * y + 2.0 * t2) * y + t1;
        if slope == 0.0 {
            return None;
        }
        Some(y - value / slope).filter(|next| next.is_finite())
    }

    /// The rest by the safe entry from unity, or `None` unless `a > −3` and
    /// `b < 3` or when a tick leaves the finite range.
    ///
    /// The first landing is the exact `2 + (a + b)²/((a + 3)(3 − b))`; later
    /// ticks are taken while they decrease, so rounding near `y*` stops the
    /// descent rather than reversing it.
    pub fn rest(&self) -> Option<Rest> {
        let [p, q] = self.drives();
        if !(p > -3.0 && q > -3.0) {
            return None;
        }
        // L(1): its sign says which side of unity holds the rest.
        let lean = p - q;
        if lean == 0.0 {
            return Some(Rest {
                trace: 2.0,
                pair: [1.0; 2],
                root: 1.0,
            });
        }
        let mut y = 2.0 + lean * lean / ((p + 3.0) * (q + 3.0));
        if !y.is_finite() {
            return None;
        }
        loop {
            let next = self.tick(y)?;
            if next >= y {
                break;
            }
            y = next;
        }
        let trace = y.max(2.0);
        let pair = unfold(trace)?;
        let root = if lean < 0.0 { pair[0] } else { pair[1] };
        Some(Rest { trace, pair, root })
    }

    /// Approximate the law's own positive root. In exact arithmetic it is
    /// the one root above unity when `a + b < 0`, the one in `(0, 1)` when
    /// `a + b > 0`, and exactly 1 when `a + b = 0`.
    ///
    /// `L(0) = −1` and `L(1) = a + b`, and the three roots multiply to 1, so
    /// that side of unity holds an odd number of roots and not three: one.
    /// Where [`rest`](Self::rest) reads, keep its `root` bit for bit: the
    /// folded trace can round to 2 and give 1 even off the balance line.
    /// Otherwise bisect on the selected side of unity. The rounded upper
    /// bound can coincide with the rounded root, including at `f64::MAX`.
    pub fn own_root(&self) -> f64 {
        let (a, b) = (self.a, self.b);
        let lean = a + b;
        if lean == 0.0 {
            return 1.0;
        }
        if let Some(rest) = self.rest() {
            return rest.root;
        }
        let (mut lo, mut hi) = if lean < 0.0 {
            // Cauchy's bound is 1 + max(1, |a|, |b|). Rounding the
            // more generous 2 + max(|a|, |b|) cannot round below the
            // rounded root. If L is still negative there, no larger
            // float (or doubled bound) is needed.
            let bound = 2.0 + a.abs().max(b.abs());
            if self.at(bound) <= 0.0 {
                return bound;
            }
            (1.0, bound)
        } else {
            (0.0, 1.0)
        };
        loop {
            let mid = lo + (hi - lo) / 2.0;
            if mid <= lo || mid >= hi {
                break;
            }
            if self.at(mid) < 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        if -self.at(lo) < self.at(hi) { lo } else { hi }
    }

    /// The Hessian coefficients `[h₂, h₁, h₀]`, `H(x) = h₂ x² + h₁ x + h₀`
    /// with `h₂ = a² − 3b`, `h₁ = 9 + ab`, `h₀ = b² + 3a`, so that
    /// `4L′(x)² − 6L(x)L″(x) = 4H(x)`. The [`reversed`](Self::reversed) law
    /// has the same coefficients in reverse order, bit for bit.
    ///
    /// At every rest `H(r) = L′(r)²`. The discriminant `h₁² − 4h₂h₀` is `−3`
    /// times the law's, so `H` has two real roots when the law has one real
    /// rest and a conjugate pair when it has three. At unity
    /// `H(1) = P² − PQ + Q²` with `P = a + 3`, `Q = 3 − b`, positive except at
    /// the cusp `a = −3`, `b = 3`.
    pub fn hessian(&self) -> [f64; 3] {
        let (a, b) = (self.a, self.b);
        [a * a - 3.0 * b, 9.0 + a * b, b * b + 3.0 * a]
    }

    /// The 120° Möbius turn `x ↦ (αx + β)/(γx + δ)` that cycles the three
    /// rests, as `[[α, β], [γ, δ]]` with each entry an `[re, im]` pair, or
    /// `None` when the discriminant evaluates to zero (a repeated rest) or an
    /// entry is not finite.
    ///
    /// From the [`hessian`](Self::hessian) `H = h₂ x² + h₁ x + h₀` and the
    /// discriminant `Δ = (4h₂h₀ − h₁²)/3`, the
    /// turn is `[[√Δ − h₁, −2h₀], [2h₂, √Δ + h₁]]`, with `√Δ` the positive root when
    /// `Δ > 0` and `i√(−Δ)` when `Δ < 0`. Its fixed points solve `2H(x) = 0`,
    /// so they are the Hessian roots, which are never rests. Its trace `2√Δ`
    /// and determinant `4Δ` give trace² = det, so its cube is the scalar
    /// `−(2√Δ)³` and it has order 3, and
    /// `(γx + δ)³ L((αx + β)/(γx + δ)) = −(2√Δ)³ L(x)`. The entries lie in the
    /// coefficients' field with `√Δ` adjoined; they are real exactly when the law
    /// has three real rests.
    ///
    /// Starting from any rest `r`, the Vandermonde volume
    /// `(r − r′)(r′ − r″)(r″ − r)` of `r, r′ = turn(r), r″ = turn(r′)` is
    /// `−√Δ`. Taking the other sign of `√Δ` gives the inverse turn. Forward
    /// plastic turns `ρ` into the upper half plane, with entries in `Q(√−23)`.
    /// On `a − b = 3` it is a multiple of [`cyclic_rests`](Self::cyclic_rests)'s
    /// `−1/(1 + x)`. This uses binary64, not an exact sign near a repeated
    /// rest. For integer coefficients see [`crate::cubic::discriminant`].
    pub fn turn(&self) -> Option<[[[f64; 2]; 2]; 2]> {
        let discriminant = crate::cubic::real_discriminant([-1., self.b, self.a]);
        let [h2, h1, h0] = self.hessian();
        if discriminant == 0.0 || !discriminant.is_finite() {
            return None;
        }
        let size = discriminant.abs().sqrt();
        let root = if discriminant > 0.0 {
            [size, 0.0]
        } else {
            [0.0, size]
        };
        let turn = [
            [[root[0] - h1, root[1]], [-2.0 * h0, 0.0]],
            [[2.0 * h2, 0.0], [root[0] + h1, root[1]]],
        ];
        turn.iter()
            .flatten()
            .flatten()
            .all(|x| x.is_finite())
            .then_some(turn)
    }

    /// The [`turn`](Self::turn) applied to a complex state `z = [re, im]`,
    /// `(αz + β)/(γz + δ)`, or `None` when the turn is refused, `z` is its
    /// pole `γz + δ = 0`, or the result is not finite.
    ///
    /// The turn's cube is a scalar, so three applications return any state to
    /// itself up to rounding; from a rest the orbit is the three rests. A law
    /// with three real rests has real entries and carries real states to real
    /// states.
    ///
    /// ```
    /// use morph::experimental::unified::UnifiedLaw;
    ///
    /// // Forward plastic carries ρ to its upper complex rest (−ρ + i√(3ρ² − 4))/2.
    /// let law = UnifiedLaw::forward(1.0).unwrap();
    /// let rho = law.rest().unwrap().root;
    /// let [re, im] = law.turned([rho, 0.0]).unwrap();
    /// assert!((re + rho / 2.0).abs() < 1e-14);
    /// assert!((im - (3.0 * rho * rho - 4.0).sqrt() / 2.0).abs() < 1e-14);
    /// ```
    pub fn turned(&self, z: [f64; 2]) -> Option<[f64; 2]> {
        if !z.iter().all(|x| x.is_finite()) {
            return None;
        }
        let matrix = self.turn()?;
        let [[alpha, beta], [gamma, delta]] = matrix;
        // Evaluate at homogeneous coordinates [w*z : w]. Leave ordinary
        // states untouched; reserve headroom for both complex products, the
        // shift, and the two sums in Smith's division.
        let largest = matrix
            .iter()
            .flatten()
            .flatten()
            .fold(1.0_f64, |m, x| m.max(x.abs()));
        let limit = (f64::MAX / 8.0) / largest;
        let size = z[0].abs().max(z[1].abs());
        let w = if size > limit { limit / size } else { 1.0 };
        let z = z.map(|x| x * w);
        let through = |scale: [f64; 2], shift: [f64; 2]| {
            [
                scale[0] * z[0] - scale[1] * z[1] + shift[0] * w,
                scale[0] * z[1] + scale[1] * z[0] + shift[1] * w,
            ]
        };
        let (top, bottom) = (through(alpha, beta), through(gamma, delta));
        if bottom == [0.0, 0.0] {
            return None;
        }
        // Smith's division: divide by the larger part of the bottom first, so
        // no squared magnitude overflows or underflows on the way.
        let image = if bottom[0].abs() >= bottom[1].abs() {
            let ratio = bottom[1] / bottom[0];
            let scale = bottom[0] + bottom[1] * ratio;
            [
                (top[0] + top[1] * ratio) / scale,
                (top[1] - top[0] * ratio) / scale,
            ]
        } else {
            let ratio = bottom[0] / bottom[1];
            let scale = bottom[0] * ratio + bottom[1];
            [
                (top[0] * ratio + top[1]) / scale,
                (top[1] * ratio - top[0]) / scale,
            ]
        };
        image.iter().all(|x| x.is_finite()).then_some(image)
    }

    /// One Laguerre tick `x − 3L(x)/(L′(x) + 2√H(x))` on a positive state, or
    /// `None` unless `x` is positive and finite, `H(x) ≥ 0`, the denominator is
    /// nonzero and the result is finite.
    ///
    /// Where both sides are defined, the real plus branch satisfies
    /// `reversed().laguerre(1/x) = 1/laguerre(x)`; independent binary64 rounding
    /// does not preserve this bitwise. From unity it converges to a positive
    /// rest for three distinct real roots in exact arithmetic. A positive
    /// radicand alone does not suffice: at `(a, b) = (−4, 3)` the denominator
    /// is zero, and the reversed law lands at zero, outside the next tick's
    /// domain.
    pub fn laguerre(&self, x: f64) -> Option<f64> {
        if !(x > 0.0 && x.is_finite()) {
            return None;
        }
        let (a, b) = (self.a, self.b);
        let [h2, h1, h0] = self.hessian();
        let radicand = (h2 * x + h1) * x + h0;
        if radicand.is_nan() || radicand < 0.0 {
            return None;
        }
        let denominator = (3.0 * x + 2.0 * a) * x + b + 2.0 * radicand.sqrt();
        if denominator == 0.0 {
            return None;
        }
        Some(x - 3.0 * self.at(x) / denominator).filter(|next| next.is_finite())
    }

    /// The three rests `[x, σ(x), σ²(x)]` with `σ(x) = −1/(1 + x)`, for a law
    /// on the cyclic line `a − b = 3`, or `None` unless the coefficients differ
    /// by 3 in binary64. Here `x > 0`, `σ(x) ∈ (−1, 0)` and `σ²(x) < −1`.
    ///
    /// With `cot θ = (a + b)/(3√3)` and `θ ∈ (0, π)` the rests are
    /// `sin(θ/3)/sin((π − θ)/3)`, `−sin((π − θ)/3)/sin((π + θ)/3)` and
    /// `−sin((2π − θ)/3)/sin(θ/3)`. Every law on the line is defined: no
    /// Newton entry, quadrant or square root of a varying quantity. Reversing
    /// the law sends `θ` to `π − θ`. The readout uses the represented value
    /// at unity, `a + b`.
    pub fn cyclic_rests(&self) -> Option<[f64; 3]> {
        use core::f64::consts::PI;
        let (a, b) = (self.a, self.b);
        if a - b != 3.0 {
            return None;
        }
        let side = 3.0 * 3.0_f64.sqrt();
        let lean = a + b;
        let (theta, mirror) = (side.atan2(lean), side.atan2(-lean));
        let third = |angle: f64| (angle / 3.0).sin();
        Some([
            third(theta) / third(mirror),
            -third(mirror) / third(PI + theta),
            -third(PI + mirror) / third(theta),
        ])
    }
}

/// The pair `[x, 1/x]` with `x ≥ 1` and `x + 1/x = y`, or `None` unless `y` is
/// a finite value of at least 2 whose larger branch is finite.
///
/// Both branches are computed without cancellation: `x = (y + s)/2` and
/// `1/x = 2/(y + s)` with `s = √((y − 2)(y + 2))`. Near `y = 2` the readout
/// still inherits the square-root branch point: an error `δ` in `y` moves `x`
/// by about `δ/(2√(y − 2))`.
pub fn unfold(y: f64) -> Option<[f64; 2]> {
    if y.is_nan() || y < 2.0 {
        return None;
    }
    let sum = y + ((y - 2.0) * (y + 2.0)).sqrt();
    sum.is_finite().then(|| [sum / 2.0, 2.0 / sum])
}

/// A complex state `z = [re, im]` on the sphere of states whose equator is the
/// real line: `[angle, latitude]`, the angle along the equator in half turns
/// and the signed latitude as a share of the way to a pole.
///
/// This is the Riemann sphere turned so that the real states, with infinity at
/// angle ±1, form the equator and `±i` are the poles. The angle is
/// `atan2(2 re, 1 − |z|²)/π`, so a real `x` reads `[2 atan(x)/π, 0]`; the
/// latitude is `asin(2 im/(1 + |z|²))/(π/2)`, north for the upper half plane,
/// so a conjugate pair reads at mirrored latitudes. Large coordinates are
/// scaled by their largest component's magnitude before squaring, so even
/// when `|z|` exceeds `f64::MAX` a finite state reads finitely. Rounding is
/// clamped so the latitude stays in `[−1, 1]`. The chart is fixed: a law's
/// turn is in general not a rotation of this sphere.
///
/// ```
/// use morph::experimental::unified::sphere;
///
/// assert_eq!(sphere([1.0, 0.0]), [0.5, 0.0]);
/// assert_eq!(sphere([0.0, 1.0]), [0.0, 1.0]);
/// assert_eq!(sphere([0.0, -1.0]), [0.0, -1.0]);
/// assert_eq!(sphere([f64::MAX, 0.0]), [1.0, 0.0]);
/// ```
pub fn sphere([re, im]: [f64; 2]) -> [f64; 2] {
    use core::f64::consts::{FRAC_PI_2, PI};
    let size = re.abs().max(im.abs());
    // Scale all four stereographic coordinates by 1/size² before forming any squares.
    let [across, up, gap, sum] = if size > 1.0 {
        let x = re / size;
        let y = im / size;
        let norm = x * x + y * y;
        let inverse = 1.0 / size;
        let square = inverse * inverse;
        [
            2.0 * x * inverse,
            2.0 * y * inverse,
            square - norm,
            square + norm,
        ]
    } else {
        let square = re * re + im * im;
        [2.0 * re, 2.0 * im, 1.0 - square, 1.0 + square]
    };
    let latitude = (up / sum).clamp(-1.0, 1.0).asin() / FRAC_PI_2;
    [across.atan2(gap) / PI, latitude]
}

/// Exact projective turn of a law with whole coefficients and three distinct
/// roots. Use `s² = Δ` with the same square-root branch as
/// [`UnifiedLaw::turn`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactTurn {
    a: i32,
    hessian: [i128; 3],
    discriminant: i128,
}

/// `L(x) = α³ P_t((x−β)/α)`, with `P_t` the law of the cyclic line whose
/// coefficients are `(t, t − 3)`. Fractions are (numerator, positive
/// denominator), reduced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinePartner {
    /// Positive stretch α.
    pub stretch: (i128, i128),
    /// Shift β.
    pub shift: (i128, i128),
    /// The partner's first coefficient `t`.
    pub coefficient: (i128, i128),
}

impl ExactTurn {
    /// The turn of `x³ + a x² + b x − 1`. Refuses Δ = 0, a repeated root. For
    /// i32 coefficients |Δ| < 2¹²⁵.
    pub fn new(a: i32, b: i32) -> Option<Self> {
        let (x, y) = (i128::from(a), i128::from(b));
        let discriminant = crate::cubic::discriminant([-1, b, a])?;
        (discriminant != 0).then(|| Self {
            a,
            hessian: [x * x - 3 * y, 9 + x * y, y * y + 3 * x],
            discriminant,
        })
    }

    pub fn discriminant(&self) -> i128 {
        self.discriminant
    }

    /// Each entry `[x,y]` represents `x + y·s`, not real and imaginary parts.
    pub fn entries(&self) -> [[[i128; 2]; 2]; 2] {
        let [h2, h1, h0] = self.hessian;
        [[[-h1, 1], [-2 * h0, 0]], [[2 * h2, 0], [h1, 1]]]
    }

    fn rational_root(&self) -> Option<i128> {
        let d = u128::try_from(self.discriminant).ok()?;
        let s = d.isqrt();
        (s * s == d).then_some(s as i128)
    }

    /// Primitive integer representative with positive trace, if Δ is a square.
    pub fn rational_matrix(&self) -> Option<[[i128; 2]; 2]> {
        let s = self.rational_root()?;
        let matrix = self.entries().map(|row| row.map(|[x, y]| x + s * y));
        let g = matrix
            .iter()
            .flatten()
            .fold(0, |g, x| super::unit_law::gcd(g, x.unsigned_abs())) as i128;
        Some(matrix.map(|row| row.map(|x| x / g)))
    }

    /// The canonical affine substitution for rational turns off `a − b = 3`.
    /// The cyclic line itself has one common centre and is excluded.
    pub fn line_partner(&self) -> Option<LinePartner> {
        let s = self.rational_root()?;
        let [h2, h1, _] = self.hessian;
        let shift = s - h1;
        if shift == 0 {
            return None;
        }
        // Three real distinct roots give h₂ > 0. Read t from a = αt − 3β;
        // this avoids cubing any fraction, even for maximal whole
        // coefficients.
        let fraction = |n: i128, d: i128| {
            let g = super::unit_law::gcd(n.unsigned_abs(), d as u128) as i128;
            (n / g, d / g)
        };
        Some(LinePartner {
            stretch: fraction(s, h2),
            shift: fraction(shift, 2 * h2),
            coefficient: fraction(2 * h2 * i128::from(self.a) + 3 * shift, 2 * s),
        })
    }
}

#[cfg(test)]
mod tests;

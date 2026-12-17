use core::array::from_fn;

use super::sinc;

type Point = [f64; 3];
type Mark = (Point, Point, f64);
type Clock<'a> = &'a dyn Fn(f64) -> (f64, f64);

/// Minimum mean squared speed between corresponding positions in unit time.
/// With just the endpoints, use [`Self::new`]: each mark moves straight.
/// Constrain the RMS distance from the moving centroid only if the cloud's
/// size matters. Neither choice enforces a shape or prevents collisions.
///
/// ```
/// use morph::experimental::bend::CloudMotion;
/// let x = [1., 0., 0.];
/// let y = [0., 1., 0.];
/// let marks = [(x, y, 1.), (x.map(|v| -v), y.map(|v| -v), 1.)];
/// let free = CloudMotion::new(&marks).unwrap();
/// let fixed = free.with_linear_radius().unwrap(); // equal end radii
/// assert_eq!(free.at(0.5).unwrap().next(), Some([0.5, 0.5, 0.]));
/// let [a, b, _] = fixed.at(0.5).unwrap().next().unwrap();
/// assert!((a.hypot(b) - 1.).abs() < 1e-14);
/// ```
#[derive(Clone, Copy)]
pub struct CloudMotion<'a> {
    marks: &'a [Mark],
    arc: Option<Arc<'a>>,
}

#[derive(Clone, Copy)]
struct Arc<'a> {
    anchor: usize,
    center: [Point; 2],
    bisector_center: [Point; 2],
    radius: [f64; 2],
    stretch: f64,
    bisector_scale: f64,
    projection: f64,
    half_angle: f64,
    clock: Option<Clock<'a>>,
}

struct Blend {
    end: usize,
    near: f64,
    mid: f64,
    scale: f64,
}

impl Arc<'_> {
    fn blend(&self, t: f64) -> Option<Blend> {
        // Evaluate on the half arc between the nearer endpoint and the
        // unit sum. Its angle h never exceeds π/2, even near antipodes.
        // Keep both distances: 2s−1 can round to −1 while s still matters.
        let h = self.half_angle;
        let denominator = sinc(h);
        let weight = |u: f64| sinc(h * u) / denominator;
        let (end, near, mid, scale) = if let Some(clock) = self.clock {
            let (r, s) = clock(t);
            if !(r > 0. && r.is_finite() && (0. ..=1.).contains(&s)) {
                return None;
            }
            let near = (2. * s - 1.).abs();
            let mid = 2. * s.min(1. - s);
            // A supplied size can be near MAX. Undo the unit-direction
            // scaling after interpolation instead of stretching that size.
            let (r, scale) = if r > 1. {
                (r, self.stretch)
            } else {
                (r * self.stretch, 1.)
            };
            (
                usize::from(s > 0.5),
                r * (near * weight(near)),
                r * (mid * weight(mid)),
                scale,
            )
        } else {
            let [a, b] = self.radius;
            let (left, right) = ((1. - t) * a, t * b);
            let r = left + right;
            // r(1−s) = left, rs = right. Divide only in the sinc
            // arguments, so a tiny ratio never erases a finite track.
            let near = (left - right).abs();
            let mid = 2. * left.min(right);
            (
                usize::from(right > left),
                near * weight(near / r),
                mid * weight(mid / r),
                1.,
            )
        };
        Some(Blend {
            end,
            near,
            mid,
            scale,
        })
    }
}

// A small bisector is normalized later. When the quotients cancel,
// recover the anchor subtraction and division residuals before that
// normalization magnifies them. Fit and place with the same sum.
fn directions([p, q]: [f64; 2], [start, end]: [f64; 2], [a, b]: [f64; 2]) -> [f64; 2] {
    let dx = p - start;
    let dy = q - end;
    let x = dx / a;
    let y = dy / b;
    let mut sum = x + y;
    if sum.abs() < x.abs().min(y.abs()) {
        // Opposite signs within a factor of two: x + y itself is exact.
        let residual = |v: f64, origin: f64, d: f64, ratio: f64, r: f64| {
            let tail = if v.abs() >= origin.abs() {
                (v - d) - origin
            } else {
                v - (d + origin)
            };
            ((-ratio).mul_add(r, d) + tail) / r
        };
        sum += residual(p, start, dx, x, a) + residual(q, end, dy, y, b);
    }
    [sum, y - x]
}

impl<'a> CloudMotion<'a> {
    /// Borrow `(start, end, weight)` triples. Refuse an empty cloud,
    /// nonfinite coordinates or weights, or nonpositive weights.
    pub fn new(marks: &'a [Mark]) -> Option<Self> {
        if marks.is_empty()
            || marks.iter().any(|&(p, q, w)| {
                !(w > 0. && w.is_finite()) || !p.into_iter().chain(q).all(f64::is_finite)
            })
        {
            return None;
        }
        Some(Self { marks, arc: None })
    }

    /// Require linear interpolation of the two RMS radii. If either end
    /// is a single position, the chord already has this size. Opposite
    /// centered directions need a choice of plane: return `None` when
    /// their unit sum is indistinguishable from zero at working precision.
    ///
    /// For radii `a,b > 0` the unit direction of the stacked centered
    /// coordinates follows its shorter great arc (angle `γ`) at fraction
    /// `bt / ((1−t)a + tb)`. This is the normalized integral of `1/r²`:
    /// by Cauchy–Schwarz, `∫r²|n′|² ≥ γ² / ∫(1/r²) = abγ²`, with equality
    /// for that clock. Radial motion costs `(b−a)²`. Subtract the squared
    /// chord length and the extra energy is `ab(γ²−4 sin²(γ/2))`, strictly
    /// positive unless the directions coincide. The centroid costs the
    /// same either way.
    ///
    /// Preparation uses constant storage and linear time. Use common units
    /// keeping differences, total weight and weighted squares representable.
    /// Near antipodes the choice of plane is sensitive to rounding.
    pub fn with_linear_radius(self) -> Option<Self> {
        self.prepare(None)
    }

    /// Instead prescribe a positive radius and its clock. At time `t`
    /// supply `(r(t), H(t)/H(1))` with `H(t) = ∫₀ᵗ dw/r(w)²`. The caller
    /// ensures the radius matches both ends and the clock follows this law.
    /// Requires positive endpoint radii and nonopposite directions.
    pub fn with_radius(self, clock: Clock<'a>) -> Option<Self> {
        self.prepare(Some(clock))
    }

    fn prepare(self, clock: Option<Clock<'a>>) -> Option<Self> {
        // A distant, nearly weightless origin can lose the separation of
        // the heavy marks before normalization and invent an antipodal plane.
        let mut anchor = 0;
        let mut mass = 0.;
        let mut lightest = f64::MAX;
        for (i, &(_, _, w)) in self.marks.iter().enumerate() {
            mass += w;
            lightest = lightest.min(w);
            if w >= self.marks[anchor].2 {
                anchor = i;
            }
        }
        if !mass.is_finite() {
            return None;
        }
        // A representable radius can have a squared contribution below
        // the smallest float on every mark. Accumulate lengths directly.
        let mut radius = [0_f64; 2];
        let center = self.moments(
            anchor,
            mass,
            |[p, q], [start, end]| [p - start, q - end],
            |x, y| {
                radius[0] = radius[0].hypot(x);
                radius[1] = radius[1].hypot(y);
            },
        );
        let [a, b] = radius;
        if !a.is_finite() || !b.is_finite() {
            return None;
        }
        if a == 0. || b == 0. {
            let (p, q, _) = self.marks[anchor];
            let collapsed = (a == 0. && self.marks.iter().all(|m| m.0 == p))
                || (b == 0. && self.marks.iter().all(|m| m.1 == q));
            return (clock.is_none() && collapsed).then_some(Self {
                marks: self.marks,
                arc: None,
            });
        }
        // A centered unit direction can reach sqrt(mass / weight) on
        // one mark. Reserve three more bits for subtracting the anchor,
        // combining directions and taking a residual. Carry the same
        // power of two through placement; the angle is scale invariant.
        // Even the smallest positive weight has a normal square root.
        let exponent = |w: f64| (w.sqrt().to_bits() >> 52) as i32;
        let bits = exponent(mass) - exponent(lightest) + 1;
        let stretch = 2_f64.powi((bits + 3 - f64::MAX_EXP).max(0));
        let radius = radius.map(|r| r * stretch);
        // The norm of the sum still resolves a narrow miss of the antipode
        // when the normalized dot product has already rounded to -1.
        let (mut ss, mut dd, mut sd) = (0., 0., 0.);
        let bisector_center = self.moments(
            anchor,
            mass,
            |point, origin| directions(point, origin, radius),
            |s, d| {
                ss += s * s;
                dd += d * d;
                sd += s * d;
            },
        );
        // When the sum is small, even roundoff along the difference
        // changes the radius after normalization. Project it out first.
        let projection = if ss < dd { sd / dd } else { 0. };
        let sum = (ss - projection * sd).sqrt();
        let difference = dd.sqrt();
        // Subtraction and division round *before* centering. Even a heaviest
        // mark can sit many radii away. By the parallelogram law the joint
        // uncentered RMS of sum and difference bounds the sum of the two
        // normalized offset RMS values, the scale of that roundoff.
        let offsets = bisector_center.iter().flatten().map(|x| x * x).sum::<f64>();
        let resolution = f64::EPSILON * (ss + dd + offsets).sqrt();
        if sum <= resolution || !sum.is_finite() || !difference.is_finite() {
            return None;
        }
        let half_angle = difference.atan2(sum);
        Some(Self {
            arc: Some(Arc {
                anchor,
                center,
                bisector_center,
                radius,
                stretch,
                bisector_scale: (sum * stretch).recip(),
                projection,
                half_angle,
                clock,
            }),
            ..self
        })
    }

    // Center both the marks and their bisectors relative to the same
    // anchor. Emit weighted residuals whose Gram matrix is the covariance.
    fn moments(
        &self,
        anchor: usize,
        mass: f64,
        pair: impl Fn([f64; 2], [f64; 2]) -> [f64; 2],
        mut observe: impl FnMut(f64, f64),
    ) -> [Point; 2] {
        let mut mean = [[0.; 3]; 2];
        let (before, rest) = self.marks.split_at(anchor);
        let (start, end, mut previous) = rest[0];
        let root = mass.sqrt();
        for &(p, q, w) in before.iter().chain(&rest[1..]) {
            let total = previous + w;
            // Accumulate each scatter contribution in final RMS units:
            // a sum in units of one mark can overflow when labels split.
            // Take roots first so even a tiny, distant mark contributes.
            let scale = w.sqrt() / root;
            let share = scale * (mass / total);
            let gain = (previous / total).sqrt();
            for i in 0..3 {
                let [x, y] = pair([p[i], q[i]], [start[i], end[i]]);
                let dx = scale * (x - mean[0][i]);
                let dy = scale * (y - mean[1][i]);
                mean[0][i] += share * dx;
                mean[1][i] += share * dy;
                observe(gain * dx, gain * dy);
            }
            previous = total;
        }
        mean
    }

    /// Place all marks in input order. Refuse time outside `[0,1]` or an
    /// invalid interior clock sample. Endpoints use the input coordinates
    /// exactly. The centroid always travels at constant velocity.
    pub fn at(&self, t: f64) -> Option<impl ExactSizeIterator<Item = Point> + 'a> {
        if !(0. ..=1.).contains(&t) {
            return None;
        }
        let mix = move |a: f64, b: f64| (1. - t) * a + t * b;
        let frame = if let Some(arc) = self.arc.filter(|_| t > 0. && t < 1.) {
            let blend = arc.blend(t)?;
            let (start, end, _) = &self.marks[arc.anchor];
            let [a, b] = arc.center;
            let center: Point = from_fn(|i| mix(start[i], end[i]) + mix(a[i], b[i]));
            Some((arc, start, end, center, blend))
        } else {
            None
        };
        Some(self.marks.iter().map(move |&(p, q, _)| {
            let Some((arc, start, end_point, center, ref blend)) = frame else {
                if t == 0. {
                    return p;
                }
                if t == 1. {
                    return q;
                }
                return from_fn(|i| mix(p[i], q[i]));
            };
            let [sum, difference] = arc.bisector_center;
            let end = blend.end;
            from_fn(|i| {
                let point = [p[i], q[i]];
                let origin = [start[i], end_point[i]];
                let near = (point[end] - origin[end] - arc.center[end][i]) / arc.radius[end];
                let [s, d] = directions(point, origin, arc.radius);
                let mid = (s - sum[i]) - arc.projection * (d - difference[i]);
                let mid = mid * arc.bisector_scale;
                center[i] + blend.scale * (blend.near * near + blend.mid * mid)
            })
        }))
    }
}

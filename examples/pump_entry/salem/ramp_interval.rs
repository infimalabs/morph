//! Binary64 enclosures for the small, bounded rank-sweep fixtures only.
use super::{Ladder, distance, norm};
use std::ops::{Add, Div, Mul, Sub};

#[path = "ramp_thin.rs"]
mod thin;

#[derive(Clone, Copy)]
struct I {
    lo: f64,
    hi: f64,
}

impl I {
    const ZERO: Self = Self::point(0.0);
    const ONE: Self = Self::point(1.0);

    const fn point(x: f64) -> Self {
        Self { lo: x, hi: x }
    }

    fn enclose(lo: f64, hi: f64) -> Self {
        assert!(lo.is_finite() && hi.is_finite());
        Self {
            lo: lo.next_down(),
            hi: hi.next_up(),
        }
    }

    fn square(self) -> Self {
        let lo = self.lo.abs().min(self.hi.abs());
        let hi = self.lo.abs().max(self.hi.abs());
        let lo = if self.lo <= 0.0 && self.hi >= 0.0 {
            0.0
        } else {
            lo
        };
        Self::enclose(lo * lo, hi * hi)
    }

    fn sqrt(self) -> Self {
        let mut out = Self::enclose(self.lo.max(0.0).sqrt(), self.hi.max(0.0).sqrt());
        out.lo = out.lo.max(0.0);
        out
    }

    fn width(self) -> f64 {
        (self.hi - self.lo).next_up()
    }
}

impl Add for I {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::enclose(self.lo + rhs.lo, self.hi + rhs.hi)
    }
}

impl Sub for I {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self::enclose(self.lo - rhs.hi, self.hi - rhs.lo)
    }
}

impl Mul for I {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        let p = [
            self.lo * rhs.lo,
            self.lo * rhs.hi,
            self.hi * rhs.lo,
            self.hi * rhs.hi,
        ];
        Self::enclose(
            p.into_iter().reduce(f64::min).unwrap(),
            p.into_iter().reduce(f64::max).unwrap(),
        )
    }
}

impl Div for I {
    type Output = Self;
    fn div(self, rhs: Self) -> Self {
        assert!(rhs.lo > 0.0);
        self * Self::enclose(1.0 / rhs.hi, 1.0 / rhs.lo)
    }
}

type VecI<const N: usize> = [I; N];

fn length<const N: usize>(x: VecI<N>) -> I {
    x.into_iter().fold(I::ZERO, |s, v| s + v.square()).sqrt()
}

fn difference<const N: usize>(x: VecI<N>, y: VecI<N>) -> VecI<N> {
    std::array::from_fn(|i| x[i] - y[i])
}

struct EnclosedPlane<const N: usize> {
    sigma: I,
    shape: VecI<N>,
    square: [I; 2],
}

fn ratios<const N: usize>(sigma: I, w: I) -> VecI<N> {
    let mut ratio = [I::ZERO; N];
    for (first, end) in Ladder::<N>::ARMS {
        let mut response = I::ZERO;
        for j in (first..end).rev() {
            let edge = if j == N - 1 { w } else { I::ONE };
            ratio[j] = edge / (sigma - response);
            response = edge * ratio[j];
        }
        ratio[0] = ratio[0] + response;
    }
    ratio
}

fn plane<const N: usize>(rung: &Ladder<N>, weight: f64, steps: usize) -> Option<EnclosedPlane<N>> {
    let w = I::point(weight);
    // N=10,11: at w=0 the old rank has leading value >=2. At any allowed w,
    // the max row sum is 3. All arm poles lie strictly below 2.
    let mut sigma = I { lo: 2.0, hi: 3.0 };
    for _ in 0..steps {
        if sigma.width() < 2e-12 {
            break;
        }
        let mid = sigma.lo.midpoint(sigma.hi);
        let sign = ratios::<N>(I::point(mid), w)[0] - I::point(mid);
        if sign.lo > 0.0 {
            sigma.lo = mid;
        } else if sign.hi < 0.0 {
            sigma.hi = mid;
        } else {
            break;
        }
    }
    if sigma.width() >= 2e-12 {
        return None;
    }
    let ratios = ratios::<N>(sigma, w);
    let mut shape = [I::ONE; N];
    for (first, end) in Ladder::<N>::ARMS {
        let mut current = I::ONE;
        for j in first..end {
            current = current * ratios[j];
            shape[j] = current;
        }
    }
    let mut square = [I::ZERO; 2];
    for (&v, &c) in shape.iter().zip(&rung.color) {
        square[c] = square[c] + v.square();
    }
    Some(EnclosedPlane {
        sigma,
        shape,
        square,
    })
}

impl<const N: usize> EnclosedPlane<N> {
    fn project(&self, rung: &Ladder<N>, x: VecI<N>) -> VecI<N> {
        let mut dots = [I::ZERO; 2];
        for (i, v) in x.into_iter().enumerate() {
            let c = rung.color[i];
            dots[c] = dots[c] + self.shape[i] * v;
        }
        let a: [I; 2] = std::array::from_fn(|c| dots[c] / self.square[c]);
        std::array::from_fn(|i| self.shape[i] * a[rung.color[i]])
    }
}

// Advance by explicit path edges, instead of scanning the Cartan rows as the
// direct replay does. Updates in one color commute.
fn lap<const N: usize>(rung: &Ladder<N>, weight: f64, mut x: VecI<N>) -> VecI<N> {
    for c in [1, 0] {
        let mut adjacent = [I::ZERO; N];
        for (first, end) in Ladder::<N>::ARMS {
            for i in first..end {
                let parent = if i == first { 0 } else { i - 1 };
                let w = if i == N - 1 { I::point(weight) } else { I::ONE };
                adjacent[i] = adjacent[i] + w * x[parent];
                adjacent[parent] = adjacent[parent] + w * x[i];
            }
        }
        for i in 0..N {
            if rung.color[i] == c {
                x[i] = adjacent[i] - x[i];
            }
        }
    }
    x
}

fn basis_bounds<const N: usize>(
    rung: &Ladder<N>,
    before: &EnclosedPlane<N>,
    after: &EnclosedPlane<N>,
    w: f64,
) -> [[I; 2]; 2] {
    let mut b = [[I::ZERO; 2]; 2];
    for j in 0..N {
        let mut unit = [I::ZERO; N];
        unit[j] = I::ONE;
        let inside = before.project(rung, unit);
        for (k, v) in [inside, difference(unit, inside)].into_iter().enumerate() {
            let v = lap(rung, w, v);
            let p = after.project(rung, v);
            for (i, part) in [p, difference(v, p)].into_iter().enumerate() {
                for z in part {
                    b[i][k] = b[i][k] + z.square();
                }
            }
        }
    }
    b.map(|row| row.map(I::sqrt))
}

fn fraction(error: I, leakage: I, projected_length: I) -> Option<f64> {
    let lower = (projected_length - error).lo;
    if lower <= leakage.hi {
        return None;
    }
    let upper = (leakage.hi / lower).next_up();
    (upper < 1.0).then_some(upper)
}

fn certify<const N: usize>(
    rung: &Ladder<N>,
    weights: &[f64],
    depth: usize,
) -> Option<(f64, I, f64)> {
    let mut before = plane(rung, weights[0], depth)?;
    let mut widest = before.sigma.width();
    // Lift [1,0] on the two colors. At 9->10, zero coupling gives a
    // nonstationary state in the unity plane, not its single fixed line.
    let mut y = std::array::from_fn(|i| {
        if rung.color[i] == 0 {
            before.shape[i]
        } else {
            I::ZERO
        }
    });
    let mut exact_path = y;
    let [mut e, mut q] = [I::ZERO; 2];
    let after_weights = weights.iter().copied();
    for w in after_weights {
        let after = plane(rung, w, depth)?;
        widest = widest.max(after.sigma.width());
        let (b, _) = thin::thin_bounds(rung, &before, &after, w);
        let v = lap(rung, w, y);
        exact_path = lap(rung, w, exact_path);
        y = after.project(rung, v);
        let source = length(difference(v, y));
        [e, q] = [
            b[0][0] * e + b[0][1] * q,
            source + b[1][0] * e + b[1][1] * q,
        ];
        e = I::point(e.hi);
        q = I::point(q.hi);
        before = after;
    }
    let upper = fraction(e, q, length(y))?;
    let direct =
        length(difference(exact_path, before.project(rung, exact_path))) / length(exact_path);
    Some((upper, direct, widest))
}

fn direct<const N: usize>(rung: &Ladder<N>, weights: &[f64]) -> ([f64; N], f64) {
    let mut x = rung.plane(weights[0]).lift(&rung.color, [1.0, 0.0]);
    for &w in weights {
        rung.lap(w, &mut x);
    }
    let after = rung.plane(*weights.last().unwrap());
    (x, distance(&x, &after.project(&rung.color, &x)) / norm(&x))
}

#[test]
fn directed_sweep_small_hop_and_fixed_plane() {
    fn replay<const N: usize>(hop_upper: f64, hop_width: f64) {
        let rung = Ladder::<N>::new();
        for (weights, ceiling, width) in [
            ([0.0, 0.0], 1e-8, 1e-9),
            ([0.0, 1.0 / 32.0], hop_upper, hop_width),
        ] {
            let (upper, measured, sigma_width) = certify(&rung, &weights, 48).unwrap();
            let (_, nominal) = direct(&rung, &weights);
            assert!(measured.lo <= nominal && nominal <= measured.hi && measured.hi <= upper);
            assert!(upper < ceiling && sigma_width < 1.82e-12 && measured.width() < width);
            if weights[1] != 0.0 {
                assert!(measured.lo > 1e-7);
            }
            println!(
                "{}->{N} {weights:?}: sigma width {sigma_width:e}, direct width {:e}, leakage upper {upper:e}",
                N - 1,
                measured.width()
            );
        }
        assert!(certify(&rung, &[0.0, 1.0 / 32.0], 0).is_none());
    }
    replay::<10>(9.46e-4, 1.20e-12);
    replay::<11>(4.86e-4, 2.19e-12);
    assert!(fraction(I::ONE, I::ZERO, I::ONE).is_none());
}

#[test]
fn directed_sweep_order_at_unity_is_observable() {
    let rung = Ladder::<10>::new();
    let a = [0.0, 1.0 / 32.0, 1.0 / 16.0, 1.0 / 8.0];
    let b = [a[0], a[2], a[1], a[3]];
    let [(xa, _), (xb, _)] = [direct(&rung, &a), direct(&rung, &b)];
    assert!(distance(&xa, &xb) / norm(&xa) > 1e-5);
    let (ua, ra, sa) = certify(&rung, &a, 48).unwrap();
    let (ub, rb, sb) = certify(&rung, &b, 48).unwrap();
    assert!(ra.hi <= ua && rb.hi <= ub);
    assert!(ra.hi < rb.lo || rb.hi < ra.lo);
    println!(
        "9->10 reorder: sigma widths {sa:e}/{sb:e}, direct widths {:e}/{:e}, leakage upper {ua:e}/{ub:e}",
        ra.width(),
        rb.width()
    );
}

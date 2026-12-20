//! Real-law bounds for Shadow, independent of the library's beta inverse.
//! Only basic operations and correctly rounded sqrt; no transcendental calls.
use std::ops::{Add, Div, Mul, Sub};

#[derive(Clone, Copy, Debug)]
pub(super) struct Band {
    pub lo: f64,
    pub hi: f64,
}

fn exact(x: f64) -> Band {
    Band { lo: x, hi: x }
}

fn outward(lo: f64, hi: f64) -> Band {
    Band {
        lo: lo.next_down(),
        hi: hi.next_up(),
    }
}

impl Band {
    fn sqrt(self) -> Self {
        assert!(self.lo >= 0.);
        outward(self.lo.sqrt(), self.hi.sqrt())
    }

    fn cube(self) -> Self {
        self * self * self
    }

    pub fn mid(self) -> f64 {
        self.lo.midpoint(self.hi)
    }
}

impl Add for Band {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        outward(self.lo + rhs.lo, self.hi + rhs.hi)
    }
}

impl Sub for Band {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        outward(self.lo - rhs.hi, self.hi - rhs.lo)
    }
}

impl Mul for Band {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        let p = [
            self.lo * rhs.lo,
            self.lo * rhs.hi,
            self.hi * rhs.lo,
            self.hi * rhs.hi,
        ];
        outward(
            p.into_iter().fold(f64::INFINITY, f64::min),
            p.into_iter().fold(f64::NEG_INFINITY, f64::max),
        )
    }
}

impl Div for Band {
    type Output = Self;
    fn div(self, rhs: Self) -> Self {
        assert!(rhs.lo > 0.);
        self.mul(outward(1. / rhs.hi, 1. / rhs.lo))
    }
}

const TERMS: usize = 128;
const BRACKET_STEPS: usize = 33;
const SLICES: u32 = 512;
const ONE: Band = Band { lo: 1., hi: 1. };

// Integral of u^(a-1) (1-z u)^t on [0,1], 0<t<1. After the first
// term all contributions are negative and successive magnitudes shrink by ≤ z.
fn integral(a: Band, t: Band, z: Band) -> Band {
    let mut total = ONE / a;
    let mut weight = t * z;
    for i in 1..=TERMS {
        let n = exact(i as f64);
        total = total - weight / (a + n);
        weight = weight * z * (n - t) / (n + ONE);
    }
    let tail = weight / (ONE - z);
    Band {
        lo: (total - tail).lo,
        hi: total.hi,
    }
}

// Split the beta integral at r². At half and full progress only square
// roots are needed for the prefactors. Return CDF and radial density.
fn distribution(r: Band, halfway: bool) -> (Band, Band) {
    let z = r * r;
    let rest = ONE - z;
    let (b, weight) = if halfway {
        (exact(1.25), rest.sqrt().sqrt())
    } else {
        (exact(1.5), rest.sqrt())
    };
    let left = r.cube() * integral(exact(1.5), b - ONE, z);
    let right = rest * weight * integral(b, exact(0.5), rest);
    let total = left + right;
    (left / total, exact(2.) * z * weight / total)
}

// A sign change is sufficient; uniqueness is not assumed.
fn bracket(f: impl Fn(Band) -> Band) -> Band {
    let mut r = Band {
        lo: 0.625,
        hi: 0.75,
    };
    assert!(f(exact(r.lo)).hi < 0. && f(exact(r.hi)).lo > 0.);
    for _ in 0..BRACKET_STEPS {
        let mid = r.mid();
        let value = f(exact(mid));
        if value.hi < 0. {
            r.lo = mid;
        } else {
            assert!(value.lo > 0.);
            r.hi = mid;
        }
    }
    r
}

pub(super) struct Certificate {
    pub rank: Band,
    pub radii: [Band; 3],
    pub floor: f64,
    pub paced_upper: f64,
    pub linear_lower: f64,
}

pub(super) fn certify() -> Certificate {
    let end = bracket(|r| {
        let (q, density) = distribution(r, false);
        exact(3.).cube() * q * q - density.cube()
    });
    let (rank, density) = distribution(end, false);
    let q = exact(rank.mid());
    assert!(distribution(exact(end.lo), false).0.hi < q.lo);
    assert!(distribution(exact(end.hi), false).0.lo > q.hi);
    let start = bracket(|r| r.cube() - q);
    let middle = bracket(|r| distribution(r, true).0 - q);
    let low = exact(65.) / exact(100.);
    let high = exact(74.) / exact(100.);
    assert!(end.lo > low.hi && rank.hi < high.cube().lo);
    for i in 0..SLICES {
        let edge = |j: u32| 1. + f64::from(j) / (2. * f64::from(SLICES));
        support(
            Band {
                lo: edge(i),
                hi: edge(i + 1),
            },
            low,
            high,
            ONE - rank,
        );
    }
    // Keep the tangent's linear term: the midpoint rank is not the exact root.
    let slope = ONE / (exact(3.) * start * start) - ONE / density;
    let displacement = start - end;
    let chord = displacement * displacement;
    let residual = exact(2.) * displacement * slope * (Band { lo: 0., hi: 1. } - q);
    let a = start - middle;
    let b = middle - end;
    Certificate {
        rank,
        radii: [start, middle, end],
        floor: chord.lo,
        paced_upper: (chord + residual).hi,
        linear_lower: (exact(2.) * (a * a + b * b)).lo,
    }
}

// Solve the velocity ODE from the rim inwards. s[n] is the remaining
// coefficient mass after n. Bound individual coefficients directly, not by
// subtracting two correlated enclosures of nearly equal masses.
fn coefficients(b: Band) -> [Band; TERMS + 1] {
    let mut d = [ONE; TERMS + 1];
    let two = exact(2.);
    let mut mass = ONE
        / (two
            * b
            * Band {
                lo: (TERMS + 1) as f64,
                hi: (TERMS + 2) as f64,
            });
    for i in (1..=TERMS).rev() {
        let n = exact(i as f64);
        let k = two * n + exact(3.);
        mass = (ONE / n + k * mass) / (k + two * (b - ONE));
        d[i] = (ONE / n - two * (b - ONE) * mass) / k;
        assert!(d[i].lo > 0.);
    }
    d[0] = mass;
    d
}

// A = v/r, M = sum n d_n z^n; v' = A - 2M. For both omitted tails
// use n d_n <= 1/(2n) and sum the geometric majorant out to infinity.
fn terms(d: &[Band], z: Band) -> (Band, Band) {
    let mut power = ONE;
    let mut a = d[0];
    let mut m = exact(0.);
    for (n, &weight) in d.iter().enumerate().skip(1) {
        power = power * z;
        let term = power * weight;
        a = a - term;
        m = m + exact(n as f64) * term;
    }
    let rest = power * z / (exact(2. * d.len() as f64) * (ONE - z));
    let tail = Band {
        lo: 0.,
        hi: rest.hi,
    };
    (a - tail, m + tail)
}

fn support(b: Band, low: Band, high: Band, reach: Band) {
    let d = coefficients(b);
    let two = exact(2.);
    let (a, m) = terms(&d, exact(0.5));
    assert!(a.hi < (two * m).lo);
    let cut = exact(88.) / exact(100.);
    let z = cut * cut;
    let (a, m) = terms(&d, z);
    let ten = exact(10.);
    assert!((ten * m).hi < (exact(21.) * a).lo);
    assert!((ten * d[1] * z).hi < (exact(9.) * a).lo);

    // Beyond the cut the curve is decreasing. Even the extrapolated
    // tangent at rank one must clear the value at the cut.
    let peak_tail = cut * a;
    let left = low * terms(&d, low * low).0;
    let (a, m) = terms(&d, high * high);
    let right = high * a;
    let base = exact(left.lo.min(right.lo));
    let slope = two * right * (a - two * m) / (exact(3.) * high * high);
    assert!(slope.hi < 0.);
    assert!(
        (base * base + reach * slope).lo > (peak_tail * peak_tail).hi,
        "{b:?}"
    );
}

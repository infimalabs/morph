//! Word-sized prime fields and certified root-of-unity overlaps, shared by
//! [`alias`](fn@super::alias) and [`cadence`](fn@super::cadence).

use super::{Error, trim};
use std::{vec, vec::Vec};

pub(super) fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

// Bound on φ(m) when distinct nonzero roots r,t of a degree-d polynomial
// have r/t = ζ_m. Conjugate r,t of degree e <= d give φ(m) <= e (Isaacs,
// Amer. Math. Monthly 95 (1988); Dubickas, Glasnik Mat. 52 (2017), Lemma
// 1.3). Otherwise r,t have distinct minimal polynomials of degrees a+b <= d,
// and ζ_m lies in Q(r,t) of degree <= ab <= ⌊d/2⌋⌈d/2⌉.
pub(super) fn ratio_totient_bound(d: usize) -> usize {
    d.max((d / 2).saturating_mul(d - d / 2))
}

// Orders which can be built from these prime powers, with their totients.
pub(super) fn orders(powers: &[(usize, usize)], bound: usize, limit: usize) -> Vec<(usize, usize)> {
    let mut candidates = vec![(1usize, 1usize)];
    for &(p, a) in powers {
        for i in 0..candidates.len() {
            let (mut m, mut phi) = candidates[i];
            for e in 1..=a {
                phi = phi.saturating_mul(if e == 1 { p - 1 } else { p });
                if phi > bound || m > limit / p {
                    break;
                }
                m *= p;
                candidates.push((m, phi));
            }
        }
    }
    candidates
}

// Degree of gcd(g(x), g(ζ_m x)) over Q(ζ_m), for a primitive ζ_m.
// Reduction at a splitting prime can only raise the gcd degree: it can
// only lower the rank of the Sylvester matrix. If the true rank were
// higher than all observed ranks, each prime would divide the norm of
// the same nonzero minor. In every embedding, each row has 2-norm at
// most ‖g‖₂, so Hadamard bounds any minor by ‖g‖₂^(2d). Past the norm
// bound the *least* observed gcd degree is exact. Multiplicities matter
// for cadence; alias only needs to know whether the degree is positive.
pub(super) fn overlap_degree(
    g: &[i128],
    m: usize,
    phi: usize,
    powers: &[(usize, usize)],
) -> Result<usize, Error> {
    let d = g.len() - 1;
    // log₂ ‖g‖₂ <= log₂ max|a| + log₂(d+1)/2.
    let norm = g
        .iter()
        .filter_map(|a| a.unsigned_abs().checked_ilog2())
        .max()
        .unwrap_or(0)
        + 1
        + ((d + 1).ilog2() + 2) / 2;
    let n = d as u128;
    let bound = (phi as u128)
        .saturating_mul(n)
        .saturating_mul(2 * u128::from(norm));
    let mut primes = Primes::one_mod(m, d);
    let mut bits = 0u128;
    let mut least = d;
    loop {
        let f = primes.next()?;
        let zeta = f.root_of_unity(m, powers);
        let roots = f.reduce(g);
        let mut turned = roots.clone();
        let mut z = 1;
        for c in &mut turned {
            *c = *c * z % f.0;
            z = z * zeta % f.0;
        }
        least = least.min(f.common(roots, turned).len() - 1);
        if least == 0 {
            return Ok(0);
        }
        bits += u128::from(f.0.ilog2());
        if bits > bound {
            return Ok(least);
        }
    }
}

// Word-sized primes p ≡ 1 (mod m) above the degree, ascending. p² fits
// below 2^126, leaving a sign bit and an extra product's headroom for all
// multiply-adds before the next reduction.
pub(super) struct Primes {
    next: i128,
    step: i128,
}
impl Primes {
    pub(super) fn one_mod(m: usize, d: usize) -> Self {
        let step = m as i128 * if m.is_multiple_of(2) { 1 } else { 2 };
        let floor = (d as i128 + 1).max(65_537);
        let next = (floor - 2 + step) / step * step + 1;
        Self { next, step }
    }
    pub(super) fn next(&mut self) -> Result<Field, Error> {
        while self.next <= i128::from(i64::MAX) && !is_prime(self.next) {
            self.next += self.step;
        }
        if self.next > i128::from(i64::MAX) {
            return Err(Error::ArithmeticLimit);
        }
        let f = Field(self.next);
        self.next += self.step;
        Ok(f)
    }
}

// Trial division by odd divisors: exact for 2 and odd n > 1, the only inputs.
pub(super) fn is_prime(n: i128) -> bool {
    let mut j = 3;
    while j <= n / j {
        if n % j == 0 {
            return false;
        }
        j += 2;
    }
    true
}

// Prime-field coefficients stay reduced after each multiply-add. These
// kernels use neither centered signed coefficients nor division over Q.
#[derive(Clone, Copy)]
pub(super) struct Field(pub(super) i128);
impl Field {
    fn pow(self, mut b: i128, mut e: i128) -> i128 {
        let mut t = 1;
        while e > 0 {
            if e & 1 != 0 {
                t = t * b % self.0;
            }
            b = b * b % self.0;
            e >>= 1;
        }
        t
    }
    pub(super) fn inverse(self, a: i128) -> i128 {
        self.pow(a, self.0 - 2)
    }
    // A primitive m-th root of unity, for m | p - 1 with prime factors
    // among `powers`. A generator gives one; some small base is a generator.
    fn root_of_unity(self, m: usize, powers: &[(usize, usize)]) -> i128 {
        let m = m as i128;
        (2..)
            .map(|c| self.pow(c, (self.0 - 1) / m))
            .find(|&z| {
                powers.iter().all(|&(q, _)| {
                    let q = q as i128;
                    m % q != 0 || self.pow(z, m / q) != 1
                })
            })
            .unwrap()
    }
    pub(super) fn derivative(self, a: &[i128]) -> Vec<i128> {
        (1..a.len()).map(|i| a[i] * i as i128 % self.0).collect()
    }
    fn monic(self, mut a: Vec<i128>) -> Vec<i128> {
        trim(&mut a);
        if let Some(&lead) = a.last().filter(|&&lead| lead != 1) {
            let inv = self.inverse(lead);
            for c in &mut a {
                *c = *c * inv % self.0;
            }
        }
        a
    }
    // Divide in place by monic b: remainder below deg b, quotient above it.
    fn divide(self, a: &mut [i128], b: &[i128]) {
        let n = b.len() - 1;
        for j in (n..a.len()).rev() {
            let top = a[j];
            for (x, &y) in a[j - n..j].iter_mut().zip(b) {
                *x = (*x - top * y).rem_euclid(self.0);
            }
        }
    }
    pub(super) fn common(self, mut a: Vec<i128>, b: Vec<i128>) -> Vec<i128> {
        let mut b = self.monic(b);
        while !b.is_empty() {
            self.divide(&mut a, &b);
            a.truncate(b.len() - 1);
            (a, b) = (b, self.monic(a));
        }
        a
    }
    pub(super) fn radical(self, mut a: Vec<i128>) -> Vec<i128> {
        let repeated = self.common(a.clone(), self.derivative(&a));
        if repeated.len() <= 1 {
            return a;
        }
        self.divide(&mut a, &repeated);
        a.drain(..repeated.len() - 1);
        a
    }
    // g modulo p with its unit leading coefficient made 1.
    pub(super) fn reduce(self, g: &[i128]) -> Vec<i128> {
        let sign = g[g.len() - 1];
        g.iter()
            .map(|c| (c.rem_euclid(self.0) * sign).rem_euclid(self.0))
            .collect()
    }
    fn product_mod(self, a: &[i128], b: &[i128], g: &[i128]) -> Vec<i128> {
        if a.is_empty() || b.is_empty() {
            return vec![];
        }
        let mut v = vec![0; a.len() + b.len() - 1];
        for (i, &x) in a.iter().enumerate() {
            for (j, &y) in b.iter().enumerate() {
                v[i + j] = (v[i + j] + x * y) % self.0;
            }
        }
        self.divide(&mut v, g);
        v.truncate(g.len() - 1);
        trim(&mut v);
        v
    }
    pub(super) fn power_x(self, g: &[i128], mut k: usize) -> Vec<i128> {
        let mut bit = vec![0, 1];
        let mut step = vec![1];
        while k > 0 {
            if k & 1 != 0 {
                step = self.product_mod(&step, &bit, g);
            }
            k >>= 1;
            if k != 0 {
                bit = self.product_mod(&bit, &bit, g);
            }
        }
        step
    }
    pub(super) fn power_law(self, g: &[i128], k: usize) -> Vec<i128> {
        let d = g.len() - 1;
        if d == 0 || k == 1 {
            return g.to_vec();
        }
        let step = self.power_x(g, k);
        let mut basis = vec![d as i128];
        for i in 1..d {
            let mut z = -(i as i128) * g[d - i];
            for j in 1..i {
                z = (z - g[d - j] * basis[i - j]) % self.0;
            }
            basis.push(z.rem_euclid(self.0));
        }
        let mut law = vec![0; d + 1];
        law[d] = 1;
        let mut powers = vec![0];
        let mut v = step.clone();
        for i in 1..=d {
            powers.push(
                v.iter()
                    .zip(&basis)
                    .fold(0, |t, (a, b)| (t + a * b) % self.0),
            );
            let z = (1..=i).fold(0, |t, j| (t - law[d - i + j] * powers[j]) % self.0);
            law[d - i] = (z * self.inverse(i as i128)).rem_euclid(self.0);
            if i != d {
                v = self.product_mod(&v, &step, g);
            }
        }
        law
    }
}

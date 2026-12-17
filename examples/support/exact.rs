//! Exact arithmetic for example witnesses. Checked operations distinguish a
//! zero divisor from an intermediate outside `i128`. Operator syntax is
//! reserved for bounded fixtures and panics on either error.
use std::cmp::Ordering;
use std::ops::{Add, Div, Mul, Sub};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Q(i128, i128);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arithmetic {
    Pole,
    WordExhausted,
}

// When both magnitudes are 2^127 the divisor is MIN. Dividing both operands
// by this negative divisor cancels the same factor and reverses both signs.
fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.unsigned_abs(), b.unsigned_abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a as i128
}

pub const fn int(n: i128) -> Q {
    Q(n, 1)
}

impl Q {
    pub fn new(n: i128, d: i128) -> Self {
        Self::try_new(n, d).expect("exact fraction")
    }

    pub fn try_new(n: i128, d: i128) -> Result<Self, Arithmetic> {
        if d == 0 {
            return Err(Arithmetic::Pole);
        }
        let g = gcd(n, d);
        let (n, d) = (n / g, d / g);
        if d < 0 {
            Ok(Self(
                n.checked_neg().ok_or(Arithmetic::WordExhausted)?,
                d.checked_neg().ok_or(Arithmetic::WordExhausted)?,
            ))
        } else {
            Ok(Self(n, d))
        }
    }

    pub fn parts(self) -> (i128, i128) {
        (self.0, self.1)
    }

    pub fn abs(self) -> Self {
        Self(self.0.strict_abs(), self.1)
    }

    pub fn f64(self) -> f64 {
        self.0 as f64 / self.1 as f64
    }

    fn combine(self, o: Self, sum: fn(i128, i128) -> Option<i128>) -> Result<Self, Arithmetic> {
        let g = gcd(self.1, o.1);
        let l = o.1 / g;
        let a = self.0.checked_mul(l).ok_or(Arithmetic::WordExhausted)?;
        let b =
            o.0.checked_mul(self.1 / g)
                .ok_or(Arithmetic::WordExhausted)?;
        Self::try_new(
            sum(a, b).ok_or(Arithmetic::WordExhausted)?,
            self.1.checked_mul(l).ok_or(Arithmetic::WordExhausted)?,
        )
    }

    pub fn try_add(self, o: Self) -> Result<Self, Arithmetic> {
        self.combine(o, i128::checked_add)
    }

    pub fn try_sub(self, o: Self) -> Result<Self, Arithmetic> {
        self.combine(o, i128::checked_sub)
    }

    pub fn try_mul(self, o: Self) -> Result<Self, Arithmetic> {
        let a = gcd(self.0, o.1);
        let b = gcd(o.0, self.1);
        Ok(Self(
            (self.0 / a)
                .checked_mul(o.0 / b)
                .ok_or(Arithmetic::WordExhausted)?,
            (self.1 / b)
                .checked_mul(o.1 / a)
                .ok_or(Arithmetic::WordExhausted)?,
        ))
    }

    pub fn try_div(self, o: Self) -> Result<Self, Arithmetic> {
        if o.0 == 0 {
            return Err(Arithmetic::Pole);
        }
        let a = gcd(self.0, o.0);
        let b = gcd(self.1, o.1);
        Self::try_new(
            (self.0 / a)
                .checked_mul(o.1 / b)
                .ok_or(Arithmetic::WordExhausted)?,
            (self.1 / b)
                .checked_mul(o.0 / a)
                .ok_or(Arithmetic::WordExhausted)?,
        )
    }

    pub fn residue(self) -> i128 {
        self.0.rem_euclid(P) * inverse(self.1) % P
    }
}

impl Add for Q {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        self.try_add(o).expect("exact addition")
    }
}

impl Sub for Q {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        self.try_sub(o).expect("exact subtraction")
    }
}

impl Mul for Q {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        self.try_mul(o).expect("exact multiplication")
    }
}

impl Div for Q {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        self.try_div(o).expect("exact division")
    }
}

impl PartialOrd for Q {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Q {
    fn cmp(&self, o: &Self) -> Ordering {
        let g = gcd(self.1, o.1);
        self.0.strict_mul(o.1 / g).cmp(&o.0.strict_mul(self.1 / g))
    }
}

/// Field modulus. A product of two reduced residues fits in i128.
pub const P: i128 = (1 << 61) - 1;

pub fn inverse(x: i128) -> i128 {
    let mut base = x.rem_euclid(P);
    assert_ne!(base, 0, "no modular inverse");
    let (mut product, mut e) = (1, P - 2);
    while e > 0 {
        if e & 1 == 1 {
            product = product * base % P;
        }
        base = base * base % P;
        e >>= 1;
    }
    product
}

/// Row echelon reduction in place, modulo P.
pub fn rank<const C: usize>(rows: &mut [[i128; C]]) -> usize {
    for row in rows.iter_mut() {
        for x in row {
            *x = x.rem_euclid(P);
        }
    }
    let mut rank = 0;
    for c in 0..C {
        let Some(pivot) = (rank..rows.len()).find(|&i| rows[i][c] != 0) else {
            continue;
        };
        rows.swap(rank, pivot);
        let (above, below) = rows.split_at_mut(rank + 1);
        let pivot = &above[rank];
        let scale = inverse(pivot[c]);
        for row in below.iter_mut().filter(|row| row[c] != 0) {
            let factor = row[c] * scale % P;
            for (x, &p) in row[c..].iter_mut().zip(&pivot[c..]) {
                *x = (*x - factor * p).rem_euclid(P);
            }
        }
        rank += 1;
    }
    rank
}

/// Monic gcd modulo P, constant term first. The empty polynomial is zero.
pub fn polynomial_gcd(a: &[i128], b: &[i128]) -> Vec<i128> {
    fn trim(p: &mut Vec<i128>) {
        while p.last() == Some(&0) {
            p.pop();
        }
    }
    let reduce = |p: &[i128]| {
        let mut out = p.iter().map(|x| x.rem_euclid(P)).collect();
        trim(&mut out);
        out
    };
    let (mut a, mut b) = (reduce(a), reduce(b));
    while let Some(&lead) = b.last() {
        let inv = inverse(lead);
        while a.len() >= b.len() {
            let offset = a.len() - b.len();
            let factor = a[a.len() - 1] * inv % P;
            for (x, &y) in a[offset..].iter_mut().zip(&b) {
                *x = (*x - factor * y).rem_euclid(P);
            }
            trim(&mut a);
        }
        (a, b) = (b, a);
    }
    if let Some(&lead) = a.last() {
        let inv = inverse(lead);
        for x in &mut a {
            *x = *x * inv % P;
        }
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancellation_at_word_limits() {
        let max = i128::MAX;
        assert_eq!(Q::new(max, 2) * Q::new(2, max), int(1));
        assert_eq!(int(i128::MIN) / int(i128::MIN), int(1));
        assert_eq!(Q::new(6, -8).parts(), (-3, 4));
    }

    #[test]
    #[should_panic]
    fn overflow_is_not_a_valid_fraction() {
        let _ = int(i128::MAX) + int(1);
    }
}

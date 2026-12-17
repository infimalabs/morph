use std::{array, cmp::Ordering};

const D: i128 = 10_i128.pow(16);
const PERIOD: i128 = 128 * D;
const LAWS: [&[i8]; 6] = [
    &[-1, 1],
    &[-1, -1, 1],
    &[-1, -1, 0, 1],
    &[-1, 0, -1, 1],
    &[-1, 0, -2, 1],
    &[1, 1, 0, -1, -1, -1, -1, -1, 0, 1, 1],
];

pub(super) struct Atom(pub(super) &'static str, usize, i128, i128);
pub(super) const ATOMS: [Atom; 14] = [
    Atom("pilot", 0, 16, 0),
    Atom("pilot'", 0, 28, 0),
    Atom("gold", 1, 5, 1),
    Atom("gold'", 1, 8, 1),
    Atom("2gold", 1, 10, 2),
    Atom("2gold'", 1, 16, 2),
    Atom("plastic", 2, 36, 1),
    Atom("plastic'", 2, 39, 1),
    Atom("supergold", 3, 56, 1),
    Atom("supergold'", 3, 59, 1),
    Atom("supersilver", 4, 72, 1),
    Atom("supersilver'", 4, 75, 1),
    Atom("Lehmer", 5, 95, 1),
    Atom("Lehmer'", 5, 99, 1),
];
pub(super) const COUNT: usize = ATOMS.len();

impl Atom {
    pub(super) fn degree(&self) -> usize {
        LAWS[self.1].len() - 1
    }
}

// Positive and negative terms of D^degree P(x/D), most-significant limb first.
// Even the sum of absolute terms is bounded by 22(3D)^10 < 2^576.
fn polynomial_sign(law: &[i8], x: u64) -> Ordering {
    fn mul_add(out: &mut [u64; 9], factor: u64, term: &[u64; 9], count: u64) {
        let mut carry = 0;
        for (word, &digit) in out.iter_mut().zip(term).rev() {
            let value = u128::from(*word) * u128::from(factor)
                + u128::from(digit) * u128::from(count)
                + carry;
            *word = value as u64;
            carry = value >> 64;
        }
        assert_eq!(carry, 0);
    }
    let mut positive = [0; 9];
    let mut negative = [0; 9];
    let mut power = [0; 9];
    power[8] = 1;
    let zero = [0; 9];
    for (j, &c) in law.iter().rev().enumerate() {
        mul_add(&mut positive, x, &power, u64::from(c.max(0) as u8));
        mul_add(&mut negative, x, &power, u64::from((-c).max(0) as u8));
        if j + 1 < law.len() {
            mul_add(&mut power, D as u64, &zero, 0);
        }
    }
    positive.cmp(&negative)
}

pub(super) struct Labels([[i128; 2]; LAWS.len()]);

impl Labels {
    pub(super) fn new() -> Self {
        Self(array::from_fn(|i| {
            if i == 0 {
                return [D, D];
            }
            let law = LAWS[i];
            let (mut lo, mut hi) = (D, 3 * D);
            assert_eq!(polynomial_sign(law, lo as u64), Ordering::Less);
            assert_eq!(polynomial_sign(law, hi as u64), Ordering::Greater);
            while lo + 1 < hi {
                let mid = (lo + hi) / 2;
                match polynomial_sign(law, mid as u64) {
                    Ordering::Less => lo = mid,
                    Ordering::Greater => hi = mid,
                    Ordering::Equal => return [mid, mid],
                }
            }
            [lo, hi]
        }))
    }

    pub(super) fn irrational_roots(&self) -> [f64; 5] {
        array::from_fn(|i| midpoint(self.0[i + 1], D))
    }

    pub(super) fn frequency(&self, i: usize) -> f64 {
        midpoint(self.interval(i), PERIOD)
    }

    fn interval(&self, i: usize) -> [i128; 2] {
        let Atom(_, law, a, b) = ATOMS[i];
        self.0[law].map(|root| a * D + b * root)
    }

    pub(super) fn gram_floor(&self, n: usize) -> f64 {
        // Off-diagonal magnitudes are <= 1/(2*N*distance in cycles).
        // Sum upper bounds rounded UP on a dyadic grid before converting to f64.
        const GRID: i128 = 1 << 64;
        let intervals: [[i128; 2]; COUNT] = array::from_fn(|i| self.interval(i));
        let penalty = intervals
            .iter()
            .enumerate()
            .map(|(i, &a)| {
                intervals
                    .iter()
                    .enumerate()
                    .filter(|&(j, _)| i != j)
                    .map(|(_, &b)| {
                        let [[lo, hi], [right_lo, right_hi]] = if a < b { [a, b] } else { [b, a] };
                        let gap = (right_lo - hi).min(PERIOD - (right_hi - lo));
                        assert!(gap > 0);
                        let divisor = 2 * n as i128 * gap;
                        (PERIOD * GRID + divisor - 1) / divisor
                    })
                    .sum::<i128>()
            })
            .max()
            .unwrap();
        assert!(penalty < GRID / 4);
        ((GRID - penalty) as f64 / GRID as f64).next_down()
    }

    pub(super) fn check_relation(&self, support: [usize; 7]) {
        const GOLDEN_HARMONIC: [i128; 7] = [0, 2, -1, 0, 0, 0, 0];
        let mut found = 0;
        for mut digits in 0..5_usize.pow(support.len() as u32) {
            let weights: [i128; 7] = array::from_fn(|_| {
                let weight = (digits % 5) as i128 - 2;
                digits /= 5;
                weight
            });
            if weights == [0; 7] {
                continue;
            }
            let mut constant = 0;
            let mut coefficients = [0; LAWS.len()];
            for (i, weight) in support.into_iter().zip(weights) {
                let Atom(_, law, a, b) = ATOMS[i];
                constant += a * weight;
                coefficients[law] += b * weight;
            }
            let (mut lo, mut hi) = (constant * D, constant * D);
            for (weight, [a, b]) in coefficients.into_iter().zip(self.0) {
                let (a, b) = (a * weight, b * weight);
                lo += a.min(b);
                hi += a.max(b);
            }
            if lo == hi && lo % PERIOD == 0 {
                assert!(weights == GOLDEN_HARMONIC || weights == GOLDEN_HARMONIC.map(|x| -x));
                found += 1;
            } else {
                assert!(
                    hi.div_euclid(PERIOD) < -(-lo).div_euclid(PERIOD),
                    "unresolved relation"
                );
            }
        }
        assert_eq!(found, 2);
    }
}

fn midpoint([lo, hi]: [i128; 2], denominator: i128) -> f64 {
    // Rounding here is only for the sampled carrier, never the certificates.
    (lo + hi) as f64 / (2 * denominator) as f64
}

pub(super) fn integer_alias([a, b]: [i64; 2], period: i64) -> bool {
    a.rem_euclid(period) == b.rem_euclid(period)
}

#[cfg(test)]
#[test]
fn exact_labels_keep_the_harmonic_but_not_neighboring_labels() {
    let labels = Labels::new();
    assert_eq!(
        labels.0.map(|[lo, _]| lo),
        [
            D,
            16180339887498948,
            13247179572447460,
            14655712318767680,
            22055694304005903,
            11762808182599175
        ],
    );
    assert!(labels.gram_floor(1024) > 0.923);
    labels.check_relation([0, 2, 4, 6, 8, 10, 12]);
    labels.check_relation([1, 3, 5, 7, 9, 11, 13]);
    assert!(integer_alias([1, 9], 8));
    assert!(!integer_alias([1, 8], 8));
}

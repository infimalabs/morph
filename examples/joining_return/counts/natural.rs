//! Nonnegative counts in little-endian base 2^32, local to the count replay.
use std::fmt::{self, Write};

#[derive(Clone, Default, Debug, Eq, PartialEq)]
pub(super) struct Count(Vec<u32>);

impl From<u128> for Count {
    fn from(mut n: u128) -> Self {
        let mut words = Vec::new();
        while n != 0 {
            words.push(n as u32);
            n >>= 32;
        }
        Self(words)
    }
}

impl fmt::LowerHex for Count {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Some((high, rest)) = self.0.split_last() else {
            return f.write_str("0");
        };
        write!(f, "{high:x}")?;
        for word in rest.iter().rev() {
            write!(f, "{word:08x}")?;
        }
        Ok(())
    }
}

impl Count {
    fn trim(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }

    pub(super) fn bits(&self) -> usize {
        self.0
            .last()
            .map_or(0, |w| self.0.len() * 32 - w.leading_zeros() as usize)
    }

    pub(super) fn bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(self.bits().div_ceil(8));
        if let Some((&high, rest)) = self.0.split_last() {
            bytes.extend_from_slice(&high.to_be_bytes()[high.leading_zeros() as usize / 8..]);
            for word in rest.iter().rev() {
                bytes.extend_from_slice(&word.to_be_bytes());
            }
        }
        bytes
    }

    pub(super) fn modulo(&self, p: u32) -> u32 {
        let p = u64::from(p);
        self.0
            .iter()
            .rev()
            .fold(0, |r, &w| ((r << 32) + u64::from(w)) % p) as u32
    }

    fn div_word(&mut self, d: u32) -> u32 {
        let d = u64::from(d);
        let mut r = 0;
        for w in self.0.iter_mut().rev() {
            let pair = (r << 32) + u64::from(*w);
            *w = (pair / d) as u32;
            r = pair % d;
        }
        self.trim();
        r as u32
    }

    pub(super) fn div_exact(&mut self, d: u64, step: u32) {
        let remainder = match u32::try_from(d) {
            Ok(1) => return,
            Ok(d) => u128::from(self.div_word(d)),
            Err(_) => {
                let d = u128::from(d);
                let mut r = 0;
                for w in self.0.iter_mut().rev() {
                    let pair = (r << 32) + u128::from(*w);
                    *w = (pair / d) as u32;
                    r = pair % d;
                }
                self.trim();
                r
            }
        };
        assert_eq!(remainder, 0, "nonintegral endpoint count at step {step}");
    }

    pub(super) fn scale10(&mut self, mut places: u32) {
        while places > 0 && !self.0.is_empty() {
            let chunk = places.min(9);
            let factor = 10u64.pow(chunk);
            let mut carry = 0;
            for word in &mut self.0 {
                let product = u64::from(*word) * factor + carry;
                *word = product as u32;
                carry = product >> 32;
            }
            if carry != 0 {
                self.0.push(carry as u32);
            }
            places -= chunk;
        }
    }

    // Convert only reported checkpoints. Parse the decimal exponent with the
    // digits so neither exact operand has to fit in binary64.
    pub(super) fn over_pow10(&self, exponent: u32) -> f64 {
        let mut n = self.clone();
        let mut chunks = Vec::new();
        while !n.0.is_empty() {
            chunks.push(n.div_word(1_000_000_000));
        }
        let mut digits = chunks.pop().unwrap_or(0).to_string();
        for chunk in chunks.iter().rev() {
            write!(digits, "{chunk:09}").unwrap();
        }
        write!(digits, "e-{exponent}").unwrap();
        digits.parse().unwrap()
    }
}

/// Signed dot-product scratch. All coefficients fit in i64 and the sums have
/// at most 27 terms; that leaves room for the signed i128 limb sum and carry.
#[derive(Default)]
pub(super) struct Sum(Vec<i128>);

impl Sum {
    pub(super) fn add(&mut self, k: i64, value: &Count) {
        if k == 0 {
            return;
        }
        if self.0.len() < value.0.len() {
            self.0.resize(value.0.len(), 0);
        }
        for (a, &w) in self.0.iter_mut().zip(&value.0) {
            *a += i128::from(k) * i128::from(w);
        }
    }

    pub(super) fn store(&mut self, out: &mut Count) {
        out.0.clear();
        let mut carry = 0i128;
        for &x in &self.0 {
            carry += x;
            out.0.push(carry as u32);
            carry >>= 32;
        }
        assert!(carry >= 0, "negative path count");
        while carry > 0 {
            out.0.push(carry as u32);
            carry >>= 32;
        }
        out.trim();
        self.0.clear();
    }
}

#[cfg(test)]
#[test]
fn divides_counts_across_the_word_divisor_boundary() {
    let quotient = (1u128 << 56) + 19;
    for divisor in [u64::from(u32::MAX), 1u64 << 32, (1 << 33) + 5] {
        let mut count = Count::from(quotient * u128::from(divisor));
        count.div_exact(divisor, 1);
        assert_eq!(count, Count::from(quotient));
    }
}

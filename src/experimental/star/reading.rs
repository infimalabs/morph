use crate::polynomial::{self, Error, Scaled, add, mul, product, sub, trim};
use std::{vec, vec::Vec};

/// A rooted Schur pivot or its reciprocal, as ascending polynomials N/D.
/// Fractions are intentionally not cancelled: a certificate can inspect signs
/// at one root even when D is a zero divisor at another. Modular callers must
/// use the same law throughout (or a factor of it).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reading {
    /// Numerator, empty for zero.
    pub numerator: Vec<i128>,
    /// Polynomial denominator, not the common denominator of power-basis coordinates.
    pub denominator: Vec<i128>,
}

impl Reading {
    /// Pivot of a node with the given child pivots and their multiplicities.
    /// Its diagonal is y for a hub and 1 for a connector. Supply a monic law
    /// to reduce after each product; omit it for the full rational function.
    pub fn pivot(
        hub: bool,
        children: &[(usize, Self)],
        law: Option<&[i128]>,
    ) -> Result<Self, Error> {
        if let Some(h) = law {
            Self::degree(h)?;
        }
        let times = |a: &[i128], b: &[i128]| {
            let p = product(a, b)?;
            match law {
                Some(h) if p.len() >= h.len() => Ok(polynomial::div_rem(&p, h)?.1),
                _ => Ok::<_, Error>(p),
            }
        };
        let (mut a, mut b) = (Vec::new(), vec![1]);
        for (count, child) in children.iter().filter(|(count, _)| *count != 0) {
            let more = times(&b, &child.denominator)?;
            a = times(&a, &child.numerator)?;
            a.resize(a.len().max(more.len()), 0);
            for (x, c) in a.iter_mut().zip(more) {
                *x = add(*x, mul(*count as i128, c)?)?;
            }
            b = times(&b, &child.numerator)?;
        }
        let mut n = if hub { times(&[0, 1], &b)? } else { b.clone() };
        n.resize(n.len().max(a.len()), 0);
        for (x, c) in n.iter_mut().zip(a) {
            *x = sub(*x, c)?;
        }
        trim(&mut n);
        Ok(Self {
            numerator: n,
            denominator: b,
        })
    }

    /// The load from one connector whose child hubs have these leaf counts.
    /// For D = product(y-e), summing the child reciprocals gives D'/D,
    /// including repeated e. The load is D/(D-D').
    pub fn simple_connector(leaves: &[usize]) -> Result<Self, Error> {
        let mut numerator = vec![1];
        for &e in leaves {
            numerator = product(&numerator, &[-(e as i128), 1])?;
        }
        let mut denominator = numerator.clone();
        for (i, &c) in numerator.iter().enumerate().skip(1) {
            denominator[i - 1] = sub(denominator[i - 1], mul(i as i128, c)?)?;
        }
        Ok(Self {
            numerator,
            denominator,
        })
    }

    fn degree(h: &[i128]) -> Result<usize, Error> {
        if h.len() < 2 || h.last() != Some(&1) {
            Err(Error::InvalidFactor)
        } else {
            Ok(h.len() - 1)
        }
    }

    /// Reduced power-basis coordinates, with their least positive integer
    /// denominator. None means the polynomial bottom is not invertible modulo h.
    pub fn coordinates(&self, h: &[i128]) -> Result<Option<Scaled>, Error> {
        Self::degree(h)?;
        let Some(inv) = polynomial::inverse_mod(&self.denominator, h)? else {
            return Ok(None);
        };
        let n = polynomial::div_rem(&self.numerator, h)?.1;
        let v = polynomial::div_rem(&product(&n, &inv.numerator)?, h)?.1;
        Ok(Some(Scaled::reduced_counted(v, inv.scale, &mut 0)?))
    }

    /// Res(h,p): the signed norm of the integral polynomial p modulo monic h,
    /// including zero for a singular multiplication map. Checked i128 arithmetic.
    pub fn resultant(h: &[i128], p: &[i128]) -> Result<i128, Error> {
        Self::degree(h)?;
        let mut matrix = crate::experimental::polynomial::multiplication_matrix(h, p)?;
        crate::determinant_in_place(&mut matrix).ok_or(Error::ArithmeticLimit)
    }

    /// Norm of N/D, as a reduced signed numerator and positive denominator.
    /// None means D is singular modulo h, not that the norm is zero.
    pub fn norm(&self, h: &[i128]) -> Result<Option<(i128, i128)>, Error> {
        let d = Self::resultant(h, &self.denominator)?;
        if d == 0 {
            return Ok(None);
        }
        let q = Scaled::reduced_counted(vec![Self::resultant(h, &self.numerator)?], d, &mut 0)?;
        Ok(Some((q.numerator.first().copied().unwrap_or(0), q.scale)))
    }
}

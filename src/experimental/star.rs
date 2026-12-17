//! Three-armed star Coxeter ladders and the delay law each one climbs toward.
//!
//! The star `T(a, b, c)` is a centre with arms of `a`, `b` and `c` further
//! nodes; its Coxeter element is an integral isometry of a lattice of rank
//! `a + b + c + 1`. Holding the short arms and growing `c` is a ladder. Its
//! rungs are Coxeter polynomials `C` with
//! `(x − 1)C(x) = x^(c+2)·P(x) − x^(a+b)·P(1/x)`, where the limit law
//! `(x − 1)²P(x) = x^(a+b+2) − 2x^(a+b+1) + x^a + x^b − 1` depends only on the
//! short arms. Once the star is hyperbolic, `1/(a+1) + 1/(b+1) + 1/(c+1) < 1`,
//! each rung has one root above 1, its stretch, and the stretches climb to the
//! root of `P` (Salem numbers converging to a Pisot number; McMullen 2002).
//! Arms `(1, 2)` give the `E_n` ladder and plastic; `(1, 3)`, `(2, 2)` and
//! `(3, 3)` give Narayana's, golden and tribonacci laws up to cyclotomic
//! factors. [`Star`] reads one star on its own: its Coxeter law at every
//! regime, the short-arm law, the k-nacci ceiling of its middle arm, the
//! Cartan determinant `qs + ps + pq − pqs` with `p, q, s` the arm lengths
//! plus one, and whether its Coxeter element rotates, balances at unity or
//! grows.
//!
//! ```
//! use morph::experimental::star::{Regime, Star, StarLadder};
//!
//! let ladder = StarLadder::new(1, 2).unwrap();
//! assert_eq!(ladder.limit_law(), [-1, -1, 0, 1]); // x³ − x − 1
//! assert_eq!(ladder.unreduced_limit_law(), [1, 0, -1, -1, 1]); // (x − 1)(x³ − x − 1) = x²(x² − x − 1) + 1
//! assert_eq!(ladder.rung(5), None); // affine E8
//! assert!((ladder.stretch(6).unwrap() - 1.176_280_818).abs() < 1e-9); // Lehmer
//! assert_eq!([0, 4, 5, 6].map(|c| ladder.unity(c)), [5, 1, 0, -1]); // A4, E8, E9, E10
//! assert_eq!(ladder.regime(5), Regime::Balances); // the unity lock
//!
//! // E8, its affine extension and E10: determinants 1, 0 and −1.
//! let e = |c| Star::new(1, 2, c).unwrap();
//! assert_eq!([4, 5, 6].map(|c| e(c).determinant()), [1, 0, -1]);
//! assert_eq!(
//!     [4, 5, 6].map(|c| e(c).regime()),
//!     [Regime::Rotates, Regime::Balances, Regime::Grows]
//! );
//! assert_eq!(e(6).coxeter_law(), ladder.rung(6).unwrap());
//! assert_eq!(e(6).ceiling_law(), [-1, -1, 1]); // golden caps the middle arm
//! assert!((e(6).ceiling() - 1.618_033_988_75).abs() < 1e-11); // and as a number
//! ```

use std::{vec, vec::Vec};

mod branch;
pub use branch::{BranchRefusal, BranchTree};
mod connector;
mod lengths;
pub use lengths::{Length, LengthError, LengthLaw};
pub mod plastic;
pub use connector::{ConnectorRefusal, ConnectorTree};
mod reading;
pub use reading::Reading;
mod sieve;
pub use sieve::BranchSearch;
mod walk;
pub use walk::CoxeterWalk;
mod witness;
pub use witness::{LevelRefusal, StretchTree};

/// Standing-mode indices invisible at every listed pickup on a uniform open path.
/// Vertices and modes are numbered `1..=sites`. A mode is invisible if its
/// amplitude stays zero at each pickup, not merely if one sample cancels.
/// An empty pickup list misses all modes; an out-of-path pickup returns `None`.
/// Results are increasing and lazy, including for `u32::MAX` sites.
///
/// ```
/// use morph::experimental::star::hidden_path_modes;
/// let modes = hidden_path_modes(8, &[3]).unwrap();
/// assert!(modes.eq([3, 6])); // lengths 2 and 5 on either side of the pickup
/// assert!(hidden_path_modes(8, &[3, 4]).unwrap().next().is_none());
/// ```
pub fn hidden_path_modes(sites: u32, pickups: &[u32]) -> Option<impl Iterator<Item = u32> + use<>> {
    let period = u128::from(sites) + 1;
    let mut divisor = period;
    for &pickup in pickups {
        if pickup == 0 || pickup > sites {
            return None;
        }
        divisor = super::unit_law::gcd(divisor, u128::from(pickup));
    }
    let stride = period / divisor;
    // j < divisor implies j * stride < period, hence the index fits in u32.
    Some((1..divisor).map(move |j| (j * stride) as u32))
}

/// The ladder of stars `T(a, b, c)` with fixed short arms `a ≤ b`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StarLadder {
    short: u32,
    middle: u32,
}

impl StarLadder {
    /// The ladder with short arms `a` and `b` in either order, or `None`
    /// unless both are at least 1, `ab > 1` and `a + b ≤ 64`. At `(1, 1)`
    /// every rung is a finite `D` group and never grows.
    pub fn new(a: u32, b: u32) -> Option<Self> {
        let (short, middle) = (a.min(b), a.max(b));
        (short > 0 && middle > 1 && u64::from(short) + u64::from(middle) <= 64)
            .then_some(Self { short, middle })
    }

    /// The short arms `[a, b]` with `a ≤ b`.
    pub fn arms(&self) -> [u32; 2] {
        [self.short, self.middle]
    }

    /// The unreduced delay law `R = (x − 1)P`, lowest power first. Its
    /// additional root at unity does not change the expanding root. With a
    /// one-node arm it is golden's law delayed and closed by a unit,
    /// `(x − 1)P = x^b(x² − x − 1) + 1`; for plastic, arms `(1, 2)`, that is
    /// `(x − 1)(x³ − x − 1) = x²(x² − x − 1) + 1`.
    pub fn unreduced_limit_law(&self) -> Vec<i64> {
        unreduced_short_law(self.short, self.middle)
    }

    /// The limit law `P`, monic of degree `a + b`, lowest power first:
    /// `(x^(a+b+2) − 2x^(a+b+1) + x^a + x^b − 1)/(x − 1)²`. `P(1) = 1 − ab`.
    pub fn limit_law(&self) -> Vec<i64> {
        divide_by_x_minus_one(&self.unreduced_limit_law())
    }

    /// The Pisot root of [`Self::limit_law`], the stretch the ladder climbs
    /// toward. The infinite arm contributes zero to the scalar root equation.
    /// Float bound.
    pub fn limit(&self) -> f64 {
        star_root([self.short, self.middle])
    }

    /// The Coxeter polynomial of `T(a, b, c)`, monic of degree
    /// `a + b + c + 1`, lowest power first, or `None` unless the star is
    /// hyperbolic: its group is finite or affine exactly when
    /// `1/(a+1) + 1/(b+1) + 1/(c+1) ≥ 1`. A rung is numbered by its growing
    /// arm `c`; [`plastic`] names the same star by its rank `a + b + c + 1`,
    /// so on the `(1, 2)` ladder rung `c` is `E_(c+4)`.
    pub fn rung(&self, c: u32) -> Option<Vec<i64>> {
        (self.unity(c) < 0).then(|| coxeter_law(&self.limit_law(), c))
    }

    /// The stretch of the Coxeter element of `T(a, b, c)`: the one root of
    /// [`Self::rung`] above 1, a Salem number below [`Self::limit`], or `None`
    /// where `rung` refuses. Evaluates the three arm contributions without
    /// constructing coefficients, even at `u32::MAX`. Float approximation.
    pub fn stretch(&self, c: u32) -> Option<f64> {
        (self.unity(c) < 0).then(|| star_root([self.short, self.middle, c]))
    }

    /// The rung's value at unity, `C(1)`: the signed Cartan determinant of
    /// `T(a, b, c)` for every `c`, the path at `c = 0` included. Its sign reads
    /// the rung down (finite), locked (affine) or up (Salem). On the `(1, 2)`
    /// ladder rung `c` is `E_(c+4)`, and the value is `5 − c`.
    pub fn unity(&self, c: u32) -> i64 {
        cartan_determinant([self.short, self.middle, c])
    }

    /// The regime of rung `c`, from the sign of [`Self::unity`].
    pub fn regime(&self, c: u32) -> Regime {
        Regime::of(self.unity(c))
    }
}

/// How the Coxeter element of a three-armed star moves: the sign of its
/// Cartan determinant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Regime {
    /// A finite Weyl group (`A`, `D`, `E`): every root of the Coxeter law is
    /// a root of unity and the element returns.
    Rotates,
    /// An affine group (`Ẽ6`, `Ẽ7`, `Ẽ8`): a double root at unity, and the
    /// element grows linearly along the null root.
    Balances,
    /// The form is Lorentzian and the Coxeter element stretches along one
    /// Salem pair. This describes its action, not word hyperbolicity of the group.
    Grows,
}

impl Regime {
    fn of(determinant: i64) -> Self {
        match determinant.signum() {
            1 => Self::Rotates,
            0 => Self::Balances,
            _ => Self::Grows,
        }
    }
}

/// The star `T(a, b, c)`: a centre with arms of `a ≤ b ≤ c` further nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Star {
    arms: [u32; 3],
}

impl Star {
    /// The star with the given arms in any order, or `None` unless each is
    /// at least 1 and `a + b + c ≤ 64`.
    pub fn new(a: u32, b: u32, c: u32) -> Option<Self> {
        let mut arms = [a, b, c];
        arms.sort_unstable();
        (arms[0] > 0 && arms.iter().map(|&arm| u64::from(arm)).sum::<u64>() <= 64)
            .then_some(Self { arms })
    }

    /// The arms in ascending order.
    pub fn arms(&self) -> [u32; 3] {
        self.arms
    }

    /// The number of nodes, `a + b + c + 1`.
    pub fn rank(&self) -> u32 {
        self.arms.iter().sum::<u32>() + 1
    }

    /// The center pivot in squared-adjacency coordinates. A zero with all
    /// proper pivots positive is the top hub mode; this is not the Coxeter law.
    pub fn junction(&self, law: Option<&[i128]>) -> Result<Reading, crate::polynomial::Error> {
        let mut children = Vec::with_capacity(3);
        for length in self.arms {
            let mut tip = Reading::pivot(length % 2 == 0, &[], law)?;
            for depth in (1..length).rev() {
                tip = Reading::pivot(depth % 2 == 0, &[(1, tip)], law)?;
            }
            children.push((1, tip));
        }
        Reading::pivot(true, &children, law)
    }

    /// The law `P` of the two shorter arms, monic of degree `a + b`, lowest
    /// power first: `(x − 1)²P = x^(a+b+2) − 2x^(a+b+1) + x^a + x^b − 1`.
    /// At `(1, 1)` it is `x² − 1`, whose roots stay on the unit circle.
    pub fn short_law(&self) -> Vec<i64> {
        divide_by_x_minus_one(&unreduced_short_law(self.arms[0], self.arms[1]))
    }

    /// The k-nacci law `M = x^(a+1) − x^a − ⋯ − 1` of the shortest arm `a`,
    /// lowest power first. `(x − 1)P = x^b·M + 1 + x + ⋯ + x^(a−1)`, so as
    /// the middle arm grows the short-arm law's root climbs to `M`'s.
    pub fn ceiling_law(&self) -> Vec<i64> {
        let order = self.arms[0] as usize + 1;
        let mut law = vec![-1; order + 1];
        law[order] = 1;
        law
    }

    /// The root above 1 of [`Self::ceiling_law`]: golden for a shortest arm
    /// of one node, then tribonacci, climbing to 2. Every
    /// [`StarLadder::limit`] with that shortest arm lies below it, and so
    /// does the star's own stretch. `(x − 1)M = x^(a+2) − 2x^(a+1) + 1` is
    /// the arm equation with both longer arms infinite, negative at 1 and
    /// positive at 2 after the factor `x − 1`, so every star has this root.
    /// Float bound.
    pub fn ceiling(&self) -> f64 {
        star_root([self.arms[0]])
    }

    /// The Coxeter polynomial, monic of degree `a + b + c + 1`, lowest power
    /// first, at every regime: `(x − 1)C = x^(c+2)·P − x^(a+b)·P(1/x)` with
    /// `P` the [short-arm law](Self::short_law).
    pub fn coxeter_law(&self) -> Vec<i64> {
        coxeter_law(&self.short_law(), self.arms[2])
    }

    /// The signed Cartan determinant `qs + ps + pq − pqs`, with `p, q, s`
    /// the arms plus one. It equals the Coxeter law at 1. In the definite
    /// case it is the squared covolume. For either nondegenerate signature
    /// the metric volume of the basis cell is `sqrt(abs(det))`; a degenerate
    /// form supplies no nonzero full-dimensional volume density.
    pub fn determinant(&self) -> i64 {
        cartan_determinant(self.arms)
    }

    /// The regime, from the sign of [`Self::determinant`].
    pub fn regime(&self) -> Regime {
        Regime::of(self.determinant())
    }
}

/// `qs + ps + pq − pqs` for arms `p − 1, q − 1, s − 1`. Exact in `i64` for
/// every `u32` arm triple whose two shorter arms sum to at most 64.
fn cartan_determinant(arms: [u32; 3]) -> i64 {
    let [p, q, s] = arms.map(|arm| i64::from(arm) + 1);
    q * s + p * s + p * q - p * q * s
}

/// `R = (x − 1)P_{a,b}`, lowest power first: dividing the sparse numerator
/// `x^(a+b+2) − 2x^(a+b+1) + x^a + x^b − 1` by `x − 1` gives minus its prefix
/// sums.
fn unreduced_short_law(a: u32, b: u32) -> Vec<i64> {
    let (a, b) = (a as usize, b as usize);
    let mut law = vec![0; a + b + 2];
    law[..a].fill(1);
    law[b..=a + b].fill(-1);
    law[a + b + 1] = 1;
    law
}

/// The Coxeter polynomial `C` of the star whose short-arm law is `law`, with
/// long arm `c`: `(x − 1)C = x^(c+2)·P(x) − x^deg P·P(1/x)`.
fn coxeter_law(law: &[i64], c: u32) -> Vec<i64> {
    let degree = law.len() - 1;
    let shift = c as usize + 2;
    let mut blend = vec![0; shift + degree + 1];
    for (i, &coefficient) in law.iter().enumerate() {
        blend[shift + i] += coefficient;
        blend[degree - i] -= coefficient;
    }
    divide_by_x_minus_one(&blend)
}

/// Exact quotient by `x − 1` of a polynomial that vanishes at 1.
fn divide_by_x_minus_one(polynomial: &[i64]) -> Vec<i64> {
    let mut quotient = vec![0; polynomial.len() - 1];
    let mut carry = 0;
    for i in (1..polynomial.len()).rev() {
        carry += polynomial[i];
        quotient[i - 1] = carry;
    }
    debug_assert_eq!(carry + polynomial[0], 0);
    quotient
}

// On (1, 2), dividing the star product identity by its positive arm factors
// gives the sign of C as (x−2) + (x−1) Σ 1/(x^(arm+1)−1).
// Omit the infinite arm for the short-arm limit. Inverse powers stay bounded.
fn star_root<const N: usize>(arms: [u32; N]) -> f64 {
    let lengths = arms.map(|a| u64::from(a) + 1);
    bisect_stretch(|x| {
        let sum = lengths
            .iter()
            .map(|&length| {
                let mut n = length;
                let mut base = x.recip();
                let mut power = 1.0;
                while n != 0 {
                    if n & 1 != 0 {
                        power *= base;
                    }
                    n >>= 1;
                    base *= base;
                }
                power / (1.0 - power)
            })
            .sum::<f64>();
        (x - 1.0).mul_add(sum, x - 2.0)
    })
}

#[cfg(test)]
fn largest_root(polynomial: &[i64]) -> f64 {
    bisect_stretch(|x| {
        polynomial
            .iter()
            .rev()
            .fold(0.0, |sum, &c| sum * x + c as f64)
    })
}

// A unique crossing from negative to positive in (1, 2).
fn bisect_stretch(at: impl Fn(f64) -> f64) -> f64 {
    let (mut low, mut high) = (1.0_f64, 2.0_f64);
    loop {
        let middle = 0.5 * (low + high);
        if middle <= low || middle >= high {
            return low;
        }
        if at(middle) < 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
}

#[cfg(test)]
pub(super) fn multiply(a: &[i64], b: &[i64]) -> Vec<i64> {
    let mut product = vec![0; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            product[i + j] += x * y;
        }
    }
    product
}

#[cfg(test)]
mod tests;

use super::{Error, Reader, State};
use crate::cubic::discriminant;
use crate::polynomial::{Scaled, inverse_mod, mul, sub};

#[cfg(test)]
mod tests;

/// Symmetry of a learned monic cubic, not a claim about physical phases.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cubic {
    /// `None` for the entire law, otherwise the index in [`Reader::split`].
    pub block: Option<usize>,
    /// Constant, linear and quadratic coefficients, omitting the leading one.
    pub law: [i128; 3],
    /// Exact signed discriminant.
    pub discriminant: i128,
    /// What can be concluded about a cyclic field action.
    pub roots: CubicRoots,
}

/// A square discriminant alone does not establish a cyclic cubic field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CubicRoots {
    /// Discriminant zero.
    Repeated,
    /// Discriminant not a square, including negative values.
    NonSquare,
    /// Three distinct integer roots in increasing order, not conjugate modes.
    Separate([i128; 3]),
    /// A rational polynomial carrying each root to the next. Compose by
    /// substitution modulo the law, **not** by multiplying three copies.
    Cycle(Scaled),
}

impl Reader {
    /// Inspect the current law when cubic, or each degree-three block power
    /// of a longer split. Includes proposals, just like [`Self::split`].
    /// No inference is repeated. Reports are computed only on request and
    /// refuse with [`Error::ArithmeticLimit`] outside the coefficient box of
    /// [`discriminant`] or on checked arithmetic overflow.
    pub fn cubics(&self) -> impl Iterator<Item = Result<Cubic, Error>> + '_ {
        let split = self.split();
        let whole = match &self.state {
            State::Joint(Some(law)) if law.len() == 4 => {
                Some([law[0], law[1], law[2]].map(i128::from))
            }
            State::Blocks(a) => coefficients(a.split.law()),
            _ => None,
        };
        let blocks = split.map_or(&[][..], |s| s.blocks());
        let joint = whole.into_iter().map(move |law| {
            // A nonzero constant underwent complete factor search on
            // installation. A distinct reducible cubic must have split.
            // Zero roots skip the search and stay joint.
            let root = if law[0] == 0 {
                Some(0)
            } else {
                blocks
                    .iter()
                    .find(|b| b.factor().len() == 2)
                    .map(|b| -b.factor()[0])
            };
            report(law, None, root)
        });
        joint.chain(blocks.iter().enumerate().filter_map(|(i, block)| {
            // A cubic power is irreducible or a linear factor cubed.
            coefficients(block.power()).map(|law| report(law, Some(i), None))
        }))
    }
}

fn coefficients(p: &[i128]) -> Option<[i128; 3]> {
    match p {
        &[c, b, a, 1] => Some([c, b, a]),
        _ => None,
    }
}

fn report(law: [i128; 3], block: Option<usize>, root: Option<i128>) -> Result<Cubic, Error> {
    let delta = discriminant(law).ok_or(Error::ArithmeticLimit)?;
    let [c, b, a] = law;
    let square = delta.checked_isqrt().filter(|n| n * n == delta);
    let roots = match (square, root) {
        (Some(0), _) => CubicRoots::Repeated,
        (None, _) => CubicRoots::NonSquare,
        (Some(s), Some(x)) => {
            // Δ = P′(x)² (y−z)². All roots are integers by monicity;
            // each has magnitude at most 1 + 2³¹ by the coefficient bound.
            let difference = s / (3 * x * x + 2 * a * x + b);
            let mut values = [x, (-a - x + difference) / 2, (-a - x - difference) / 2];
            values.sort_unstable();
            CubicRoots::Separate(values)
        }
        (Some(s), None) => {
            // The same identity at every root, with a consistent orientation:
            // (x−y)(x−z)(y−z) is invariant under cyclic permutation. Thus
            // (-a−x + √Δ/P′(x))/2 selects one of the two three-cycles.
            let mut inv =
                inverse_mod(&[b, 2 * a, 3], &[c, b, a, 1])?.ok_or(Error::InvalidFactor)?;
            for v in &mut inv.numerator {
                *v = mul(*v, s)?;
            }
            inv.numerator[0] = sub(inv.numerator[0], mul(a, inv.scale)?)?;
            inv.numerator[1] = sub(inv.numerator[1], inv.scale)?;
            CubicRoots::Cycle(Scaled::reduced_counted(
                inv.numerator,
                mul(2, inv.scale)?,
                &mut 0,
            )?)
        }
    };
    Ok(Cubic {
        block,
        law,
        discriminant: delta,
        roots,
    })
}

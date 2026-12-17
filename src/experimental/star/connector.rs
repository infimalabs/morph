use super::Reading;
use super::branch::{BranchTree, Roots};
use crate::polynomial::{self, Error, add, mul, sub};
use std::{vec, vec::Vec};

/// A center and its connector types: each copy of a type joins the center to
/// hubs, one per listed leaf count. Unused neighbors of the center are leaves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectorTree {
    center: usize,
    nodes: usize,
    types: Vec<(Vec<usize>, usize)>,
}

/// Why no connector tree was returned.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConnectorRefusal {
    /// A type has no hubs or zero copies.
    EmptyType,
    /// More connectors than neighbors of the center.
    Room,
    /// The supplied coefficients are not a monic cubic in ascending order.
    Degree,
    /// No admissible one- or two-type solution in the searched family.
    NoSolution,
    /// An exact intermediate or vertex count exceeded its integer representation.
    ArithmeticLimit,
}

impl From<Error> for ConnectorRefusal {
    fn from(_: Error) -> Self {
        // All internal polynomial divisors are monic and nonconstant.
        Self::ArithmeticLimit
    }
}

impl ConnectorTree {
    /// Build the given shape without expanding its multiplicities. Empty
    /// `types` builds a star. No spectral claim is made by this constructor.
    pub fn new(center: usize, types: Vec<(Vec<usize>, usize)>) -> Result<Self, ConnectorRefusal> {
        use ConnectorRefusal::*;
        let mut room = center;
        let mut nodes = center.checked_add(1).ok_or(ArithmeticLimit)?;
        for (leaves, copies) in &types {
            if leaves.is_empty() || *copies == 0 {
                return Err(EmptyType);
            }
            room = room.checked_sub(*copies).ok_or(Room)?;
            let branch = leaves
                .iter()
                .try_fold(leaves.len(), |sum, e| sum.checked_add(*e));
            nodes = branch
                .and_then(|n| n.checked_mul(*copies))
                .and_then(|n| n.checked_add(nodes))
                .ok_or(ArithmeticLimit)?;
        }
        Ok(Self {
            center,
            nodes,
            types,
        })
    }

    /// The number of vertices, without materializing edges.
    pub fn node_count(&self) -> usize {
        self.nodes
    }

    /// Degree of vertex zero, including its leaves.
    pub fn center_degree(&self) -> usize {
        self.center
    }

    /// Hub leaf counts and multiplicity of each connector type.
    pub fn types(&self) -> &[(Vec<usize>, usize)] {
        &self.types
    }

    /// Edges `(parent, child)`, with children numbered consecutively from one.
    pub fn edges(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        let hubs = self
            .types
            .iter()
            .flat_map(|(leaves, copies)| std::iter::repeat_n(leaves, *copies))
            .enumerate()
            .flat_map(|(j, leaves)| leaves.iter().map(move |&e| (j + 1, e)));
        super::witness::hub_edges(self.center, hubs)
    }

    fn consider(self, law: &[i128], best: &mut Option<Self>) -> Result<(), ConnectorRefusal> {
        if best.as_ref().is_some_and(|b| b.nodes <= self.nodes) {
            return Ok(());
        }
        let shape = BranchTree::from_edges(self.edges()).expect("connector edges form a tree");
        if shape.carries(law)? {
            *best = Some(self);
        }
        Ok(())
    }

    /// Find a smallest tree from one or two connector types of up to three
    /// hubs each. The cleared center equation must vanish modulo `law` and
    /// its largest root must be the tree's squared adjacency spectral radius.
    /// A refusal excludes only this construction; arithmetic exhaustion does
    /// not even exclude it. Runtime grows with the largest admissible degree.
    pub fn from_cubic(law: &[i128]) -> Result<Self, ConnectorRefusal> {
        let &[c, b, a, 1] = law else {
            return Err(ConnectorRefusal::Degree);
        };
        // For a solution g divides a real-rooted, nonnegative hub law. Its
        // trace thus bounds its largest root, which exact counts bracket
        // between integers. Candidates are certified exactly before return.
        let trace = a.checked_neg().ok_or(Error::ArithmeticLimit)?;
        if trace <= 0 || b < 0 || c > 0 {
            return Err(ConnectorRefusal::NoSolution);
        }
        let roots = Roots::of(law)?;
        let (mut lo, mut hi) = (0, trace);
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            if roots.above(mid, 1)? > 0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let ceiling = usize::try_from(hi).map_err(|_| Error::ArithmeticLimit)?;
        let mut menu = Vec::new();
        fn extend(
            menu: &mut Vec<Branch>,
            prefix: &mut Vec<usize>,
            ceiling: usize,
            g: &[i128],
        ) -> Result<(), Error> {
            for e in prefix.last().copied().unwrap_or(0)..ceiling {
                prefix.push(e);
                let branch = Branch::new(prefix, g)?;
                // y_top <= ceiling. Above all leaf counts, phi falls, so a
                // pole at or above the ceiling rules out all extensions too.
                if eval(&branch.e, ceiling as i128)? > 0 {
                    menu.push(branch);
                    if prefix.len() < 3 {
                        extend(menu, prefix, ceiling, g)?;
                    }
                }
                prefix.pop();
            }
            Ok(())
        }
        extend(&mut menu, &mut Vec::new(), ceiling, law)?;
        let empty = Branch::new(&[], law)?;
        let mut best = None;
        for (i, t) in menu.iter().enumerate() {
            solve(law, ceiling, t, &empty, &mut best)?;
            for u in &menu[i + 1..] {
                solve(law, ceiling, t, u, &mut best)?;
            }
        }
        best.ok_or(ConnectorRefusal::NoSolution)
    }
}

type R = [i128; 3];
fn rem(p: &[i128], g: &[i128]) -> Result<R, Error> {
    let (_, r) = polynomial::div_rem(p, g)?;
    Ok(std::array::from_fn(|i| r.get(i).copied().unwrap_or(0)))
}
fn shift([a, b, c]: R, g: &[i128]) -> Result<R, Error> {
    Ok([
        sub(0, mul(c, g[0])?)?,
        sub(a, mul(c, g[1])?)?,
        sub(b, mul(c, g[2])?)?,
    ])
}
fn basis(p: R, g: &[i128]) -> Result<[R; 3], Error> {
    let y = shift(p, g)?;
    Ok([p, y, shift(y, g)?])
}
fn times(p: R, b: &[R; 3]) -> Result<R, Error> {
    let mut v = [0; 3];
    for (k, col) in p.into_iter().zip(b) {
        if k != 0 {
            for (x, c) in v.iter_mut().zip(col) {
                *x = add(*x, mul(k, *c)?)?;
            }
        }
    }
    Ok(v)
}
fn eval(p: &[i128], x: i128) -> Result<i128, Error> {
    p.iter().rev().try_fold(0, |v, &c| add(mul(v, x)?, c))
}

struct Branch {
    leaves: Vec<usize>,
    e: Vec<i128>,
    nr: R,
    eb: [R; 3],
}
impl Branch {
    fn new(leaves: &[usize], g: &[i128]) -> Result<Self, Error> {
        let Reading {
            mut numerator,
            denominator: e,
        } = Reading::simple_connector(leaves)?;
        // Count one unit per connector in the center degree. Only its
        // excess over one multiplies the unknown copy count in solve().
        for (v, &base) in numerator.iter_mut().zip(&e) {
            *v = sub(*v, base)?;
        }
        Ok(Self {
            leaves: leaves.to_vec(),
            nr: rem(&numerator, g)?,
            eb: basis(rem(&e, g)?, g)?,
            e,
        })
    }
}

fn cross(x: R, y: R) -> Result<R, Error> {
    let minor = |i: usize, j: usize| sub(mul(x[i], y[j])?, mul(x[j], y[i])?);
    Ok([minor(1, 2)?, minor(2, 0)?, minor(0, 1)?])
}
fn dot(x: R, y: R) -> Result<i128, Error> {
    x.into_iter()
        .zip(y)
        .try_fold(0, |s, (a, b)| add(s, mul(a, b)?))
}

fn offer_connector(
    g: &[i128],
    ceiling: usize,
    [t, u]: [&Branch; 2],
    best: &mut Option<ConnectorTree>,
    [a, k, l]: R,
) -> Result<(), ConnectorRefusal> {
    if a >= ceiling as i128 || k < 1 || l < i128::from(!u.leaves.is_empty()) || k > a || l > a - k {
        return Ok(());
    }
    let mut types = vec![(t.leaves.clone(), k as usize)];
    if l > 0 {
        types.push((u.leaves.clone(), l as usize));
    }
    ConnectorTree::new(a as usize, types)?.consider(g, best)
}

fn integral_solution([e, v, w, rhs]: [R; 4], det: i128, dl: i128) -> Result<Option<R>, Error> {
    let (da, dk) = (dot(cross(rhs, v)?, w)?, dot(cross(e, rhs)?, w)?);
    let numerators = [da, dk, dl];
    Ok(numerators
        .iter()
        .all(|n| n.checked_rem(det) == Some(0))
        .then(|| numerators.map(|n| n / det)))
}

fn solve(
    g: &[i128],
    ceiling: usize,
    t: &Branch,
    u: &Branch,
    best: &mut Option<ConnectorTree>,
) -> Result<(), ConnectorRefusal> {
    // Clear denominators BEFORE reducing: no inverse is assumed, even for
    // reducible cubics. Columns correspond to center degree and copy counts.
    let e = times(t.eb[0], &u.eb)?;
    let Some(pivot) = e.iter().position(|&x| x != 0) else {
        return Ok(());
    }; // top root would be a pole
    let v = times(t.nr, &u.eb)?;
    let w = times(u.nr, &t.eb)?;
    let rhs = shift(e, g)?;
    let mut offer = |a, k, l| offer_connector(g, ceiling, [t, u], best, [a, k, l]);
    let normal = cross(e, v)?;
    let det = dot(normal, w)?;
    let dl = dot(normal, rhs)?;
    if det != 0 {
        if let Some([a, k, l]) = integral_solution([e, v, w, rhs], det, dl)? {
            offer(a, k, l)?;
        }
    } else if dl == 0 && dot(cross(e, w)?, rhs)? == 0 {
        search_singular(
            [e, v, w, rhs],
            ceiling,
            pivot,
            !u.leaves.is_empty(),
            &mut offer,
        )?;
    }
    Ok(())
}

fn search_singular(
    [e, v, w, rhs]: [R; 4],
    ceiling: usize,
    pivot: usize,
    second_branch: bool,
    mut offer: impl FnMut(i128, i128, i128) -> Result<(), ConnectorRefusal>,
) -> Result<(), ConnectorRefusal> {
    // Rank deficiency is not a refusal. At the Perron root a < y_top
    // and total copies <= a, so the remaining integer search is finite.
    for k in 1..ceiling {
        let ls = if second_branch { 1..ceiling - k } else { 0..1 };
        for l in ls {
            let residual =
                |i: usize| sub(sub(rhs[i], mul(k as i128, v[i])?)?, mul(l as i128, w[i])?);
            let num = residual(pivot)?;
            if num.checked_rem(e[pivot]) != Some(0) {
                continue;
            }
            let a = num / e[pivot];
            if a < k as i128 + l as i128 || a >= ceiling as i128 {
                continue;
            }
            let mut matches = true;
            for (i, &coefficient) in e.iter().enumerate() {
                if residual(i)? != mul(a, coefficient)? {
                    matches = false;
                    break;
                }
            }
            if matches {
                offer(a, k as i128, l as i128)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::experimental::star::StretchTree;

    #[test]
    fn level_packing_is_the_uniform_connector_case() {
        let levels = StretchTree::from_levels(&[-1, 8, -6, 1], &[1, 2]).unwrap();
        let mixed = ConnectorTree::new(3, vec![(vec![0], 2), (vec![1], 1)]).unwrap();
        assert_eq!(mixed.node_count(), levels.node_count());
        assert!(mixed.edges().eq(levels.edges()));
    }

    #[test]
    fn invalid_shapes_and_unreachable_laws_are_distinguished() {
        use ConnectorRefusal::*;
        assert_eq!(ConnectorTree::new(1, vec![(vec![0], 2)]), Err(Room));
        assert_eq!(ConnectorTree::new(2, vec![(vec![], 1)]), Err(EmptyType));
        assert_eq!(ConnectorTree::new(2, vec![(vec![1], 0)]), Err(EmptyType));
        assert_eq!(
            ConnectorTree::new(1, vec![(vec![usize::MAX], 1)]),
            Err(ArithmeticLimit)
        );
        assert_eq!(ConnectorTree::from_cubic(&[1, 2]), Err(Degree));
        assert_eq!(ConnectorTree::from_cubic(&[-1, 3, -3, 1]), Err(NoSolution));
        assert_eq!(
            ConnectorTree::from_cubic(&[0, 1, i128::MIN, 1]),
            Err(ArithmeticLimit)
        );
    }

    #[test]
    fn dependent_connector_columns_can_require_both_types() {
        // Both responses have pole 2, with residues 2 and 1. For this law
        // the center degree must be 2 and 2k+l=3; one copy of each fits.
        let g = [-2, 9, -6, 1];
        let t = Branch::new(&[0, 0], &g).unwrap();
        let u = Branch::new(&[1], &g).unwrap();
        let mut tree = None;
        solve(&g, 4, &t, &u, &mut tree).unwrap();
        assert_eq!(
            tree.unwrap(),
            ConnectorTree::new(2, vec![(vec![0, 0], 1), (vec![1], 1)]).unwrap()
        );
        let edges = [(0, 1), (0, 2), (1, 3), (1, 4), (2, 5), (5, 6)];
        let witness = BranchTree::from_edges(edges).unwrap();
        assert_eq!(witness.carries(&g), Ok(true));
        assert_eq!(witness.carries(&[-2, 1]), Ok(false));
    }

    #[test]
    fn an_undecidable_competitor_does_not_certify_a_minimum() {
        let tree = ConnectorTree::new(2, vec![(vec![0, 0], 1), (vec![1], 1)]).unwrap();
        let mut best = None;
        tree.clone().consider(&[-2, 1], &mut best).unwrap();
        assert_eq!(best, None);
        assert_eq!(
            tree.clone().consider(&[-2, i128::MAX, -6, 1], &mut best),
            Err(ConnectorRefusal::ArithmeticLimit)
        );
        assert_eq!(best, None);
        tree.clone().consider(&[-2, 9, -6, 1], &mut best).unwrap();
        assert_eq!(best, Some(tree));
    }
}

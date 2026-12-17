use std::vec::Vec;

/// A finite tree whose squared adjacency spectral radius is the largest root
/// `y` of a prescribed monic integer hub law. If `y > 4`, its Coxeter stretch
/// is the solution `λ > 1` of `λ + 2 + 1/λ = y`; otherwise its stretch is one.
/// This is a witness, not a minimum-order or minimum-degree guarantee.
/// Construction and edge iteration allocate no vertex or adjacency storage.
///
/// Every tree here is a level tree. Vertex zero is a center hub, and every
/// other hub shares one connector with it. A hub of level l on a connector
/// with k hubs of its level has l − k leaves, so degree l − k + 1, and the
/// hubs of a level are packed l to a connector while they last. The center's
/// remaining neighbors are leaves. With m_i hubs at level l_i and a center of
/// degree a, A² on the hubs maps the weights ∏_{j≠i}(y − l_j) on level l_i and
/// ∏_j(y − l_j) on the center to y times them, except that the center's row
/// falls short by
///
/// (y − a)·∏_j(y − l_j) − Σ_i m_i·∏_{j≠i}(y − l_j).
///
/// That is g exactly when m_i = −g(l_i)/∏_{j≠i}(l_i − l_j) and
/// a = trace(g) − Σ_j l_j. With every m_i positive it changes sign between
/// consecutive levels, so g has only simple real roots and exactly one above
/// the highest level. There every weight is positive, and by Perron and
/// Frobenius that root is the top eigenvalue of A² on the hubs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StretchTree {
    nodes: usize,
    center_degree: usize,
    // (level, hub count), packed onto connectors one level at a time.
    groups: Vec<(usize, usize)>,
}

/// Why [`StretchTree::from_levels`] builds no tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelRefusal {
    /// The law is not monic of degree one more than the number of levels.
    Degree,
    /// The levels are not strictly increasing positive integers.
    Levels,
    /// At this level index, −g(l_i)/∏_{j≠i}(l_i − l_j) is not a positive integer.
    Count(usize),
    /// The center's degree a = trace(g) − Σ_j l_j is below its connectors.
    Room,
    /// An intermediate value left `i128`, or a count left `usize`.
    ArithmeticLimit,
}

impl StretchTree {
    /// The level tree whose hub law is `law`, ascending and monic of degree
    /// d, on the d − 1 integer `levels`, or the first condition it fails.
    /// Positive counts already put exactly one root of `law` above every
    /// level, so no root is counted here.
    pub fn from_levels(law: &[i128], levels: &[i128]) -> Result<Self, LevelRefusal> {
        use LevelRefusal::{ArithmeticLimit, Count, Degree, Levels, Room};
        let d = levels.len() + 1;
        if law.len() != d + 1 || law[d] != 1 {
            return Err(Degree);
        }
        if levels.first().is_some_and(|&l| l < 1) || levels.windows(2).any(|w| w[0] >= w[1]) {
            return Err(Levels);
        }
        let trace = law[d - 1].checked_neg().ok_or(ArithmeticLimit)?;
        let center = levels
            .iter()
            .try_fold(trace, |a, &l| a.checked_sub(l))
            .ok_or(ArithmeticLimit)?;
        let mut connectors = 0_i128;
        let mut groups = Vec::with_capacity(levels.len());
        for (i, &level) in levels.iter().enumerate() {
            let value = law
                .iter()
                .rev()
                .try_fold(0_i128, |v, &c| v.checked_mul(level)?.checked_add(c))
                .ok_or(ArithmeticLimit)?;
            let gaps = levels
                .iter()
                .enumerate()
                .filter(|&(j, _)| j != i)
                .try_fold(1_i128, |p, (_, &other)| p.checked_mul(level - other))
                .ok_or(ArithmeticLimit)?;
            let numerator = value.checked_neg().ok_or(ArithmeticLimit)?;
            if numerator.checked_rem(gaps) != Some(0) || numerator / gaps <= 0 {
                return Err(Count(i));
            }
            let count = numerator / gaps;
            connectors = connectors
                .checked_add(count / level + i128::from(count % level != 0))
                .ok_or(ArithmeticLimit)?;
            let fit = |v: i128| usize::try_from(v).map_err(|_| ArithmeticLimit);
            groups.push((fit(level)?, fit(count)?));
        }
        if center < connectors {
            return Err(Room);
        }
        let center_degree = usize::try_from(center).map_err(|_| ArithmeticLimit)?;
        // Connectors occupy center-neighbor slots. Full connectors carry no
        // leaves; only a level's last partial connector puts leaves on hubs.
        let mut nodes = center_degree.checked_add(1).ok_or(ArithmeticLimit)?;
        for &(level, count) in &groups {
            let rest = count % level;
            nodes = rest
                .checked_mul(level - rest)
                .and_then(|leaves| nodes.checked_add(count)?.checked_add(leaves))
                .ok_or(ArithmeticLimit)?;
        }
        Ok(Self {
            nodes,
            center_degree,
            groups,
        })
    }

    /// A star with `trace + 2` leaves for the larger root of x² − trace·x + 1.
    /// Returns `None` for trace below three or a vertex count exceeding `usize`.
    pub fn quadratic(trace: u32) -> Option<Self> {
        if trace < 3 {
            return None;
        }
        Self::from_levels(&[-i128::from(trace) - 2, 1], &[]).ok()
    }

    /// A tree for the largest root of x³ − t·x² + s·x − 1. Returns `None`
    /// unless 0 < s < t and s² ≥ 4t, or if the vertex count exceeds `usize`.
    /// The level search takes O(log s) integer comparisons.
    pub fn cubic(t: u32, s: u32) -> Option<Self> {
        let (t, s) = (i128::from(t), i128::from(s));
        if s >= t || s * s < 4 * t {
            return None;
        }
        // g is positive at the midpoint and has exactly one zero between
        // there and s+1. Products of three u32-scale differences fit in i128.
        let g = |y| (y - 4) * (y - s - 1) * (y - t - 1) - (t - s).pow(2);
        let (mut e, mut hi) = ((s + 5) / 2, s + 1);
        while hi - e > 1 {
            let mid = (hi + e) / 2;
            if g(mid) > 0 {
                e = mid;
            } else {
                hi = mid;
            }
        }
        let law = [
            -(t + s + 2).pow(2),
            t * s + 5 * (t + s) + 9,
            -(t + s + 6),
            1,
        ];
        Self::from_levels(&law, &[e, e + 1]).ok()
    }

    /// Number of vertices; compare with the caller's budget before drawing.
    pub fn node_count(&self) -> usize {
        self.nodes
    }

    /// The center hub's degree: its connectors, then its leaves.
    pub fn center_degree(&self) -> usize {
        self.center_degree
    }

    /// Each level with its number of hubs, in increasing level.
    pub fn groups(&self) -> &[(usize, usize)] {
        &self.groups
    }

    /// Each undirected edge once, as (parent, child), rooted at vertex zero.
    /// Children are numbered consecutively from one. The iterator owns a copy
    /// of the level groups: setup costs O(levels) time and storage, followed
    /// by amortized O(1) time per edge. The tree may be dropped after setup.
    ///
    /// ```
    /// use morph::experimental::star::StretchTree;
    /// let tree = StretchTree::quadratic(3).unwrap();
    /// assert_eq!(tree.node_count(), 6);
    /// assert!(tree.edges().eq((1..=5).map(|leaf| (0, leaf))));
    /// ```
    pub fn edges(&self) -> impl Iterator<Item = (usize, usize)> + use<> {
        let center = self.center_degree;
        let groups = self.groups.clone().into_iter().flat_map(|(level, count)| {
            (0..count)
                .step_by(level)
                .map(move |start| (level, level.min(count - start)))
        });
        let hubs = groups
            .enumerate()
            .flat_map(|(i, (level, k))| std::iter::repeat_n((i + 1, level - k), k));
        hub_edges(center, hubs)
    }
}

/// Both constructors number the center's neighbors first, then each hub
/// followed by its leaves. The constructors have checked the total size.
pub(super) fn hub_edges(
    center: usize,
    hubs: impl Iterator<Item = (usize, usize)>,
) -> impl Iterator<Item = (usize, usize)> {
    let mut last = center;
    let branches = hubs.flat_map(move |(connector, excess)| {
        let hub = last + 1;
        last = hub + excess;
        std::iter::once((connector, hub)).chain((1..=excess).map(move |i| (hub, hub + i)))
    });
    (1..=center).map(|child| (0, child)).chain(branches)
}

#[cfg(test)]
mod tests {
    use super::{LevelRefusal, StretchTree};
    use crate::experimental::cartan::Cartan;
    use crate::experimental::star::BranchTree;
    use crate::polynomial::exact_quotient;
    use std::{vec, vec::Vec};

    fn multiply(a: &[i128], b: &[i128]) -> Vec<i128> {
        let mut c = vec![0; a.len() + b.len() - 1];
        for (i, &x) in a.iter().enumerate() {
            for (j, &y) in b.iter().enumerate() {
                c[i + j] += x * y;
            }
        }
        c
    }

    /// (y − a)·∏_j(y − l_j) − Σ_i m_i·∏_{j≠i}(y − l_j), ascending.
    fn center_row(center: i128, groups: &[(i128, i128)]) -> Vec<i128> {
        let product = |skip: Option<usize>| {
            groups
                .iter()
                .enumerate()
                .filter(|&(j, _)| Some(j) != skip)
                .fold(vec![1], |p, (_, &(l, _))| multiply(&p, &[-l, 1]))
        };
        let mut row = multiply(&[-center, 1], &product(None));
        for (i, &(_, m)) in groups.iter().enumerate() {
            for (slot, c) in row.iter_mut().zip(product(Some(i))) {
                *slot -= m * c;
            }
        }
        row
    }

    fn adjacency(tree: &StretchTree) -> Vec<Vec<usize>> {
        let mut adjacency = vec![Vec::new(); tree.node_count()];
        for (id, (parent, child)) in tree.edges().enumerate() {
            assert_eq!(child, id + 1);
            assert!(parent < child);
            adjacency[parent].push(child);
            adjacency[child].push(parent);
        }
        adjacency
    }

    /// Read the tree back from its edges and certify it against `law`: one
    /// edge fewer than vertices and connected; the hubs two steps from the
    /// center sit on the tree's levels in its counts, each level read as
    /// degree plus connector siblings; and the branch certificate puts the
    /// top root of `law` at the top of the squared spectrum.
    fn certify(law: &[i128], tree: &StretchTree) {
        let adjacency = adjacency(tree);
        let n = adjacency.len();
        assert_eq!(adjacency.iter().map(Vec::len).sum::<usize>(), 2 * (n - 1));
        assert_eq!(adjacency[0].len(), tree.center_degree());
        let levels: Vec<i128> = tree.groups().iter().map(|&(l, _)| l as i128).collect();
        let mut counts = vec![0; levels.len()];
        for &connector in &adjacency[0] {
            let siblings = adjacency[connector].len() - 1;
            for &hub in adjacency[connector].iter().filter(|&&v| v != 0) {
                let level = (adjacency[hub].len() + siblings - 1) as i128;
                counts[levels.iter().position(|&l| l == level).unwrap()] += 1;
            }
        }
        assert!(tree.groups().iter().map(|&(_, m)| m).eq(counts));
        let branches = BranchTree::from_edges(tree.edges()).unwrap();
        assert_eq!(branches.carries(law), Ok(true), "{law:?}");
    }

    #[test]
    fn every_center_row_builds_back_its_own_certified_tree() {
        let mut built = 0;
        for mask in 0_u32..32 {
            let levels: Vec<i128> = (1..=5).filter(|l| mask >> (l - 1) & 1 == 1).collect();
            if levels.len() > 3 {
                continue;
            }
            for code in 0..3_i128.pow(levels.len() as u32) {
                let groups: Vec<(i128, i128)> = levels
                    .iter()
                    .enumerate()
                    .map(|(i, &l)| (l, code / 3_i128.pow(i as u32) % 3 + 1))
                    .collect();
                let connectors: i128 = groups.iter().map(|&(l, m)| (m + l - 1) / l).sum();
                for center in connectors..connectors + 3 {
                    let law = center_row(center, &groups);
                    let tree = StretchTree::from_levels(&law, &levels).unwrap();
                    assert_eq!(tree.center_degree() as i128, center);
                    assert!(
                        tree.groups()
                            .iter()
                            .map(|&(l, m)| (l as i128, m as i128))
                            .eq(groups.iter().copied())
                    );
                    certify(&law, &tree);
                    built += 1;
                }
            }
        }
        assert_eq!(built, 3 * (1 + 5 * 3 + 10 * 9 + 10 * 27));
    }

    #[test]
    fn the_named_stretches_have_their_level_trees() {
        let quadratic = StretchTree::quadratic(3).unwrap();
        certify(&[-5, 1], &quadratic);
        let cubic = StretchTree::cubic(6, 5).unwrap();
        assert_eq!(cubic.node_count(), 18);
        certify(&[-169, 94, -17, 1], &cubic);
        // The smallest Salem quartic: one hub of level 4 on a center of degree 1.
        let salem = StretchTree::from_levels(&[3, -5, 1], &[4]).unwrap();
        assert_eq!((salem.node_count(), salem.groups()), (6, &[(4, 1)][..]));
        certify(&[3, -5, 1], &salem);
        assert!(
            exact_quotient(&coxeter_law(&salem), &[1, -1, -1, -1, 1])
                .unwrap()
                .is_some()
        );
    }

    fn coxeter_law(tree: &StretchTree) -> Vec<i128> {
        let adjacency = adjacency(tree);
        let form = (0..adjacency.len())
            .map(|v| {
                (0..adjacency.len())
                    .map(|w| match () {
                        () if v == w => 2,
                        () if adjacency[v].contains(&w) => -1,
                        () => 0,
                    })
                    .collect()
            })
            .collect();
        Cartan::new(form)
            .unwrap()
            .coxeter_law()
            .unwrap()
            .into_iter()
            .map(i128::from)
            .collect()
    }

    #[test]
    fn a_hub_root_gives_real_expansion_only_above_four() {
        // For the star with y leaves, the hub lift is x²+(2-y)x+1.
        // All the other factors are x+1: no hidden expanding mode.
        for (y, lift) in [(1, [1, 1, 1]), (4, [1, -2, 1]), (5, [1, -3, 1])] {
            let tree = StretchTree::from_levels(&[-y, 1], &[]).unwrap();
            let full = (1..y).fold(lift.to_vec(), |p, _| multiply(&p, &[1, 1]));
            assert_eq!(coxeter_law(&tree), full);
        }
    }

    #[test]
    fn each_failing_condition_is_named() {
        use LevelRefusal::{ArithmeticLimit, Count, Degree, Levels, Room};
        let cases: [(&[i128], &[i128], LevelRefusal); 11] = [
            (&[1, 2], &[], Degree),
            (&[-5, 1], &[4], Degree),
            (&[], &[], Degree),
            (&[3, -5, 1], &[0], Levels),
            (&[-169, 94, -17, 1], &[6, 5], Levels),
            (&[-169, 94, -17, 1], &[5, 5], Levels),
            // 9/2 hubs at level 1; then −53 at level 10; then −1 at level 2.
            (&[-2, 20, -10, 1], &[1, 3], Count(0)),
            (&[3, -5, 1], &[10], Count(0)),
            (&[-19, 32, -13, 1], &[1, 2], Count(1)),
            // Five hubs at level 1 on a center of degree 0.
            (&[-5, -1, 1], &[1], Room),
            (&[i128::MIN, 1], &[], ArithmeticLimit),
        ];
        for (law, levels, refusal) in cases {
            assert_eq!(
                StretchTree::from_levels(law, levels),
                Err(refusal),
                "{law:?}"
            );
        }
        // A center of degree i128::MAX fits no vertex count.
        assert_eq!(
            StretchTree::from_levels(&[i128::MIN + 1, 1], &[]),
            Err(ArithmeticLimit)
        );
    }
}

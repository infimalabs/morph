//! Ordered generalized Cartan matrices and the exact Coxeter law of their
//! reflection product.
//!
//! A [`Cartan`] matrix has 2 on the diagonal, entries at most 0 off it, and
//! `a_ij = 0` exactly when `a_ji = 0`. It need not be symmetrizable. On root
//! coordinates the reflection `s_i` subtracts `(A w)_i` from `w_i`. The Coxeter
//! element is `C = s_0 s_1 ⋯ s_(n−1)` acting on column vectors, so the last
//! reflection acts first. Splitting `A = U + L` into unitriangular halves gives
//! `det(xI − C) = det(xU + L)`. Reversing the order, as in
//! [`Cartan::reversed`], gives `C⁻¹` up to conjugacy, so the law comes back
//! with its coefficients reversed. Every other order is a relabelling of the
//! nodes.
//!
//! Integer operations check `i128` intermediates and the declared result
//! width. [`characteristic_wide`] keeps both the matrix and its law in `i128`.
//!
//! ```
//! use morph::experimental::cartan::Cartan;
//!
//! // E8: the rank-eight rung of the ladder, cyclotomic with determinant 1.
//! let e8 = Cartan::e_series(8).unwrap();
//! assert_eq!(e8.determinant(), Some(1));
//! assert_eq!(e8.coxeter_law().unwrap(), [1, 1, 0, -1, -1, -1, 0, 1, 1]);
//!
//! // A five-node diagram that is not symmetrizable: its law carries the
//! // sign-reflected plastic cubic x³ − x + 1.
//! let a = Cartan::new(vec![
//!     vec![2, -1, -3, 0, -3],
//!     vec![-1, 2, 0, -1, -2],
//!     vec![-1, 0, 2, -3, 0],
//!     vec![0, -1, -3, 2, 0],
//!     vec![-1, -1, 0, 0, 2],
//! ])
//! .unwrap();
//! // (x³ − x + 1)(x² − 16x + 1)
//! assert_eq!(a.coxeter_law().unwrap(), [1, -17, 17, 0, -16, 1]);
//! ```

use std::{vec, vec::Vec};

/// A square generalized Cartan matrix whose node order fixes the reflection
/// product.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cartan {
    rows: Vec<Vec<i64>>,
}

/// Why a forest's squared-variable adjacency polynomial is unavailable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SquaredLawError {
    /// The diagram contains a cycle or a nonsimple bond.
    NotSimplyLacedForest,
    /// A signed matching count does not fit in `i128`.
    ArithmeticLimit,
}

impl Cartan {
    /// Accept a nonempty square matrix with 2 on the diagonal, entries at
    /// most 0 off it, and a symmetric zero pattern; otherwise `None`.
    pub fn new(rows: Vec<Vec<i64>>) -> Option<Self> {
        let n = rows.len();
        let valid = n > 0
            && rows.iter().all(|row| row.len() == n)
            && (0..n).all(|i| {
                rows[i][i] == 2
                    && (0..n)
                        .filter(|&j| j != i)
                        .all(|j| rows[i][j] <= 0 && (rows[i][j] == 0) == (rows[j][i] == 0))
            });
        valid.then_some(Self { rows })
    }

    /// The `E_n` diagram in the labelling of
    /// [`reflections`](super::reflections), whose neighbours it reuses; rank 3
    /// is `A₂ × A₁`. `None` below rank 3 or if the dense size is
    /// unrepresentable.
    pub fn e_series(rank: usize) -> Option<Self> {
        if rank < 3 {
            return None;
        }
        let edges = (0..rank).flat_map(move |i| {
            super::reflections::neighbors(rank, i)
                .filter(move |&j| j > i)
                .map(move |j| (i, j))
        });
        Self::simply_laced(rank, edges)
    }

    /// The star with centre 0 and three arms of `arms[k]` further nodes,
    /// numbered outward one arm after another. `T(1, 2, c)` is `E_(c+4)` up
    /// to relabelling. `None` if the rank or dense size is unrepresentable.
    pub fn star(arms: [usize; 3]) -> Option<Self> {
        let rank = arms
            .iter()
            .try_fold(1usize, |total, &arm| total.checked_add(arm))?;
        let mut start = 1;
        let edges = arms.into_iter().flat_map(|length| {
            let first = start;
            start += length; // bounded by the checked rank
            (first..start).map(move |i| (if i == first { 0 } else { i - 1 }, i))
        });
        Self::simply_laced(rank, edges)
    }

    /// `ends` affine `E_8` diagrams, each [`Cartan::star`]`([1, 2, 5])`
    /// numbered nine at a time, with every long tip joined to one shared node
    /// numbered last. One end is `E_10` up to relabelling. `None` for no ends
    /// or an unrepresentable size.
    pub fn affine_e8_ends(ends: usize) -> Option<Self> {
        let affine = Self::star([1, 2, 5])?;
        let shared = ends.checked_mul(9).filter(|&n| n > 0)?;
        let block: Vec<(usize, usize)> = (0..9)
            .flat_map(|i| (i + 1..9).map(move |j| (i, j)))
            .filter(|&(i, j)| affine.rows[i][j] != 0)
            .collect();
        let edges = (0..ends).flat_map(|b| {
            let at = 9 * b;
            block
                .iter()
                .map(move |&(i, j)| (at + i, at + j))
                .chain([(at + 8, shared)])
        });
        Self::simply_laced(shared.checked_add(1)?, edges)
    }

    fn simply_laced(rank: usize, edges: impl IntoIterator<Item = (usize, usize)>) -> Option<Self> {
        // Reject impossible dense dimensions before allocating even one row.
        // Representable dimensions still require sufficient system memory.
        core::alloc::Layout::array::<i64>(rank.checked_mul(rank)?).ok()?;
        let mut rows = vec![vec![0; rank]; rank];
        for (i, row) in rows.iter_mut().enumerate() {
            row[i] = 2;
        }
        for (i, j) in edges {
            (rows[i][j], rows[j][i]) = (-1, -1);
        }
        Some(Self { rows })
    }

    /// The number of nodes.
    pub fn rank(&self) -> usize {
        self.rows.len()
    }

    /// The rows, in reflection order.
    pub fn rows(&self) -> &[Vec<i64>] {
        &self.rows
    }

    /// The same diagram with its nodes numbered backwards, so the reflection
    /// product runs in the opposite order.
    pub fn reversed(&self) -> Self {
        let rows = self
            .rows
            .iter()
            .rev()
            .map(|row| row.iter().rev().copied().collect())
            .collect();
        Self { rows }
    }

    /// The exact determinant of the matrix.
    pub fn determinant(&self) -> Option<i64> {
        determinant(&self.rows)
    }

    /// The exact rank of the matrix. On a symmetric diagram it is the rank of
    /// the form the reflections keep, so [`Cartan::rank`] minus it counts the
    /// radical: directions every root pairs to zero. `None` on overflow.
    pub fn form_rank(&self) -> Option<usize> {
        Some(super::bridge::smith(self.rank(), &self.rows)?.rank())
    }

    /// The dimension spanned by one node's root under every power of the
    /// lap. Stop at the first dependence: the lap then takes each basis
    /// vector into the span, so no later power can enlarge it. `None` for
    /// no such node or overflow before the dimension is known.
    pub fn orbit_span(&self, node: usize) -> Option<usize> {
        let n = self.rank();
        if node >= n {
            return None;
        }
        let mut w: Vec<i64> = (0..n).map(|i| i64::from(i == node)).collect();
        let mut basis: Vec<(usize, Vec<i128>)> = Vec::new();
        loop {
            // Bareiss, one new row at a time. Pivot columns follow discovery
            // order, not node order. Each entry is a minor, so division by
            // the preceding pivot is exact even when the new lead is zero.
            let mut row: Vec<_> = w.iter().copied().map(i128::from).collect();
            let mut previous = 1;
            for (column, pivot) in &basis {
                let (lead, scale) = (row[*column], pivot[*column]);
                if lead == 0 && scale == previous {
                    continue;
                }
                row[*column] = 0;
                for (i, (x, &y)) in row.iter_mut().zip(pivot).enumerate() {
                    if i == *column {
                        continue;
                    }
                    *x = x
                        .checked_mul(scale)?
                        .checked_sub(lead.checked_mul(y)?)?
                        .checked_div(previous)?;
                }
                previous = scale;
            }
            let Some(column) = row.iter().position(|&x| x != 0) else {
                return Some(basis.len());
            };
            if basis.len() + 1 == n {
                return Some(n);
            }
            basis.push((column, row));
            self.lap(&mut w)?;
        }
    }

    /// An integer basis of the vectors every row pairs to zero. On a
    /// symmetric diagram it spans the radical of the form; an affine diagram
    /// has one, its null root up to sign. `None` on overflow.
    pub fn radical(&self) -> Option<Vec<Vec<i64>>> {
        let n = self.rank();
        let rows = self
            .rows
            .iter()
            .map(|row| row.iter().map(|&a| i128::from(a)).collect());
        let (smith, bases) = super::bridge::smith_bases(rows.collect(), n)?;
        bases.columns[smith.rank()..]
            .iter()
            .map(|v| v.iter().map(|&x| i64::try_from(x).ok()).collect())
            .collect()
    }

    /// The scalar returns `−(v, Tⁿ v)` of root coordinates `v` under the lap
    /// `T`, for `n` from 1 to `count`, paired by this matrix: on a symmetric
    /// diagram with `v` null, the readings
    /// [`cusp_pivots`](crate::experimental::rank::cusp_pivots) takes. `None`
    /// for a wrong length or on overflow.
    pub fn returns(&self, v: &[i64], count: usize) -> Option<Vec<i128>> {
        let mut w = v.to_vec();
        (0..count)
            .map(|_| {
                self.lap(&mut w)?;
                let wide: Vec<i128> = w.iter().map(|&x| i128::from(x)).collect();
                self.rows.iter().zip(v).try_fold(0i128, |sum, (row, &a)| {
                    sum.checked_sub(i128::from(a).checked_mul(dot(row, &wide)?)?)
                })
            })
            .collect()
    }

    /// The matrix of `s_0 s_1 ⋯ s_(n−1)` on root coordinates, the last
    /// reflection applied first.
    pub fn coxeter_element(&self) -> Option<Vec<Vec<i64>>> {
        let n = self.rank();
        let mut element = vec![vec![0; n]; n];
        for k in 0..n {
            let mut w: Vec<i128> = (0..n).map(|i| i128::from(i == k)).collect();
            for i in (0..n).rev() {
                let pairing = dot(&self.rows[i], &w)?;
                w[i] = w[i].checked_sub(pairing)?;
            }
            for (row, value) in element.iter_mut().zip(w) {
                row[k] = i64::try_from(value).ok()?;
            }
        }
        Some(element)
    }

    /// Return `Q`, lowest power first, where `det(zI − A) = z^(n mod 2) Q(z²)`
    /// for the adjacency matrix `A` of a simply laced forest on `n` vertices.
    /// The coefficient of degree `n/2 − k` (integer division) is `(-1)^k`
    /// times the number of `k`-edge matchings. Zero roots are retained.
    pub fn squared_law(&self) -> Result<Vec<i128>, SquaredLawError> {
        let (order, parent) = self
            .forest_order()
            .ok_or(SquaredLawError::NotSimplyLacedForest)?;
        let mut law = matching_law(
            &order,
            &parent,
            &[1],
            |a, b| crate::polynomial::product(a, b).ok(),
            i128::checked_sub,
        )
        .ok_or(SquaredLawError::ArithmeticLimit)?;
        law.resize(self.rank() / 2 + 1, 0);
        law.reverse();
        Ok(law)
    }

    /// `det(xI − C)` for the Coxeter element `C`, lowest power first.
    /// For rank `n`, entries `1` and `n−1` are the coefficients of `x` and
    /// `x^(n−1)` respectively (they coincide for rank two).
    /// On a simply laced forest, multiply the edge-matching laws of its trees.
    pub fn coxeter_law(&self) -> Option<Vec<i64>> {
        if let Some((order, parent)) = self.forest_order() {
            let checked = |a: &[i128], b: &[i128]| crate::polynomial::product(a, b).ok();
            if let Some(law) = matching_law(&order, &parent, &[1, 1], checked, i128::checked_sub) {
                return law.into_iter().map(|c| i64::try_from(c).ok()).collect();
            }
            // An intermediate product left i128 before cancellation. Every
            // i64 is its own residue modulo 2^128, so a residue outside i64
            // proves the law cannot fit; otherwise the matrix route decides.
            let wrapping_minus = |a: i128, b: i128| Some(a.wrapping_sub(b));
            if matching_law(&order, &parent, &[1, 1], wrapping_product, wrapping_minus)
                .is_some_and(|law| law.into_iter().any(|c| i64::try_from(c).is_err()))
            {
                return None;
            }
        }
        characteristic(&self.coxeter_element()?)
    }

    // Breadth-first order of a simply laced forest, one tree after another,
    // with parents; each tree's root is its own parent.
    fn forest_order(&self) -> Option<(Vec<usize>, Vec<usize>)> {
        let n = self.rank();
        let mut parent = vec![usize::MAX; n];
        let mut order = Vec::with_capacity(n);
        for root in 0..n {
            if parent[root] != usize::MAX {
                continue;
            }
            let mut i = order.len();
            order.push(root);
            parent[root] = root;
            while let Some(&v) = order.get(i) {
                for (u, &weight) in self.rows[v].iter().enumerate() {
                    if u == v || weight == 0 {
                        continue;
                    }
                    if weight != -1 {
                        return None;
                    }
                    if u != parent[v] {
                        if parent[u] != usize::MAX {
                            return None;
                        }
                        parent[u] = v;
                        order.push(u);
                    }
                }
                i += 1;
            }
        }
        Some((order, parent))
    }

    /// Reflect root coordinates `w` in `node`, in place: `w_node` loses
    /// `(A w)_node`. `None`, leaving `w` as it was, if `w` has the wrong
    /// length, there is no such node, or the coordinate would leave `i64`.
    /// On [`Cartan::e_series`] this is
    /// [`reflections::reflect`](super::reflections::reflect), which needs no
    /// matrix.
    pub fn reflect(&self, w: &mut [i64], node: usize) -> Option<()> {
        if w.len() != self.rank() {
            return None;
        }
        let pairing = self
            .rows
            .get(node)?
            .iter()
            .zip(&*w)
            .try_fold(0i128, |total, (&a, &x)| {
                total.checked_add(i128::from(a) * i128::from(x))
            })?;
        w[node] = i64::try_from(i128::from(w[node]).checked_sub(pairing)?).ok()?;
        Some(())
    }

    /// Reflect in every node `keep` accepts, the highest first. `None`
    /// leaves `w` as it was.
    fn sweep(&self, w: &mut [i64], keep: impl Fn(usize) -> bool) -> Option<()> {
        if w.len() != self.rank() {
            return None;
        }
        for i in (0..self.rank()).rev().filter(|&i| keep(i)) {
            if self.reflect(w, i).is_none() {
                // A reflection undoes itself, so the ones already applied
                // return `w` exactly, through values it has already held.
                for j in (i + 1..self.rank()).filter(|&j| keep(j)) {
                    self.reflect(w, j)?;
                }
                return None;
            }
        }
        Some(())
    }

    /// Apply the Coxeter element to root coordinates `w` in place: `s_(n−1)`
    /// first and `s_0` last, the product [`Self::coxeter_element`] holds as
    /// a matrix. `None`, leaving `w` as it was, if `w` has the wrong length
    /// or a coordinate would leave `i64`.
    pub fn lap(&self, w: &mut [i64]) -> Option<()> {
        self.sweep(w, |_| true)
    }
}

// D counts all matchings, E those not using the subtree root. When joining a
// child, either leave its joining edge unused or use it (weight −x), freeing
// both endpoints first. Unmatched vertices weigh 1 for signed matching counts
// and 1+x for the Coxeter determinant.
fn matching_law(
    order: &[usize],
    parent: &[usize],
    vertex: &[i128],
    product: impl Fn(&[i128], &[i128]) -> Option<Vec<i128>>,
    minus: impl Fn(i128, i128) -> Option<i128>,
) -> Option<Vec<i128>> {
    let mut parts = vec![(vertex.to_vec(), vec![1]); order.len()];
    let mut law: Option<Vec<i128>> = None;
    for &v in order.iter().rev() {
        let (child, deleted) = core::mem::take(&mut parts[v]);
        if v == parent[v] {
            // Distinct components share no edge: their determinants multiply.
            law = Some(match law {
                None => child,
                Some(previous) => product(&previous, &child)?,
            });
            continue;
        }
        let (d, e) = &mut parts[parent[v]];
        let mut joined = product(d, &child)?;
        let edge = product(e, &deleted)?;
        if edge.len() >= joined.len() {
            joined.resize(edge.len() + 1, 0);
        }
        for (slot, matched) in joined[1..].iter_mut().zip(edge) {
            *slot = minus(*slot, matched)?;
        }
        *e = product(e, &child)?;
        *d = joined;
    }
    law
}

// The product modulo 2^128. Leading coefficients here are 1, so nothing trims.
fn wrapping_product(a: &[i128], b: &[i128]) -> Option<Vec<i128>> {
    let mut out = vec![0_i128; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            out[i + j] = out[i + j].wrapping_add(x.wrapping_mul(y));
        }
    }
    Some(out)
}

/// Rounds of the Perron iteration at most; a long arm's top adjacency
/// values crowd together, so it converges slowly there.
const ROUNDS: usize = 200_000;

/// What one lap of a mirror pair does to its plane, in the words of
/// [`Regime`](super::star::Regime).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lap {
    /// Turns the plane by this angle in radians, `2·acos(μ/2)`, at most `π`;
    /// divide by `2π` for the fraction of a turn.
    Rotates(f64),
    /// Slides the plane along `b = c`: `μ = 2`.
    Balances,
    /// Stretches the plane by this factor `λ > 1`, where `λ + 1/λ = μ² − 2`.
    Grows(f64),
}

/// Largest absolute row sum of `2I − A`.
fn adjacency_norm(cartan: &Cartan) -> f64 {
    let rows = cartan.rows.iter().enumerate();
    rows.map(|(i, row)| {
        let off = row.iter().enumerate().filter(|&(j, _)| j != i);
        off.map(|(_, &x)| (x as f64).abs()).sum()
    })
    .fold(0.0, f64::max)
}

/// The plane values [`Mirrors::planes`] cannot tell from zero, and
/// [`Mirrors::lap`] from two: `max(1e-9, n · ε · ‖2I − A‖∞)`.
fn resolution(cartan: &Cartan) -> f64 {
    (cartan.rank() as f64 * adjacency_norm(cartan) * f64::EPSILON).max(1e-9)
}

/// The two mirrors of a connected diagram whose nodes split into two
/// classes, black and white, with no edge inside either. Reflections of one
/// class commute, so each half-lap, the product over one class, is an
/// involution, and white then black is the Coxeter element of the order that
/// lists the black nodes first. On a tree every order gives one law, so this
/// has the law of [`Cartan::lap`]; around a cycle the order can change it.
///
/// Let `μ` be an adjacency value of `N = 2I − A` and `p` a vector with
/// `Nᵀp = μp`. Read root coordinates `w` as `b = Σ p_i w_i` over
/// black nodes and `c` over white. The black half-lap takes `[b, c]` to
/// `[μc − b, c]` and the white to `[b, μb − c]`: two mirrors of one plane,
/// both keeping `b² + c² − μbc`. Their product turns the plane by
/// `2·acos(μ/2)` while `μ < 2`, slides it along `b = c` at `μ = 2`, and
/// stretches it by `λ`, where `λ + 1/λ = μ² − 2`, above.
#[derive(Clone, Debug)]
pub struct Mirrors<'a> {
    cartan: &'a Cartan,
    black: Vec<bool>,
    value: f64,
    weights: Vec<f64>,
}

/// Two-color the whole diagram, with node zero black.
fn bipartition(cartan: &Cartan) -> Option<Vec<bool>> {
    let mut colour = vec![None; cartan.rank()];
    colour[0] = Some(true);
    let mut reached = vec![0];
    while let Some(i) = reached.pop() {
        for (j, &a) in cartan.rows[i].iter().enumerate() {
            if j == i || a == 0 {
                continue;
            }
            if colour[j].is_none() {
                colour[j] = colour[i].map(|black| !black);
                reached.push(j);
            } else if colour[j] == colour[i] {
                return None;
            }
        }
    }
    colour.into_iter().collect()
}

impl<'a> Mirrors<'a> {
    /// The mirrors of `cartan`, node 0 black. `None` if the diagram is not
    /// connected or has an odd cycle. The value and weights are float
    /// estimates of the exact Perron value and vector. If the iteration
    /// reaches its round limit, the last estimate is returned.
    pub fn of(cartan: &'a Cartan) -> Option<Self> {
        let n = cartan.rank();
        let black = bipartition(cartan)?;
        // Power iteration on I + Nᵀ, whose top value is simple: the shift
        // parts μ from the −μ a two-class diagram pairs it with. The weights
        // sum to one, so the sum of Nᵀp is the value.
        let mut weights = vec![1.0 / n as f64; n];
        let mut grown = vec![0.0; n];
        let mut value = 0.0;
        for _ in 0..ROUNDS {
            for (j, slot) in grown.iter_mut().enumerate() {
                *slot = (0..n)
                    .filter(|&i| i != j)
                    .map(|i| -(cartan.rows[i][j] as f64) * weights[i])
                    .sum();
            }
            value = grown.iter().sum();
            let mut moved = 0.0f64;
            for (weight, grown) in weights.iter_mut().zip(&grown) {
                let mixed = (*weight + grown) / (1.0 + value);
                moved = moved.max((mixed - *weight).abs());
                *weight = mixed;
            }
            if moved < 1e-16 {
                break;
            }
        }
        Some(Self {
            cartan,
            black,
            value,
            weights,
        })
    }

    /// The planes with numerically positive adjacency value, largest first.
    /// The diagram must be symmetric, connected and bipartite. Each returned
    /// vector has absolute weights summing to one, with a largest entry
    /// positive. At a repeated value the basis is not unique.
    ///
    /// These are Jacobi estimates, not certified spectral bounds. Values at
    /// or below `max(1e-9, n · ε · ‖2I − A‖∞)` are not resolved as positive;
    /// a singleton therefore returns an empty list. Returns `None` also if
    /// the rotations do not settle in 64 sweeps.
    ///
    /// ```
    /// use morph::experimental::cartan::{Cartan, Lap, Mirrors};
    ///
    /// let e10 = Cartan::star([1, 2, 6]).unwrap();
    /// let planes = Mirrors::planes(&e10).unwrap();
    /// assert_eq!(planes.len(), 5);
    /// let Lap::Grows(stretch) = planes[0].lap() else { panic!() };
    /// assert!((stretch - 1.176_280_818).abs() < 1e-8);
    /// assert!(planes[1..].iter().all(|plane| matches!(plane.lap(), Lap::Rotates(_))));
    /// ```
    pub fn planes(cartan: &'a Cartan) -> Option<Vec<Self>> {
        let n = cartan.rank();
        let rows = &cartan.rows;
        if (0..n).any(|i| (0..i).any(|j| rows[i][j] != rows[j][i])) {
            return None;
        }
        let black = bipartition(cartan)?;
        let mut a: Vec<Vec<_>> = rows
            .iter()
            .enumerate()
            .map(|(i, row)| {
                row.iter()
                    .enumerate()
                    .map(|(j, &x)| if i == j { 0.0 } else { -(x as f64) })
                    .collect()
            })
            .collect();
        let mut vectors: Vec<Vec<_>> = (0..n)
            .map(|i| (0..n).map(|j| f64::from(i == j)).collect())
            .collect();
        let tolerance = adjacency_norm(cartan) * f64::EPSILON;
        for _ in 0..64 {
            let mut rotated = false;
            for q in 1..n {
                for p in 0..q {
                    let pivot = a[p][q];
                    if pivot.abs() <= tolerance {
                        continue;
                    }
                    rotated = true;
                    let lean = (a[q][q] - a[p][p]) / (2.0 * pivot);
                    let t = lean.signum() / (lean.abs() + lean.hypot(1.0));
                    let c = 1.0 / t.hypot(1.0);
                    let s = t * c;
                    let rotate = |x: f64, y: f64| (c * x - s * y, s * x + c * y);
                    // Only the upper triangle is live. Visit each pair
                    // touching p and q once, on either side of the diagonal.
                    let (before, rest) = a.split_at_mut(p);
                    for row in before {
                        (row[p], row[q]) = rotate(row[p], row[q]);
                    }
                    let (p_row, rest) = rest.split_first_mut()?;
                    let (between, rest) = rest.split_at_mut(q - p - 1);
                    let q_row = &mut rest[0];
                    for (x, row) in p_row[p + 1..q].iter_mut().zip(between) {
                        (*x, row[q]) = rotate(*x, row[q]);
                    }
                    for (x, y) in p_row[q + 1..].iter_mut().zip(&mut q_row[q + 1..]) {
                        (*x, *y) = rotate(*x, *y);
                    }
                    p_row[p] -= t * pivot;
                    q_row[q] += t * pivot;
                    p_row[q] = 0.0;
                    let (lo, hi) = vectors.split_at_mut(q);
                    for (x, y) in lo[p].iter_mut().zip(&mut hi[0]) {
                        (*x, *y) = rotate(*x, *y);
                    }
                }
            }
            if !rotated {
                let cutoff = resolution(cartan);
                let mut planes = Vec::new();
                for (i, mut weights) in vectors.into_iter().enumerate() {
                    let value = a[i][i];
                    if value <= cutoff {
                        continue;
                    }
                    let sum: f64 = weights.iter().map(|x| x.abs()).sum();
                    let peak = weights.iter().copied().fold(0.0_f64, |largest, x| {
                        if x.abs() > largest.abs() { x } else { largest }
                    });
                    let scale = peak.signum() / sum;
                    weights.iter_mut().for_each(|x| *x *= scale);
                    planes.push(Self {
                        cartan,
                        black: black.clone(),
                        value,
                        weights,
                    });
                }
                planes.sort_by(|a, b| b.value.total_cmp(&a.value));
                return Some(planes);
            }
        }
        None
    }

    /// This plane's estimated adjacency value `μ`.
    pub fn value(&self) -> f64 {
        self.value
    }

    /// What a lap does to this plane, read from [`Self::value`] and with
    /// its estimate status. A value within [`Self::planes`]'s cutoff of two
    /// reads as balanced.
    pub fn lap(&self) -> Lap {
        let mu = self.value;
        if (mu - 2.0).abs() <= resolution(self.cartan) {
            Lap::Balances
        } else if mu < 2.0 {
            Lap::Rotates(2.0 * (mu / 2.0).acos())
        } else {
            // r + 1/r = μ, so r² + 1/r² = μ² − 2, without the cancellation
            // of solving for λ from μ² − 2 directly.
            let r = (mu + (mu * mu - 4.0).sqrt()) / 2.0;
            Lap::Grows(r * r)
        }
    }

    /// This plane's weights, normalized to unit sum of absolute values.
    pub fn weights(&self) -> &[f64] {
        &self.weights
    }

    /// Whether each node is black.
    pub fn black(&self) -> &[bool] {
        &self.black
    }

    /// Reflect `w` in every node of one class, in place. `None`, leaving `w`
    /// as it was, if `w` has the wrong length or a coordinate would leave
    /// `i64`.
    pub fn half(&self, w: &mut [i64], black: bool) -> Option<()> {
        self.cartan.sweep(w, |node| self.black[node] == black)
    }

    /// The reading `[b, c]` of `w`: its weighted sums over the black and
    /// the white nodes. `None` if `w` has the wrong length.
    pub fn read(&self, w: &[i64]) -> Option<[f64; 2]> {
        if w.len() != self.weights.len() {
            return None;
        }
        let mut reading = [0.0; 2];
        for ((&x, weight), &black) in w.iter().zip(&self.weights).zip(&self.black) {
            reading[usize::from(!black)] += weight * x as f64;
        }
        Some(reading)
    }
}

/// The exact determinant of a square integer matrix by fraction-free
/// (Bareiss) elimination. `None` for a ragged matrix or on overflow; the empty
/// matrix has determinant 1.
pub fn determinant(m: &[Vec<i64>]) -> Option<i64> {
    i64::try_from(crate::determinant_in_place(&mut widen(m)?)?).ok()
}

/// `det(xI − m)` of a square integer matrix, lowest power first, by
/// Faddeev–LeVerrier: the `k`th trace is divisible by `k`, so every step stays
/// in integers. `None` for a ragged matrix or on overflow.
pub fn characteristic(m: &[Vec<i64>]) -> Option<Vec<i64>> {
    leverrier(m)
}

/// Like [`characteristic`], with `i128` entries and coefficients. The law
/// feeds [`super::rank::next_word_wide`] directly. Returns `None` for a
/// nonsquare matrix or if any product, partial sum or coefficient overflows,
/// even if later terms would cancel it. The empty matrix has law `[1]`.
pub fn characteristic_wide(m: &[Vec<i128>]) -> Option<Vec<i128>> {
    leverrier(m)
}

fn leverrier<T: Copy + Into<i128> + TryFrom<i128>>(m: &[Vec<T>]) -> Option<Vec<T>> {
    let n = m.len();
    if m.iter().any(|row| row.len() != n) {
        return None;
    }
    let mut law = vec![T::try_from(1).ok()?; n + 1];
    if n == 0 {
        return Some(law);
    }

    // Start with M itself. At order k, c_k = −tr(M B_{k−1})/k,
    // where B₀ = I and B_k = M B_{k−1} + c_k I.
    let trace = (0..n).try_fold(0i128, |sum, i| sum.checked_add(m[i][i].into()))?;
    law[n - 1] = T::try_from(trace.checked_neg()?).ok()?;
    if n == 1 {
        return Some(law);
    }

    // Left multiplication acts on each column independently. Keep just
    // one spare column, and compute only the diagonal in the final round.
    let mut columns: Vec<Vec<i128>> = (0..n)
        .map(|j| m.iter().map(|row| row[j].into()).collect())
        .collect();
    let mut spare = Vec::with_capacity(if n > 2 { n } else { 0 });
    for k in 2..=n {
        let mut trace = 0i128;
        for (j, column) in columns.iter_mut().enumerate() {
            column[j] = column[j].checked_add(law[n + 1 - k].into())?;
            let diagonal = if k == n {
                dot(&m[j], column)?
            } else {
                for row in m {
                    spare.push(dot(row, column)?);
                }
                core::mem::swap(column, &mut spare);
                spare.clear();
                column[j]
            };
            trace = trace.checked_add(diagonal)?;
        }
        law[n - k] = T::try_from((trace / k as i128).checked_neg()?).ok()?;
    }
    Some(law)
}

fn widen(m: &[Vec<i64>]) -> Option<Vec<Vec<i128>>> {
    let n = m.len();
    m.iter()
        .map(|row| (row.len() == n).then(|| row.iter().map(|&x| i128::from(x)).collect()))
        .collect()
}

fn dot<T: Copy + Into<i128>>(row: &[T], w: &[i128]) -> Option<i128> {
    row.iter().zip(w).try_fold(0i128, |total, (&a, &x)| {
        total.checked_add(a.into().checked_mul(x)?)
    })
}

#[cfg(test)]
mod tips;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod contacts;

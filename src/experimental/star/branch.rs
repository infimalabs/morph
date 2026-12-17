use super::{Reading, sieve};
use crate::polynomial::{
    Error, add, div_rem, gcd_counted, mul,
    sturm::{self, at},
    sub, trim,
};
use std::{vec, vec::Vec};

/// A tree rooted at vertex zero, the center, with repeated branches stored
/// once. A branch is a neighbor of the center with everything below it; a
/// neighbor with nothing below it is a leaf. [`carries`](Self::carries)
/// decides exactly whether a law's largest root is the largest eigenvalue of
/// the squared adjacency, so every construction of a stretch tree here is a
/// menu of branches checked by that one certificate.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BranchTree {
    nodes: usize,
    pub(super) leaves: usize,
    // Each copy uses local parent labels, with zero denoting the center.
    pub(super) branches: Vec<(usize, Vec<usize>)>,
}

/// Why a branch search did not return a certificate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BranchRefusal {
    /// Expected ascending coefficients of a monic cubic with three distinct nonnegative roots.
    Law,
    /// No proposed tree within the branch bound passed the exact certificate.
    NoWitness,
    /// A coefficient, vertex count or exact intermediate exceeded the available integer range.
    ArithmeticLimit,
}

impl From<Error> for BranchRefusal {
    fn from(_: Error) -> Self {
        Self::ArithmeticLimit
    }
}

impl BranchTree {
    /// The tree with these undirected edges on the vertices `0..n`, rooted at
    /// vertex zero, or `None` unless they form a tree. Equal branches in the
    /// same vertex order are stored once, so [`edges`](Self::edges) may number
    /// the vertices differently.
    pub fn from_edges(edges: impl IntoIterator<Item = (usize, usize)>) -> Option<Self> {
        let mut adjacency = vec![Vec::new()];
        let mut count = 0_usize;
        for (a, b) in edges {
            let n = a.max(b).checked_add(1)?;
            if adjacency.len() < n {
                adjacency.resize_with(n, Vec::new);
            }
            adjacency[a].push(b);
            adjacency[b].push(a);
            count += 1;
        }
        let nodes = adjacency.len();
        if count + 1 != nodes {
            return None;
        }
        let mut seen = vec![false; nodes];
        seen[0] = true;
        let (mut leaves, mut kinds) = (0, Vec::new());
        for &first in &adjacency[0] {
            if seen[first] {
                return None;
            }
            seen[first] = true;
            // Preorder labels: every vertex follows its parent.
            let mut parents = Vec::new();
            let mut stack = vec![(first, 0)];
            while let Some((v, parent)) = stack.pop() {
                parents.push(parent);
                let label = parents.len();
                for &w in adjacency[v].iter().rev() {
                    if !seen[w] {
                        seen[w] = true;
                        stack.push((w, label));
                    }
                }
            }
            if parents.len() == 1 {
                leaves += 1;
            } else {
                kinds.push((1, parents));
            }
        }
        // n − 1 edges reaching every vertex form a tree.
        if seen.contains(&false) {
            return None;
        }
        Some(Self::from_branches(leaves, kinds))
    }

    /// The center with `leaves` leaves and these (copies, parents) branches,
    /// sorted with equal parents merged so that equal trees compare equal.
    pub(super) fn from_branches(leaves: usize, mut kinds: Vec<(usize, Vec<usize>)>) -> Self {
        kinds.sort_unstable_by(|a, b| a.1.cmp(&b.1));
        let mut branches: Vec<(usize, Vec<usize>)> = Vec::new();
        for (count, parents) in kinds {
            match branches.last_mut() {
                Some((copies, last)) if *last == parents => *copies += count,
                _ => branches.push((count, parents)),
            }
        }
        let nodes = 1 + leaves + branches.iter().map(|(k, p)| k * p.len()).sum::<usize>();
        Self {
            nodes,
            leaves,
            branches,
        }
    }

    /// Search centers with leaves and one or two kinds of branch, each of at
    /// most `branch_nodes` vertices (including its connector). Returns the
    /// fewest vertices among the proposals that [`carries`](Self::carries)
    /// certifies. Floating-point screening proposes and can miss a tree;
    /// `NoWitness` proves no impossibility. Menu size grows rapidly with the
    /// branch bound. No global minimality is claimed.
    pub fn from_cubic(law: &[i128], branch_nodes: usize) -> Result<Self, BranchRefusal> {
        let &[c, b, a, 1] = law else {
            return Err(BranchRefusal::Law);
        };
        if c > 0 || b < 0 || a >= 0 {
            return Err(BranchRefusal::Law);
        }
        // Alternating signs exclude negative roots. Positive discriminant
        // ensures the three embeddings used by the proposal are real and distinct.
        let cube = |x| mul(mul(x, x)?, x);
        let ab = mul(a, b)?;
        let mixed = mul(ab, add(ab, mul(18, c)?)?)?;
        let cubes = add(cube(b)?, mul(cube(a)?, c)?)?;
        let disc = sub(sub(mixed, mul(4, cubes)?)?, mul(27, mul(c, c)?)?)?;
        if disc <= 0 {
            return Err(BranchRefusal::Law);
        }
        let roots = real_roots(law);
        let menu = branch_menu(roots, branch_nodes);
        center_pair(roots, &menu, law)?.ok_or(BranchRefusal::NoWitness)
    }

    /// Whether the largest real root θ of the monic `law` is the largest
    /// eigenvalue of the squared adjacency, decided exactly.
    ///
    /// Put y on the diagonal at the center's color class, 1 at the other
    /// class and −1 on each edge. By the Schur complement this matrix is
    /// singular at y > 0 exactly when y is an eigenvalue of A². Eliminating
    /// each vertex into its parent from the leaves up leaves its pivot: its
    /// diagonal less the reciprocal of each child's pivot. A hub's pivot is
    /// y − its leaves − Σ 1/(connector pivots) and a connector's is
    /// 1 − Σ 1/(hub pivots), the branch recursion. If every pivot below the
    /// center is positive at θ and the center's vanishes, back-substitution
    /// gives a positive null vector, so θ is the Perron root. Conversely at
    /// the Perron root every proper subtree has a smaller radius, so every
    /// pivot below the center is positive. `false` therefore refutes.
    ///
    /// Each pivot is kept as a fraction n/d of integer polynomials modulo f,
    /// the squarefree part of `law`, with d positive at θ, so no inverse in
    /// Q\[y\]/(f) is formed and only the sign of n at θ is decided. θ is
    /// isolated exactly, whether or not the other roots are real. A
    /// numerator that shares a factor with f splits it; the work continues
    /// on the factor with root θ unless the pivot vanishes there. Returns
    /// [`Error::InvalidFactor`] unless `law` is monic and nonconstant, and
    /// [`Error::ArithmeticLimit`] when `i128` runs out.
    pub fn carries(&self, law: &[i128]) -> Result<bool, Error> {
        match self.center(law)? {
            Some((mut top, center)) => Ok(top.sign(&center.numerator)? == 0),
            None => Ok(false),
        }
    }

    /// Whether every pivot below the center is positive at the top root of
    /// `law`, as it is in every tree that carries the law.
    pub(super) fn admits(&self, law: &[i128]) -> Result<bool, Error> {
        Ok(self.center(law)?.is_some())
    }

    /// Residual available for new branches. A nonpositive center or a
    /// nonpositive pivot below it cannot admit a positive completion.
    pub(super) fn remaining(&self, law: &[i128]) -> Result<Option<Reading>, Error> {
        let Some((mut top, pivot)) = self.center(law)? else {
            return Ok(None);
        };
        Ok((top.sign(&pivot.numerator)? > 0).then_some(pivot))
    }

    /// The top root and the center's pivot, or `None` if
    /// some pivot below the center is not positive there.
    fn center(&self, law: &[i128]) -> Result<Option<(Top, Reading)>, Error> {
        if law.len() < 2 || law.last() != Some(&1) {
            return Err(Error::InvalidFactor);
        }
        let Some(mut top) = Top::new(law)? else {
            return Ok(None);
        };
        // A leaf's pivot is 1.
        let mut center = vec![(self.leaves, Reading::pivot(false, &[], None)?)];
        for (copies, parents) in &self.branches {
            // Local label zero stands for the center, a hub.
            let mut rows: Vec<(bool, Below)> = vec![(true, vec![])];
            for &p in parents {
                rows.push((!rows[p].0, vec![]));
            }
            for (i, &p) in parents.iter().enumerate().rev() {
                let (hub, below) = std::mem::take(&mut rows[i + 1]);
                let child = Reading::pivot(hub, &below, Some(&top.f))?;
                if top.sign(&child.numerator)? <= 0 {
                    return Ok(None);
                }
                let (count, above) = if p == 0 {
                    (*copies, &mut center)
                } else {
                    (1, &mut rows[p].1)
                };
                match above.iter_mut().find(|(_, pivot)| *pivot == child) {
                    Some(same) => same.0 += count,
                    None => above.push((count, child)),
                }
            }
        }
        let pivot = Reading::pivot(true, &center, Some(&top.f))?;
        Ok(Some((top, pivot)))
    }

    /// Number of vertices; no edge expansion is needed.
    pub fn node_count(&self) -> usize {
        self.nodes
    }

    /// Parent-child edges, numbering vertices consecutively from the center, zero.
    pub fn edges(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        let mut offset = 0;
        let branches = self
            .branches
            .iter()
            .flat_map(|(copies, parents)| std::iter::repeat_n(parents, *copies))
            .flat_map(move |parents| {
                let start = offset;
                offset += parents.len();
                parents.iter().enumerate().map(move |(i, &parent)| {
                    (if parent == 0 { 0 } else { start + parent }, start + i + 1)
                })
            });
        branches.chain((self.nodes - self.leaves..self.nodes).map(|leaf| (0, leaf)))
    }
}

/// The pivots below a vertex: how many children have the pivot n/d, with n
/// and d positive at θ.
type Below = Vec<(usize, Reading)>;

/// The primitive part with positive leading coefficient; zero stays empty.
fn primitive(mut p: Vec<i128>) -> Result<Vec<i128>, Error> {
    trim(&mut p);
    let content = p
        .iter()
        .fold(0, |g, c| gcd_counted(g, c.unsigned_abs(), &mut 0));
    let mut divisor = i128::try_from(content).map_err(|_| Error::ArithmeticLimit)?;
    if p.last().is_some_and(|&c| c < 0) {
        divisor = -divisor;
    }
    for c in &mut p {
        *c /= divisor;
    }
    Ok(p)
}

/// The primitive greatest common divisor, by pseudo-remainders. A divisor of
/// a monic integer polynomial comes out monic (Gauss).
fn gcd(a: &[i128], b: &[i128]) -> Result<Vec<i128>, Error> {
    let (mut a, mut b) = (primitive(a.to_vec())?, primitive(b.to_vec())?);
    while let Some(&lead) = b.last() {
        while a.len() >= b.len() {
            let (c, offset) = (a[a.len() - 1], a.len() - b.len());
            for x in &mut a {
                *x = mul(*x, lead)?;
            }
            for (x, &v) in a[offset..].iter_mut().zip(&b) {
                *x = sub(*x, mul(c, v)?)?;
            }
            a = primitive(a)?;
        }
        (a, b) = (b, a);
    }
    Ok(a)
}

/// An exact count of the real roots of the squarefree part of a monic law,
/// by Sturm's theorem: its other roots may be complex.
pub(super) struct Roots {
    chain: Vec<Vec<i128>>,
    /// The chain's sign variations toward +∞.
    end: usize,
}

impl Roots {
    pub(super) fn of(law: &[i128]) -> Result<Self, Error> {
        let chain = sturm::squarefree_chain(law.to_vec())?;
        let end = sturm::variations(&chain, 1, 0)?;
        Ok(Self { chain, end })
    }

    /// The squarefree part.
    fn part(&self) -> &[i128] {
        &self.chain[0]
    }

    /// How many real roots exceed n/d, for d > 0.
    pub(super) fn above(&self, n: i128, d: i128) -> Result<usize, Error> {
        Ok(sturm::variations(&self.chain, n, d)? - self.end)
    }
}

/// Coefficients of f(b+x) by checked Horner in (b+x).
fn translate(f: &[i128], b: i128, shifted: &mut Vec<i128>) -> Result<(), Error> {
    shifted.clear();
    shifted.extend_from_slice(f);
    let n = f.len() - 1;
    for first in (0..n).rev() {
        for j in first..n {
            shifted[j] = add(shifted[j], mul(b, shifted[j + 1])?)?;
        }
    }
    Ok(())
}

/// The largest real root θ of the squarefree monic f, bracketed in
/// [lo/d, hi/d] with 0 ≤ lo: exactly one real root of f lies above lo/d,
/// and lo/d is not a root unless lo = hi. Isolating work is shared by every
/// pivot of a certificate.
struct Top {
    f: Vec<i128>,
    lo: i128,
    hi: i128,
    d: i128,
}

impl Top {
    /// `None` when the law has no nonnegative root.
    ///
    /// A monic f with nonnegative coefficients after shifting by b has
    /// no root above b. Otherwise 2b bounds the roots once bᵏ ≥ |c_{n−k}|
    /// for every k (Fujiwara). Bisect from the right: drop a bracket when
    /// f excludes zero; it holds θ when f′ excludes zero and
    /// f(lo) < 0 < f(hi) or f(hi) = 0. Near a simple root
    /// f′ does not vanish and elsewhere f does not, so this ends while
    /// precision lasts, complex roots right of θ included. Only the
    /// squarefree part may need the Sturm chain.
    fn new(law: &[i128]) -> Result<Option<Self>, Error> {
        let f = if sieve::squarefree(law) {
            law.to_vec()
        } else {
            Roots::of(law)?.part().to_vec()
        };
        let slope = f
            .iter()
            .enumerate()
            .skip(1)
            .map(|(k, &c)| mul(k as i128, c))
            .collect::<Result<Vec<_>, _>>()?;
        let excludes = |p: &[i128], lo, hi, d| {
            enclose(p, lo, hi, d).is_ok_and(|(low, high)| low > 0 || high < 0)
        };
        let mut shifted = Vec::new();
        let mut b: i128 = 1;
        let hi = loop {
            if f.iter().rev().enumerate().skip(1).all(|(k, c)| {
                b.checked_pow(k as u32)
                    .is_none_or(|power| power.unsigned_abs() >= c.unsigned_abs())
            }) {
                break mul(b, 2)?;
            }
            if translate(&f, b, &mut shifted).is_ok() && shifted.iter().all(|&c| c >= 0) {
                break b;
            }
            b = mul(b, 2)?;
        };
        let mut left = vec![(0, hi, 1)];
        while let Some((lo, hi, d)) = left.pop() {
            if excludes(&f, lo, hi, d) {
                continue;
            }
            if lo < hi && excludes(&slope, lo, hi, d) {
                // At most one root, and none to the right, where f > 0.
                let above = sign_at(&f, hi, d)?;
                if above == 0 {
                    return Ok(Some(Self { f, lo: hi, hi, d }));
                }
                if above > 0 && sign_at(&f, lo, d)? < 0 {
                    return Ok(Some(Self { f, lo, hi, d }));
                }
                // A root at lo belongs to the bracket on its left.
                continue;
            }
            let mid = add(lo, hi)?;
            let d = mul(d, 2)?;
            left.push((mul(lo, 2)?, mid, d));
            left.push((mid, mul(hi, 2)?, d));
        }
        // Only a lone center has top root zero.
        Ok((f[0] == 0).then_some(Self {
            f,
            lo: 0,
            hi: 0,
            d: 1,
        }))
    }

    /// Halve the bracket at its midpoint m: `Some(true)` keeps the upper
    /// half, `Some(false)` the lower, and `None` collapses onto m.
    fn halve(
        &mut self,
        upper: impl FnOnce(&[i128], i128, i128) -> Result<Option<bool>, Error>,
    ) -> Result<(), Error> {
        let mid = add(self.lo, self.hi)?;
        self.d = mul(self.d, 2)?;
        (self.lo, self.hi) = match upper(&self.f, mid, self.d)? {
            Some(true) => (mid, mul(self.hi, 2)?),
            Some(false) => (mul(self.lo, 2)?, mid),
            None => (mid, mid),
        };
        Ok(())
    }

    /// Whether θ is a root of g, a divisor of f: f has no other root in the
    /// bracket, and θ is simple.
    fn root_of(&self, g: &[i128]) -> Result<bool, Error> {
        let low = sign_at(g, self.lo, self.d)?;
        if self.lo == self.hi {
            return Ok(low == 0);
        }
        Ok(low * sign_at(g, self.hi, self.d)? <= 0)
    }

    /// The sign at θ of p, which does not vanish there, from bounds on p
    /// over the bracket that exclude zero, halving it until they do.
    fn positive(&mut self, p: &[i128]) -> Result<bool, Error> {
        loop {
            if self.lo == self.hi {
                return Ok(sign_at(p, self.lo, self.d)? > 0);
            }
            let (low, high) = enclose(p, self.lo, self.hi, self.d)?;
            if low > 0 {
                return Ok(true);
            }
            if high < 0 {
                return Ok(false);
            }
            // f is negative below θ in the bracket and positive above it.
            self.halve(|f, mid, d| {
                Ok(match sign_at(f, mid, d)? {
                    -1 => Some(true),
                    1 => Some(false),
                    _ => None,
                })
            })?;
        }
    }

    /// The sign at θ of p, reduced modulo f. Their greatest common divisor
    /// g decides whether p vanishes at θ. If it does not, f sheds g and
    /// bounds decide the sign.
    fn sign(&mut self, p: &[i128]) -> Result<i128, Error> {
        if p.len() < 2 {
            return Ok(p.first().map_or(0, |c| c.signum()));
        }
        match gcd(p, &self.f) {
            Ok(g) if g.len() > 1 => {
                if self.root_of(&g)? {
                    return Ok(0);
                }
                self.f = div_rem(&self.f, &g)?.0;
            }
            Ok(_) => {}
            Err(Error::ArithmeticLimit) if sieve::certified_coprime(&self.f, p) => {}
            Err(e) => return Err(e),
        }
        Ok(if self.positive(p)? { 1 } else { -1 })
    }
}

/// The sign of p at n/d for n ≥ 0: from fixed-point bounds when they
/// exclude zero, otherwise exactly, which also decides vanishing.
fn sign_at(p: &[i128], n: i128, d: i128) -> Result<i128, Error> {
    if let Ok((low, high)) = enclose(p, n, n, d) {
        if low > 0 {
            return Ok(1);
        }
        if high < 0 {
            return Ok(-1);
        }
    }
    Ok(at(p, n, d)?.signum())
}

/// Sign bounds. On a narrow bracket cancellation in p(x) can exhaust
/// the fractional bits even at a point. Translate the same interval to
/// its integer origin: positive powers of the new argument no longer grow.
fn enclose(p: &[i128], lo: i128, hi: i128, d: i128) -> Result<(i128, i128), Error> {
    let raw = fixed_bounds(p, lo, hi, d);
    let offset = lo - lo % d;
    if offset > 0 && hi - offset <= d && !matches!(raw, Ok((a, b)) if a > 0 || b < 0 || a == b) {
        let mut shifted = Vec::new();
        if translate(p, offset / d, &mut shifted).is_ok()
            && let Ok(local) = fixed_bounds(&shifted, lo - offset, hi - offset, d)
        {
            return Ok(local);
        }
    }
    raw
}

/// Bounds low·2⁻ᶠ ≤ p(x) ≤ high·2⁻ᶠ for every x in [lo/d, hi/d], where
/// 0 ≤ lo ≤ hi and d is a power of two, in fixed point with F fractional
/// bits and every product rounded outward. F is what `i128` leaves after
/// Σ|c_k|·⌈hi/d⌉ᵏ, which bounds every partial sum, and a few bits for the
/// derivatives, so a bracket costs its precision plus the size of p, not
/// the precision times the degree as d^deg·p(n/d) does. Beyond 2⁻ᶠ the
/// bounds stop narrowing.
fn fixed_bounds(p: &[i128], lo: i128, hi: i128, d: i128) -> Result<(i128, i128), Error> {
    let x = hi / d + i128::from(hi % d != 0);
    let bound = p.iter().rev().try_fold(0, |sum, &c| {
        add(mul(sum, x)?, c.checked_abs().ok_or(Error::ArithmeticLimit)?)
    })?;
    let degree = usize::BITS - p.len().leading_zeros();
    let f = (125 - degree)
        .checked_sub(128 - bound.max(x).leading_zeros())
        .filter(|&f| f > 0)
        .ok_or(Error::ArithmeticLimit)?;
    let j = d.trailing_zeros();
    let (a, b) = if f >= j {
        (lo << (f - j), hi << (f - j))
    } else {
        let s = j - f;
        (lo >> s, (hi >> s) + i128::from(hi & ((1 << s) - 1) != 0))
    };
    bounds(p, a, b, f)
}

/// Bounds on p over [a, b]·2⁻ᶠ with 0 ≤ a ≤ b: Horner's, narrowed by the
/// centered form p(m) ± max|p′|·r at the midpoint m and half-width r. When
/// the terms of p cancel, Horner's excess shrinks only linearly with the
/// width and the centered form's quadratically. Overflow in the centered
/// form leaves Horner's.
fn bounds(p: &[i128], a: i128, b: i128, f: u32) -> Result<(i128, i128), Error> {
    let whole = horner(p, a, b, f)?;
    if p.len() <= 2 || a == b {
        return Ok(whole);
    }
    let centered = || -> Result<(i128, i128), Error> {
        let slope = p
            .iter()
            .enumerate()
            .skip(1)
            .map(|(k, &c)| mul(k as i128, c))
            .collect::<Result<Vec<_>, _>>()?;
        let (low, high) = bounds(&slope, a, b, f)?;
        let steep = low.unsigned_abs().max(high.unsigned_abs());
        let steep = i128::try_from(steep).map_err(|_| Error::ArithmeticLimit)?;
        let sum = add(a, b)?;
        let mid = horner(p, sum >> 1, (sum >> 1) + (sum & 1), f)?;
        let spread = mul_shift(steep, (b - a + 1) >> 1, f, true)?;
        Ok((sub(mid.0, spread)?, add(mid.1, spread)?))
    };
    Ok(match centered() {
        Ok((low, high)) => (whole.0.max(low), whole.1.min(high)),
        Err(_) => whole,
    })
}

/// Bounds on p over [a, b]·2⁻ᶠ with 0 ≤ a ≤ b, by Horner in fixed point
/// with outward rounding.
fn horner(p: &[i128], a: i128, b: i128, f: u32) -> Result<(i128, i128), Error> {
    let Some((&lead, rest)) = p.split_last() else {
        return Ok((0, 0));
    };
    let one = 1 << f;
    let mut v = (mul(lead, one)?, mul(lead, one)?);
    for &c in rest.iter().rev() {
        // With x ≥ 0, v·x is least at the lower v and greatest at the upper.
        let low = mul_shift(v.0, a, f, false)?.min(mul_shift(v.0, b, f, false)?);
        let high = mul_shift(v.1, a, f, true)?.max(mul_shift(v.1, b, f, true)?);
        let c = mul(c, one)?;
        v = (add(low, c)?, add(high, c)?);
    }
    Ok(v)
}

/// a·b/2ˢ for s < 128, rounded down or, when `up`, up, from the full
/// 256-bit product.
fn mul_shift(a: i128, b: i128, s: u32, up: bool) -> Result<i128, Error> {
    const LOW: u128 = u64::MAX as u128;
    let (x, y) = (a.unsigned_abs(), b.unsigned_abs());
    let (x1, x0, y1, y0) = (x >> 64, x & LOW, y >> 64, y & LOW);
    let (p00, p01, p10) = (x0 * y0, x0 * y1, x1 * y0);
    let middle = (p00 >> 64) + (p01 & LOW) + (p10 & LOW);
    let low = (p00 & LOW) | (middle << 64);
    let high = x1 * y1 + (p01 >> 64) + (p10 >> 64) + (middle >> 64);
    let (quotient, exact) = match s {
        0 if high == 0 => (low, true),
        1..128 if high >> s == 0 => ((low >> s) | (high << (128 - s)), low << (128 - s) == 0),
        _ => return Err(Error::ArithmeticLimit),
    };
    // Rounding up a positive or down a negative product grows its magnitude.
    let negative = (a < 0) != (b < 0);
    let magnitude = quotient
        .checked_add(u128::from(!exact && up != negative))
        .and_then(|m| i128::try_from(m).ok())
        .ok_or(Error::ArithmeticLimit)?;
    Ok(if negative { -magnitude } else { magnitude })
}

fn parents(menu: &[Branch], index: usize) -> Vec<usize> {
    fn hang(menu: &[Branch], index: usize, parent: usize, out: &mut Vec<usize>) {
        out.push(parent);
        let connector = out.len();
        for (leaves, children) in &menu[index].hubs {
            out.push(connector);
            let hub = out.len();
            out.extend(std::iter::repeat_n(hub, *leaves));
            for &child in children {
                hang(menu, child, hub, out);
            }
        }
    }
    let mut out = Vec::with_capacity(menu[index].nodes);
    hang(menu, index, 0, &mut out);
    out
}

/// The three real roots of the monic cubic g, lowest first, by the
/// trigonometric formula.
fn real_roots(g: &[i128]) -> [f64; 3] {
    let [c, b, a] = [g[0], g[1], g[2]].map(|v| v as f64);
    let p = b - a * a / 3.0;
    let q = 2.0 * a.powi(3) / 27.0 - a * b / 3.0 + c;
    let r = 2.0 * (-p / 3.0).sqrt();
    let theta = (3.0 * q / (p * r)).clamp(-1.0, 1.0).acos();
    let mut roots = [0.0, 1.0, 2.0]
        .map(|k| r * ((theta - 2.0 * std::f64::consts::PI * k) / 3.0).cos() - a / 3.0);
    roots.sort_by(f64::total_cmp);
    roots
}

/// A branch: a connector hanging from a hub, and everything below it. Its
/// value is 1/(1 − φ) with φ the sum of its hubs' values, and a hub's value
/// is 1/(y − its leaves − the sum of its branches' values), as in
/// [`BranchTree::carries`].
struct Branch {
    nodes: usize,
    /// The value at each root of g, lowest first.
    at: [f64; 3],
    /// Each hub's leaves and the menu indices of its branches.
    hubs: Vec<(usize, Vec<usize>)>,
}

/// A hub below a connector: its nodes, its value at each root of g, its
/// leaves and the menu indices of its branches.
type Hub = (usize, [f64; 3], usize, Vec<usize>);

/// Every branch of at most `most` nodes, by node count, whose hub and
/// connector denominators are positive at the top root in floating point.
/// Positive values only grow sums, so a partial sum past the bound prunes.
fn branch_menu(roots: [f64; 3], most: usize) -> Vec<Branch> {
    fn hubs_of(
        menu: &[Branch],
        from: usize,
        room: usize,
        sum: [f64; 3],
        chosen: &mut Vec<usize>,
        roots: [f64; 3],
        out: &mut Vec<Hub>,
    ) {
        let pivot: [f64; 3] = std::array::from_fn(|i| roots[i] - room as f64 - sum[i]);
        if pivot[2] > 0.0 {
            let nodes = 1 + room + chosen.iter().map(|&i| menu[i].nodes).sum::<usize>();
            out.push((nodes, pivot.map(f64::recip), room, chosen.clone()));
        }
        for (i, branch) in menu.iter().enumerate().skip(from) {
            if branch.nodes > room {
                break;
            }
            let next: [f64; 3] = std::array::from_fn(|r| sum[r] + branch.at[r]);
            if next[2] < roots[2] {
                chosen.push(i);
                hubs_of(menu, i, room - branch.nodes, next, chosen, roots, out);
                chosen.pop();
            }
        }
    }
    fn branches_of(
        hubs: &[Hub],
        from: usize,
        room: usize,
        sum: [f64; 3],
        chosen: &mut Vec<usize>,
        out: &mut Vec<([f64; 3], Vec<usize>)>,
    ) {
        if room == 0 {
            if !chosen.is_empty() {
                out.push((sum.map(|s| 1.0 / (1.0 - s)), chosen.clone()));
            }
            return;
        }
        for (i, hub) in hubs.iter().enumerate().skip(from) {
            if hub.0 > room {
                break;
            }
            let next: [f64; 3] = std::array::from_fn(|r| sum[r] + hub.1[r]);
            if next[2] < 1.0 {
                chosen.push(i);
                branches_of(hubs, i, room - hub.0, next, chosen, out);
                chosen.pop();
            }
        }
    }
    let mut menu: Vec<Branch> = Vec::new();
    let mut hubs: Vec<Hub> = Vec::new();
    for nodes in 1..=most {
        if nodes < most {
            hubs_of(
                &menu,
                0,
                nodes - 1,
                [0.0; 3],
                &mut Vec::new(),
                roots,
                &mut hubs,
            );
        }
        if nodes > 1 {
            let mut found = Vec::new();
            branches_of(&hubs, 0, nodes - 1, [0.0; 3], &mut Vec::new(), &mut found);
            menu.extend(found.into_iter().map(|(at, chosen)| {
                Branch {
                    nodes,
                    at,
                    hubs: chosen
                        .iter()
                        .map(|&i| (hubs[i].2, hubs[i].3.clone()))
                        .collect(),
                }
            }));
        }
    }
    menu
}

// Subtracting the top embedding from each other embedding eliminates the
// center leaves. The residual vector must point along the other branch's
// difference vector; only a whole, positive number of copies can complete it.
fn center_pair(roots: [f64; 3], menu: &[Branch], g: &[i128]) -> Result<Option<BranchTree>, Error> {
    let [y1, y2, y3] = roots;
    let step: Vec<[f64; 2]> = menu
        .iter()
        .map(|b| [b.at[0] - b.at[2], b.at[1] - b.at[2]])
        .collect();
    let mut by_angle: Vec<(f64, usize)> = step
        .iter()
        .enumerate()
        .map(|(j, s)| (s[1].atan2(s[0]), j))
        .collect();
    by_angle.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (step, by_angle) = (&step, &by_angle);
    let whole = |x: f64| x > -1e-7 && (x - x.round()).abs() < 1e-7;
    let mut best: Option<BranchTree> = None;
    let mut offer = |copies: &[(usize, usize)]| -> Result<(), Error> {
        let leaves = y3
            - copies
                .iter()
                .map(|&(i, k)| k as f64 * menu[i].at[2])
                .sum::<f64>();
        if !whole(leaves) {
            return Ok(());
        }
        let leaves = leaves.round() as usize;
        let nodes = copies.iter().try_fold(
            leaves.checked_add(1).ok_or(Error::ArithmeticLimit)?,
            |n, &(i, count)| {
                count
                    .checked_mul(menu[i].nodes)
                    .and_then(|v| n.checked_add(v))
                    .ok_or(Error::ArithmeticLimit)
            },
        )?;
        if best.as_ref().is_none_or(|b| nodes < b.nodes) {
            let branches = copies.iter().map(|&(i, k)| (k, parents(menu, i))).collect();
            let tree = BranchTree {
                nodes,
                leaves,
                branches,
            };
            if tree.carries(g)? {
                best = Some(tree);
            }
        }
        Ok(())
    };
    // Every branch j whose copies make up `rest`, with their number.
    let partners = |rest: [f64; 2]| {
        let angle = rest[1].atan2(rest[0]);
        let from = by_angle.partition_point(|&(a, _)| a < angle - 1e-9);
        by_angle[from..]
            .iter()
            .take_while(move |&&(a, _)| a <= angle + 1e-9)
            .filter_map(move |&(_, j)| {
                let s = step[j];
                let k = (rest[0] * s[0] + rest[1] * s[1]) / (s[0] * s[0] + s[1] * s[1]);
                (k > 0.5 && whole(k)).then_some((j, k.round() as usize))
            })
    };
    let target = [y1 - y3, y2 - y3];
    for (j, k) in partners(target) {
        offer(&[(j, k)])?;
    }
    for (i, branch) in menu.iter().enumerate() {
        for k in 1..=(y3 / branch.at[2]) as usize {
            let rest = [
                target[0] - k as f64 * step[i][0],
                target[1] - k as f64 * step[i][1],
            ];
            for (j, l) in partners(rest).filter(|&(j, _)| j > i) {
                offer(&[(i, k), (j, l)])?;
            }
        }
    }
    Ok(best)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec;

    #[test]
    fn branch_law_domain_and_empty_menu_are_distinct() {
        use BranchRefusal::*;
        for g in [&[0, 1][..], &[1, 2, 3, 4], &[-1, 3, -3, 1], &[-1, 1, -1, 1]] {
            assert_eq!(BranchTree::from_cubic(g, 9), Err(Law));
        }
        assert_eq!(BranchTree::from_cubic(&[-1, 19, -9, 1], 1), Err(NoWitness));
        assert_eq!(
            BranchTree::from_cubic(&[-1, 19, i128::MIN, 1], 9),
            Err(ArithmeticLimit)
        );
    }

    #[test]
    fn pivot_signs_are_decided_at_the_top_root() {
        let g = [-1, 19, -9, 1]; // y₃ ≈ 5.6940
        for (p, want) in [
            (&[-5, 1][..], true),
            (&[-6, 1], false),
            (&[-32, 0, 1], true),
            (&[-33, 0, 1], false),
            (&[-1, 0, -1], false),
        ] {
            let mut top = Top::new(&g).unwrap().unwrap();
            assert_eq!(top.positive(p), Ok(want), "{p:?}");
        }
        // A valid branch pivot alone cannot certify a nonzero center residual.
        let path = BranchTree::from_edges([(0, 1), (1, 2)]).unwrap();
        assert_eq!(path.carries(&g), Ok(false));
    }

    #[test]
    fn only_a_tree_is_read_from_edges() {
        assert_eq!(BranchTree::from_edges([(0, 1), (1, 2), (2, 0)]), None);
        assert_eq!(BranchTree::from_edges([(0, 1), (2, 3)]), None);
        assert_eq!(BranchTree::from_edges([(0, 1), (0, 1)]), None);
        let tree = BranchTree::from_edges([(1, 2), (2, 0), (1, 3)]).unwrap();
        assert_eq!(tree.node_count(), 4);
    }

    /// Four arms of two edges: A² on the center's class has law
    /// y(y − 5)(y − 1)³, and the center row y − 4y/(y − 1) vanishes at 5.
    #[test]
    fn the_top_root_survives_a_pivot_that_is_not_a_unit() {
        let arms = (0..4).flat_map(|i| [(0, 2 * i + 1), (2 * i + 1, 2 * i + 2)]);
        let spider = BranchTree::from_edges(arms).unwrap();
        assert_eq!(spider.branches, vec![(4, vec![0, 1])]);
        assert_eq!(spider.edges().count(), 8);
        // Modulo (y − 5)(y − 1) the connector pivot (y − 1)/y is no unit,
        // yet positive at 5; repeated roots and a lower factor change nothing.
        for law in [
            &[5, -6, 1][..],
            &[-5, 1],
            &[5, -16, 18, -8, 1],
            &[10, -7, 1],
        ] {
            assert_eq!(spider.carries(law), Ok(true), "{law:?}");
        }
        // At 1 that pivot vanishes; 6 and 4 are not eigenvalues.
        for law in [&[-1, 1][..], &[-6, 1], &[-4, 1]] {
            assert_eq!(spider.carries(law), Ok(false), "{law:?}");
        }
        assert_eq!(spider.carries(&[5, -1]), Err(Error::InvalidFactor));
        assert_eq!(spider.carries(&[1]), Err(Error::InvalidFactor));
    }

    /// The top real root is found among complex roots of larger real part.
    #[test]
    fn complex_roots_right_of_the_top_real_root_do_not_hide_it() {
        let arms = (0..4).flat_map(|i| [(0, 2 * i + 1), (2 * i + 1, 2 * i + 2)]);
        let spider = BranchTree::from_edges(arms).unwrap();
        // q = (y − 9)² + 1 times y − 5, y − 4 and y − 1; q alone; then
        // (y − 5)(y − 1)q and (y − 5)q².
        for (law, want) in [
            (&[-410, 172, -23, 1][..], true),
            (&[-328, 154, -22, 1], false),
            (&[-82, 100, -19, 1], false),
            (&[82, -18, 1], false),
            (&[410, -582, 195, -24, 1], true),
            (&[-33620, 21484, -5392, 668, -41, 1], true),
        ] {
            assert_eq!(spider.carries(law), Ok(want), "{law:?}");
        }
        // One real root lies above 4, where the shifted law changes sign thrice.
        let roots = Roots::of(&[-410, 172, -23, 1]).unwrap();
        assert_eq!(
            [0, 4, 5, 8].map(|n| roots.above(n, 1)),
            [1, 1, 0, 0].map(Ok)
        );
    }

    /// A path of k hubs, consecutive hubs sharing a two-hub connector, with
    /// hub i of sample s of degree 2 + (7s + 3i² + is + ⌊s/3⌋) mod 7, the
    /// rest of its neighbors leaves; and the characteristic polynomial of
    /// its hub matrix, A² on the hubs, tridiagonal with the degrees on the
    /// diagonal and ones beside it. Hub zero is the center.
    fn path_family(k: usize, s: usize) -> (BranchTree, Vec<i128>) {
        let degree = |i: usize| 2 + (7 * s + 3 * i * i + i * s + s / 3) % 7;
        let mut edges = Vec::new();
        let mut next = k;
        for i in 0..k {
            let path = usize::from(i > 0) + usize::from(i + 1 < k);
            for _ in path..degree(i) {
                edges.push((i, next));
                next += 1;
            }
            if i + 1 < k {
                edges.extend([(i, next), (next, i + 1)]);
                next += 1;
            }
        }
        // P_{i+1} = (y − m_i)·P_i − P_{i−1}.
        let (mut before, mut law) = (vec![], vec![1]);
        for i in 0..k {
            let mut next = vec![0; law.len() + 1];
            for (j, &c) in law.iter().enumerate() {
                next[j + 1] += c;
                next[j] -= degree(i) as i128 * c;
            }
            for (j, &c) in before.iter().enumerate() {
                next[j] -= c;
            }
            (before, law) = (law, next);
        }
        (BranchTree::from_edges(edges).unwrap(), law)
    }

    /// On all these laws the path itself is a witness, not just a root
    /// bracket: the certificate must also decide every pivot.
    #[test]
    fn the_certificate_decides_the_path_family_through_degree_eighteen() {
        for k in 3..=18 {
            for s in 0..24 {
                let (tree, law) = path_family(k, s);
                assert_eq!(tree.carries(&law), Ok(true), "{k} {s}");
            }
        }
    }

    /// Equal siblings are counted, not multiplied in one at a time. A
    /// center with two leaves and a connector to eighty hubs of one leaf
    /// each has center pivot ((y − 2)(y − 81) − (y − 1))/(y − 81).
    #[test]
    fn equal_siblings_are_one_term_of_a_pivot() {
        let hubs = (0..80).flat_map(|j| [(3, 4 + 2 * j), (4 + 2 * j, 5 + 2 * j)]);
        let tree =
            BranchTree::from_edges([(0, 1), (0, 2), (0, 3)].into_iter().chain(hubs)).unwrap();
        assert_eq!(tree.carries(&[163, -84, 1]), Ok(true));
        assert_eq!(tree.carries(&[164, -84, 1]), Ok(false));
    }

    /// The top root is isolated without the Sturm chain, which overflows on
    /// most laws of the family from k = 8; where the chain fits, its counts
    /// confirm the bracket.
    #[test]
    fn the_top_root_of_the_path_family_is_isolated_past_the_sturm_chain() {
        let mut confirmed = 0;
        for k in 8..=18 {
            for s in 0..24 {
                let (_, law) = path_family(k, s);
                let top = Top::new(&law).unwrap().unwrap();
                if let Ok(roots) = Roots::of(&law)
                    && let (Ok(above), Ok(beyond)) =
                        (roots.above(top.lo, top.d), roots.above(top.hi, top.d))
                {
                    assert_eq!((above, beyond), (1, 0), "{k} {s}");
                    confirmed += 1;
                }
            }
        }
        assert!(confirmed >= 17);
    }

    /// A pivot numerator from the path family at k = 9 whose sign at the
    /// top root θ ≈ 7.7196 needs a bracket of width 2⁻¹⁵, where d⁸·p(n/d)
    /// exceeds `i128`; the fixed-point bound decides it, p(θ) ≈ 33.006.
    #[test]
    fn a_sign_past_exact_evaluation_is_decided_by_a_rounded_bound() {
        let f = vec![
            -25398, 93055, -142204, 119116, -60518, 19416, -3946, 491, -34, 1,
        ];
        let p = [-12639, 40188, -51008, 34054, -13232, 3092, -427, 32, -1];
        let mut top = Top {
            f,
            lo: 7808,
            hi: 7936,
            d: 1024,
        };
        assert_eq!(top.positive(&p), Ok(true));
        assert_eq!(at(&p, top.lo, top.d), Err(Error::ArithmeticLimit));
        // Vanishing stays exact: at θ = √2, the top root of (y − 1)(y² − 2),
        // the factor y² − 2 vanishes and y − 1 does not.
        let mut root = Top::new(&[2, -2, -1, 1]).unwrap().unwrap();
        assert_eq!(root.sign(&[-2, 0, 1]), Ok(0));
        assert_eq!(root.sign(&[-1, 1]), Ok(1));
        assert_eq!(root.f, [-2, 0, 1]);
    }
}

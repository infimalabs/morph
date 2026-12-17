//! The degree count that closes the backward star classification. With every
//! parameter at least two, a return must fill a root deficit with excess
//! multiplicity, which exists only on rows of the identity table, on the
//! quadric p₁p₂ = p(p₁ + p₂) and on nine planes of order four or six. Counting
//! the remaining roots by gcds gives one inequality; an exact stratification
//! of (p₁, p₂, p) by those gcds leaves table rows and a finite residual,
//! decided here by division.
use super::{
    Poly, gcd as gcd128, identity_row, quotient, rank, sporadic_quadruples, star_root, totient,
    triples,
};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

/// An affine form: coefficients of the free parameters, then a constant.
type Form = Vec<i64>;

/// Linear forms in (p₁, p₂, p, 1).
type Linear = [i64; 4];

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn floor_div(a: i64, b: i64) -> i64 {
    let q = a / b;
    if a % b != 0 && (a < 0) != (b < 0) {
        q - 1
    } else {
        q
    }
}

/// The gcd counts bounding the excess, each with twice its weight: the shared
/// and paired lattices count whole, the three doubling lattices count half.
const UPPER: [(i64, &[Linear]); 9] = [
    (2, &[[1, 0, 0, 0], [0, 0, 1, 0]]),
    (2, &[[0, 1, 0, 0], [0, 0, 1, 0]]),
    (2, &[[1, 0, 0, 0], [0, 1, 0, 0]]),
    (2, &[[0, 0, 1, 1], [1, 1, 0, 0]]),
    (2, &[[1, 0, 0, -1], [0, 1, -1, 0]]),
    (2, &[[1, 0, -1, 0], [0, 1, 0, -1]]),
    (1, &[[1, 0, 0, -2], [0, 1, 0, -2], [0, 0, 2, -2]]),
    (1, &[[1, 0, 0, -2], [0, 0, 1, 2], [0, 2, 0, 2]]),
    (1, &[[0, 1, 0, -2], [0, 0, 1, 2], [2, 0, 0, 2]]),
];

/// The gcds on the deficit side: gcd(p₁, p₂, p + 1) from the deficit itself
/// and the four overlaps removed from the paired lattices.
const LOWER: [&[Linear]; 5] = [
    &[[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 1]],
    &[[1, 0, 0, -1], [0, 1, 0, 0], [0, 0, 1, 0]],
    &[[1, 0, 0, -1], [0, 1, 0, 1], [0, 0, 1, 1]],
    &[[0, 1, 0, -1], [1, 0, 0, 0], [0, 0, 1, 0]],
    &[[0, 1, 0, -1], [1, 0, 0, 1], [0, 0, 1, 1]],
];

/// The excess constant off the nine small-order planes, and on them.
const GENERIC: i64 = 35;
const SMALL_ORDER: i64 = 67;

/// The planes carrying excess at roots of order four or six:
/// p₁ + p₂ = r(p + 1), p − p₂ = r(p₁ − 1), p − p₁ = r(p₂ − 1) for r = 2, 3, 4.
const PLANES: [Linear; 9] = [
    [1, 1, -2, -2],
    [1, 1, -3, -3],
    [1, 1, -4, -4],
    [-2, -1, 1, 2],
    [-3, -1, 1, 3],
    [-4, -1, 1, 4],
    [-1, -2, 1, 2],
    [-1, -3, 1, 3],
    [-1, -4, 1, 4],
];

/// The rows of the identity table in both orders, each a set of equations.
const ROWS: [&[Linear]; 9] = [
    &[[-1, 0, 1, 0]],
    &[[0, -1, 1, 0]],
    &[[-1, -1, 1, 1]],
    &[[1, 0, 0, -2], [0, -2, 1, 0]],
    &[[0, 1, 0, -2], [-2, 0, 1, 0]],
    &[[1, 0, 0, -2], [0, 1, -2, 0]],
    &[[0, 1, 0, -2], [1, 0, -2, 0]],
    &[[1, 0, 0, -2], [0, 1, 0, -2]],
    &[[1, 0, -2, 0], [0, 1, -2, 0]],
];

fn linear(f: &Linear, x: [i64; 3]) -> i64 {
    f[0] * x[0] + f[1] * x[1] + f[2] * x[2] + f[3]
}

fn term(forms: &[Linear], x: [i64; 3]) -> i64 {
    forms.iter().fold(0, |g, f| gcd(g, linear(f, x)))
}

/// Whether a triple off the rows could still return: twice the inequality
/// s + Σ lower ≤ Σ upper + C.
fn survives(x: [i64; 3], c: i64) -> bool {
    if x.iter().any(|&v| v < 2) {
        return false;
    }
    let upper: i64 = UPPER.iter().map(|&(w, forms)| w * term(forms, x)).sum();
    let lower: i64 = LOWER.iter().map(|forms| 2 * term(forms, x)).sum();
    2 * (x[0] + x[1] + x[2]) + lower <= upper + 2 * c
}

fn on_plane(x: [i64; 3]) -> bool {
    PLANES.iter().any(|f| linear(f, x) == 0)
}

fn on_row(x: [i64; 3]) -> bool {
    ROWS.iter().any(|eqs| eqs.iter().all(|f| linear(f, x) == 0))
}

/// An exact rational, denominator positive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Q(i128, i128);

impl Q {
    fn new(n: i128, d: i128) -> Q {
        let g = gcd128(n, d) * d.signum();
        Q(n / g, d / g)
    }
    fn int(n: i64) -> Q {
        Q(n as i128, 1)
    }
    fn add(self, o: Q) -> Q {
        Q::new(self.0 * o.1 + o.0 * self.1, self.1 * o.1)
    }
    fn sub(self, o: Q) -> Q {
        Q::new(self.0 * o.1 - o.0 * self.1, self.1 * o.1)
    }
    fn mul(self, o: Q) -> Q {
        Q::new(self.0 * o.0, self.1 * o.1)
    }
    fn div(self, o: Q) -> Q {
        Q::new(self.0 * o.1, self.1 * o.0)
    }
    fn floor(self) -> i64 {
        self.0.div_euclid(self.1) as i64
    }
    fn ceil(self) -> i64 {
        -(-self.0).div_euclid(self.1) as i64
    }
}

impl PartialOrd for Q {
    fn partial_cmp(&self, o: &Q) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Q {
    fn cmp(&self, o: &Q) -> Ordering {
        (self.0 * o.1).cmp(&(o.0 * self.1))
    }
}

fn neg(f: &[i64]) -> Form {
    f.iter().map(|x| -x).collect()
}

fn with(cons: &[Form], f: Form) -> Vec<Form> {
    let mut out = cons.to_vec();
    out.push(f);
    out
}

fn dot(f: &[i64], r: &[i64]) -> i128 {
    r.iter().zip(f).map(|(&a, &b)| a as i128 * b as i128).sum()
}

fn at(f: &[i64], v: &[Q]) -> Q {
    v.iter()
        .zip(f)
        .fold(Q::int(f[v.len()]), |acc, (x, &c)| acc.add(x.mul(Q::int(c))))
}

fn combinations(n: usize, k: usize) -> Vec<Vec<usize>> {
    let mut out = vec![];
    if k > n {
        return out;
    }
    let mut pick: Vec<usize> = (0..k).collect();
    loop {
        out.push(pick.clone());
        let Some(i) = (0..k).rev().find(|&i| pick[i] != i + n - k) else {
            return out;
        };
        pick[i] += 1;
        for j in i + 1..k {
            pick[j] = pick[j - 1] + 1;
        }
    }
}

/// The point where d of the constraints are tight, if they are independent.
fn tight(rows: &[&Form], d: usize) -> Option<Vec<Q>> {
    let mut a: Vec<Vec<Q>> = rows
        .iter()
        .map(|f| {
            f[..d]
                .iter()
                .map(|&x| Q::int(x))
                .chain([Q::int(-f[d])])
                .collect()
        })
        .collect();
    for c in 0..d {
        let p = (c..d).find(|&i| a[i][c].0 != 0)?;
        a.swap(c, p);
        let pivot = a[c].clone();
        for (i, row) in a.iter_mut().enumerate() {
            if i != c && row[c].0 != 0 {
                let f = row[c].div(pivot[c]);
                for (x, y) in row.iter_mut().zip(&pivot) {
                    *x = x.sub(f.mul(*y));
                }
            }
        }
    }
    Some((0..d).map(|i| a[i][d].div(a[i][i])).collect())
}

/// The vertices of {t : f(t) ≥ 0 for every f}; the region is always pointed,
/// so it is nonempty exactly when this is.
fn vertices(cons: &[Form], d: usize) -> Vec<Vec<Q>> {
    combinations(cons.len(), d)
        .into_iter()
        .filter_map(|s| {
            let v = tight(&s.iter().map(|&i| &cons[i]).collect::<Vec<_>>(), d)?;
            cons.iter().all(|f| at(f, &v) >= Q::int(0)).then_some(v)
        })
        .collect()
}

fn feasible(cons: &[Form], d: usize) -> bool {
    !vertices(cons, d).is_empty()
}

/// The extreme rays of the recession cone, each tight on d − 1 constraints.
fn rays(cons: &[Form], d: usize) -> Vec<Form> {
    let mut candidates: Vec<Form> = vec![];
    match d {
        0 => {}
        1 => candidates = vec![vec![1], vec![-1]],
        2 => {
            for f in cons {
                candidates.push(vec![-f[1], f[0]]);
                candidates.push(vec![f[1], -f[0]]);
            }
        }
        _ => {
            for s in combinations(cons.len(), 2) {
                let (u, v) = (&cons[s[0]], &cons[s[1]]);
                let w = vec![
                    u[1] * v[2] - u[2] * v[1],
                    u[2] * v[0] - u[0] * v[2],
                    u[0] * v[1] - u[1] * v[0],
                ];
                if w.iter().any(|&x| x != 0) {
                    candidates.push(neg(&w));
                    candidates.push(w);
                }
            }
        }
    }
    candidates
        .into_iter()
        .filter(|r| r.iter().any(|&x| x != 0) && cons.iter().all(|f| dot(f, r) >= 0))
        .collect()
}

/// +1 if h ≥ 0 at every rational point of the region, −1 if h ≤ 0, else 0.
fn sign(cons: &[Form], d: usize, h: &Form) -> i64 {
    let mut below = neg(h);
    below[d] -= 1;
    let mut above = h.clone();
    above[d] -= 1;
    if !feasible(&with(cons, below), d) {
        1
    } else if !feasible(&with(cons, above), d) {
        -1
    } else {
        0
    }
}

/// How a gcd of affine forms behaves on a stratum: identically zero, bounded
/// by a constant, equal to the absolute value of one form, or free.
enum Kind {
    Zero,
    Bounded(i64),
    Exact(Form),
    Free,
}

fn classify(forms: Vec<Form>, d: usize) -> Kind {
    let mut rows: Vec<Form> = forms
        .into_iter()
        .filter(|f| f.iter().any(|&x| x != 0))
        .collect();
    if rows.is_empty() {
        return Kind::Zero;
    }
    let mut r = 0;
    for col in 0..d {
        loop {
            let nz: Vec<usize> = (r..rows.len()).filter(|&i| rows[i][col] != 0).collect();
            if nz.len() <= 1 {
                break;
            }
            let i0 = *nz.iter().min_by_key(|&&i| rows[i][col].abs()).unwrap();
            let pivot = rows[i0].clone();
            for &i in &nz {
                if i != i0 {
                    let q = floor_div(rows[i][col], pivot[col]);
                    for (x, y) in rows[i].iter_mut().zip(&pivot) {
                        *x -= q * y;
                    }
                }
            }
        }
        if let Some(i0) = (r..rows.len()).find(|&i| rows[i][col] != 0) {
            rows.swap(r, i0);
            r += 1;
        }
    }
    let c0 = rows[r..].iter().fold(0, |g, row| gcd(g, row[d]));
    match (c0, r) {
        (0, 0) => Kind::Zero,
        (0, 1) => Kind::Exact(rows[0].clone()),
        (0, _) => Kind::Free,
        _ => Kind::Bounded(c0),
    }
}

/// The integer points of h = 0 as t₀ + N t′, for h with coprime linear part.
fn hyperplane(h: &Form, d: usize) -> (Vec<Vec<i64>>, Vec<i64>) {
    let mut u: Vec<Vec<i64>> = (0..d)
        .map(|i| (0..d).map(|j| i64::from(i == j)).collect())
        .collect();
    let mut a = h[..d].to_vec();
    while a.iter().filter(|&&x| x != 0).count() > 1 {
        let nz: Vec<usize> = (0..d).filter(|&j| a[j] != 0).collect();
        let j0 = *nz.iter().min_by_key(|&&j| a[j].abs()).unwrap();
        for &j in &nz {
            if j != j0 {
                let q = floor_div(a[j], a[j0]);
                a[j] -= q * a[j0];
                for row in &mut u {
                    row[j] -= q * row[j0];
                }
            }
        }
    }
    let j0 = (0..d).find(|&j| a[j] != 0).unwrap();
    let s0 = -h[d] / a[j0];
    let t0 = (0..d).map(|i| u[i][j0] * s0).collect();
    let basis = (0..d)
        .map(|i| (0..d).filter(|&j| j != j0).map(|j| u[i][j]).collect())
        .collect();
    (basis, t0)
}

fn restrict(f: &[i64], basis: &[Vec<i64>], t0: &[i64], d: usize) -> Form {
    let mut out: Form = (0..d - 1)
        .map(|j| (0..d).map(|i| f[i] * basis[i][j]).sum())
        .collect();
    out.push((0..d).map(|i| f[i] * t0[i]).sum::<i64>() + f[d]);
    out
}

/// A stratum: (p₁, p₂, p) = M t + c over integer t ∈ ℤᵈ in a polyhedron.
#[derive(Clone)]
struct Stratum {
    m: [Form; 3],
    c: [i64; 3],
    cons: Vec<Form>,
}

impl Stratum {
    fn d(&self) -> usize {
        self.m[0].len()
    }
    fn compose(&self, f: &Linear) -> Form {
        let d = self.d();
        let mut out: Form = (0..d)
            .map(|j| (0..3).map(|k| f[k] * self.m[k][j]).sum())
            .collect();
        out.push((0..3).map(|k| f[k] * self.c[k]).sum::<i64>() + f[3]);
        out
    }
    fn point(&self, t: &[i64]) -> [i64; 3] {
        std::array::from_fn(|k| {
            self.c[k] + t.iter().zip(&self.m[k]).map(|(a, b)| a * b).sum::<i64>()
        })
    }
    fn within(&self, cons: Vec<Form>) -> Stratum {
        Stratum {
            m: self.m.clone(),
            c: self.c,
            cons,
        }
    }
    fn on(&self, h: &Form) -> Stratum {
        let d = self.d();
        let (basis, t0) = hyperplane(h, d);
        Stratum {
            m: std::array::from_fn(|k| {
                (0..d - 1)
                    .map(|j| (0..d).map(|i| self.m[k][i] * basis[i][j]).sum())
                    .collect()
            }),
            c: std::array::from_fn(|k| {
                self.c[k] + (0..d).map(|i| self.m[k][i] * t0[i]).sum::<i64>()
            }),
            cons: self
                .cons
                .iter()
                .map(|f| restrict(f, &basis, &t0, d))
                .collect(),
        }
    }
    fn on_row(&self) -> bool {
        ROWS.iter()
            .any(|eqs| eqs.iter().all(|f| self.compose(f).iter().all(|&x| x == 0)))
    }
}

/// The stratification of one region under one excess constant.
struct Strata {
    c: i64,
    residual: BTreeSet<[i64; 3]>,
    unbounded: Vec<Stratum>,
    hyperplanes: usize,
}

impl Strata {
    fn new(c: i64) -> Strata {
        Strata {
            c,
            residual: BTreeSet::new(),
            unbounded: vec![],
            hyperplanes: 0,
        }
    }

    /// Every integer point of a bounded region that survives the inequality.
    fn enumerate(&mut self, z: &Stratum) {
        let d = z.d();
        let vs = vertices(&z.cons, d);
        if vs.is_empty() {
            return;
        }
        let lo: Vec<i64> = (0..d)
            .map(|j| vs.iter().map(|v| v[j].floor()).min().unwrap())
            .collect();
        let hi: Vec<i64> = (0..d)
            .map(|j| vs.iter().map(|v| v[j].ceil()).max().unwrap())
            .collect();
        let mut t = lo.clone();
        loop {
            if z.cons.iter().all(|f| dot(f, &t) + f[d] as i128 >= 0) {
                let x = z.point(&t);
                if survives(x, self.c) {
                    self.residual.insert(x);
                }
            }
            let mut j = d;
            loop {
                if j == 0 {
                    return;
                }
                j -= 1;
                if t[j] < hi[j] {
                    t[j] += 1;
                    break;
                }
                t[j] = lo[j];
            }
        }
    }

    /// A region with no free gcd left, or one too thin to split further.
    fn settle(&mut self, z: Stratum) {
        if feasible(&z.cons, z.d()) {
            if rays(&z.cons, z.d()).is_empty() {
                self.enumerate(&z)
            } else {
                self.unbounded.push(z)
            }
        }
    }

    fn split(&mut self, z: Stratum, h: Form) {
        let d = z.d();
        let mut below = neg(&h);
        below[d] -= 1;
        self.process(z.within(with(&z.cons, h)));
        self.process(z.within(with(&z.cons, below)));
    }

    fn process(&mut self, z: Stratum) {
        let d = z.d();
        if d == 0 {
            if survives(z.c, self.c) {
                self.residual.insert(z.c);
            }
            return;
        }
        if !feasible(&z.cons, d) {
            return;
        }
        let s = z.compose(&[1, 1, 1, 0]);
        // Twice the margin: 2s − 2(C − 5), raised by the exact lower gcds and
        // lowered by the bounded and exact upper ones.
        let mut lam: Form = s.iter().map(|x| 2 * x).collect();
        lam[d] -= 2 * (self.c - LOWER.len() as i64);
        let mut free = vec![];
        for forms in LOWER {
            if let Kind::Exact(h) = classify(forms.iter().map(|f| z.compose(f)).collect(), d) {
                match sign(&z.cons, d, &h) {
                    0 => return self.split(z, h),
                    sg => {
                        for j in 0..=d {
                            lam[j] += 2 * sg * h[j];
                        }
                        lam[d] -= 2;
                    }
                }
            }
        }
        for (i, &(w, forms)) in UPPER.iter().enumerate() {
            match classify(forms.iter().map(|f| z.compose(f)).collect(), d) {
                Kind::Zero => {}
                Kind::Bounded(b) => lam[d] -= w * b,
                Kind::Exact(h) => match sign(&z.cons, d, &h) {
                    0 => return self.split(z, h),
                    sg => {
                        for j in 0..=d {
                            lam[j] -= w * sg * h[j];
                        }
                    }
                },
                Kind::Free => free.push(i),
            }
        }
        if free.is_empty() {
            let region = with(&z.cons, neg(&lam));
            return self.settle(z.within(region));
        }
        let edges = rays(&z.cons, d);
        let Some(kappa) = edges.iter().map(|r| Q::new(dot(&lam, r), dot(&s, r))).min() else {
            return self.enumerate(&z);
        };
        if kappa <= Q::int(0) {
            return self.unbounded.push(z);
        }
        // Below the margin ¾κ·s the region is bounded and enumerated; above
        // it, some free gcd is at least ¾κ·s / W.
        let kp = kappa.mul(Q::new(3, 4));
        let g: Form = (0..=d)
            .map(|j| kp.0 as i64 * s[j] - kp.1 as i64 * lam[j])
            .collect();
        self.settle(z.within(with(&z.cons, g.clone())));
        let above = z.within(with(&z.cons, neg(&g)));
        if !feasible(&above.cons, d) {
            return;
        }
        self.split_free_gcds(&above, &s, kp, &free);
    }

    fn split_free_gcds(&mut self, above: &Stratum, s: &Form, kp: Q, free: &[usize]) {
        let d = above.d();
        let w: i64 = free.iter().map(|&i| UPPER[i].0).sum();
        let corners = vertices(&above.cons, d);
        let edges = rays(&above.cons, d);
        // ⌊W·sup(f/s)/κ′⌋ bounds f/gcd on the region, for any form f.
        let bound = |f: &Form| -> i64 {
            let sup = corners
                .iter()
                .map(|v| at(f, v).div(at(s, v)))
                .chain(edges.iter().map(|r| Q::new(dot(f, r), dot(s, r))))
                .max()
                .unwrap()
                .max(Q::int(0));
            Q::int(w).mul(sup).div(kp).floor()
        };
        let mut seen = BTreeSet::new();
        for &i in free {
            let forms: Vec<Form> = UPPER[i].1.iter().map(|f| above.compose(f)).collect();
            let mut best: Option<(i64, usize, usize, [i64; 4])> = None;
            for pair in combinations(forms.len(), 2) {
                let (f, g) = (&forms[pair[0]], &forms[pair[1]]);
                let independent = (0..d).any(|a| (0..d).any(|b| f[a] * g[b] != f[b] * g[a]));
                if !independent {
                    continue;
                }
                let range = [-bound(&neg(f)), bound(f), -bound(&neg(g)), bound(g)];
                let size = (range[1] - range[0] + 1) * (range[3] - range[2] + 1);
                if best.is_none_or(|b| size < b.0) {
                    best = Some((size, pair[0], pair[1], range));
                }
            }
            let (_, a, b, range) = best.expect("a free gcd has two independent forms");
            // At a point where this gcd wins, (f_a, f_b) = gcd·(u, v), so
            // v·f_a − u·f_b = 0 with (u, v) primitive and inside the range.
            for u in range[0]..=range[1] {
                for v in range[2]..=range[3] {
                    if gcd(u, v) != 1 {
                        continue;
                    }
                    let mut h: Form = (0..=d).map(|j| v * forms[a][j] - u * forms[b][j]).collect();
                    let content = h[..d].iter().fold(0, |g, &x| gcd(g, x));
                    if content == 0 || h[d] % content != 0 {
                        continue;
                    }
                    for x in &mut h {
                        *x /= content;
                    }
                    let flipped = neg(&h);
                    if h < flipped {
                        h = flipped;
                    }
                    if seen.insert(h.clone()) {
                        self.hyperplanes += 1;
                        self.process(above.on(&h));
                    }
                }
            }
        }
    }
}

/// Φₙ as the Möbius product of the binomials xᵈ − 1, d | n.
fn cyclotomic(n: usize) -> Poly {
    let mobius = |mut m: usize| {
        let mut sign = 1;
        let mut q = 2;
        while q * q <= m {
            if m.is_multiple_of(q) {
                m /= q;
                if m.is_multiple_of(q) {
                    return 0;
                }
                sign = -sign;
            }
            q += 1;
        }
        if m > 1 { -sign } else { sign }
    };
    let divisors: Vec<usize> = (1..=n).filter(|&d| n.is_multiple_of(d)).collect();
    let mut p: Poly = vec![1];
    for &d in &divisors {
        if mobius(n / d) == 1 {
            let mut next = vec![0; p.len() + d];
            for (i, &c) in p.iter().enumerate() {
                next[i + d] += c;
                next[i] -= c;
            }
            p = next;
        }
    }
    for &d in &divisors {
        if mobius(n / d) == -1 {
            let mut q = vec![0; p.len() - d];
            for k in (0..q.len()).rev() {
                q[k] = p[k + d];
                p[k] += q[k];
            }
            assert!(p[..d].iter().all(|&x| x == 0), "x^{d} − 1 divides");
            p = q;
        }
    }
    p
}

/// The backward law X³·L = T/x with every factor of x removed.
fn law(x: [i64; 3]) -> Poly {
    let mut t = triples(x[0] as usize, x[1] as usize, x[2] as usize);
    while t.last() == Some(&0) {
        t.pop();
    }
    let low = t.iter().position(|&c| c != 0).unwrap();
    t.split_off(low)
}

/// The multiplicity of Φₙ in a polynomial.
fn multiplicity(p: &[i128], phi: &[i128]) -> usize {
    let mut p = p.to_vec();
    let mut m = 0;
    while let Some(q) = quotient(&p, phi) {
        p = q;
        m += 1;
    }
    m
}

/// The multiplicity of each root order of the law, over every order the
/// root-order law allows.
fn root_orders(
    x: [i64; 3],
    sporadic: &BTreeSet<(usize, [usize; 4])>,
    cache: &mut BTreeMap<usize, Poly>,
) -> BTreeMap<usize, usize> {
    let t = law(x);
    let [p1, p2, p] = x.map(|v| v as usize);
    let mut out = BTreeMap::new();
    // Shared, paired and doubled orders divide 2·max + 2; sporadic ones are at
    // most 30.
    for n in 1..=(2 * p1.max(p2).max(p) + 2).max(30) {
        if n > 1 && !star_root(p1, p2, p, n, sporadic) {
            continue;
        }
        let phi = cache.entry(n).or_insert_with(|| cyclotomic(n));
        let m = multiplicity(&t, phi);
        if m > 0 {
            out.insert(n, m);
        }
    }
    out
}

fn sporadic() -> BTreeSet<(usize, [usize; 4])> {
    [12, 18, 24, 30]
        .into_iter()
        .flat_map(sporadic_quadruples)
        .collect()
}

#[test]
fn every_excess_root_of_the_star_law_sits_on_a_row_the_quadric_or_an_order_four_or_six_plane() {
    let sporadic = sporadic();
    let mut cache = BTreeMap::new();
    for p1 in 2..=14_i64 {
        for p2 in 2..=14_i64 {
            for p in 2..=40_i64 {
                let x = [p1, p2, p];
                let s = p1 + p2 + p;
                let orders = root_orders(x, &sporadic, &mut cache);
                assert_eq!(orders[&1], 3, "{x:?}: L(1) = V > 0");
                let row = on_row(x);
                let quadric = p1 * p2 == p * (p1 + p2);
                let (mut excess, mut deficit) = (0, 0);
                for n in 2..=(2 * p1.max(p2).max(p) + 2).max(30) {
                    let at = |e: i64| e % n == 0;
                    let k1 = [p1, p2, p + 1].into_iter().filter(|&e| at(e)).count();
                    let k2 = [p, p1 + p2].into_iter().filter(|&e| at(e)).count();
                    let m = orders.get(&(n as usize)).copied().unwrap_or(0);
                    let phi = totient(n as usize) as i64;
                    deficit += phi * k2.saturating_sub(k1) as i64;
                    assert!(m >= k1.min(k2), "{x:?} at order {n}");
                    if k1 != k2 {
                        assert_eq!(m, k1.min(k2), "{x:?} at order {n}");
                        continue;
                    }
                    let ex = m - k1;
                    excess += phi * ex as i64;
                    // A balance root's first zero is its baseline, counted in B.
                    let beyond = if k1 == 0 { m.saturating_sub(1) } else { ex };
                    if beyond == 0 || row || (matches!(n, 4 | 6) && on_plane(x)) {
                        continue;
                    }
                    assert_eq!(k1, 2, "{x:?}: excess at order {n} off the rows and planes");
                    assert!(quadric, "{x:?}: excess at a shared root off the quadric");
                    assert!(n == 2 || m == 3, "{x:?}: order {n} on the quadric");
                }
                let g12p = term(&[[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0]], x);
                let closed = s - UPPER[..4].iter().map(|&(_, f)| term(f, x)).sum::<i64>()
                    + g12p
                    + term(LOWER[0], x);
                assert_eq!(deficit, closed, "{x:?}: Δ");
                let returns =
                    orders.iter().map(|(&n, &m)| totient(n) * m).sum::<usize>() == (s - 1) as usize;
                assert_eq!(returns, excess == deficit - 2, "{x:?}: degree count");
                let sorted = (p1.min(p2) as usize, p1.max(p2) as usize, p as usize);
                let sporadic_return = matches!(sorted, (2, 3, 9) | (2, 3, 14));
                assert_eq!(
                    returns,
                    identity_row(sorted.0, sorted.1, sorted.2) || sporadic_return,
                    "{x:?}"
                );
                if !row {
                    // Twice: excess ≤ |B| bound + (g₁₂ₚ + 5) + 32 on the planes.
                    let pairs = 2 * (term(UPPER[4].1, x) + term(UPPER[5].1, x) + 2)
                        - 2 * LOWER[1..].iter().map(|f| term(f, x)).sum::<i64>();
                    let doubles: i64 = UPPER[6..].iter().map(|&(_, f)| term(f, x)).sum();
                    let small = if on_plane(x) { 32 } else { 0 };
                    assert!(
                        2 * excess <= pairs + doubles + 2 * (26 + g12p + 5 + small),
                        "{x:?}: excess {excess}"
                    );
                }
            }
        }
    }
}

/// The sixteen signed monomials of T, each exponent a linear form.
fn monomials() -> Vec<(i128, Linear)> {
    let mut out = vec![];
    let first: [Linear; 3] = [[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 1]];
    let second: [Linear; 3] = [[0, 0, 0, 1], [0, 0, 1, 0], [1, 1, 0, 0]];
    for (sign, ends) in [(1, first), (-1, second)] {
        for mask in 0..8_u32 {
            let mut e = [0; 4];
            for (i, end) in ends.iter().enumerate() {
                if mask >> i & 1 == 1 {
                    for j in 0..4 {
                        e[j] += end[j];
                    }
                }
            }
            out.push((
                if mask.count_ones() % 2 == 1 {
                    sign
                } else {
                    -sign
                },
                e,
            ));
        }
    }
    out
}

#[test]
fn every_double_single_or_balance_root_through_order_thirty_solves_onto_a_row_or_small_order_plane()
{
    let terms = monomials();
    let zero = |v: &[i128]| v.iter().all(|&c| c == 0);
    for n in 2..=30_i64 {
        let phi = cyclotomic(n as usize);
        let deg = phi.len() - 1;
        // x^k mod Φₙ for k < n.
        let mut power = Vec::with_capacity(n as usize);
        let mut cur = vec![0_i128; deg];
        cur[0] = 1;
        for _ in 0..n {
            power.push(cur.clone());
            let top = cur[deg - 1];
            cur.rotate_right(1);
            cur[0] = 0;
            for (c, &f) in cur.iter_mut().zip(&phi) {
                *c -= top * f;
            }
        }
        for r1 in 0..n {
            for r2 in 0..n {
                for r in 0..n {
                    let res = [r1, r2, r];
                    let at = |e: i64| e.rem_euclid(n) == 0;
                    let k1 = [r1, r2, r + 1].into_iter().filter(|&e| at(e)).count();
                    let k2 = [r, r1 + r2].into_iter().filter(|&e| at(e)).count();
                    if k1 != k2 || k1 == 2 {
                        continue;
                    }
                    let exps: Vec<usize> = terms
                        .iter()
                        .map(|(_, e)| linear(e, res).rem_euclid(n) as usize)
                        .collect();
                    let mut value = vec![0_i128; deg];
                    for ((c, _), &k) in terms.iter().zip(&exps) {
                        for (v, &q) in value.iter_mut().zip(&power[k]) {
                            *v += c * q;
                        }
                    }
                    if !zero(&value) {
                        continue;
                    }
                    // ζT′(ζ) = Σ c·E(p₁, p₂, p, 1)·ζ^E, linear in the parameters.
                    let rows: Vec<Poly> = (0..deg)
                        .map(|i| {
                            (0..4)
                                .map(|col| {
                                    terms
                                        .iter()
                                        .zip(&exps)
                                        .map(|((c, e), &k)| c * e[col] as i128 * power[k][i])
                                        .sum()
                                })
                                .collect()
                        })
                        .collect();
                    let base = rank(rows.clone());
                    let spans = |f: &[i64]| {
                        let mut m = rows.clone();
                        m.push(f.iter().map(|&x| x as i128).collect());
                        rank(m) == base
                    };
                    if spans(&[0, 0, 0, 1]) {
                        continue;
                    }
                    if ROWS.iter().any(|eqs| eqs.iter().all(|f| spans(f))) {
                        continue;
                    }
                    if matches!(n, 4 | 6) && PLANES.iter().any(|f| spans(f)) {
                        continue;
                    }
                    // Otherwise some equation of the solution set fails this
                    // residue class, or pins a coordinate below two.
                    let solved = echelon(&rows);
                    let excluded = solved.iter().any(|row| {
                        let scale = row.iter().fold(1, |l, q| l / gcd128(l, q.1) * q.1);
                        let a: Vec<i128> = row.iter().map(|q| q.0 * (scale / q.1)).collect();
                        let class = (0..3).map(|j| a[j] * res[j] as i128).sum::<i128>() + a[3];
                        let lead = row.iter().position(|q| q.0 != 0).unwrap();
                        let alone = (0..3).all(|j| j == lead || row[j].0 == 0);
                        let v = Q::int(0).sub(row[3]);
                        class.rem_euclid(n as i128) != 0 || (alone && (v.1 != 1 || v.0 < 2))
                    });
                    assert!(
                        excluded,
                        "order {n}, residues {res:?}: excess on {solved:?}"
                    );
                }
            }
        }
    }
}

/// The reduced row echelon form over ℚ, zero rows dropped.
fn echelon(rows: &[Poly]) -> Vec<Vec<Q>> {
    let mut a: Vec<Vec<Q>> = rows
        .iter()
        .map(|r| r.iter().map(|&x| Q(x, 1)).collect())
        .collect();
    let mut r = 0;
    for c in 0..a[0].len() {
        let Some(p) = (r..a.len()).find(|&i| a[i][c].0 != 0) else {
            continue;
        };
        a.swap(r, p);
        let lead = a[r][c];
        for x in &mut a[r] {
            *x = x.div(lead);
        }
        let pivot = a[r].clone();
        for (i, row) in a.iter_mut().enumerate() {
            if i != r && row[c].0 != 0 {
                let f = row[c];
                for (x, y) in row.iter_mut().zip(&pivot) {
                    *x = x.sub(f.mul(*y));
                }
            }
        }
        r += 1;
    }
    a.truncate(r);
    a
}

#[test]
fn every_backward_star_return_with_parameters_at_least_two_is_a_row_or_one_of_two_sporadic_triples()
{
    let full = Stratum {
        m: [vec![1, 0, 0], vec![0, 1, 0], vec![0, 0, 1]],
        c: [0, 0, 0],
        cons: vec![vec![1, 0, 0, -2], vec![0, 1, 0, -2], vec![0, 0, 1, -2]],
    };
    let mut generic = Strata::new(GENERIC);
    generic.process(full.clone());
    let mut small = Strata::new(SMALL_ORDER);
    for plane in PLANES {
        let mut h: Form = plane.to_vec();
        let content = h[..3].iter().fold(0, |g, &x| gcd(g, x));
        for x in &mut h {
            *x /= content;
        }
        small.process(full.on(&h));
    }
    for strata in [&generic, &small] {
        for z in &strata.unbounded {
            assert!(
                z.on_row(),
                "unbounded stratum off the rows: {:?} {:?}",
                z.m,
                z.c
            );
        }
    }
    let sporadic = sporadic();
    let mut cache = BTreeMap::new();
    let (mut decided, mut largest) = (0, 0);
    let mut found = BTreeSet::new();
    for &x in generic.residual.union(&small.residual) {
        if on_row(x) {
            continue;
        }
        decided += 1;
        largest = largest.max(x[0] + x[1] + x[2]);
        let orders = root_orders(x, &sporadic, &mut cache);
        let degree = orders.iter().map(|(&n, &m)| totient(n) * m).sum::<usize>();
        if degree == (x[0] + x[1] + x[2] - 1) as usize {
            found.insert(x);
        }
    }
    eprintln!(
        "{} + {} unbounded strata on rows, {} + {} hyperplanes, {} + {} residual triples, \
         {decided} off the rows decided by division, s ≤ {largest}",
        generic.unbounded.len(),
        small.unbounded.len(),
        generic.hyperplanes,
        small.hyperplanes,
        generic.residual.len(),
        small.residual.len()
    );
    assert_eq!(
        found,
        BTreeSet::from([[2, 3, 9], [3, 2, 9], [2, 3, 14], [3, 2, 14]])
    );
}

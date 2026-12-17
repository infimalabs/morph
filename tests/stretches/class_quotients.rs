//! All-node orbit quotients. A fixed root gives one parent per nonroot
//! class. If the central edge is flipped, its two endpoints share the root
//! class and its edge contributes a diagonal 1. See the quartic census.

use super::certificates::{carried, grow, shape, tree_of};
use super::polynomial::{Poly, above, divide, multiply, root_ceiling, top_root_is};
use super::splits::{quartic_candidates, quartic_law};
use std::collections::{BTreeMap, BTreeSet};

const LIMIT: usize = 8;

struct Support {
    parents: Vec<usize>, // edge i has child i+1
    // (edge mask, x exponent, sign) in det(xI-B), and with root deleted.
    terms: Vec<(usize, usize, i128)>,
    minor: Vec<(usize, usize, i128)>,
    perfect: usize,
}

fn supports(n: usize) -> Vec<Support> {
    let mut shapes = BTreeMap::new();
    fn visit(n: usize, p: &mut Vec<usize>, shapes: &mut BTreeMap<String, Vec<usize>>) {
        if p.len() + 1 < n {
            for v in 0..=p.len() {
                p.push(v);
                visit(n, p, shapes);
                p.pop();
            }
        } else {
            // Two leaf classes with the same parent class merge in the
            // coarsest partition. Never enumerate their split multiplicity.
            let mut seen = [false; LIMIT];
            for (i, &parent) in p.iter().enumerate() {
                if !p.contains(&(i + 1)) && std::mem::replace(&mut seen[parent], true) {
                    return;
                }
            }
            let t = tree_of(p.iter().enumerate().map(|(i, &v)| (v, i + 1)));
            shapes.entry(shape(&t, 0, n)).or_insert_with(|| p.clone());
        }
    }
    visit(n, &mut Vec::new(), &mut shapes);
    shapes
        .into_values()
        .map(|parents| {
            let (mut terms, mut minor, mut perfect) = (Vec::new(), Vec::new(), 0);
            for mask in 0_usize..1 << (n - 1) {
                let mut used = 0_usize;
                for (i, &p) in parents.iter().enumerate() {
                    if mask >> i & 1 != 0 {
                        used |= 1 << p | 1 << (i + 1);
                    }
                }
                let k = mask.count_ones() as usize;
                if used.count_ones() as usize != 2 * k {
                    continue;
                }
                let sign = if k.is_multiple_of(2) { 1 } else { -1 };
                let power = n - 2 * k;
                terms.push((mask, power, sign));
                if power == 0 {
                    perfect = mask;
                }
                if used & 1 == 0 {
                    minor.push((mask, power - 1, -sign));
                }
            }
            Support {
                parents,
                terms,
                minor,
                perfect,
            }
        })
        .collect()
}

/// All quartic factors of h(x²), when h is irreducible and totally positive.
/// A proper factor has one sign of each square root (degree four by the
/// tower law); it multiplies its reflection to h(x²).
fn halves(h: &[i128], ceiling: i128) -> Vec<Poly> {
    let mut out = BTreeSet::new();
    let bound = 4 * (ceiling.isqrt() + 1);
    for a in -bound..=bound {
        if (h[3] + a * a) % 2 != 0 {
            continue;
        }
        let b = (h[3] + a * a) / 2;
        for d in [h[0].isqrt(), -h[0].isqrt()] {
            if d * d != h[0] {
                continue;
            }
            let t = 2 * b * d - h[1];
            if t < 0 {
                continue;
            }
            for c in [t.isqrt(), -t.isqrt()] {
                if c * c == t && b * b + 2 * d - 2 * a * c == h[2] {
                    out.insert(vec![d, c, b, a, 1]);
                }
            }
        }
    }
    out.into_iter().collect()
}

#[derive(Default)]
struct Hits {
    trees: BTreeMap<String, Vec<Vec<usize>>>,
    candidates: u64,
}

struct Search<'a> {
    h: &'a [i128],
    support: &'a Support,
    folded: bool,
    degree: usize,
    targets: &'a [Poly],
    order: Vec<usize>,
    weights: [usize; LIMIT],
    degrees: [usize; LIMIT],
    hits: &'a mut Hits,
}

impl Search<'_> {
    // For eight unfolded classes the four positive/negative eigenvalue pairs
    // fill the quotient. Trace B²/2 fixes the sum of the weights and the
    // unique perfect matching fixes the product of its weights.
    fn descend(&mut self, pos: usize, sum: usize, product: usize) {
        if pos == self.order.len() {
            self.hits.candidates += 1;
            let poly = self.polynomial();
            if self.targets[0] == poly[..=self.order.len() + 1] {
                self.certify(&poly);
            }
            return;
        }
        let i = self.order[pos];
        let p = self.support.parents[i];
        let cap = self.degree - self.degrees[p];
        let slots = self.order.len() - pos;
        let matched = self.support.perfect >> i & 1 != 0;
        let mut low = 1;
        let mut high = cap;
        if sum < slots {
            return;
        }
        high = high.min(sum - slots + 1);
        if slots == 1 {
            low = sum;
        }
        if matched
            && (pos + 1 == self.order.len() || self.support.perfect >> self.order[pos + 1] & 1 == 0)
        {
            low = low.max(product);
            high = high.min(product);
        }
        for w in low..=high {
            if matched && !product.is_multiple_of(w) {
                continue;
            }
            self.weights[i] = w;
            self.degrees[p] += w;
            self.descend(
                pos + 1,
                sum - w,
                if matched { product / w } else { product },
            );
            self.degrees[p] -= w;
        }
    }
    /// Assign every positive child count consistent with the degree bound.
    fn all_weights(&mut self, i: usize) {
        if i == self.support.parents.len() {
            self.hits.candidates += 1;
            self.certify(&self.polynomial());
            return;
        }
        let p = self.support.parents[i];
        for w in 1..=self.degree - self.degrees[p] {
            self.weights[i] = w;
            self.degrees[p] += w;
            self.all_weights(i + 1);
            self.degrees[p] -= w;
        }
    }

    fn polynomial(&self) -> [i128; LIMIT + 1] {
        let mut law = [0_i128; LIMIT + 1];
        for &(mut mask, power, mut coefficient) in self
            .support
            .terms
            .iter()
            .chain(self.support.minor.iter().filter(|_| self.folded))
        {
            while mask != 0 {
                coefficient *= self.weights[mask.trailing_zeros() as usize] as i128;
                mask &= mask - 1;
            }
            law[power] += coefficient;
        }
        law
    }

    fn residue(&self, f: &[i128]) -> [i128; 4] {
        let mut r = self.polynomial();
        for i in (4..=self.order.len() + 1).rev() {
            let v = r[i];
            for j in 0..4 {
                r[i - 4 + j] -= v * f[j];
            }
        }
        [r[0], r[1], r[2], r[3]]
    }

    // For m a power of two ≥2, R(w+m*b) ≡ R(w)+m*J(w)*b mod 2m.
    // The Jacobian mod 2 depends only on the initial parity vector.
    fn folded_weights(&mut self, f: &[i128]) {
        let edges = self.order.len();
        for parity in 0..1 << edges {
            for i in 0..edges {
                self.weights[i] = parity >> i & 1;
            }
            let base = self.residue(f);
            if base.iter().any(|v| v & 1 != 0) {
                continue;
            }
            let mut columns = [0; LIMIT];
            for (i, col) in columns.iter_mut().take(edges).enumerate() {
                self.weights[i] += 2;
                for (j, v) in self.residue(f).iter().enumerate() {
                    *col |= ((((v - base[j]) / 2) & 1) as usize) << j;
                }
                self.weights[i] -= 2;
            }
            let mut choices: [Vec<usize>; 16] = Default::default();
            let mut xor = [0; 1 << (LIMIT - 1)];
            choices[0].push(0);
            for mask in 1_usize..1 << edges {
                xor[mask] = xor[mask & (mask - 1)] ^ columns[mask.trailing_zeros() as usize];
                choices[xor[mask]].push(mask);
            }
            self.lift(f, 2, &choices);
        }
    }

    fn lift(&mut self, f: &[i128], m: usize, choices: &[Vec<usize>; 16]) {
        // Least positive representatives bound degrees in every lift.
        let mut degrees = [1; LIMIT];
        for (i, &p) in self.support.parents.iter().enumerate() {
            degrees[p] += if self.weights[i] == 0 {
                m
            } else {
                self.weights[i]
            };
            if degrees[p] > self.degree {
                return;
            }
        }
        let r = self.residue(f);
        if m > self.degree {
            self.hits.candidates += 1;
            if r == [0; 4] {
                self.certify(&self.polynomial());
            }
            return;
        }
        let syndrome = r.iter().enumerate().fold(0, |acc, (j, v)| {
            acc | ((((v / m as i128) & 1) as usize) << j)
        });
        let saved = self.weights;
        for &mask in &choices[syndrome] {
            for (i, w) in self.weights.iter_mut().take(self.order.len()).enumerate() {
                *w = saved[i] + m * (mask >> i & 1);
            }
            self.lift(f, 2 * m, choices);
        }
        self.weights = saved;
    }

    fn certify(&mut self, poly: &[i128]) {
        let n = self.order.len() + 1;
        let law = &poly[..=n];
        let reflected: Vec<_> = law
            .iter()
            .enumerate()
            .map(|(i, &v)| if (n - i).is_multiple_of(2) { v } else { -v })
            .collect();
        let squared: Vec<_> = multiply(law, &reflected).into_iter().step_by(2).collect();
        // The quartic fast paths already establish the factor in B. Other
        // degrees take no shortcuts: reject on the actual squared quotient.
        if self.h.len() != 5 && divide(&squared, self.h).is_none() {
            return;
        }
        if !top_root_is(&squared, self.h) {
            return;
        }

        let mut t = vec![vec![]];
        let mut cells = vec![vec![]; n];
        cells[0].push(0);
        if self.folded {
            cells[0].push(grow(&mut t, 0));
        }
        for (i, &p) in self.support.parents.iter().enumerate() {
            let (previous, next) = cells.split_at_mut(i + 1);
            for &v in &previous[p] {
                for _ in 0..self.weights[i] {
                    next[0].push(grow(&mut t, v));
                }
            }
        }
        // The minimum over representatives is the minimum over all vertices:
        // permutations of identical copies are transitive within each cell.
        let key = cells
            .iter()
            .map(|c| shape(&t, c[0], t.len()))
            .min()
            .unwrap();
        self.hits.trees.entry(key).or_insert_with(|| {
            assert!(carried(&t, self.h));
            t
        });
    }
}

/// Exhaust the given number of all-node classes (summing the rows through k
/// returns all trees with at most k). Degree is bounded by the top root of h:
/// a vertex and its neighbors already contain the star of that degree.
fn search(h: &[i128], n: usize, supports: &[Support], hits: &mut Hits) {
    let d = h.len() - 1;
    assert!((1..=LIMIT).contains(&n));
    // The squared Perron root belongs to the field of the quotient's
    // Perron root, whose degree is at most the matrix size.
    if n < d {
        return;
    }
    let ceiling = root_ceiling(h);
    let degree = if d == 1 { ceiling } else { ceiling - 1 } as usize;
    let halves = if d == 4 { halves(h, ceiling) } else { vec![] };
    let full: Vec<_> = if d == 4 {
        (0..=8)
            .map(|i| if i % 2 == 0 { h[i / 2] } else { 0 })
            .collect()
    } else {
        vec![]
    };
    for s in supports {
        for folded in [false, true] {
            let targets = if folded {
                &halves[..]
            } else {
                std::slice::from_ref(&full)
            };
            if !folded && n / 2 < d {
                continue;
            }
            if d == 4 && (targets.is_empty() || (!folded && s.perfect == 0)) {
                continue;
            }
            // The unsplit degree-eight polynomial has trace zero, whereas a
            // flipped central edge has trace one: no other folded case at k≤8.
            if d == 4 && n == 4 && folded && !targets.iter().any(|p| p[3] == -1) {
                continue;
            }
            let mut order: Vec<_> = (0..n - 1).collect();
            if !folded {
                order.sort_by_key(|&i| s.perfect >> i & 1 == 0);
            }
            let mut degrees = [1; LIMIT];
            degrees[0] = usize::from(folded);
            let mut query = Search {
                h,
                support: s,
                folded,
                degree,
                targets,
                order,
                weights: [0; LIMIT],
                degrees,
                hits,
            };
            if d != 4 {
                query.all_weights(0);
            } else if folded {
                for f in targets {
                    query.folded_weights(f);
                }
            } else {
                query.descend(0, (-h[3]) as usize, h[0] as usize);
            }
        }
    }
}

/// All nonisomorphic witnesses up to the requested all-node class bound,
/// for a monic irreducible totally positive polynomial (ascending powers).
/// At most eight classes. If degree > k, the field-degree obstruction is
/// exact without coefficient arithmetic. Otherwise require roots ≤32;
/// the fixed-width polynomial and edge certificates must fit i128.
fn trees_through(h: &[i128], k: usize) -> BTreeMap<String, Vec<Vec<usize>>> {
    assert!(k <= LIMIT);
    assert!(
        h.len() >= 2 && h.last() == Some(&1),
        "expected a nonconstant monic hub law"
    );
    let d = h.len() - 1;
    if d > k {
        return BTreeMap::new();
    }
    // For d≤8 and roots in (0,32], each coefficient is bounded by the
    // sum of all absolute coefficients, ∏(1+root) ≤33^8. Check this
    // before translating the polynomial to count its roots above 32.
    assert!(
        h.iter()
            .all(|c| c.unsigned_abs() <= 33_u128.pow(LIMIT as u32))
            && above(h, 32, 0) == 0,
        "hub root outside supported arithmetic range"
    );
    let mut hits = Hits::default();
    for n in d..=k {
        search(h, n, &supports(n), &mut hits);
    }
    hits.trees
}

#[test]
fn class_bounds_distinguish_flipped_edges_from_bipartite_quotients() {
    // Folded tree: failing to include the root loop loses both witnesses.
    let folded = quartic_law(12, 22, 9);
    assert!(trees_through(&folded, 4).is_empty());
    assert_eq!(trees_through(&folded, 5).len(), 2);
    // Ordinary quotient: its entire spectrum is required, including the
    // negative conjugates. Several rootings may describe the same tree.
    let ordinary = quartic_law(16, 26, 11);
    assert!(trees_through(&ordinary, 7).is_empty());
    assert_eq!(trees_through(&ordinary, 8).len(), 5);
}

#[test]
fn nonquartic_class_bounds_keep_the_six_vertex_path_and_integer_degree_endpoint() {
    let path = tree_of((1..6).map(|i| (i - 1, i)));
    let cubic = [-1, 6, -5, 1];
    assert!(trees_through(&cubic, 2).is_empty());
    assert!(
        trees_through(&cubic, 3).contains_key(&(0..6).map(|v| shape(&path, v, 6)).min().unwrap())
    );

    // For θ=2 the degree-two center of K₁,₂ attains the bound, and for
    // θ=1 the one-class flipped central edge alone realizes the law.
    assert_eq!(
        trees_through(&[-2, 1], 2).into_values().collect::<Vec<_>>(),
        [tree_of([(0, 1), (0, 2)])]
    );
    assert_eq!(
        trees_through(&[-1, 1], 1).into_values().collect::<Vec<_>>(),
        [tree_of([(0, 1)])]
    );
    // At θ=4 the unfolded four-leaf star and a folded pair of hubs with
    // two leaves apiece are nonisomorphic and exhaust the two-class case.
    let mut sizes: Vec<_> = trees_through(&[-4, 1], 2).values().map(Vec::len).collect();
    sizes.sort_unstable();
    assert_eq!(sizes, [5, 6]);
    assert!(trees_through(&[-32, 1], 2).values().any(|t| t.len() == 33));
}

#[test]
#[should_panic(expected = "hub root outside supported arithmetic range")]
fn unsupported_root_is_not_an_empty_search() {
    trees_through(&[-33, 1], 2);
}

#[test]
#[ignore = "single-threaded all-node census through eight classes"]
fn eight_adjacency_classes() {
    let candidates = quartic_candidates(16);
    assert_eq!(candidates.len(), 298);
    let laws: Vec<_> = candidates
        .into_iter()
        .chain([(17, 24, 10), (18, 46, 17), (18, 52, 17)])
        .map(|t @ (a, b, c)| (t, quartic_law(a, b, c)))
        .collect();
    let mut found = BTreeSet::new();
    for n in 4..=LIMIT {
        let start = std::time::Instant::now();
        let supports = supports(n);
        let mut assignments = 0;
        for (t, h) in &laws {
            let mut hits = Hits::default();
            search(h, n, &supports, &mut hits);
            assignments += hits.candidates;
            if !hits.trees.is_empty() {
                assert!(t.0 <= 16, "new witness for {t:?}");
                if found.insert(*t) {
                    println!("{t:?} first at {n}: {} trees", hits.trees.len());
                }
            }
        }
        assert_eq!(found.len(), [0, 3, 3, 5, 7][n - 4]);
        println!(
            "k={n}: {} laws, {assignments} final assignments, {:?}",
            found.len(),
            start.elapsed()
        );
    }
}

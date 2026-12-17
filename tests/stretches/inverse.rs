use super::classes::{Classes, FIVE_CLASS_TREES, five, five_classes, four_classes};
use super::polynomial::{Poly, divide, evaluate, multiply, root_ceiling};
use super::splits::{UNREACHED, quartic_candidates, quartic_law};
use std::collections::BTreeSet;

// The characteristic polynomial in the coordinate x = y-u.
fn shifted(h: &[i128], u: i128) -> Poly {
    let mut p = vec![];
    for &c in h.iter().rev() {
        p = if p.is_empty() {
            vec![c]
        } else {
            let mut q = multiply(&p, &[u, 1]);
            q[0] += c;
            q
        };
    }
    p
}

// On a path, P=(x-a)D-bE with all three polynomials monic. D is the
// end-deleted minor. An exact positive b recovers the next rooted minor.
fn peel(p: &[i128], d: &[i128]) -> Option<(i128, i128, Poly)> {
    let n = d.len() - 1;
    let a = d[n - 1] - p[n];
    let mut e = multiply(&[-a, 1], d);
    for (v, w) in e.iter_mut().zip(p) {
        *v -= w;
    }
    e.truncate(n);
    let b = e[n - 1];
    if b <= 0 || e.iter().any(|v| v % b != 0) {
        return None;
    }
    for v in &mut e {
        *v /= b;
    }
    Some((a, b, e))
}

// For distinct outer entries the border products are determined by the
// residues. Two equal outer entries contribute their sum to the residue.
fn border(law: &[i128], outer: &[i128], visit: &mut impl FnMut(Vec<i128>)) {
    if let Some(i) = outer.windows(2).position(|w| w[0] == w[1]) {
        let Some(reduced) = divide(law, &[-outer[i], 1]) else {
            return;
        };
        let mut distinct = outer.to_vec();
        distinct.remove(i);
        // The laws here have simple roots, so there cannot be a third copy
        // of this level, or a second repeated level on these irreducible h(y)(y-r).
        if distinct.windows(2).any(|w| w[0] == w[1]) {
            return;
        }
        border_distinct(&reduced, &distinct, &mut |counts| {
            for b in 1..=counts[i] / 2 {
                let mut copy = counts.clone();
                copy[i] -= b;
                copy.insert(i, b);
                visit(copy);
            }
        });
    } else {
        border_distinct(law, outer, visit);
    }
}

fn border_distinct(law: &[i128], outer: &[i128], visit: &mut impl FnMut(Vec<i128>)) {
    let mut products = Vec::new();
    for &l in outer {
        let gap = outer
            .iter()
            .filter(|&&j| j != l)
            .map(|j| l - j)
            .product::<i128>();
        let value = -evaluate(law, l);
        if value % gap != 0 || value / gap <= 0 {
            return;
        }
        products.push(value / gap);
    }
    visit(products);
}

// Canonical labelled tree, retaining diagonal entries and undirected link
// products, independent of the numbering chosen by the two inverse searches.
fn key(c: &Classes) -> String {
    fn rooted(c: &Classes, at: usize, parent: usize) -> String {
        let mut branches = Vec::new();
        for &(i, j, b) in &c.links {
            let child = if i == at {
                j
            } else if j == at {
                i
            } else {
                continue;
            };
            if child != parent {
                branches.push(format!("{b}:{}", rooted(c, child, at)));
            }
        }
        branches.sort_unstable();
        format!("{}({})", c.diagonal[at], branches.join(","))
    }
    (0..c.diagonal.len())
        .map(|i| rooted(c, i, usize::MAX))
        .min()
        .unwrap()
}

fn inverse(h: &[i128], extra: Option<i128>, out: &mut BTreeSet<String>) {
    let law = extra.map_or_else(|| h.to_vec(), |r| multiply(h, &[-r, 1]));
    let n = law.len() - 1;
    let low = extra.map_or(4, |r| r.min(4));
    let high = root_ceiling(h) - 1;
    let trace = -law[n - 1];
    // The trace of the square bounds the sum of all link products.
    let budget = ((n as i128 - 1) * trace * trace / (n as i128)) / 2 - law[n - 2];
    let keep =
        |diagonal: Vec<i128>, links: Vec<(usize, usize, i128)>, out: &mut BTreeSet<String>| {
            if diagonal.iter().all(|&l| l > low && l <= high) {
                out.insert(key(&Classes { diagonal, links }));
            }
        };
    // Delete the end of a two-link arm u-v-w. The remaining polynomial E
    // after deleting u and v is monic quadratic or cubic. Its trace is known,
    // and E(u)=-H(u)/b. In the cubic case the only free coefficient is fixed
    // by a trial product c of the v-w link. The minor at w follows by division.
    for u in low + 1..=high {
        let p = shifted(&law, u);
        for b in (1..budget).filter(|&b| p[0] % b == 0) {
            let e0 = -p[0] / b;
            for v in low + 1..=high {
                let a = u - v;
                let tr = p[n - 1] - a;
                let trials = if n == 4 {
                    let c = e0 + a * tr - b - p[2];
                    c..=c.min(budget - b)
                } else {
                    1..=budget - b
                };
                for c in trials {
                    if c <= 0 {
                        continue;
                    }
                    let e1 = if n == 4 { tr } else { p[3] + c - a * tr + b };
                    let f0 = a * e0 - b * e1 - p[1];
                    if f0 % c != 0 {
                        continue;
                    }
                    let (e, f) = if n == 4 {
                        (vec![e0, tr, 1], vec![f0 / c, 1])
                    } else {
                        let f1 = e0 + a * e1 - b * tr - p[2];
                        if f1 % c != 0 {
                            continue;
                        }
                        (vec![e0, e1, tr, 1], vec![f0 / c, f1 / c, 1])
                    };
                    if let Some((w, d, s)) = peel(&e, &f) {
                        if n == 4 {
                            keep(
                                vec![u, v, u + w, u - f[0]],
                                vec![(0, 1, b), (1, 2, c), (2, 3, d)],
                                out,
                            );
                        } else if let Some((z, g, _)) = peel(&f, &s) {
                            keep(
                                vec![u, v, u + w, u + z, u - s[0]],
                                vec![(0, 1, b), (1, 2, c), (2, 3, d), (3, 4, g)],
                                out,
                            );
                        }
                    }
                    if n == 5 {
                        // At a fork F is the product of the two leaf factors;
                        // a scalar continued fraction would instead force a path.
                        for l in low + 1 - u..=high - u {
                            let j = -f[1] - l;
                            if l > j || l * j != f[0] {
                                continue;
                            }
                            border(&e, &[l, j], &mut |v2| {
                                keep(
                                    vec![u, v, u + f[1] - e[2], u + l, u + j],
                                    vec![(0, 1, b), (1, 2, c), (2, 3, v2[0]), (2, 4, v2[1])],
                                    out,
                                );
                            });
                        }
                    }
                }
            }
        }
    }
    // For the pure star, every distinct pair of consecutive eigenvalues
    // needs a separating leaf; equality is possible only at the extra root.
    fn stars(
        law: &[i128],
        low: i128,
        high: i128,
        start: i128,
        outer: &mut Vec<i128>,
        out: &mut BTreeSet<String>,
    ) {
        if outer.len() == law.len() - 2 {
            let center = -law[law.len() - 2] - outer.iter().sum::<i128>();
            if center <= low || center > high {
                return;
            }
            border(law, outer, &mut |b| {
                let mut diagonal = vec![center];
                diagonal.extend_from_slice(outer);
                let links = b
                    .into_iter()
                    .enumerate()
                    .map(|(i, p)| (0, i + 1, p))
                    .collect();
                out.insert(key(&Classes { diagonal, links }));
            });
            return;
        }
        for l in start..=high {
            outer.push(l);
            stars(law, low, high, l, outer, out);
            outer.pop();
        }
    }
    stars(&law, low, high, low + 1, &mut Vec::new(), out);
}

#[test]
fn division_recovers_four_and_five_class_lists() {
    for (a, b, c) in quartic_candidates(18) {
        let h = quartic_law(a, b, c);
        let mut found = BTreeSet::new();
        inverse(&h, None, &mut found);
        assert_eq!(
            found,
            four_classes(&h).iter().map(key).collect(),
            "{a} {b} {c}"
        );
    }
    for law @ (a, b, c) in UNREACHED {
        let h = quartic_law(a, b, c);
        if !four_classes(&h).is_empty() {
            continue;
        }
        let mut found = BTreeSet::new();
        for r in 0..root_ceiling(&h) {
            inverse(&h, Some(r), &mut found);
        }
        let expected = if law == (18, 50, 17) {
            let (matrices, _) = five_classes(&h);
            assert_eq!(matrices.len(), 7);
            matrices.iter().map(key).collect()
        } else {
            FIVE_CLASS_TREES
                .iter()
                .filter(|row| row.0 == law)
                .map(|&(_, m, _, _)| key(&five(m)))
                .collect()
        };
        assert_eq!(found, expected, "{law:?}");
    }
}

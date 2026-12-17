use super::super::scaled;
use super::{
    NULL_ROOT, Poly, SPHERICAL, apply, cartan, coxeter, coxeter_element, cyclotomics, det, dot,
    gcd, mul, product, quotient, rank,
};
use std::collections::BTreeMap;

fn residual(mut law: Poly, turns: &BTreeMap<usize, Poly>) -> (usize, Vec<usize>) {
    let mut orders = Vec::new();
    for (&m, phi) in turns {
        while let Some(q) = quotient(&law, phi) {
            orders.push(m);
            law = q;
        }
    }
    (law.len() - 1, orders)
}

#[test]
fn newton_above_the_expanding_rung() {
    use morph::experimental::star::StarLadder;

    let jet = |p: &[i128], x: f64| {
        p.iter()
            .rev()
            .fold((0.0, 0.0), |(v, d), &c| (v * x + c as f64, d * x + v))
    };
    let ladder = StarLadder::new(1, 2).unwrap();
    for n in 10..=30 {
        let p = coxeter(n);
        assert!(scaled(&p, 9, 8) < 0); // exact E_n(9/8) < 0
        let target = ladder.stretch((n - 4) as u32).unwrap();
        let mut x = 2.0;
        for _ in 0..64 {
            let (value, derivative) = jet(&p, x);
            let step = value / derivative;
            if step.abs() <= f64::EPSILON * x {
                break; // exact arithmetic, not binary64, guarantees progress
            }
            let next = x - step;
            assert!(9.0 / 8.0 < next && next < x, "rank {n}: {x} -> {next}");
            x = next;
        }
        assert!((x - target).abs() < 1e-12, "rank {n}: {x} vs {target}");
    }
    // Factor first: direct Horner evaluation can cancel the tiny double zero.
    let q = quotient(&coxeter(9), &[1, -2, 1]).unwrap();
    let (q1, _) = jet(&q, 1.0);
    assert_ne!(q1, 0.0);
    let e = 1e-8;
    let (v, d) = jet(&q, 1.0 + e);
    let ratio = 1.0 - v / (2.0 * v + e * d);
    assert!((ratio - 0.5).abs() < 1e-7);
}

#[test]
fn salem_rungs_to_forty_tabulate_turns_repeats_and_ceilings() {
    let cyclotomic = cyclotomics(40);
    assert_eq!(cyclotomic.keys().max(), Some(&150));
    // Matched-warp discrepancy ceilings, E10 through E40, to four decimals.
    let ceilings: [f64; 31] = [
        0.1460, 0.2439, 0.3098, 0.1774, 0.3862, 0.8167, 3.3932, 3.4843, 0.8876, 1.7996, 14.5393,
        1.8306, 29.4468, 29.5637, 7.4128, 7.4291, 119.0614, 59.6042, 238.6380, 14.9253, 59.7324,
        478.0474, 956.3790, 478.2966, 478.3773, 1913.7530, 1913.9367, 957.0377, 478.5450, 957.1295,
        15314.5484,
    ];
    let mut below_one = vec![];
    println!("n  Salem  turn pairs  repeating  ceiling");
    for (n, ceiling) in (10..).zip(ceilings) {
        let law = coxeter(n);
        let e: Vec<f64> = law.iter().map(|&c| c as f64).collect();
        let (degree, parts) = residual(law, &cyclotomic);
        assert!(degree >= 4 && degree.is_multiple_of(2));
        // Independently predict repeats by Gross–Hironaka–McMullen, Theorem 1.1.
        let mut predicted: Vec<usize> = SPHERICAL
            .iter()
            .filter(|(i, h, _)| n % h == i % h)
            .flat_map(|(_, _, f)| f.iter().copied())
            .chain((n % 2 == 1).then_some(2))
            .chain((n % 3 == 0).then_some(3))
            .collect();
        predicted.sort_unstable();
        predicted.dedup();
        assert_eq!(parts, predicted, "E_{n}");
        // Corollary 1.4: irreducible exactly on seven residues mod 30.
        assert_eq!(
            parts.is_empty(),
            [2, 10, 16, 20, 22, 26, 28].contains(&(n % 30)),
            "E_{n}"
        );
        // E_n(1) = 9 − n < 0 < E_n(2): the Salem root by bisection.
        let value = |x: f64| e.iter().rev().fold(0.0, |acc, c| acc * x + c);
        let (mut lo, mut hi) = (1.0_f64, 2.0_f64);
        assert!(value(lo) < 0.0 && value(hi) > 0.0);
        for _ in 0..60 {
            let mid = (lo + hi) / 2.0;
            *if value(mid) > 0.0 { &mut hi } else { &mut lo } = mid;
        }
        let s = lo;
        assert!(s < morph::ring::Plastic::RHO, "E_{n}");
        let (a, root) = ((s - 1.0) / (s + 1.0), s.sqrt());
        assert!(a * root < 0.161, "E_{n}: the hypothesis holds");
        let d = degree / 2;
        let bound = 2.0_f64.powi(d as i32 - 2) * 4.0 / std::f64::consts::PI
            * ((1.0 - a / root) / (1.0 - a * root)).ln();
        assert!((bound - ceiling).abs() < 1e-4, "E_{n}: {bound}");
        if n == 10 {
            assert!((bound - 0.145_968_2).abs() < 1e-7);
        }
        if bound < 1.0 {
            below_one.push(n);
        }
        println!("{n}  {degree}  {}  {parts:?}  {bound:.4}", d - 1);
    }
    assert_eq!(below_one, [10, 11, 12, 13, 14, 15, 18]);
}

#[test]
fn supersilver_limit() {
    let p = [-1, 0, -2, 1];
    let turns = cyclotomics(8);
    for (n, orders, (lo, hi)) in [
        (3, &[1, 2][..], ((7, 4), (2, 1))),
        (4, &[1, 4], ((2, 1), (17, 8))),
        (5, &[1, 2, 3], ((17, 8), (35, 16))),
    ] {
        let law = salem_rung(&p, n);
        assert!(scaled(&law, lo.0, lo.1) < 0 && scaled(&law, hi.0, hi.1) > 0);
        let (degree, found) = residual(law, &turns);
        assert_eq!(found, orders);
        assert_eq!(degree, 4); // reciprocal quartic after exact division
    }

    let mut beta = 2.2_f64;
    for _ in 0..5 {
        beta -= (beta * beta * (beta - 2.0) - 1.0) / (beta * (3.0 * beta - 4.0));
    }
    for (g2, stretch) in [(1.0, 2.0), ((1.0 + beta) / 3.0, beta)] {
        let q = 1.0 / stretch.sqrt();
        let mu = q + 1.0 / q;
        for depth in [8, 16] {
            let norm = 1.0 + 3.0 * g2 * (1..=depth).map(|j| q.powi(2 * j)).sum::<f64>();
            let bound = 3.0 * g2 * q.powi(2 * depth + 1) / norm;
            // Independent finite-arm elimination: the increasing hub
            // residual crosses zero at the Perron root above the path band.
            let residual = |u: f64| {
                let arm = (0..depth).fold(0.0, |tail, _| 1.0 / (u - tail));
                u - 3.0 * g2 * arm
            };
            assert!(mu - bound > 2.0);
            assert!(residual(mu - bound) < 0.0 && residual(mu) > 0.0);
        }
    }
}

/// `x^k·P − P*`, with `P*` the reversal of `P`: Salem's lower construction.
pub(super) fn salem_rung(p: &[i128], k: usize) -> Poly {
    let mut rung: Poly = vec![0; k + p.len()];
    rung[k..].copy_from_slice(p);
    for (a, b) in rung.iter_mut().zip(p.iter().rev()) {
        *a -= b;
    }
    rung
}

/// The Coxeter law of the unweighted tree on `rank` nodes with these edges.
pub(super) fn tree_law(rank: usize, edges: impl IntoIterator<Item = (usize, usize)>) -> Poly {
    let mut rows = vec![vec![0; rank]; rank];
    for (i, row) in rows.iter_mut().enumerate() {
        row[i] = 2;
    }
    for (i, j) in edges {
        (rows[i][j], rows[j][i]) = (-1, -1);
    }
    let tree = morph::experimental::cartan::Cartan::new(rows).unwrap();
    tree.coxeter_law()
        .unwrap()
        .into_iter()
        .map(i128::from)
        .collect()
}

/// The root where `poly` rises through zero inside `(lo, hi)`, by bisection.
fn crossing(poly: &[i128], (mut lo, mut hi): (f64, f64)) -> f64 {
    let value = |x: f64| poly.iter().rev().fold(0.0, |acc, &c| acc * x + c as f64);
    assert!(value(lo) < 0.0 && value(hi) > 0.0);
    for _ in 0..60 {
        let mid = (lo + hi) / 2.0;
        *if value(mid) > 0.0 { &mut hi } else { &mut lo } = mid;
    }
    lo
}

/// `f(1 + y)`, by Horner's rule.
fn shifted_to_one(f: &[i128]) -> Poly {
    f.iter().rev().fold(Poly::new(), |acc, &c| {
        let mut next = mul(&acc, &[1, 1]);
        next[0] += c;
        next
    })
}

/// Asserts exactly that Salem's rung `D_k = x^k·P − P*` falls through 1 with
/// one root `s_k` above 1, below the next rung's root and below the root
/// `β > 1` of `P`.
///
/// Descartes on `D(1 + y)/y` gives each rung's single root, with the rung
/// negative between 1 and it and positive beyond. The signs of `P*(1 + y)`
/// give `P* < 0` on `[1, ∞)`. So `D_(k+1) = x·D_k + (x − 1)·P*` is negative
/// at `s_k`, and `D_k = x^k·P − P*` is positive at `β`.
fn assert_salem_climb(p: &[i128], k: usize) {
    assert!(p.iter().sum::<i128>() < 0, "P(1) < 0, so β > 1");
    let star: Poly = p.iter().rev().copied().collect();
    let star_shifted = shifted_to_one(&star);
    assert!(star_shifted[0] < 0 && star_shifted.iter().all(|&c| c <= 0));
    let rung = salem_rung(p, k);
    let mut next = mul(&[0, 1], &rung);
    for (a, b) in next.iter_mut().zip(mul(&[-1, 1], &star)) {
        *a += b;
    }
    assert_eq!(salem_rung(p, k + 1), next, "{k}");
    for rung in [rung, next] {
        let shifted = shifted_to_one(&rung);
        assert!(shifted[0] == 0 && shifted[1] < 0, "{k}");
        let signs: Vec<bool> = shifted[1..]
            .iter()
            .filter(|&&c| c != 0)
            .map(|&c| c > 0)
            .collect();
        assert_eq!(signs.windows(2).filter(|w| w[0] != w[1]).count(), 1, "{k}");
    }
}

// Hub 0, distinguished arm 1–2, then m short arms, then the path from 1.
pub(super) fn broom_edges(m: usize, r: usize) -> impl Iterator<Item = (usize, usize)> {
    let start = 3 + 2 * m;
    [(0, 1), (1, 2)]
        .into_iter()
        .chain((0..m).flat_map(|k| [(0, 3 + 2 * k), (3 + 2 * k, 4 + 2 * k)]))
        .chain((start..start + r).map(move |j| (if j == start { 1 } else { j - 1 }, j)))
}

#[test]
fn brooms_climb_to_the_backward_cubic_readings() {
    for m in 1..=6_usize {
        // P = x³ − m·x² − 1, the dial's cubic at charge −m read backward.
        let p: Poly = vec![-1, 0, -(m as i128), 1];
        // Φ₂·Φ₃^(m−1): one half turn, and a third turn for each further arm.
        let turns = (1..m).fold(vec![1, 1], |t: Poly, _| mul(&t, &[1, 1, 1]));
        for r in 0..=20 {
            let law = tree_law(3 + 2 * m + r, broom_edges(m, r));
            let rung = salem_rung(&p, r + 2);
            assert_eq!(mul(&[-1, 1], &law), mul(&turns, &rung), "{m} {r}");
            if law.iter().sum::<i128>() < 0 {
                assert_salem_climb(&p, r + 2);
            }
            // Binary64 resolves the approach for charges −1 to −3.
            if m <= 3 && r == 12 {
                let beta = crossing(&p, (m as f64, m as f64 + 1.0));
                assert!(beta - crossing(&law, (1.0, beta)) < 1e-2, "{m}");
            }
        }
    }
}

#[test]
fn forked_spines_climb_to_the_charge_minus_two_readings() {
    for n in 2..=7_usize {
        // P = xⁿ − 2xⁿ⁻¹ − 1, the dial's charge −2 reading in degree n.
        let mut p: Poly = vec![0; n + 1];
        (p[0], p[n - 1], p[n]) = (-1, -2, 1);
        let beta = crossing(&p, (2.0, 3.0));
        // Φ₂²·(xⁿ + 1)
        let mut tip: Poly = vec![0; n + 1];
        (tip[0], tip[n]) = (1, 1);
        let turns = mul(&[1, 2, 1], &tip);
        for r in 0..=16 {
            // Affine D̃_(2n+2): a spine of 2n − 1 nodes with two leaves at
            // each end, and a path of r nodes grown from the middle node.
            let spine = 2 * n - 1;
            let mut edges: Vec<_> = (1..spine).map(|i| (i - 1, i)).collect();
            edges.extend([(0, spine), (0, spine + 1)]);
            edges.extend([(spine - 1, spine + 2), (spine - 1, spine + 3)]);
            edges.extend(
                (0..r).map(|j| (if j == 0 { n - 1 } else { spine + 3 + j }, spine + 4 + j)),
            );
            let law = tree_law(spine + 4 + r, edges);
            let rung = salem_rung(&p, r + 2);
            assert_eq!(mul(&[-1, 1], &law), mul(&turns, &rung), "{n} {r}");
            // The law at unity is the Cartan determinant.
            assert_eq!(law.iter().sum::<i128>(), -16 * r as i128, "{n} {r}");
            if r > 0 {
                assert_salem_climb(&p, r + 2);
            }
            // Binary64 resolves the approach up to degree five.
            if n <= 5 && r == 12 {
                assert!(beta - crossing(&law, (1.0, beta)) < 1e-2, "{n}");
            }
        }
    }
}

#[test]
fn double_brooms_climb_to_every_metallic_mean() {
    for m in 1..=8_usize {
        let charge = m as i128;
        // Q = x² − m·x − 1, the dial's degree-two reading at charge m.
        let q: Poly = vec![-1, -charge, 1];
        // Φ₂^(2m−2)·(x² − (m − 2)·x + 1): a third, quarter or sixth turn for
        // m = 1, 2, 3, the shear at m = 4, then a growing pair.
        let turns = (1..m).fold(vec![1, 2 - charge, 1], |t: Poly, _| mul(&t, &[1, 2, 1]));
        for r in 0..=16_usize {
            // A hub with a path of r nodes and two neighbours of m leaves each.
            let mut edges = vec![(0, 1), (0, 2)];
            edges.extend((0..m).flat_map(|k| [(1, 3 + k), (2, 3 + m + k)]));
            edges.extend((0..r).map(|j| (if j == 0 { 0 } else { 2 + 2 * m + j }, 3 + 2 * m + j)));
            let law = tree_law(3 + 2 * m + r, edges);
            let rung = salem_rung(&q, r + 2);
            assert_eq!(mul(&[-1, 1], &law), mul(&turns, &rung), "{m} {r}");
            let reach = charge * (r as i128 + 2);
            let det = (1 << (2 * m - 2)) * (4 - charge) * (4 - reach);
            assert_eq!(law.iter().sum::<i128>(), det, "{m} {r}");
            // The stretch climbs exactly once D'(1) = 4 − m(r + 2) < 0.
            if reach > 4 {
                assert_salem_climb(&q, r + 2);
            }
        }
    }
}

// Witnesses beyond the three families, grown at node 0, as (parents, n,
// m, half turns, third turns, companion): E_0 is x·Φ₂^a·Φ₃^b times the
// dial law xⁿ − m·xⁿ⁻¹ − 1 times a Salem companion.
type RungWitness = (&'static [usize], usize, i128, usize, usize, &'static [i128]);
const GROWTH_WITNESSES: [RungWitness; 5] = [
    (
        &[0, 1, 2, 3, 3, 3, 0, 7, 7, 9, 9, 9],
        4,
        3,
        4,
        0,
        &[1, -1, -1, -1, 1],
    ),
    (
        &[0, 1, 1, 3, 3, 3, 3, 0, 8, 8, 10, 10, 10, 10],
        4,
        4,
        6,
        0,
        &[1, -2, -2, -2, 1],
    ),
    (
        &[0, 1, 2, 2, 2, 5, 6, 0, 8, 8, 10, 11, 11, 11],
        5,
        3,
        5,
        0,
        &[1, -2, 1, -2, 1],
    ),
    (
        &[0, 1, 2, 3, 2, 5, 5, 7, 8, 0, 10, 11, 10, 13, 14, 14, 14],
        6,
        3,
        3,
        1,
        &[1, -1, -1, -1, -1, -1, 1],
    ),
    (
        &[0, 1, 2, 2, 4, 4, 6, 7, 7, 0, 10, 11, 12, 10, 14, 15, 15, 15],
        7,
        3,
        5,
        0,
        &[1, -2, 1, -2, 1, -2, 1],
    ),
];

#[test]
fn grown_paths_settle_where_branch_values_sum_to_x() {
    // A tree by parents: node i + 1 hangs from parents[i].
    let tree = |parents: &[usize]| -> Vec<(usize, usize)> {
        parents
            .iter()
            .enumerate()
            .map(|(i, &p)| (p, i + 1))
            .collect()
    };
    // E_v = C_T − C_(T−v): the law a path grown at v climbs toward.
    let settle = |rank: usize, edges: &[(usize, usize)], v: usize| -> Poly {
        let cut = |i: usize| i - usize::from(i > v);
        let rest = edges
            .iter()
            .filter(|&&(a, b)| a != v && b != v)
            .map(|&(a, b)| (cut(a), cut(b)));
        let mut law = tree_law(rank, edges.iter().copied());
        for (a, b) in law.iter_mut().zip(tree_law(rank - 1, rest)) {
            *a -= b;
        }
        law
    };
    // (x − 1)·C_r = x^(r+1)·E_v − E_v* at every node of E8 and of a bushier tree.
    for parents in [&[0, 1, 2, 3, 4, 5, 2][..], &[0, 0, 1, 1, 2, 4, 4, 6]] {
        let rank = parents.len() + 1;
        let edges = tree(parents);
        for v in 0..rank {
            let settled = settle(rank, &edges, v);
            for r in 0..=6 {
                let mut grown = edges.clone();
                grown.extend((0..r).map(|j| (if j == 0 { v } else { rank + j - 1 }, rank + j)));
                let law = tree_law(rank + r, grown);
                assert_eq!(mul(&[-1, 1], &law), salem_rung(&settled, r + 1), "{v} {r}");
            }
        }
    }
    for (parents, n, m, halves, thirds, companion) in GROWTH_WITNESSES {
        let mut dial: Poly = vec![0; n + 1];
        (dial[0], dial[n - 1], dial[n]) = (-1, -m, 1);
        let halves = (0..halves).fold(vec![0, 1], |t: Poly, _| mul(&t, &[1, 1]));
        let turns = (0..thirds).fold(halves, |t, _| mul(&t, &[1, 1, 1]));
        let expected = mul(&turns, &mul(&dial, companion));
        assert_eq!(
            settle(parents.len() + 1, &tree(parents), 0),
            expected,
            "{n} {m}"
        );
        // The companion has no root at or above m, where the dial law is
        // still −1, so the reading is the top root of E_0.
        let at_m = (0..m).fold(companion.to_vec(), |f, _| shifted_to_one(&f));
        assert!(at_m.iter().all(|&c| c > 0), "{n} {m}");
        // It is the Salem factor of the star with m one-node arms and one arm
        // of n − 2 nodes, a rung of the star ladder that climbs to m − 1.
        let leaves = usize::try_from(m).unwrap();
        let rank = leaves + n - 1;
        let arm = (leaves + 1..rank).map(|j| (if j == leaves + 1 { 0 } else { j - 1 }, j));
        let star = (1..=leaves).map(|j| (0, j)).chain(arm);
        let rung = (companion.len() - 1..rank).fold(companion.to_vec(), |t, _| mul(&t, &[1, 1]));
        assert_eq!(tree_law(rank, star), rung, "{n} {m}");
        // Both branch laws contain it, which is why it survives into E_0.
        let mut top = vec![0; parents.len() + 1];
        for (i, &p) in parents.iter().enumerate() {
            top[i + 1] = if p == 0 { i + 1 } else { top[p] };
        }
        let roots: Vec<usize> = (1..top.len()).filter(|&i| top[i] == i).collect();
        assert_eq!(roots.len(), 2, "{n} {m}");
        for root in roots {
            let nodes: Vec<usize> = (1..top.len()).filter(|&i| top[i] == root).collect();
            let at = |i: usize| nodes.binary_search(&i).unwrap();
            let edges = nodes.iter().skip(1).map(|&i| (at(parents[i - 1]), at(i)));
            let law = tree_law(nodes.len(), edges);
            assert!(quotient(&law, companion).is_some(), "{n} {m} {root}");
        }
    }
}

#[test]
fn four_stars_stretch_by_the_smallest_quartic_salem_number() {
    let quartic = [1, -1, -1, -1, 1];
    // A star by its arm lengths, hub 0, each arm a path out of the hub.
    let star = |arms: &[usize]| -> Poly {
        let mut edges = Vec::new();
        let mut next = 1;
        for &arm in arms {
            edges.extend((0..arm).map(|j| (if j == 0 { 0 } else { next + j - 1 }, next + j)));
            next += arm;
        }
        tree_law(next, edges)
    };
    assert!(quotient(&star(&[1, 1, 1, 2]), &quartic).is_some());
    // Among three-arm stars the factor means the stretch, since their laws
    // have one root above 1; monotonicity under adding a node leaves these
    // three, and the sweep finds no other.
    let mut found = Vec::new();
    for a in 1..=8 {
        for b in a..=(24 - a) / 2 {
            for c in b..=24 - a - b {
                if quotient(&star(&[a, b, c]), &quartic).is_some() {
                    found.push((a, b, c));
                }
            }
        }
    }
    assert_eq!(found, [(2, 3, 7), (2, 4, 4), (3, 3, 3)]);
    // It is the smallest quartic Salem law: with y = x + 1/x a quartic Salem
    // law is y² + a·y + b with one root above 2 and the other inside (−2, 2),
    // and a root below 2.31 confines (a, b) to this box.
    let mut quartics = Vec::new();
    for a in -8..=8_i32 {
        for b in -8..=8_i32 {
            let at = |y: i32| y * y + a * y + b;
            let disc = a * a - 4 * b;
            let square = (0..=disc.max(0)).any(|s| s * s == disc);
            if at(2) < 0 && at(-2) > 0 && !square {
                quartics.push(((f64::from(disc).sqrt() - f64::from(a)) / 2.0, a, b));
            }
        }
    }
    quartics.sort_by(|p, q| p.0.total_cmp(&q.0));
    assert_eq!((quartics[0].1, quartics[0].2), (-1, -3));
}

#[test]
fn small_tree_stretches_have_degree_eight_or_ten() {
    // E_n(1) = 9 − n < 0 with one root above 1, so the stretch lies below
    // 13/10 exactly when 10ⁿ·E_n(13/10) > 0. Stretches rise with n, so the
    // rungs through E₂₀ settle it.
    let turns = cyclotomics(20);
    let small: Vec<_> = (10..=20)
        .filter_map(|n| {
            let law = coxeter(n);
            (scaled(&law, 13, 10) > 0).then(|| (n, residual(law, &turns).0))
        })
        .collect();
    assert_eq!(small, [(10, 10), (11, 10), (12, 10), (13, 8), (14, 10)]);
}

/// Close E₉'s promised pairing read under its native tick: rank eight, blind
/// to the null root forever. The marked E₁₀ tip is the one extra row a clock
/// change needs, and it attains rank nine.
#[test]
fn the_e10_tip_is_the_one_read_the_e9_pairing_closure_lacks() {
    let g = cartan(9);
    let c = coxeter_element(&g);
    // E₉ coordinates of the marked null root: E₁₀ nodes 0–7 and the branch 9.
    let lift = [0, 1, 2, 3, 4, 5, 6, 7, 9];
    let delta: Poly = lift.iter().map(|&k| NULL_ROOT[k]).collect();
    assert_eq!(delta.iter().fold(0, |d, &x| gcd(d, x)), 1);
    assert!(apply(&g, &delta).iter().all(|&x| x == 0));
    assert_eq!(apply(&c, &delta), delta);
    // Lower bound and attainment through morph's exact determinant: the
    // Gram read is singular, and deleting node 7 leaves E₈ with determinant 1.
    assert_eq!(det(g.clone()), 0);
    let e8: Vec<Poly> = [0, 1, 2, 3, 4, 5, 6, 8]
        .map(|i| [0, 1, 2, 3, 4, 5, 6, 8].map(|j| g[i][j]).to_vec())
        .to_vec();
    assert_eq!(det(e8), 1);
    // Pull the rows back along one native tick. They stay in the span, so by
    // induction every continuation G·Cᵏ does: the closure is already closed.
    let mut rows = g.clone();
    rows.extend(product(&g, &c));
    assert_eq!(rank(rows.clone()), 8);

    // The marked lift keeps every E₉ pairing inside E₁₀.
    let big = cartan(10);
    for (i, &a) in lift.iter().enumerate() {
        for (j, &b) in lift.iter().enumerate() {
            assert_eq!(big[a][b], g[i][j]);
        }
    }
    // Read coordinate 8 after one native E₁₀ tick of the lifted state.
    // The static Gram pairing at node 8 has the opposite sign.
    let tick = coxeter_element(&big);
    let tip: Poly = lift.iter().map(|&k| tick[8][k]).collect();
    assert_eq!(dot(&tip, &delta), 1);
    let mut completed = g.clone();
    completed[7] = tip.clone();
    assert_eq!(det(completed), 1);
    rows.push(tip.clone());
    assert_eq!(rank(rows), 9);

    // Controls: a simple root and its null shift, and silence against the null
    // root. Each pair reads identically under every native tick, so silence
    // names no source; the tip read separates both pairs by one.
    let simple: Poly = (0..9).map(|i| i128::from(i == 0)).collect();
    let shifted: Poly = simple.iter().zip(&delta).map(|(a, b)| a + b).collect();
    for (x, y) in [(&simple, &shifted), (&vec![0; 9], &delta)] {
        assert_ne!(x, y);
        let (mut u, mut v) = (x.clone(), y.clone());
        for _ in 0..60 {
            assert_eq!(apply(&g, &u), apply(&g, &v));
            u = apply(&c, &u);
            v = apply(&c, &v);
        }
        assert_eq!(dot(&tip, y) - dot(&tip, x), 1);
    }
}

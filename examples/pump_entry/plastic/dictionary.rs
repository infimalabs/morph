//! Plastic identities read on the Coxeter ladder: every rung takes the same
//! value at plastic, rung traces keep Perrin's congruence, no tree carries
//! plastic itself, and no symmetric matrix has Perrin's traces.
use super::unity_lock::quotient;
use super::{
    DUAL, FORWARD, Poly, characteristic, coxeter, coxeter_element, det, mul, power_sums, product,
    star, trace,
};

use morph::ring::Plastic;

fn monomial(k: usize) -> Poly {
    let mut m = vec![0; k + 1];
    m[k] = 1;
    m
}

#[test]
fn every_rung_takes_the_value_rho_to_the_eighth_at_plastic() {
    // The reversal is a delay of four ticks at plastic, and ρ − 1 undoes it.
    let at_rho = |p: &[i128]| Plastic::from_polynomial(p).unwrap();
    assert_eq!(at_rho(&DUAL), at_rho(&monomial(4)));
    assert_eq!(at_rho(&mul(&[-1, 1], &monomial(4))), Plastic([1, 0, 0]));
    // (ρ − 1)ρ⁷ = ρ + 1: the square root of the chart ceiling u_ρ = ρ⁻¹⁴.
    assert_eq!(at_rho(&mul(&[-1, 1], &monomial(7))), Plastic([1, 1, 0]));
    let eighth = at_rho(&monomial(8));
    for n in 3..=60 {
        let e = at_rho(&coxeter(n));
        assert_eq!(e, eighth, "E_{n}");
        // Hence plastic and the rung share no root modulo any prime.
        assert_eq!(e.norm(), Some(1), "E_{n}");
    }
}

#[test]
fn impulse_counts_invert_the_reversed_plastic_law() {
    // Count ordered fillings with a delays of two and b delays of three.
    let mut h = [0_i128; 37];
    for (n, count) in h.iter_mut().enumerate() {
        for b in 0..=n / 3 {
            let rest = n - 3 * b;
            if rest % 2 == 0 {
                let a = rest / 2;
                *count += (1..=a).fold(1_i128, |c, j| c * (b + j) as i128 / j as i128);
            }
        }
    }
    let mut denominator = FORWARD;
    denominator.reverse();
    assert_eq!(denominator, [1, 0, -1, -1]);
    let impulse = mul(&denominator, &h);
    assert_eq!(impulse[0], 1);
    assert!(impulse[1..h.len()].iter().all(|&x| x == 0));
}

#[test]
fn four_mixed_shares_restore_one_in_the_six_coefficient_basis() {
    use morph::experimental::frame::SixRegister;

    let one = SixRegister([[1, 0, 0], [0; 3]]);
    let mut total = [[0; 3]; 2];
    let larger = one.undo_plastic().unwrap().undo_plastic().unwrap();
    for mut share in [larger, larger.undo_plastic().unwrap()] {
        for _ in 1..=2 {
            share = share.undo_golden().unwrap();
            for (sum, part) in total.iter_mut().flatten().zip(share.0.iter().flatten()) {
                *sum += part;
            }
        }
    }
    assert_eq!(SixRegister(total), one);
}

#[test]
fn five_shared_factors_divide_both_named_ladders() {
    let blend = |p: &[i128], delay: usize, sign: i128| {
        let mut out = vec![0; delay];
        out.extend_from_slice(p);
        for (c, reciprocal) in out.iter_mut().zip(p.iter().rev()) {
            *c += sign * reciprocal;
        }
        out
    };
    for (plastic, golden, sign, factor) in [
        (7, 5, -1, &[1, 0, -1, -1, -1, 0, 1][..]),
        (4, 6, -1, &[1, -1, 0, -1, 0, -1, 1]),
        (3, 8, -1, &[1, 0, -1, -2, -1, 0, 1]),
        (2, 5, 1, &[1, -1, -1, -1, 1]),
        (1, 2, 1, &[1, -1, -2, -1, 1]),
    ] {
        assert!(quotient(&blend(&FORWARD, plastic, 1), factor).is_some());
        assert!(quotient(&blend(&[-1, -1, 1], golden, sign), factor).is_some());
    }
}

#[test]
fn rung_traces_keep_perrins_congruence() {
    const PRIMES: [usize; 15] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47];
    let perrin = power_sums(&FORWARD, 47);
    assert_eq!(perrin[..8], [3, 0, 2, 3, 2, 5, 5, 7]);
    let mut power = Plastic([1, 0, 0]);
    for &expected in &perrin {
        assert_eq!(power.trace(), Some(expected));
        power = power.checked_mul(Plastic([0, 1, 0])).unwrap();
    }
    for p in PRIMES {
        assert_eq!(perrin[p] % p as i128, 0, "Perrin P_{p}");
    }
    for n in 3..=30 {
        let s = power_sums(&coxeter(n), 47);
        assert_eq!(s[1], if n == 3 { -2 } else { -1 }, "tr C on E_{n}");
        for p in PRIMES {
            assert_eq!((s[p] - s[1]).rem_euclid(p as i128), 0, "E_{n}, p = {p}");
        }
    }
}

#[test]
fn two_way_links_carry_golden_but_not_plastic_or_supergolden() {
    // Real eigenvalues μ make [p(i+j+2m)] = Σ μ^2m v vᵀ positive semidefinite.
    // A unit constant term keeps its determinant at the discriminant for every m.
    let hankel = |law: &[i128], shift: usize| {
        let d = law.len() - 1;
        let p = power_sums(law, 2 * d - 2 + shift);
        let rows: Vec<Poly> = (0..d)
            .map(|i| p[i + shift..i + shift + d].to_vec())
            .collect();
        det(rows)
    };
    let golden = [-1, -1, 1];
    for shift in [0, 2, 4] {
        assert_eq!(hankel(&golden, shift), 5);
        assert_eq!(hankel(&FORWARD, shift), -23);
        assert_eq!(hankel(&[-1, 0, -1, 1], shift), -31);
    }
    // Golden needs no twist: two centers linked both ways, one with a loop.
    let link = [[1_i128, 1], [1, 0]];
    assert_eq!(link, [0, 1].map(|j| [0, 1].map(|i| link[i][j])));
    let lucas = power_sums(&golden, 30);
    let mut power = link;
    for &expected in &lucas[1..] {
        assert_eq!(power[0][0] + power[1][1], expected);
        power = [0, 1].map(|i| [0, 1].map(|j| power[i][0] * link[0][j] + power[i][1] * link[1][j]));
    }
}

/// Parent lists of every rooted tree on `n` nodes, so every unrooted tree at
/// least once: Beyer–Hedetniemi level sequences, parents before children.
fn trees(n: usize) -> Vec<Vec<usize>> {
    let mut level: Vec<usize> = (1..=n).collect();
    let mut all = vec![];
    loop {
        all.push(
            (1..n)
                .map(|i| (0..i).rev().find(|&j| level[j] + 1 == level[i]).unwrap())
                .collect(),
        );
        let Some(p) = (0..n).rev().find(|&i| level[i] > 2) else {
            return all;
        };
        let q = (0..p).rev().find(|&i| level[i] + 1 == level[p]).unwrap();
        for i in p..n {
            level[i] = level[i - (p - q)];
        }
    }
}

fn add(a: &[i128], b: &[i128]) -> Poly {
    (0..a.len().max(b.len()))
        .map(|i| a.get(i).unwrap_or(&0) + b.get(i).unwrap_or(&0))
        .collect()
}

/// The Coxeter polynomial of a simply laced tree from its bicolored
/// determinant: Σ m_k (−x)^k (x + 1)^(n − 2k) over k-edge matchings.
fn tree_coxeter(parents: &[usize]) -> Poly {
    let n = parents.len() + 1;
    let (mut free, mut matched) = (vec![vec![1]; n], vec![vec![0]; n]);
    for child in (1..n).rev() {
        let v = parents[child - 1];
        let either = add(&free[child], &matched[child]);
        let joined = mul(&[0, 1], &mul(&free[v], &free[child]));
        matched[v] = add(&mul(&matched[v], &either), &joined);
        free[v] = mul(&free[v], &either);
    }
    let mut total = vec![0; n + 1];
    for (k, &m) in add(&free[0], &matched[0]).iter().enumerate() {
        let mut term = mul(&monomial(k), &[m * if k % 2 == 0 { 1 } else { -1 }]);
        for _ in 0..n - 2 * k {
            term = mul(&term, &[1, 1]);
        }
        total = add(&total, &term);
    }
    total
}

#[test]
fn no_tree_carries_plastic_and_only_a5_joins_the_sixth_turn_to_a_rung() {
    // The plastic traces λ + 1/λ solve y³ + y² − 4y − 5, of discriminant −23:
    // one real root and a nonreal pair. A bicolored tick has
    // λ + 1/λ = μ² − 2 for a singular value μ, which is real.
    let [d, c, b, _] = trace(&mul(&FORWARD, &DUAL))[..] else {
        unreachable!()
    };
    assert_eq!([d, c, b], [-5, -4, 1]);
    assert_eq!(morph::cubic::discriminant([d, c, b]), Some(-23));
    // Rooted-tree counts confirm the enumeration.
    let counts: Vec<usize> = (1..=12).map(|n| trees(n).len()).collect();
    assert_eq!(counts, [1, 1, 2, 4, 9, 20, 48, 115, 286, 719, 1842, 4766]);
    let sixth = [1, -1, 1];
    // The coefficient of x^(N−1) is N minus the number of unweighted edges.
    // Compare whole decorated laws, not divisibility by a Salem factor.
    for rank in 3..=64 {
        let decorated = mul(&sixth, &coxeter(rank));
        assert_eq!(decorated[rank + 1], i128::from(rank == 3));
    }
    assert_eq!(mul(&sixth, &coxeter(3)), tree_coxeter(&[0, 1, 2, 3]));
    for n in 3..=12 {
        let target = (n >= 5).then(|| mul(&sixth, &coxeter(n - 2)));
        for parents in trees(n) {
            let polynomial = tree_coxeter(&parents);
            assert_eq!(polynomial[n - 1], (n - parents.len()) as i128);
            assert_ne!(
                Plastic::from_polynomial(&polynomial).unwrap(),
                Plastic([0; 3]),
                "{parents:?}"
            );
            let hit = target.as_ref() == Some(&polynomial);
            let children = |v: usize| parents.iter().filter(|&&p| p == v).count();
            let path = children(0) <= 2 && (1..n).all(|v| children(v) <= 1);
            assert_eq!(hit, n == 5 && path, "{parents:?}");
        }
    }
    // The bicolored determinant agrees with reflections on E₈.
    let e8 = [0, 1, 2, 3, 4, 5, 2];
    assert_eq!(tree_coxeter(&e8), coxeter(8));
    // G₂ is the sixth turn; D₄ is Φ₂²Φ₆.
    let g2 = characteristic(&coxeter_element(&[vec![2, -1], vec![-3, 2]]));
    assert_eq!(g2, sixth);
    // LOCAL.PARK: the long rule's dormant pair (w₄ − w₁ − w₂, w₅ − w₂ − w₃)
    // ticks on its own by (d₁, d₂) ↦ (d₂, d₂ − d₁), and the golden matrix
    // conjugates that tick into G₂'s Coxeter element over the integers.
    let dormant = |w: [i128; 5]| [w[3] - w[0] - w[1], w[4] - w[1] - w[2]];
    let long = |w: [i128; 5]| [w[1], w[2], w[3], w[4], w[0] + w[4]];
    for i in 0..5 {
        let w: [i128; 5] = std::array::from_fn(|j| i128::from(i == j));
        let [a, b] = dormant(w);
        assert_eq!(dormant(long(w)), [b, b - a], "e_{i}");
    }
    let (parked, golden) = ([vec![0, 1], vec![-1, 1]], [vec![0, 1], vec![1, 1]]);
    let g2_tick = coxeter_element(&[vec![2, -1], vec![-3, 2]]);
    assert_eq!(product(&golden, &parked), product(&g2_tick, &golden));
    let d4 = characteristic(&coxeter_element(&star([1, 1, 1])));
    assert_eq!(d4, mul(&sixth, &[1, 2, 1]));
    // The shared quartic x⁴ − x³ − x² − x + 1 of the opposite-sign rung at
    // delay two divides the star Y(3, 4, 8).
    let quartic = [1, -1, -1, -1, 1];
    let opposite = add(&mul(&monomial(2), &FORWARD), &mul(&[-1], &DUAL));
    assert_eq!(opposite, mul(&[1, 1], &quartic));
    let y348 = characteristic(&coxeter_element(&star([2, 3, 7])));
    assert!(quotient(&y348, &quartic).is_some());
}

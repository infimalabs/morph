use super::climbs::tree_law;
use super::{Poly, characteristic, cyclotomics, gcd, identity, mul, product, quotient};

#[test]
fn affine_floors_are_the_kronecker_law_times_cone_points() {
    use morph::experimental::cartan::Cartan;

    let law = |cartan: Cartan| -> Poly {
        let law = cartan.coxeter_law().unwrap();
        law.into_iter().map(i128::from).collect()
    };
    // The Kronecker pair: two nodes joined by a double edge.
    let kronecker = Cartan::new(vec![vec![2, -2], vec![-2, 2]]).unwrap();
    assert_eq!(law(kronecker), [1, -2, 1]);
    // (x − 1)² times [p] = 1 + x + ⋯ + x^(p−1), the law of a path of p − 1
    // nodes, for each cone order p.
    let floor = |orders: &[usize]| {
        let kronecker: Poly = vec![1, -2, 1];
        orders
            .iter()
            .fold(kronecker, |acc, &p| mul(&acc, &vec![1; p]))
    };
    // Ẽ6, Ẽ7 and E9 = Ẽ8 by arms beyond the hub, against E6, E7 and E8.
    for (arms, orders) in [
        ([2, 2, 2], [2, 3, 3]),
        ([1, 3, 3], [2, 3, 4]),
        ([1, 2, 5], [2, 3, 5]),
    ] {
        assert_eq!(law(Cartan::star(arms).unwrap()), floor(&orders), "{arms:?}");
    }
    // D̃n: a spine of n − 3 nodes with two leaves at each end, against Dn.
    for n in 4..=16 {
        let spine = n - 3;
        let mut edges: Vec<_> = (1..spine).map(|i| (i - 1, i)).collect();
        edges.extend([(0, spine), (0, spine + 1)]);
        edges.extend([(spine - 1, spine + 2), (spine - 1, spine + 3)]);
        assert_eq!(tree_law(n + 1, edges), floor(&[2, 2, n - 2]), "D̃{n}");
    }
}

/// The Coxeter matrix of an algebra from its Cartan matrix of path counts,
/// upper unitriangular with every arrow running forward: Φ = −Cᵀ C⁻¹, the
/// Coxeter matrix of the Euler form ⟨x, y⟩ = xᵀ C⁻ᵀ y.
fn euler_coxeter(c: &[Poly]) -> Vec<Poly> {
    let n = c.len();
    // Back substitution: row i of C⁻¹ is eᵢ − Σ_{j>i} c_ij · (row j of C⁻¹).
    let mut inverse = identity(n);
    for (i, row) in c.iter().enumerate().rev() {
        for (j, &paths) in row[..n].iter().enumerate().skip(i + 1) {
            if paths == 0 {
                continue;
            }
            let (head, tail) = inverse.split_at_mut(j);
            for (x, y) in head[i].iter_mut().zip(&tail[0]) {
                *x -= paths * y;
            }
        }
    }
    let transpose: Vec<Poly> = (0..n)
        .map(|j| c.iter().map(|row| row[j]).collect())
        .collect();
    product(&transpose, &inverse)
        .into_iter()
        .map(|row| row.into_iter().map(|x| -x).collect())
        .collect()
}

/// The Coxeter polynomial, the characteristic polynomial of [`euler_coxeter`].
fn euler_law(c: &[Poly]) -> Poly {
    characteristic(&euler_coxeter(c))
}

/// Path counts of Ringel's canonical algebra C(p₁, …, p_t), t ≥ 3: a source 0,
/// an arm of pᵢ − 1 vertices for each weight, and a sink ω. The t paths from 0
/// to ω span two dimensions under the t − 2 canonical relations. With
/// `extended`, one vertex ∗ follows ω by a single arrow: Lenzing and de la
/// Peña's extended canonical algebra.
fn canonical(weights: &[usize], extended: bool) -> Vec<Poly> {
    let sink = 1 + weights.iter().map(|p| p - 1).sum::<usize>();
    let n = sink + 1 + usize::from(extended);
    let mut c = identity(n);
    c[0][sink] = 2;
    let mut first = 1;
    for &p in weights {
        let end = first + p - 1;
        for i in first..end {
            c[0][i] = 1;
            c[i][i + 1..end].fill(1);
            c[i][sink] = 1;
        }
        first = end;
    }
    if extended {
        // Every path into ω continues along the new arrow ω → ∗.
        for row in &mut c[..=sink] {
            row[n - 1] = row[sink];
        }
    }
    c
}

#[test]
fn weighted_projective_lines_carry_the_star_ladder_without_its_stretch() {
    use morph::experimental::cartan::Cartan;

    let star_law = |arms: [usize; 3]| -> Poly {
        let law = Cartan::star(arms).unwrap().coxeter_law().unwrap();
        law.into_iter().map(i128::from).collect()
    };
    let lehmer: Poly = vec![1, 1, 0, -1, -1, -1, -1, -1, 0, 1, 1];
    let phi = cyclotomics(12);
    for r in 2..=12 {
        let counts = canonical(&[2, 3, r], false);
        // Deleting the source leaves the path algebra of the star [2, 3, r],
        // the rung E_(r+3); its Euler form gives the tree's law.
        let star: Vec<Poly> = counts[1..].iter().map(|row| row[1..].to_vec()).collect();
        let rung = euler_law(&star);
        assert_eq!(rung, star_law([1, 2, r - 1]), "E{}", r + 3);
        // C(2, 3, r): the Kronecker law times the three cone orders.
        let cones = [2, 3, r]
            .iter()
            .fold(vec![1, -2, 1], |acc, &p| mul(&acc, &vec![1; p]));
        assert_eq!(euler_law(&counts), cones, "C(2, 3, {r})");
        // Ĉ(2, 3, r) = (x + 1)·C(2, 3, r) − x·E_(r+3).
        let mut extended = mul(&[1, 1], &cones);
        for (c, e) in extended[1..].iter_mut().zip(&rung) {
            *c -= e;
        }
        assert_eq!(
            euler_law(&canonical(&[2, 3, r], true)),
            extended,
            "Ĉ(2, 3, {r})"
        );
        if r == 5 {
            // The canonical law at (2, 3, 5) is E9's, so Ĉ is (x + 1)·E9 − x·E8 = E10.
            assert_eq!(cones, star_law([1, 2, 5]));
            assert_eq!(extended, lehmer);
        }
    }
    // At (2, 3, 7): Lehmer on the star, the cone orders on C, Φ₄₂ on Ĉ.
    assert_eq!(star_law([1, 2, 6]), lehmer);
    assert_eq!(phi[&2], [1, 1]);
    assert_eq!(phi[&3], [1, 1, 1]);
    assert_eq!(phi[&7], [1; 7]);
    assert_eq!(euler_law(&canonical(&[2, 3, 7], true)), phi[&42]);
    // Kussin–Lenzing–Meltzer's E_n-chain: vector bundles on X(2, 3, r) modulo
    // line bundles tilt to A_(2(r−1))(3), the equioriented path with every
    // three-arrow path zero.
    let nakayama = |n: usize| -> Vec<Poly> {
        (0..n)
            .map(|i| (0..n).map(|j| i128::from(j >= i && j - i < 3)).collect())
            .collect()
    };
    for (r, arms) in [(3, [1, 1, 1]), (4, [1, 2, 2]), (5, [1, 2, 4])] {
        assert_eq!(
            euler_law(&nakayama(2 * (r - 1))),
            star_law(arms),
            "⟨2, 3, {r}⟩"
        );
    }
    assert_eq!(euler_law(&nakayama(12)), phi[&42]);
}

// Lenzing and de la Peña's wild weight types whose extended canonical
// algebra has spectral radius one (arXiv math/0611532, Table 2): its law as
// (index, multiplicity) cyclotomic factors, and the listed period, None
// where the table lists ∞.
type WeightType = (&'static [usize], &'static [(usize, u32)], Option<usize>);
const WEIGHT_TYPES: [WeightType; 38] = [
    (&[2, 3, 7], &[(42, 1)], Some(42)),
    (&[2, 3, 8], &[(2, 1), (10, 1), (30, 1)], Some(30)),
    (&[2, 3, 9], &[(3, 1), (12, 1), (24, 1)], Some(24)),
    (&[2, 3, 10], &[(2, 1), (16, 1), (18, 1)], Some(72)),
    (&[2, 4, 5], &[(2, 1), (6, 1), (30, 1)], Some(30)),
    (&[2, 4, 6], &[(2, 2), (22, 1)], Some(22)),
    (&[2, 4, 7], &[(2, 1), (9, 1), (18, 1)], Some(18)),
    (&[2, 4, 8], &[(2, 2), (4, 1), (12, 1), (14, 1)], Some(84)),
    (&[2, 5, 5], &[(5, 1), (20, 1)], Some(20)),
    (&[2, 5, 6], &[(2, 1), (8, 1), (16, 1)], Some(16)),
    (&[2, 5, 7], &[(11, 1), (12, 1)], Some(132)),
    (
        &[2, 6, 6],
        &[(2, 2), (3, 1), (6, 1), (10, 1), (12, 1)],
        Some(60),
    ),
    (&[3, 3, 4], &[(3, 1), (24, 1)], Some(24)),
    (&[3, 3, 5], &[(2, 1), (3, 1), (6, 1), (18, 1)], Some(18)),
    (&[3, 3, 6], &[(3, 2), (15, 1)], Some(15)),
    (
        &[3, 3, 7],
        &[(2, 1), (3, 1), (4, 1), (10, 1), (12, 1)],
        Some(60),
    ),
    (&[3, 4, 4], &[(2, 1), (4, 1), (16, 1)], Some(16)),
    (&[3, 4, 5], &[(13, 1)], Some(13)),
    (&[3, 4, 6], &[(2, 1), (3, 1), (9, 1), (10, 1)], Some(90)),
    (&[3, 5, 5], &[(2, 1), (5, 1), (8, 1), (10, 1)], Some(40)),
    (&[4, 4, 4], &[(2, 2), (4, 2), (6, 1), (12, 1)], Some(12)),
    (&[4, 4, 5], &[(2, 1), (4, 1), (8, 1), (9, 1)], Some(72)),
    (&[2, 2, 2, 3], &[(2, 2), (18, 1)], Some(18)),
    (&[2, 2, 2, 4], &[(2, 3), (14, 1)], Some(14)),
    (&[2, 2, 2, 5], &[(2, 2), (3, 1), (6, 1), (12, 1)], Some(12)),
    (&[2, 2, 2, 6], &[(2, 3), (8, 1), (10, 1)], Some(40)),
    (&[2, 2, 3, 3], &[(2, 1), (3, 1), (4, 1), (12, 1)], Some(12)),
    (&[2, 2, 3, 4], &[(2, 2), (5, 1), (10, 1)], Some(10)),
    (&[2, 2, 3, 5], &[(2, 1), (7, 1), (8, 1)], Some(56)),
    (&[2, 2, 4, 4], &[(2, 3), (4, 1), (6, 1), (8, 1)], Some(24)),
    (&[2, 3, 3, 3], &[(3, 2), (9, 1)], Some(9)),
    (&[2, 3, 3, 4], &[(2, 1), (3, 1), (6, 1), (7, 1)], Some(42)),
    (&[3, 3, 3, 3], &[(2, 1), (3, 3), (6, 2)], None),
    (&[2, 2, 2, 2, 2], &[(2, 4), (10, 1)], Some(10)),
    (&[2, 2, 2, 2, 3], &[(2, 3), (4, 1), (8, 1)], Some(8)),
    (&[2, 2, 2, 2, 4], &[(2, 4), (3, 1), (6, 2)], None),
    (
        &[2, 2, 2, 3, 3],
        &[(2, 2), (3, 1), (5, 1), (6, 1)],
        Some(30),
    ),
    (&[2, 2, 2, 2, 2, 2], &[(2, 5), (4, 1), (6, 1)], Some(12)),
];

#[test]
fn weighted_projective_types_of_unit_spectral_radius_return_or_drift() {
    let phi = cyclotomics(15);
    // Plastic's law F and its reversal R: (x − 1)E_n = xⁿ⁻²F + R and
    // (x − 1)Q_m = F + xᵐR.
    let (f, r): (Poly, Poly) = (vec![-1, -1, 0, 1], vec![-1, 0, 1, 1]);
    let law = |low: &[i128], shift: usize, high: &[i128]| -> Poly {
        let mut g = vec![0; shift + high.len()];
        for (c, x) in g.iter_mut().zip(low) {
            *c += x;
        }
        for (c, x) in g[shift..].iter_mut().zip(high) {
            *c += x;
        }
        quotient(&g, &[-1, 1]).unwrap()
    };
    let returning: Vec<Poly> = [1, 2, 3, 5, 8, 13]
        .iter()
        .map(|&m| law(&f, m, &r))
        .collect();
    let mut radical_hits = Vec::new();
    for (weights, factors, period) in WEIGHT_TYPES {
        let c = canonical(weights, true);
        let full = euler_law(&c);
        let mut rest = full.clone();
        for &(k, e) in factors {
            for _ in 0..e {
                rest = quotient(&rest, &phi[&k]).unwrap();
            }
        }
        assert_eq!(rest, [1], "{weights:?}");
        let h = assert_period(weights, factors, period, &c);
        // No listed law divides a returning backward rung's law.
        for q in &returning {
            assert!(quotient(q, &full).is_none(), "{weights:?}");
        }
        // Φ_k | E_n depends only on n mod k, so one period of n decides the
        // radical for every forward rung.
        let radical = factors
            .iter()
            .fold(vec![1], |acc, &(k, _)| mul(&acc, &phi[&k]));
        for n in 3..3 + h {
            if quotient(&law(&r, n - 2, &f), &radical).is_some() {
                radical_hits.push((weights, n));
            }
        }
    }
    // Only Φ₂Φ₁₈, the radical of (2, 2, 2, 3), divides a forward rung: E₇, and
    // so every E_n with n ≡ 7 mod 18. Its law Φ₂²Φ₁₈ never does, since
    // (x + 1)² would need the derivative 1 − n of xⁿ⁻²F + R at −1 to vanish.
    assert_eq!(radical_hits, [(&[2, 2, 2, 3][..], 7)]);
    for n in (7..400).step_by(18) {
        assert!(quotient(&law(&r, n - 2, &f), &[1, 2, 1]).is_none(), "E{n}");
    }
}

fn assert_period(
    weights: &[usize],
    factors: &[(usize, u32)],
    period: Option<usize>,
    c: &[Poly],
) -> usize {
    // Finite order means diagonalizable, so Φ returns to the identity
    // exactly when Φʰ = I for h the lcm of its cyclotomic indices.
    let lcm = |a: usize, b: usize| a / gcd(a as i128, b as i128) as usize * b;
    let h = factors.iter().fold(1, |h, &(k, _)| lcm(h, k));
    let coxeter = euler_coxeter(c);
    let one = identity(coxeter.len());
    let mut power = coxeter.clone();
    let mut at_72 = None;
    for step in 2..=h {
        power = product(&power, &coxeter);
        if step == 72 {
            at_72 = Some(power.clone());
        }
    }
    match period {
        Some(table) => {
            assert_eq!(power, one, "{weights:?}");
            if weights == [2, 3, 10] {
                // The table's 72 is not the order: Φ₁₆'s eigenvalues
                // reach −1 at step 72.
                assert_eq!((table, h), (72, 144));
                assert_ne!(at_72.unwrap(), one);
            } else {
                assert_eq!(table, h, "{weights:?}");
            }
        }
        None => {
            // A unipotent drift: Φʰ − I is nonzero and squares to zero.
            let drift: Vec<Poly> = power
                .iter()
                .zip(&one)
                .map(|(row, unit)| row.iter().zip(unit).map(|(x, u)| x - u).collect())
                .collect();
            assert_ne!(drift, vec![vec![0; one.len()]; one.len()], "{weights:?}");
            assert!(product(&drift, &drift).iter().flatten().all(|&x| x == 0));
        }
    }
    h
}

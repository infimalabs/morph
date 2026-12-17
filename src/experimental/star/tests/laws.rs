#[test]
fn refusals() {
    assert_eq!(StarLadder::new(1, 1), None);
    assert_eq!(StarLadder::new(0, 5), None);
    assert_eq!(StarLadder::new(1, 64), None);
    assert_eq!(StarLadder::new(63, 1).unwrap().arms(), [1, 63]);
    for arm in [1, 2] {
        assert_eq!(StarLadder::new(arm, u32::MAX), None);
        assert_eq!(StarLadder::new(u32::MAX, arm), None);
    }
    assert_eq!(StarLadder::new(u32::MAX, u32::MAX), None);
    // Affine E6 and E7 and the path A_{a+b+1} are not hyperbolic.
    assert_eq!(StarLadder::new(2, 2).unwrap().rung(2), None);
    assert_eq!(StarLadder::new(1, 3).unwrap().rung(3), None);
    assert_eq!(StarLadder::new(2, 3).unwrap().rung(0), None);
    assert!(StarLadder::new(2, 2).unwrap().rung(3).is_some());
    assert_eq!(Star::new(0, 2, 3), None);
    assert_eq!(Star::new(1, 1, 63), None);
    assert_eq!(Star::new(u32::MAX, u32::MAX, u32::MAX), None);
    assert_eq!(Star::new(5, 1, 3).unwrap().arms(), [1, 3, 5]);
    assert_eq!(Star::new(1, 1, 62).unwrap().rank(), 65);
}

#[test]
fn closed_forms_match_the_ordered_cartan_law_and_determinant() {
    for a in 1..=4 {
        for b in a..=5 {
            for c in b..=8 {
                let star = Star::new(c, a, b).unwrap();
                let cartan = Cartan::star([a, b, c].map(|arm| arm as usize)).unwrap();
                assert_eq!(cartan.rank(), star.rank() as usize);
                let law = star.coxeter_law();
                assert_eq!(cartan.coxeter_law(), Some(law.clone()), "{a} {b} {c}");
                let determinant = star.determinant();
                assert_eq!(cartan.determinant(), Some(determinant), "{a} {b} {c}");
                assert_eq!(law.iter().sum::<i64>(), determinant, "{a} {b} {c}");
                // (x − 1)P = x^b·M + 1 + x + ⋯ + x^(a−1).
                let (a_, b_) = (a as usize, b as usize);
                let mut ceiling = vec![0; a_ + b_ + 2];
                for (i, &m) in star.ceiling_law().iter().enumerate() {
                    ceiling[b_ + i] += m;
                }
                ceiling[..a_].iter_mut().for_each(|x| *x += 1);
                assert_eq!(multiply(&[-1, 1], &star.short_law()), ceiling);
            }
        }
    }
}

#[test]
fn regimes_follow_the_classical_list() {
    for a in 1..=20 {
        for b in a..=20 {
            for c in b..=20 {
                let finite = a == 1 && (b == 1 || (b == 2 && c <= 4));
                let affine = matches!((a, b, c), (2, 2, 2) | (1, 3, 3) | (1, 2, 5));
                let expected = if finite {
                    Regime::Rotates
                } else if affine {
                    Regime::Balances
                } else {
                    Regime::Grows
                };
                let star = Star::new(a, b, c).unwrap();
                assert_eq!(star.regime(), expected, "{a} {b} {c}");
                if let Some(ladder) = StarLadder::new(a, b) {
                    assert_eq!(ladder.unity(c), star.determinant());
                    assert_eq!(ladder.regime(c), expected);
                    assert_eq!(ladder.unity(0), i64::from(a + b + 2)); // path A_(a+b+1)
                }
                let law = star.coxeter_law();
                match expected {
                    // Affine: a double root at unity.
                    Regime::Balances => {
                        let derivative: i64 =
                            law.iter().enumerate().map(|(i, &x)| i as i64 * x).sum();
                        assert_eq!((law.iter().sum::<i64>(), derivative), (0, 0));
                    }
                    // Hyperbolic: the stretch is StarLadder's.
                    Regime::Grows => {
                        let ladder = StarLadder::new(a, b).unwrap();
                        assert_eq!(ladder.rung(c), Some(law));
                    }
                    Regime::Rotates => {
                        assert!(StarLadder::new(a, b).is_none_or(|l| l.rung(c).is_none()));
                    }
                }
            }
        }
    }
    // D_n: determinant 4 on every rung. The plastic ladder: 9 − n.
    for c in 1..=40 {
        assert_eq!(Star::new(1, 1, c).unwrap().determinant(), 4);
        let e = Star::new(1, 2, c).unwrap();
        assert_eq!(e.determinant(), 9 - i64::from(e.rank()));
    }
    // The classical finite list: E6, E7, E8 have determinants 3, 2, 1.
    let e = |c| Star::new(1, 2, c).unwrap().determinant();
    assert_eq!([e(2), e(3), e(4)], [3, 2, 1]);
}

#[test]
fn the_short_arm_root_stays_below_its_ceiling() {
    for a in 1..=4 {
        let ceiling = Star::new(a, a, a).unwrap().ceiling();
        let mut previous = 1.0;
        for b in a.max(2)..=40 {
            let limit = StarLadder::new(a, b).unwrap().limit();
            assert!(previous < limit && limit < ceiling, "{a} {b}");
            previous = limit;
        }
        assert!(ceiling - previous < 1e-6, "{a}");
    }
}

#[test]
fn the_ceiling_is_the_root_above_one_of_the_ceiling_law() {
    let known = [1.618_033_988_75, 1.839_286_755_21, 1.927_561_975_48];
    // Every shortest arm a star can have, beside two longer arms.
    for a in 1..=21_u32 {
        let star = Star::new(22, a, 21).unwrap();
        let ceiling = star.ceiling();
        assert!(
            (ceiling - largest_root(&star.ceiling_law())).abs() < 1e-14,
            "{a}"
        );
        // (x − 1)M = x^(a+2) − 2x^(a+1) + 1.
        assert!(
            (2.0 - ceiling - ceiling.powi(-(a as i32 + 1))).abs() < 1e-14,
            "{a}"
        );
        if let Some(&root) = known.get(a as usize - 1) {
            assert!((ceiling - root).abs() < 1e-11, "{a}");
        }
        // Both ladders through the star that keep its shortest arm, and
        // the star's own stretch, stay below.
        for other in [21, 22] {
            let ladder = StarLadder::new(a, other).unwrap();
            assert!(ladder.limit() < ceiling, "{a} {other}");
        }
        let stretch = StarLadder::new(a, 21).unwrap().stretch(22).unwrap();
        assert!(stretch < ceiling, "{a}");
    }
}

#[test]
fn star_tower_ceilings_climb_to_two() {
    let mut previous = 1.0;
    for k in 2..=12 {
        let a = k - 1;
        let beta = Star::new(a, a, a).unwrap().ceiling();
        assert!(previous < beta && beta < 2.0, "k={k}: {beta}");
        assert!((2.0 - beta - beta.powi(-(k as i32))).abs() < 1e-14);
        if a <= 3 {
            let stretch = coxeter_radius([a, 150, 150]);
            assert!((stretch - beta).abs() < 1e-10, "a={a}: {stretch} vs {beta}");
        }
        previous = beta;
    }
    assert!((coxeter_radius([100; 3]) - 2.0).abs() < 1e-10);
}

#[test]
fn the_identity_catalog_reads_on_the_ladder() {
    let plastic = [-1, -1, 0, 1];
    let reversed = [-1, 0, 1, 1];
    let at = |p: &[i64], x: i64| p.iter().rev().fold(0, |sum, &c| sum * x + c);
    // 1 = ρ⁻¹ + ρ⁻⁵, ρ − 1 = ρ⁻⁴: x⁵ − x⁴ − 1 = F·Φ6, a sixth turn.
    assert_eq!(multiply(&plastic, &[1, -1, 1]), [-1, 0, 0, 0, -1, 1]);
    // 1 = ρ⁻³ + ρ⁻⁴ + ρ⁻⁵: x⁵ − x² − x − 1 = F·Φ4, a quarter turn.
    assert_eq!(multiply(&plastic, &[1, 0, 1]), [-1, -1, -1, 0, 0, 1]);
    // The repeated-root balance at charge 1 is the delay-zero blend,
    // F + R = (x − 1)(2x² + 3x + 2): not monic, so not a rung.
    let blend: Vec<i64> = plastic.iter().zip(reversed).map(|(f, r)| f + r).collect();
    assert_eq!(blend, multiply(&[-1, 1], &[2, 3, 2]));
    // No short-arm or k-nacci root reaches 2, where supersilver's law
    // x³ − 2x² − 1 is still negative: P_{a,b}(2) = 2^a + 2^b − 1 and
    // M_k(2) = 1.
    assert_eq!(at(&[-1, 0, -2, 1], 2), -1);
    for a in 1..=20 {
        for b in a..=20 {
            let star = Star::new(a, b, b).unwrap();
            assert_eq!(at(&star.short_law(), 2), (1 << a) + (1 << b) - 1);
            assert_eq!(at(&star.ceiling_law(), 2), 1);
        }
    }
    // (x − 1)P_{1,b} − x^b·M₂ = 1: golden and every short-arm law with
    // a one-node arm have a unit Bezout identity, so every integer
    // window of b + 3 samples splits into integer histories of both.
    let golden = [-1, -1, 1];
    for b in 1..=30_usize {
        let law = Star::new(1, b as u32, b as u32).unwrap().short_law();
        let mut bezout = multiply(&[-1, 1], &law);
        for (i, m) in golden.iter().enumerate() {
            bezout[b + i] -= m;
        }
        let mut one = vec![0; b + 3];
        one[0] = 1;
        assert_eq!(bezout, one, "b = {b}");
        if b > 12 {
            continue;
        }
        // Columns: the windows of the unit-seed histories of each law.
        let window = |seeds: Vec<i64>, law: &[i64]| -> Vec<i64> {
            let degree = law.len() - 1;
            let mut history = seeds;
            while history.len() < b + 3 {
                let start = history.len() - degree;
                let next = -(0..degree)
                    .map(|i| law[i] * history[start + i])
                    .sum::<i64>();
                history.push(next);
            }
            history
        };
        let unit = |k: usize, size: usize| (0..size).map(|i| i64::from(i == k)).collect();
        let columns: Vec<Vec<i64>> = (0..2)
            .map(|k| window(unit(k, 2), &golden))
            .chain((0..b + 1).map(|k| window(unit(k, b + 1), &law)))
            .collect();
        assert_eq!(determinant(&columns).map(i64::abs), Some(1), "b = {b}");
    }
}

#[test]
fn capped_insertion_gaps_grow_at_the_one_node_ceiling() {
    // Mark both ends of a path and keep every gap in [2, L]: counted by
    // the last gap, the selections obey (x − 1)P_{1,L−1} exactly.
    for cap in 3..=9_usize {
        let mut count = vec![1_i64];
        for n in 1..48 {
            count.push((2..=cap.min(n)).map(|gap| count[n - gap]).sum());
        }
        let law = StarLadder::new(1, cap as u32 - 1)
            .unwrap()
            .unreduced_limit_law();
        for window in count.windows(law.len()) {
            let reading: i64 = window.iter().zip(&law).map(|(c, r)| c * r).sum();
            assert_eq!(reading, 0, "L = {cap}");
        }
    }
}

#[test]
fn adjacent_rungs_step_by_one_cubic_with_a_unit_resultant() {
    let plastic = [-1, -1, 0, 1];
    let reversed = [-1, 0, 1, 1];
    // (x − 1)E_n = x^(n−2)F + R, for every n ≥ 3.
    let rung = |n: usize| {
        let mut delayed = vec![0; n + 2];
        delayed[n - 2..].copy_from_slice(&plastic);
        for (d, r) in delayed.iter_mut().zip(reversed) {
            *d += r;
        }
        divide_by_x_minus_one(&delayed)
    };
    // Sylvester matrix of p and q, lowest power first.
    let resultant = |p: &[i64], q: &[i64]| {
        let (m, n) = (p.len() - 1, q.len() - 1);
        let row = |law: &[i64], shift: usize| {
            let mut row = vec![0; m + n];
            row[shift..shift + law.len()].copy_from_slice(law);
            row
        };
        let rows: Vec<Vec<i64>> = (0..n)
            .map(|i| row(p, i))
            .chain((0..m).map(|i| row(q, i)))
            .collect();
        determinant(&rows)
    };
    for n in 3..=30 {
        let (lower, upper) = (rung(n), rung(n + 1));
        if n >= 5 {
            let star = Star::new(1, 2, n as u32 - 4).unwrap();
            assert_eq!(lower, star.coxeter_law(), "n = {n}");
        }
        // E_(n+1) − x·E_n = −R.
        let mut step = upper.clone();
        for (i, c) in lower.iter().enumerate() {
            step[i + 1] -= c;
        }
        assert_eq!(
            step,
            [1, 0, -1, -1]
                .into_iter()
                .chain(vec![0; n - 2])
                .collect::<Vec<_>>()
        );
        // Unit resultants: R and E_n, and hence E_n and E_(n+1), share no
        // root, and every integer window of their sum splits integrally.
        assert_eq!(
            resultant(&reversed, &lower).map(i64::abs),
            Some(1),
            "n = {n}"
        );
        assert_eq!(resultant(&lower, &upper).map(i64::abs), Some(1), "n = {n}");
    }
    // A read error b moves an E_k residual by at most b·‖E_k‖₁.
    let norm = |law: Vec<i64>| law.iter().map(|c| c.abs()).sum::<i64>();
    assert_eq!((norm(rung(9)), norm(rung(10))), (8, 9));
}

/// The determinant of a square matrix of polynomials in u, lowest power
/// first: one row per step, one minor per set of columns.
fn polynomial_determinant(matrix: &[Vec<Vec<i64>>]) -> Vec<i64> {
    let k = matrix.len();
    let mut minors = vec![vec![1]];
    for mask in 1usize..1 << k {
        let row = k - mask.count_ones() as usize;
        let mut minor = vec![0];
        let mut sign = 1;
        for column in (0..k).filter(|&column| (mask >> column) & 1 == 1) {
            let term = multiply(&matrix[row][column], &minors[mask ^ (1 << column)]);
            minor.resize(minor.len().max(term.len()), 0);
            for (sum, t) in minor.iter_mut().zip(term) {
                *sum += sign * t;
            }
            sign = -sign;
        }
        minors.push(minor);
    }
    trimmed(minors.pop().unwrap())
}

fn trimmed(mut p: Vec<i64>) -> Vec<i64> {
    while p.len() > 1 && p.last() == Some(&0) {
        p.pop();
    }
    p
}

/// `(1 − u²)^k · law(u²)`, lowest power of u first.
fn lifted(law: &[i64], k: usize) -> Vec<i64> {
    let at_u_squared: Vec<i64> = law.iter().flat_map(|&c| [c, 0]).collect();
    trimmed((0..k).fold(at_u_squared, |p, _| multiply(&p, &[1, 0, -1])))
}

/// `det((1 − u²)I − u²EC)` on charged nodes: `E` holds u to the distance
/// between two of them and `C` their charges.
fn charged_determinant(charges: &[i64], distance: &[Vec<usize>]) -> Vec<i64> {
    let matrix: Vec<Vec<Vec<i64>>> = (0..charges.len())
        .map(|i| {
            (0..charges.len())
                .map(|j| {
                    let mut entry = vec![0; distance[i][j] + 3];
                    entry[distance[i][j] + 2] = -charges[j];
                    if i == j {
                        entry[0] += 1;
                        entry[2] -= 1;
                    }
                    entry
                })
                .collect()
        })
        .collect();
    polynomial_determinant(&matrix)
}

#[test]
fn length_law_agrees_on_every_small_tree_and_contraction() {
    let mut checked = 0;
    for tree in trees_up_to(9, usize::MAX).into_iter().flatten() {
        let mut edges: Vec<_> = tree
            .iter()
            .enumerate()
            .flat_map(|(a, row)| {
                row.iter()
                    .copied()
                    .filter(move |&b| a < b)
                    .map(move |b| (a, b, Length::Finite(1)))
            })
            .collect();
        let law = |t: &[Vec<usize>]| {
            tree_cartan(t)
                .coxeter_law()
                .unwrap()
                .into_iter()
                .map(i128::from)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            LengthLaw::from_edges(&edges).unwrap().coefficients,
            law(&tree)
        );
        for i in 0..edges.len() {
            let (a, b, _) = edges[i];
            let label = |u| if u == b { a } else { u - usize::from(u > b) };
            let mut contracted = vec![vec![]; tree.len() - 1];
            for &(p, q, _) in &edges {
                let (p, q) = (label(p), label(q));
                if p != q {
                    contracted[p].push(q);
                    contracted[q].push(p);
                }
            }
            edges[i].2 = Length::Finite(0);
            assert_eq!(
                LengthLaw::from_edges(&edges).unwrap().coefficients,
                law(&contracted)
            );
            edges[i].2 = Length::Finite(1);
        }
        checked += 1;
    }
    assert_eq!(checked, 95);
}

#[test]
fn length_law_keeps_the_infinite_factors() {
    use Length::{Finite, Infinite};
    let reversed = |p: Vec<i64>| p.into_iter().rev().map(i128::from).collect::<Vec<_>>();
    for (a, b) in [(1, 2), (2, 3), (3, 4)] {
        let star = Star::new(a, b, b).unwrap();
        let make = |l, r| {
            LengthLaw::from_edges(&[(0, 1, Finite(a as usize)), (0, 2, l), (0, 3, r)]).unwrap()
        };
        let full = make(Finite(b as usize), Finite(b as usize));
        assert_eq!(full.coefficients, reversed(star.coxeter_law()));
        assert_eq!(full.infinite_factors, 0);
        let one = make(Finite(b as usize), Infinite);
        assert_eq!(one.coefficients, reversed(star.short_law()));
        assert_eq!(one.infinite_factors, 1);
        let two = make(Infinite, Infinite);
        assert_eq!(two.coefficients, reversed(star.ceiling_law()));
        assert_eq!(two.infinite_factors, 2);
    }
    let path =
        LengthLaw::from_edges(&[(0, 1, Finite(3)), (1, 2, Infinite), (2, 3, Finite(2))]).unwrap();
    assert_eq!(path.coefficients, [1]);
    assert_eq!(path.infinite_factors, 1);
    for bad in [
        vec![(0, 0, Infinite)],
        vec![(0, 2, Finite(1))],
        vec![(0, 1, Finite(0)); 2],
    ] {
        assert_eq!(LengthLaw::from_edges(&bad), Err(LengthError::NotTree));
    }
    assert_eq!(
        LengthLaw::from_edges(&[(0, 1, Finite(usize::MAX))]),
        Err(LengthError::ArithmeticLimit)
    );
}

#[test]
fn a_trees_law_is_one_determinant_on_its_leaves_and_branch_points() {
    let mut checked = 0;
    for tree in trees_up_to(9, usize::MAX).into_iter().flatten() {
        let n = tree.len();
        let distance: Vec<Vec<usize>> = (0..n)
            .map(|start| {
                let mut from = vec![usize::MAX; n];
                from[start] = 0;
                let mut stack = vec![start];
                while let Some(v) = stack.pop() {
                    for &w in &tree[v] {
                        if from[w] == usize::MAX {
                            from[w] = from[v] + 1;
                            stack.push(w);
                        }
                    }
                }
                from
            })
            .collect();
        // E·(I − uA + u²(D − I)) = (1 − u²)I, entry by entry.
        for i in 0..n {
            for j in 0..n {
                let mut entry = vec![0; n + 2];
                entry[distance[i][j]] += 1;
                entry[distance[i][j] + 2] += tree[j].len() as i64 - 1;
                for &k in &tree[j] {
                    entry[distance[i][k] + 1] -= 1;
                }
                let expected = if i == j { vec![1, 0, -1] } else { vec![0] };
                assert_eq!(trimmed(entry), expected);
            }
        }
        // det((1 + u²)I − uA) is the crate's law at u².
        let law = tree_cartan(&tree).coxeter_law().unwrap();
        let full: Vec<Vec<Vec<i64>>> = (0..n)
            .map(|i| {
                (0..n)
                    .map(|j| match (i == j, tree[i].contains(&j)) {
                        (true, _) => vec![1, 0, 1],
                        (_, true) => vec![0, -1],
                        _ => vec![0],
                    })
                    .collect()
            })
            .collect();
        assert_eq!(polynomial_determinant(&full), lifted(&law, 0));
        // The same law on the nodes of degree other than two, each with
        // charge degree − 2.
        let charged: Vec<usize> = (0..n).filter(|&v| tree[v].len() != 2).collect();
        let charges: Vec<i64> = charged.iter().map(|&v| tree[v].len() as i64 - 2).collect();
        let between: Vec<Vec<usize>> = charged
            .iter()
            .map(|&i| charged.iter().map(|&j| distance[i][j]).collect())
            .collect();
        assert_eq!(charges.iter().sum::<i64>(), -2);
        assert_eq!(
            charged_determinant(&charges, &between),
            lifted(&law, charged.len() - 1)
        );
        checked += 1;
    }
    assert_eq!(checked, 95);
}

#[test]
fn a_stars_law_on_leaves_and_branch_points_is_a_product_over_its_arms() {
    // The one-hub law cleared of denominators, [k] = 1 + x + … + x^(k−1):
    // P = Π[a_i + 1]·(1 − (d − 1)x) + Σ_i x^(a_i + 1) Π_(j≠i) [a_j + 1].
    let others = |arms: &[usize], skip: usize| {
        let runs = arms.iter().enumerate().filter(|&(i, _)| i != skip);
        runs.fold(vec![1], |p, (_, &a)| multiply(&p, &vec![1; a + 1]))
    };
    let mut checked = 0;
    for d in 1..=5_u32 {
        for code in 0..4_usize.pow(d) {
            let arms: Vec<usize> = (0..d).map(|i| code / 4_usize.pow(i) % 4 + 1).collect();
            if arms.windows(2).any(|pair| pair[0] > pair[1]) {
                continue;
            }
            let mut tree = vec![Vec::new()];
            for &a in &arms {
                let mut at = 0;
                for _ in 0..a {
                    tree.push(vec![at]);
                    let next = tree.len() - 1;
                    tree[at].push(next);
                    at = next;
                }
            }
            let mut product = multiply(&others(&arms, d as usize), &[1, 1 - i64::from(d)]);
            for (i, &a) in arms.iter().enumerate() {
                for (power, c) in others(&arms, i).into_iter().enumerate() {
                    product[a + 1 + power] += c;
                }
            }
            let law = tree_cartan(&tree).coxeter_law().unwrap();
            assert_eq!(trimmed(product), law, "{arms:?}");
            checked += 1;
        }
    }
    assert_eq!(checked, 125);
}

#[test]
fn a_leaf_at_infinity_drops_out_and_leaves_the_ceiling() {
    let reversed = |law: Vec<i64>| law.into_iter().rev().collect::<Vec<_>>();
    // A hub of three arms keeps charge 1 whichever leaves are dropped.
    for (a, b) in [(1, 1), (1, 2), (1, 3), (2, 2), (2, 3), (3, 4)] {
        let star = Star::new(a, b, b).unwrap();
        let (a, b) = (a as usize, b as usize);
        // Arms (a, b, ∞): the short-arm law, reversed.
        let two = [vec![0, a, b], vec![a, 0, a + b], vec![b, a + b, 0]];
        assert_eq!(
            charged_determinant(&[1, -1, -1], &two),
            lifted(&reversed(star.short_law()), 2)
        );
        // Arms (a, ∞, ∞): the k-nacci law, reversed.
        assert_eq!(
            charged_determinant(&[1, -1], &[vec![0, a], vec![a, 0]]),
            lifted(&reversed(star.ceiling_law()), 1)
        );
    }
    // Arms (1, 2, ∞) give plastic.
    assert_eq!(Star::new(1, 2, 2).unwrap().short_law(), [-1, -1, 0, 1]);
    // d arms at infinity leave the hub alone: 1 − (d − 1)u², stretch d − 1.
    for d in 3..=8 {
        assert_eq!(charged_determinant(&[d - 2], &[vec![0]]), [1, 0, 1 - d]);
    }
}

#[test]
fn a_leaf_at_infinity_leaves_one_factor_in_the_law() {
    let start = |p: &[i64], len: usize| -> Vec<i64> {
        let zeros = std::iter::repeat(0);
        p.iter().copied().chain(zeros).take(len).collect()
    };
    // Arms (1, 2, ∞): the hub and two leaves give 1 − x² − x³, which is
    // 5/8 at x = 1/2.
    let reduced = [1, 0, -1, -1];
    let near = [vec![0, 1, 2], vec![1, 0, 3], vec![2, 3, 0]];
    let without = charged_determinant(&[1, -1, -1], &near);
    assert_eq!(without, lifted(&reduced, 2));
    for c in 2..=12_usize {
        let law = Star::new(1, 2, c as u32).unwrap().coxeter_law();
        let mut all = near.to_vec();
        for (row, d) in all.iter_mut().zip([c, c + 1, c + 2]) {
            row.push(d);
        }
        all.push(vec![c, c + 1, c + 2, 0]);
        let with = charged_determinant(&[1, -1, -1, -1], &all);
        assert_eq!(with, lifted(&law, 3));
        // Cleared of denominators the receding leaf keeps a diagonal 1,
        // and the determinant settles on the one without it.
        assert_eq!(with[..2 * c + 4], start(&without, 2 * c + 4));
        // The law divides by one more 1 − x than the reduced law. So
        // (1 − x)·law settles on the reduced law, and the law itself on
        // reduced/(1 − x) = 1 + x − x³ − x⁴ − ⋯, which does not end.
        assert_eq!(multiply(&law, &[1, -1])[..c + 2], start(&reduced, c + 2));
        let series = [1, 1, 0].into_iter().chain(std::iter::repeat(-1));
        assert_eq!(law[..c + 2], series.take(c + 2).collect::<Vec<i64>>());
        // At x = 1/2 the law is 5/4 + 11/2^(c+4): it tends to 5/4, twice
        // the reduced law's 5/8.
        let at_half = |p: &[i64]| -> i64 { p.iter().rev().enumerate().map(|(k, &v)| v << k).sum() };
        assert_eq!(at_half(&law), (5 << (c + 2)) + 11);
        assert_eq!(at_half(&reduced), 5);
    }
    // Two and three receding leaves leave (1 − x)⁻² and (1 − x)⁻³: the
    // law times that power settles on 1 − x − x² and on 1 − 2x.
    for c in 2..=12_u32 {
        let two = Star::new(1, c, c).unwrap().coxeter_law();
        let three = Star::new(c, c, c).unwrap().coxeter_law();
        let terms = c as usize + 1;
        assert_eq!(
            multiply(&two, &[1, -2, 1])[..terms],
            start(&[1, -1, -1], terms)
        );
        assert_eq!(
            multiply(&three, &[1, -3, 3, -1])[..terms],
            start(&[1, -2], terms)
        );
    }
}

/// The sign of a law at the rational `p/q`, from `q^deg · law(p/q)`.
fn sign_at(law: &[i64], p: i128, q: i128) -> i128 {
    let mut value = 0_i128;
    let mut scale = 1_i128;
    for &c in law.iter().rev() {
        value = value * p + i128::from(c) * scale;
        scale *= q;
    }
    value.signum()
}

#[test]
fn a_hub_lays_its_bulk_on_plastic_and_its_skin_on_golden() {
    let star = |a, b, c| Star::new(a, b, c).unwrap();
    // The least stretch at each depth, the number of arms at infinity.
    let lehmer = star(1, 2, 6).coxeter_law();
    assert_eq!(lehmer, [1, 1, 0, -1, -1, -1, -1, -1, 0, 1, 1]);
    let plastic = star(1, 2, 2).short_law();
    assert_eq!(plastic, [-1, -1, 0, 1]);
    let golden = star(1, 2, 2).ceiling_law();
    assert_eq!(golden, [-1, -1, 1]);
    // Three arms at infinity leave the hub alone: 1 − 2u², the law 1 − 2x.
    assert_eq!(charged_determinant(&[1], &[vec![0]]), [1, 0, -2]);

    // Each law has one root above 1 and is positive beyond it, so its sign
    // at a rational above 1 says on which side of the stretch it lies.
    let below = |law: &[i64], p, q| sign_at(law, p, q) < 0;
    let above = |law: &[i64], p, q| sign_at(law, p, q) > 0;
    // Lehmer < 6/5 < plastic < 27/20 < golden < 17/10 < 2.
    assert!(above(&lehmer, 6, 5) && below(&plastic, 6, 5));
    assert!(above(&plastic, 27, 20) && below(&golden, 27, 20));
    assert!(above(&golden, 17, 10));
    // Depth 0: the other two shortest stars past the threshold, and the
    // three one step longer than (1, 2, 6), all stretch more.
    for (a, b, c) in [(1, 3, 4), (2, 2, 3), (1, 2, 7), (1, 3, 6), (2, 2, 6)] {
        assert!(below(&star(a, b, c).coxeter_law(), 6, 5));
    }
    // Depth 1: the two pairs one step longer than (1, 2).
    assert!(below(&star(1, 3, 3).short_law(), 27, 20));
    assert!(below(&star(2, 2, 2).short_law(), 27, 20));
    // Depth 2: the arm one step longer than (1).
    assert!(below(&star(2, 2, 2).ceiling_law(), 17, 10));

    // Each depth piles up on the next from below: an arm of 20 brings the
    // stretch within 13/10..4/3 of plastic, 8/5..13/8 of golden and
    // 19/10..2 of 2.
    let rung = star(1, 2, 20).coxeter_law();
    assert!(below(&rung, 13, 10) && above(&rung, 4, 3) && above(&plastic, 4, 3));
    let short = star(1, 20, 20).short_law();
    assert!(below(&short, 8, 5) && above(&short, 13, 8) && above(&golden, 13, 8));
    let ceiling = star(20, 20, 20).ceiling_law();
    assert!(below(&ceiling, 19, 10) && above(&ceiling, 2, 1));

    // The law at unity is the squared volume: ∏(aᵢ+1)·(Σ 1/(aᵢ+1) − 1),
    // positive where the rung turns, zero at the lock, negative beyond.
    for a in 1..=7_u32 {
        for b in a..=7 {
            for c in b..=7 {
                let (p, q, s) = (i64::from(a) + 1, i64::from(b) + 1, i64::from(c) + 1);
                assert_eq!(
                    star(a, b, c).determinant(),
                    q * s + p * s + p * q - p * q * s
                );
            }
        }
    }
    let unity = |c| star(1, 2, c).determinant();
    assert_eq!([unity(4), unity(5), unity(6)], [1, 0, -1]);
}

use morph::experimental::cartan::{Cartan, determinant};

fn dot(row: &[i64], v: &[i64]) -> i64 {
    row.iter().zip(v).map(|(a, b)| a * b).sum()
}

fn apply(matrix: &[Vec<i64>], v: &[i64]) -> Vec<i64> {
    matrix.iter().map(|row| dot(row, v)).collect()
}

/// `k A⁻¹ e_tip` with `k = |det A|`, by Cramer's rule in integer form.
fn tip_numerator(form: &Cartan, unit: &[i64]) -> Vec<i64> {
    let mut replaced = form.rows().to_vec();
    (0..form.rank())
        .map(|col| {
            for (row, &e) in replaced.iter_mut().zip(unit) {
                row[col] = e;
            }
            let coordinate = -determinant(&replaced).unwrap();
            for (row, original) in replaced.iter_mut().zip(form.rows()) {
                row[col] = original[col];
            }
            coordinate
        })
        .collect()
}

/// Rung `n` inside rung `n+1`: the chain keeps its labels, the new tip is
/// zero and the branch moves to the last label.
fn embed(v: &[i64]) -> Vec<i64> {
    let (chain, branch) = v.split_at(v.len() - 1);
    [chain, &[0], branch].concat()
}

fn congruent(a: &[i64], b: &[i64], k: i64) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y) % k == 0)
}

#[test]
fn long_tip_generates_fractional_sectors_fixed_by_the_native_tick() {
    for n in 10..=14 {
        let form = Cartan::e_series(n).unwrap();
        let tip = n - 2; // branch is numbered last
        let k = n as i64 - 9;
        assert_eq!(form.determinant(), Some(-k));
        let unit: Vec<i64> = (0..n).map(|i| i64::from(i == tip)).collect();
        let v = tip_numerator(&form, &unit);
        let pairings = apply(form.rows(), &v);
        assert_eq!(pairings, unit.iter().map(|&e| k * e).collect::<Vec<_>>());
        assert_eq!(v[tip], k - 1);
        for t in 1..k {
            assert_ne!((t * v[tip]).rem_euclid(k), 0);
        }
        let moved = apply(&form.coxeter_element().unwrap(), &v);
        assert_ne!(moved, v);
        assert!(moved.iter().zip(&v).all(|(a, b)| (a - b) % k == 0));
        assert_eq!(dot(&moved, &apply(form.rows(), &moved)), k * (k - 1));

        // Phase exponents q(v/k) for A and −A, in units of 1/(2k).
        let q = dot(&v, &pairings) / k;
        match k {
            2 => assert_eq!((q, (-q).rem_euclid(4)), (1, 3)),
            3 => assert_eq!((q, (-q).rem_euclid(6)), (2, 4)),
            _ => assert_eq!(q, k - 1),
        }
        // Charge probes t=e_tip and t=A e_tip respectively. Both are
        // nonzero; only the first assigns a fractional reading when k>1.
        assert_eq!(dot(&unit, &v).rem_euclid(k), k - 1);
        let local: Vec<i64> = form.rows().iter().map(|row| row[tip]).collect();
        assert_eq!(dot(&local, &v), k);
    }
}

#[test]
fn the_labels_are_every_one_lap_phase_and_odd_ranks_add_a_two_lap_circle() {
    for n in 10..=14 {
        let form = Cartan::e_series(n).unwrap();
        let tick = form.coxeter_element().unwrap();
        let shifted = |sign: i64| -> Vec<Vec<i64>> {
            let mut m: Vec<Vec<i64>> = tick
                .iter()
                .map(|row| row.iter().map(|&c| sign * c).collect())
                .collect();
            for (i, row) in m.iter_mut().enumerate() {
                row[i] += 1;
            }
            m
        };
        // |Fix C| on the torus is |det(I − C)| = |E_n(1)| = |L*/L|, and every
        // label is fixed, so the labels are all of it. det(I − C) ≠ 0 also
        // leaves zero as the only fixed real vector.
        assert_eq!(determinant(&shifted(-1)), Some(9 - n as i64));
        // Fix C² has order |det(I − C)·det(I + C)|: the same set at even rank,
        // a whole circle at odd rank.
        let flip = determinant(&shifted(1)).unwrap();
        assert_eq!(flip.abs(), i64::from(n % 2 == 0));
        if n % 2 == 1 {
            // The branch minus α₃ + α₅ + ⋯ + α_(n−2) turns over in one lap.
            let u: Vec<i64> = (0..n)
                .map(|i| {
                    if i == n - 1 {
                        1
                    } else {
                        -i64::from(i >= 3 && i % 2 == 1)
                    }
                })
                .collect();
            assert_eq!(apply(&tick, &u), u.iter().map(|&c| -c).collect::<Vec<_>>());
        }
    }
}

#[test]
fn a_fixed_label_slips_on_extension_and_returns_on_a_finite_grid() {
    // Upper laps until the embedded label first returns, for k = 1..5.
    let returns = [1, 102, 168, 310, 3720];
    for (n, period) in (10..=14).zip(returns) {
        let form = Cartan::e_series(n).unwrap();
        let upper = Cartan::e_series(n + 1).unwrap();
        let (tip, k) = (n - 2, n as i64 - 9);
        let unit: Vec<i64> = (0..n).map(|i| i64::from(i == tip)).collect();
        let v = tip_numerator(&form, &unit); // k w, tip coordinate k − 1
        let start = embed(&v);
        let up = upper.coxeter_element().unwrap();
        let moved = apply(&up, &start);

        // Handoff identity in numerators: C₊ i(kw) = i(C kw) + (k w_t) β, with
        // β one on the whole chain and the new tip, zero on the branch.
        let beta: Vec<i64> = (0..=n).map(|i| i64::from(i < n)).collect();
        let lower = embed(&apply(&form.coxeter_element().unwrap(), &v));
        let leak: Vec<i64> = beta.iter().map(|&b| v[tip] * b).collect();
        assert_eq!(
            moved
                .iter()
                .zip(&lower)
                .map(|(a, b)| a - b)
                .collect::<Vec<_>>(),
            leak
        );

        // Modulo k L₊ the slip is −β: −β/k, of order k since β's new-tip
        // coefficient is one. At rank ten the grid is trivial.
        let slipped: Vec<i64> = moved.iter().zip(&beta).map(|(m, b)| m + b).collect();
        assert!(congruent(&slipped, &start, k));
        assert_eq!(congruent(&moved, &start, k), k == 1);

        // The marked end reflection removes the slip at once: (C₊ i(kw), β)
        // = k w_t, so s_β returns i(C kw) and descent is the lower tick.
        let pairing = dot(&apply(upper.rows(), &moved), &beta);
        assert_eq!(pairing, v[tip]);
        let corrected: Vec<i64> = moved
            .iter()
            .zip(&beta)
            .map(|(m, b)| m - pairing * b)
            .collect();
        assert_eq!(corrected, lower);
        assert_eq!(corrected[n - 1], 0);

        // Left alone, the unimodular upper tick permutes (L₊/k)/L₊, so the
        // label returns, but not after k laps: the slip's order is not the
        // period. Track residues mod k; the integer state itself grows.
        let residue = |x: &[i64]| x.iter().map(|c| c.rem_euclid(k)).collect::<Vec<_>>();
        let home = residue(&start);
        let mut state = home.clone();
        for lap in 1..=period {
            state = residue(&apply(&up, &state));
            assert_eq!(state == home, lap == period, "rank {n}, lap {lap}");
        }
    }
}

#[test]
fn affine_tip_is_not_a_dual_sector_generator() {
    let affine = Cartan::e_series(9).unwrap();
    let delta = [2, 4, 6, 5, 4, 3, 2, 1, 3];
    assert_eq!(affine.determinant(), Some(0));
    assert_eq!(apply(affine.rows(), &delta), [0; 9]);
    // Any A x pairs to zero with δ; e_tip pairs to one, so A x=e_tip
    // has no solution even over ℚ. The remaining principal E₈ block is unimodular.
    assert_eq!(delta[7], 1);
    assert_eq!(Cartan::e_series(8).unwrap().determinant(), Some(1));
}

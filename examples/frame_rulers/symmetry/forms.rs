use super::{
    DRIFT, LAWS, Law, Matrix, TONES, clock, degree, determinant, get, history, identity, product,
    scale,
};

pub(super) fn transpose(m: &Matrix) -> Matrix {
    (0..m[0].len())
        .map(|j| m.iter().map(|row| row[j]).collect())
        .collect()
}

/// TᵀBT: the form B read one step later.
fn congruent(step: &Matrix, form: &Matrix) -> Matrix {
    product(&transpose(step), &product(form, step))
}

/// Rank over the rationals: integer elimination, each changed row divided by
/// the gcd of its entries.
fn rank(m: &Matrix) -> usize {
    let mut rows: Vec<Vec<i128>> = m
        .iter()
        .map(|row| row.iter().map(|&v| i128::from(v)).collect())
        .collect();
    let mut rank = 0;
    for col in 0..m[0].len() {
        let Some(p) = (rank..rows.len()).find(|&i| rows[i][col] != 0) else {
            continue;
        };
        rows.swap(rank, p);
        let (top, rest) = rows.split_at_mut(rank + 1);
        let pivot = &top[rank];
        for row in rest {
            let lead = row[col];
            for (v, &q) in row.iter_mut().zip(pivot) {
                *v = *v * pivot[col] - lead * q;
            }
            let gcd = row.iter().fold(0, |mut a, &v| {
                let mut b = v.abs();
                while b != 0 {
                    (a, b) = (b, a % b);
                }
                a
            });
            if gcd > 1 {
                row.iter_mut().for_each(|v| *v /= gcd);
            }
        }
        rank += 1;
    }
    rank
}

/// Dimension over the rationals of the symmetric B with TᵀBT = sign·B: the
/// quadratic forms the step keeps (1) or negates (−1).
pub(super) fn forms(step: &Matrix, sign: i64) -> usize {
    let n = step.len();
    let pairs: Vec<(usize, usize)> = (0..n).flat_map(|i| (i..n).map(move |j| (i, j))).collect();
    let images: Vec<Matrix> = pairs
        .iter()
        .map(|&(i, j)| {
            let mut form = vec![vec![0; n]; n];
            (form[i][j], form[j][i]) = (1, 1);
            let later = congruent(step, &form);
            later
                .iter()
                .zip(scale(&form, sign))
                .map(|(a, b)| a.iter().zip(b).map(|(x, y)| x - y).collect())
                .collect()
        })
        .collect();
    let system: Matrix = pairs
        .iter()
        .map(|&(a, b)| images.iter().map(|m| m[a][b]).collect())
        .collect();
    pairs.len() - rank(&system)
}

/// The Krylov columns s, Ts, …, Tⁿ⁻¹s of `state`: entry (i, j) is s_{i+j}, the
/// Hankel matrix of its history.
pub(super) fn krylov_columns(law: Law, state: &[i64]) -> Matrix {
    let n = degree(law);
    let h = history(law, state, 2 * n - 1);
    (0..n).map(|i| h[i..i + n].to_vec()).collect()
}

/// det[s_{i+j}], i, j < n, of the history from `state`. The next state's Hankel
/// matrix is T times this one, so each step multiplies it by det T = ±1.
pub(super) fn hankel(law: Law, state: &[i64]) -> i128 {
    determinant(&krylov_columns(law, state))
}

/// sᵀ·form·s.
pub(super) fn quadratic(form: &Matrix, s: &[i64]) -> i64 {
    form.iter()
        .zip(s)
        .map(|(row, &a)| a * row.iter().zip(s).map(|(b, &c)| b * c).sum::<i64>())
        .sum()
}

/// A versor acts on vectors as an isometry of its metric. Plastic and
/// supergolden keep and negate no quadratic form; golden negates one; drift and
/// the tones keep nondegenerate ones. Doubling the state makes any step an isometry.
pub(super) fn versors() {
    let [golden, plastic, drift] = ["golden", "plastic", DRIFT].map(get);
    let [six, ten] = [TONES[1].1, TONES[2].1];
    let reciprocal = |law: Law| -> Vec<i64> {
        let constant = law.poly[degree(law)];
        law.poly.iter().rev().map(|c| c * constant).collect()
    };
    assert_eq!(reciprocal(plastic), get("1/plastic").poly);
    for (law, counts) in [
        (golden, [0, 1]),
        (plastic, [0, 0]),
        (get("supergolden"), [0, 0]),
        (drift, [2, 0]),
        (six, [1, 0]),
        (ten, [2, 0]),
    ] {
        let (step, _) = clock(law);
        assert_eq!([forms(&step, 1), forms(&step, -1)], counts, "{}", law.name);
        assert_eq!(reciprocal(law) == law.poly, counts[0] > 0);
    }
    let keeps =
        |law: Law, form: &Matrix, sign: i64| congruent(&clock(law).0, form) == scale(form, sign);
    // Twice the Cassini form s1² − s0s1 − s0², signature (1, 1); two steps keep it.
    let cassini: Matrix = vec![vec![-2, -1], vec![-1, 2]];
    let (step, _) = clock(golden);
    assert!(keeps(golden, &cassini, -1) && determinant(&cassini) == -5);
    assert_eq!(congruent(&product(&step, &step), &cassini), cassini);
    // Four times the discriminant b² − 4ac of at² + bt + c, on (s0, s1, s2): a
    // negative determinant and a positive diagonal entry give signature (2, 1).
    let discriminant: Matrix = vec![vec![1, -4, -1], vec![-4, 16, -4], vec![-1, -4, 1]];
    assert!(keeps(drift, &discriminant, 1));
    assert!(determinant(&discriminant) == -64 && discriminant[0][0] > 0);
    // (t − 1)(t − 3), then t(t − 2): discriminant 4 both times; constants are null.
    let values = [[3, 0, -1], [0, -1, 0], [1, 1, 1]].map(|s| quadratic(&discriminant, &s));
    assert_eq!(values, [16, 16, 0]);
    // Twice s0² − s0s1 + s1², positive definite.
    let eisenstein: Matrix = vec![vec![2, -1], vec![-1, 2]];
    assert!(keeps(six, &eisenstein, 1) && determinant(&eisenstein) == 3);
    // The period-10 tone keeps the sum of the Gram matrices of its ten powers.
    let (step, _) = clock(ten);
    let (mut power, mut average) = (identity(4), vec![vec![0; 4]; 4]);
    for _ in 0..10 {
        let gram = congruent(&power, &identity(4));
        average = average
            .iter()
            .zip(gram)
            .map(|(a, g)| a.iter().zip(g).map(|(x, y)| x + y).collect())
            .collect();
        power = product(&step, &power);
    }
    assert_eq!(power, identity(4));
    assert!(keeps(ten, &average, 1));
    let minor = |k: usize| determinant(&average[..k].iter().map(|r| r[..k].to_vec()).collect());
    assert!((1..=4).all(|k| minor(k) > 0));

    for law in LAWS.into_iter().chain(TONES.map(|(_, tone)| tone)) {
        let (step, _) = clock(law);
        let n = degree(law);
        for seed in [-3, 1, 2] {
            let state: Vec<i64> = (0..n as i64).map(|i| i * i - seed * i + seed).collect();
            let next = &history(law, &state, n + 1)[1..];
            assert_eq!(hankel(law, next), determinant(&step) * hankel(law, &state));
        }
    }
    // Perrin: the discriminant of x³ − x − 1 times the norm of 1.
    assert_eq!(hankel(plastic, &[3, 0, 2]), -23);

    // (v, f) ↦ (Tv, f∘T⁻¹) keeps f(v): the split form of signature (3, 3).
    let (ahead, behind) = clock(plastic);
    let dual = transpose(&behind);
    let doubled: Matrix = (0..6)
        .map(|i| {
            (0..6)
                .map(|j| match (i < 3, j < 3) {
                    (true, true) => ahead[i][j],
                    (false, false) => dual[i - 3][j - 3],
                    _ => 0,
                })
                .collect()
        })
        .collect();
    let split: Matrix = (0..6usize)
        .map(|i| (0..6).map(|j| i64::from(i.abs_diff(j) == 3)).collect())
        .collect();
    assert_eq!(congruent(&doubled, &split), split);
    println!(
        "versors: plastic and supergolden keep and negate no quadratic form; golden negates \
         Cassini (1,1), two steps keep it; drift keeps the discriminant (2,1); tones keep \
         definite forms; plastic keeps the Hankel cubic (Perrin -23); doubled, it keeps a (3,3) form"
    );
}

/// F(s + d) + F(s − d) − 2F(s) for the Hankel cubic F: the odd terms cancel, so
/// it is exactly dᵀ(Hess F)(s)d.
pub(super) fn second(law: Law, s: &[i64], d: &[i64]) -> i128 {
    let at = |sign: i64| -> Vec<i64> { s.iter().zip(d).map(|(a, b)| a + sign * b).collect() };
    hankel(law, &at(1)) + hankel(law, &at(-1)) - 2 * hankel(law, s)
}

/// Hess F at `s`, by polarizing `second` on unit perturbations.
pub(super) fn hessian(law: Law, s: &[i64]) -> Matrix {
    let n = degree(law);
    let unit = |i: usize| -> Vec<i64> { (0..n).map(|k| i64::from(k == i)).collect() };
    let entry = |i: usize, j: usize| {
        let both: Vec<i64> = unit(i).iter().zip(unit(j)).map(|(a, b)| a + b).collect();
        let twice = second(law, s, &both) - second(law, s, &unit(i)) - second(law, s, &unit(j));
        assert_eq!(twice % 2, 0);
        i64::try_from(twice / 2).unwrap()
    };
    (0..n)
        .map(|i| (0..n).map(|j| entry(i, j)).collect())
        .collect()
}

/// (positive, negative) eigenvalue counts of a nonsingular symmetric 3×3 matrix.
/// Its characteristic polynomial λ³ − tλ² + mλ − det has only real roots, so
/// the sign changes of its coefficients count the positive ones exactly.
fn signature(h: &Matrix) -> (usize, usize) {
    let det = determinant(h);
    assert_ne!(det, 0);
    let t = i128::from(h[0][0] + h[1][1] + h[2][2]);
    let m: i128 = [(0, 1), (0, 2), (1, 2)]
        .into_iter()
        .map(|(i, j)| i128::from(h[i][i] * h[j][j] - h[i][j] * h[j][i]))
        .sum();
    let signs: Vec<i128> = [1, -t, m, -det]
        .into_iter()
        .filter(|&c| c != 0)
        .map(i128::signum)
        .collect();
    let positive = signs.windows(2).filter(|w| w[0] != w[1]).count();
    (positive, 3 - positive)
}

/// F(s)·w for the coefficients w with d = Σ w_k T^k s, by Cramer's rule on the
/// Krylov columns; `None` where F(s) = 0.
pub(super) fn krylov(law: Law, s: &[i64], d: &[i64]) -> Option<Vec<i128>> {
    let columns = krylov_columns(law, s);
    let replaced = |k: usize| -> Matrix {
        let mut m = columns.clone();
        m.iter_mut().zip(d).for_each(|(row, &x)| row[k] = x);
        m
    };
    (determinant(&columns) != 0).then(|| (0..d.len()).map(|k| determinant(&replaced(k))).collect())
}

/// The ruler lists its monic polynomial highest degree first.
pub(super) fn discriminant(law: Law) -> i128 {
    let [_, a, b, c] = <[i64; 4]>::try_from(law.poly).unwrap();
    morph::cubic::discriminant([c, b, a]).unwrap()
}

/// Rulers attached to the current plastic state. The Hessian of the kept cubic
/// is nondegenerate off F = 0 but never positive; Krylov coefficients give a
/// positive ruler once a norm on them is chosen. Both move with the state.
pub(super) fn local_rulers() {
    let plastic = get("plastic");
    let (step, _) = clock(plastic);
    let apply = |v: &[i64]| -> Vec<i64> {
        step.iter()
            .map(|row| row.iter().zip(v).map(|(a, b)| a * b).sum())
            .collect()
    };
    let e0 = vec![1, 0, 0];
    let (s, ts) = (e0.clone(), apply(&e0));
    assert_eq!(ts, [0, 0, 1]);
    assert_eq!([hankel(plastic, &s), hankel(plastic, &ts)], [-1, -1]);
    let ports = [(&s, &e0), (&ts, &e0), (&ts, &ts)];
    assert_eq!(ports.map(|(at, d)| second(plastic, at, d)), [-6, 0, -6]);
    assert_eq!(hessian(plastic, &s), [[-6, -4, 0], [-4, -2, 3], [0, 3, 2]]);
    // Squared Krylov length F²|w|² over F².
    let length = |at: &[i64], d: &[i64]| {
        let squares: i128 = krylov(plastic, at, d).unwrap().iter().map(|x| x * x).sum();
        (squares, hankel(plastic, at).pow(2))
    };
    assert_eq!(ports.map(|(at, d)| length(at, d)), [(1, 1), (2, 1), (1, 1)]);

    let (states, nudges) = (cube(2), cube(1));
    for law in LAWS.into_iter().filter(|&law| degree(law) == 3) {
        for x in &states {
            let det = determinant(&hessian(law, x));
            assert_eq!(det, 2 * discriminant(law) * hankel(law, x), "{}", law.name);
        }
    }
    assert_eq!(discriminant(plastic), -23);
    for x in &states {
        let (f, h) = (hankel(plastic, x), hessian(plastic, x));
        assert_eq!(f == 0, x.iter().all(|&v| v == 0));
        if f != 0 {
            assert_eq!(signature(&h), if f > 0 { (2, 1) } else { (1, 2) });
        }
        for y in &states[..9] {
            let sum: Vec<i64> = x.iter().zip(y).map(|(a, b)| a + b).collect();
            let added: Matrix = h
                .iter()
                .zip(hessian(plastic, y))
                .map(|(a, b)| a.iter().zip(b).map(|(u, v)| u + v).collect())
                .collect();
            assert_eq!(hessian(plastic, &sum), added);
        }
        let tx = apply(x);
        for d in &nudges {
            let q = second(plastic, x, d);
            assert_eq!(q, i128::from(quadratic(&h, d)));
            assert_eq!(second(plastic, &tx, &apply(d)), q);
            let Some(w) = krylov(plastic, x, d) else {
                continue;
            };
            let mut power = x.clone();
            let mut combined = vec![0; 3];
            for &c in &w {
                for (v, &p) in combined.iter_mut().zip(&power) {
                    *v += c * i128::from(p);
                }
                power = apply(&power);
            }
            let scaled: Vec<i128> = d.iter().map(|&y| f * i128::from(y)).collect();
            assert_eq!(combined, scaled);
            let (mut a, mut b) = (x.clone(), d.clone());
            for _ in 0..10 {
                (a, b) = (apply(&a), apply(&b));
            }
            assert_eq!(krylov(plastic, &a, &b), Some(w));
        }
    }

    // The golden cubic's alternating and Fibonacci states have F = 0: the
    // Hessian is singular and the columns no longer reach e0.
    let golden_cubic = get("golden cubic");
    for x in [[1, -1, 1], [0, 1, 1]] {
        let columns = krylov_columns(golden_cubic, &x);
        let reach: Matrix = columns
            .iter()
            .zip(&e0)
            .map(|(row, &v)| row.iter().copied().chain([v]).collect())
            .collect();
        assert_eq!(hankel(golden_cubic, &x), 0);
        assert_eq!(determinant(&hessian(golden_cubic, &x)), 0);
        assert!(rank(&reach) > rank(&columns));
    }
    // Compare all nine named clocks on the seven primitive binary triples.
    for (law, expected) in LAWS[..9].iter().zip([3, 7, 3, 7, 3, 3, 7, 7, 3]) {
        let units = (1..8)
            .filter(|m| {
                let s = [m & 1, (m >> 1) & 1, (m >> 2) & 1];
                hankel(*law, &s) & 1 == 1
            })
            .count();
        assert_eq!(units, expected, "{}", law.name);
    }
    // Generate the capture by running a signed trajectory, then wrap the port.
    let old = [-2, 6, 0];
    let forward = history(plastic, &old, 4);
    let base = core::array::from_fn(|i| forward[i + 1] as u8);
    let capture = old.map(|v| (6 * v) as u8);
    let read = morph::experimental::frame::wrapped::plastic_gain_phase(base, capture).unwrap();
    assert_eq!(
        (read.gain, read.gain_modulus, read.lag, read.period),
        (6, 128, 223, 224)
    );
    println!("wrapping plastic: {base:?} to {capture:?} gives gain 6 mod 128, lag -1 mod 224");
    println!(
        "local rulers: plastic Hessian has det -46F; for nonzero F the signature is (2,1) or \
         (1,2); port e0 reads -6, then 0 one step on, -6 when carried; squared Krylov length \
         1, then 2, 1 when carried; at F = 0 the Hessian is singular and there is no Krylov basis"
    );
}

/// Every state with entries in −r..=r.
pub(super) fn cube(r: i64) -> Vec<Vec<i64>> {
    (-r..=r)
        .flat_map(|a| (-r..=r).flat_map(move |b| (-r..=r).map(move |c| vec![a, b, c])))
        .collect()
}

/// Power sums p_0..p_4 of a cubic law's roots: Newton's identities, then the law.
pub(super) fn power_sums(law: Law) -> Vec<i64> {
    let [_, a, b, _] = <[i64; 4]>::try_from(law.poly).unwrap();
    history(law, &[3, -a, a * a - 2 * b], 5)
}

/// p_i p_j − p_{i+j}. On Krylov coefficients w it is Tr(x)² − Tr(x²) for
/// x = Σ w_k λ^k: twice the second symmetric function of x's conjugates.
fn trace_form(law: Law) -> Matrix {
    let p = power_sums(law);
    (0..3)
        .map(|i| (0..3).map(|j| p[i] * p[j] - p[i + j]).collect())
        .collect()
}

/// adj(m) for a 3×3 matrix: m·adj(m) = det(m)·I.
pub(super) fn adjugate(m: &Matrix) -> Matrix {
    let at = |i: usize, j: usize| m[i % 3][j % 3];
    let entry = |i: usize, j: usize| {
        at(j + 1, i + 1) * at(j + 2, i + 2) - at(j + 1, i + 2) * at(j + 2, i + 1)
    };
    (0..3)
        .map(|i| (0..3).map(|j| entry(i, j)).collect())
        .collect()
}

/// The Hessian ruler of each cubic law is one fixed form M = V(J − I)Vᵀ read in
/// the moving Krylov coordinates: F·Hess F = adj(K)ᵀ·M·adj(K).
pub(super) fn fixed_form() {
    let plastic = get("plastic");
    assert_eq!(power_sums(plastic), [3, 0, 2, 3, 2]);
    assert_eq!(trace_form(plastic), [[6, 0, 4], [0, -2, -3], [4, -3, 2]]);
    for law in LAWS.into_iter().filter(|&law| degree(law) == 3) {
        let (form, disc) = (trace_form(law), discriminant(law));
        let p = power_sums(law);
        let sums: Matrix = (0..3).map(|i| p[i..i + 3].to_vec()).collect();
        assert_eq!(determinant(&sums), disc, "{}", law.name);
        assert_eq!(determinant(&form), 2 * disc, "{}", law.name);
        let inertia = (disc != 0).then(|| signature(&form));
        if let Some(counts) = inertia {
            let expected = if disc < 0 { (2, 1) } else { (1, 2) };
            assert_eq!(counts, expected, "{}", law.name);
        }
        for s in &cube(2) {
            let (columns, h) = (krylov_columns(law, s), hessian(law, s));
            let (adj, f) = (adjugate(&columns), i64::try_from(hankel(law, s)).unwrap());
            assert_eq!(product(&columns, &adj), scale(&identity(3), f));
            assert_eq!(congruent(&adj, &form), scale(&h, f), "{}", law.name);
            if let Some((plus, minus)) = inertia.filter(|_| f != 0) {
                let expected = if f > 0 { (plus, minus) } else { (minus, plus) };
                assert_eq!(signature(&h), expected, "{}", law.name);
            }
        }
    }
    println!(
        "fixed form: F Hess F = adj(K)^T M adj(K) with M = p p^T - [p_(i+j)] for every cubic law; \
         det M = 2 disc; plastic M = [[6,0,4],[0,-2,-3],[4,-3,2]] of signature (2,1)"
    );
}

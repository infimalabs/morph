//! Minimal vectors of three Eisenstein lattices, folded into rays.
//! Coordinates are Eisenstein integers a + bω, where ω² = −1 − ω and θ = 1 + 2ω = √−3.
//! Each lattice is a θ-adic tower: a lifted ternary code at one level and
//! free (or sum-checked) digits below it.

type E = [i32; 2];

/// The six units, as successive powers of −ω² = e^{iπ/3}.
const UNITS: [E; 6] = [[1, 0], [1, 1], [0, 1], [-1, 0], [-1, -1], [0, -1]];
const THETA: E = [1, 2];
const THREE: E = [3, 0];
const OMEGA: E = [0, 1];

fn add([a, b]: E, [c, d]: E) -> E {
    [a + c, b + d]
}
fn sub([a, b]: E, [c, d]: E) -> E {
    [a - c, b - d]
}
fn conj([a, b]: E) -> E {
    [a - b, -b]
}
fn mul([a, b]: E, [c, d]: E) -> E {
    [a * c - b * d, a * d + b * c - b * d]
}
fn norm([a, b]: E) -> i32 {
    a * a - a * b + b * b
}
/// ω ≡ 1 modulo θ, so a + bω reduces to a + b in 𝔽₃.
fn mod_theta([a, b]: E) -> i32 {
    (a + b).rem_euclid(3)
}

/// Round the two coordinates of a/b = a·b̄/N(b) separately. The quotient need
/// not be closest in norm; the remainder has norm at most ¾·N(b).
fn nearest(a: E, b: E) -> E {
    let n = norm(b);
    let round = |x: i32| (2 * x + n).div_euclid(2 * n);
    let [p, q] = mul(a, conj(b));
    [round(p), round(q)]
}

/// Lifts of every word spanned by `rows` over 𝔽₃, with entries in {−1, 0, 1}.
fn span(rows: &[&[i32]]) -> Vec<Vec<i32>> {
    let lift = |x: i32| (x + 1).rem_euclid(3) - 1;
    let mut words = vec![vec![0; rows[0].len()]];
    for row in rows {
        words = words
            .iter()
            .flat_map(|w| {
                (0..3).map(move |k| w.iter().zip(*row).map(|(x, r)| lift(x + k * r)).collect())
            })
            .collect();
    }
    words
}

/// The cosets `base + tail·z` with `z` free, or with Σz ≡ the given residue mod θ.
/// The real form is (2/real)·Re⟨x,y⟩.
struct Tower {
    name: &'static str,
    cosets: Vec<(Vec<E>, Option<i32>)>,
    tail: E,
    minimum: i32,
    real: i32,
}

/// E₈: tetracode words at level one, θ below (the Witting chart).
fn e8() -> Tower {
    let code = span(&[&[1, 1, 1, 0], &[0, 1, -1, 1]]);
    Tower {
        name: "E8",
        cosets: code
            .iter()
            .map(|c| (c.iter().map(|&x| [x, 0]).collect(), None))
            .collect(),
        tail: THETA,
        minimum: 3,
        real: 3,
    }
}

/// m·𝟙 + θc + 3z, m ∈ {0, ±1}; the word c ranges over `code`; `checked` asks Σz ≡ m mod θ.
fn layered(name: &'static str, code: &[Vec<i32>], checked: bool, minimum: i32, real: i32) -> Tower {
    let cosets = [0, 1, -1]
        .into_iter()
        .flat_map(|m| {
            code.iter().map(move |c| {
                let base = c.iter().map(|&x| add([m, 0], mul(THETA, [x, 0]))).collect();
                (base, checked.then_some(m.rem_euclid(3)))
            })
        })
        .collect();
    Tower {
        name,
        cosets,
        tail: THREE,
        minimum,
        real,
    }
}

/// K₁₂: x_i ≡ x_j mod θ and Σx ≡ 0 mod 3, i.e. the zero-sum code at θ.
fn k12() -> Tower {
    let rows: Vec<Vec<i32>> = (0..5)
        .map(|i| {
            (0..6)
                .map(|j| [0, 1][(j == i) as usize] - [0, 1][(j == 5) as usize])
                .collect()
        })
        .collect();
    let rows: Vec<&[i32]> = rows.iter().map(Vec::as_slice).collect();
    layered("K12", &span(&rows), false, 6, 3)
}

/// Generator of the ternary Golay code in the coordinates of the Leech construction.
const GOLAY: [[i32; 12]; 6] = [
    [1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1],
    [0, 1, 0, 0, 0, 0, -1, 0, 1, -1, -1, 1],
    [0, 0, 1, 0, 0, 0, -1, 1, 0, 1, -1, -1],
    [0, 0, 0, 1, 0, 0, -1, -1, 1, 0, 1, -1],
    [0, 0, 0, 0, 1, 0, -1, -1, -1, 1, 0, 1],
    [0, 0, 0, 0, 0, 1, -1, 1, -1, -1, 1, 0],
];

fn golay() -> Vec<Vec<i32>> {
    let rows: Vec<&[i32]> = GOLAY.iter().map(|r| r.as_slice()).collect();
    span(&rows)
}

/// Leech: m·𝟙 + θc + 3z with c in the ternary Golay code and Σz ≡ m mod θ.
fn leech() -> Tower {
    layered("Leech", &golay(), true, 18, 9)
}

/// Every nonzero vector with Σ|x_i|² at most `bound`, with that norm.
fn shell(tower: &Tower, bound: i32) -> Vec<(i32, Vec<E>)> {
    const BOX: i32 = 6;
    let mut found = Vec::new();
    for (base, need) in &tower.cosets {
        let options: Vec<Vec<(E, i32, i32)>> = base
            .iter()
            .map(|&b| {
                let mut column = Vec::new();
                for z in (-BOX..=BOX).flat_map(|p| (-BOX..=BOX).map(move |q| [p, q])) {
                    let x = add(b, mul(tower.tail, z));
                    if norm(x) <= bound {
                        assert!(z[0].abs() < BOX && z[1].abs() < BOX, "digit box too small");
                        column.push((x, norm(x), mod_theta(z)));
                    }
                }
                column.sort_by_key(|o| o.1);
                column
            })
            .collect();
        if options.iter().any(Vec::is_empty) {
            continue;
        }
        let mut floor = vec![0; options.len() + 1];
        for i in (0..options.len()).rev() {
            floor[i] = floor[i + 1] + options[i][0].1;
        }
        let mut prefix = Vec::with_capacity(options.len());
        descend(&options, &floor, bound, 0, *need, &mut prefix, &mut found);
    }
    found
}

fn descend(
    options: &[Vec<(E, i32, i32)>],
    floor: &[i32],
    left: i32,
    sum: i32,
    need: Option<i32>,
    prefix: &mut Vec<E>,
    found: &mut Vec<(i32, Vec<E>)>,
) {
    let at = prefix.len();
    if at == options.len() {
        let norm = prefix.iter().map(|&x| norm(x)).sum();
        if norm > 0 && need.is_none_or(|s| s == sum) {
            found.push((norm, prefix.clone()));
        }
        return;
    }
    for &(x, n, z) in &options[at] {
        if n + floor[at + 1] > left {
            break;
        }
        prefix.push(x);
        descend(options, floor, left - n, (sum + z) % 3, need, prefix, found);
        prefix.pop();
    }
}

/// The lexicographically least of the six unit multiples: one representative per ray.
fn ray(x: &[E]) -> Vec<E> {
    UNITS
        .iter()
        .map(|&u| x.iter().map(|&c| mul(u, c)).collect::<Vec<E>>())
        .min()
        .expect("six units")
}

/// Minimal vectors, their rays, and how many vectors each ray holds.
struct Fold {
    norms: Vec<(i32, usize)>,
    vectors: usize,
    rays: Vec<Vec<E>>,
    orbit_sizes: Vec<usize>,
}

fn fold(found: &[(i32, Vec<E>)], minimum: i32) -> Fold {
    let mut norms: Vec<(i32, usize)> = Vec::new();
    for (n, _) in found {
        match norms.iter_mut().find(|(m, _)| m == n) {
            Some((_, count)) => *count += 1,
            None => norms.push((*n, 1)),
        }
    }
    norms.sort_unstable();
    let mut reps: Vec<Vec<E>> = found
        .iter()
        .filter(|(n, _)| *n == minimum)
        .map(|(_, x)| ray(x))
        .collect();
    let vectors = reps.len();
    reps.sort_unstable();
    let mut rays: Vec<Vec<E>> = Vec::new();
    let mut orbit_sizes = Vec::new();
    for r in reps {
        if rays.last() == Some(&r) {
            *orbit_sizes.last_mut().expect("paired with rays") += 1;
        } else {
            rays.push(r);
            orbit_sizes.push(1);
        }
    }
    Fold {
        norms,
        vectors,
        rays,
        orbit_sizes,
    }
}

/// For every ray, how many rays (itself included) give each |⟨u,v⟩|².
/// Returns each distinct row, largest |⟨u,v⟩|² first, with how many rays read it.
fn spectrum(rays: &[Vec<E>], minimum: i32) -> Vec<(Vec<(i32, u32)>, usize)> {
    // ⟨u,v⟩ = Σ ū_k v_k = P + Qω with P = (a−b)c + bd and Q = ad − bc.
    let width = 2 * rays[0].len();
    let left =
        |pick: fn(E) -> E| -> Vec<i32> { rays.iter().flatten().flat_map(|&x| pick(x)).collect() };
    let p_side = left(|[a, b]| [a - b, b]);
    let q_side = left(|[a, b]| [-b, a]);
    let right: Vec<i32> = rays.iter().flatten().flatten().copied().collect();
    let mut bin = vec![usize::MAX; (minimum * minimum + 1) as usize];
    let mut values = Vec::new();
    let mut rows = vec![[0u32; 16]; rays.len()];
    for i in 0..rays.len() {
        let (pu, qu) = (&p_side[i * width..][..width], &q_side[i * width..][..width]);
        for j in i..rays.len() {
            let v = &right[j * width..][..width];
            let p: i32 = pu.iter().zip(v).map(|(x, y)| x * y).sum();
            let q: i32 = qu.iter().zip(v).map(|(x, y)| x * y).sum();
            let n = (p * p - p * q + q * q) as usize;
            if bin[n] == usize::MAX {
                bin[n] = values.len();
                values.push(n as i32);
            }
            rows[i][bin[n]] += 1;
            if j != i {
                rows[j][bin[n]] += 1;
            }
        }
    }
    let mut classes: Vec<(Vec<(i32, u32)>, usize)> = Vec::new();
    for counts in &rows {
        let mut row: Vec<(i32, u32)> = values
            .iter()
            .zip(counts)
            .map(|(&v, &c)| (v, c))
            .filter(|&(_, c)| c > 0)
            .collect();
        row.sort_unstable_by_key(|&(n, _)| std::cmp::Reverse(n));
        match classes.iter_mut().find(|(r, _)| *r == row) {
            Some((_, rays)) => *rays += 1,
            None => classes.push((row, 1)),
        }
    }
    classes.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    classes
}

fn fraction(n: i32, d: i32) -> String {
    let g = (1..=d)
        .rev()
        .find(|g| n % g == 0 && d % g == 0)
        .unwrap_or(1);
    match (n / g, d / g) {
        (0, _) => "0".into(),
        (p, 1) => p.to_string(),
        (p, q) => format!("{p}/{q}"),
    }
}

/// Order-three coordinate permutations with `fixed` fixed points, (πx)_{π(i)} = x_i,
/// that map every Golay generator row into the code. Each one fixes m·𝟙 and Σz,
/// so it preserves the Leech tower.
fn golay_turns(fixed: usize) -> Vec<[usize; 12]> {
    let code: std::collections::HashSet<Vec<i32>> = golay().into_iter().collect();
    let mut found = Vec::new();
    cycles(&mut [0; 12], &mut [false; 12], fixed, &mut |p| {
        let keeps = |row: &[i32; 12]| {
            let mut word = vec![0; 12];
            for (i, &x) in row.iter().enumerate() {
                word[p[i]] = x;
            }
            code.contains(&word)
        };
        if GOLAY.iter().all(keeps) {
            found.push(*p);
        }
    });
    found
}

/// Visits every permutation of order three with exactly `fixed` fixed points.
fn cycles(
    perm: &mut [usize; 12],
    used: &mut [bool; 12],
    fixed: usize,
    visit: &mut impl FnMut(&[usize; 12]),
) {
    let Some(i) = used.iter().position(|u| !u) else {
        if fixed == 0 {
            visit(perm);
        }
        return;
    };
    used[i] = true;
    if fixed > 0 {
        perm[i] = i;
        cycles(perm, used, fixed - 1, visit);
    }
    for j in i + 1..12 {
        for k in i + 1..12 {
            if j == k || used[j] || used[k] {
                continue;
            }
            (used[j], used[k]) = (true, true);
            (perm[i], perm[j], perm[k]) = (j, k, i);
            cycles(perm, used, fixed, visit);
            (used[j], used[k]) = (false, false);
        }
    }
    used[i] = false;
}

/// The vectors a coordinate permutation leaves in place.
fn fixed_by(vectors: &[(i32, Vec<E>)], p: &[usize; 12]) -> Vec<(i32, Vec<E>)> {
    vectors
        .iter()
        .filter(|(_, x)| (0..12).all(|i| x[p[i]] == x[i]))
        .cloned()
        .collect()
}

/// Row-reduces over Z[ω] on the first `columns` entries by Euclidean steps, which are
/// unimodular, and returns the rank; rows past it vanish on those columns.
fn echelon(rows: &mut [Vec<E>], columns: usize) -> usize {
    let mut rank = 0;
    for col in 0..columns {
        while let Some(best) = (rank..rows.len())
            .filter(|&r| rows[r][col] != [0, 0])
            .min_by_key(|&r| norm(rows[r][col]))
        {
            rows.swap(rank, best);
            let (pivot, rest) = rows[rank..].split_first_mut().expect("rank below rows");
            let mut cleared = true;
            for row in rest {
                if row[col] != [0, 0] {
                    let q = nearest(row[col], pivot[col]);
                    for (x, &y) in row.iter_mut().zip(pivot.iter()) {
                        *x = sub(*x, mul(q, y));
                    }
                    cleared &= row[col] == [0, 0];
                }
            }
            if cleared {
                rank += 1;
                break;
            }
        }
    }
    rank
}

/// Upper-triangular basis of the Z[ω]-span of `rows`, with every entry above a pivot
/// reduced by it. The span must have full rank.
fn basis(mut rows: Vec<Vec<E>>) -> Vec<Vec<E>> {
    let n = rows[0].len();
    assert_eq!(echelon(&mut rows, n), n, "spanning set of full rank");
    rows.truncate(n);
    for j in 1..n {
        let pivot = rows[j].clone();
        for row in &mut rows[..j] {
            let q = nearest(row[j], pivot[j]);
            for (x, &y) in row.iter_mut().zip(&pivot) {
                *x = sub(*x, mul(q, y));
            }
        }
    }
    rows
}

/// A generator matrix of the tower: tail digits (sum-checked when asked), then one
/// vector per coset. The cosets must be distinct modulo the digits, and the index
/// Π N(pivot) must equal N(tail)ⁿ·(3 if checked)/#cosets, so their union is the span.
fn tower_basis(tower: &Tower) -> Vec<Vec<E>> {
    let n = tower.cosets[0].0.len();
    let checked = tower.cosets[0].1.is_some();
    let axis =
        |i: usize, x: E| -> Vec<E> { (0..n).map(|j| if j == i { x } else { [0, 0] }).collect() };
    let mut rows: Vec<Vec<E>> = (0..n)
        .map(|i| match (checked, i + 1 < n) {
            (false, _) => axis(i, tower.tail),
            (true, true) => {
                let mut v = axis(i, tower.tail);
                v[n - 1] = sub(v[n - 1], tower.tail);
                v
            }
            (true, false) => axis(i, mul(tower.tail, THETA)),
        })
        .collect();
    let mut residues = std::collections::HashSet::new();
    for (base, need) in &tower.cosets {
        let mut v = base.clone();
        v[0] = add(v[0], mul(tower.tail, [need.unwrap_or(0), 0]));
        let digits: Vec<E> = v.iter().map(|&x| nearest(x, tower.tail)).collect();
        let rest: Vec<E> = v
            .iter()
            .zip(&digits)
            .map(|(&x, &z)| sub(x, mul(z, tower.tail)))
            .collect();
        let sum = digits.iter().map(|&z| mod_theta(z)).sum::<i32>() % 3;
        residues.insert((rest, if checked { sum } else { 0 }));
        rows.push(v);
    }
    assert_eq!(residues.len(), tower.cosets.len(), "cosets repeat");
    let b = basis(rows);
    let index: u64 = (0..n).map(|j| norm(b[j][j]) as u64).product();
    let digits = (norm(tower.tail) as u64).pow(n as u32) * if checked { 3 } else { 1 };
    assert_eq!(
        index * tower.cosets.len() as u64,
        digits,
        "cosets not closed"
    );
    b
}

/// Exact determinant by fraction-free elimination.
fn determinant(m: &[Vec<i64>]) -> i128 {
    let mut a: Vec<Vec<i128>> = m
        .iter()
        .map(|r| r.iter().map(|&x| i128::from(x)).collect())
        .collect();
    let n = a.len();
    let (mut sign, mut prev) = (1, 1);
    for k in 0..n {
        let Some(p) = (k..n).find(|&r| a[r][k] != 0) else {
            return 0;
        };
        if p != k {
            a.swap(p, k);
            sign = -sign;
        }
        for i in k + 1..n {
            for j in k + 1..n {
                a[i][j] = (a[i][j] * a[k][k] - a[i][k] * a[k][j]) / prev;
            }
        }
        prev = a[k][k];
    }
    sign * a[n - 1][n - 1]
}

/// Whether 3·G⁻¹ = 3·adj(G)/det G is integral, i.e. three times the dual lies in L.
fn three_elementary(gram: &[Vec<i64>], det: i128) -> bool {
    let n = gram.len();
    det.abs() == 1
        || (0..n).all(|i| {
            (0..n).all(|j| {
                let minor: Vec<Vec<i64>> = (0..n)
                    .filter(|&r| r != i)
                    .map(|r| (0..n).filter(|&c| c != j).map(|c| gram[r][c]).collect())
                    .collect();
                3 * determinant(&minor) % det == 0
            })
        })
}

/// The Z[ω]-span of an upper-triangular basis under (2/k)·Re Σ w_i x̄_i y_i, read on {g, ωg}.
/// `theta_dual` is θ⁻¹L ⊂ L*; with det L = 3^rank it makes θL* = L, `theta_modular`.
#[derive(Debug, PartialEq)]
struct Invariants {
    rank: usize,
    index: u64,
    det: i128,
    even: bool,
    three_elementary: bool,
    theta_dual: bool,
    theta_modular: bool,
}

fn invariants(basis: &[Vec<E>], weights: &[i32], k: i32) -> Invariants {
    let index: u64 = basis
        .iter()
        .enumerate()
        .map(|(j, g)| norm(g[j]) as u64)
        .product();
    let real: Vec<Vec<E>> = basis
        .iter()
        .flat_map(|g| [g.clone(), g.iter().map(|&x| mul(OMEGA, x)).collect()])
        .collect();
    let mut theta_dual = true;
    let gram: Vec<Vec<i64>> = real
        .iter()
        .map(|u| {
            real.iter()
                .map(|v| {
                    let [p, q] = (0..u.len()).fold([0, 0], |s, i| {
                        add(s, mul([weights[i], 0], mul(conj(u[i]), v[i])))
                    });
                    // 2·Re(θ⁻¹(P + Qω)) = Q, so the twisted pairing is Q/k.
                    theta_dual = theta_dual && q % k == 0;
                    let twice_real = 2 * p - q;
                    assert_eq!(twice_real % k, 0, "real form not integral");
                    i64::from(twice_real / k)
                })
                .collect()
        })
        .collect();
    let det = determinant(&gram);
    // Z[ω] with weight w has real determinant 3w²/k²; a sublattice multiplies it by index².
    let unit: i128 = weights.iter().map(|&w| 3 * i128::from(w * w)).product();
    assert_eq!(
        det * i128::from(k).pow(2 * basis.len() as u32),
        unit * i128::from(index).pow(2),
        "pivots and Gram disagree"
    );
    // det(θ⁻¹L) = det L/3^{2·rank} equals det L* = 1/det L exactly when det L = 3^rank.
    let theta_modular = theta_dual && det == 3i128.pow(basis.len() as u32);
    Invariants {
        rank: basis.len(),
        index,
        det,
        even: (0..gram.len()).all(|i| gram[i][i] % 2 == 0),
        three_elementary: three_elementary(&gram, det),
        theta_dual,
        theta_modular,
    }
}

/// Leech ∩ Fix(σ): the kernel of x ↦ (x_{σ(i)} − x_i) on the generator rows, found by
/// the same elimination on rows carrying their coefficients.
fn fixed_lattice(basis: &[Vec<E>], p: &[usize; 12]) -> Vec<Vec<E>> {
    let moved: Vec<usize> = (0..12).filter(|&i| p[i] != i).collect();
    let mut rows: Vec<Vec<E>> = basis
        .iter()
        .enumerate()
        .map(|(r, g)| {
            let image = moved.iter().map(|&i| sub(g[p[i]], g[i]));
            image
                .chain((0..basis.len()).map(|c| if c == r { [1, 0] } else { [0, 0] }))
                .collect()
        })
        .collect();
    let rank = echelon(&mut rows, moved.len());
    rows[rank..]
        .iter()
        .map(|row| {
            let t = &row[moved.len()..];
            (0..12)
                .map(|c| {
                    t.iter()
                        .zip(basis)
                        .fold([0, 0], |s, (&ti, g)| add(s, mul(ti, g[c])))
                })
                .collect()
        })
        .collect()
}

/// One coordinate per orbit of σ, the least, with the orbit size as its Hermitian weight.
fn orbit_coordinates(p: &[usize; 12]) -> (Vec<usize>, Vec<i32>) {
    (0..12)
        .filter(|&i| i <= p[i] && i <= p[p[i]])
        .map(|i| (i, if p[i] == i { 1 } else { 3 }))
        .unzip()
}

/// The fixed sublattice and the span of its minima for a turn of type 1³3³,
/// with an independent index check from the fixed Golay words.
fn fixed_invariants(
    leech: &[Vec<E>],
    minimal: &[(i32, Vec<E>)],
    code: &[Vec<i32>],
    p: &[usize; 12],
) -> (Invariants, Invariants, u64) {
    let (at, weights) = orbit_coordinates(p);
    let read = |x: &[E]| -> Vec<E> { at.iter().map(|&i| x[i]).collect() };
    let whole = basis(fixed_lattice(leech, p).iter().map(|x| read(x)).collect());
    let spanned = basis(fixed_by(minimal, p).iter().map(|(_, x)| read(x)).collect());
    let whole = invariants(&whole, &weights, 9);
    let words = code
        .iter()
        .filter(|word| p.iter().enumerate().all(|(i, &j)| word[i] == word[j]))
        .count() as u64;
    // Modulo 3, the six orbit coordinates give 9⁶ residues. The tail
    // sum cuts by a further factor of three (a fixed coordinate can
    // supply any residue), and each fixed word has three distinct m lifts.
    assert_eq!(whole.index * words, 9u64.pow(6), "fixed coset index");
    (whole, invariants(&spanned, &weights, 9), words)
}

fn power_of_three(n: u64) -> String {
    match (0..40).find(|&e| 3u64.pow(e) == n) {
        Some(e) => format!("3^{e}"),
        None => n.to_string(),
    }
}

fn print_invariants(name: &str, i: &Invariants) {
    let yes = |b: bool| if b { "yes" } else { "no" };
    println!(
        "{name:<11} {:>5} {:>6} {:>8} {:>5} {:>9} {:>10} {:>9}",
        i.rank,
        power_of_three(i.index),
        i.det,
        yes(i.even),
        yes(i.three_elementary),
        yes(i.theta_dual),
        yes(i.theta_modular)
    );
}

fn invariants_header() {
    println!(
        "{:<11} {:>5} {:>6} {:>8} {:>5} {:>9} {:>10} {:>9}",
        "", "basis", "index", "real det", "even", "3L* in L", "L/th in L*", "th L* = L"
    );
}

fn report(name: &str, rank: usize, minimum: i32, fold: &Fold) {
    let orbit = if fold.orbit_sizes.iter().all(|&s| s == 6) {
        "6"
    } else {
        "mixed"
    };
    let classes = spectrum(&fold.rays, minimum);
    let read = |row: &[(i32, u32)]| -> String {
        let terms: Vec<String> = row
            .iter()
            .map(|&(n, c)| format!("{}: {c}", fraction(n, minimum * minimum)))
            .collect();
        terms.join(", ")
    };
    let head = format!(
        "{name:<6} {rank:>4} {minimum:>4} {:>8} {:>6} {orbit:>6}",
        fold.vectors,
        fold.rays.len()
    );
    if let [(row, _)] = classes.as_slice() {
        println!("{head}  {} (every ray alike)", read(row));
        return;
    }
    println!("{head}  {} row classes:", classes.len());
    for (row, rays) in &classes {
        println!("{:>44} rays: {}", rays, read(row));
    }
}

fn main() {
    println!("Minimal vectors of three Eisenstein towers, folded by the six units of Z[w].");
    println!("|<u,v>|^2 is normalised by the squared minimum; counts include the ray itself.");
    println!();
    println!(
        "{:<6} {:>4} {:>4} {:>8} {:>6} {:>6}  overlap spectrum per ray",
        "", "rank", "min", "vectors", "rays", "orbit"
    );
    for tower in [e8(), k12(), leech()] {
        let found = shell(&tower, tower.minimum);
        let fold = fold(&found, tower.minimum);
        assert_eq!(
            fold.norms[0].0, tower.minimum,
            "{}: a shorter vector exists",
            tower.name
        );
        report(tower.name, tower.cosets[0].0.len(), tower.minimum, &fold);
    }
    println!();
    println!("Upper-triangular Z[w] generator matrices from the tail digits and coset vectors:");
    invariants_header();
    for tower in [e8(), k12(), leech()] {
        let b = tower_basis(&tower);
        print_invariants(tower.name, &invariants(&b, &vec![1; b.len()], tower.real));
    }
    println!();
    println!("Leech minimal vectors fixed by a code-preserving coordinate third-turn:");
    let leech_basis = tower_basis(&leech());
    let leech = shell(&leech(), 18);
    let code = golay();
    for (fixed, name) in [(3, "1^3 3^3"), (0, "3^4")] {
        let turns = golay_turns(fixed);
        let Some(first) = turns.first() else {
            println!("type {name}: no permutation preserves the code");
            continue;
        };
        let fixed_part = fold(&fixed_by(&leech, first), 18);
        let read = |f: &Fold| (f.vectors, spectrum(&f.rays, 18));
        let reference = read(&fixed_part);
        let alike = turns
            .iter()
            .all(|p| read(&fold(&fixed_by(&leech, p), 18)) == reference);
        let verdict = if alike {
            "every turn alike"
        } else {
            "turns differ"
        };
        println!(
            "type {name}: {} turns preserve the code; fixed vectors and rows: {verdict}",
            turns.len()
        );
        report(name, fixed + (12 - fixed) / 3, 18, &fixed_part);
        if fixed == 3 {
            let lattices = fixed_invariants(&leech_basis, &leech, &code, first);
            let mut alike = true;
            for p in &turns[1..] {
                alike &= fixed_invariants(&leech_basis, &leech, &code, p) == lattices;
            }
            println!(
                "First turn: {} fixed Golay words, {} cosets of the sum-checked tail.",
                lattices.2,
                3 * lattices.2
            );
            println!(
                "fixed sublattice and the span of its minimal vectors, {}:",
                if alike {
                    "every turn alike"
                } else {
                    "turns differ"
                }
            );
            invariants_header();
            print_invariants("fixed", &lattices.0);
            print_invariants("its minima", &lattices.1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ⟨u,v⟩ = Σ ū_k v_k summed term by term, independent of the split products in `spectrum`.
    fn hermitian(u: &[E], v: &[E]) -> E {
        u.iter()
            .zip(v)
            .fold([0, 0], |h, (&x, &y)| add(h, mul(conj(x), y)))
    }

    #[test]
    fn golay_generator_has_minimum_weight_six() {
        let mut weights = [0; 13];
        for word in golay() {
            weights[word.iter().filter(|&&x| x != 0).count()] += 1;
        }
        assert_eq!(
            (weights[0], weights[6], weights[9], weights[12]),
            (1, 264, 440, 24)
        );
        assert_eq!(weights.iter().sum::<i32>(), 729);
    }

    /// For each tower, rank, index, real determinant, parity, 3-elementarity and θL* = L.
    #[test]
    fn generator_matrices_give_e8_k12_and_leech_determinants() {
        let read = |t: Tower| {
            let b = tower_basis(&t);
            let i = invariants(&b, &vec![1; b.len()], t.real);
            (
                (i.rank, i.index, i.det, i.even, i.three_elementary),
                (i.theta_dual, i.theta_modular),
            )
        };
        assert_eq!(read(e8()), ((4, 9, 1, true, true), (false, false)));
        assert_eq!(read(k12()), ((6, 729, 729, true, true), (true, true)));
        assert_eq!(
            read(leech()),
            ((12, 3u64.pow(18), 1, true, true), (false, false))
        );
    }

    fn row(rays: &[Vec<E>], at: usize) -> Vec<(i32, u32)> {
        let mut row: Vec<(i32, u32)> = Vec::new();
        for v in rays {
            let n = norm(hermitian(&rays[at], v));
            match row.iter_mut().find(|(m, _)| *m == n) {
                Some((_, count)) => *count += 1,
                None => row.push((n, 1)),
            }
        }
        row.sort_unstable_by_key(|&(n, _)| std::cmp::Reverse(n));
        row
    }

    fn folded(tower: &Tower) -> Fold {
        fold(&shell(tower, tower.minimum), tower.minimum)
    }

    /// How many of `vectors` meet `u` at each real inner product −4..=4, for the real
    /// form (2/k)·Re⟨u,v⟩; Re(P + Qω) = P − Q/2.
    fn real_tally(u: &[E], vectors: &[(i32, Vec<E>)], k: i32) -> [u32; 9] {
        let mut counts = [0; 9];
        for (_, v) in vectors {
            let [p, q] = hermitian(u, v);
            assert_eq!((2 * p - q) % k, 0);
            counts[((2 * p - q) / k + 4) as usize] += 1;
        }
        counts
    }

    const K12_TALLY: [u32; 9] = [1, 0, 82, 160, 270, 160, 82, 0, 1];

    #[test]
    fn e8_folds_into_the_forty_witting_rays() {
        let fold = folded(&e8());
        assert_eq!((fold.norms, fold.rays.len()), (vec![(3, 240)], 40));
        assert!(fold.orbit_sizes.iter().all(|&s| s == 6));
        let witting = vec![(9, 1), (3, 27), (0, 12)];
        assert_eq!(spectrum(&fold.rays, 3), [(witting.clone(), 40)]);
        assert_eq!(row(&fold.rays, 39), witting);
    }

    #[test]
    fn k12_has_756_minimal_vectors_in_126_unit_orbits_of_six() {
        let vectors = shell(&k12(), 6);
        let fold = fold(&vectors, 6);
        assert_eq!(fold.norms, [(6, 756)]);
        assert_eq!(fold.rays.len(), 126);
        assert!(fold.orbit_sizes.iter().all(|&s| s == 6));
        let quarter = vec![(36, 1), (9, 80), (0, 45)];
        assert_eq!(spectrum(&fold.rays, 6), [(quarter.clone(), 126)]);
        assert_eq!(row(&fold.rays, 125), quarter);
        assert!(
            vectors
                .iter()
                .all(|(_, u)| real_tally(u, &vectors, 3) == K12_TALLY)
        );
    }

    #[test]
    fn leech_has_196560_minimal_vectors_in_32760_unit_orbits_of_six() {
        let fold = folded(&leech());
        assert_eq!(fold.norms, [(18, 196_560)]);
        assert_eq!(fold.rays.len(), 32_760);
        assert!(fold.orbit_sizes.iter().all(|&s| s == 6));
        let four = vec![(324, 1), (108, 891), (81, 2816), (27, 20_736), (0, 8316)];
        assert_eq!(row(&fold.rays, 0), four);
        assert_eq!(row(&fold.rays, 32_759), four);
    }

    #[test]
    fn leech_real_inner_products_are_the_kissing_distribution() {
        let vectors = shell(&leech(), 18);
        let kissing = [1, 0, 4600, 47_104, 93_150, 47_104, 4600, 0, 1];
        assert_eq!(real_tally(&vectors[0].1, &vectors, 9), kissing);
    }

    #[test]
    fn a_leech_third_turn_fixes_k12_counts_with_a_different_fold() {
        let turns = golay_turns(3);
        assert_eq!(turns.len(), 440);
        assert!(golay_turns(0).is_empty());
        let still = fixed_by(&shell(&leech(), 18), &turns[0]);
        let fold = fold(&still, 18);
        assert_eq!((fold.norms, fold.rays.len()), (vec![(18, 756)], 126));
        assert!(fold.orbit_sizes.iter().all(|&s| s == 6));
        let five = vec![(324, 1), (108, 27), (81, 26), (27, 54), (0, 18)];
        let quarter = vec![(324, 1), (81, 80), (0, 45)];
        assert_eq!(spectrum(&fold.rays, 18), [(five, 108), (quarter, 18)]);
        assert!(
            still
                .iter()
                .all(|(_, u)| real_tally(u, &still, 9) == K12_TALLY)
        );
    }

    /// Even, determinant 3⁶, 3L* ⊂ L, rank 12: K12's genus. Inside Leech it has no roots.
    /// Unlike the tower's K12, Leech's θ does not carry its dual onto it.
    #[test]
    fn the_fixed_sublattice_has_the_invariants_of_k12() {
        let turn = golay_turns(3)[0];
        let (whole, spanned, words) = fixed_invariants(
            &tower_basis(&leech()),
            &shell(&leech(), 18),
            &golay(),
            &turn,
        );
        let k12 = Invariants {
            rank: 6,
            index: 3u64.pow(9),
            det: 729,
            even: true,
            three_elementary: true,
            theta_dual: false,
            theta_modular: false,
        };
        assert_eq!(whole, k12);
        assert_eq!(spanned, k12);
        assert_eq!(words, 27);
    }
}

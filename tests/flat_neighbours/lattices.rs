/// A matrix's determinant and adjugate: `m · adjugate = det · 1`.
fn adjugate(m: Basis) -> (i128, Basis) {
    let minor = |i: usize, j: usize| {
        let [a, b, c, d] = [(i + 1) % 3, (i + 2) % 3, (j + 1) % 3, (j + 2) % 3];
        m[a][c] * m[b][d] - m[a][d] * m[b][c]
    };
    let size = (0..3).map(|j| m[0][j] * minor(0, j)).sum();
    (size, [0, 1, 2].map(|i| [0, 1, 2].map(|j| minor(j, i))))
}

/// A basis's inverse, whole because its determinant is 1 or −1.
fn undone(basis: Basis) -> Basis {
    let (size, adjugate) = adjugate(basis);
    assert_eq!(size.abs(), 1);
    adjugate.map(|row| row.map(|x| size * x))
}

/// The whole `c` with `c₀·rows₀ + c₁·rows₁ + c₂·rows₂ = y`, if any.
fn solve(rows: Basis, y: Poly) -> Option<Poly> {
    let (size, adjugate) = adjugate(rows);
    let c = [0, 1, 2].map(|j| (0..3).map(|i| y[i] * adjugate[i][j]).sum::<i128>());
    c.iter().all(|c| c % size == 0).then(|| c.map(|c| c / size))
}

/// Whole `c` with `Σ cⱼ·colsⱼ = y`, if any. Column operations bring the
/// columns to echelon lattice_form, row by row, and record each column as a whole
/// combination of the originals; `y` is then reduced against the pivots.
fn combine<const N: usize>(mut cols: [Poly; N], mut y: Poly) -> Option<[i128; N]> {
    let mut track: [[i128; N]; N] =
        std::array::from_fn(|i| std::array::from_fn(|j| (i == j).into()));
    let mut c = [0; N];
    let mut pivot = 0;
    for row in 0..3 {
        while let Some(k) = (pivot..N)
            .filter(|&k| cols[k][row] != 0)
            .min_by_key(|&k| cols[k][row].abs())
        {
            cols.swap(pivot, k);
            track.swap(pivot, k);
            let (column, record) = (cols[pivot], track[pivot]);
            let mut done = true;
            for j in pivot + 1..N {
                let q = cols[j][row] / column[row];
                for (x, p) in cols[j].iter_mut().zip(column) {
                    *x -= q * p;
                }
                for (x, p) in track[j].iter_mut().zip(record) {
                    *x -= q * p;
                }
                done &= cols[j][row] == 0;
            }
            if done {
                break;
            }
        }
        if pivot < N && cols[pivot][row] != 0 {
            if y[row] % cols[pivot][row] != 0 {
                return None;
            }
            let q = y[row] / cols[pivot][row];
            for (x, p) in y.iter_mut().zip(cols[pivot]) {
                *x -= q * p;
            }
            for (x, p) in c.iter_mut().zip(track[pivot]) {
                *x += q * p;
            }
            pivot += 1;
        } else if y[row] != 0 {
            return None;
        }
    }
    Some(c)
}

/// The product of two whole numbers `x + yα + zα²` of the ring with
/// `α³ = l₀ + l₁α + l₂α²`, the law `[l₀, l₁, l₂]`.
fn times_in(law: Poly, x: Poly, y: Poly) -> Poly {
    let mut wide = [0; 5];
    for (i, x) in x.into_iter().enumerate() {
        for (j, y) in y.into_iter().enumerate() {
            wide[i + j] += x * y;
        }
    }
    for k in [4, 3] {
        for (i, l) in law.into_iter().enumerate() {
            wide[k - 3 + i] += wide[k] * l;
        }
        wide[k] = 0;
    }
    [wide[0], wide[1], wide[2]]
}

/// Multiplication by `x`, row by row on `1`, `α` and `α²`.
fn by_in(law: Poly, x: Poly) -> Basis {
    [[1, 0, 0], [0, 1, 0], [0, 0, 1]].map(|power| times_in(law, x, power))
}

/// `A = r − (β+γ)p + βγq` with `β + γ = l₂ − α` and
/// `βγ = l₀/α = α² − l₂α − l₁`, through the basis's inverse.
fn hidden_in([_, l1, l2]: Poly, basis: Basis) -> Basis {
    let back = undone(basis);
    let e: Basis = [[-l1, -l2, 1], [-l2, 1, 0], [1, 0, 0]];
    [0, 1, 2].map(|j| [0, 1, 2].map(|k| (0..3).map(|i| e[i][k] * back[i][j]).sum()))
}

/// The form's coefficients a, 2b and c as whole numbers of the ring: a
/// number's two hidden readings multiply to its norm over it.
fn form_in(law: Poly, basis: Basis) -> [Poly; 3] {
    let [_, x, y] = hidden_in(law, basis);
    let over = |v: Poly| adjugate(by_in(law, v)).1[0];
    let [a, c, sum] = [x, y, [0, 1, 2].map(|i| x[i] + y[i])].map(over);
    [a, [0, 1, 2].map(|i| sum[i] - a[i] - c[i]), c]
}

const PLASTIC_LAW: Poly = [1, 0, -1];
fn lattice_gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.abs()
}

fn lattice_times(x: Poly, y: Poly) -> Poly {
    times_in(PLASTIC_LAW, x, y)
}

fn lattice_by(x: Poly) -> Basis {
    by_in(PLASTIC_LAW, x)
}

fn lattice_hidden(basis: Basis) -> Basis {
    hidden_in(PLASTIC_LAW, basis)
}

fn lattice_form(basis: Basis) -> [Poly; 3] {
    form_in(PLASTIC_LAW, basis)
}

// Proportional up to exchanging or reversing a turn: the one
// completion with ρ² > 1/2 is unique up to those.
fn alike([a, b, c]: [Poly; 3], [x, y, z]: [Poly; 3]) -> bool {
    let lean = [lattice_times(a, y), lattice_times(b, x)];
    lattice_times(a, z) == lattice_times(c, x)
        && (lean[0] == lean[1] || lean[0] == lean[1].map(|k| -k))
}

fn same_lattice_form(f: [Poly; 3], [x, y, z]: [Poly; 3]) -> bool {
    alike(f, [x, y, z]) || alike(f, [z, y, x])
}

const NORM_115: Basis = [[1, -5, 6], [0, 2, -3], [0, -5, 8]];
const NORM_1127: Basis = [[3, 8, -5], [4, 12, -7], [-1, -3, 2]];
const NORM_185: Basis = [[1, -4, -6], [0, 1, 1], [0, 1, 2]];
const NORM_167: Basis = [[0, 4, -7], [-1, -8, 16], [0, -1, 2]];
// The index-37 partners: first member g·ω₀, hidden coefficients
// (6ψ₁ + ψ₂)/g, (−ψ₁ + 6ψ₂)/g for 359 and (ψ₁ + 6ψ₂)/g, (−6ψ₁ + ψ₂)/g
// for 167, then a unit multiple and whole turns to shorten the rows.
const PARTNER_359: Basis = [[3, 2, 22], [0, 0, -1], [-1, -1, -9]];
const PARTNER_167: Basis = [[-14, -5, -11], [5, 2, 4], [3, 1, 2]];

// The rows of every plastic table entry, and for each the lines (a : b)
// modulo d that pass both necessary conditions of the finiteness proof:
// d = a² + b² with a, b coprime divides N(ψ₁² + ψ₂²) and N(aψ₁ + bψ₂).
// (a, −b) and (b, a) are one line, so a, b ≥ 1 lists each once.
fn lattice_lines(basis: Basis) -> (i128, Vec<[i128; 2]>) {
    let [_, x, y] = lattice_hidden(basis);
    let [xx, yy] = [lattice_times(x, x), lattice_times(y, y)];
    let bound = norm([0, 1, 2].map(|i| xx[i] + yy[i]), PLASTIC_LAW).abs();
    let mut kept = Vec::new();
    for d in (2..=bound).filter(|d| bound % d == 0) {
        for a in (1..).take_while(|a| a * a < d) {
            let b = (d - a * a).isqrt();
            if b * b + a * a == d && lattice_gcd(a, b) == 1 {
                let u = [0, 1, 2].map(|i| a * x[i] + b * y[i]);
                if norm(u, PLASTIC_LAW) % d == 0 {
                    kept.push([a, b]);
                }
            }
        }
    }
    (bound, kept)
}

fn lattice_pair(basis: Basis) -> [Poly; 2] {
    let [_, x, y] = lattice_hidden(basis);
    [x, y]
}

// Ring index of the ideal, then that index times the plane's
// index in its saturation inside the ideal.
fn lattice_indices([x, y]: [Poly; 2], [a, b]: [i128; 2]) -> (i128, i128) {
    let u = [0, 1, 2].map(|i| a * x[i] + b * y[i]);
    let v = [0, 1, 2].map(|i| -b * x[i] + a * y[i]);
    let generators = [lattice_by(u), lattice_by(v)];
    let cols = generators.as_flattened();
    let (mut r, mut s) = (0, 0);
    for (i, &w) in cols.iter().enumerate() {
        s = lattice_gcd(s, det([u, v, w]));
        for (j, &z) in cols[..i].iter().enumerate() {
            for &t in &cols[..j] {
                r = lattice_gcd(r, det([t, z, w]));
            }
        }
    }
    (r, s)
}

const NORM_25: Basis = [[-3, -1, 1], [1, 1, 0], [1, 0, 0]];

fn assert_index_five_lines() {
    // Both index-five candidates survive divisibility but neither can
    // be completed. No index-25 candidate survives even divisibility.
    assert_eq!(norm(NORM_25[0], PLASTIC_LAW), -25);
    let [_, x, y] = lattice_hidden(NORM_25);
    assert_eq!([x, y], [[2, 1, 0], [1, 0, 1]]);
    let [a, twice_b, c] = lattice_form(NORM_25);
    let ac = lattice_times(a, c);
    let four_bb = lattice_times(twice_b, twice_b);
    assert_eq!([0, 1, 2].map(|i| a[i] + c[i]), [5, 0, 0]);
    assert_eq!([0, 1, 2].map(|i| 4 * ac[i] - four_bb[i]), [17, -1, 11]);
    let (bound, kept) = lattice_lines(NORM_25);
    assert_eq!(bound, 25);
    assert_eq!(kept, [[1, 2], [2, 1]]);
    for line in kept {
        assert_eq!(lattice_indices(lattice_pair(NORM_25), line), (5, 25));
    }
}

// The source plane modulo ZU + ZV is cyclic of order d, generated by
// u = ψ₁. If u has order e modulo J, the plane's saturation inside J has
// index d/e over ZU + ZV. For each prime p of d/e, (d/p)u is a whole
// combination of the six generators of J, lies outside ZU + ZV, and p
// times it is du = aU − bV.
fn missing_layers([x, y]: [Poly; 2], [a, b]: [i128; 2]) -> (i128, Vec<(i128, i128)>) {
    let d = a * a + b * b;
    let u = [0, 1, 2].map(|i| a * x[i] + b * y[i]);
    let v = [0, 1, 2].map(|i| -b * x[i] + a * y[i]);
    let [by_u, by_v] = [lattice_by(u), lattice_by(v)];
    let cols: [Poly; 6] = std::array::from_fn(|j| if j < 3 { by_u[j] } else { by_v[j - 3] });
    let source = [lattice_by(x), lattice_by(y)];
    let mut order = 1;
    let mut layers = Vec::new();
    for p in (2..=d).filter(|&p| d % p == 0 && (2..p).all(|q| p % q != 0)) {
        // Test p^j via p^(h−j) x in J + p^h I. The last six
        // generators must come from I, not the whole ring.
        let mut power = p;
        while d % (power * p) == 0 {
            power *= p;
        }
        let local: [Poly; 12] = std::array::from_fn(|i| {
            if i < 6 {
                cols[i]
            } else {
                source.as_flattened()[i - 6].map(|c| power * c)
            }
        });
        let mut factor = 1;
        let mut layer = 1;
        while layer <= power {
            if combine(local, x.map(|c| (power / layer) * c)).is_some() {
                assert!(layer == 1 || layer == p * factor);
                factor = layer;
            } else {
                assert_ne!(layer, 1);
            }
            layer *= p;
        }
        order *= factor;
        layers.push((p, factor));
        let point = x.map(|c| d / p * c);
        let Some(c) = combine(cols, point) else {
            assert_eq!(factor, 1);
            continue;
        };
        assert_ne!(factor, 1);
        let sum = [0, 1, 2].map(|i| (0..6).map(|j| c[j] * cols[j][i]).sum::<i128>());
        assert_eq!(sum, point);
        assert!(combine([u, v], point).is_none());
        assert_eq!(point.map(|c| p * c), [0, 1, 2].map(|i| a * u[i] - b * v[i]));
    }
    (order, layers)
}

fn assert_missing_lattice_points() {
    // Index 5 rejected twice, index 37 attained twice, and a proper
    // intermediate order: e = 5 at d = 25, so 5u is the missing point.
    // Mixed 65: (α−3) generates a proper source ideal of norm 35.
    let mixed = [[-3, 1, 0], [0, -3, 1]];
    assert_eq!(norm(mixed[0], PLASTIC_LAW).abs(), 35);
    assert_eq!(lattice_indices(mixed, [1, 8]), (175, 2275));
    for (source, line, factors) in [
        (lattice_pair(NORM_25), [1, 2], &[(5, 5)][..]),
        (lattice_pair(NORM_25), [2, 1], &[(5, 5)]),
        (lattice_pair(NORM_359), [6, 1], &[(37, 1)]),
        (lattice_pair(NORM_167), [1, 6], &[(37, 1)]),
        ([[-2, -2, -1], [-2, -1, 1]], [3, 4], &[(5, 5)]),
        (mixed, [1, 8], &[(5, 1), (13, 13)]),
    ] {
        let (r, s) = lattice_indices(source, line);
        let (found, layers) = missing_layers(source, line);
        assert_eq!(layers, factors);
        assert_eq!(found * r, s);
    }
    // The documented witness on the line (1 : 2): ψ₁ = 2 + α itself.
    let [x, y] = lattice_pair(NORM_25);
    let u = [0, 1, 2].map(|i| x[i] + 2 * y[i]);
    let v = [0, 1, 2].map(|i| -2 * x[i] + y[i]);
    assert_eq!((u, v), ([4, 1, 2], [-3, -2, 1]));
    let [s, t] = [lattice_times([0, -4, -3], u), lattice_times([-4, -5, 0], v)];
    assert_eq!([0, 1, 2].map(|i| s[i] + t[i]), x);
    // The intermediate pair is primitive: its 2 × 2 minors have gcd 1.
    let [x, y] = [[-2, -2, -1], [-2, -1, 1]];
    let minors = [(0, 1), (0, 2), (1, 2)].map(|(i, j)| x[i] * y[j] - x[j] * y[i]);
    assert_eq!(
        (minors, minors.into_iter().fold(0, lattice_gcd)),
        ([-2, -4, -3], 1)
    );
}

fn assert_lattice_table() {
    // 23 and 37 keep one line of index 5, which 115 and 185 attain; 359 and
    // 167 keep one line of index 37, which only the partners attain; 173
    // keeps none, so every row with its limit is one lattice with it.
    let table: [(Basis, i128, i128, &[[i128; 2]]); 8] = [
        (NORM_359, 359, 37, &[[6, 1]]),
        (NORM_37, 37, 5, &[[2, 1]]),
        (NORM_185, 185, 25, &[[2, 1], [3, 4]]),
        (ROUNDER, 23, 5, &[[2, 1]]),
        (NORM_115, 115, 25, &[[2, 1], [3, 4]]),
        (NORM_1127, 1127, 245, &[[1, 2]]),
        (NORM_167, 167, 37, &[[1, 6]]),
        ([[1, -6, -4], [0, 2, 1], [0, 1, 1]], 173, 49, &[]),
    ];
    for (basis, size, bound, kept) in table {
        assert_eq!(norm(basis[0], PLASTIC_LAW).abs(), size);
        assert_eq!(lattice_lines(basis), (bound, kept.to_vec()), "{size}");
    }
    for (from, to, turn, lattice) in [
        (ROUNDER, NORM_115, [[2, 1], [1, -2]], false),
        (ROUNDER, NORM_1127, [[0, 7], [7, 0]], true),
        (NORM_37, NORM_185, [[-2, -1], [-1, 2]], false),
        (NORM_359, PARTNER_359, [[6, 1], [-1, 6]], false),
        (NORM_167, PARTNER_167, [[1, 6], [-6, 1]], false),
    ] {
        let g = solve(lattice_by(from[0]), to[0]).unwrap();
        let size = norm(g, PLASTIC_LAW).abs();
        let [source, target] = [from, to].map(lattice_hidden);
        let m = [1, 2].map(|j| {
            let [zero, m, n] = solve(source, lattice_times(g, target[j])).unwrap();
            assert_eq!(zero, 0);
            [m, n]
        });
        assert_eq!(m, turn);
        for (i, j) in [(0, 0), (0, 1), (1, 1)] {
            let dot = m[0][i] * m[0][j] + m[1][i] * m[1][j];
            assert_eq!(dot, if i == j { size } else { 0 });
        }
        assert_eq!(
            same_lattice_form(lattice_form(from), lattice_form(to)),
            lattice
        );
        // The partner's primitive first row is the line the proof keeps,
        // or the row's own lattice when d is 1.
        let content = lattice_gcd(m[0][0], m[0][1]);
        let [a, b] = m[0].map(|c| c / content);
        // (a, −b) is the line (b, a).
        let line = if a * b < 0 {
            [b.abs(), a.abs()]
        } else {
            [a.abs(), b.abs()]
        };
        assert!(
            a * a + b * b == 1 || lattice_lines(from).1.contains(&line),
            "{a} {b}"
        );
    }
}

fn assert_lattice_partners() {
    // Each partner's g is ψ₁² + ψ₂² up to a unit: the quotient is whole with
    // norm ±1. `hidden` inverts each partner's basis, so its determinant is
    // ±1 and its first member has no whole factor over 1.
    for (row, partner) in [(NORM_359, PARTNER_359), (NORM_167, PARTNER_167)] {
        let [_, x, y] = lattice_hidden(row);
        let [xx, yy] = [lattice_times(x, x), lattice_times(y, y)];
        let g = solve(lattice_by(row[0]), partner[0]).unwrap();
        let unit = solve(lattice_by(g), [0, 1, 2].map(|i| xx[i] + yy[i])).unwrap();
        assert_eq!(norm(unit, PLASTIC_LAW).abs(), 1);
        assert_eq!(
            norm(partner[0], PLASTIC_LAW).abs(),
            37 * norm(row[0], PLASTIC_LAW).abs()
        );
    }
    assert!(!same_lattice_form(
        lattice_form(NORM_115),
        lattice_form(NORM_1127)
    ));
    // 1,127's lattice is 7/g = 2 − α² times the rounder pair's.
    let [g, seven_over_g] = [[3, 1, 2], [2, 0, -1]];
    assert_eq!(lattice_times(g, seven_over_g), [7, 0, 0]);
    // The same g on 185's first member: a first member of norm −185·49
    // whose lattice is (7/g)L₁₈₅, since no mψ₁ + nψ₂ off 7L₁₈₅ lies in gℤ[α].
    let composed = lattice_times(g, NORM_185[0]);
    assert_eq!(composed, [1, -23, -18]);
    assert_eq!(norm(composed, PLASTIC_LAW), -185 * 49);
    let [_, x, y] = lattice_hidden(NORM_185);
    for (m, n) in (0..7).flat_map(|m| (0..7).map(move |n| (m, n))).skip(1) {
        let inside = lattice_times(seven_over_g, [0, 1, 2].map(|i| m * x[i] + n * y[i]));
        assert!(inside.iter().any(|c| c % 7 != 0), "{m}, {n}");
    }
}

/// “Which rows are one lattice” in docs/research/phase/flat/turns.md.
/// Each first member of the search table that shares a limit is a whole
/// multiple `g` of a smaller one. `g` carries the hidden coefficients
/// `ψ₁, ψ₂` of the larger row into the smaller row's plane lattice by a
/// whole matrix `M` with `MᵀM = |N(g)|·1`, which keeps the roundness.
/// Only when `M` is a whole multiple of a matrix of determinant ±1 are the
/// two rows one lattice; the forms decide that, not `M`. For each row of
/// the table it lists the lines modulo `d` that the finiteness proof keeps,
/// and checks that each partner's `M` lies on one of them. Rows 359 and 167
/// keep a line of index 37 that no table row attains; their partners are
/// built from `g = ψ₁² + ψ₂²` and checked the same way.
#[test]
fn rows_with_one_limit_are_one_lattice_or_turned() {
    assert_eq!(lattice_indices(lattice_pair(NORM_359), [6, 1]), (37, 37));
    assert_eq!(lattice_indices(lattice_pair(NORM_167), [1, 6]), (37, 37));
    assert_index_five_lines();
    assert_missing_lattice_points();
    assert_lattice_table();
    assert_lattice_partners();
}

/// “The best pairs found in each ring” in docs/research/phase/flat/turns.md:
/// the heptagon's table under the ring's cycle `σ`, applied to every member
/// of a row's basis. Every basis of that ring has `F⁴ = 4ρ²/49`, with
/// `ρ² = (s − |τ|)/(s + |τ|)` for the form's trace `τ` and
/// `s² = τ² − 4δ = (a − c)² + (2b)²`. So `F` falls as `τ²/s²` rises, and two
/// pairs keep one limit exactly when that number of the field is one
/// number for both, decided by cross-multiplying in whole numbers.
#[test]
fn the_heptagons_cycle_moves_every_tabled_limit() {
    // α = 1/t for t = 2cos(2π/7): α³ = 1 + α − 2α².
    const LAW: Poly = [1, 1, -2];
    let alpha = root(801_937_735_804, D, LAW);
    let times = |x: Poly, y: Poly| times_in(LAW, x, y);
    // σα = 1/σt = −1 − 1/α. It is a root of α's law, so σ is a ring map.
    let image = [0, -2, -1];
    let square = times(image, image);
    let power = |k: usize| [0, 1, 2].map(|i| i128::from(i == k));
    let law = [0, 1, 2].map(|i| LAW[0] * power(0)[i] + LAW[1] * image[i] + LAW[2] * square[i]);
    assert_eq!(times(square, image), law);
    let sigma = |[x, y, z]: Poly| [0, 1, 2].map(|i| x * power(0)[i] + y * image[i] + z * square[i]);
    assert_eq!(sigma(sigma(sigma(power(1)))), power(1));
    // τ² and s² as whole numbers of the ring.
    let parts = |basis: Basis| {
        let [a, b, c] = form_in(LAW, basis);
        let [sum, gap] = [1, -1].map(|sign| [0, 1, 2].map(|i| a[i] + sign * c[i]));
        let [gap, b] = [times(gap, gap), times(b, b)];
        [times(sum, sum), [0, 1, 2].map(|i| gap[i] + b[i])]
    };
    let limit = |basis: Basis| {
        let [trace, spread] = parts(basis).map(|part| eval(part, alpha).sqrt());
        let rho = (spread - trace) * (spread + trace).inv();
        (frac(4, 49) * rho).sqrt().sqrt().millionths()
    };
    let same = |x: Basis, y: Basis| {
        let [[p, q], [r, s]] = [x, y].map(parts);
        times(p, s) == times(r, q)
    };
    // Each row, its norm and limit, and what σ and σ² of its basis keep.
    for (basis, size, kept, images) in [
        (
            [[4, 3, 2], [0, 0, 1], [-1, -1, -1]],
            167,
            534_291,
            [121_769, 507_686],
        ),
        (
            [[5, -6, 5], [2, -2, 1], [3, -3, 2]],
            1_469,
            533_392,
            [239_069, 437_418],
        ),
        (
            [[1, -5, 7], [0, -1, 2], [0, -4, 7]],
            421,
            533_357,
            [418_444, 260_628],
        ),
        (
            [[0, 1, -3], [-1, 0, 1], [2, 0, -1]],
            29,
            533_262,
            [124_889, 504_896],
        ),
    ] {
        assert_eq!(norm(basis[0], LAW).abs(), size);
        assert_eq!(limit(basis), kept);
        let once = basis.map(sigma);
        let twice = once.map(sigma);
        assert!(!same(basis, once) && !same(basis, twice), "{size}");
        assert_eq!([once, twice].map(limit), images, "{size}");
    }
}

/// “Two tones” in docs/research/phase/two-tones.md, at plastic's turns by
/// powers, `s` and `s²`. Through 10⁶, let `t` be the distance of `qs` and
/// `qs²` to the nearest whole numbers. Every delay `q` keeps
/// `t²(q + 1) ≥ F²` with `F² = 1/(D'Λ')`. Every `Q` has a delay of at most
/// `Q` with `t² ≤ 4/(πQ)`. The closest returns, each closer than every
/// shorter delay's, are listed.
#[test]
fn two_tones_at_plastics_turns_never_return_under_the_floor() {
    let s = root(754877666246, D, [1, 0, -1]);
    // D' = 3s² + 2s, and Λ' is the greater eigenvalue of
    // s²u² + (1 − s)uv + v²: half the trace plus the root of a quarter of
    // its square less the determinant.
    let across = eval([0, 2, 3], s);
    let mixed = frac(1, 2) * (n(1) - s);
    let half = frac(1, 2) * (s.sq() + n(1));
    let spread = half.sq() - (s.sq() - mixed.sq());
    let radius = I((spread.0 * D).isqrt(), (spread.1 * D).isqrt() + 1);
    let floor = (across * (half + radius)).inv();
    // F = .5485 to nearest, as on the flat page.
    assert!(floor.above(frac(54845, 100000).sq()) && frac(54855, 100000).sq().above(floor));
    let mut best = n(1);
    let mut records = Vec::new();
    for q in 1..=1_000_000 {
        let [u, v] = [n(q) * s, n(q) * s.sq()];
        let near = (u - n(u.nearest())).sq() + (v - n(v.nearest())).sq();
        assert!((n(q + 1) * near).above(floor), "delay {q}");
        if best.above(near) {
            best = near;
            records.push(q);
        } else {
            assert!(near.above(best), "unresolved comparison at {q}");
        }
        // π is under 3.1416.
        assert!(n(4).above(best * frac(31416, 10000) * n(q)), "{q}");
    }
    assert_eq!(
        records,
        [
            1, 3, 4, 5, 9, 12, 16, 37, 49, 65, 114, 151, 200, 465, 616, 1432, 1897, 2513, 4410,
            5842, 7739, 17991, 23833, 31572, 55405, 73396, 97229, 226030, 299426, 396655, 696081,
            922111
        ]
    );
}

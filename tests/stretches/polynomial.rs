pub(super) type Poly = Vec<i128>;

pub(super) fn multiply(a: &[i128], b: &[i128]) -> Poly {
    let mut c = vec![0; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            c[i + j] += x * y;
        }
    }
    c
}

/// Exact quotient by a monic divisor, or `None` when a remainder is left.
pub(super) fn divide(a: &[i128], b: &[i128]) -> Option<Poly> {
    let mut r = a.to_vec();
    let d = b.len() - 1;
    if a.len() <= d {
        return None;
    }
    let mut q = vec![0; a.len() - d];
    for i in (d..r.len()).rev() {
        let c = r[i];
        q[i - d] = c;
        for (j, &y) in b.iter().enumerate() {
            r[i - d + j] -= c * y;
        }
    }
    r[..d].iter().all(|&x| x == 0).then_some(q)
}

/// Remainder modulo a monic polynomial of degree D.
pub(super) fn reduce<const D: usize>(a: &[i128], g: &[i128]) -> [i128; D] {
    let mut r = a.to_vec();
    for i in (D..r.len()).rev() {
        let c = r[i];
        for (j, &y) in g.iter().enumerate() {
            r[i - D + j] -= c * y;
        }
    }
    std::array::from_fn(|j| r.get(j).copied().unwrap_or(0))
}

/// x^d·g(x + 1/x + 2) = Σ g_k (x + 1)^{2k} x^{d−k} for g of degree d.
pub(super) fn unfolded(g: &[i128]) -> Poly {
    let d = g.len() - 1;
    let mut s = vec![0; 2 * d + 1];
    for (k, &c) in g.iter().enumerate() {
        let mut term = vec![1];
        for _ in 0..2 * k {
            term = multiply(&term, &[1, 1]);
        }
        for (i, &v) in term.iter().enumerate() {
            s[i + d - k] += c * v;
        }
    }
    s
}

/// p = x³ − t·x² + s·x − 1 and its monic reversal x³ − s·x² + t·x − 1.
pub(super) fn cubic(t: i128, s: i128) -> ([i128; 4], [i128; 4]) {
    ([-1, s, -t, 1], [-1, t, -s, 1])
}

/// The cubic g whose roots are λ + 1/λ + 2 over the roots λ of p, recovered
/// from x³·g(x + 1/x + 2) = p·p̃ by matching the four lowest coefficients.
pub(super) fn radius_law(t: i128, s: i128) -> Poly {
    let (p, reversed) = cubic(t, s);
    let law = multiply(&p, &reversed);
    let g2 = law[1] - 6;
    let g1 = law[2] - 15 - 4 * g2;
    let g0 = law[3] - 20 - 6 * g2 - 2 * g1;
    let g = vec![g0, g1, g2, 1];
    assert_eq!(unfolded(&g), law, "{t} {s}");
    g
}

/// The pairs (t, s) with s < t ≤ t_max whose cubic has three real roots:
/// positive discriminant, alternating signs, so all three roots positive.
pub(super) fn candidates(t_max: i128) -> Vec<(i128, i128)> {
    let mut out = Vec::new();
    for t in 1..=t_max {
        for s in 1..t {
            let discriminant = morph::cubic::discriminant([-1, s, -t]).unwrap();
            if discriminant > 0 {
                out.push((t, s));
            }
        }
    }
    out
}

/// Real roots strictly above num/2^m, counted exactly by Descartes' rule; the
/// polynomial must have only real roots.
pub(super) fn above(poly: &[i128], num: i128, m: u32) -> usize {
    let n = poly.len() - 1;
    let mut shifted = vec![0_i128; n + 1];
    for (i, &c) in poly.iter().enumerate() {
        let mut binomial = 1_i128;
        for (j, slot) in shifted.iter_mut().enumerate().take(i + 1) {
            let power = num.checked_pow((i - j) as u32).unwrap();
            let scale = 1_i128.checked_shl(m * (n - i) as u32).unwrap();
            let term = c
                .checked_mul(binomial)
                .and_then(|v| v.checked_mul(power))
                .and_then(|v| v.checked_mul(scale))
                .unwrap();
            *slot = slot.checked_add(term).unwrap();
            binomial = binomial * (i - j) as i128 / (j as i128 + 1);
        }
    }
    let signs: Vec<bool> = shifted
        .iter()
        .filter(|&&c| c != 0)
        .map(|&c| c > 0)
        .collect();
    signs.windows(2).filter(|w| w[0] != w[1]).count()
}

/// The least integer with no root of the real-rooted `h` above it.
pub(super) fn root_ceiling(h: &[i128]) -> i128 {
    (1..).find(|&n| above(h, n, 0) == 0).unwrap()
}

/// Whether the top root of the real-rooted `chi` is the top root of `g`, which
/// divides it. Bisection keeps g's top root bracketed by dyadic rationals until
/// the rest of `chi` falls below the bracket or rises above it.
pub(super) fn top_root_is(chi: &[i128], g: &[i128]) -> bool {
    let mut rest = divide(chi, g).unwrap();
    while let Some(q) = divide(&rest, g) {
        rest = q;
    }
    if rest.len() == 1 {
        return true;
    }
    let (mut lo, mut hi, mut m) = (0_i128, 1_i128, 0_u32);
    while above(g, hi, 0) > 0 {
        hi *= 2;
    }
    while m < 26 {
        if above(&rest, hi, m) > 0 {
            return false;
        }
        if above(g, lo, m) == 1 && above(&rest, lo, m) == 0 {
            return true;
        }
        (lo, hi, m) = (2 * lo, 2 * hi, m + 1);
        let mid = (lo + hi) / 2;
        if above(g, mid, m) > 0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    panic!("top root not separated");
}

/// Faddeev–LeVerrier: det(yI − M), lowest power first.
pub(super) fn characteristic(matrix: &[Vec<i128>]) -> Poly {
    let n = matrix.len();
    let mut law = vec![0_i128; n + 1];
    law[n] = 1;
    let mut product = vec![vec![0_i128; n]; n];
    for k in 1..=n {
        let mut m = product;
        for (i, row) in m.iter_mut().enumerate() {
            row[i] += law[n - k + 1];
        }
        product = (0..n)
            .map(|i| {
                (0..n)
                    .map(|j| (0..n).map(|l| matrix[i][l] * m[l][j]).sum())
                    .collect()
            })
            .collect();
        law[n - k] = -(0..n).map(|i| product[i][i]).sum::<i128>() / k as i128;
    }
    law
}

pub(super) fn evaluate(poly: &[i128], y: i128) -> i128 {
    poly.iter().rev().fold(0, |total, &c| total * y + c)
}

/// Whether a monic polynomial has only real, distinct roots. Over its roots
/// the form Σ (x₀ + x₁λ + … + x_{n−1}λ^{n−1})² has the integer matrix of power
/// sums s_{i+j}; it is positive definite exactly then, since a conjugate pair
/// contributes twice the real part of a square, which takes negative values.
pub(super) fn real_rooted(p: &[i128]) -> bool {
    let n = p.len() - 1;
    let mut sums = vec![n as i128];
    for k in 1..2 * n - 1 {
        // Newton: s_k + c_{n−1}·s_{k−1} + … + c_{n−k+1}·s_1 + k·c_{n−k} = 0,
        // with coefficients below c_0 read as zero.
        let mut s = if k <= n { -(k as i128) * p[n - k] } else { 0 };
        for i in 1..k.min(n + 1) {
            s -= p[n - i] * sums[k - i];
        }
        sums.push(s);
    }
    (1..=n).all(|m| {
        let minor: Vec<Vec<i128>> = (0..m)
            .map(|i| (0..m).map(|j| sums[i + j]).collect())
            .collect();
        let sign = if m.is_multiple_of(2) { 1 } else { -1 };
        sign * characteristic(&minor)[0] > 0
    })
}

/// Whether a monic quartic with positive real roots has no monic integer
/// factor of degree one or two.
pub(super) fn irreducible(h: &[i128]) -> bool {
    let trace = -h[3];
    let linear = (1..=trace).any(|e| evaluate(h, e) == 0);
    // (y² - sy + t)(y² - s'y + t') with s + s' the trace and tt' = h(0).
    let quadratic = (1..=h[0]).filter(|t| h[0] % t == 0).any(|t| {
        let other = h[0] / t;
        (1..trace)
            .any(|s| s * (trace - s) + t + other == h[2] && s * other + (trace - s) * t == -h[1])
    });
    !linear && !quadratic
}

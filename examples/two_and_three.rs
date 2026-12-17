//! Where 2 and 3 meet plastic's law, sorted into proved structure and
//! coincidence. Each test replays one row of
//! `docs/math/plastic/two-and-three.md` on plastic's cubic and on the dial
//! cubics of discriminant −31 and −59, the neighbors that decide whether an
//! appearance belongs to plastic, to every cubic of its kind, or to neither.
//!
//! `cargo run --locked --offline --example two_and_three` prints the
//! neighbor table; `cargo test --locked --offline --example two_and_three`
//! replays every row.

/// The dial law x³ − qx − 1, low degree first; charge 1 is plastic.
const fn dial(q: i64) -> [i64; 4] {
    [-1, -q, 0, 1]
}

fn dial_discriminant(q: i64) -> i64 {
    let [c, b, a, _] = dial(q);
    i64::try_from(morph::cubic::discriminant([c, b, a]).unwrap()).unwrap()
}

/// Plastic and the dial charges of discriminant −31 and −59.
const CHARGES: [i64; 3] = [1, -1, -2];

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// Prime factors of `n > 0` with multiplicity, ascending.
fn prime_factors(mut n: i64) -> Vec<i64> {
    let mut factors = Vec::new();
    let mut p = 2;
    while p * p <= n {
        while n % p == 0 {
            factors.push(p);
            n /= p;
        }
        p += 1;
    }
    if n > 1 {
        factors.push(n);
    }
    factors
}

fn pow_mod(base: i64, mut exp: i64, m: i64) -> i64 {
    let (mut acc, mut base) = (1 % m, base.rem_euclid(m));
    while exp > 0 {
        if exp & 1 == 1 {
            acc = acc * base % m;
        }
        base = base * base % m;
        exp >>= 1;
    }
    acc
}

/// How the prime `p` decomposes in the quadratic field or order of
/// discriminant `d`: 1 split, −1 inert, 0 ramified.
fn decomposition(d: i64, p: i64) -> i64 {
    if d % p == 0 {
        0
    } else if p == 2 {
        if d.rem_euclid(8) == 1 { 1 } else { -1 }
    } else if pow_mod(d, (p - 1) / 2, p) == 1 {
        1
    } else {
        -1
    }
}

/// Reduced primitive positive forms `[a, b, c]` of discriminant `d < 0`:
/// one per class of the order of discriminant `d`.
fn reduced_forms(d: i64) -> Vec<[i64; 3]> {
    let mut forms = Vec::new();
    let mut a = 1;
    while 3 * a * a <= -d {
        for b in 1 - a..=a {
            if (b * b - d) % (4 * a) != 0 {
                continue;
            }
            let c = (b * b - d) / (4 * a);
            if c < a || (b < 0 && a == c) || gcd(gcd(a, b), c) != 1 {
                continue;
            }
            forms.push([a, b, c]);
        }
        a += 1;
    }
    forms
}

fn class_number(d: i64) -> usize {
    reduced_forms(d).len()
}

fn roots_mod(law: &[i64], p: i64) -> usize {
    let at = |x: i64| {
        law.iter()
            .rev()
            .fold(0, |acc, &c| (acc * x + c).rem_euclid(p))
    };
    (0..p).filter(|&x| at(x) == 0).count()
}

/// `law(x + 1)`, low degree first.
fn shifted(law: &[i64]) -> Vec<i64> {
    let mut out = vec![0; law.len()];
    for (k, &c) in law.iter().enumerate() {
        let mut binomial = 1;
        for (j, slot) in out.iter_mut().enumerate().take(k + 1) {
            *slot += c * binomial;
            binomial = binomial * (k - j) as i64 / (j + 1) as i64;
        }
    }
    out
}

/// Whether `law(x + 1) ≡ law(x)` modulo 3: Frobenius at 3 shifts the roots
/// by one.
fn shift_invariant_mod_three(law: &[i64]) -> bool {
    shifted(law).iter().zip(law).all(|(a, b)| (a - b) % 3 == 0)
}

/// Weber's 𝔣(√−n) = q^(−1/48) ∏ (1 + q^(k − 1/2)) with q = e^(−2π√n).
fn weber_f(n: f64) -> f64 {
    let t = core::f64::consts::PI * n.sqrt();
    (t / 24.0).exp()
        * (1..6)
            .map(|k| 1.0 + (-t * f64::from(2 * k - 1)).exp())
            .product::<f64>()
}

fn main() {
    println!(
        "charge  disc  h  2 in K  3 in K  first broken norm  eta pair  Weber numerical match  mod 2    mod 3"
    );
    for q in CHARGES {
        let d = dial_discriminant(q);
        let law = dial(q);
        let fate = |p| match decomposition(d, p) {
            1 => "splits",
            0 => "ramif.",
            _ => "inert",
        };
        let norm: Vec<String> = prime_factors((1 - d) / 4)
            .iter()
            .map(i64::to_string)
            .collect();
        let common = gcd(1 - d, 24);
        let eta = match 24 / common {
            1 => format!("q^{}", (1 - d) / common),
            denominator => format!("q^({}/{denominator})", (1 - d) / common),
        };
        let weber = weber_f(-d as f64) / core::f64::consts::SQRT_2;
        let at = |x: f64| law.iter().rev().fold(0.0, |acc, &c| acc * x + c as f64);
        let reads = at(weber).abs() < 1e-12 || at(1.0 / weber).abs() < 1e-12;
        let mod2 = if roots_mod(&law, 2) == 0 {
            "Hamming"
        } else {
            "root"
        };
        let mod3 = match (shift_invariant_mod_three(&law), roots_mod(&law, 3)) {
            (true, _) => "shift",
            (false, 0) => "inert",
            _ => "root",
        };
        println!(
            "{q:>6}  {d:>4}  {}  {:<6}  {:<6}  {:<17}  {eta:<8}  {:<5}  {mod2:<7}  {mod3}",
            class_number(d),
            fate(2),
            fate(3),
            norm.join("·"),
            if reads { "yes" } else { "no" },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_prime(n: i64) -> bool {
        n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
    }

    fn squarefree(n: i64) -> bool {
        let n = n.abs();
        (2..).take_while(|d| d * d <= n).all(|d| n % (d * d) != 0)
    }

    /// Whether `d < 0` is the discriminant of an imaginary quadratic field.
    fn fundamental(d: i64) -> bool {
        if d.rem_euclid(4) == 1 {
            squarefree(d)
        } else if d % 4 == 0 {
            matches!((d / 4).rem_euclid(4), 2 | 3) && squarefree(d / 4)
        } else {
            false
        }
    }

    fn cubic_step(a: i64, b: i64, m: i64, [x, y, z]: [i64; 3]) -> [i64; 3] {
        [y, z, (x - b * y - a * z).rem_euclid(m)]
    }

    /// First return under the law x³ + ax² + bx − 1, modulo `m`.
    fn period(a: i64, b: i64, m: i64, start: [i64; 3]) -> usize {
        let step = |state| cubic_step(a, b, m, state);
        let mut state = step(start);
        let mut ticks = 1;
        while state != start {
            state = step(state);
            ticks += 1;
        }
        ticks
    }

    fn mul(a: &[i64], b: &[i64]) -> Vec<i64> {
        let mut out = vec![0; a.len() + b.len() - 1];
        for (i, &x) in a.iter().enumerate() {
            for (j, &y) in b.iter().enumerate() {
                out[i + j] += x * y;
            }
        }
        out
    }

    /// The short-arm law P_{p−1,q−1} of `docs/math/ladder/star.md`, whose
    /// largest root is the ceiling of the three-armed stars with fixed arms
    /// of triangle orders `p` and `q`: [p][q] − [p−1][q] − [q−1][p] with
    /// [n] = 1 + x + … + xⁿ⁻¹, which is (x − 1)⁻² times that page's
    /// x^(a+b+2) − 2x^(a+b+1) + x^a + x^b − 1.
    fn ceiling(p: usize, q: usize) -> Vec<i64> {
        let ones = |n: usize| vec![1; n];
        let terms = [
            mul(&ones(p), &ones(q)),
            mul(&ones(p - 1), &ones(q)),
            mul(&ones(q - 1), &ones(p)),
        ];
        let mut law: Vec<i64> = (0..terms[0].len())
            .map(|i| {
                let at = |t: &Vec<i64>| t.get(i).copied().unwrap_or(0);
                at(&terms[0]) - at(&terms[1]) - at(&terms[2])
            })
            .collect();
        while law.last() == Some(&0) {
            law.pop();
        }
        law
    }

    fn eval(law: &[i64], x: i64) -> i64 {
        law.iter().rev().fold(0, |acc, &c| acc * x + c)
    }

    fn real_root(law: &[i64], mut lo: f64, mut hi: f64) -> f64 {
        let at = |x: f64| law.iter().rev().fold(0.0, |acc, &c| acc * x + c as f64);
        for _ in 0..200 {
            let mid = (lo + hi) / 2.0;
            if (at(lo) < 0.0) == (at(mid) < 0.0) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    }

    /// Representation counts of `n < len` by the positive form `[a, b, c]`.
    fn theta([a, b, c]: [i64; 3], len: usize) -> Vec<i64> {
        let top = len as i64 - 1;
        let reach = (4 * a.max(c) * top / (4 * a * c - b * b)).isqrt() + 1;
        let mut counts = vec![0; len];
        for x in -reach..=reach {
            for y in -reach..=reach {
                let value = a * x * x + b * x * y + c * y * y;
                if value <= top {
                    counts[value as usize] += 1;
                }
            }
        }
        counts
    }

    /// Coefficients of ∏ₙ (1 − qⁿ)(1 − q^(level·n)) below q^len.
    fn eta_pair(level: usize, len: usize) -> Vec<i64> {
        let mut series = vec![0; len];
        series[0] = 1;
        let steps = (1..len).chain((1..).map(|n| level * n).take_while(|&s| s < len));
        for step in steps {
            for m in (step..len).rev() {
                series[m] -= series[m - step];
            }
        }
        series
    }

    /// Determinant by fraction-free elimination.
    fn determinant(mut rows: Vec<Vec<i128>>) -> i128 {
        let n = rows.len();
        let (mut sign, mut previous) = (1, 1);
        for k in 0..n {
            if rows[k][k] == 0 {
                match (k + 1..n).find(|&i| rows[i][k] != 0) {
                    Some(i) => {
                        rows.swap(k, i);
                        sign = -sign;
                    }
                    None => return 0,
                }
            }
            let pivot = rows[k].clone();
            for row in rows.iter_mut().skip(k + 1) {
                let factor = row[k];
                for (entry, &above) in row.iter_mut().zip(&pivot).skip(k + 1) {
                    *entry = (*entry * pivot[k] - factor * above) / previous;
                }
            }
            previous = pivot[k];
        }
        sign * rows[n - 1][n - 1]
    }

    /// Independent check of the cubic formula. Discriminant of a monic law as
    /// (−1)^(n(n−1)/2) Res(f, f′), from the Sylvester determinant.
    fn discriminant(law: &[i128]) -> i128 {
        let n = law.len() - 1;
        let derivative: Vec<i128> = (1..=n).map(|k| law[k] * k as i128).collect();
        let mut rows = vec![vec![0; 2 * n - 1]; 2 * n - 1];
        for (i, row) in rows.iter_mut().enumerate() {
            let (source, offset) = if i < n - 1 {
                (law, i)
            } else {
                (&derivative[..], i - (n - 1))
            };
            for (j, &c) in source.iter().rev().enumerate() {
                row[offset + j] = c;
            }
        }
        let sign = if (n * (n - 1) / 2) % 2 == 0 { 1 } else { -1 };
        sign * determinant(rows)
    }

    #[test]
    fn cubic_discriminants_match_the_sylvester_determinant() {
        for a in -4..=4 {
            for b in -4..=4 {
                for c in -4..=4 {
                    let actual = morph::cubic::discriminant([c, b, a]);
                    assert_eq!(actual, Some(discriminant(&[c, b, a, 1])), "{a} {b} {c}");
                }
            }
        }
        let m = 1_i128 << 31;
        assert_eq!(
            morph::cubic::discriminant([-m, 0, m]),
            Some(4 * m.pow(4) - 27 * m * m)
        );
        assert_eq!(morph::cubic::discriminant([0, m + 1, 0]), None);
        assert_eq!(morph::cubic::discriminant([i128::MIN; 3]), None);
    }

    /// Carry-less product of two polynomials over F₂ as bit masks.
    fn carryless(a: u32, b: u32) -> u32 {
        (0..16)
            .filter(|i| (b >> i) & 1 == 1)
            .fold(0, |acc, i| acc ^ (a << i))
    }

    fn binomial(n: i64, k: i64) -> i64 {
        (0..k).fold(1, |acc, i| acc * (n - i) / (i + 1))
    }

    #[test]
    fn only_two_and_three_put_the_flat_triangle_at_their_product() {
        // Integral solutions of 1/p + 1/q + 1/r = 1 with p ≤ q ≤ r.
        let mut flat = Vec::new();
        for p in 2..=12_i64 {
            for q in p..=12 {
                let excess = p * q - p - q;
                if excess > 0 && (p * q) % excess == 0 && p * q / excess >= q {
                    flat.push((p, q, p * q / excess));
                }
            }
        }
        assert_eq!(flat, [(2, 3, 6), (2, 4, 4), (3, 3, 3)]);
        let at_product: Vec<_> = flat.iter().filter(|&&(p, q, r)| r == p * q).collect();
        assert_eq!(at_product, [&(2, 3, 6)]);
        // 1/2 + 1/3 + 1/r against 1 has the sign of 6 − r.
        for r in 2..=40_i64 {
            assert_eq!((3 * r + 2 * r + 6 - 6 * r).signum(), (6 - r).signum());
        }
    }

    #[test]
    fn hurwitz_is_the_unique_smallest_hyperbolic_shortfall() {
        // Above the cutoff, monotonicity bounds each sorted hyperbolic triple
        // by one of (2,3,7), (2,4,5), (3,3,4), as in the flat-triangle proof.
        let mut minimizers = Vec::new();
        for p in 2..=42 {
            for q in p..=42 {
                for r in q..=42 {
                    let den = p * q * r;
                    let num = den - p * q - p * r - q * r;
                    if num > 0 {
                        assert!(42 * num >= den, "{p},{q},{r}");
                        if 42 * num == den {
                            minimizers.push((p, q, r));
                        }
                    }
                }
            }
        }
        assert_eq!(minimizers, [(2, 3, 7)]);
    }

    #[test]
    fn three_armed_ceilings_are_plastic_narayana_golden_and_stop_below_two() {
        assert_eq!(ceiling(2, 3), dial(1));
        // Triangle (2, 4): Narayana's x³ − x² − 1, the discriminant −31
        // cubic read forward.
        assert_eq!(ceiling(2, 4), mul(&[1, 1], &[-1, 0, -1, 1]));
        assert_eq!(ceiling(3, 3), mul(&[1, 1, 1], &[-1, -1, 1]));
        for p in 2..=20 {
            for q in p..=20 {
                assert_eq!(eval(&ceiling(p, q), 2), (1 << (p - 1)) + (1 << (q - 1)) - 1);
            }
        }
        // The discriminant −59 cubic read forward, x³ − 2x² − 1, is negative
        // at 2, so its root lies above every ceiling.
        assert_eq!(eval(&[-1, 0, -2, 1], 2), -1);
    }

    #[test]
    fn crystallographic_bond_labels_through_twelve() {
        // If the bond product is b, the two-reflection rotation has determinant
        // one and trace b−2. Its first positive power with trace 2 is identity.
        let mut bonds = [None; 13];
        for b in 0..=3 {
            let trace = b - 2;
            let (mut previous, mut current) = (2, trace);
            for slot in &mut bonds[1..] {
                if current == 2 {
                    assert!(slot.replace(b).is_none());
                    break;
                }
                (previous, current) = (current, trace * current - previous);
            }
        }
        for (m, bond) in bonds.iter().enumerate().skip(2) {
            let expected = match m {
                2 => Some(0),
                3 => Some(1),
                4 => Some(2),
                6 => Some(3),
                _ => None,
            };
            assert_eq!(*bond, expected, "label {m}");
        }
    }

    #[cfg(feature = "experimental")]
    #[test]
    fn folding_the_d5_fork_into_a_double_bond_drops_one_sign_mode() {
        use morph::experimental::cartan::Cartan;

        let d5 = Cartan::star([2, 1, 1]).unwrap();
        let folded = Cartan::new(vec![
            vec![2, -1, 0, 0],
            vec![-1, 2, -1, 0],
            vec![0, -1, 2, -2],
            vec![0, 0, -1, 2],
        ])
        .unwrap();
        assert_eq!(d5.coxeter_law().unwrap(), [1, 1, 0, 0, 1, 1]);
        assert_eq!(folded.coxeter_law().unwrap(), [1, 0, 0, 0, 1]);
    }

    #[test]
    fn weber_class_polynomials_identify_the_two_split_examples() {
        // Yui–Zagier, Table 1: W written high degree first. The
        // coefficients of v³ W(sign/v) then run LOW degree first.
        for ([a, b, c, d], sign, expected) in [
            ([1, -1, 0, 1], -1, dial(1)),
            ([1, 0, 1, -1], 1, [-1, 0, -1, 1]),
        ] {
            assert_eq!([a * sign, b, c * sign, d].map(|x| x * d), expected);
        }
        let root_two = core::f64::consts::SQRT_2;
        let rho = real_root(&dial(1), 1.0, 2.0);
        let narayana = real_root(&[-1, 0, -1, 1], 1.0, 2.0);
        let supersilver = real_root(&[-1, 0, -2, 1], 2.0, 3.0);
        assert!((weber_f(23.0) / root_two - rho).abs() < 1e-14);
        assert!((weber_f(31.0) / root_two - narayana).abs() < 1e-14);
        let at59 = weber_f(59.0) / root_two;
        assert!((at59 - 1.932_638).abs() < 1e-6);
        assert!((at59 - supersilver).abs() > 0.27);
        let fates = CHARGES.map(|q| decomposition(dial_discriminant(q), 2));
        assert_eq!(fates, [1, 1, -1]);
        // 𝔣(√−n) is an invariant of the order ℤ[√−n], of discriminant −4n.
        assert_eq!([-92, -124, -236].map(class_number), [3, 3, 9]);
        // Conductor two keeps the class number exactly when 2 splits:
        // h(4d) = h(d)·(2 − (d/2)).
        for d in (5..3000)
            .map(|n| -n)
            .filter(|&d| d % 2 != 0 && fundamental(d))
        {
            let factor = (2 - decomposition(d, 2)) as usize;
            assert_eq!(class_number(4 * d), class_number(d) * factor, "d = {d}");
        }
    }

    #[test]
    fn units_square_to_one_exactly_modulo_the_divisors_of_twenty_four() {
        let squares_to_one = |n: i64| (1..n).filter(|&a| gcd(a, n) == 1).all(|a| a * a % n == 1);
        let found: Vec<i64> = (1..=2000).filter(|&n| squares_to_one(n)).collect();
        assert_eq!(found, [1, 2, 3, 4, 6, 8, 12, 24]);
    }

    #[test]
    fn levels_prime_to_six_merge_the_two_cusp_conditions() {
        // δ² ≡ 1 (mod 24) gives N/δ ≡ Nδ, so Σ(N/δ)r_δ ≡ N·Σδr_δ (mod 24).
        for level in (1..600_i64).filter(|&n| gcd(n, 6) == 1) {
            for delta in (1..=level).filter(|d| level % d == 0) {
                assert_eq!((level / delta) % 24, level * delta % 24);
            }
        }
    }

    #[test]
    fn each_cubic_has_a_weight_one_form_and_only_plastic_an_eta_pair() {
        const LEN: usize = 300;
        let forms = [
            ([1, 1, 6], [2, 1, 3]),
            ([1, 1, 8], [2, 1, 4]),
            ([1, 1, 15], [3, 1, 5]),
        ];
        for (q, (principal, other)) in CHARGES.into_iter().zip(forms) {
            let level = -dial_discriminant(q);
            let (t0, t1) = (theta(principal, LEN), theta(other, LEN));
            for p in (2..LEN as i64).filter(|&p| is_prime(p) && p != level) {
                let coefficient = (t0[p as usize] - t1[p as usize]) / 2;
                let expected = roots_mod(&dial(q), p) as i64 - 1;
                assert_eq!(coefficient, expected, "q = {q}, ℓ = {p}");
            }
            assert_eq!((1 + level) % 24 == 0, q == 1);
        }
        let eta = eta_pair(23, LEN);
        let (t0, t1) = (theta([1, 1, 6], LEN), theta([2, 1, 3], LEN));
        for (m, coefficient) in eta.iter().enumerate().take(LEN - 1) {
            assert_eq!(2 * coefficient, t0[m + 1] - t1[m + 1], "q^{}", m + 1);
        }
    }

    #[test]
    fn leech_shells_read_the_nonprincipal_form_modulo_23() {
        const LAST: usize = 400;
        let mut sigma1 = [0_i128; LAST + 1];
        let mut sigma11 = [0_i128; LAST + 1];
        for d in 1..=LAST {
            let power = (d as i128).pow(11);
            for n in (d..=LAST).step_by(d) {
                sigma1[n] += d as i128;
                sigma11[n] += power;
            }
        }
        let eta = eta_pair(23, LAST); // omit the leading q
        let reps = theta([2, 1, 3], LAST + 1);
        let mut tau = [0_i128; LAST + 1];
        tau[1] = 1;
        for n in 1..=LAST {
            if n > 1 {
                // q Δ'/Δ = 1 − 24 Σ σ₁(k) q^k, from the product for Δ.
                let sum: i128 = (1..n).map(|k| sigma1[k] * tau[n - k]).sum();
                let divisor = (n - 1) as i128;
                assert_eq!((-24 * sum) % divisor, 0);
                tau[n] = -24 * sum / divisor;
            }
            assert_eq!(tau[n].rem_euclid(23), i128::from(eta[n - 1]).rem_euclid(23));
            let numerator = 65520 * (sigma11[n] - tau[n]);
            assert_eq!(numerator % 691, 0);
            let shell = numerator / 691;
            assert_eq!(shell % 23, i128::from(reps[n]) % 23, "norm {}", 2 * n);
            // 2x² + xy + 3y² ≡ 2(x + 6y)² (mod 23) is never a non-residue.
            if (0..23).all(|r| r * r % 23 != n % 23) {
                assert_eq!((reps[n], shell % 23), (0, 0), "non-residue {n}");
            }
            if n == 2 {
                assert_eq!(shell, 196_560);
            }
            if is_prime(n as i64) {
                let roots = roots_mod(&dial(1), n as i64) as i128;
                assert_eq!((tau[n] - roots + 1).rem_euclid(23), 0, "prime {n}");
            }
        }
    }

    #[test]
    fn eta_pairs_at_47_and_71_are_differences_of_nonprincipal_thetas() {
        const LEN: usize = 400;
        for (n, left, right) in [(47, [2, 1, 6], [3, 1, 4]), (71, [3, 1, 6], [4, 3, 5])] {
            let shift = (n + 1) / 24;
            let product = eta_pair(n, LEN - shift);
            let a = theta(left, LEN);
            let b = theta(right, LEN);
            for j in 0..LEN {
                let eta = j.checked_sub(shift).map_or(0, |i| product[i]);
                assert_eq!(2 * eta, a[j] - b[j], "level {n}, q^{j}");
            }
        }

        // At 71 the pair misses a third class: 2 is split but neither
        // displayed theta represents it. The principal and inert also tie.
        let eta = eta_pair(71, LEN - 3);
        for (p, form) in [(2, [2, 1, 9]), (107, [1, 1, 18])] {
            assert_eq!(decomposition(-71, p), 1);
            assert!(theta(form, LEN)[p as usize] > 0);
            assert_eq!(
                p.checked_sub(3)
                    .filter(|&j| j >= 0)
                    .map_or(0, |j| eta[j as usize]),
                0
            );
        }
        assert_eq!(decomposition(-71, 7), -1);
        assert_eq!(eta[7 - 3], 0);
    }

    #[test]
    fn level_47_golden_eigenforms_resolve_the_eta_pairs_zero() {
        const LEN: usize = 400;
        let [p0, a, b] = [[1, 1, 12], [2, 1, 6], [3, 1, 4]].map(|q| theta(q, LEN));
        let eta = eta_pair(47, LEN - 2);
        // Positive coefficients of the character sum, in the basis (1, φ).
        let coefficient = |j: usize| {
            let (x, y) = (p0[j] - a[j], a[j] - b[j]);
            assert_eq!((x % 2, y % 2), (0, 0));
            (x / 2, y / 2)
        };
        assert_eq!(coefficient(1), (1, 0));
        for j in (2..LEN).filter(|&j| is_prime(j as i64) && j != 47) {
            let (x, y) = coefficient(j);
            let conjugate = (x + y, -y); // φ ↦ 1−φ
            let expected = if decomposition(-47, j as i64) == -1 {
                ((0, 0), (0, 0))
            } else if p0[j] != 0 {
                ((2, 0), (2, 0))
            } else if a[j] != 0 {
                ((-1, 1), (0, -1))
            } else {
                ((0, -1), (-1, 1))
            };
            assert_eq!(((x, y), conjugate), expected, "prime {j}");
            assert_eq!(eta[j - 2], y); // (f − f*) / √5
            // Independent Hecke check on composite indices, using φ²=1+φ.
            for k in 1..=(LEN - 1) / j {
                let (v, w) = coefficient(k);
                let (mut r, mut s) = coefficient(j * k);
                if k % j == 0 {
                    let chi = decomposition(-47, j as i64);
                    let (c, d) = coefficient(k / j);
                    r += chi * c;
                    s += chi * d;
                }
                assert_eq!((x * v + y * w, x * w + y * v + y * w), (r, s));
            }
        }
        // A concrete collision and both signs outside it.
        assert_eq!(
            [5, 83, 2, 3].map(coefficient),
            [(0, 0), (2, 0), (-1, 1), (0, -1)]
        );
    }

    #[test]
    fn trinomial_discriminants_carry_n_to_the_n_and_its_predecessor() {
        for n in 2..=7_u32 {
            for a in -3..=3_i128 {
                for b in -3..=3_i128 {
                    let mut law = vec![0; n as usize + 1];
                    law[0] = b;
                    law[1] = a;
                    law[n as usize] = 1;
                    let sign = if (n * (n - 1) / 2) % 2 == 0 { 1 } else { -1 };
                    let top = i128::from(n).pow(n) * b.pow(n - 1);
                    let next = (-1_i128).pow(n - 1) * i128::from(n - 1).pow(n - 1) * a.pow(n);
                    let expected = sign * (top + next);
                    assert_eq!(discriminant(&law), expected, "n = {n}, a = {a}, b = {b}");
                }
            }
        }
        let dial_discriminants = CHARGES.map(|q| discriminant(&dial(q).map(i128::from)));
        assert_eq!(dial_discriminants, [-23, -31, -59]);
        // x⁵ − x − 1: 5⁵ − 4⁴.
        assert_eq!(discriminant(&[-1, -1, 0, 0, 0, 1]), 2869);
    }

    #[test]
    fn modulo_two_every_odd_charge_reads_the_hamming_generator() {
        for q in -6..=6_i64 {
            let odd = q % 2 != 0;
            assert_eq!(roots_mod(&dial(q), 2) == 0, odd, "q = {q}");
            assert_eq!(period(0, -q, 2, [0, 0, 1]), if odd { 7 } else { 3 });
        }
        // x³ + x + 1 and its reversal x³ + x² + 1 each generate a cyclic code
        // that leaves every 7-bit word one flip from exactly one codeword.
        for generator in [0b1011, 0b1101] {
            let code: Vec<u32> = (0..16).map(|m| carryless(m, generator)).collect();
            for word in 0..128_u32 {
                let near = code.iter().filter(|&&c| (c ^ word).count_ones() <= 1);
                assert_eq!(near.count(), 1, "word {word:07b}");
            }
        }
    }

    #[test]
    fn modulo_eight_the_charge_parity_splits_the_quaternions_or_not() {
        let three_squares = |n: i64| {
            (0..=n.isqrt()).any(|a| {
                (a..=(n - a * a).isqrt()).any(|b| {
                    let c = n - a * a - b * b;
                    c.isqrt().pow(2) == c
                })
            })
        };
        for q in -12..=6_i64 {
            let d = dial_discriminant(q);
            assert_eq!(d, 4 * q.pow(3) - 27);
            let odd = q % 2 != 0;
            assert_eq!(d.rem_euclid(8), if odd { 1 } else { 5 }, "q = {q}");
            assert_eq!(roots_mod(&dial(q), 2) == 0, odd, "q = {q}");
            // A cubic with no root modulo 2 is irreducible there; an even
            // charge keeps the root 1.
            if d < 0 {
                assert_eq!(three_squares(-d), !odd, "q = {q}");
            }
        }
    }

    #[test]
    fn binary_word_periods_of_plastic_heptagon_and_golden() {
        for h in 1..=12 {
            let m = 1 << h;
            for (a, b) in [(0, -1), (1, 0), (1, -2)] {
                assert_eq!(period(a, b, m, [0, 0, 1]), 7 << (h - 1), "{a},{b}: {h}");
            }
            // On the Fibonacci seed, x³ − 2x − 1 acts by its golden factor.
            assert_eq!(period(0, -2, m, [0, 1, 1]), 3 << (h - 1), "golden: {h}");
        }
    }

    #[test]
    fn modulo_three_frobenius_is_the_unit_shift_at_charges_one_mod_three() {
        for q in -6..=6_i64 {
            let law = dial(q);
            let invariant = shift_invariant_mod_three(&law);
            assert_eq!(invariant, q.rem_euclid(3) == 1, "q = {q}");
            if invariant {
                assert_eq!(roots_mod(&law, 3), 0);
                assert_eq!(period(0, -q, 3, [0, 0, 1]), 13);
            }
        }
        // F(x + 1) − F(x) = 3x² + 3x: only the prime 3 clears it.
        let gap: Vec<i64> = shifted(&dial(1))
            .iter()
            .zip(&dial(1))
            .map(|(a, b)| a - b)
            .collect();
        assert_eq!(gap, [0, 3, 3, 0]);
        assert_eq!(roots_mod(&dial(-1), 3), 1);
        // Reversed plastic x³ + x² − 1 is irreducible modulo 3 but no shift.
        let reversed = [-1, 0, 1, 1];
        assert_eq!(roots_mod(&reversed, 3), 0);
        assert!(!shift_invariant_mod_three(&reversed));
    }

    #[test]
    fn modular_cubic_cycles_preserve_lengths_but_not_direction() {
        let rev = |[x, y, z]: [i64; 3]| [z, y, x];
        for m in [2, 3] {
            let states =
                (0..m).flat_map(|x| (0..m).flat_map(move |y| (0..m).map(move |z| [x, y, z])));
            let mut counts = [[0; 27]; 3];
            for state @ [x, y, _] in states.filter(|s| *s != [0; 3]) {
                let next = CHARGES.map(|q| cubic_step(0, -q, m, state));
                let prev = CHARGES.map(|q| rev(cubic_step(q, 0, m, rev(state))));
                for (i, q) in CHARGES.into_iter().enumerate() {
                    assert_eq!(cubic_step(0, -q, m, prev[i]), state);
                    assert_eq!(rev(cubic_step(q, 0, m, rev(next[i]))), state);
                    let n = period(0, -q, m, state);
                    assert_eq!(period(q, 0, m, rev(state)), n);
                    counts[i][n] += 1;
                    for (j, r) in CHARGES.into_iter().enumerate().take(i) {
                        let same_charge = (q - r).rem_euclid(m) == 0;
                        assert_eq!(next[i] == next[j], same_charge || y == 0);
                        assert_eq!(prev[i] == prev[j], same_charge || x == 0);
                    }
                }
                if state == [1, 0, 0] {
                    assert_eq!(next, [[0, 0, 1]; 3]);
                    assert_eq!(prev, CHARGES.map(|q| [(-q).rem_euclid(m), 1, 0]));
                }
            }
            let expected: [&[(usize, usize)]; 3] = if m == 2 {
                [&[(7, 7)], &[(7, 7)], &[(1, 1), (3, 6)]]
            } else {
                [&[(13, 26)], &[(2, 2), (8, 24)], &[(13, 26)]]
            };
            for (count, expected) in counts.iter().zip(expected) {
                let occupied = count
                    .iter()
                    .enumerate()
                    .filter_map(|(len, &states)| (states != 0).then_some((len, states)));
                assert!(occupied.eq(expected.iter().copied()));
            }
        }
    }

    #[test]
    fn two_is_a_square_modulo_l_exactly_when_it_splits_in_the_field_of_minus_l() {
        for l in (3..3000).filter(|&l| is_prime(l) && l % 4 == 3) {
            let square = (1..l).any(|x| x * x % l == 2);
            assert_eq!(square, decomposition(-l, 2) == 1, "ℓ = {l}");
        }
        let ball = |n: i64, radius: i64, alphabet: i64| {
            (0..=radius)
                .map(|i| binomial(n, i) * (alphabet - 1).pow(i as u32))
                .sum::<i64>()
        };
        assert_eq!(ball(23, 3, 2), 1 << 11);
        assert_eq!(ball(11, 2, 3), 3_i64.pow(5));
        assert!((1..11).any(|x| x * x % 11 == 3));
        // 2 splits at −31, yet a radius-3 ball of length 31 is no power of
        // two, so no 3-error code of length 31 is perfect.
        assert_eq!(decomposition(-31, 2), 1);
        assert_eq!(ball(31, 3, 2), 4992);
        // −11 has class number one: no unramified cubic attaches to the
        // ternary Golay length.
        assert_eq!(class_number(-11), 1);
    }

    #[test]
    fn the_dial_lands_where_class_field_theory_forces_three_to_divide_h() {
        let mut squarefree_charges = 0;
        for q in -30..=1_i64 {
            let d = dial_discriminant(q);
            assert_eq!(d.rem_euclid(4), 1);
            if squarefree(d) {
                assert!(fundamental(d));
                assert_eq!(class_number(d) % 3, 0, "q = {q}");
                squarefree_charges += 1;
            }
        }
        assert_eq!(squarefree_charges, 20);
        assert_eq!([-23, -31, -59, -283].map(class_number), [3; 4]);
        assert_eq!([-527, -1399].map(class_number), [18, 27]);
        let first: Vec<i64> = (1..=120)
            .map(|n| -n)
            .filter(|&d| fundamental(d) && class_number(d) % 3 == 0)
            .collect();
        assert_eq!(first[..5], [-23, -31, -59, -83, -87]);
        assert!(!(-30..=1_i64).any(|q| dial_discriminant(q) == -83));
    }

    #[test]
    fn small_split_or_ramified_primes_witness_every_class_number_above_one() {
        let mut unique = Vec::new();
        for d in (3..=5000).map(|n| -n).filter(|&d| fundamental(d)) {
            let h = class_number(d);
            if h == 1 {
                unique.push(d);
            }
            if d < -4 {
                // A non-rational integer has norm at least (|d| + 1)/4 for
                // odd d and |d|/4 for even d.
                let bound = if d % 2 == 0 { -d / 4 } else { (1 - d) / 4 };
                let witness = (2..bound).any(|p| is_prime(p) && decomposition(d, p) != -1);
                assert_eq!(witness, h > 1, "d = {d}");
            }
        }
        assert_eq!(unique, [-3, -4, -7, -8, -11, -19, -43, -67, -163]);
        let first: Vec<i64> = (3..=24)
            .map(|n| -n)
            .filter(|&d| fundamental(d) && class_number(d) > 1)
            .collect();
        assert_eq!(first[..2], [-15, -20]);
    }

    #[test]
    fn the_first_broken_products_follow_the_discriminant_not_two_and_three() {
        let firsts = CHARGES.map(|q| {
            let d = dial_discriminant(q);
            let norm = (1 - d) / 4;
            let factors = prime_factors(norm);
            let principal = theta([1, 1, norm], norm as usize + 1);
            for &p in &factors {
                // Each factor splits, and no integer of the field has norm p.
                assert_eq!(decomposition(d, p), 1, "d = {d}, p = {p}");
                assert_eq!(principal[p as usize], 0, "d = {d}, p = {p}");
            }
            factors
        });
        assert_eq!(firsts, [vec![2, 3], vec![2, 2, 2], vec![3, 5]]);
        // In ℤ[√−5], 7·7 = (2 + 3√−5)(2 − 3√−5): 7 splits, no element has
        // norm 7, and 7 divides neither coordinate of 2 ± 3√−5.
        assert_eq!(2 * 2 + 5 * 3 * 3, 49);
        assert_eq!(theta([1, 0, 5], 8)[7], 0);
        assert_eq!(decomposition(-20, 7), 1);
    }
}

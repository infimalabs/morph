use super::{
    Cartan, DUAL, FORWARD, NULL_ROOT, Poly, apply, cartan, chart, coxeter, det, divide, dot, mul,
    power, power_sums, scalar, scaled, trace,
};

#[test]
fn periodic_cyclotomic_factors_match_exact_division() {
    // Long division by a monic factor, with coefficients lowest first.
    fn divides(mut p: Poly, factor: &[i128]) -> bool {
        let degree = factor.len() - 1;
        while p.len() > degree {
            let lead = p.pop().unwrap();
            let shift = p.len() - degree;
            for (a, b) in p[shift..].iter_mut().zip(factor) {
                *a -= lead * b;
            }
        }
        p.iter().all(|&a| a == 0)
    }

    let spherical = [6, 5, 8, 12, 18, 30]
        .into_iter()
        .enumerate()
        .map(|(k, h)| (k + 3, h, coxeter(k + 3)))
        .collect::<Vec<_>>();
    for n in 10..=400 {
        let e = coxeter(n);
        let mut split = false;
        for (i, h, factor) in &spherical {
            let divides_n = divides(e.clone(), factor);
            assert_eq!(divides_n, n % h == i % h, "E_{i} | E_{n}");
            split |= divides_n;
        }
        let (odd, triple) = (divides(e.clone(), &[1, 1]), divides(e, &[1, 1, 1]));
        assert_eq!(odd, n % 2 == 1, "Φ₂ | E_{n}");
        assert_eq!(triple, n % 3 == 0, "Φ₃ | E_{n}");
        // These divisors make up the whole cyclotomic factor (GHM Theorem 1.1),
        // so the rung is irreducible exactly on seven residues mod 30.
        let irreducible = !(split || odd || triple);
        assert_eq!(
            irreducible,
            [2, 10, 16, 20, 22, 26, 28].contains(&(n % 30)),
            "E_{n}"
        );
    }
}

#[test]
fn e9_balances_at_unity_with_linear_growth() {
    let e = coxeter(9);
    let derivative: i128 = e.iter().enumerate().map(|(i, &c)| i as i128 * c).sum();
    assert_eq!((e.iter().sum::<i128>(), derivative), (0, 0));
    let largest = |k| {
        power(&e, k)
            .iter()
            .flatten()
            .map(|x: &i128| x.abs())
            .max()
            .unwrap()
    };
    let (early, late) = (largest(300), largest(3000));
    assert!(late > 5 * early && late < 15 * early, "{early} then {late}");
}

#[test]
fn salem_rungs_have_one_expanding_pair_rising_below_plastic() {
    // A rational bound under ρ: forward(1324/1000) < 0 and x³ − x − 1 rises
    // beyond 1, so the bound b + 1/b on λ + 1/λ sits below ρ + 1/ρ.
    let (bn, bd) = (1324_i128, 1000_i128);
    assert!(bn.pow(3) - bn * bd * bd - bd.pow(3) < 0);
    let mut brackets = vec![];
    for n in 10..=15 {
        let mut e = coxeter(n);
        if n % 2 == 1 {
            let remainder;
            (e, remainder) = divide(&e, -1);
            assert_eq!(remainder, 0);
        }
        let mut t = trace(&e);
        let degree = t.len() - 1;
        // Rational trace roots can only be 0 and ±1 inside (−2, 2); remove
        // them, then every remaining root is simple and found by a sign change.
        let mut roots = 0;
        for r in [-1, 0, 1] {
            loop {
                let (quotient, remainder) = divide(&t, r);
                if remainder != 0 {
                    break;
                }
                (t, roots) = (quotient, roots + 1);
            }
        }
        let d = 1000;
        let values: Vec<i128> = (-2 * d..=3 * d).map(|p| scaled(&t, p, d)).collect();
        assert!(values.iter().all(|&v| v != 0), "E_{n}");
        let changes: Vec<i128> = (0..values.len() - 1)
            .filter(|&i| (values[i] > 0) != (values[i + 1] > 0))
            .map(|i| i as i128 - 2 * d)
            .collect();
        let outside: Vec<i128> = changes.iter().copied().filter(|&p| p >= 2 * d).collect();
        // Every trace root is real, all but one inside (−2, 2): exactly one
        // pair λ, 1/λ leaves the unit circle.
        assert_eq!(roots + changes.len(), degree, "E_{n}");
        assert_eq!(outside.len(), 1, "E_{n}");
        let p = outside[0];
        // λ + 1/λ < (p + 1)/1000 < b + 1/b.
        assert!((p + 1) * bn < bn * bn + bd * bd);
        brackets.push(p);
        // So no power of the carrier is ±I.
        let e = coxeter(n);
        assert!((1..=60).all(|k| !scalar(&e, k, 1) && !scalar(&e, k, -1)));
    }
    assert_eq!(brackets, [2026, 2043, 2054, 2061, 2066, 2070]);
}

#[test]
fn both_delayed_filters_approach_plastic_at_the_cubic_rate() {
    fn root(f: impl Fn(f64) -> f64, mut lo: f64, mut hi: f64) -> f64 {
        assert!(f(lo) < 0.0 && f(hi) > 0.0);
        for _ in 0..54 {
            let mid = (lo + hi) / 2.0;
            if f(mid) < 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (lo + hi) / 2.0
    }

    let f = |x: f64| x.powi(3) - x - 1.0;
    let r = |x: f64| x.powi(3) + x * x - 1.0;
    // x⁴ − R = (x−1)F, coefficient by coefficient.
    let mut product = [0; 5];
    for (i, a) in FORWARD.into_iter().enumerate() {
        product[i] -= a;
        product[i + 1] += a;
    }
    for (i, a) in DUAL.into_iter().enumerate() {
        product[i] += a;
    }
    assert_eq!(product, [0, 0, 0, 0, 1]);
    let rho = root(f, 1.0, 2.0);
    for (sign, delay_offset) in [(1.0, -2), (-1.0, 0)] {
        let mut last_gap = f64::INFINITY;
        for n in 10..=if sign > 0.0 { 60 } else { 30 } {
            let k = n + delay_offset;
            let x = root(|x| f(x) + sign * x.powi(-k) * r(x), 1.1, 2.0);
            let gap = sign * (rho - x);
            assert!(0.0 < gap && gap < last_gap, "n={n}, sign={sign}");
            let leading = rho.powi(4 - k) / (3.0 * rho * rho - 1.0);
            let ratio = gap / leading;
            assert!((0.8..2.0).contains(&ratio), "n={n}, ratio={ratio}");
            if n == 30 {
                assert!((ratio - 1.0).abs() < 0.01);
            }
            if sign > 0.0 && matches!(n, 10 | 12 | 20 | 30) {
                // Check the inclusive log horizon against ticks of the normalized mode.
                for epsilon in [0.0_f64, 0.01, 0.5] {
                    let horizon = ((-epsilon).ln_1p() / (-gap / rho).ln_1p()).floor() as i32;
                    let normalized = (x / rho).powi(horizon);
                    assert!(normalized >= 1.0 - epsilon);
                    assert!(normalized * (x / rho) < 1.0 - epsilon);
                }
            }
            if sign > 0.0 && n >= 20 {
                let b = rho - 2.0 * leading;
                let lower = r(b) / r(rho);
                let upper = (3.0 * rho * rho - 1.0)
                    / ((3.0 * b * b - 1.0) * (1.0 - 2.0 * f64::from(k) * leading / rho));
                assert!((lower..=upper).contains(&ratio), "n={n}, ratio={ratio}");
            }
            last_gap = gap;
        }
    }
}

#[test]
fn the_stereographic_chart_puts_unity_and_the_flip_at_poles_and_one_stretch_between() {
    // u_b = (5/36)² lies below u_ρ: its stretch b = (1 + 5/36)/(1 − 5/36) =
    // 41/31 has forward(41/31) < 0, so b < ρ.
    assert!(41_i128.pow(3) - 41 * 31 * 31 - 31_i128.pow(3) < 0);
    let (un, ud) = (25, 1296);
    for n in 3..=15 {
        let mut e = coxeter(n);
        let cartan = 9 - n as i128;
        assert_eq!(e.iter().sum::<i128>(), cartan, "E_{n}(1)");
        if n % 2 == 1 {
            let remainder;
            (e, remainder) = divide(&e, -1);
            assert_eq!(remainder, 0);
        }
        let u = chart(&trace(&e));
        // U(0) is unity's sign, 9 − n halved after removing the flip x = −1.
        assert_eq!(u[0], if n % 2 == 1 { cartan / 2 } else { cartan }, "E_{n}");
        // Every higher coefficient is positive, so by Descartes U has no
        // positive root while U(0) > 0, the simple root 0 at n = 9, and
        // exactly one positive root once U(0) < 0.
        assert!(u[1..].iter().all(|&c| c > 0), "E_{n}");
        if n >= 10 {
            // U rises on u > 0, so U(u_b) > 0 puts that root below u_b < u_ρ.
            assert!(scaled(&u, un, ud) > 0, "E_{n}");
        }
    }
    // x + 1 = x^k and x − 1 = x^(−l) put a morphic scale at u = x^(−2(k+l)).
    let root = |f: fn(f64) -> f64| {
        let (mut lo, mut hi) = (1.0_f64, 2.0_f64);
        for _ in 0..60 {
            let mid = lo.midpoint(hi);
            *(if f(mid) < 0.0 { &mut lo } else { &mut hi }) = mid;
        }
        lo.midpoint(hi)
    };
    for (x, power) in [
        (root(|x| x * x * x - x - 1.0), -14),
        (root(|x| x * x - x - 1.0), -6),
    ] {
        let u = ((x - 1.0) / (x + 1.0)).powi(2);
        assert!((u / x.powi(power) - 1.0).abs() < 1e-14, "u = {u}");
    }
    assert!((root(|x| x * x * x - x - 1.0).powi(-14) - 0.019511).abs() < 1e-6);
}

/// Every positive real root of height at most `top`, grown from the simple
/// roots. A positive root β with (Aβ)ᵢ < 0 reflects to the higher root
/// β − (Aβ)ᵢ·eᵢ, and every non-simple positive root γ comes down to a lower
/// one by some sᵢ with (Aγ)ᵢ > 0, so the growth reaches all of them.
fn positive_roots(a: &[Poly], top: i128) -> Vec<Poly> {
    let n = a.len();
    let mut found: Vec<Poly> = (0..n)
        .map(|k| (0..n).map(|i| i128::from(i == k)).collect())
        .collect();
    let mut seen: std::collections::HashSet<Poly> = found.iter().cloned().collect();
    let mut next = 0;
    while let Some(beta) = found.get(next).cloned() {
        next += 1;
        for (i, pairing) in apply(a, &beta).into_iter().enumerate() {
            if pairing < 0 {
                let mut up = beta.clone();
                up[i] -= pairing;
                if up.iter().sum::<i128>() <= top && seen.insert(up.clone()) {
                    found.push(up);
                }
            }
        }
    }
    found
}

#[test]
fn the_unity_rung_isotropic_cone_is_the_null_root_line() {
    let a = cartan(9);
    let delta: Poly = (0..8).chain([9]).map(|k| NULL_ROOT[k]).collect();
    assert!(apply(&a, &delta).iter().all(|&x| x == 0));
    // The E8 sheet (every node but the tip 7) is positive definite. With a
    // one-dimensional radical the semidefinite form vanishes only on δ's line.
    let e8 = [0, 1, 2, 3, 4, 5, 6, 8];
    for order in 1..=8 {
        let kept = &e8[..order];
        let block: Vec<Poly> = kept
            .iter()
            .map(|&i| kept.iter().map(|&j| a[i][j]).collect())
            .collect();
        assert!(det(block) > 0, "{order}");
    }
}

#[test]
fn the_unity_rung_roots_close_up_at_the_null_root() {
    let a = cartan(9);
    let delta: Poly = (0..8).chain([9]).map(|k| NULL_ROOT[k]).collect();
    let height = |v: &[i128]| v.iter().sum::<i128>();
    assert_eq!(height(&delta), 30);
    let top = 30 * 10 + 29;
    let roots = positive_roots(&a, top);
    // k = 0 gives E8's 120 positive roots; k = 1..10 all 240; k = 11 the 120
    // negative ones.
    assert_eq!(roots.len(), 240 * 11);
    let mut cores = std::collections::HashSet::new();
    for beta in &roots {
        let k = beta[7];
        let alpha: Poly = beta.iter().zip(&delta).map(|(b, d)| b - k * d).collect();
        assert_eq!(alpha[7], 0, "{beta:?}");
        assert_eq!(dot(&alpha, &apply(&a, &alpha)), 2, "{beta:?}");
        cores.insert(alpha);
        // |β/ht(β) − δ/30| ≤ 1/k in every coordinate, exactly.
        if k >= 2 {
            let h = height(beta);
            for (b, d) in beta.iter().zip(&delta) {
                assert!((30 * b - h * d).abs() * k <= 30 * h, "{beta:?}");
            }
        }
    }
    assert_eq!(cores.len(), 240);
    // Rank eight is finite: 120 positive roots, 240 in all, no limit point.
    assert_eq!(2 * positive_roots(&cartan(8), i128::MAX).len(), 240);
}

#[test]
fn the_first_salem_rung_roots_accumulate_on_two_null_directions() {
    let a = cartan(10);
    let reflect = |mut w: Vec<f64>, i: usize| {
        w[i] -= a[i].iter().zip(&w).map(|(&x, y)| x as f64 * y).sum::<f64>();
        w
    };
    let tick = |w: &[f64]| (0..10).rev().fold(w.to_vec(), &reflect);
    let untick = |w: &[f64]| (0..10).fold(w.to_vec(), &reflect);
    let simple: Vec<f64> = (0..10).map(|i| f64::from(u8::from(i == 0))).collect();
    let direction = |v: &[f64]| -> Vec<f64> {
        let h: f64 = v.iter().sum();
        v.iter().map(|x| x / h).collect()
    };
    let form = |v: &[f64]| -> f64 {
        let size: f64 = v.iter().map(|x| x * x).sum();
        (0..10)
            .map(|i| (0..10).map(|j| v[i] * a[i][j] as f64 * v[j]).sum::<f64>())
            .sum::<f64>()
            / size
    };
    let gap = |u: &[f64], v: &[f64]| {
        u.iter()
            .zip(v)
            .map(|(x, y)| (x - y).abs())
            .fold(0.0, f64::max)
    };
    // Ticks and unticks of a simple root are roots; normalized by height they
    // approach the null eigenvectors of λ and 1/λ.
    let mut limits = Vec::new();
    for step in [&tick as &dyn Fn(&[f64]) -> Vec<f64>, &untick] {
        let mut v = simple.clone();
        let mut readings = Vec::new();
        for k in 1..=200 {
            let next = step(&v);
            if k == 200 {
                let ratio = next.iter().map(|x| x * x).sum::<f64>().sqrt()
                    / v.iter().map(|x| x * x).sum::<f64>().sqrt();
                assert!((ratio - 1.176_280_818_26).abs() < 1e-9, "{ratio}");
            }
            v = next;
            if [50, 100, 200].contains(&k) {
                readings.push(direction(&v));
            }
        }
        let limit = readings[2].clone();
        assert!(form(&limit).abs() < 1e-9, "{}", form(&limit));
        // The limit is an eigendirection of the step.
        assert!(gap(&direction(&step(&limit)), &limit) < 1e-9);
        assert!(gap(&readings[0], &limit) > gap(&readings[1], &limit));
        assert!(gap(&readings[1], &limit) < 1e-6);
        limits.push(limit);
    }
    assert!(gap(&limits[0], &limits[1]) > 0.01);
}

/// The tick as the inverse Auslander–Reiten translation. Orient every arrow
/// from the class of node 0 to the other class; a source's projective is its
/// simple plus its neighbours', a sink's is its simple. Reflecting at every
/// source, then at every sink, sends dim M to dim τ⁻¹M for indecomposable
/// non-injective M, so the projectives' orbits are the preprojective modules.
#[test]
fn the_tick_is_the_auslander_reiten_translation_on_preprojectives() {
    let quiver = |a: &[Poly]| -> (Vec<bool>, Vec<Poly>) {
        let n = a.len();
        let mut source = vec![None; n];
        source[0] = Some(true);
        let mut stack = vec![0];
        while let Some(i) = stack.pop() {
            for j in 0..n {
                if a[i][j] < 0 && source[j].is_none() {
                    source[j] = source[i].map(|s: bool| !s);
                    stack.push(j);
                }
            }
        }
        let source: Vec<bool> = source.into_iter().map(Option::unwrap).collect();
        let projectives = (0..n)
            .map(|i| {
                (0..n)
                    .map(|j| i128::from(j == i || (source[i] && a[i][j] < 0)))
                    .collect()
            })
            .collect();
        (source, projectives)
    };
    let step = |a: &[Poly], source: &[bool], v: &Poly| -> Poly {
        let mut v = v.clone();
        for side in [true, false] {
            for i in (0..a.len()).filter(|&i| source[i] == side) {
                v[i] -= dot(&a[i], &v);
            }
        }
        v
    };
    let module = |a: &[Poly], v: &Poly| v.iter().all(|&x| x >= 0) && dot(v, &apply(a, v)) == 2;

    // Finite (Gabriel): the preprojectives are every indecomposable, one per
    // positive root, and each orbit then leaves the cone.
    for (n, roots) in [(6, 36), (7, 63), (8, 120)] {
        let a = cartan(n);
        let (source, projectives) = quiver(&a);
        let mut seen = std::collections::HashSet::new();
        for mut v in projectives {
            while v.iter().all(|&x| x >= 0) {
                assert!(module(&a, &v), "E{n} {v:?}");
                assert!(seen.insert(v.clone()), "E{n} {v:?}");
                v = step(&a, &source, &v);
            }
        }
        assert_eq!(seen.len(), roots, "E{n}");
    }

    // Tame: on affine E8 every orbit stays a module, and thirty steps add a
    // positive multiple of the null root.
    let a = cartan(9);
    let delta: Poly = (0..8).chain([9]).map(|k| NULL_ROOT[k]).collect();
    let (source, projectives) = quiver(&a);
    for p in projectives {
        let mut v = p.clone();
        for _ in 0..30 {
            v = step(&a, &source, &v);
            assert!(module(&a, &v), "{v:?}");
        }
        let shift = v[7] - p[7];
        assert!(shift > 0);
        let moved: Poly = p.iter().zip(&delta).map(|(x, d)| x + shift * d).collect();
        assert_eq!(v, moved);
    }

    // Wild: on E10 every orbit stays a module and grows by Lehmer's number.
    let a = cartan(10);
    let (source, projectives) = quiver(&a);
    for p in projectives {
        let mut v = p;
        let mut height = 0;
        for _ in 0..200 {
            let next = step(&a, &source, &v);
            assert!(module(&a, &next), "{next:?}");
            height = v.iter().sum::<i128>();
            v = next;
        }
        let ratio = v.iter().sum::<i128>() as f64 / height as f64;
        assert!((ratio - 1.176_280_818_26).abs() < 1e-9, "{ratio}");
    }
}

/// One center's dimension. Below 2 a fusion object's dimension is 2cos(π/n).
/// Golden is 2cos(π/5), the Fibonacci anyon, and a ring of L of them has a
/// Lucas number of fusion labelings. Plastic and Narayana's number each have a
/// non-real conjugate, so neither is 2cos(π/n).
#[test]
fn golden_is_a_fusion_dimension_and_plastic_and_narayana_are_not() {
    // D_k(2cos θ) = 2cos kθ, so 2cos(π/n) is a root of D_n + 2.
    let chebyshev_plus_two = |n: usize| -> Poly {
        let (mut previous, mut current): (Poly, Poly) = (vec![2], vec![0, 1]);
        for _ in 1..n {
            let mut next = vec![0; current.len() + 1];
            for (i, c) in current.iter().enumerate() {
                next[i + 1] += c;
            }
            for (i, c) in previous.iter().enumerate() {
                next[i] -= c;
            }
            (previous, current) = (current, next);
        }
        current[0] += 2;
        current
    };
    let golden = [-1, -1, 1];
    let narayana = [-1, 0, -1, 1];
    let seventh = [1, -2, -1, 1];
    let ninth = [-1, -3, 0, 1];
    let plus_two = [2, 1];
    assert_eq!(
        chebyshev_plus_two(5),
        mul(&plus_two, &mul(&golden, &golden))
    );
    assert_eq!(
        chebyshev_plus_two(7),
        mul(&plus_two, &mul(&seventh, &seventh))
    );
    let with_one = mul(&plus_two, &[1, -2, 1]);
    assert_eq!(chebyshev_plus_two(9), mul(&with_one, &mul(&ninth, &ninth)));

    // A ring of L Fibonacci anyons: each link carries 1 or τ, and a 1 needs τ
    // on both sides. The count is golden's power sum, the Lucas number.
    let lucas = power_sums(&golden, 20);
    for l in 1..=20u32 {
        let full = (1u32 << l) - 1;
        let rings = (0..=full)
            .filter(|&m| m & ((m >> 1) | (m << (l - 1))) & full == 0)
            .count();
        assert_eq!(rings as i128, lucas[l as usize], "L = {l}");
    }

    // Every conjugate 2cos(kπ/n) of 2cos(π/n) is real, while a monic cubic with
    // negative discriminant has a non-real pair.
    let discriminant = |p: &[i128]| morph::cubic::discriminant([p[0], p[1], p[2]]).unwrap();
    assert_eq!(discriminant(&FORWARD), -23);
    assert_eq!(discriminant(&narayana), -31);
    assert_eq!(discriminant(&seventh), 49);
    assert_eq!(discriminant(&ninth), 81);

    // √2 = 2cos(π/4) lies strictly between plastic and Narayana's number: each
    // cubic has one real root, so its sign at √2 decides.
    let at = |p: &[i128], x: f64| p.iter().rev().fold(0.0, |acc, &c| acc * x + c as f64);
    assert!(at(&FORWARD, 2f64.sqrt()) > 0.0 && at(&narayana, 2f64.sqrt()) < 0.0);
}

/// Third-turn mirrors on a tree. Each node multiplies its own root by
/// ω = e^(2πi/3), and neighbouring unit roots overlap with squared size 1/3.
/// Flipping the colour class of node 0, then the other, every power of the lap
/// has (−ω)^m times the trace of the two-way lap's power: the spectrum is the
/// two-way spectrum turned by −ω = e^(−iπ/3).
#[test]
fn third_turn_mirrors_keep_every_stretch_and_turn_it_by_a_sixth() {
    // Eisenstein integers a + bω with ω² = −1 − ω.
    type Eisenstein = (i128, i128);
    type Matrix = Vec<Vec<Eisenstein>>;
    let times =
        |x: Eisenstein, y: Eisenstein| (x.0 * y.0 - x.1 * y.1, x.0 * y.1 + x.1 * y.0 - x.1 * y.1);
    let plus = |x: Eisenstein, y: Eisenstein| (x.0 + y.0, x.1 + y.1);
    let omega: Eisenstein = (0, 1);
    // Two-way: v_i ↦ Σ_j v_j − v_i. Third turn, with coupling 1/(1 − ω̄) from
    // a lower to a higher node: v_i ↦ ω v_i + ω Σ_(j<i) v_j − Σ_(j>i) v_j.
    let lap = |rows: &[Vec<i64>], third: bool| -> Matrix {
        let n = rows.len();
        let neighbors = |i: usize| (0..n).filter(move |&j| rows[i][j] < 0);
        let mut colour = vec![None; n];
        colour[0] = Some(false);
        let mut stack = vec![0];
        while let Some(i) = stack.pop() {
            for j in neighbors(i) {
                if colour[j].is_none() {
                    colour[j] = colour[i].map(|c: bool| !c);
                    stack.push(j);
                }
            }
        }
        let mut order: Vec<usize> = (0..n).filter(|&i| colour[i] == Some(false)).collect();
        order.extend((0..n).filter(|&i| colour[i] == Some(true)));
        let columns: Matrix = (0..n)
            .map(|k| {
                let mut v: Vec<Eisenstein> = (0..n).map(|i| (i128::from(i == k), 0)).collect();
                for &i in &order {
                    let own = if third {
                        times(omega, v[i])
                    } else {
                        (-v[i].0, -v[i].1)
                    };
                    let next = neighbors(i).fold(own, |sum, j| {
                        plus(
                            sum,
                            match (third, j < i) {
                                (false, _) => v[j],
                                (true, true) => times(omega, v[j]),
                                (true, false) => (-v[j].0, -v[j].1),
                            },
                        )
                    });
                    v[i] = next;
                }
                v
            })
            .collect();
        (0..n)
            .map(|i| columns.iter().map(|c| c[i]).collect())
            .collect()
    };
    let compose = |a: &Matrix, b: &Matrix| -> Matrix {
        (0..a.len())
            .map(|i| {
                (0..a.len())
                    .map(|j| (0..a.len()).fold((0, 0), |s, l| plus(s, times(a[i][l], b[l][j]))))
                    .collect()
            })
            .collect()
    };
    let diagonal_sum = |a: &Matrix| (0..a.len()).fold((0, 0), |s, i| plus(s, a[i][i]));

    let mut shapes: Vec<[usize; 3]> = (1..=9).map(|r| [1, 2, r]).collect();
    for (a, b) in [(1, 3), (2, 2), (2, 3), (3, 3)] {
        shapes.extend((1..=6).map(|r| [a, b, r]));
    }
    shapes.extend((0..=11).map(|r| [0, 0, r]));
    for arms in shapes {
        let star = Cartan::star(arms).unwrap();
        let (third, two_way) = (lap(star.rows(), true), lap(star.rows(), false));
        let (mut p, mut q, mut turn) = (third.clone(), two_way.clone(), (0, -1));
        for m in 1..=2 * star.rank() {
            assert_eq!(
                diagonal_sum(&p),
                times(turn, diagonal_sum(&q)),
                "{arms:?} m = {m}"
            );
            p = compose(&p, &third);
            q = compose(&q, &two_way);
            turn = times(turn, (0, -1));
        }
    }

    // A path's two-way lap turns by 1/(n + 1), so on three and four nodes the
    // third-turn lap turns by 1/4 − 1/6 = 1/12 and 1/5 − 1/6 = 1/30.
    for (arms, period) in [([0, 0, 2], 12), ([0, 0, 3], 30)] {
        let m = lap(Cartan::star(arms).unwrap().rows(), true);
        let identity: Matrix = (0..m.len())
            .map(|i| (0..m.len()).map(|j| (i128::from(i == j), 0)).collect())
            .collect();
        let mut power = identity.clone();
        for k in 1..=period {
            power = compose(&power, &m);
            assert_eq!(power == identity, k == period, "{arms:?} k = {k}");
        }
    }
}

#[test]
fn plastic_reaches_the_quintic_and_its_blend_adds_only_the_sixth_turn() {
    use morph::ring::Plastic;

    // Powers in the basis 1, ρ, ρ².
    let mut powers = [[0; 3]; 61];
    powers[0][0] = 1;
    for k in 1..powers.len() {
        powers[k] = Plastic(powers[k - 1]).checked_mul_rho().unwrap().0;
    }
    for (a, b) in [(3, 1), (5, 4)] {
        let difference: [i128; 3] = std::array::from_fn(|i| powers[a][i] - powers[b][i]);
        assert_eq!(difference, powers[0], "x^{a} − x^{b} mod F");
    }
    let mut divided = vec![];
    for a in 1..powers.len() {
        for b in 1..a {
            for (s, t) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
                if (0..3).all(|i| powers[a][i] + s * powers[b][i] + t * i128::from(i == 0) == 0) {
                    divided.push((a, b, s, t));
                }
            }
        }
    }
    // Only the two carries ρ³ = ρ + 1 and ρ⁵ = ρ⁴ + 1.
    assert_eq!(divided, [(3, 1, -1, -1), (5, 4, -1, -1)]);
    let (quintic, reversed, sixth) = ([-1, 0, 0, 0, -1, 1], [-1, 1, 0, 0, 0, 1], [1, -1, 1]);
    assert_eq!(mul(&sixth, &FORWARD), quintic);
    assert_eq!(mul(&sixth, &DUAL), reversed);
    // The quintic blend is the same ladder times the sixth turn.
    for n in 3..=15 {
        let mut blend = vec![0; n + 4];
        for (i, c) in quintic.into_iter().enumerate() {
            blend[n - 2 + i] += c;
        }
        for (i, c) in reversed.into_iter().enumerate() {
            blend[i] += c;
        }
        assert_eq!(blend, mul(&mul(&sixth, &[-1, 1]), &coxeter(n)), "E_{n}");
    }
}
#[test]
fn six_beat_integer_indices() {
    let rows = [
        (4, 0, 16),
        (3, 3, 27),
        (0, 5, 25),
        (-2, 4, 12),
        (-1, 1, 1),
        (2, -1, 3),
    ];
    for n in 3..=20 {
        let p = coxeter(n);
        let (a, b) = p.iter().rev().fold((0, 0), |(a, b), c| (c - b, a + b));
        let d = a * a + a * b + b * b;
        assert_eq!((a, b, d), rows[n % 6]);
        let residual = |s: &[i128]| p.iter().zip(s).map(|(c, x)| c * x).sum::<i128>();
        let seeds = |s: &[i128]| {
            let (u, v) = (residual(s), residual(&s[1..]));
            [(a + b) * u - b * v, b * u + a * v]
        };
        let clock = |x: i128, y: i128| [x, y, y - x, -x, -y, x - y];
        let h = clock(2, -3);
        let mut rung: Poly = (0..n).map(|k| k as i128 - 2).collect();
        for i in 0..2 {
            rung.push(-residual(&rung[i..]));
        }
        let tape: Poly = rung.iter().enumerate().map(|(k, x)| x + h[k % 6]).collect();
        assert_eq!(seeds(&tape), [2 * d, -3 * d]);
        let mut pulse = vec![0; n + 2];
        pulse[n + 1] = 1;
        if n == 6 {
            assert_eq!((seeds(&pulse), d), ([0, 4], 16));
        }
        if n == 4 {
            let [x, y] = seeds(&pulse);
            assert_eq!((x, y, d), (-1, -1, 1));
            let rest: Poly = pulse.iter().zip(clock(x, y)).map(|(s, h)| s - h).collect();
            assert_eq!(rest, [1, 1, 0, -1, -1, 1]);
            assert_eq!((residual(&rest), residual(&rest[1..])), (0, 0));
        }
    }
}

#[test]
fn one_five_cycle_does_not_determine_its_group() {
    use std::collections::BTreeSet;

    type Perm = [usize; 5]; // image of each label
    let id: Perm = [0, 1, 2, 3, 4];
    let turn = [1, 2, 3, 4, 0];
    let mirror = [0, 4, 3, 2, 1];
    let simple: [Perm; 4] = std::array::from_fn(|i| {
        let mut p = id;
        p.swap(i, i + 1);
        p
    });
    let compose = |p: Perm, q: Perm| q.map(|j| p[j]);
    assert_eq!(simple.into_iter().fold(id, compose), turn);
    let generated = |gens: &[Perm]| {
        let mut seen = BTreeSet::from([id]);
        let mut stack = vec![id];
        while let Some(p) = stack.pop() {
            for &g in gens {
                let q = compose(g, p);
                if seen.insert(q) {
                    stack.push(q);
                }
            }
        }
        seen
    };
    let rotations = generated(&[turn]);
    let pentagon = generated(&[turn, mirror]);
    let weyl = generated(&simple);
    assert_eq!((rotations.len(), pentagon.len(), weyl.len()), (5, 10, 120));
    assert!(rotations.is_subset(&pentagon) && pentagon.is_subset(&weyl));
    assert!(pentagon.contains(&mirror) && !rotations.contains(&mirror));
    assert!(weyl.contains(&simple[0]) && !pentagon.contains(&simple[0]));

    // On the integral basis e_i − e_4, column j of C is e_{turn(j)} − e_{turn(4)}.
    let law = coxeter(4);
    assert_eq!(law, [1, 1, 1, 1, 1]);
    for x in -2..=2 {
        let matrix: Vec<Poly> = (0..4)
            .map(|i| {
                (0..4)
                    .map(|j| {
                        x * i128::from(i == j) - i128::from(i == turn[j]) + i128::from(i == turn[4])
                    })
                    .collect()
            })
            .collect();
        assert_eq!(det(matrix), law.iter().rev().fold(0, |y, c| y * x + c));
    }
}

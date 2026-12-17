use super::{
    DUAL, FORWARD, Poly, cartan, coxeter, coxeter_element, det, dot, mul, product, scaled, trace,
};
use morph::ring::Golden;

#[test]
fn closed_golden_history_splits_into_plastic_and_a_constant() {
    let closed = [1, 0, -1, -1, 1]; // x²(x² − x − 1) + 1
    assert_eq!(mul(&[-1, 1], &FORWARD), closed);
    for (seed, plastic, offset) in [
        ([2, 7, 3, 5], [-2, 3, -1], 4),
        ([-5; 4], [0; 3], -5),
        ([-2, 3, -1, 1], [-2, 3, -1], 0),
    ] {
        let mut a = seed;
        let mut p = plastic;
        for _ in 0..24 {
            let c = a[3] - a[1] - a[0];
            let next = p[0] + p[1];
            assert_eq!(c, -offset);
            assert_eq!([a[0] + c, a[1] + c, a[2] + c], p);
            assert_eq!([p[0], p[1], p[2], next].map(|x| x + offset), a);
            a = [a[1], a[2], a[3], a[3] + a[2] - a[0]];
            p = [p[1], p[2], next];
        }
    }
}

#[test]
fn golden_base_prices_and_telescopes_three_ladders() {
    use morph::experimental::star::StarLadder;
    let g = [-1, -1, 1];
    let unit = [-1, 1];
    let step = |law: &[i128], cost: &[i128]| {
        let mut next = mul(law, &[0, 1]);
        for (x, c) in next.iter_mut().zip(cost) {
            *x -= c;
        }
        next
    };
    let closed = |p: &[i128]| {
        let mut q = mul(p, &[0, 0, 1]);
        q[0] += 1;
        q
    };
    let quartic = closed(&g);
    assert_eq!(mul(&unit, &g), closed(&[-2, 1]));
    assert_eq!(mul(&unit, &FORWARD), quartic);
    let nacci = |k| {
        let mut law = vec![-1; k + 1];
        law[k] = 1;
        law
    };
    let short = |b| -> Poly {
        if b == 1 {
            return vec![-1, 0, 1];
        }
        StarLadder::new(1, b)
            .unwrap()
            .limit_law()
            .into_iter()
            .map(i128::from)
            .collect()
    };
    for k in 1..=30 {
        assert_eq!(step(&nacci(k), &[1]), nacci(k + 1));
        assert_eq!(step(&short(k as u32), &[1]), short(k as u32 + 1));
    }
    // Independent signed resultant: determinant of the Sylvester matrix.
    let check_norm = |p: &[i128]| {
        let [a, b] = p.iter().rev().fold([0, 0], |[a, b], c| [b + c, a + b]);
        let m = p.len() - 1;
        let mut matrix = vec![vec![0; m + 2]; m + 2];
        for (j, row) in matrix.iter_mut().enumerate() {
            let (at, law) = if j < 2 { (j, p) } else { (j - 2, &g[..]) };
            row[at..at + law.len()].copy_from_slice(law);
        }
        assert_eq!(det(matrix), a * a + a * b - b * b);
        [a, b]
    };
    assert_eq!(check_norm(&FORWARD), [0, 1]);
    assert_eq!(check_norm(&DUAL), [1, 3]);
    for p in [
        &[1, -1, 0, 1][..],
        &[1, 0, -1, 1],
        &[-1, 0, -1, 1],
        &[-2, 1],
        &[1, 1],
        &[1, 1, 1],
        &[1, 0, 1],
        &[1, 1, 1, 1, 1],
        &[1, -1, 1],
    ] {
        check_norm(p);
    }
    let mut phi_n = Golden([1, 0]);
    let ladder = StarLadder::new(1, 2).unwrap();
    for n in 1..=30 {
        phi_n = phi_n.checked_mul(Golden([0, 1])).unwrap();
        if n < 4 {
            continue;
        }
        let e = coxeter(n);
        assert_eq!(step(&e, &DUAL), coxeter(n + 1));
        assert_eq!(check_norm(&e), [phi_n.0[0] + 3, phi_n.0[1] + 4]);
        let mut delay = vec![0; n - 1];
        delay[0] = 1;
        delay[1] = -1;
        delay[n - 2] = 1;
        let mut rhs = mul(&delay, &quartic);
        rhs[4] -= 1;
        rhs[5] += 1;
        assert_eq!(mul(&mul(&unit, &unit), &e), rhs);
        if n >= 10 {
            let x = ladder.stretch((n - 4) as u32).unwrap();
            let f = x * x * x - x - 1.0;
            assert!((f + (x * x * x + x * x - 1.0) * x.powi(2 - n as i32)).abs() < 1e-13);
        }
    }
}

fn golden_sum(terms: impl Iterator<Item = Golden>) -> Golden {
    terms.fold(Golden::default(), |s, t| s.checked_add(t).unwrap())
}

fn golden_mul(a: &[Golden], b: &[Golden]) -> Vec<Golden> {
    (0..a.len() + b.len() - 1)
        .map(|k| {
            let low = k.saturating_sub(b.len() - 1);
            golden_sum((low..=k.min(a.len() - 1)).map(|i| a[i].checked_mul(b[k - i]).unwrap()))
        })
        .collect()
}

/// det(xI − c) over Z[φ] for the Coxeter element c = s₀s₁⋯ of the Cartan
/// matrix `a`, by Faddeev–LeVerrier. Every division is exact, and 1, φ is a
/// basis of Z[φ], so each part divides separately.
fn golden_coxeter_polynomial(a: &[Vec<Golden>]) -> Vec<Golden> {
    let n = a.len();
    let step = |w: Vec<Golden>| -> Vec<Golden> {
        (0..n).rev().fold(w, |mut w, i| {
            let pairing = golden_sum(
                a[i].iter()
                    .zip(&w)
                    .map(|(&x, &y)| x.checked_mul(y).unwrap()),
            );
            w[i] = w[i].checked_sub(pairing).unwrap();
            w
        })
    };
    let columns: Vec<Vec<Golden>> = (0..n)
        .map(|j| step((0..n).map(|i| Golden([i128::from(i == j), 0])).collect()))
        .collect();
    let times = |m: &[Vec<Golden>]| -> Vec<Vec<Golden>> {
        (0..n)
            .map(|i| {
                (0..n)
                    .map(|j| {
                        golden_sum((0..n).map(|k| columns[k][i].checked_mul(m[k][j]).unwrap()))
                    })
                    .collect()
            })
            .collect()
    };
    let mut c = vec![Golden::default(); n + 1];
    c[n] = Golden([1, 0]);
    let mut partial = vec![vec![Golden::default(); n]; n];
    for k in 1..=n {
        partial = times(&partial);
        for (i, row) in partial.iter_mut().enumerate() {
            row[i] = row[i].checked_add(c[n + 1 - k]).unwrap();
        }
        let next = times(&partial);
        let trace = golden_sum((0..n).map(|i| next[i][i]));
        let order = k as i128;
        assert!(trace.0.iter().all(|t| t % order == 0));
        c[n - k] = Golden(trace.0.map(|t| -t / order));
    }
    c
}

/// x + iy as [x, y].
type Complex = [f64; 2];
type Matrix = Vec<Vec<Complex>>;

fn complex_mul(a: Complex, b: Complex) -> Complex {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

fn complex_product(a: &Matrix, b: &Matrix) -> Matrix {
    a.iter()
        .map(|row| {
            (0..b[0].len())
                .map(|j| {
                    row.iter().zip(b).fold([0.0, 0.0], |s, (&x, other)| {
                        let t = complex_mul(x, other[j]);
                        [s[0] + t[0], s[1] + t[1]]
                    })
                })
                .collect()
        })
        .collect()
}

fn complex_near(a: &[Complex], b: &[Complex]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| (x[0] - y[0]).hypot(x[1] - y[1]) < 1e-12)
}

/// det(xI − m), lowest power first, by Faddeev–LeVerrier.
fn complex_characteristic(m: &Matrix) -> Vec<Complex> {
    let n = m.len();
    let mut c = vec![[0.0, 0.0]; n + 1];
    c[n] = [1.0, 0.0];
    let mut partial: Matrix = vec![vec![[0.0, 0.0]; n]; n];
    for k in 1..=n {
        partial = complex_product(m, &partial);
        for (i, row) in partial.iter_mut().enumerate() {
            row[i] = [row[i][0] + c[n + 1 - k][0], row[i][1] + c[n + 1 - k][1]];
        }
        let next = complex_product(m, &partial);
        let trace = (0..n).fold([0.0, 0.0], |s, i| {
            [s[0] + next[i][i][0], s[1] + next[i][i][1]]
        });
        c[n - k] = [-trace[0] / k as f64, -trace[1] / k as f64];
    }
    c
}

/// The k in 0..h where `p`, lowest power first, vanishes at e^(2πik/h).
fn unit_roots(p: &[Complex], h: usize) -> Vec<usize> {
    (0..h)
        .filter(|&k| {
            let angle = std::f64::consts::TAU * k as f64 / h as f64;
            let z = [angle.cos(), angle.sin()];
            let value = p.iter().rev().fold([0.0, 0.0], |s, c| {
                let t = complex_mul(s, z);
                [t[0] + c[0], t[1] + c[1]]
            });
            value[0].hypot(value[1]) < 1e-12
        })
        .collect()
}

#[test]
fn the_golden_rungs_split_into_the_h2_and_h4_coxeter_polynomials() {
    let (phi, conjugate, zero) = (Golden([0, 1]), Golden([1, -1]), Golden([0, 0]));
    // Cartan entries −2cos(π/m): −1 on a 3-edge, −φ on the 5-edge.
    let (two, bond, five) = (Golden([2, 0]), Golden([-1, 0]), Golden([0, -1]));
    let h2 = vec![vec![two, five], vec![five, two]];
    let h4 = vec![
        vec![two, five, zero, zero],
        vec![five, two, bond, zero],
        vec![zero, bond, two, bond],
        vec![zero, zero, bond, two],
    ];
    for (n, h, u, v, cartan, exponents) in [
        (4, 5, vec![1, 0, 1], vec![0, 1, 0], h2, vec![1, 4]),
        (
            8,
            30,
            vec![1, 0, 0, 0, 1],
            vec![0, 1, 1, 1, 0],
            h4,
            vec![1, 11, 19, 29],
        ),
    ] {
        // The rung is u² + uv − v², the norm of u + φv from Z[φ].
        let e = coxeter(n);
        let norm: Poly = mul(&u, &u)
            .iter()
            .zip(mul(&u, &v))
            .zip(mul(&v, &v))
            .map(|((a, b), c)| a + b - c)
            .collect();
        assert_eq!(norm, e);
        let half = |c: Golden| -> Vec<Golden> {
            u.iter()
                .zip(&v)
                .map(|(&a, &b)| {
                    golden_sum([Golden([a, 0]), c.checked_mul(Golden([b, 0])).unwrap()].into_iter())
                })
                .collect()
        };
        let (fold, twin) = (half(conjugate), half(phi));
        let whole: Vec<Golden> = e.iter().map(|&a| Golden([a, 0])).collect();
        assert_eq!(golden_mul(&fold, &twin), whole);
        // u + (1 − φ)v is exactly the Coxeter polynomial of H₂ or H₄.
        assert_eq!(golden_coxeter_polynomial(&cartan), fold);
        // Its roots are e^(2πik/h) for the units k ≡ ±1 mod 5, the
        // automorphisms ζ ↦ ζᵏ that fix √5; the twin takes the other units.
        let complex =
            |p: &[Golden]| -> Vec<Complex> { p.iter().map(|c| [c.value(), 0.0]).collect() };
        let units = (1..h).filter(|k| [2, 3, 5].iter().all(|p| h % p != 0 || k % p != 0));
        let (fixed, moved): (Vec<usize>, Vec<usize>) =
            units.partition(|k| k % 5 == 1 || k % 5 == 4);
        assert_eq!(fixed, exponents);
        assert_eq!(unit_roots(&complex(&fold), h), fixed);
        assert_eq!(unit_roots(&complex(&twin), h), moved);
    }
}

#[test]
fn the_period_twelve_and_thirty_rungs_are_eisenstein_norms_of_the_plastic_pair() {
    // N(a + ωb) = a² − ab + b² for ω = e^(2πi/3).
    let norm = |a: &[i128], b: &[i128]| -> Poly {
        mul(a, a)
            .iter()
            .zip(mul(a, b))
            .zip(mul(b, b))
            .map(|((x, y), z)| x - y + z)
            .collect()
    };
    let x_forward = mul(&[0, 1], &FORWARD);
    let minus_dual = [1, 0, -1, -1, 0];
    let forward_less_dual: Poly = FORWARD.iter().zip(DUAL).map(|(f, r)| f - r).collect();
    // E₆ = F² − FR + R², the norm of the monic F + ω(F − R).
    assert_eq!(norm(&FORWARD, &DUAL), coxeter(6));
    assert_eq!(norm(&FORWARD, &forward_less_dual), coxeter(6));
    // E₈ = x²F² + xFR + R², the norm of xF − ωR.
    assert_eq!(norm(&x_forward, &minus_dual), coxeter(8));
    // The third quadratic subfield of the 30th roots, Q(√−15), with
    // integral generator (1 + √−15)/2: E₈ = a² + ab + 4b².
    let (a, b) = ([1, 1, -2, 0, 1], [0, -1, 0, 1, 0]);
    let fifteen: Poly = mul(&a, &a)
        .iter()
        .zip(mul(&a, &b))
        .zip(mul(&b, &b))
        .map(|((x, y), z)| x + y + 4 * z)
        .collect();
    assert_eq!(fifteen, coxeter(8));

    // Read ω as J = C^(h/3), the tick's own cube root of unity: J² + J + I = 0,
    // so J makes the lattice an Eisenstein module. E₆ divides F + x⁴(F − R)
    // and E₈ divides xF − x¹⁰R, so C satisfies its half.
    let remainder = |mut p: Poly, m: &[i128]| -> Poly {
        while p.len() >= m.len() {
            let lead = p.pop().unwrap();
            let shift = p.len() + 1 - m.len();
            for (a, b) in p[shift..].iter_mut().zip(m) {
                *a -= lead * b;
            }
        }
        p
    };
    let mut sixth = mul(&[0, 0, 0, 0, 1], &forward_less_dual);
    for (a, b) in sixth.iter_mut().zip(FORWARD) {
        *a += b;
    }
    let mut eighth = mul(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -1], &DUAL);
    for (a, b) in eighth.iter_mut().zip(&x_forward) {
        *a += b;
    }
    assert!(remainder(sixth, &coxeter(6)).iter().all(|&a| a == 0));
    assert!(remainder(eighth, &coxeter(8)).iter().all(|&a| a == 0));
    let cube = |h: usize| -> Poly { (0..=2 * h).map(|i| i128::from(i % h == 0)).collect() };
    assert!(remainder(cube(4), &coxeter(6)).iter().all(|&a| a == 0));
    assert!(remainder(cube(10), &coxeter(8)).iter().all(|&a| a == 0));

    let omega: Complex = [-0.5, 3f64.sqrt() / 2.0];
    let half = |a: &[i128], b: &[i128]| -> Vec<Complex> {
        a.iter()
            .zip(b)
            .map(|(&x, &y)| [x as f64 + y as f64 * omega[0], y as f64 * omega[1]])
            .collect()
    };
    let hessian = half(&FORWARD, &forward_less_dual);
    let witting = half(&x_forward, &minus_dual);
    assert_eq!(unit_roots(&hessian, 12), [1, 4, 7]);
    assert_eq!(unit_roots(&witting, 30), [1, 7, 13, 19]);
    check_eisenstein_group(&hessian, omega, 648);
    check_eisenstein_group(&witting, omega, 155_520);
}

fn check_eisenstein_group(law: &[Complex], omega: Complex, order: usize) {
    // Order-3 reflections v ↦ v − (1 − ω)⟨v, a⟩a in unit roots a with
    // ⟨aᵢ, aᵢ₊₁⟩ = 1/√3 realize 3[3]3[3]3, the Hessian group G₂₅, and
    // 3[3]3[3]3[3]3, the Witting group G₃₂. Each Coxeter element's
    // characteristic polynomial is the Eisenstein half of the rung.
    let n = law.len() - 1;
    let mut roots = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let gram = match i - j {
                0 => 1.0,
                1 => 3f64.sqrt().recip(),
                _ => 0.0,
            };
            let s = gram - (0..j).map(|k| roots[i][k] * roots[j][k]).sum::<f64>();
            roots[i][j] = if i == j { s.sqrt() } else { s / roots[j][j] };
        }
    }
    let identity: Matrix = (0..n)
        .map(|i| (0..n).map(|j| [f64::from(u8::from(i == j)), 0.0]).collect())
        .collect();
    let reflections: Vec<Matrix> = roots
        .iter()
        .map(|a| {
            (0..n)
                .map(|i| {
                    (0..n)
                        .map(|j| {
                            let t = a[i] * a[j];
                            [identity[i][j][0] - (1.0 - omega[0]) * t, omega[1] * t]
                        })
                        .collect()
                })
                .collect()
        })
        .collect();
    let near = |a: &Matrix, b: &Matrix| complex_near(&a.concat(), &b.concat());
    for (i, r) in reflections.iter().enumerate() {
        assert!(near(&complex_product(&complex_product(r, r), r), &identity));
        for (j, s) in reflections.iter().enumerate().skip(i + 1) {
            let (rs, sr) = (complex_product(r, s), complex_product(s, r));
            if j == i + 1 {
                assert!(near(&complex_product(&rs, r), &complex_product(&sr, s)));
            } else {
                assert!(near(&rs, &sr));
            }
        }
    }
    let tick = reflections[1..]
        .iter()
        .fold(reflections[0].clone(), |c, r| complex_product(&c, r));
    assert!(complex_near(&complex_characteristic(&tick), law));
    // The generated group has the Shephard–Todd order.
    let key = |m: &Matrix| -> Vec<i64> {
        m.iter()
            .flatten()
            .flat_map(|z| z.map(|x| (x * 1e6).round() as i64))
            .collect()
    };
    let mut seen = std::collections::HashSet::from([key(&identity)]);
    let mut queue = std::collections::VecDeque::from([identity]);
    while let Some(g) = queue.pop_front() {
        for r in &reflections {
            let next = complex_product(&g, r);
            if seen.insert(key(&next)) {
                queue.push_back(next);
            }
        }
    }
    assert_eq!(seen.len(), order);
}

#[test]
fn salem_orientation_matches_the_plastic_discriminant_at_rank_32() {
    let plastic = morph::experimental::unified::ExactTurn::new(0, -1).unwrap();
    for n in (4..=40).step_by(2) {
        let t = trace(&coxeter(n));
        let square = scaled(&t, 2, 1) * scaled(&t, -2, 1);
        // On a reciprocal pair det(C² − I) contributes −(z − 1/z)².
        let c = coxeter_element(&cartan(n));
        let mut diff = product(&c, &c);
        for (i, row) in diff.iter_mut().enumerate() {
            row[i] -= 1;
        }
        let sign = if n % 4 == 0 { 1 } else { -1 };
        assert_eq!(square, sign * det(diff));
        assert_eq!(square == plastic.discriminant(), n == 32);
    }

    // Compare Frobenius parity on the Salem roots with a direct cubic scan.
    let law = coxeter(32);
    assert_eq!(factor_degrees(&law, 23), None);
    let mut seen = [false; 4];
    for p in (3..100).step_by(2).filter(|&p| (2..p).all(|d| p % d != 0)) {
        let Some(degrees) = factor_degrees(&law, p) else {
            continue;
        };
        let roots = (0..p).filter(|&x| (x * x * x - x - 1) % p == 0).count();
        assert_eq!(degrees.len() % 2 == 1, roots == 1, "p = {p}");
        seen[roots] = true;
    }
    assert_eq!(seen, [true, true, false, true]);
}

#[test]
fn salem_orientation_ideals_separate_return_from_drift() {
    // In P with basis 2, w−2, P² has even first coordinate, P P̄ even second.
    let a = [1, 1, 1, 1, 0, 0, 0, 0];
    let b = [-2, -1, 0, 0, 1, 1, 1, 0];
    assert_eq!(dot(&a, &b), -3);
    for (step, drift) in [(a, false), (b, true)] {
        // Reflect in m+d+(|d|²/2−1)δ in coordinates (m, E₈, δ).
        let reflect = |mut x: [i128; 10], d: &[i128; 8]| {
            let h = dot(d, d) / 2 - 1;
            let pairing = dot(&x[1..9], d) - x[0] * h - x[9];
            x[0] -= pairing;
            for (v, y) in x[1..9].iter_mut().zip(d) {
                *v -= pairing * y;
            }
            x[9] -= pairing * h;
            x
        };
        let lap = |x| reflect(reflect(x, &step), &[0; 8]);
        let root = [1, 0, 0, 0, 0, 0, 0, 0, 0, -1];
        let mut contact = [2; 10];
        contact[1..9].copy_from_slice(&step);
        if drift {
            assert_eq!(lap(contact), contact);
            assert_eq!(lap(root), std::array::from_fn(|i| root[i] + 2 * contact[i]));
        } else {
            assert_eq!(lap(root), root.map(|x| -x));
            assert_eq!(lap(lap(root)), root);
        }
    }
}

#[test]
fn salem_orientation_shortest_lines_at_a_deadline_and_after_restart() {
    // Cancel P P̄, then read P^j (or its conjugate) independently of the class
    // cycle. Modulo 2^|j|, w²−w+6 has one lift of each root 0,1 mod 2.
    // Evaluation at the chosen lift kills the ideal power and has its index.
    // Store twice x+yw as [2x+y,y] in the basis 1, i√23.
    let inner = |[x, y]: [i64; 2], [a, b]: [i64; 2]| x * a + 23 * y * b;
    let cross = |[x, y]: [i64; 2], [a, b]: [i64; 2]| x * b - y * a;
    let shortest = |j: i32| {
        let m = 1_i64 << j.unsigned_abs();
        let mut w = i64::from(j < 0);
        for bit in 1..j.unsigned_abs() {
            // The derivative is odd, so toggling this bit toggles the residue bit.
            w += (w * w - w + 6) & (1 << bit);
        }
        let mut best = [2 * m, 0];
        for y in 1.. {
            if 23 * y * y > inner(best, best) {
                break;
            }
            // x ≡ −yw mod m; minimize |2x+y| on this row.
            let v = [((1 - 2 * w) * y + m).rem_euclid(2 * m) - m, y];
            if inner(v, v) < inner(best, best) {
                best = v;
            }
        }
        best
    };
    let lines: [_; 29] = std::array::from_fn(|i| shortest(i as i32 - 14));
    let line = |j: i32| lines[(j + 14) as usize];
    assert_eq!(cross(line(2), line(4)), 0);
    for (i, three) in lines.windows(3).enumerate() {
        // Starts one excess apart are stationary or differ by exactly −θ.
        // A fixed +θ/2 offset therefore keeps them θ/2 apart after any net move.
        let moved = |a, b| {
            let turn = cross(a, b);
            if turn != 0 {
                assert_eq!(3 * turn, -inner(a, b));
            }
            turn != 0
        };
        let j = i as i32 - 14;
        let changes = [moved(three[0], three[1]), moved(three[1], three[2])];
        assert_eq!(changes, [j.rem_euclid(3) == 1, j % 3 == 0], "j={j}");
    }

    // On the upper semicircle compare each gap to 60° without rounding.
    let small = |a, b| {
        let d = inner(a, b);
        d >= 0 && 4 * d * d >= inner(a, a) * inner(b, b)
    };
    let mut points = Vec::new();
    for (n, stride, enough) in [
        (5_i32, 1, false),
        (6, 1, true),
        (13, 2, false),
        (14, 2, true),
    ] {
        for r in 0..3 {
            points.clear();
            let choices = (-n..=n).step_by(stride).filter(|j| j.rem_euclid(3) == r);
            points.extend(choices.map(line));
            points.sort_unstable_by(|&a, &b| 0.cmp(&cross(a, b)));
            points.push(points[0].map(|x| -x));
            let covers = points.windows(2).all(|p| small(p[0], p[1]));
            assert_eq!(covers, enough || r != 0, "N={n}, class={r}");
            if n == 14 {
                // cos(3α − π) = 1001/1024. Both closest gaps attain it.
                let closest = points
                    .windows(2)
                    .filter(|p| {
                        let [a, b] = [p[0], p[1]];
                        let lhs = (1024 * inner(a, b)).pow(2);
                        let rhs = 1001_i64.pow(2) * inner(a, a) * inner(b, b);
                        assert!(lhs <= rhs);
                        lhs == rhs
                    })
                    .count();
                assert_eq!(closest, 2);
                points.push(points[1].map(|x| -x));
                assert!(points.windows(3).all(|p| !small(p[0], p[2])));
            }
        }
    }
}

#[test]
fn no_even_salem_rung_through_sixty_is_a_norm_from_a_quadratic_field() {
    // For a quadratic norm, a ramified prime identifies the two monic
    // halves, so its reduction is not squarefree. At a split prime the
    // degrees group into equal halves; at an inert prime they are all even.
    // Φ₅ is a known golden norm: exercise each reduction independently.
    let pentagon = coxeter(4);
    assert_eq!(factor_degrees(&pentagon, 5), None); // ramified
    assert_eq!(factor_degrees(&pentagon, 11), Some(vec![1; 4])); // split
    assert_eq!(factor_degrees(&pentagon, 2), Some(vec![4])); // inert
    let primes: Vec<i128> = (2..100).filter(|&p| (2..p).all(|d| p % d != 0)).collect();
    let certified = |n: usize| {
        primes.iter().any(|&p| {
            factor_degrees(&coxeter(n), p).is_some_and(|degrees| {
                let sums = degrees.iter().fold(1u64, |s, &k| s | (s << k));
                degrees.iter().any(|k| k % 2 == 1) && (sums >> (n / 2)) & 1 == 0
            })
        })
    };
    for n in (10..=60).step_by(2) {
        assert!(certified(n), "E_{n}");
    }
    // E₁₀ modulo 47 has degrees 1, 1, 2, 6: no group sums to 5.
    assert_eq!(factor_degrees(&coxeter(10), 47), Some(vec![1, 1, 2, 6]));
    // The norms E₄, E₆ and E₈ admit no certificate, as they must not.
    for n in [4, 6, 8] {
        assert!(!certified(n), "E_{n}");
    }
}
/// `a` modulo `p` in 0..p, with high zeros trimmed.
fn reduced(mut a: Poly, p: i128) -> Poly {
    for x in &mut a {
        *x = x.rem_euclid(p);
    }
    while a.last() == Some(&0) {
        a.pop();
    }
    a
}

/// Quotient and remainder of `a` by `b` modulo the prime `p`.
pub(super) fn divide_mod(a: &[i128], b: &[i128], p: i128) -> (Poly, Poly) {
    let (mut r, b) = (reduced(a.to_vec(), p), reduced(b.to_vec(), p));
    let inverse = (2..p).fold(1, |s, _| s * b[b.len() - 1] % p);
    let mut q = vec![0; (r.len() + 1).saturating_sub(b.len())];
    while r.len() >= b.len() {
        let shift = r.len() - b.len();
        let c = r[r.len() - 1] * inverse % p;
        q[shift] = c;
        for (x, y) in r[shift..].iter_mut().zip(&b) {
            *x -= c * y;
        }
        r = reduced(r, p);
    }
    (reduced(q, p), r)
}

pub(super) fn gcd_mod(a: &[i128], b: &[i128], p: i128) -> Poly {
    let (mut a, mut b) = (reduced(a.to_vec(), p), reduced(b.to_vec(), p));
    while !b.is_empty() {
        let r = divide_mod(&a, &b, p).1;
        a = b;
        b = r;
    }
    a
}

/// The degrees of the irreducible factors of the monic `f` modulo the prime
/// `p`, by distinct-degree factorization, or `None` when f has a repeated
/// factor there.
fn factor_degrees(f: &[i128], p: i128) -> Option<Vec<usize>> {
    let derivative: Poly = f
        .iter()
        .enumerate()
        .skip(1)
        .map(|(i, c)| i as i128 * c)
        .collect();
    if gcd_mod(f, &derivative, p).len() > 1 {
        return None;
    }
    let mut f = reduced(f.to_vec(), p);
    let (mut power, mut degrees) = (vec![0, 1], vec![]);
    for k in 1.. {
        let degree = f.len() - 1;
        if degree < 2 * k {
            if degree > 0 {
                degrees.push(degree);
            }
            break;
        }
        // power = x^(p^k) mod f.
        let (mut result, mut base, mut e) = (vec![1], power.clone(), p);
        while e > 0 {
            if e & 1 == 1 {
                result = divide_mod(&mul(&result, &base), &f, p).1;
            }
            base = divide_mod(&mul(&base, &base), &f, p).1;
            e >>= 1;
        }
        power = result;
        let mut shifted = power.clone();
        shifted.resize(shifted.len().max(2), 0);
        shifted[1] -= 1;
        let common = gcd_mod(&f, &shifted, p);
        if common.len() > 1 {
            degrees.extend(std::iter::repeat_n(k, (common.len() - 1) / k));
            f = divide_mod(&f, &common, p).0;
            power = divide_mod(&power, &f, p).1;
        }
    }
    Some(degrees)
}

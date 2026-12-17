use super::{
    DUAL, E8_NODES, FORWARD, NULL_ROOT, Poly, apply, cartan, complement_gram, coxeter,
    coxeter_element, det, dot, product, split_coordinates, trace,
};

#[test]
fn lattice_ladder_even_unimodular_rung_and_primitive_null_line() {
    let g = cartan(10);
    for (i, row) in g.iter().enumerate() {
        assert_eq!(row[i] % 2, 0);
        assert!(row.iter().enumerate().all(|(j, &v)| v == g[j][i]));
    }
    assert_eq!(det(g), -1);
    let x = std::array::from_fn::<_, 25, _>(|i| i as i32);
    let t = 70;
    assert_eq!(x.iter().sum::<i32>() - t, 230); // even signed sum
    assert_eq!(x.iter().map(|v| v * v).sum::<i32>(), t * t);
    assert_eq!(x[1] - x[0], 1); // pairing with the lattice root e₁ − e₀
}

#[test]
fn rank_ten_has_one_ideal_vertex_with_eight_dimensional_link() {
    let a = cartan(10);
    let block = |kept: &[usize]| -> Vec<Poly> {
        kept.iter()
            .map(|&i| kept.iter().map(|&j| a[i][j]).collect())
            .collect()
    };
    let mut affine = Vec::new();
    for (omitted, expected) in [4, 18, 42, 30, 20, 12, 6, 2, 0, 10].into_iter().enumerate() {
        let kept: Vec<_> = (0..10).filter(|&i| i != omitted).collect();
        // By Sylvester, the first eight pivots are positive. The ninth
        // has the sign of the full minor: finite, affine, or Lorentzian.
        for order in 1..9 {
            assert!(det(block(&kept[..order])) > 0, "{omitted}, {order}");
        }
        let determinant = det(block(&kept));
        assert_eq!(determinant, expected, "deleted node {omitted}");
        if determinant == 0 {
            affine.push(omitted);
            assert_eq!(block(&kept), cartan(9));
        }
    }
    assert_eq!(affine, [8]);

    let normal: Poly = apply(&a, &NULL_ROOT);
    assert_eq!(normal, [0, 0, 0, 0, 0, 0, 0, 0, -1, 0]);
    assert_eq!(dot(&normal, &NULL_ROOT), 0);
    // Coefficient one at node 7 makes quotienting by the null root an
    // integral elimination. The retained roots form the Gram of E8.
    assert_eq!(NULL_ROOT[7], 1);
    let link = block(&[0, 1, 2, 3, 4, 5, 6, 9]);
    assert_eq!(link, cartan(8));
    assert_eq!(det(link), 1);
}

type Lift = [i128; 10];

// For D = 10, readings from the lifted midpoint and infinity straddle ±1/√5.
fn check_contact_axis(
    midpoint: Lift,
    position: impl Fn(Lift) -> (i128, i128),
    step: impl Fn(i128, Lift) -> Lift,
) {
    for direction in [-1, 1] {
        let (mut inner, mut outer) = (midpoint, NULL_ROOT);
        for _ in 0..4 {
            inner = step(direction, inner);
            outer = step(direction, outer);
            let (i, u) = position(inner);
            let (j, v) = position(outer);
            assert!(u > 0 && v > 0 && direction * i > 0 && direction * j > 0);
            assert!(5 * i * i < u * u && 5 * j * j > v * v);
            assert_eq!(5 * i * j, u * v);
        }
    }
}

#[test]
fn lattice_spheres_return_or_drift_at_a_shared_contact() {
    // Work on full lifts in the native simple roots, not in the inverted chart.
    let gram = cartan(10);
    let pair = |x: Lift, y: Lift| {
        gram.iter()
            .zip(x)
            .map(|(row, k)| k * dot(row, &y))
            .sum::<i128>()
    };
    let axis = |j| -> Lift { core::array::from_fn(|i| i128::from(i == j)) };
    let add = |x: Lift, k: i128, y: Lift| core::array::from_fn(|i| x[i] + k * y[i]);
    let root = |c: Lift| add(add(axis(8), 1, c), pair(c, c) / 2, NULL_ROOT);
    let reflect = |x: Lift, r: Lift| add(x, -pair(x, r), r);
    let [a, b, c, d] = [0, 2, 4, 6].map(axis);
    let zero = [0; 10];
    let tip = root(zero);
    let ab = add(a, 1, b);
    let abc = add(ab, 1, c);
    let twice_p = add(abc, 1, d);
    let lap = |x, v| reflect(reflect(x, tip), root(v));
    assert_eq!(lap(NULL_ROOT, a), add(tip, 1, NULL_ROOT));
    assert_eq!(lap(lap(NULL_ROOT, a), a), add(root(a), 1, NULL_ROOT));
    for (v, order) in [(a, 3), (ab, 2), (abc, 3)] {
        assert_ne!(lap(NULL_ROOT, v), NULL_ROOT);
        for x in (0..10).map(axis) {
            assert_eq!((0..order).fold(x, |y, _| lap(y, v)), x);
        }
    }
    let far = add(ab, 1, a);
    let once = lap(tip, far);
    assert_ne!(once, tip);
    assert_eq!(lap(once, far), add(add(zero, 7, once), -1, tip));

    let midpoint = add(add(add(zero, 4, tip), 9, NULL_ROOT), 2, far);
    let position = |x: Lift| (pair(x, far) - 5 * x[8], 5 * x[8]);
    check_contact_axis(midpoint, position, |direction, x| {
        if direction > 0 {
            lap(x, far)
        } else {
            reflect(reflect(x, root(far)), tip)
        }
    });

    // A doubled root and a primitive gap of square eight both give tangency.
    for (gap, divisor) in [(add(a, 1, a), 2), (twice_p, 1)] {
        let contact = add(tip, 1, root(gap));
        assert_eq!(contact[8], 2);
        assert_eq!(pair(contact, contact), 0);
        assert_eq!(lap(contact, gap), contact);
        assert_eq!(contact.iter().all(|x| x % 2 == 0), divisor == 2);
    }

    let block = |x, midpoint2: Lift, step: Lift| {
        let endpoint = |k| {
            add(midpoint2, k, step).map(|n| {
                assert_eq!(n % 2, 0);
                n / 2
            })
        };
        reflect(reflect(x, root(endpoint(-1))), root(endpoint(1)))
    };
    // Same axis and midpoint a/2. Hide the scale: both snapshots have
    // P/Q = 2205/2209, but the next infinity image separates their clocks.
    let half_a = add(add(add(zero, 4, tip), 5, NULL_ROOT), 2, a);
    let offset = |x: Lift| (pair(x, a) - x[8], x[8]);
    for (width, laps) in [(3, 2), (7, 1)] {
        let step = |x| block(x, a, a.map(|k| width * k));
        let advance = |x| (0..laps).fold(x, |y, _| step(y));
        let outside = advance(NULL_ROOT);
        let (p, u) = offset(advance(half_a));
        let (q, v) = offset(outside);
        let (next, z) = offset(step(outside));
        assert!(p > 0 && q > 0 && next > 0 && u > 0 && v > 0 && z > 0);
        assert_eq!(2209 * p * v, 2205 * q * u);
        // Recover (D/2 - 2)² from K = x/y and the common P/Q.
        let (x, y) = (next * v, q * z);
        let denominator = 2209 * x * x - 2205 * y * y;
        assert!(denominator > 0);
        assert_eq!(
            (2209 * x - 2205 * y).pow(2),
            (width * width - 2).pow(2) * denominator
        );
    }
    // At contact the midpoint stays still, but the outer distance dates the lap.
    let mut outside = NULL_ROOT;
    for n in 1..=4 {
        outside = block(outside, zero, a.map(|k| 2 * k));
        assert!(outside[8] > 0);
        assert_eq!(n * pair(outside, a), outside[8]);
    }

    let s = axis(1);
    let t = add(a, 1, s);
    let cd = add(c, 1, d);
    let difference = add(c, -1, d);
    let minus_ab = ab.map(|n| -n);
    let four = [
        twice_p,
        add(ab, -1, cd),
        add(minus_ab, 1, difference),
        add(minus_ab, -1, difference),
    ];
    for x in (0..10).map(axis) {
        let first = block(x, zero, a.map(|n| 2 * n));
        let second = block(first, zero, s.map(|n| 2 * n));
        assert_eq!(block(second, zero, t.map(|n| -2 * n)), x);
        assert_eq!(four.into_iter().fold(x, |y, v| block(y, twice_p, v)), x);
    }
    let moved = [a, s, t]
        .into_iter()
        .fold(NULL_ROOT, |x, r| block(x, zero, r.map(|n| 2 * n)));
    assert_eq!(
        reflect(moved, tip),
        add(root(t.map(|n| 4 * n)), 1, NULL_ROOT)
    );
}

#[test]
fn the_golden_tone_reads_unity_on_the_rank_ten_cusp() {
    let a = cartan(10);
    // The E8 face tick: the marked reflections in the face nodes, each
    // subtracting (Aw)ᵢ from wᵢ. Reversing the order inverts it.
    let reflect = |w: Poly, i: usize| -> Poly {
        let mut w = w;
        w[i] -= dot(&a[i], &w);
        w
    };
    let tick = |w: &[i128]| {
        E8_NODES
            .iter()
            .rev()
            .fold(w.to_vec(), |w, &i| reflect(w, i))
    };
    let untick = |w: &[i128]| E8_NODES.iter().fold(w.to_vec(), |w, &i| reflect(w, i));
    // The ten-beat golden tone L = T + T⁻¹ with T = C₈³.
    let tone = |w: &[i128]| -> Poly {
        let up = tick(&tick(&tick(w)));
        let down = untick(&untick(&untick(w)));
        up.iter().zip(&down).map(|(x, y)| x + y).collect()
    };
    assert_eq!(tick(&NULL_ROOT), NULL_ROOT);
    let doubled: Poly = NULL_ROOT.iter().map(|x| 2 * x).collect();
    assert_eq!(tone(&NULL_ROOT), doubled);
    for &k in &E8_NODES {
        let e: Poly = (0..10).map(|i| i128::from(i == k)).collect();
        let once = tone(&e);
        let golden: Poly = once.iter().zip(&e).map(|(x, y)| x + y).collect();
        assert_eq!(tone(&once), golden, "node {k}");
    }
}

#[test]
fn joined_e8_ends_leave_an_exhibited_hyperbolic_plane() {
    // Marked E₈ blocks (chain 0..=6, branch 7 on node 2; long tip 6) joined
    // through two new nodes a–b. Each block is unimodular, so it splits off;
    // what remains of a and b is an even unimodular indefinite plane, U.
    let joined = |ends: usize, tips_on_a: &[usize]| -> Vec<Poly> {
        let n = 8 * ends + 2;
        let (a, b) = (n - 2, n - 1);
        let mut m = vec![vec![0; n]; n];
        let e8 = cartan(8);
        for block in 0..ends {
            for i in 0..8 {
                for j in 0..8 {
                    m[8 * block + i][8 * block + j] = e8[i][j];
                }
            }
        }
        m[a][a] = 2;
        m[b][b] = 2;
        for block in 0..ends {
            let (tip, bridge) = (
                8 * block + 6,
                if tips_on_a.contains(&block) { a } else { b },
            );
            m[tip][bridge] = -1;
            m[bridge][tip] = -1;
        }
        m[a][b] = -1;
        m[b][a] = -1;
        m
    };
    // Two ends, one on each bridge node: E₈² ⊕ U = II₁₇,₁, both bridge
    // vectors null.
    let two = joined(2, &[0]);
    assert_eq!(
        complement_gram(&two, &(0..16).collect::<Vec<_>>()),
        [[0, -1], [-1, 0]]
    );
    assert_eq!(det(two), -1);
    // Three ends, two on a and one on b: E₈³ ⊕ U = II₂₅,₁. The plane is even
    // with determinant −1, hence U, and b's remainder is a null vector.
    let three = joined(3, &[0, 1]);
    assert_eq!(
        complement_gram(&three, &(0..24).collect::<Vec<_>>()),
        [[-2, -1], [-1, 0]]
    );
    assert_eq!(det(three), -1);
}

#[test]
fn up_or_down_is_the_value_at_unity() {
    use morph::experimental::star::{Regime, StarLadder};
    let at = |p: &[i128], x: i128| p.iter().rev().fold(0, |acc, &c| acc * x + c);
    let slope = |p: &[i128]| (0..p.len()).map(|i| i as i128 * p[i]).sum::<i128>();
    let blend = |n: usize| {
        let mut b = vec![0; n + 4];
        for (i, (f, r)) in FORWARD.into_iter().zip(DUAL).enumerate() {
            b[n + i] += f;
            b[i] += r;
        }
        b
    };
    let ladder = StarLadder::new(1, 2).unwrap();
    // (x³⁶⁰ − 1)² holds every root of unity a finite or affine rung can carry:
    // 360 is a multiple of the Coxeter numbers 5, 8, 12, 18 and 30.
    let mut unity_power = vec![0_i128; 721];
    (unity_power[0], unity_power[360], unity_power[720]) = (1, -2, 1);
    let divides = |f: &[i128], g: &[i128]| {
        let mut r = g.to_vec();
        let d = f.len() - 1;
        for k in (0..=r.len() - 1 - d).rev() {
            let lead = r[k + d];
            for (i, &c) in f.iter().enumerate() {
                r[k + i] -= lead * c;
            }
        }
        r.iter().all(|&x| x == 0)
    };
    for n in 3..=40 {
        let e = coxeter(n);
        let value = 9 - n as i128;
        // B = x^(n−2)F + R vanishes at 1 with slope 7 − (n − 2), and moving
        // up one rung is always B_(m+1) − x·B_m = (1 − x)R.
        let (b, next) = (blend(n - 2), blend(n - 1));
        assert_eq!((at(&b, 1), slope(&b)), (0, value), "E_{n}");
        let mut step = next.clone();
        for (i, c) in b.iter().enumerate() {
            step[i + 1] -= c;
        }
        let mut expected = vec![0; step.len()];
        for (i, r) in DUAL.into_iter().enumerate() {
            expected[i] += r;
            expected[i + 1] -= r;
        }
        assert_eq!(step, expected, "E_{n}");
        assert_eq!(at(&e, 1), value, "E_{n}");
        assert_eq!(det(cartan(n)), value, "E_{n}");
        if n >= 4 {
            assert_eq!(i128::from(ladder.unity(n as u32 - 4)), value, "E_{n}");
        }
        // Constant term ±1: the roots multiply to a unit, so the radius is
        // never below 1. Down or locked: every root is a root of unity.
        // Up: negative at 1 and monic, so a real root lies above 1 (long
        // division by a Salem law would overflow, so the sign is the proof).
        assert_eq!(e[0].abs(), 1);
        assert!(value < 0 || divides(&e, &unity_power), "E_{n}");
        if n >= 4 {
            let regime = ladder.regime(n as u32 - 4);
            let read = [Regime::Grows, Regime::Balances, Regime::Rotates];
            assert_eq!(regime, read[(value.signum() + 1) as usize], "E_{n}");
        }
    }
}

#[test]
fn the_first_salem_rung_couples_an_e8_block_to_a_hyperbolic_plane() {
    let a = cartan(10);
    let c = coxeter_element(&a);
    let unit = |k: usize| -> Poly { (0..10).map(|i| i128::from(i == k)).collect() };
    let delta = NULL_ROOT.to_vec();
    let lifted: Poly = delta.iter().zip(unit(8)).map(|(x, y)| x + y).collect();
    let basis: Vec<Poly> = E8_NODES
        .iter()
        .map(|&k| unit(k))
        .chain([delta, lifted])
        .collect();
    assert_eq!(det(basis.clone()).abs(), 1);
    let pair = |u: &[i128], w: &[i128]| dot(u, &apply(&a, w));
    // In this integer basis the kept form is E₈ ⊕ U: the E₈ Cartan matrix and
    // the hyperbolic plane (0 −1; −1 0), with nothing between them.
    for (i, u) in basis.iter().enumerate() {
        for (j, w) in basis.iter().enumerate() {
            let expected = match (i < 8, j < 8) {
                (true, true) => a[E8_NODES[i]][E8_NODES[j]],
                (false, false) => -i128::from(i != j),
                _ => 0,
            };
            assert_eq!(pair(u, w), expected, "({i}, {j})");
        }
    }
    for k in 0..10 {
        let x = split_coordinates(&unit(k));
        let back: Poly = (0..10)
            .map(|i| x.iter().zip(&basis).map(|(c, b)| c * b[i]).sum())
            .collect();
        assert_eq!(back, unit(k));
    }
    // The tick's columns in that basis. Only α₆, next to the node that leaves
    // E₈, leaks into the plane (onto δ); δ returns −(1, 3, 5, 4, 3, 2, 1, 3)
    // to the E₈ block, and δ + α₈ goes to δ.
    let columns: Vec<Poly> = basis
        .iter()
        .map(|b| split_coordinates(&apply(&c, b)))
        .collect();
    for (j, column) in columns[..8].iter().enumerate() {
        assert_eq!(column[8..], [i128::from(j == 6), 0], "α column {j}");
    }
    assert_eq!(columns[8], [-1, -3, -5, -4, -3, -2, -1, -3, 1, 1]);
    assert_eq!(columns[9], [0, 0, 0, 0, 0, 0, 0, 0, 1, 0]);
}

type Projectors = Vec<Vec<Vec<f64>>>;

fn salem_projectors(a: &[Poly], c: &[Poly], cf: &[Vec<f64>]) -> (f64, Projectors) {
    let n = a.len();
    // C⁻¹ = s₉⋯s₀: the same reflections in the other order.
    let back = |w: Poly| -> Poly {
        (0..n).fold(w, |mut w, i| {
            w[i] -= a[i].iter().zip(&w).map(|(x, y)| x * y).sum::<i128>();
            w
        })
    };
    let inverse_columns: Vec<Poly> = (0..n)
        .map(|j| back((0..n).map(|i| i128::from(i == j)).collect()))
        .collect();
    for (j, column) in inverse_columns.iter().enumerate() {
        let unit: Poly = (0..n).map(|i| i128::from(i == j)).collect();
        assert_eq!(apply(c, column), unit);
    }
    // S = C + C⁻¹ is self-adjoint for the kept form. Its eigenvalues are the
    // roots of Lehmer's trace quintic: four in (−2, 2), one rotating plane
    // each, and y₀ = λ + 1/λ for the Salem plane.
    let s: Vec<Vec<f64>> = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| cf[i][j] + inverse_columns[j][i] as f64)
                .collect()
        })
        .collect();
    let t = trace(&coxeter(10));
    let at = |y: f64| t.iter().rev().fold(0.0, |acc, &k| acc * y + k as f64);
    let mut ys = vec![];
    for p in -2500..2500 {
        let (mut lo, mut hi) = (f64::from(p) / 1000.0, f64::from(p + 1) / 1000.0);
        if (at(lo) > 0.0) == (at(hi) > 0.0) {
            continue;
        }
        for _ in 0..60 {
            let mid = (lo + hi) / 2.0;
            if (at(mid) > 0.0) == (at(lo) > 0.0) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        ys.push((lo + hi) / 2.0);
    }
    assert_eq!(ys.len(), 5);
    assert!(ys[..4].iter().all(|y| y.abs() < 2.0) && ys[4] > 2.0);
    let lambda = (ys[4] + (ys[4] * ys[4] - 4.0).sqrt()) / 2.0;
    assert!((lambda - 1.176_280_818_259_917).abs() < 1e-12);
    // Spectral projectors Pⱼ = Π_{k≠j} (S − y_k)/(yⱼ − y_k): the Salem plane
    // is j = 4. Each is a polynomial in C, so the tick commutes with it.
    let projectors = (0..5)
        .map(|j| {
            (0..5).filter(|&k| k != j).fold(
                (0..n)
                    .map(|r| (0..n).map(|q| f64::from(u8::from(r == q))).collect())
                    .collect(),
                |m: Vec<Vec<f64>>, k| {
                    (0..n)
                        .map(|r| {
                            (0..n)
                                .map(|q| {
                                    (0..n)
                                        .map(|i| {
                                            let shifted =
                                                s[i][q] - if i == q { ys[k] } else { 0.0 };
                                            m[r][i] * shifted
                                        })
                                        .sum::<f64>()
                                        / (ys[j] - ys[k])
                                })
                                .collect()
                        })
                        .collect()
                },
            )
        })
        .collect();
    (lambda, projectors)
}

#[test]
fn the_first_salem_rung_keeps_an_up_down_label_and_its_planes_but_not_the_e8_block() {
    let n = 10;
    let a = cartan(n);
    let c = coxeter_element(&a);
    let float = |m: &[Poly]| -> Vec<Vec<f64>> {
        m.iter()
            .map(|row| row.iter().map(|&x| x as f64).collect())
            .collect()
    };
    let (cf, af) = (float(&c), float(&a));
    let (lambda, projectors) = salem_projectors(&a, &c, &cf);
    let image = |m: &[Vec<f64>], v: &[f64]| -> Vec<f64> {
        m.iter()
            .map(|row| row.iter().zip(v).map(|(x, y)| x * y).sum())
            .collect()
    };
    let form = |u: &[f64], w: &[f64]| -> f64 {
        u.iter()
            .zip(&af)
            .map(|(x, row)| x * row.iter().zip(w).map(|(y, z)| y * z).sum::<f64>())
            .sum()
    };
    // A plane's energy is the form on the state's component there, computed
    // from that component so that its error grows like the state, not its
    // square.
    let energy = |j: usize, v: &[f64]| {
        let p = image(&projectors[j], v);
        form(&p, &p)
    };
    // The null eigen-components U (eigenvalue λ) and D (1/λ) of the Salem part.
    let up_down = |v: &[f64]| -> (Vec<f64>, Vec<f64>) {
        let p = image(&projectors[4], v);
        let cp = image(&cf, &p);
        let gap = lambda - 1.0 / lambda;
        let u = cp
            .iter()
            .zip(&p)
            .map(|(x, y)| (x - y / lambda) / gap)
            .collect();
        let d = cp
            .iter()
            .zip(&p)
            .map(|(x, y)| (lambda * y - x) / gap)
            .collect();
        (u, d)
    };
    // Project a root onto just one rotating plane. Its nonzero real state
    // moves, but neither null component contributes to the product or clock.
    let rotating_only = projectors[0].iter().map(|row| row[0]).collect::<Vec<_>>();
    assert!(form(&rotating_only, &rotating_only) > 1e-6);
    let turned = image(&cf, &rotating_only);
    assert!(
        turned
            .iter()
            .zip(&rotating_only)
            .any(|(x, y)| (x - y).abs() > 1e-6)
    );
    let (up, down) = up_down(&rotating_only);
    assert!(up.iter().chain(&down).all(|x| x.abs() < 1e-10));
    let to_float = |v: &[i128]| -> Vec<f64> { v.iter().map(|&x| x as f64).collect() };
    let size = |v: &[i128]| v.iter().map(|x| x.abs()).max().unwrap() as f64;
    let mut seed: u64 = 0x5eed;
    let mut draw = || {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) as i128 % 7 - 3
    };
    let mut labels = [0; 2];
    for _ in 0..20 {
        let start: Poly = (0..n).map(|_| draw()).collect();
        if start.iter().all(|&x| x == 0) {
            continue;
        }
        let norm = dot(&start, &apply(&a, &start));
        let v0 = to_float(&start);
        let rotating: Vec<f64> = (0..4).map(|j| energy(j, &v0)).collect();
        let salem = norm as f64 - rotating.iter().sum::<f64>();
        assert!((salem - energy(4, &v0)).abs() < 1e-9 * (1.0 + norm.abs() as f64));
        // u·d is half the Salem-plane energy; it is never zero on a nonzero
        // integer state, and its sign is the up/down label.
        let (u, d) = up_down(&v0);
        assert!((2.0 * form(&u, &d) - salem).abs() < 1e-9 * (1.0 + salem.abs()));
        assert!(salem.abs() > 1e-3, "{start:?}");
        labels[usize::from(salem > 0.0)] += 1;
        // The clock: one tick moves ln|u/d| by exactly 2 ln λ.
        let (u1, d1) = up_down(&to_float(&apply(&c, &start)));
        let clock = (u1[0] / d1[0]).abs().ln() - (u[0] / d[0]).abs().ln();
        assert!((clock - 2.0 * lambda.ln()).abs() < 1e-12, "{clock}");
        // 200 integer ticks: the residual Salem energy uses all four rotating
        // terms, so its absolute error budget is four times a single plane's.
        let mut v = start.clone();
        for k in 1..=200 {
            v = apply(&c, &v);
            assert_eq!(dot(&v, &apply(&a, &v)), norm);
            let bound = 1000.0 * f64::EPSILON * size(&v) * size(&start);
            let vf = to_float(&v);
            let now: Vec<f64> = (0..4).map(|j| energy(j, &vf)).collect();
            for j in 0..4 {
                assert!((now[j] - rotating[j]).abs() < bound, "tick {k}, plane {j}");
            }
            let salem_now = norm as f64 - now.iter().sum::<f64>();
            assert!((salem_now - salem).abs() < 4.0 * bound, "tick {k}");
        }
    }
    assert!(labels[0] > 0 && labels[1] > 0, "{labels:?}");
    check_e8_exchange(&a, &c, lambda);
}

fn check_e8_exchange(a: &[Poly], c: &[Poly], lambda: f64) {
    // The integral E₈ block is not kept: from α₀ its energy holds at 2 for 13
    // ticks, then the plane pulls on it, and the exchange grows by λ² per tick
    // while the plane's energy falls to keep the total at 2.
    let e8 = |v: &[i128]| -> (i128, i128) {
        let x = split_coordinates(v);
        let block = (0..8)
            .map(|i| {
                (0..8)
                    .map(|j| x[i] * a[E8_NODES[i]][E8_NODES[j]] * x[j])
                    .sum::<i128>()
            })
            .sum();
        (block, -2 * x[8] * x[9])
    };
    let mut v: Poly = (0..a.len()).map(|i| i128::from(i == 0)).collect();
    let mut series = vec![];
    for _ in 0..=101 {
        let (block, plane) = e8(&v);
        assert_eq!(block + plane, 2);
        series.push(block);
        v = apply(c, &v);
    }
    assert_eq!(
        series[..20],
        [2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 4, 4, 4, 4, 6, 10, 10]
    );
    let ratio = series[101] as f64 / series[100] as f64;
    assert!((ratio - lambda * lambda).abs() < 1e-6, "{ratio}");
}
#[test]
fn the_unity_rung_steps_once_along_its_null_root_every_thirty_ticks() {
    let a = cartan(9);
    let c = coxeter_element(&a);
    let delta: Poly = (0..8).chain([9]).map(|k| NULL_ROOT[k]).collect();
    // δ spans the radical of the kept form, and the tick fixes it.
    assert!(apply(&a, &delta).iter().all(|&x| x == 0));
    assert_eq!(apply(&c, &delta), delta);
    // The step: N(v) = (v, w)·δ with (v, w) = vᵀAw. Since (δ, w) = 0, N² = 0
    // and C^(30m) = I + mN: the null displacement depends on the state.
    let w: Poly = vec![3, 4, 3, 0, -2, -3, -3, -2, 0];
    let aw = apply(&a, &w);
    assert_eq!(dot(&w, &aw), 30);
    assert_eq!(dot(&delta, &aw), 0);
    let mut power: Vec<Poly> = (0..9)
        .map(|i| (0..9).map(|j| i128::from(i == j)).collect())
        .collect();
    for k in 1..=30 {
        power = product(&c, &power);
        // Is every column of Cᵏ − I a multiple of δ? (δ₇ = 1.)
        let drift = |i: usize, j: usize| power[i][j] - i128::from(i == j);
        let onto_delta = (0..9).all(|j| (0..9).all(|i| drift(i, j) == drift(7, j) * delta[i]));
        assert_eq!(onto_delta, k == 30, "C^{k}");
    }
    for (i, row) in power.iter().enumerate() {
        for (j, &entry) in row.iter().enumerate() {
            assert_eq!(entry - i128::from(i == j), delta[i] * aw[j], "({i}, {j})");
        }
    }
    // The old eight-dimensional sheet omits the new tip (index 7), not the branch.
    let old = [0, 1, 2, 3, 4, 5, 6, 8];
    let leak = old.map(|i| power[7][i]);
    assert_eq!(leak, [2, 2, 2, -1, -1, -1, -1, -3]);
    // With leak[3] = -1 these seven vectors are an integral basis of the kernel.
    for (&i, &coefficient) in old.iter().zip(&leak).filter(|(i, _)| **i != 3) {
        let mut v = vec![0; 9];
        v[i] = 1;
        v[3] = coefficient;
        assert_eq!(apply(&power, &v), v);
    }
    let mut unit = vec![0; 9];
    unit[3] = 1;
    let once = apply(&power, &unit);
    assert_eq!(once[7], -1);
    assert_eq!(apply(&power, &once)[7], -2);
    let closed: Poly = vec![1, -1, 0, 0, 0, 0, 0, 0, 0];
    assert_ne!(apply(&c, &closed), closed);
    assert_eq!(apply(&power, &closed), closed);
    let moved: Poly = w.iter().zip(&delta).map(|(x, d)| x + 30 * d).collect();
    assert_eq!(apply(&power, &w), moved);
    assert_eq!(dot(&moved, &apply(&a, &moved)), 30);
}

#[test]
fn slower_sampling_at_rank_ten_still_spans_ten_directions() {
    let c = coxeter_element(&cartan(10));
    for stride in [1, 2, 3, 30] {
        let mut v = vec![0; 10];
        v[0] = 1;
        let mut samples = [[0; 10]; 10];
        for (i, row) in samples.iter_mut().enumerate() {
            if i != 0 {
                for _ in 0..stride {
                    v = apply(&c, &v);
                }
            }
            row.copy_from_slice(&v);
        }
        // Nonzero determinant modulo a prime certifies full rational rank.
        assert_eq!(crate::exact::rank(&mut samples), 10, "stride {stride}");
    }
}

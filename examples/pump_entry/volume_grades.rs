//! Exterior actions in the existing history and simple-root bases.
use super::{FORWARD, Poly, cartan, characteristic, coxeter_element, det, product};
use crate::companion::tick;

#[test]
fn switched_root_words_transport_signed_area_only_on_the_marked_carrier() {
    // Columns are two labelled edge vectors delivered at the switch.
    let g = vec![vec![2, -1], vec![-1, 2]];
    let old = coxeter_element(&g);
    let s = vec![vec![-1, 1], vec![0, 1]]; // simple reflection in α0
    let reverse = product(&s, &product(&old, &s));
    let initial = vec![vec![2, 1], vec![1, 2]];
    assert_eq!(det(initial.clone()), 3);
    assert_eq!(
        (det(old.clone()), det(s.clone()), det(reverse.clone())),
        (1, -1, 1)
    );
    let wide = i128::from(i64::MAX) + 1;
    assert_eq!(det([vec![0, wide], vec![2, 1]]), -2 * wide);
    let transpose = |m: &[Poly]| -> Vec<Poly> {
        (0..m[0].len())
            .map(|i| m.iter().map(|r| r[i]).collect())
            .collect()
    };
    // An integral unit rechart of either handedness. Each old physical
    // target uses the transported metric, orientation and two edge slots.
    for (h, back) in [
        (vec![vec![1, 1], vec![0, 1]], vec![vec![1, -1], vec![0, 1]]),
        (s.clone(), s.clone()),
    ] {
        let new = product(&h, &product(&old, &back));
        let metric = product(&transpose(&back), &product(&g, &back));
        assert_eq!(product(&transpose(&new), &product(&metric, &new)), metric);
        let mut physical = initial.clone();
        let mut chart = product(&h, &initial);
        let orientation = det(back.clone());
        for _ in 0..=3 {
            assert_eq!(product(&back, &chart), physical);
            assert_eq!(orientation * det(chart.clone()), det(physical.clone()));
            physical = product(&old, &physical);
            chart = product(&new, &chart);
        }
    }
    // Different physical continuations: no change of meter, units or input.
    let [mut keep, mut refl, mut rev] = std::array::from_fn(|_| initial.clone());
    for t in 1..=3 {
        keep = product(&old, &keep);
        refl = product(&s, &refl);
        rev = product(&reverse, &rev);
        let kept = det(keep.clone());
        let reflected = det(refl.clone());
        let differential = reflected - kept;
        assert_eq!(differential, if t % 2 == 1 { -6 } else { 0 });
        assert_eq!(reflected.abs(), kept.abs());
        assert_eq!(det(rev.clone()), kept);
        if t == 1 {
            assert_ne!(rev, keep);
        }
    }
    // At A2→A3 retain the bivector, not a putative three-volume.
    let g3 = [vec![2, -1, 0], vec![-1, 2, -1], vec![0, -1, 2]];
    let a3 = coxeter_element(&g3);
    let mut embedded = initial;
    embedded.push(vec![0, 0]);
    let moved = product(&a3, &embedded);
    let minor = |i: usize, j: usize| moved[i][0] * moved[j][1] - moved[i][1] * moved[j][0];
    assert_eq!((minor(0, 1), minor(0, 2), minor(1, 2)), (0, 0, 3));
    // The old coordinate vanished, but projecting both edges onto the old
    // plane gives signed coefficient det(G⁻¹ × pairings) = 1, not zero.
    let pairings = product(&g3, &moved);
    assert_eq!(det(pairings[..2].to_vec()), det(g));
    assert_eq!(det(product(&transpose(&moved), &pairings)), 27);
    let orientation = det(a3.clone());
    for sign in [-1, 1] {
        let completed: Vec<Poly> = embedded
            .iter()
            .enumerate()
            .map(|(i, r)| vec![r[0], r[1], if i == 2 { sign } else { 0 }])
            .collect();
        assert_eq!(det(product(&a3, &completed)), orientation * 3 * sign);
    }
}

#[test]
fn volume_grades_swap_the_two_charges_and_close_the_delay() {
    let faces = |t: &[Poly]| -> Vec<Poly> {
        // Basis e₁∧e₂, e₂∧e₀, e₀∧e₁ (dual to the three coordinate axes).
        (0..3)
            .map(|i| {
                (0..3)
                    .map(|j| {
                        let (a, b, c, d) = ((i + 1) % 3, (i + 2) % 3, (j + 1) % 3, (j + 2) % 3);
                        t[a][c] * t[b][d] - t[a][d] * t[b][c]
                    })
                    .collect()
            })
            .collect()
    };
    for p in -3..=3 {
        for q in -3..=3 {
            let t = [vec![0, 1, 0], vec![0, 0, 1], vec![1, q, -p]];
            let areas = faces(&t);
            assert_eq!(characteristic(&t), [-1, -q, p, 1]);
            assert_eq!(characteristic(&areas), [-1, -p, q, 1]);
            for (i, _) in t[0].iter().enumerate() {
                for (j, _) in areas[0].iter().enumerate() {
                    assert_eq!(
                        (0..3).map(|k| t[k][i] * areas[k][j]).sum::<i128>(),
                        i128::from(i == j)
                    );
                }
            }
            assert_eq!(det(t), 1);
            if (p, q) == (0, 1) {
                for n in 3..=10 {
                    // Independent lattice realization, not the delay recipe itself.
                    let e = characteristic(&coxeter_element(&cartan(n)));
                    let mut delayed = characteristic(&areas);
                    delayed.resize(n + 2, 0);
                    for (i, coef) in FORWARD.into_iter().enumerate() {
                        delayed[n - 2 + i] += coef;
                    }
                    for k in 0..=n + 1 {
                        let prev = if k == 0 { 0 } else { e[k - 1] };
                        assert_eq!(delayed[k], prev - e.get(k).unwrap_or(&0));
                    }
                }
            }
        }
    }
}

#[test]
fn volume_grades_pair_the_real_axis_with_the_spiral_area() {
    let rho = morph::ring::Plastic::RHO;
    let re = -rho / 2.;
    let im = (1. / rho - re * re).sqrt();
    // z=s₀/β+βs₁+s₂ and 1/β=ρ conjugate(β), using Im β > 0.
    let modes = |s: &[i128]| {
        let (a, b, c) = (s[0] as f64, s[1] as f64, s[2] as f64);
        [
            a / rho + rho * b + c,
            re * (rho * a + b) + c,
            im * (b - rho * a),
        ]
    };
    let area = |a: [f64; 3], b: [f64; 3]| a[1] * b[2] - a[2] * b[1];
    for seed in [[1, 0, 0], [-1, 0, 0], [3, 0, 2], [0, 0, 0]] {
        let s1 = tick(&FORWARD, seed);
        let s2 = tick(&FORWARD, s1);
        let (u, v, w) = (modes(&seed), modes(&s1), modes(&s2));
        assert!((rho * area(v, w) - area(u, v)).abs() < 1e-12);
        let mixed = u[0] * area(v, w) + v[0] * area(w, u) + w[0] * area(u, v);
        let exact = morph::determinant_in_place(&mut [seed, s1, s2]).unwrap();
        assert!((mixed + 23_f64.sqrt() / 2. * exact as f64).abs() < 1e-12);
    }
}

fn mix([a, b, c]: [f64; 3], p: f64) -> [f64; 3] {
    [p * b, c, a + (1.0 - p) * b]
}

#[test]
fn conserved_bins_distinguish_mass_from_plastic_growth() {
    let rho = morph::ring::Plastic::RHO;
    let p = rho.powi(-3);
    let weighted = |s: &[i128]| [s[0] as f64, rho * rho * s[1] as f64, rho * s[2] as f64];
    let mut raw = [3, 1, 4];
    let mut bins = weighted(&raw);
    for n in 1..=12 {
        raw = tick(&FORWARD, raw);
        bins = mix(bins, p);
        for (actual, expected) in bins.into_iter().zip(weighted(&raw)) {
            assert!((actual - expected / rho.powi(n)).abs() < 2e-14);
        }
    }

    // All following readings are dyadic, including the two real eigenmodes.
    for z in [-0.25, -0.75] {
        let mode = [-1.0 - z, 1.0, z];
        assert_eq!(mix(mode, 3.0 / 16.0), mode.map(|x| x * z));
    }
    let epsilon = 0.125;
    for (split, peak_at_four) in [(0.25, epsilon / 2.0), (0.5, epsilon / 4.0)] {
        let b = 45.0 / (2.0 + split);
        let fixed = [split * b, b, b];
        let mut moving = [fixed[0] - epsilon, b, b + epsilon];
        assert_eq!(mix(fixed, split), fixed);
        for n in 0..=10 {
            let next = mix(moving, split);
            assert_eq!(moving.iter().sum::<f64>(), 45.0);
            assert_eq!([45.0 - moving[1] - next[1], moving[1], next[1]], moving);
            if split == 0.25 {
                assert_eq!(
                    moving[1] - b,
                    -2.0 * epsilon * f64::from(n) * (-0.5_f64).powi(n)
                );
            }
            if n == 4 {
                let peak = moving
                    .into_iter()
                    .zip(fixed)
                    .map(|(x, y)| (x - y).abs())
                    .fold(0.0, f64::max);
                assert_eq!(peak, peak_at_four);
            }
            moving = next;
        }
    }
}

#[test]
fn conserved_bins_identify_split_from_one_label() {
    let rho = morph::ring::Plastic::RHO;
    let near = |x: f64, y: f64| assert!((x - y).abs() < 1e-12, "{x} vs {y}");
    let recover = |[x, y, z]: [f64; 3], total: f64| (x != 0.0).then(|| (total - y - z) / x);
    for p in [rho.powi(-3), 0.25] {
        let mut bins = [0.0, 1.0, 0.0];
        let b: [f64; 10] = std::array::from_fn(|_| {
            near(bins.iter().sum(), 1.0);
            let label = bins[1];
            bins = mix(bins, p);
            label
        });
        let measured = recover([b[0], b[1], b[2]], 1.0).unwrap();
        near(measured, p);
        assert_eq!(recover([b[1], b[2], b[3]], 1.0), None);
        near(
            recover([b[1] - b[0], b[2] - b[1], b[3] - b[2]], 0.0).unwrap(),
            p,
        );
        let x = b.map(|v| v - 1.0 / (2.0 + p));
        near(recover([x[0], x[1], x[2]], 0.0).unwrap(), p);
        if p == 0.25 {
            for (n, &d) in x.iter().enumerate() {
                near(d, (5.0 / 9.0 + n as f64 / 3.0) * (-0.5_f64).powi(n as i32));
            }
        } else {
            let im = (measured - 0.25).sqrt();
            let plane = |a: f64, b: f64| [a, -(b + 0.5 * a) / im];
            for w in x.windows(3) {
                let [a, b] = plane(w[0], w[1]);
                let [c, d] = plane(w[1], w[2]);
                near(c.hypot(d) / a.hypot(b), rho.powf(-1.5));
                near(
                    (a * d - b * c).atan2(a * c + b * d),
                    (-0.5 * rho.powf(1.5)).acos(),
                );
            }
        }
        // For B=0 the first three raw readings coincide for both laws.
        let start = [1.0, 0.0, 0.0];
        let next = mix(start, p);
        assert_eq!([start[1], next[1], mix(next, p)[1]], [0.0, 0.0, 1.0]);
    }
    assert_eq!(recover([0.0, 0.125, -0.125], 0.0), None);
}

#[test]
fn volume_grades_eisenstein_form_fills_the_rank_eight_lattice() {
    let a = cartan(8);
    let c = coxeter_element(&a);
    let c2 = product(&c, &c);
    let c4 = product(&c2, &c2);
    let c5 = product(&c4, &c);
    let j = product(&c5, &c5);
    let k: Vec<Poly> = j
        .iter()
        .enumerate()
        .map(|(i, row)| {
            row.iter()
                .enumerate()
                .map(|(h, &x)| 2 * x + i128::from(i == h))
                .collect()
        })
        .collect();
    let omega = product(&a, &k);
    for (i, row) in omega.iter().enumerate() {
        for (h, &value) in row.iter().enumerate() {
            assert_eq!(value, -omega[h][i]);
        }
    }
    // Coefficient of the oriented top blade in Ω⁴/4!: expand the Pfaffian
    // along the first available axis, alternating over possible partners.
    fn pf(m: &[Poly], axes: u8) -> i128 {
        if axes == 0 {
            return 1;
        }
        let i = axes.trailing_zeros() as usize;
        let rest = axes ^ (1 << i);
        let mut sign = 1;
        let mut sum = 0;
        for j in i + 1..8 {
            if rest & (1 << j) != 0 {
                sum += sign * m[i][j] * pf(m, rest ^ (1 << j));
                sign = -sign;
            }
        }
        sum
    }
    assert_eq!(pf(&omega, u8::MAX).abs(), 9);
    assert_eq!(det(omega), 81);
}

#[test]
fn mobius_kantor_edge_has_real_area_but_zero_complex_wedge() {
    type Point = [i32; 4]; // coordinates on (1,i,j,k)
    fn h([a, b, c, d]: Point) -> Point {
        // Left product by i+j+k, i.e. √3 times the complex structure J.
        [-b - c - d, a + d - c, a + b - d, a + c - b]
    }
    fn dot(a: Point, b: Point) -> i32 {
        a.into_iter().zip(b).map(|(x, y)| x * y).sum()
    }
    fn readings([a, b, c]: [Point; 3]) -> (i32, i32, i32) {
        let u = std::array::from_fn(|i| b[i] - a[i]);
        let v = std::array::from_fn(|i| c[i] - a[i]);
        let real = dot(u, u) * dot(v, v) - dot(u, v).pow(2);
        let signed = dot(h(u), v);
        (real, signed, 3 * real - signed * signed) // real Gram, √3 Ω, 3·complex Gram
    }
    let [one, i, j, k] = std::array::from_fn(|a| std::array::from_fn(|b| i32::from(a == b)));
    let edge = [i, j, k];
    assert_eq!(readings(edge), (3, 3, 0));
    assert_eq!(readings([i, k, j]), (3, -3, 0));
    // Conjugation relative to J: this quaternion automorphism sends i+j+k to −(i+j+k).
    assert_eq!(
        readings(edge.map(|[a, b, c, d]| [a, -c, -b, -d])),
        (3, -3, 0)
    );
    assert_eq!(
        readings(edge.map(|p| std::array::from_fn(|n| p[n] + [2, -1, 4, 0][n]))),
        (3, 3, 0)
    );
    // Common phase J. Using h instead retains a scale √3: degree 4 / 2 / 4.
    assert_eq!(readings(edge.map(h)), (27, 9, 0));
    // Same real area and side lengths, but not an edge on a complex line.
    assert_eq!(readings([one, i, j]), (3, 1, 8));
}

#[path = "salem/root_schedule.rs"]
mod root_schedule;

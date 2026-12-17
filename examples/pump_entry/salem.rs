//! The forward plastic law and its reciprocal dual, blended by one delay, give
//! the Coxeter polynomials of E_n (McMullen, "Coxeter groups, Salem numbers and
//! the Hilbert metric", 2002): finite rotation up to E_8, a double root at
//! unity for E_9, and one Salem pair rising toward plastic from E_10. This is a
//! linear recurrence on the coefficient side, not the Newton tick.

#[path = "salem/upper.rs"]
mod upper;

#[cfg(test)]
#[path = "decorated_paths.rs"]
mod decorated_paths;

#[cfg(test)]
#[path = "adjacent.rs"]
mod adjacent;

#[cfg(test)]
#[path = "salem/center_return.rs"]
mod center_return;

#[cfg(test)]
#[path = "salem/open_arm.rs"]
mod open_arm;

#[cfg(test)]
#[path = "salem/fractional_delay.rs"]
mod fractional_delay;

#[cfg(test)]
#[path = "salem/conformal_chart.rs"]
mod conformal_chart;

#[cfg(test)]
#[path = "salem/junction.rs"]
mod junction;

#[cfg(test)]
#[path = "salem/light_cone.rs"]
mod light_cone;

#[path = "salem/ramp.rs"]
mod ramp;

#[cfg(test)]
#[path = "salem/rotation_stretch.rs"]
mod rotation_stretch;

#[cfg(test)]
#[path = "salem/quadratic_blocks.rs"]
mod quadratic_blocks;

#[cfg(test)]
#[path = "salem/component_mount.rs"]
mod component_mount;

#[cfg(test)]
#[path = "plastic/delay.rs"]
mod delay;

#[cfg(test)]
#[path = "volume_grades.rs"]
mod volume_grades;

#[cfg(test)]
#[path = "exceptional.rs"]
mod exceptional;

#[cfg(test)]
#[path = "salem/fractional_sectors.rs"]
mod fractional_sectors;

#[cfg(test)]
#[path = "cycle_plastic.rs"]
mod cycle_plastic;

#[cfg(test)]
#[path = "salem/tail_read.rs"]
mod tail_read;

#[cfg(test)]
#[path = "unity_lock.rs"]
mod unity_lock;

#[cfg(test)]
#[path = "salem/hermitian_shear.rs"]
mod hermitian_shear;

#[cfg(test)]
#[path = "rung_detector.rs"]
mod rung_detector;

#[cfg(test)]
#[path = "plastic/dictionary.rs"]
mod plastic_dictionary;

#[cfg(test)]
#[path = "salem/trace_exchange.rs"]
mod trace_exchange;

#[cfg(test)]
#[path = "salem/stride_relay.rs"]
mod stride_relay;

#[cfg(test)]
#[path = "salem/lattice.rs"]
mod lattice;

#[cfg(test)]
#[path = "salem/norms.rs"]
mod norms;

#[cfg(test)]
#[path = "salem/spectrum.rs"]
mod spectrum;

#[cfg(test)]
#[path = "salem/weights.rs"]
mod weights;

/// Integer polynomial, lowest power first.
type Poly = Vec<i128>;

use crate::companion::tick;
use morph::experimental::cartan::{self, Cartan};

/// x³ − x − 1, the forward law at charge 1 with rest ρ.
const FORWARD: [i128; 4] = [-1, -1, 0, 1];
/// x³ + x² − 1, the reciprocal law at charge 1 with rest 1/ρ.
const DUAL: [i128; 4] = [-1, 0, 1, 1];

/// The quotient by x − r and the remainder p(r).
fn divide(p: &[i128], r: i128) -> (Poly, i128) {
    let mut quotient: Poly = p
        .iter()
        .rev()
        .scan(0, |acc, &c| {
            *acc = *acc * r + c;
            Some(*acc)
        })
        .collect();
    let remainder = quotient.pop().unwrap();
    quotient.reverse();
    (quotient, remainder)
}

/// E_n from x^(n−2)·forward + dual = (x − 1)·E_n.
fn coxeter(n: usize) -> Poly {
    let mut blend = vec![0; n + 2];
    for (i, c) in FORWARD.into_iter().enumerate() {
        blend[n - 2 + i] += c;
    }
    for (i, c) in DUAL.into_iter().enumerate() {
        blend[i] += c;
    }
    let (e, remainder) = divide(&blend, 1);
    assert_eq!(remainder, 0, "E_{n}");
    e
}

/// The images of the unit states after `k` ticks: the columns of Cᵏ.
fn power(e: &[i128], k: usize) -> Vec<Poly> {
    let d = e.len() - 1;
    (0..d)
        .map(|i| {
            let unit: Poly = (0..d).map(|j| i128::from(i == j)).collect();
            (0..k).fold(unit, |v, _| tick(e, v))
        })
        .collect()
}

/// Power sums p₀, …, p_k of the roots of a monic polynomial, by Newton's
/// identities.
fn power_sums(p: &[i128], k: usize) -> Poly {
    let d = p.len() - 1;
    let c = |i: usize| if i <= d { p[d - i] } else { 0 };
    let mut s = vec![d as i128];
    for m in 1..=k {
        let mut v = -(m as i128) * c(m);
        for i in 1..m {
            v -= c(i) * s[m - i];
        }
        s.push(v);
    }
    s
}

/// Whether Cᵏ is `sign` times the identity.
fn scalar(e: &[i128], k: usize, sign: i128) -> bool {
    power(e, k).iter().enumerate().all(|(i, v)| {
        v.iter()
            .enumerate()
            .all(|(j, &x)| x == sign * i128::from(i == j))
    })
}

/// T with x^m·T(x + 1/x) = a for a palindromic `a` of degree 2m, built from
/// xᵏ + x⁻ᵏ = D_k(y), D_(k+1) = y·D_k − D_(k−1), D_0 = 2, D_1 = y.
fn trace(a: &[i128]) -> Poly {
    let m = (a.len() - 1) / 2;
    let mut t = vec![0; m + 1];
    t[0] = a[m];
    let (mut previous, mut current): (Poly, Poly) = (vec![2], vec![0, 1]);
    for k in 1..=m {
        for (i, c) in current.iter().enumerate() {
            t[i] += a[m + k] * c;
        }
        let mut next = vec![0; current.len() + 1];
        for (i, c) in current.iter().enumerate() {
            next[i + 1] += c;
        }
        for (i, c) in previous.iter().enumerate() {
            next[i] -= c;
        }
        (previous, current) = (current, next);
    }
    t
}

/// d^deg · t(p/d).
fn scaled(t: &[i128], p: i128, d: i128) -> i128 {
    let degree = t.len() - 1;
    t.iter()
        .enumerate()
        .map(|(i, &c)| c * p.pow(i as u32) * d.pow((degree - i) as u32))
        .sum()
}

/// U(u) = (1 − u)^m·T(2(1 + u)/(1 − u)): the trace polynomial read on the
/// stereographic chart u = ((x − 1)/(x + 1))² = (y − 2)/(y + 2).
fn chart(t: &[i128]) -> Poly {
    let m = t.len() - 1;
    let mut u = vec![0; m + 1];
    for (i, &c) in t.iter().enumerate() {
        let term = (0..m).fold(vec![c << i], |p, k| {
            mul(&p, if k < i { &[1, 1] } else { &[1, -1] })
        });
        for (j, a) in term.into_iter().enumerate() {
            u[j] += a;
        }
    }
    u
}

#[test]
fn the_blend_of_the_dual_plastic_laws_is_the_palindromic_coxeter_polynomial() {
    for n in 3..=15 {
        let e = coxeter(n);
        assert_eq!(e.len(), n + 1);
        assert!(e.iter().eq(e.iter().rev()), "E_{n} is palindromic");
    }
    // E_8 is the cyclotomic Φ30 and E_10 is Lehmer's polynomial.
    assert_eq!(coxeter(8), [1, 1, 0, -1, -1, -1, 0, 1, 1]);
    assert_eq!(coxeter(10), [1, 1, 0, -1, -1, -1, -1, -1, 0, 1, 1]);
}

fn weighted_rank_blend(n: usize, k: i128, d: i128) -> Poly {
    let mut blend = vec![0; n + 2];
    for (i, (f, r)) in [-d, -k, 0, d].into_iter().zip([-d, 0, k, d]).enumerate() {
        blend[n - 2 + i] += f;
        blend[i] += r;
    }
    blend
}

fn increasing_zero(mut lo: f64, mut hi: f64, f: impl Fn(f64) -> f64) -> f64 {
    for _ in 0..56 {
        let mid = (lo + hi) / 2.0;
        if f(mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) / 2.0
}

use weights::{star_color_lap, star_perron};

#[test]
fn common_hub_weight_tunes_a_parabolic_star() {
    for arms in [[1, 1, 1], [1, 2, 5], [2, 3, 5]] {
        let rows = star(arms);
        let depths: Vec<_> = std::iter::once(0)
            .chain(arms.into_iter().flat_map(|len| 1..=len))
            .collect();
        let sum = arms.iter().map(|&a| a as f64 / (a + 1) as f64).sum::<f64>();
        let weight = (2.0 / sum).sqrt();
        let hub_one: Vec<_> = std::iter::once(1.0)
            .chain(arms.into_iter().flat_map(|len| {
                (1..=len).map(move |j| weight * (1.0 - j as f64 / (len + 1) as f64))
            }))
            .collect();
        let neighbors = |i: usize, state: &[f64], g: f64| {
            rows[i]
                .iter()
                .enumerate()
                .filter(|&(_, &edge)| edge == -1)
                .map(|(j, _)| state[j] * if i == 0 || j == 0 { g } else { 1.0 })
                .sum::<f64>()
        };
        let lap = |state: &mut [f64]| {
            star_color_lap(state, &depths, |i, x| neighbors(i, x, weight));
        };
        let mut fixed = hub_one.clone();
        lap(&mut fixed);
        let mut moving: Vec<_> = hub_one
            .iter()
            .zip(&depths)
            .map(|(&h, depth)| if depth % 2 == 0 { 0.0 } else { h })
            .collect();
        for _ in 0..4 {
            lap(&mut moving);
        }
        for (i, &h) in hub_one.iter().enumerate() {
            assert!((fixed[i] - h).abs() < 1e-12, "{arms:?} fixed site {i}");
            let expected = if depths[i] % 2 == 0 { 8.0 } else { 9.0 } * h;
            assert!(
                (moving[i] - expected).abs() < 1e-12,
                "{arms:?} shear site {i}"
            );
        }

        let top = |g| star_perron(rows.len(), |i, x| neighbors(i, x, g));
        let onset_squared = 16.0 / (weight * hub_one.iter().map(|h| h * h).sum::<f64>());
        let step = 1e-5;
        let angle = (0.5 * top(weight - step).powi(2) - 1.0).acos();
        let stretch = (0.5 * top(weight + step).powi(2) - 1.0).acosh();
        for observed in [angle, stretch] {
            let ratio = observed.powi(2) / (step * onset_squared);
            assert!(
                (ratio - 1.0).abs() < 2e-4,
                "{arms:?} squared onset ratio {ratio}"
            );
        }
    }
}

// Eliminate each adjacency path towards the hub, above its last pole.
// The three terminal responses enter with their squared edge weights.
fn weighted_rank_top(m: usize, q: f64) -> f64 {
    let pole = 2.0 * (std::f64::consts::PI / m.max(3) as f64).cos();
    increasing_zero(pole, 3.0, |mu| {
        let tail = (1..m).fold(0.0, |v, _| 1.0 / (mu - v));
        mu - (2.0 - q) / mu - q / (mu - 1.0 / mu) - tail
    })
}

#[test]
fn finite_rungs_rotate_and_only_e7_and_e8_invert_at_half_period() {
    for (n, h) in [(3, 6), (4, 5), (5, 8), (6, 12), (7, 18), (8, 30)] {
        let e = coxeter(n);
        let period = (1..=h).find(|&k| scalar(&e, k, 1));
        assert_eq!(period, Some(h), "E_{n}");
        let inversions: Vec<usize> = (1..=h).filter(|&k| scalar(&e, k, -1)).collect();
        let expected = if n >= 7 { vec![h / 2] } else { vec![] };
        assert_eq!(inversions, expected, "E_{n}");
    }
}

#[path = "salem/fold.rs"]
mod fold;

#[cfg(test)]
#[path = "salem/carrier.rs"]
mod carrier;

#[cfg(test)]
#[path = "rank_sixteen.rs"]
mod rank_sixteen;

#[cfg(test)]
#[path = "shared_middle.rs"]
mod shared_middle;

#[cfg(test)]
#[path = "joined.rs"]
mod joined;

#[cfg(test)]
#[path = "icosian/units.rs"]
mod icosian_units;

/// The E_n Cartan matrix from the experimental primitive: the chain
/// 0–1–⋯–(n−2) with node n−1 joined to node 2. At n = 3 node 2 stands alone,
/// giving A₂ × A₁.
fn cartan(n: usize) -> Vec<Poly> {
    wide(Cartan::e_series(n).unwrap().rows())
}

/// Elimination consumes the rows. Clone only a frame that must survive the read.
fn det(mut rows: impl AsMut<[Poly]>) -> i128 {
    morph::determinant_in_place(rows.as_mut()).unwrap()
}

fn narrow(m: &[Poly]) -> Vec<Vec<i64>> {
    m.iter()
        .map(|row| row.iter().map(|&x| i64::try_from(x).unwrap()).collect())
        .collect()
}

fn wide(m: &[Vec<i64>]) -> Vec<Poly> {
    m.iter()
        .map(|row| row.iter().map(|&x| i128::from(x)).collect())
        .collect()
}

#[test]
fn the_blend_is_the_weyl_coxeter_element_on_a_lattice_whose_signature_decides() {
    for n in 3..=15 {
        let (a, e) = (cartan(n), coxeter(n));
        // The Coxeter element s₀s₁⋯sₙ₋₁; each sᵢ subtracts (Aw)ᵢ from wᵢ.
        let step = |w: &[i128]| -> Poly {
            (0..n).rev().fold(w.to_vec(), |mut w, i| {
                w[i] -= (0..n).map(|j| a[i][j] * w[j]).sum::<i128>();
                w
            })
        };
        let pair = |u: &[i128], w: &[i128]| -> i128 {
            (0..n)
                .map(|i| (0..n).map(|j| u[i] * a[i][j] * w[j]).sum::<i128>())
                .sum()
        };
        let unit = |k: usize| -> Poly { (0..n).map(|i| i128::from(i == k)).collect() };
        // It keeps the Cartan form.
        for (i, row) in a.iter().enumerate() {
            for (j, &entry) in row.iter().enumerate() {
                assert_eq!(pair(&step(&unit(i)), &step(&unit(j))), entry, "E_{n}");
            }
        }
        // The orbit v, Cv, …, Cⁿ⁻¹v of a simple root (of all of them summed at
        // n = 3) is an integer basis of the root lattice.
        let orbit = |v: Poly| -> Vec<Poly> {
            let mut orbit = vec![v];
            while orbit.len() < n {
                orbit.push(step(orbit.last().unwrap()));
            }
            orbit
        };
        let basis = (0..n)
            .map(unit)
            .chain([vec![1; n]])
            .map(orbit)
            .find(|basis| det(basis.clone()).abs() == 1)
            .unwrap_or_else(|| panic!("E_{n}: no unimodular orbit"));
        // Cⁿv = −Σ eᵢCⁱv: in that basis C is multiplication by x modulo E_n,
        // the companion of the blend, conjugate to it over the integers.
        let last = step(&basis[n - 1]);
        for r in 0..n {
            let expected: i128 = -(0..n).map(|i| e[i] * basis[i][r]).sum::<i128>();
            assert_eq!(last[r], expected, "E_{n}");
        }
        // The kept form in that basis depends only on the lag and is even.
        let q: Vec<Poly> = basis
            .iter()
            .map(|u| basis.iter().map(|w| pair(u, w)).collect())
            .collect();
        for i in 0..n {
            for j in 0..n {
                assert_eq!(q[i][j], q[0][i.abs_diff(j)], "E_{n}");
            }
        }
        assert_eq!(q[0][0] % 2, 0, "E_{n}");
        // Multiplication by x keeps it.
        let times_x = |u: &[i128]| -> Poly {
            (0..n)
                .map(|i| if i == 0 { 0 } else { u[i - 1] } - e[i] * u[n - 1])
                .collect()
        };
        let lag = |u: &[i128], w: &[i128]| -> i128 {
            (0..n)
                .map(|i| (0..n).map(|j| u[i] * q[i][j] * w[j]).sum::<i128>())
                .sum()
        };
        for (i, row) in q.iter().enumerate() {
            for (j, &entry) in row.iter().enumerate() {
                assert_eq!(lag(&times_x(&unit(i)), &times_x(&unit(j))), entry, "E_{n}");
            }
        }
        // Signature: the leading minors along the chain are 2, 3, …, n and the
        // whole determinant is 9 − n, the same for the congruent q. Positive
        // definite through n = 8, a one-dimensional radical at 9, and exactly
        // one negative direction from 10 on.
        let leading =
            |k: usize| -> Vec<Poly> { a[..k].iter().map(|row| row[..k].to_vec()).collect() };
        assert!((1..n).all(|k| det(leading(k)) == k as i128 + 1), "E_{n}");
        assert_eq!(det(a), 9 - n as i128, "E_{n}");
        assert_eq!(det(q), 9 - n as i128, "E_{n}");
    }
}

#[test]
fn the_cartan_determinant_is_the_ladder_at_unity() {
    let at = |p: &[i128], x: i128| p.iter().rev().fold(0, |acc, &c| acc * x + c);
    for n in 3..=16 {
        let (a, e) = (cartan(n), coxeter(n));
        // E_n(1) = (n − 2)F(1) + F′(1) + R′(1) = 9 − n, and E_n(−1) is 1 for
        // even n and 0 for odd n: x + 1 divides exactly the odd rungs.
        assert_eq!(at(&e, 1), 9 - n as i128, "E_{n}");
        assert_eq!(at(&e, -1), i128::from(n.is_multiple_of(2)), "E_{n}");
        // The Coxeter element C = s₀s₁⋯sₙ₋₁ on simple-root coordinates.
        let c: Vec<Poly> = {
            let columns: Vec<Poly> = (0..n)
                .map(|k| {
                    (0..n).rev().fold(
                        (0..n).map(|i| i128::from(i == k)).collect::<Poly>(),
                        |mut w, i| {
                            w[i] -= (0..n).map(|j| a[i][j] * w[j]).sum::<i128>();
                            w
                        },
                    )
                })
                .collect();
            (0..n)
                .map(|i| (0..n).map(|j| columns[j][i]).collect())
                .collect()
        };
        // With U the upper triangle of A on a unit diagonal, A = U + Uᵀ and
        // UC = −Uᵀ, so I − C = U⁻¹A and det(I − C) = det A = E_n(1).
        let u = |i: usize, j: usize| match i.cmp(&j) {
            std::cmp::Ordering::Less => a[i][j],
            std::cmp::Ordering::Equal => 1,
            std::cmp::Ordering::Greater => 0,
        };
        for i in 0..n {
            for (j, _) in c[0][..n].iter().enumerate() {
                let uc: i128 = c[..n]
                    .iter()
                    .enumerate()
                    .map(|(k, row)| u(i, k) * row[j])
                    .sum();
                assert_eq!(uc, -u(j, i), "E_{n}");
            }
        }
        assert_eq!(det(a), 9 - n as i128, "E_{n}");
        let one_minus_c: Vec<Poly> = (0..n)
            .map(|i| (0..n).map(|j| i128::from(i == j) - c[i][j]).collect())
            .collect();
        assert_eq!(det(one_minus_c), 9 - n as i128, "E_{n}");
        // The opposite sign xⁿF − R takes −2 at unity for every n and
        // 1 − (−1)ⁿ at −1: no unity root, and x + 1 divides the even ones.
        let mut opposite = vec![0; n + 4];
        for (i, f) in FORWARD.into_iter().enumerate() {
            opposite[n + i] += f;
        }
        for (i, r) in DUAL.into_iter().enumerate() {
            opposite[i] -= r;
        }
        assert_eq!(at(&opposite, 1), -2, "n = {n}");
        assert_eq!(at(&opposite, -1), 1 - (-1_i128).pow(n as u32), "n = {n}");
    }
}

#[test]
fn the_rung_law_on_the_two_binary_seven_clocks() {
    // A law modulo two as bits, lowest power first.
    let bits = |p: &[i128]| (p.iter().rev()).fold(0_u16, |b, &c| (b << 1) | c.rem_euclid(2) as u16);
    // The residue modulo two and a binary cubic: three bits, an hour of the
    // field of eight or zero.
    let residue = |p: &[i128], clock: u16| {
        (p.iter().rev()).fold(0_u16, |r, &c| {
            let r = (r << 1) | c.rem_euclid(2) as u16;
            if r & 0b1000 == 0 { r } else { r ^ clock }
        })
    };
    let (plastic, heptagon) = (bits(&FORWARD), bits(&DUAL));
    assert_eq!([plastic, heptagon], [0b1011, 0b1101]);
    assert_eq!(bits(&[-1, -2, 1, 1]), heptagon, "x³ + x² − 2x − 1");
    let at = |p: &[i128], x: i128| p.iter().rev().fold(0, |acc, &c| acc * x + c);
    let mut hour = 1; // x^(n−1) on the heptagon's clock, from n = 1
    for n in 1..=400 {
        if n >= 3 {
            let e = coxeter(n);
            assert_eq!(residue(&e, heptagon), hour, "E_{n}");
            assert_eq!(residue(&e, plastic), 0b010, "E_{n}");
            assert_eq!(hour == 1, n % 7 == 1, "E_{n}");
            // Unity, half turn, then both clocks at ranks eight to ten.
            let readings = [at(&e, 1), at(&e, -1)];
            match n {
                8 => assert_eq!((readings, hour), ([1, 1], 0b001)),
                9 => assert_eq!((readings, hour), ([0, 0], 0b010)),
                10 => assert_eq!((readings, hour), ([-1, 1], 0b100)),
                _ => {}
            }
        }
        hour <<= 1;
        if hour & 0b1000 != 0 {
            hour ^= heptagon;
        }
    }
}

/// Simple roots outside `kept`, each minus its shadow in the kept unimodular
/// sublattice. The shadows are integral (Cramer over determinant ±1), so the
/// kept roots and these vectors form an orthogonal split by an integer basis change.
fn complement_basis(a: &[Poly], kept: &[usize]) -> Vec<Poly> {
    let n = a.len();
    let block: Vec<Poly> = kept
        .iter()
        .map(|&i| kept.iter().map(|&j| a[i][j]).collect())
        .collect();
    let d = det(block.clone());
    assert_eq!(d.abs(), 1, "the kept block must be unimodular");
    let unit = |k: usize| -> Poly { (0..n).map(|i| i128::from(i == k)).collect() };
    (0..n)
        .filter(|i| !kept.contains(i))
        .map(|x| {
            let mut v = unit(x);
            for r in 0..kept.len() {
                let replaced: Vec<Poly> = block
                    .iter()
                    .zip(kept)
                    .map(|(row, &i)| {
                        let mut row = row.clone();
                        row[r] = a[i][x];
                        row
                    })
                    .collect();
                v[kept[r]] -= det(replaced) * d;
            }
            for &i in kept {
                assert_eq!(dot(&a[i], &v), 0);
            }
            v
        })
        .collect()
}

fn complement_gram(a: &[Poly], kept: &[usize]) -> Vec<Poly> {
    let rest = complement_basis(a, kept);
    rest.iter()
        .map(|s| {
            let dual = apply(a, s);
            rest.iter().map(|t| dot(&dual, t)).collect()
        })
        .collect()
}

#[test]
fn every_salem_rung_splits_off_its_unimodular_rank_ten_block() {
    // For n ≥ 10, E_n ≅ II₉,₁ ⊕ A_{n−10}. The chain nodes 0..=8 and the branch
    // form the unimodular E₁₀. Node 9 minus its integral shadow there is a
    // root orthogonal to E₁₀, and the tail nodes 10..=n−2 continue its chain.
    // At n = 10 the tail is empty: E₁₀ is II₉,₁ itself.
    for n in 11..=24 {
        let a = cartan(n);
        let ten: Vec<usize> = (0..9).chain([n - 1]).collect();
        let gram = complement_gram(&a, &ten);
        for (i, row) in gram.iter().enumerate() {
            for (j, &entry) in row.iter().enumerate() {
                let chain = match i.abs_diff(j) {
                    0 => 2,
                    1 => -1,
                    _ => 0,
                };
                assert_eq!(entry, chain, "E_{n}");
            }
        }
        // det E_n = det II₉,₁ · det A_{n−10} = −(n − 9): rank 24 reads −15.
        assert_eq!(det(gram), n as i128 - 9, "E_{n}");
    }
}

// `projection` contains k times the old A_(k−1) coordinates.
fn reglue_tail(projection: &[i128], s: i128) -> Option<Poly> {
    let k = projection.len() as i128;
    if projection.iter().sum::<i128>() != 0 || projection.iter().any(|p| (p + s) % k != 0) {
        return None;
    }
    Some(projection.iter().map(|p| (p + s) / k).chain([-s]).collect())
}

#[test]
fn tail_gluing_theta_counts_only_matched_parities() {
    // Array indices are four times the exponent, so a spurious quarter is visible.
    const LIMIT: i32 = 49;
    let mut lattice = [0; (4 * LIMIT + 1) as usize];
    let bound = (2 * LIMIT).isqrt(); // every coordinate square is at most v²
    for x in -bound..=bound {
        for y in -bound..=bound {
            let z = -x - y;
            let degree = 2 * (x * x + y * y + z * z);
            if degree <= 4 * LIMIT {
                lattice[degree as usize] += 1;
            }
        }
    }

    let mut even = [0; (4 * LIMIT + 1) as usize];
    let mut odd = even;
    let mut first_mismatch = i32::MAX;
    let across = (4 * LIMIT).isqrt();
    let normal = (4 * LIMIT / 3).isqrt();
    for m in -across..=across {
        for n in -normal..=normal {
            let degree = m * m + 3 * n * n;
            if degree > 4 * LIMIT {
                continue;
            }
            match (m.rem_euclid(2), n.rem_euclid(2)) {
                (0, 0) => even[degree as usize] += 1,
                (1, 1) => odd[degree as usize] += 1,
                _ => first_mismatch = first_mismatch.min(degree),
            }
        }
    }
    for (i, count) in lattice.into_iter().enumerate() {
        assert_eq!(even[i] + odd[i], count, "exponent {i}/4");
    }
    assert_eq!((even[4], odd[4]), (2, 4));
    assert_eq!(first_mismatch, 1);
    assert_eq!(lattice[1], 0);

    // ζ(s)L(s,χ₋₃) has coefficient Σ_{d|n} χ₋₃(d); each ideal has six generators.
    let mut ideals = [0; LIMIT as usize + 1];
    for d in 1..=LIMIT as usize {
        let character = [0, 1, -1][d % 3];
        for n in (d..ideals.len()).step_by(d) {
            ideals[n] += character;
        }
    }
    for (n, count) in ideals.iter().enumerate().skip(1) {
        assert_eq!(6 * count, lattice[4 * n], "norm {n}");
    }
    assert_eq!(
        [2, 3, 4, 7, 14, 21, 49].map(|n| lattice[4 * n]),
        [0, 6, 6, 12, 0, 12, 18]
    );
}

#[test]
fn tail_gluing_accepts_exactly_the_matching_normal_residue() {
    for k in 2..=8usize {
        let k_int = k as i128;
        for s in -k_int..k_int {
            let mut state = vec![0; k + 1];
            (state[0], state[1], state[k]) = (s + 1, -1, -s);
            let old: Poly = state[..k].iter().map(|u| k_int * u - s).collect();
            assert_eq!(reglue_tail(&old, s).as_ref(), Some(&state));

            let mut next = state;
            for u in &mut next[..k] {
                *u += 1;
            }
            next[k] -= k_int;
            assert_eq!(reglue_tail(&old, s + k_int), Some(next));
            for offset in 1..k_int {
                assert_eq!(reglue_tail(&old, s + offset), None, "k={k}, s={s}");
            }
        }
    }
}

#[test]
fn tail_gluing_keeps_the_rank_twelve_tip_reflection_integral() {
    let a = cartan(12);
    let kept: Vec<_> = (0..9).chain([11]).collect();
    let [alpha, beta]: [Poly; 2] = complement_basis(&a, &kept).try_into().unwrap();
    assert_eq!(beta, (0..12).map(|i| i128::from(i == 10)).collect::<Poly>());
    let gram = |v: &[i128], w: &[i128]| dot(v, &apply(&a, w));
    assert_eq!(gram(&alpha, &alpha), 2);
    assert_eq!(gram(&beta, &beta), 2);
    assert_eq!(gram(&alpha, &beta), -1);

    let mut state = alpha.clone();
    state[10] -= dot(&a[10], &state);
    assert_eq!(
        state,
        alpha
            .iter()
            .zip(&beta)
            .map(|(u, v)| u + v)
            .collect::<Poly>()
    );
    assert_eq!(gram(&state, &state), 2);
    assert_eq!(gram(&state, &alpha), 1); // projection is alpha / 2
    let twice_normal: Poly = state.iter().zip(&alpha).map(|(u, v)| 2 * u - v).collect();
    assert_eq!(gram(&twice_normal, &alpha), 0);
    assert_eq!(gram(&twice_normal, &twice_normal), 6); // normal has square 3/2
    assert_eq!(reglue_tail(&[1, -1], 1).as_deref(), Some(&[1, 0, -1][..]));
    assert_eq!(reglue_tail(&[1, -1], 0), None);

    state[10] -= dot(&a[10], &state);
    assert_eq!(state, alpha);
}

/// E₈ inside E₁₀: the chain nodes 0–6 and the branch node 9.
const E8_NODES: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 9];
/// The unity rung's null root (the affine E₈ marks) on the rank-10 nodes, zero
/// at node 8. Dropping node 8 gives it on the rank-9 nodes.
const NULL_ROOT: [i128; 10] = [2, 4, 6, 5, 4, 3, 2, 1, 0, 3];

/// Coordinates of a rank-10 root-lattice vector in the basis α₀,…,α₆, α₉, δ,
/// δ + α₈: the last vector carries node 8 and δ the rest of node 7.
fn split_coordinates(v: &[i128]) -> Poly {
    E8_NODES
        .iter()
        .map(|&k| v[k] - v[7] * NULL_ROOT[k])
        .chain([v[7] - v[8], v[8]])
        .collect()
}

fn apply(m: &[Poly], v: &[i128]) -> Poly {
    m.iter()
        .map(|row| row.iter().zip(v).map(|(x, y)| x * y).sum())
        .collect()
}

fn dot(u: &[i128], v: &[i128]) -> i128 {
    u.iter().zip(v).map(|(x, y)| x * y).sum()
}

#[cfg(test)]
#[path = "salem/exterior_impulse.rs"]
mod exterior_impulse;

/// The Cartan matrix of a star: node 0 is the center and each arm is a path of
/// `arms[k]` further nodes.
fn star(arms: [usize; 3]) -> Vec<Poly> {
    wide(Cartan::star(arms).unwrap().rows())
}

/// The matrix of the Coxeter element s₀s₁⋯sₙ₋₁ for the Cartan matrix `a`.
fn coxeter_element(a: &[Poly]) -> Vec<Poly> {
    wide(&Cartan::new(narrow(a)).unwrap().coxeter_element().unwrap())
}

fn product(a: &[Poly], b: &[Poly]) -> Vec<Poly> {
    a.iter()
        .map(|row| {
            (0..b[0].len())
                .map(|j| row.iter().zip(b).map(|(x, other)| x * other[j]).sum())
                .collect()
        })
        .collect()
}

/// det(xI − m), lowest power first, through the checked primitive.
fn characteristic(m: &[Poly]) -> Poly {
    cartan::characteristic_wide(m).unwrap()
}

#[test]
fn every_three_armed_star_blends_its_short_arm_law_with_the_reversal() {
    // The short-arm law: (x − 1)·P = x^b·M + (1 + x + … + x^(a−1)), with
    // M = x^(a+1) − x^a − … − 1 the (a+1)-nacci law.
    let law = |a: usize, b: usize| -> Poly {
        let mut blend = vec![0; a + b + 2];
        blend[a + b + 1] = 1;
        for c in &mut blend[b..=a + b] {
            *c -= 1;
        }
        for c in &mut blend[..a] {
            *c += 1;
        }
        let (law, remainder) = divide(&blend, 1);
        assert_eq!(remainder, 0, "{a}, {b}");
        law
    };
    assert_eq!(law(1, 1), [-1, 0, 1]);
    assert_eq!(law(1, 2), FORWARD);
    assert_eq!(law(1, 3), mul(&[1, 1], &[-1, 0, -1, 1]));
    assert_eq!(law(2, 2), mul(&[-1, -1, 1], &[1, 1, 1]));
    // Symmetric in the arms: (x − 1)²·P = x^(a+b+2) − 2x^(a+b+1) + x^a + x^b − 1.
    for a in 1..=5 {
        for b in 1..=5 {
            let mut symmetric = vec![0; a + b + 3];
            (symmetric[0], symmetric[a + b + 1], symmetric[a + b + 2]) = (-1, -2, 1);
            symmetric[a] += 1;
            symmetric[b] += 1;
            assert_eq!(mul(&[1, -2, 1], &law(a, b)), symmetric, "{a}, {b}");
            assert_eq!(law(a, b), law(b, a));
        }
    }
    // Each star's Coxeter element, built from its reflections, satisfies
    // (x − 1)·C = x^(r+2)·P − P*. The leaf recursion makes both sides affine
    // in each of x^a, x^b, x^r, so the corners a, b, r ∈ {1, 2} decide every
    // star. Swapping the two short arms relabels the star and P is symmetric
    // (asserted above), so (2, 1) follows from (1, 2); the rest of the range
    // is a spot check.
    for (a, b) in [(1, 1), (1, 2), (1, 3), (2, 2), (1, 4), (2, 3), (1, 5)] {
        let p = law(a, b);
        for r in 1..=20 {
            let mut blend = vec![0; r + a + b + 3];
            for (i, &c) in p.iter().enumerate() {
                blend[r + 2 + i] += c;
                blend[a + b - i] -= c;
            }
            let c = characteristic(&coxeter_element(&star([a, b, r])));
            assert_eq!(mul(&[-1, 1], &c), blend, "{a}, {b}, {r}");
        }
    }
    // Along b the laws climb toward the (a+1)-nacci root: golden, then
    // tribonacci. Plastic is golden's second rung.
    let root = |p: &[i128], ceiling: f64| -> f64 {
        let at = |x: f64| p.iter().rev().fold(0.0, |acc, &c| acc * x + c as f64);
        let (mut low, mut high) = (1.0, ceiling);
        for _ in 0..100 {
            let middle = (low + high) / 2.0;
            if at(middle) > 0.0 {
                high = middle;
            } else {
                low = middle;
            }
        }
        low
    };
    for (a, ceiling) in [
        (1, (1.0 + 5.0_f64.sqrt()) / 2.0),
        (2, 1.839_286_755_214_161),
    ] {
        let mut previous = 1.0;
        for b in 2..=30 {
            let next = root(&law(a, b), ceiling);
            assert!(previous < next && next < ceiling, "{a}, {b}");
            previous = next;
        }
        assert!(ceiling - previous < 1e-5, "{a}");
    }
    assert!((root(&law(1, 2), 2.0) - 1.324_717_957_244_746).abs() < 1e-15);
}

fn mul(a: &[i128], b: &[i128]) -> Poly {
    let mut product = vec![0; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            product[i + j] += x * y;
        }
    }
    product
}

use norms::{divide_mod, gcd_mod};

#[test]
fn forward_and_reciprocal_laws_close_into_one_trace_cubic() {
    for q in -6..=6 {
        let forward = [-1, -q, 0, 1];
        let reciprocal = [-1, 0, q, 1];
        // Swapping X and Z in X³ − qXZ² − Z³ gives −(X³ + qX²Z − Z³).
        let swapped: Poly = forward.iter().rev().map(|c| -c).collect();
        assert_eq!(swapped, reciprocal, "q = {q}");
        let both = mul(&forward, &reciprocal);
        assert!(both.iter().eq(both.iter().rev()), "q = {q}");
        assert_eq!(
            trace(&both),
            [-(q * q + 2 * q + 2), -(q + 3), q, 1],
            "q = {q}"
        );
    }
    let trace_at = |q: i128| trace(&mul(&[-1, -q, 0, 1], &[-1, 0, q, 1]));
    // Zero charge: the cube roots of unity give y = 2 and the double y = −1.
    assert_eq!(trace_at(0), mul(&[-2, 1], &mul(&[1, 1], &[1, 1])));
    // Golden charge: roots −1, φ, −1/φ give y = −2, ±√5.
    assert_eq!(trace_at(2), mul(&[2, 1], &[-5, 0, 1]));
    // Plastic: ρ + 1/ρ lies in (2.079, 2.080).
    let plastic = trace_at(1);
    assert!(scaled(&plastic, 2079, 1000) < 0 && scaled(&plastic, 2080, 1000) > 0);
}

/// The forward tick (2x³ + 1)/(3x² − q) on [X:Z].
fn forward_tick([x, z]: [i128; 2], q: i128) -> [i128; 2] {
    [2 * x.pow(3) + z.pow(3), 3 * x * x * z - q * z.pow(3)]
}

/// The reciprocal tick (2x³ + qx² + 1)/(3x² + 2qx) on [X:Z].
fn reciprocal_tick([x, z]: [i128; 2], q: i128) -> [i128; 2] {
    [
        2 * x.pow(3) + q * x * x * z + z.pow(3),
        3 * x * x * z + 2 * q * x * z * z,
    ]
}

#[test]
fn the_tick_marks_infinity_and_does_not_commute_with_inversion() {
    for q in -3..=3 {
        // ∞ = [1:0] is fixed.
        assert_eq!(forward_tick([1, 0], q), [2, 0]);
        // At w = 1/m, w'/w = m*z/x. Certify the polynomial identity
        // below at five points (degree ≤ 4); its linear remainder divided
        // by 2*x = 2*(2*m³ + 1) tends to zero, giving multiplier 3/2.
        for m in 1..=5 {
            let [x, z] = forward_tick([m, 1], q);
            assert_eq!(2 * m * z - 3 * x, -2 * q * m - 3);
        }
    }
    // At q = 1 and x = 3/2, reading the forward tick through x → 1/x gives
    // 9/43; the reciprocal tick gives 40/39.
    let [a, b] = forward_tick([2, 3], 1);
    let inverted = [b, a];
    let reciprocal = reciprocal_tick([3, 2], 1);
    assert_eq!(inverted[0] * 43, inverted[1] * 9);
    assert_eq!(reciprocal[0] * 39, reciprocal[1] * 40);
}

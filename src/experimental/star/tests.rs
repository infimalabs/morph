mod odd_polygon;

use super::*;
use crate::experimental::cartan::{Cartan, determinant};

fn tree_from_parents(parents: impl ExactSizeIterator<Item = usize>) -> Cartan {
    let n = parents.len();
    let mut form = vec![vec![0; n]; n];
    for (v, parent) in parents.enumerate() {
        form[v][v] = 2;
        if v != 0 {
            (form[v][parent], form[parent][v]) = (-1, -1);
        }
    }
    Cartan::new(form).unwrap()
}

#[test]
fn hidden_path_modes_match_all_pickup_masks() {
    for sites in 0..=8 {
        for mask in 0..(1 << sites) {
            let mut taps: Vec<_> = (1..=sites).filter(|i| mask & (1 << (i - 1)) != 0).collect();
            let expected: Vec<_> = (1..=sites)
                .filter(|j| taps.iter().all(|i| (i * j) % (sites + 1) == 0))
                .collect();
            taps.reverse();
            taps.extend_from_within(..);
            assert!(hidden_path_modes(sites, &taps).unwrap().eq(expected));
        }
    }
    assert!(hidden_path_modes(8, &[1, 9]).is_none());
    assert!(hidden_path_modes(8, &[0]).is_none());
    assert!(hidden_path_modes(u32::MAX, &[2]).unwrap().eq([1 << 31]));
}

#[test]
fn dark_path_control() {
    // Site j is pickup j+1. Clear the common sqrt(6) normalization.
    let mut modes = hidden_path_modes(8, &[3]).unwrap().map(|k| {
        std::array::from_fn(|j| match ((j as u32 + 1) * k) % 18 {
            3 | 6 => 1,
            12 | 15 => -1,
            _ => 0,
        })
    });
    let [plus, minus] = [(); 2].map(|_| modes.next().unwrap());
    assert!(modes.next().is_none());
    let hop = |v: [i32; 8]| {
        let mut out = [0; 8];
        for j in 0..7 {
            out[j] += v[j + 1];
            out[j + 1] += v[j];
        }
        out
    };
    assert_eq!(hop(plus), plus);
    assert_eq!(plus.iter().map(|x| x * x).sum::<i32>(), 6);
    assert_eq!(hop(minus), minus.map(|x| -x));

    let sign = |v: [i32; 8], mask: u8| {
        std::array::from_fn(|j| if mask & (1 << j) == 0 { v[j] } else { -v[j] })
    };
    let gray = [0u8, 1, 3, 2, 6, 7, 5, 4];
    let swap = |v| sign(v, 0b1010_1010);
    assert_eq!(swap(plus), minus);
    for (j, word) in gray.into_iter().enumerate() {
        let site = std::array::from_fn(|i| i32::from(i == j));
        let z = 1 - 2 * (word.count_ones() as i32 % 2);
        assert_eq!(swap(site), site.map(|x| z * x));
        assert_eq!(swap(hop(swap(site))), hop(site).map(|x| -x));
    }

    // On the code A²=I. One wait has cos(Jt)=3/5, sin(Jt)=4/5.
    // Apply the actual path to both quadratures; omit a 5 per wait.
    let wait = |(re, im)| {
        let (a, b) = (hop(re), hop(im));
        (
            std::array::from_fn(|i| 3 * re[i] + 4 * b[i]),
            std::array::from_fn(|i| 3 * im[i] - 4 * a[i]),
        )
    };
    let pulse = |(re, im)| (swap(re), swap(im));

    // Site rates in units of pi/(2T). At halfway the phases on the
    // occupied sites are (1 - i*rate)/sqrt(2), at T just -i*rate.
    let balanced = [1, -1, 0, -1, 1, 0, 1, -1];
    let one_side = [0, -2, 0, -2, 0, 0, 0, -2];
    let cost = |d: [i32; 8]| d.iter().map(|x| x * x).sum::<i32>();
    assert_eq!((cost(balanced), cost(one_side)), (6, 12));
    for j in 0..8 {
        assert_eq!(plus[j] * balanced[j], minus[j]);
        assert_eq!(minus[j] * balanced[j], plus[j]);
        assert_eq!(plus[j] * (1 + one_side[j]), minus[j]);
    }

    let v = std::array::from_fn(|i| 2 * plus[i] + minus[i]);
    let first = wait((v, [0; 8]));
    let echo = |pair| pulse(wait(pulse(pair)));
    assert_eq!(echo(first), (v.map(|x| 25 * x), [0; 8]));
    let late = echo(wait(first));
    assert_eq!(late, (first.0.map(|x| 25 * x), first.1.map(|x| 25 * x)));
    assert_ne!(late.1, [0; 8]);
    assert_eq!((late.0[2], late.1[2]), (0, 0));

    assert_eq!(sign(v, 1 << 2), v);
    let mut tip = sign(plus, 1 << 7);
    for _ in 0..5 {
        assert_eq!(tip[2], 0);
        tip = hop(tip);
    }
    assert_eq!(tip[2], -2);
}

#[test]
fn perturbed_path_pickup_margin() {
    assert!(hidden_path_modes(3, &[2]).unwrap().eq([2]));
    let root = 2.0_f64.sqrt();
    for a in [0.0_f64, 0.1] {
        let w = (1.0 - a * a).sqrt();
        let modes = [
            [(1.0 - a) / 2.0, -w / root, (1.0 + a) / 2.0],
            [w / root, -a, -w / root],
            [(1.0 + a) / 2.0, w / root, (1.0 - a) / 2.0],
        ];
        for (j, &[l, c, r]) in modes.iter().enumerate() {
            let energy = (j as f64 - 1.0) * root;
            let hv = [root * a * l + w * c, w * (l + r), w * c - root * a * r];
            for (v, h) in [l, c, r].into_iter().zip(hv) {
                assert!((energy * v - h).abs() < 1e-14);
            }
        }
        // In site coordinates U(t) = I - i sin(t√2) H/√2
        // + (cos(t√2) - 1) H²/2. Replay the complex taps on each mode.
        let apply = |[l, c, r]: [f64; 3]| [root * a * l + w * c, w * (l + r), w * c - root * a * r];
        let margin = |taps: &[usize]| {
            let mut gram = [[0.0; 3]; 3];
            for k in 0..3 {
                let (s, c) = (core::f64::consts::TAU * k as f64 / 3.0).sin_cos();
                for &i in taps {
                    let rows = modes.map(|v| {
                        let h = apply(v);
                        (v[i] + (c - 1.0) * apply(h)[i] / 2.0, -s * h[i] / root)
                    });
                    for (j, &(x, y)) in rows.iter().enumerate() {
                        for (l, &(u, v)) in rows.iter().enumerate() {
                            gram[j][l] += x * u + y * v;
                        }
                    }
                }
            }
            let mut least = f64::INFINITY;
            for (j, row) in gram.iter().enumerate() {
                for (l, &g) in row.iter().enumerate() {
                    let expected = if j == l {
                        3.0 * taps.iter().map(|&i| modes[j][i].powi(2)).sum::<f64>()
                    } else {
                        0.0
                    };
                    assert!((g - expected).abs() < 1e-13);
                }
                least = least.min(row[j]);
            }
            (least / (3 * taps.len()) as f64).sqrt()
        };
        let old = margin(&[1]);
        assert!((old - a).abs() < 1e-14);
        assert!((margin(&[1, 1]) - old).abs() < 1e-14);
        let added = margin(&[1, 0]);
        assert!((added - margin(&[1, 2])).abs() < 1e-14);
        assert!((added - (1.0 + a * a).sqrt() / 2.0).abs() < 1e-14);
        assert!(old < 2.0 * 0.06 && added > 2.0 * 0.06);
        assert_eq!(old > 2.0 * 0.04, a != 0.0);
        assert!(added < 2.0 * 0.26);
    }
}

/// The spectral radius of the Coxeter element s₀s₁⋯ in root
/// coordinates, each reflection v ↦ v − (αᵢ·v)αᵢ, by power iteration.
fn coxeter_radius(arms: [u32; 3]) -> f64 {
    let cartan = Cartan::star(arms.map(|arm| arm as usize)).unwrap();
    // Each simple reflection reads only its neighbors, even on long arms.
    let neighbors: Vec<Vec<usize>> = cartan
        .rows()
        .iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .filter_map(|(j, &c)| (c == -1).then_some(j))
                .collect()
        })
        .collect();
    let rank = cartan.rank();
    let mut v: Vec<f64> = (0..rank).map(|i| 1.0 + 0.1 * i as f64).collect();
    let mut radius = 0.0;
    for _ in 0..4000 {
        let before = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        for i in (0..rank).rev() {
            v[i] = neighbors[i].iter().map(|&j| v[j]).sum::<f64>() - v[i];
        }
        let after = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        radius = after / before;
        v.iter_mut().for_each(|x| *x /= after);
    }
    radius
}

#[test]
fn unity_factor_preserves_the_expanding_root() {
    for (a, b) in [(1, 2), (1, 3), (2, 2), (3, 3)] {
        let ladder = StarLadder::new(a, b).unwrap();
        let r = ladder.unreduced_limit_law();
        let (a, b) = (a as usize, b as usize);
        let mut numerator = vec![0; a + b + 3];
        numerator[0] = -1;
        numerator[a] += 1;
        numerator[b] += 1;
        numerator[a + b + 1] = -2;
        numerator[a + b + 2] = 1;
        assert_eq!(multiply(&[-1, 1], &r), numerator);
        assert_eq!(r, multiply(&[-1, 1], &ladder.limit_law()));
        assert!((largest_root(&r) - ladder.limit()).abs() < 1e-14);
    }
}

#[test]
fn the_short_arms_name_two_coefficient_laws() {
    // The law x³ + a·x² + b·x − 1, lowest power first.
    let law = |a: i64, b: i64| vec![-1, b, a, 1];
    let ladder = |a, b| StarLadder::new(a, b).unwrap().limit_law();
    assert_eq!(ladder(1, 2), law(0, -1));
    assert_eq!(ladder(1, 3), multiply(&[1, 1], &law(-1, 0)));
    // Golden is a rest of (0, −2) = (x + 1)(x² − x − 1); the star adds Φ3.
    assert_eq!(multiply(&[1, 1], &[-1, -1, 1]), law(0, -2));
    assert_eq!(ladder(2, 2), multiply(&[1, 1, 1], &[-1, -1, 1]));
    assert_eq!(ladder(3, 3), multiply(&[1, 1, 1, 1], &law(-1, -1)));
    for a in 1..=6 {
        for b in a..=6 {
            if let Some(ladder) = StarLadder::new(a, b) {
                let reduced = ladder.limit_law();
                let at_one: i64 = reduced.iter().sum();
                assert_eq!(at_one, 1 - i64::from(a * b));
                assert_eq!(ladder.unreduced_limit_law(), multiply(&[-1, 1], &reduced));
            }
        }
    }
    let roots = [
        (1, 2, 1.324_717_957),
        (1, 3, 1.465_571_232),
        (2, 2, 1.618_033_989),
    ];
    for (a, b, root) in roots {
        assert!((StarLadder::new(a, b).unwrap().limit() - root).abs() < 1e-9);
    }
    assert!((StarLadder::new(3, 3).unwrap().limit() - 1.839_286_755).abs() < 1e-9);
}

#[test]
fn the_plastic_ladder_is_the_e_series() {
    let ladder = StarLadder::new(2, 1).unwrap();
    assert_eq!(ladder.arms(), [1, 2]);
    // E10 is Lehmer's polynomial; E9 is affine and E8 finite.
    let lehmer = vec![1, 1, 0, -1, -1, -1, -1, -1, 0, 1, 1];
    assert_eq!(ladder.rung(6), Some(lehmer));
    assert_eq!(ladder.rung(5), None);
    assert_eq!(ladder.rung(4), None);
    // The value at 1 is the determinant 9 − n of the E_n lattice.
    for c in 6..=20 {
        let at_one: i64 = ladder.rung(c).unwrap().iter().sum();
        assert_eq!(at_one, 5 - i64::from(c));
    }
}

#[test]
fn scalar_stretch_needs_no_long_arm_coefficients() {
    for (a, b) in [(1, 2), (3, 3), (1, 63), (32, 32)] {
        let ladder = StarLadder::new(a, b).unwrap();
        let limit = largest_root(&ladder.limit_law());
        for c in [0, 1, 5, 6, 32, 64] {
            let expected = ladder.rung(c).map(|law| largest_root(&law));
            match (ladder.stretch(c), expected) {
                (Some(x), Some(y)) => assert!((x - y).abs() < 2e-15, "{a} {b} {c}"),
                (actual, expected) => assert_eq!(actual, expected),
            }
        }
        // At the largest finite arm the omitted term is far below one ulp.
        assert!((ladder.stretch(u32::MAX).unwrap() - limit).abs() < 2e-15);
        assert!((ladder.limit() - limit).abs() < 2e-15);
    }
}

#[test]
fn the_reflection_product_stretches_by_the_rung_root_and_climbs_to_the_limit() {
    for a in 1..=3 {
        for b in a..=3 {
            let Some(ladder) = StarLadder::new(a, b) else {
                assert_eq!((a, b), (1, 1));
                continue;
            };
            let limit = ladder.limit();
            let mut previous = 1.0;
            for c in 1..=24 {
                let Some(stretch) = ladder.stretch(c) else {
                    continue;
                };
                if c <= 12 {
                    let radius = coxeter_radius([a, b, c]);
                    assert!((stretch - radius).abs() < 1e-12, "{a} {b} {c}");
                }
                assert!(previous < stretch && stretch < limit, "{a} {b} {c}");
                previous = stretch;
            }
            // The slowest climb is plastic's: 4.9e−4 short at c = 24.
            assert!(limit - previous < 5e-4, "{a} {b}");
        }
    }
}

#[test]
fn three_affine_floors_and_one_shared_stretch() {
    for (a, b, floor, last_rank, last_stretch) in [
        (1, 2, 5, 18, 1.315_914),
        (1, 3, 3, 21, 1.464_501),
        (2, 2, 2, 21, 1.617_783),
    ] {
        let ladder = StarLadder::new(a, b).unwrap();
        let mut previous = 1.0;
        for c in floor - 1..=last_rank - 1 - a - b {
            let star = Star::new(a, b, c).unwrap();
            // The three deleted-hub paths have positive determinants p,q,s.
            // Only the remaining scalar can change the inertia.
            let [p, q, s] = [a, b, c].map(|arm| i64::from(arm + 1));
            let num = q * s + p * s + p * q - p * q * s;
            assert_eq!(num.cmp(&0), floor.cmp(&c));
            let form = Cartan::star([a, b, c].map(|arm| arm as usize)).unwrap();
            assert_eq!(form.determinant(), Some(num));
            if c <= floor {
                assert_eq!(ladder.stretch(c), None);
                continue;
            }
            let stretch = ladder.stretch(c).unwrap();
            assert!(previous < stretch && stretch < ladder.limit() && ladder.limit() < 2.0);
            previous = stretch;
            let mu = stretch.sqrt() + 1.0 / stretch.sqrt();
            // Eliminate adjacency equations from each free tip to the hub.
            let hub_sum: f64 = [a, b, c]
                .map(|arm| (0..arm).fold(0.0, |ratio, _| 1.0 / (mu - ratio)))
                .iter()
                .sum();
            assert!((hub_sum - mu).abs() < 1e-12);
            let law = star.coxeter_law();
            let inverse = law.iter().rev().fold(0.0, |v, &k| v / stretch + k as f64);
            assert!(inverse.abs() < 1e-12);
        }
        assert!((previous - last_stretch).abs() < 1e-6);
    }

    let shared = [1, 0, 0, -1, -1, -1, 0, 0, 1];
    let phi2 = [1, 1];
    let first = Star::new(1, 3, 4).unwrap();
    let second = Star::new(1, 2, 9).unwrap();
    assert_eq!(first.coxeter_law(), multiply(&shared, &phi2));
    assert_eq!(
        second.coxeter_law(),
        multiply(&first.coxeter_law(), &[1, 0, 0, 0, 1])
    );
    assert_eq!((first.determinant(), second.determinant()), (-2, -4));
}

#[test]
fn shared_star_families() {
    let law = |a, b, c| Star::new(a, b, c).unwrap().coxeter_law();
    // Clear denominators to get the exact sign of p(n/d).
    let value = |p: &[i64], n: i128, d: i128| {
        let mut scale = 1;
        let mut v = 0;
        for &c in p.iter().rev() {
            v = n * v + scale * i128::from(c);
            scale *= d;
        }
        v
    };
    for (k, cut) in [
        (4, None),
        (5, Some((47, 31))),
        (6, Some((25, 16))),
        (7, Some((19, 12))),
    ] {
        let (a, b, c) = (law(1, k, k), law(2, 2, k - 1), law(1, k - 1, 2 * k - 2));
        assert_eq!(
            multiply(&a, &[1; 3]),
            multiply(&b, &vec![1; k as usize + 1])
        );
        if let Some((n, d)) = cut {
            assert!(value(&a, n, d) > 0 && value(&c, n, d) < 0);
        } else {
            let shared = [1, 0, -1, -1, -1, 0, 1];
            assert_eq!(a, multiply(&shared, &[1; 5]));
            assert_eq!(b, multiply(&shared, &[1; 3]));
            assert_eq!(c, multiply(&shared, &[1; 6]));
        }
    }
}

#[test]
fn shared_star_families_from_the_viewer() {
    let f = |s: usize, d: usize, t: usize| {
        let law = Star::new((s - 1) as u32, (d - 1) as u32, (t - 1) as u32)
            .unwrap()
            .coxeter_law();
        multiply(&law, &[-1, 3, -3, 1])
    };
    let g = |s: usize, d: usize| {
        let mut p = vec![0; s + d + 2];
        for (i, c) in [
            (s + d + 1, 1),
            (s + d, -2),
            (s + 1, 1),
            (d, 1),
            (1, -2),
            (0, 1),
        ] {
            p[i] += c;
        }
        p
    };
    let binomial = |n: usize, constant| {
        let mut p = vec![0; n + 1];
        p[0] = constant;
        p[n] = 1;
        p
    };
    for m in 2..=8 {
        for n in 2..=8 {
            let shared = g(m, n + 1);
            assert_eq!(shared, g(n, m + 1));
            assert_eq!(f(m, n + 1, n + 1), multiply(&binomial(n + 1, -1), &shared));
            assert_eq!(f(m, n, m + n + 1), multiply(&binomial(m + n, -1), &shared));
        }
        assert_eq!(
            f(2, m, 2 * m + 4),
            multiply(&binomial(m + 1, 1), &f(2, m + 1, m + 2))
        );
        if m >= 3 {
            let doubled = multiply(&binomial(m, 1), &g(m, m + 1));
            assert_eq!(
                f(m - 1, 2 * m + 2, 2 * m + 2),
                multiply(&binomial(2 * m + 2, -1), &doubled)
            );
        }
    }
}

#[test]
fn complete_binary_trees_approach_the_degree_three_bound() {
    // Eliminate leaves first: pivot zᵢ − Σ 1/pivot(child). Negative pivots
    // count adjacency eigenvalues above z.
    let above = |depth: u32, z: f64| {
        let n = (1_usize << (depth + 1)) - 1;
        let mut pivot = vec![z; n];
        for i in (0..n).rev() {
            for c in [2 * i + 1, 2 * i + 2].into_iter().filter(|&c| c < n) {
                pivot[i] -= 1.0 / pivot[c];
            }
        }
        pivot.iter().filter(|&&p| p < 0.0).count()
    };
    let bound = 2.0 * 2f64.sqrt();
    let silver_squared = 3.0 + 2.0 * 2f64.sqrt();
    let mut previous = 0.0;
    for depth in 1..=12 {
        assert_eq!(above(depth, bound), 0, "depth {depth}");
        let (mut lo, mut hi) = (0.0, bound);
        for _ in 0..60 {
            let mid = (lo + hi) / 2.0;
            if above(depth, mid) > 0 {
                lo = mid
            } else {
                hi = mid
            }
        }
        let mu = (lo + hi) / 2.0;
        let levels = f64::from(depth + 2);
        assert!((mu - bound * (std::f64::consts::PI / levels).cos()).abs() < 1e-12);
        assert!(previous < mu && mu < bound, "depth {depth}");
        previous = mu;
        if mu > 2.0 {
            let root = (mu + (mu * mu - 4.0).sqrt()) / 2.0;
            assert!(root * root < silver_squared);
        }
    }
    // 2√2·(1 − cos(π/14)): the gap has shrunk to 0.0709.
    assert!(bound - previous < 0.071);
}

/// Eigenvalues of A² below, at and above 5, with multiplicity. Its
/// characteristic polynomial has real roots, so Descartes' rule on the
/// polynomial shifted by 5 counts them exactly.
fn around_five(adjacency: &[Vec<usize>]) -> (usize, usize, usize) {
    let n = adjacency.len();
    let mut a = vec![vec![0_i128; n]; n];
    for (v, row) in adjacency.iter().enumerate() {
        for &u in row {
            a[v][u] = 1;
        }
    }
    let times = |x: &[Vec<i128>], y: &[Vec<i128>]| -> Vec<Vec<i128>> {
        (0..n)
            .map(|i| {
                (0..n)
                    .map(|j| (0..n).map(|k| x[i][k] * y[k][j]).sum())
                    .collect()
            })
            .collect()
    };
    let square = times(&a, &a);
    // Faddeev–LeVerrier: det(yI − A²), constant term first.
    let mut law = vec![0_i128; n + 1];
    law[n] = 1;
    let mut product = vec![vec![0; n]; n];
    for k in 1..=n {
        let mut m = product;
        for (i, row) in m.iter_mut().enumerate() {
            row[i] += law[n - k + 1];
        }
        product = times(&square, &m);
        law[n - k] = -(0..n).map(|i| product[i][i]).sum::<i128>() / k as i128;
    }
    let mut shifted = vec![0_i128; n + 1];
    for (i, &c) in law.iter().enumerate() {
        let mut binomial = 1_i128;
        for (j, slot) in shifted.iter_mut().enumerate().take(i + 1) {
            *slot += c * binomial * 5_i128.pow((i - j) as u32);
            binomial = binomial * (i - j) as i128 / (j as i128 + 1);
        }
    }
    let at = shifted.iter().take_while(|&&c| c == 0).count();
    let signs: Vec<bool> = shifted[at..]
        .iter()
        .filter(|&&c| c != 0)
        .map(|&c| c > 0)
        .collect();
    let above = signs.windows(2).filter(|w| w[0] != w[1]).count();
    (n - at - above, at, above)
}

mod tree_shapes;
use tree_shapes::{canonical, nesting, trees_up_to};

#[test]
fn root_five_needs_ten_vertices_at_degree_three() {
    // √5 is the top adjacency eigenvalue exactly when 5 is a root of the
    // law of A² and no root lies above it.
    let witness = |tree: &Vec<Vec<usize>>| matches!(around_five(tree), (_, 1.., 0));
    let degree = |tree: &Vec<Vec<usize>>| tree.iter().map(Vec::len).max().unwrap();
    let three = trees_up_to(10, 3);
    let sizes: Vec<_> = three.iter().map(Vec::len).collect();
    assert_eq!(sizes, [1, 1, 1, 2, 2, 4, 6, 11, 18, 37]);
    for (size, trees) in three.iter().enumerate() {
        assert!(trees.iter().all(|tree| around_five(tree).2 == 0));
        let found: Vec<_> = trees.iter().filter(|tree| witness(tree)).collect();
        assert_eq!(found.len(), usize::from(size == 9), "{} vertices", size + 1);
        for tree in found {
            // A hub, its three neighbors, and two leaves on each neighbor.
            let mut degrees: Vec<usize> = tree.iter().map(Vec::len).collect();
            degrees.sort_unstable();
            assert_eq!(degrees, [1, 1, 1, 1, 1, 1, 3, 3, 3, 3]);
        }
    }

    let any = trees_up_to(10, usize::MAX);
    let sizes: Vec<_> = any.iter().map(Vec::len).collect();
    assert_eq!(sizes, [1, 1, 1, 2, 3, 6, 11, 23, 47, 106]);
    let first = |r: usize| {
        let hit = |trees: &Vec<Vec<Vec<usize>>>| {
            trees
                .iter()
                .filter(|tree| witness(tree) && degree(tree) == r)
                .count()
        };
        any.iter()
            .enumerate()
            .find_map(|(size, trees)| (hit(trees) > 0).then(|| (size + 1, hit(trees))))
    };
    // The five-leaf star at six vertices; four trees at nine for degree four.
    assert_eq!(
        [3, 4, 5, 6].map(first),
        [Some((10, 1)), Some((9, 4)), Some((6, 1)), None]
    );

    // A factor y − 5 does not make √5 the radius: join the centers of two
    // five-leaf stars through a new vertex.
    let mut double = vec![vec![1, 2], vec![0], vec![0]];
    for center in [1, 2] {
        for _ in 0..5 {
            let leaf = double.len();
            double[center].push(leaf);
            double.push(vec![center]);
        }
    }
    assert_eq!(around_five(&double), (9, 2, 2));
}

#[test]
fn three_five_node_arms_have_a_sextic_stretch() {
    let ladder = StarLadder::new(5, 5).unwrap();
    let turns = [1; 6]; // Φ₂ Φ₃ Φ₆
    let salem = [1, -1, -1, -1, -1, -1, 1];
    let rung = ladder.rung(5).unwrap();
    assert_eq!(rung, multiply(&multiply(&turns, &turns), &salem));
    assert_eq!(rung.iter().sum::<i64>(), -108);
    assert_eq!(
        ladder.limit_law(),
        multiply(&turns, &[-1, -1, -1, -1, -1, 1])
    );
    let stretch = ladder.stretch(5).unwrap();
    assert!((stretch - coxeter_radius([5; 3])).abs() < 1e-12);
    assert!((stretch - 1.946_856_268_272).abs() < 1e-12);
    assert!((ladder.limit() - 1.965_948_236_645).abs() < 1e-12);
}

#[test]
fn the_one_node_ceilings_are_hoffmans_limit_points() {
    let golden = (1.0 + 5f64.sqrt()) / 2.0;
    let reading = |stretch: f64| stretch.sqrt() + 1.0 / stretch.sqrt();
    let ceiling = |b| StarLadder::new(1, b).unwrap().limit();
    let mut previous = 1.0;
    for b in 2..=63 {
        // Hoffman's x^(b+1) − (1 + x + ⋯ + x^(b−1)), lowest power first.
        let mut hoffman = vec![-1; b as usize + 2];
        hoffman[b as usize] = 0;
        hoffman[b as usize + 1] = 1;
        assert_eq!(StarLadder::new(1, b).unwrap().limit_law(), hoffman, "{b}");
        if b <= 40 {
            let limit = ceiling(b);
            assert!(previous < limit && limit < golden, "{b}");
            previous = limit;
        }
    }
    assert!(golden - previous < 1e-8);
    // The (2, 2) ceiling is golden, read on the adjacency side as √(2 + √5).
    let top = StarLadder::new(2, 2).unwrap().limit();
    assert!((reading(top) - (2.0 + 5f64.sqrt()).sqrt()).abs() < 1e-12);
    // The second, third and fifth smallest Pisot numbers fall in the gaps.
    for (law, gap) in [
        (vec![-1, 0, 0, -1, 1], 2),
        (vec![-1, 0, 1, -1, -1, 1], 2),
        (vec![-1, 0, 1, 0, -1, -1, 1], 3),
    ] {
        let root = largest_root(&law);
        assert!(ceiling(gap) < root && root < ceiling(gap + 1), "{law:?}");
    }
}

// Keep the documented test paths in `star::tests`.
::core::include!("tests/spectra.rs");
::core::include!("tests/laws.rs");

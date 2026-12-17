//! Compare strip boundary propagation with signed cycle covers of the full graph.

// Choose the image of each row; skipping an unused column changes the parity.
fn covers<const N: usize>(a: &[[i64; N]; N], row: usize, free: usize) -> i64 {
    if free == 0 {
        return 1;
    }
    let mut sum = 0;
    let mut sign = 1;
    for col in 0..N {
        let bit = 1 << col;
        if free & bit != 0 {
            if a[row][col] != 0 {
                sum += sign * a[row][col] * covers(a, row + 1, free ^ bit);
            }
            sign = -sign;
        }
    }
    sum
}

fn determinant<const N: usize>(a: &[[i64; N]; N]) -> i64 {
    covers(a, 0, (1 << N) - 1)
}

type Cut<const K: usize> = ([i64; K], [i64; K]);

fn step<const K: usize>(z: i64, diagonal: bool, (u, v): Cut<K>) -> Cut<K> {
    let mut next = core::array::from_fn(|i| {
        let left = if i > 0 { u[i - 1] } else { 0 };
        let right = u.get(i + 1).copied().unwrap_or(0);
        z * u[i] - left - right - v[i]
    });
    let mut flux = u;
    if diagonal {
        // B = I + e₀e₁ᵀ: apply B⁻¹ on the new column, Bᵀ on the old.
        next[0] -= next[1];
        flux[1] += u[0];
    }
    (next, flux)
}

fn strip<const K: usize, const N: usize>(z: i64, diagonal: bool) -> i64 {
    let mut boundary = [[0; K]; K];
    for (j, column) in boundary.iter_mut().enumerate() {
        let mut cut = (core::array::from_fn(|i| i64::from(i == j)), [0; K]);
        for slice in 0..N / K {
            cut = step(z, diagonal && slice == 0, cut);
        }
        *column = cut.0;
    }
    // Independent whole-graph pencil, including the undirected link (0,K+1).
    let pencil: [[i64; N]; N] = core::array::from_fn(|i| {
        core::array::from_fn(|j| {
            let (a, b) = (i.min(j), i.max(j));
            if a == b {
                z
            } else if b - a == K
                || (b - a == 1 && a / K == b / K)
                || (diagonal && a == 0 && b == K + 1)
            {
                -1
            } else {
                0
            }
        })
    });
    let got = determinant(&boundary);
    assert_eq!(
        got,
        determinant(&pencil),
        "width={K} pitch={z} link={diagonal}"
    );
    got
}

#[test]
fn strip_transfer_counts_product_and_diagonal_strips_even_at_pivot_poles() {
    assert_eq!(strip::<2, 4>(3, false), 45);
    let path3 = |x: i64| x * x * x - 2 * x;
    let mut differs = [false; 2];
    // More pitches than the maximum degree nine of a three-column pencil.
    for z in -5..=5 {
        let two = path3(z - 1) * path3(z + 1);
        // P₃(z±√2) = z³+4z ± 3z²√2; take the conjugate product.
        let three = path3(z) * ((z * z * z + 4 * z).pow(2) - 2 * (3 * z * z).pow(2));
        assert_eq!(strip::<2, 6>(z, false), two);
        assert_eq!(strip::<3, 9>(z, false), three);
        differs[0] |= strip::<2, 6>(z, true) != two;
        differs[1] |= strip::<3, 9>(z, true) != three;
    }
    assert_eq!(differs, [true, true]);
}

#[test]
fn strip_transfer_preserves_the_boundary_pairing_even_with_a_diagonal() {
    let basis: [Cut<3>; 6] = core::array::from_fn(|j| {
        (
            core::array::from_fn(|i| i64::from(i == j)),
            core::array::from_fn(|i| i64::from(i + 3 == j)),
        )
    });
    let area =
        |(u, v): Cut<3>, (p, q): Cut<3>| (0..3).map(|i| u[i] * q[i] - v[i] * p[i]).sum::<i64>();
    for x in basis {
        for y in basis {
            for diagonal in [false, true] {
                assert_eq!(area(step(3, diagonal, x), step(3, diagonal, y)), area(x, y));
            }
        }
    }
}

#[test]
fn strip_transfer_star_and_triangle_have_the_same_boundary_currents() {
    let w = [2, 3, 5];
    let d: i64 = w.iter().sum();
    for j in 0..3 {
        let u = core::array::from_fn::<_, 3, _>(|i| i64::from(i == j));
        let hub_times_d: i64 = (0..3).map(|i| w[i] * u[i]).sum();
        for i in 0..3 {
            let star = w[i] * (d * u[i] - hub_times_d);
            let triangle: i64 = (0..3).map(|k| w[i] * w[k] * (u[i] - u[k])).sum();
            assert_eq!(star, triangle);
        }
    }
}

type Matrix = Vec<Vec<i128>>;

fn times(a: &Matrix, b: &Matrix) -> Matrix {
    a.iter()
        .map(|row| {
            (0..b[0].len())
                .map(|j| row.iter().zip(b).map(|(x, r)| x * r[j]).sum())
                .collect()
        })
        .collect()
}

fn strip_det(rows: &mut [impl AsMut<[i128]>]) -> i128 {
    morph::determinant_in_place(rows).expect("square strip pencil fits i128")
}

/// det(xI − T), constant term first, by Faddeev–LeVerrier.
fn law(t: &Matrix) -> Vec<i128> {
    let n = t.len();
    let mut c = vec![0; n + 1];
    c[n] = 1;
    // T·M for M₀ = 0; then M_k = T·M_(k−1) + c_(n−k+1)·I.
    let mut product = vec![vec![0; n]; n];
    for k in 1..=n {
        let mut m = product;
        for (i, row) in m.iter_mut().enumerate() {
            row[i] += c[n - k + 1];
        }
        product = times(t, &m);
        let trace: i128 = (0..n).map(|i| product[i][i]).sum();
        c[n - k] = -trace / k as i128;
    }
    c
}

/// The product T of one period of steps; column j is the image of basis cut j.
fn period<const K: usize>(z: i64, pattern: &[bool]) -> Matrix {
    let columns: Matrix = (0..2 * K)
        .map(|j| {
            let mut cut: Cut<K> = (
                core::array::from_fn(|i| i64::from(i == j)),
                core::array::from_fn(|i| i64::from(i + K == j)),
            );
            for &diagonal in pattern {
                cut = step(z, diagonal, cut);
            }
            cut.0.iter().chain(&cut.1).map(|&x| i128::from(x)).collect()
        })
        .collect();
    (0..2 * K)
        .map(|i| columns.iter().map(|c| c[i]).collect())
        .collect()
}

/// zI − A(w) for the ring closing one period, whose last link carries w and
/// its transpose 1/w; the first block row is scaled by w to stay integral.
fn ring<const K: usize>(z: i64, pattern: &[bool], w: i128) -> Matrix {
    let n = pattern.len() * K;
    let mut m = vec![vec![0; n]; n];
    let mut put = |i: usize, j: usize, c: i64, power: i32| {
        m[i][j] += i128::from(c) * w.pow((power + i32::from(i < K)) as u32);
    };
    for (slice, &diagonal) in pattern.iter().enumerate() {
        let (here, next) = (slice * K, (slice + 1) % pattern.len() * K);
        let wrap = i32::from(next == 0);
        for a in 0..K {
            put(here + a, here + a, z, 0);
            if a + 1 < K {
                put(here + a, here + a + 1, -1, 0);
                put(here + a + 1, here + a, -1, 0);
            }
            // B = I, or I + e₀e₁ᵀ with the diagonal, as in `step`.
            for b in 0..K {
                if a == b || (diagonal && a == 0 && b == 1) {
                    put(here + a, next + b, -1, wrap);
                    put(next + b, here + a, -1, -wrap);
                }
            }
        }
    }
    m
}

#[test]
fn strip_ring_and_period_transfer_share_one_law() {
    fn check<const K: usize>() {
        let sign = if K.is_multiple_of(2) { 1 } else { -1 };
        for pattern in [&[false][..], &[true], &[true, false], &[false, true, true]] {
            for z in -3..=5 {
                let t = period::<K>(z, pattern);
                // Both sides are polynomials of degree at most 2K in w.
                for w in 2..=2 * K as i128 + 2 {
                    let mut shifted: Matrix = t
                        .iter()
                        .map(|row| row.iter().map(|x| -x).collect())
                        .collect();
                    for (i, row) in shifted.iter_mut().enumerate() {
                        row[i] += w;
                    }
                    assert_eq!(
                        strip_det(&mut ring::<K>(z, pattern, w)),
                        sign * strip_det(&mut shifted),
                        "width={K} pattern={pattern:?} pitch={z} w={w}"
                    );
                }
            }
        }
    }
    check::<2>();
    check::<3>();
}

#[test]
fn strip_dimer_termination_selects_the_decaying_zero_mode() {
    for (a, b) in [(1_i64, 2_i64), (2, 1), (1, 1)] {
        for z in -3..=3 {
            // M = ab T: propagate the two basis cuts without integer division.
            let step = |c, (u, v)| (z * u - v, c * c * u);
            let (p, r) = step(b, step(a, (1, 0)));
            let (q, s) = step(b, step(a, (0, 1)));
            assert_eq!(p + s, z * z - a * a - b * b);
            for w in [-2, -1, 1, 2] {
                let ring = determinant(&[[w * z, -(w * a + b)], [-(a + b * w), z]]);
                let t = a * b * w;
                assert_eq!(determinant(&[[t - p, -q], [-r, t - s]]), -a * b * ring);
            }
        }

        // Launch from the missing site u₀=0; all amplitudes below are dyadic.
        let (a, b) = (a as f64, b as f64);
        let (mut prev, mut u, mut mass) = (0.0, 1.0, 0.0);
        for n in 1..=16 {
            mass += u * u;
            let (incoming, outgoing) = if n % 2 == 1 { (b, a) } else { (a, b) };
            (prev, u) = (u, -incoming * prev / outgoing);
            if n % 2 == 1 {
                assert_eq!(u, 0.0); // exact right Dirichlet condition for odd length
            } else {
                let cells = n / 2;
                assert_eq!(u, (-a / b).powi(cells));
                assert_ne!(u, 0.0); // even chain: no exact zero eigenvalue
                if a < b {
                    assert_eq!(0.75 * mass, 1.0 - 0.25_f64.powi(cells));
                } else if a == b {
                    assert_eq!(mass, f64::from(cells));
                } else {
                    assert_eq!(3.0 * mass, 4.0_f64.powi(cells) - 1.0);
                }
            }
        }
    }
}

#[test]
fn strip_band_current_separates_a_standing_edge_from_a_crossing() {
    // Both determinants at pitch −2 contain (w+1)², exactly twice.
    for w in 1_i128..=5 {
        let edge = (w + 1).pow(2);
        assert_eq!(strip_det(&mut ring::<1>(-2, &[false], w)), -edge);
        assert_eq!(
            strip_det(&mut ring::<2>(-2, &[true], w)),
            edge * (w * w + w + 1)
        );
    }

    // Differentiate the actual ring pencil at real w=±1, on a mode.
    // Each scaled entry has degree ≤2, so the central difference is exact.
    fn current<const K: usize>(links: &[bool], w: i128, u: &[(i128, i128)]) -> (i128, i128) {
        let center = ring::<K>(-2, links, w);
        let high = ring::<K>(-2, links, w + 1);
        let low = ring::<K>(-2, links, w - 1);
        let mut flux = 0;
        for (i, &(re, im)) in u.iter().enumerate() {
            let mut residual = (0, 0);
            for (j, &(x, y)) in u.iter().enumerate() {
                residual.0 += center[i][j] * x;
                residual.1 += center[i][j] * y;
                // A′ = −iw ∂w(zI−A). Unscale the first K rows;
                // differentiating the row scale contributes zero on the mode.
                let phase = if i < K { 1 } else { w };
                flux += phase * (high[i][j] - low[i][j]) / 2 * (re * y - im * x);
            }
            assert_eq!(residual, (0, 0));
        }
        (flux, u.iter().map(|&(x, y)| x * x + y * y).sum())
    }

    assert_eq!(current::<1>(&[false], -1, &[(1, 0)]), (0, 1));
    for sign in [-1, 1] {
        let v = [(1, 0), (0, sign)];
        assert_eq!(current::<2>(&[true], -1, &v), (2 * sign, 2));
        let doubled = [v[0], v[1], (-1, 0), (0, -sign)];
        assert_eq!(current::<2>(&[true; 2], 1, &doubled), (2 * sign, 4));
    }
}

#[test]
fn strip_ring_with_a_row_swap_has_negative_link_determinant() {
    // Width two, H = B = the row swap. The scaled ring pencil is
    // wz I − (w²+w+1)B, while T has blocks BD, −B, B, 0.
    for z in -3..=5 {
        let transfer = law(&vec![
            vec![-1, z, 0, -1],
            vec![z, -1, -1, 0],
            vec![0, 1, 0, 0],
            vec![1, 0, 0, 0],
        ]);
        // At s = 2 cos θ the unscaled ring is zI − (1+s)B.
        // Multiply its signed determinant by det B = −1 to read Q(s).
        let q = |s: i128| -strip_det(&mut [[z, -1 - s], [-1 - s, z]]);
        let c = q(0);
        let b = q(1) - 1 - c;
        assert_eq!(transfer, [1, b, c + 2, b, 1]);
        for w in 1_i128..=5 {
            let ring_det = (w * z).pow(2) - (w * w + w + 1).pow(2);
            let transfer_det = transfer.iter().rev().fold(0, |acc, c| acc * w + c);
            assert_eq!(ring_det, -transfer_det);
        }
    }
}

#[test]
fn strip_ring_three_cosines_recover_the_sextic() {
    for z in -3..=5 {
        // One column with B = I + e₀e₁ᵀ. The unscaled Hermitian ring
        // has diagonal z−s and adjacent edge products |1+w|²=2+s, 1.
        // A tridiagonal determinant needs only those products.
        let residual = |s: i128| {
            let d = i128::from(z) - s;
            let reading = strip_det(&mut [[d, -1, 0], [-2 - s, d, -1], [0, -1, d]]);
            -reading - s.pow(3) // (−1)³ det B = −1; remove the monic term
        };
        let (lo, c, hi) = (residual(-1), residual(0), residual(1));
        assert_eq!((hi - lo) % 2, 0);
        let b = (hi - lo) / 2;
        let a = hi - b - c;
        assert_eq!(
            law(&period::<3>(z, &[true])),
            [1, a, b + 3, c + 2 * a, b + 3, a, 1]
        );
    }
}

#[test]
fn strip_ring_one_cosine_can_hide_an_expanding_pair() {
    // Width two, z=0, B=I: the two direct ring pencils are −H−sI.
    let first = |s: i128| strip_det(&mut [[-1 - s, 0], [0, -1 - s]]);
    let second = |s: i128| strip_det(&mut [[-1 - s, -1], [-1, -2 - s]]);
    assert_eq!((first(0), second(0)), (1, 1)); // w = i or −i
    assert_eq!((first(1), second(1)), (4, 5));
    // First Q=(s+1)². Second Q is monic and changes sign left of −2:
    // that trace gives a reciprocal pair with one modulus above one.
    assert_eq!((second(-3), second(-2)), (1, -1));
}

/// x²·t(x + 1/x) = x⁴ + c₁x³ + c₂x² + c₁x + 1 for t(s) = s² + c₁s + c₂ − 2;
/// it is a quartic Salem law when t has one root above 2, the other inside
/// (−2, 2), and both irrational.
fn quartic_salem(c: &[i128]) -> bool {
    assert!(c.len() == 5 && c.iter().eq(c.iter().rev()));
    let t = |s: i128| s * s + c[1] * s + c[2] - 2;
    let discriminant = c[1] * c[1] - 4 * (c[2] - 2);
    let square = (0..=discriminant).any(|r| r * r == discriminant);
    t(2) < 0 && 0 < t(-2) && !square
}

#[test]
fn strip_interference_current_survives_every_cut() {
    // Seed at sites 0 and 1, then propagate the field, not the closed-form flux.
    for (a, b, expected) in [
        ([1.0, 0.0], [0.0, 0.0], 0.0),
        ([0.0, 0.0], [0.0, 1.0], 0.0),
        ([1.0, 0.0], [1.0, 0.0], 0.0),
        ([1.0, 0.0], [0.0, 1.0], 3.0),
        ([1.0, 0.0], [0.0, -1.0], -3.0),
        ([1.0, 2.0], [-2.0, 3.0], 21.0),
    ] {
        let mut u = [a[0] + b[0], a[1] + b[1]];
        let mut v = [2.0 * a[0] + 0.5 * b[0], 2.0 * a[1] + 0.5 * b[1]];
        for _ in 0..12 {
            assert_eq!(-2.0 * (u[0] * v[1] - u[1] * v[0]), expected);
            (u, v) = (v, [2.5 * v[0] - u[0], 2.5 * v[1] - u[1]]);
        }
    }
}

#[test]
fn strip_local_window_mass_separates_a_crossing_from_an_edge() {
    use std::f64::consts::{PI, TAU};

    let counts = |m: u32, shift: f64, eps: f64| {
        let (mut edge, mut crossing, mut elsewhere) = (0_u32, 0_u32, 0_u32);
        for j in 0..m {
            let theta = TAU * (f64::from(j) + shift) / f64::from(m);
            let (sin, cos) = theta.sin_cos();
            let center = 2.0 * cos + 2.0;
            let gap = (1.0 + cos).hypot(sin);
            let hits = [center + gap, center - gap]
                .iter()
                .filter(|z| z.abs() <= eps)
                .count() as u32;
            if (theta - PI).abs() <= 0.25 {
                edge += u32::from(center.abs() <= eps);
                crossing += hits;
            } else {
                elsewhere += hits;
            }
        }
        (edge, crossing, elsewhere)
    };
    let m = 1_u32 << 15;
    for eps in [1.0 / 32.0_f64, 1.0 / 128.0, 1.0 / 512.0] {
        let width = |t: f64| 2.0 * (t / 2.0).asin() / PI;
        let bound = |e: f64| 2.0 * eps / (1.0 + (1.0 + e).sqrt());
        let local = width(bound(4.0 * eps)) + width(bound(-4.0 * eps));
        // Two further intervals on the lower band around t=1.
        let other = width((1.0 + (1.0 + 4.0 * eps).sqrt()) / 2.0)
            - width((1.0 + (1.0 - 4.0 * eps).sqrt()) / 2.0);
        let (edge, crossing, elsewhere) = counts(m, 0.5, eps);
        for (n, mass, intervals) in [
            (edge, width(eps.sqrt()), 1.0),
            (crossing, local, 2.0),
            (elsewhere, other, 2.0),
        ] {
            assert!((f64::from(n) - f64::from(m) * mass).abs() <= intervals);
        }
    }
    assert_eq!(counts(32, 0.5, 1.0 / 512.0).1, 0);
    assert_eq!(counts(32, 0.0, 1.0 / 512.0).1, 2);
}

#[test]
fn strip_jordan_drift_depends_on_the_eigenspace_not_the_double_root() {
    assert_eq!(law(&period::<1>(-2, &[false])), [1, 2, 1]);
    assert_eq!(law(&period::<2>(-2, &[true])), [1, 3, 4, 3, 1]);
    let mut edge = ([0], [1]);
    // Independent antiperiodic cuts (e_j, −Bᵀe_j) at the crossing.
    let basis = [([1, 0], [-1, -1]), ([0, 1], [0, -1])];
    let mut crossing = basis;
    for n in 0..=12 {
        let sign = if n % 2 == 0 { 1 } else { -1 };
        assert_eq!(edge, ([sign * n], [sign * (1 - n)]));
        edge = step(-2, false, edge);
        for (cut, (u, v)) in crossing.iter_mut().zip(basis) {
            assert_eq!(*cut, (u.map(|x| sign * x), v.map(|x| sign * x)));
            *cut = step(-2, true, *cut);
        }
    }
}

#[test]
fn strip_with_a_diagonal_every_step_distinguishes_salem_radius_from_salem_law() {
    let mut single_pair = Vec::new();
    let mut salem_radii = Vec::new();
    for z in -8..=10 {
        let t = period::<2>(z, &[true]);
        let c = law(&t);
        let z = i128::from(z);
        assert_eq!(c, [1, -(2 * z + 1), z * z, -(2 * z + 1), 1]);
        if quartic_salem(&c) {
            single_pair.push(z);
            salem_radii.push(z);
        } else if 4 * z + 9 < 0 {
            // Nonreal transfer traces. The exterior square has all six pair
            // products, including r², 1/r², u², 1/u² and two copies of 1.
            let pairs = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
            let exterior = pairs
                .iter()
                .map(|&(i, j)| {
                    pairs
                        .iter()
                        .map(|&(k, l)| t[i][k] * t[j][l] - t[i][l] * t[j][k])
                        .collect()
                })
                .collect();
            // Candidate radius law h(x) = x⁴ + a x³ + b x² + a x + 1.
            let (a, b) = (z + 2, 2 * z + 3);
            let radius_law = [1, a, b, a, 1];
            assert!(quartic_salem(&radius_law));
            if z == -3 {
                assert_eq!(radius_law, [1, -1, -3, -1, 1]);
                assert_eq!(c, [1, 5, 9, 5, 1]);
            }
            // h(x)h(−x) as a polynomial in x², then append (x−1)².
            let v = 2 * b - a * a;
            let m = b * b + 2 - 2 * a * a;
            let side = m - 2 * v + 1;
            let squared = [1, v - 2, side, 2 * v - 2 * m, side, v - 2, 1];
            assert_eq!(law(&exterior), squared);
            salem_radii.push(z);
        }
    }
    assert_eq!(single_pair, [1, 2, 3]);
    assert_eq!(salem_radii, [-8, -7, -6, -5, -4, -3, 1, 2, 3]);
}

#[test]
fn strip_over_a_four_node_path_has_salem_radius_with_one_or_two_expanding_pairs() {
    let smaller_salem = [1, -3, 3, -3, 1];
    assert!(quartic_salem(&smaller_salem));
    for (z, other) in [(1, [1, -1, 1, -1, 1]), (2, [1, -5, 7, -5, 1])] {
        // At pitch 1 the other factor is Φ₁₀; at 2 it carries the largest
        // trace 2+φ and both factors are Salem.
        assert_eq!(quartic_salem(&other), z == 2);
        let mut product = vec![0; 9];
        for (i, a) in other.iter().enumerate() {
            for (j, b) in smaller_salem.iter().enumerate() {
                product[i + j] += a * b;
            }
        }
        assert_eq!(law(&period::<4>(z, &[false])), product);
    }
}

#[test]
fn strip_boundary_log_average_resolves_distinct_and_tied_gains() {
    // One column: the diagonal entries are z - h, h = w + 1/w.
    // The product of the off-diagonals is 1, or (1+w)(1+1/w) = 2+h.
    let mean = |z: f64, diagonal: bool, radius: f64, samples: u32| {
        let inv = radius.recip();
        let mut total = 0.0;
        for j in 0..samples {
            let (sin, cos) = (std::f64::consts::TAU * f64::from(j) / f64::from(samples)).sin_cos();
            let (hr, hi) = ((radius + inv) * cos, (radius - inv) * sin);
            let x = z - hr;
            let (br, bi) = if diagonal { (2.0 + hr, hi) } else { (1.0, 0.0) };
            let modulus = (x * x - hi * hi - br).hypot(-2.0 * x * hi - bi);
            if modulus == 0.0 {
                return None;
            }
            total += modulus.ln();
        }
        Some(total / f64::from(samples))
    };
    let tie = (((1.0 + 21.0_f64.sqrt()) / 2.0) / 2.0).acosh();
    for (z, diagonal, gains) in [
        (5.0, false, [2.0_f64.acosh(), 3.0_f64.acosh()]),
        (-3.0, true, [tie, tie]),
    ] {
        for radius in [0.125_f64, 1.0, 2.0, 4.5, 8.0] {
            let s = radius.ln().abs();
            let expected: f64 = gains.iter().map(|&g| g.max(s)).sum();
            let gap = (s - gains[0]).abs().min((s - gains[1]).abs());
            for n in [32, 256] {
                let m = f64::from(n);
                let bound = -4.0 / m * (-(-m * gap).exp()).ln_1p();
                let got = mean(z, diagonal, radius, n).unwrap();
                assert!(
                    (got - expected).abs() <= bound + 2e-14,
                    "z={z} R={radius} n={n}"
                );
            }
        }
    }
    assert_eq!(mean(3.0, false, 1.0, 32), None);
}

/// Eigenvalues of a symmetric integer matrix below, at and above x = a/b,
/// with multiplicity. The roots of det(tI − A) are real, so Descartes' rule
/// is exact on b^n·det((a + s)/b · I − A), whose roots are s = bλ − a.
fn split(m: &Matrix, a: i128, b: i128) -> (usize, usize, usize) {
    let c = law(m);
    let n = c.len() - 1;
    let mut shifted = vec![0_i128; n + 1];
    for (i, &ci) in c.iter().enumerate() {
        let mut binomial = 1_i128;
        for (j, slot) in shifted[..=i].iter_mut().enumerate() {
            *slot += ci * binomial * a.pow((i - j) as u32) * b.pow((n - i) as u32);
            binomial = binomial * (i - j) as i128 / (j as i128 + 1);
        }
    }
    let at = shifted.iter().take_while(|&&x| x == 0).count();
    let signs: Vec<bool> = shifted[at..]
        .iter()
        .filter(|&&x| x != 0)
        .map(|&x| x > 0)
        .collect();
    let above = signs.windows(2).filter(|w| w[0] != w[1]).count();
    (n - above - at, at, above)
}

/// A chain with the given bond weights, closed by `close` between its ends
/// (0 leaves it open).
fn chain(bonds: &[i128], close: i128) -> Matrix {
    let n = bonds.len() + 1;
    let mut m = vec![vec![0; n]; n];
    for (i, &t) in bonds.iter().enumerate() {
        m[i][i + 1] = t;
        m[i + 1][i] = t;
    }
    m[0][n - 1] += close;
    m[n - 1][0] += close;
    m
}

/// p columns of two rows joined across, linked by B = I + e₁e₂ᵀ; the closing
/// link carries the real phase w (0 leaves the strip open).
fn two_row(p: usize, w: i128) -> Matrix {
    let mut m = vec![vec![0; 2 * p]; 2 * p];
    let mut link = |from: usize, to: usize, scale: i128| {
        for (r, c) in [(0, 0), (1, 1), (0, 1)] {
            m[2 * from + r][2 * to + c] += scale;
            m[2 * to + c][2 * from + r] += scale;
        }
    };
    for j in 0..p - 1 {
        link(j, j + 1, 1);
    }
    link(p - 1, 0, w);
    for j in 0..p {
        m[2 * j][2 * j + 1] = 1;
        m[2 * j + 1][2 * j] = 1;
    }
    m
}

#[test]
fn strip_seam_moves_each_count_by_at_most_the_link_rank() {
    // Cumulative counts #{λ < x} and #{λ ≤ x}; the seam has inertia (r, r).
    let check = |open: &Matrix, ring: &Matrix, rank: usize| {
        for a in -50..=50 {
            let (lo, eq, _) = split(open, a, 10);
            let (rlo, req, _) = split(ring, a, 10);
            assert!(
                lo.abs_diff(rlo) <= rank && (lo + eq).abs_diff(rlo + req) <= rank,
                "x={a}/10"
            );
        }
    };
    check(&chain(&[1; 7], 0), &chain(&[1; 7], 1), 1);
    check(&chain(&[1; 7], 0), &chain(&[1; 7], -1), 1);
    for w in [1, -1] {
        check(&two_row(4, 0), &two_row(4, w), 2);
    }

    // Both one-sided bounds are attained on the eight-node path and cycle:
    // at 19/10 the cycle's top eigenvalue 2 has left; at 0 its double zero
    // sits one below in the strict count and one above in the closed count.
    let (path, cycle) = (chain(&[1; 7], 0), chain(&[1; 7], 1));
    assert_eq!(
        (split(&path, 19, 10), split(&cycle, 19, 10)),
        ((8, 0, 0), (7, 0, 1))
    );
    assert_eq!(
        (split(&path, 2, 1), split(&cycle, 2, 1)),
        ((8, 0, 0), (7, 1, 0))
    );
    assert_eq!(
        (split(&path, 0, 1), split(&cycle, 0, 1)),
        ((4, 0, 4), (3, 2, 3))
    );

    // Rank two: closing three columns puts two modes at −2 and three at 0.
    // The cumulative count through −2 gains two; the open interval loses four.
    let (open, ring) = (two_row(3, 0), two_row(3, 1));
    let counts = |m: &Matrix| {
        let (below, at, _) = split(m, -2, 1);
        let through_lower = below + at;
        (through_lower, split(m, 0, 1).0 - through_lower)
    };
    assert_eq!((counts(&open), counts(&ring)), ((0, 4), (2, 0)));
}

#[test]
fn strip_seam_keeps_the_bulk_count_but_not_the_gap_modes() {
    // Bonds 1, 2, …, 1 open; the ring closes with 2. Its bands are ±|1 + 2e^(iq)|,
    // so nothing lies strictly inside (−1, 1); the open chain keeps two end modes
    // there, both inside (−1/2, 1/2): an interval count moves by 2r = 2.
    let bonds = [1, 2, 1, 2, 1, 2, 1];
    let (open, ring) = (chain(&bonds, 0), chain(&bonds, 2));
    let inside =
        |m: &Matrix, a: i128, b: i128| split(m, b, 2).0 - (split(m, a, 2).0 + split(m, a, 2).1);
    assert_eq!((inside(&open, -1, 1), inside(&ring, -1, 1)), (2, 0));
    assert_eq!((inside(&open, -2, 2), inside(&ring, -2, 2)), (2, 0));
    // The cumulative count at the gap's center does not see the loss.
    assert_eq!(
        (split(&open, 0, 1), split(&ring, 0, 1)),
        ((4, 0, 4), (4, 0, 4))
    );
}

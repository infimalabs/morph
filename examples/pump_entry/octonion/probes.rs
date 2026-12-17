//! Probes that distinguish two octonion actions, including comparisons
//! made relative to the image of the unit.
use super::{Oct, mul, unit};

const ZERO: Oct = [0; 8];

fn dot(a: &Oct, b: &Oct) -> i64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn imaginary(a: &Oct) -> Oct {
    let mut v = *a;
    v[0] = 0;
    v
}

/// Grouping defect on one probe: (ab)x − a(bx).
fn defect(a: &Oct, b: &Oct, x: &Oct) -> Oct {
    let (first, second) = (mul(&mul(a, b), x), mul(a, &mul(b, x)));
    std::array::from_fn(|k| first[k] - second[k])
}

/// ‖D‖² = 4|Im a × Im b|², by Lagrange's identity.
fn norm_squared(a: &Oct, b: &Oct) -> i64 {
    let (u, v) = (imaginary(a), imaginary(b));
    4 * (dot(&u, &u) * dot(&v, &v) - dot(&u, &v).pow(2))
}

/// Remove the components of `x` along mutually orthogonal vectors, scaled to
/// stay whole, then divide out the common factor.
fn orthogonalize(x: &Oct, frame: &[Oct]) -> Oct {
    let y = frame.iter().fold(*x, |y, q| {
        let (n, p) = (dot(q, q), dot(&y, q));
        std::array::from_fn(|k| n * y[k] - p * q[k])
    });
    let gcd = y.iter().fold(0, |g, &v| {
        let (mut a, mut b) = (g, v.abs());
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    });
    if gcd == 0 { y } else { y.map(|v| v / gcd) }
}

/// The first nonzero basis remainder off the frame.
fn off(frame: &[Oct]) -> Oct {
    (1..8)
        .map(|k| orthogonalize(&unit(k), frame))
        .find(|x| *x != ZERO)
        .unwrap()
}

/// Chosen from c alone: x ⊥ 1, c and y ⊥ 1, c, x, cx. None for real c.
fn adaptive(c: &Oct) -> Option<(Oct, Oct)> {
    let w = imaginary(c);
    if w == ZERO {
        return None;
    }
    let x = off(&[unit(0), w]);
    // For orthogonal imaginaries wx is imaginary and orthogonal to both,
    // and cx lies in the span of x and wx.
    let y = off(&[unit(0), w, x, mul(&w, &x)]);
    Some((x, y))
}

fn samples() -> Vec<Oct> {
    let mut all: Vec<Oct> = (0..8).map(unit).collect();
    all.extend([
        [1, -2, 0, 1, 0, 3, 0, -1],
        [2, 0, 1, -1, 1, 0, -2, 0],
        [-1, 1, 1, 0, -2, 0, 1, 1],
        [0, 3, -1, 0, 0, 1, 1, -2],
    ]);
    all
}

fn pairs() -> impl Iterator<Item = (Oct, Oct)> {
    let all = samples();
    let copy = all.clone();
    all.into_iter()
        .flat_map(move |a| copy.clone().into_iter().map(move |b| (a, b)))
}

#[test]
fn octonion_menu_two_reads_detect_but_have_a_smaller_margin() {
    const MENU: [(usize, usize, usize); 3] = [(1, 2, 4), (1, 3, 7), (2, 3, 5)];
    let response = |a: &Oct, b: &Oct, i| {
        let d = defect(a, b, &unit(i));
        dot(&d, &d)
    };
    let i = unit(1);
    let j = unit(2);
    let k = unit(4);
    assert_eq!(mul(&j, &k), i);
    assert!(
        (0..8)
            .filter(|&x| response(&j, &k, x) == 0)
            .eq([0, 1, 2, 4])
    );

    for (a, b) in pairs() {
        let c = imaginary(&mul(&a, &b));
        let norm = norm_squared(&a, &b);
        if c == ZERO {
            assert_eq!(norm, 0);
            continue;
        }
        let (i, j, _) = MENU
            .into_iter()
            .min_by_key(|&(i, j, k)| 2 * (c[i].pow(2) + c[j].pow(2)) + 3 * c[k].pow(2))
            .unwrap();
        assert!(6 * response(&a, &b, i).max(response(&a, &b, j)) >= norm);
    }

    let balanced = [0, 1, 1, 1, 0, 0, 0, 0];
    for (i, j, k) in MENU {
        let product = mul(&unit(i), &unit(j));
        assert_eq!(product.map(i64::abs), unit(k));
        assert_eq!(response(&unit(i), &unit(j), i), 0);
        assert_eq!(response(&unit(i), &unit(j), j), 0);
        assert!(norm_squared(&unit(i), &unit(j)) > 0);

        // For every selected pair the same unit column 2(e1+e2+e3)
        // permits the kernel containing their difference.
        let a = std::array::from_fn(|k| i64::from(k == i) - i64::from(k == j));
        let b = mul(&a, &balanced).map(|x| -x);
        assert_eq!(mul(&a, &b), balanced.map(|x| 2 * x));
        let norm = norm_squared(&a, &b);
        assert!(norm > 0);
        assert_eq!(6 * response(&a, &b, i), norm);
        assert_eq!(6 * response(&a, &b, j), norm);
    }
}

#[test]
fn octonion_frame_triples_can_miss_a_sign_at_rank_four() {
    let [i, j, ell] = [1, 2, 3].map(unit);
    let k = mul(&i, &j);
    let n = mul(&k, &ell);
    let il = mul(&i, &ell);
    let jl = mul(&j, &ell);

    // Tilt both marks so neither ell nor n need belong to the input span.
    for tilt in [0, 1] {
        let z = std::array::from_fn(|r| ell[r] + tilt * k[r]);
        let x = std::array::from_fn(|r| tilt * il[r] + n[r]);
        let y = std::array::from_fn(|r| tilt * il[r] - n[r]);
        // Only the last arrow changes; the triple form is alternating.
        let agree = |fixed: &[Oct]| {
            dot(&x, &x) == dot(&y, &y)
                && fixed.iter().all(|u| {
                    dot(u, &x) == dot(u, &y)
                        && fixed.iter().all(|v| {
                            let uv = mul(u, v);
                            dot(&uv, &x) == dot(&uv, &y)
                        })
                })
        };
        assert!(agree(&[i, j, z]));
        let output = mul(&k, &z);
        assert_eq!([dot(&output, &x), dot(&output, &y)], [1, -1]);
        for fifth in [k, il, jl] {
            assert!(!agree(&[i, j, z, fifth]));
        }
    }
}

#[test]
fn octonion_frame_one_tick_link_recovers_both_signs() {
    let [i, j, ell] = [1, 2, 3].map(unit);
    let n = mul(&mul(&i, &j), &ell);
    let (p, q) = (mul(&i, &ell), mul(&j, &ell));
    let clock = |second, third| {
        let mut history = [i, second, third, ZERO, ZERO, ZERO, ZERO];
        for t in 3..history.len() {
            history[t] = std::array::from_fn(|r| history[t - 3][r] + history[t - 2][r]);
        }
        history
    };

    let hands = [(-1, -1), (-1, 1), (1, -1), (1, 1)];
    let histories = hands.map(|(sigma, tau)| {
        let x = clock(ell, n.map(|v| sigma * v));
        let y = clock(p, q.map(|v| tau * v));
        (x, y)
    });
    let slots = |s: usize, t: usize| histories.map(|(x, y)| dot(&mul(&j, &x[s]), &y[t]));
    let snapshots = histories.map(|(x, y)| {
        std::array::from_fn::<_, 7, _>(|t| {
            [
                dot(&x[t], &x[t]),
                dot(&y[t], &y[t]),
                dot(&x[t], &y[t]),
                dot(&j, &x[t]),
                dot(&j, &y[t]),
                dot(&mul(&j, &x[t]), &y[t]),
            ]
        })
    });
    assert_eq!(snapshots[0], snapshots[3]);

    let lag: [_; 6] = std::array::from_fn(|t| slots(t, t + 1));
    assert_eq!(lag[1], hands.map(|(_, tau)| tau));
    assert_eq!(lag[2], hands.map(|(sigma, _)| -sigma));
    assert_eq!(lag[5], hands.map(|(sigma, tau)| tau - 2 * sigma));
    for t in 0..3 {
        for equal in [0, 3] {
            assert_eq!(lag[t][equal], lag[t + 2][equal] + lag[t + 3][equal]);
        }
    }
    let k = mul(&i, &j);
    let local_x = histories.map(|(x, _)| dot(&mul(&k, &x[1]), &x[2]));
    let local_y = histories.map(|(_, y)| -dot(&mul(&k, &y[1]), &y[2]));
    assert_eq!(local_x, hands.map(|(sigma, _)| sigma));
    assert_eq!(local_y, hands.map(|(_, tau)| tau));

    let separates = |reads: &[[i64; 4]], twice_error| {
        (0..4).all(|i| (0..i).all(|j| reads.iter().any(|r| (r[i] - r[j]).abs() > twice_error)))
    };
    let mut singletons = Vec::new();
    for s in 0..7 {
        for t in 0..7 {
            let r = slots(s, t);
            assert!(!separates(&[r], 2));
            if separates(&[r], 1) {
                singletons.push((s, t));
            }
        }
    }
    assert_eq!(singletons, [(4, 6), (5, 6), (6, 4), (6, 5)]);
    assert!(separates(&[local_x, local_y], 1));
    assert!(separates(&[lag[1], lag[2]], 1));
    assert!(separates(&[slots(1, 2), slots(2, 1)], 1));
    assert!(!separates(&[local_x, local_y], 2));
    assert!(separates(&[slots(2, 6), slots(6, 2)], 2));
    assert!(separates(&[slots(2, 6), slots(6, 6)], 2));
}

#[test]
fn saturated_area_can_hide_perpendicular_planes_on_five_channels() {
    // Count possible first arrows by eliminating the forbidden coordinates
    // of x and Qx directly, without using the exceptional-sphere formula.
    fn freedom(q: Oct, omitted: &[Oct]) -> usize {
        let mut normals = [ZERO; 8];
        let mut rank = 0;
        let constraints = omitted.iter().flat_map(|h| [*h, mul(h, &q)]);
        for row in [unit(0), q].into_iter().chain(constraints) {
            let fresh = orthogonalize(&row, &normals[..rank]);
            if fresh != ZERO {
                normals[rank] = fresh;
                rank += 1;
            }
        }
        8 - rank
    }

    let (a, b) = (unit(1), unit(2));
    let c = mul(&a, &b);
    let p = off(&[unit(0), a, b, c]);
    let cp = mul(&c, &p);
    let r = off(&[unit(0), a, b, c, p, cp]);
    let cr = mul(&c, &r);
    assert_eq!(freedom(c, &[p, cp, r, cr]), 2);
    assert_eq!(freedom(c, &[]), 6);

    // At Q=c both launches saturate, but just one carries power on p.
    assert_eq!(mul(&p, &cp), c);
    assert_eq!(mul(&r, &cr), c);
    assert_eq!([dot(&p, &r), dot(&p, &cr)], [0, 0]);
    for q in [a, b, c] {
        assert_eq!(freedom(q, &[a, b]), 4);
    }

    // Approach c from two directions. Clear the same denominator in Q
    // and the second arrow; the first arrow stays unit.
    for h in [p, r] {
        let x = mul(&c, &h);
        for scale in [0, 1, 100] {
            let q = std::array::from_fn(|i| scale * c[i] + h[i]);
            let y = mul(&q, &x);
            assert_eq!(freedom(q, &[a, b]), 2);
            assert_eq!([dot(&a, &y), dot(&b, &y)], [0, 0]);
            assert_eq!(mul(&x, &y), q);
        }
    }
}

fn conjugate(x: &Oct) -> Oct {
    let mut v = x.map(|n| -n);
    v[0] = x[0];
    v
}

#[test]
fn mirrored_octonion_step_recovers_six_axes_and_needs_two_marks() {
    let inputs = samples();
    for (a, b) in pairs().chain([(unit(1), unit(1).map(|v| -v))]) {
        // Clear |a||b| from both laws. Undo the factors in reverse order
        // rather than assuming the swapped product has the desired action.
        let (aa, ab, bb) = (dot(&a, &a), dot(&a, &b), dot(&b, &b));
        let gram = aa * bb - ab * ab;
        let (ac, bc) = (conjugate(&a), conjugate(&b));
        let forward = |x: &Oct| mul(&mul(&a, &conjugate(x)), &b);
        let inverse = |x: &Oct| conjugate(&mul(&ac, &mul(x, &bc)));
        let difference = |x: &Oct| {
            let (y, w) = (forward(x), inverse(x));
            let delta: Oct = std::array::from_fn(|i| y[i] - w[i]);
            (delta, y, w)
        };
        for x in &inputs {
            let (delta, y, w) = difference(x);
            if gram == 0 {
                assert_eq!(delta, ZERO);
                continue;
            }
            assert_eq!((dot(&a, &delta), dot(&b, &delta)), (0, 0));
            let (u, v) = (dot(&a, x), dot(&b, x));
            let (alpha, beta) = (bb * u - ab * v, aa * v - ab * u);
            let (twice, _, _) = difference(&delta);
            let recovered: Oct =
                std::array::from_fn(|i| 4 * (alpha * a[i] + beta * b[i]) - twice[i]);
            assert_eq!(recovered, x.map(|t| 4 * gram * t));
            let input = recovered.map(|t| t / (4 * gram));
            let sum: Oct = std::array::from_fn(|i| 2 * (u * b[i] + v * a[i] - ab * input[i]));
            for (sign, output) in [(1, y), (-1, w)] {
                let decoded: Oct = std::array::from_fn(|i| sum[i] + sign * delta[i]);
                assert_eq!(decoded, output.map(|t| 2 * t));
            }
        }
    }
}

#[test]
fn mirrored_octonion_clock_fills_the_blind_plane_at_lag_two() {
    let (one, i, j) = (unit(0), unit(1), unit(2));
    let k = mul(&i, &j);
    let b: Oct = std::array::from_fn(|n| one[n] + j[n]);
    let bc = conjugate(&b);
    let step = |a: &Oct, x: &Oct, b: &Oct| mul(&mul(a, x), b);
    let compare = |a: &Oct, x: &Oct, b: &Oct| -> Oct {
        let (y, w) = (step(a, x, b), step(b, x, a));
        std::array::from_fn(|n| y[n] - w[n])
    };
    // Omit the divisor √2 from each step and comparison. The first two
    // readings cannot tell the nonzero launch 1−j from rest.
    let advance = |x: &Oct| step(&i, x, &b);
    let read = |x: &Oct| compare(&i, x, &b);
    assert_eq!(read(&bc), ZERO);
    assert_eq!(read(&advance(&bc)), ZERO);
    let columns: [Oct; 8] = std::array::from_fn(|n| read(&unit(n)));
    for x in samples() {
        let first = read(&x);
        let later = read(&advance(&advance(&x)));
        let (u, v) = (dot(&bc, &later), dot(&k, &later));
        // DᵀD is eight times the visible projector in these units.
        let restored: Oct =
            std::array::from_fn(|n| dot(&columns[n], &first) - u * i[n] - v * bc[n]);
        assert_eq!(restored, x.map(|t| 8 * t));
    }

    // Equal real parts: a nonzero blind eigenvector, even though the
    // imaginary commands are independent. Commuting commands hide a plane.
    let a: Oct = std::array::from_fn(|n| one[n] + i[n]);
    let h: Oct = std::array::from_fn(|n| i[n] - j[n]);
    assert_eq!(compare(&a, &h, &b), ZERO);
    assert_eq!(step(&a, &h, &b), h.map(|t| 2 * t));
    for x in [one, i] {
        assert_eq!(compare(&one, &x, &i), ZERO);
    }
}

// Numerator of the fit; the denominator is |x|².
fn fitted(x: &Oct, next: &Oct) -> Oct {
    mul(next, &conjugate(x))
}

fn exchange(a: &Oct, x: &Oct) -> Oct {
    conjugate(&mul(a, x))
}

#[test]
fn octonion_pairs_recover_a_center_from_a_nonzero_triple() {
    // For distinct pure units the signed tap is minus the product.
    for i in 1..=7 {
        for j in i + 1..=7 {
            for k in j + 1..=7 {
                let [x, y, z] = [i, j, k].map(unit);
                let ab = mul(&fitted(&y, &x), &fitted(&z, &y));
                let minus_c = fitted(&x, &z);
                let recovered: Oct = std::array::from_fn(|n| ab[n] - minus_c[n]);
                let volume = dot(&mul(&x, &y), &z);
                assert_eq!(recovered, y.map(|v| 2 * volume * v));
            }
        }
    }
    // Rotate a mixed triple so no axis has zero real part. Lengths are 15.
    let [x, y, z] = [[1, 2, 2], [2, 1, -2], [2, -2, 1]]
        .map(|[a, b, c]| [3 * a, 4 * a, 5 * b, 5 * c, 0, 0, 0, 0]);
    let sum = |a: &Oct, b: &Oct| -> Oct {
        let w = fitted(b, a);
        let v = mul(&conjugate(b), a);
        std::array::from_fn(|n| (w[n] + v[n]) / 2)
    };
    let (xy, xz, yz) = (sum(&x, &y), sum(&x, &z), sum(&y, &z));
    let twice_square = dot(&xy, &xy) + dot(&xz, &xz) - dot(&yz, &yz);
    assert_eq!(twice_square, 2 * 225 * x[0].pow(2));
    assert_eq!(dot(&xz, &yz), 225 * x[0] * y[0]);
}

#[test]
fn octonion_pairs_hide_four_centers_until_a_third_link() {
    let [one, i, j, ell, k] = [0, 1, 2, 3, 4].map(unit);
    let coeff = [one, i, j, k];
    let mut a = coeff.map(|d| mul(&d, &ell));
    let mut b = coeff.map(|d| mul(&mul(&i, &d), &ell));
    let taps = |x: &Oct, y: &Oct| [fitted(y, x), mul(&conjugate(y), x)];
    let minus_k = k.map(|v| -v);
    for r in 0..4 {
        assert_eq!(dot(&a[r], &a[r]), 1);
        assert_eq!(dot(&b[r], &b[r]), 1);
        for s in 0..r {
            assert_eq!(taps(&a[r], &a[s]), taps(&b[r], &b[s]));
        }
        let first = taps(&a[r], &j);
        let second = taps(&b[r], &minus_k);
        assert_eq!(first == second, r < 2);
        assert_eq!(first[0] == second[0], r < 2);
    }
    // Apply the same command. Only edges touching the first center can change.
    a[0] = mul(&a[0], &ell);
    b[0] = mul(&b[0], &ell);
    for r in 1..4 {
        let first = taps(&a[0], &a[r]);
        let second = taps(&b[0], &b[r]);
        assert_eq!(first, [a[r]; 2]);
        let mut expected = first;
        expected[usize::from(r != 1)] = a[r].map(|v| -v);
        assert_eq!(second, expected);
    }
}

#[test]
fn carried_unit_on_the_right_recovers_the_quaternion_complement() {
    let q = unit(1);
    let probes = samples();
    // Keep the denominator of (3 + 4e2)/5 cleared: both differences
    // are quadratic in p. The final command commutes with q.
    for p in [unit(2), [3, 0, 4, 0, 0, 0, 0, 0], q] {
        let run = |x: &Oct| exchange(&p, &exchange(&q, x));
        let mark = conjugate(&run(&unit(0)));
        let p_squared = dot(&p, &p);
        let gain_squared = norm_squared(&p, &q);
        for x in &probes {
            let moved = run(x);
            let mut right = mul(&moved, &mark);
            let mut left = mul(&mark, &moved);
            let first = exchange(&q, &exchange(&q, x));
            let second = exchange(&p, &exchange(&p, x));
            for i in 0..8 {
                right[i] -= p_squared * first[i];
                left[i] -= second[i];
            }
            // Wilson's e1 e2 = e4. Read the other four axes directly.
            let outside = [0, 0, 0, x[3], 0, x[5], x[6], x[7]];
            if p == unit(2) {
                assert_eq!(right, outside.map(|v| 2 * v));
                assert_eq!(left, ZERO);
            }
            let power = gain_squared * dot(&outside, &outside);
            assert_eq!(dot(&right, &right), p_squared * power);
            assert_eq!(dot(&left, &left), 4 * p[0] * p[0] * power);
        }
    }
}

fn shared_turn(p: &Oct, q: &Oct, u: &Oct) -> Oct {
    mul(&mul(p, u), &conjugate(&mul(q, u)))
}

#[test]
fn shared_octonion_turns_read_the_action_but_not_the_phase() {
    let inputs = samples();
    for (p, q) in pairs().chain([(ZERO, unit(1)), (unit(1), ZERO)]) {
        let same_shares_after_swap = dot(&p, &q) == 0 && dot(&p, &p) == dot(&q, &q);
        for u in &inputs {
            // Clear the probe's squared length instead of normalizing it.
            let output = shared_turn(&p, &q, u);
            let image = mul(&p, &mul(&conjugate(&q), u));
            assert_eq!(mul(&output, u), image.map(|x| x * dot(u, u)));
            assert_eq!(fitted(u, &image), output);
            if same_shares_after_swap {
                assert_eq!(shared_turn(&q, &p.map(|x| -x), u), output);
            }
        }
    }

    // A single left step and a genuine two-step action agree on all of H.
    let (i, j, k) = (unit(1), unit(2), unit(4));
    for u in (0..8).map(unit) {
        let same = shared_turn(&k, &unit(0), &u) == shared_turn(&i, &conjugate(&j), &u);
        assert_eq!(same, [unit(0), i, j, k].contains(&u));
    }
}

#[test]
fn shared_octonion_plastic_face_supplies_the_missing_directions() {
    use morph::determinant_in_place;
    use std::array::from_fn;

    let tick = |[a, b, c]: [i128; 3]| [b, c, a + b];
    let stack = |[a, b, c]: [i128; 3], [d, e, f]: [i128; 3]| [a, b, c, d, e, f];
    for seed in [[1, 0, 0], [-1, 0, 0], [-1, -1, 0], [1, 2, -3]] {
        let mut x = seed;
        let edges: [_; 12] = from_fn(|_| {
            let old = x;
            x = tick(x);
            old
        });
        let linked = edges.map(|edge @ [a, b, c]| {
            let [d, e, f] = tick(edge);
            stack(edge, [b * f - c * e, c * d - a * f, a * e - b * d])
        });
        if seed == [1, 0, 0] {
            assert_eq!([linked[1][3], linked[2][3]], [-1, 1]);
        }
        let volume = determinant_in_place(&mut [edges[0], edges[1], edges[2]]).unwrap();
        assert_ne!(volume, 0);
        for mut window in linked.array_windows::<6>().copied() {
            assert_eq!(determinant_in_place(&mut window), Some(-volume.pow(3)));
        }
        let delayed = edges.map(|edge| stack(edge, tick(edge)));
        for [a, b, _, d] in delayed.array_windows::<4>() {
            assert_eq!(*d, from_fn(|j| a[j] + b[j]));
        }
    }
}

#[test]
fn shared_octonion_three_reads_complete_the_last_signed_plane() {
    // For coordinate pairs J is a signed permutation. Orient the last
    // pair by the parity of the interleaved axes and the earlier signs.
    let complete = |read: &dyn Fn(&Oct) -> Oct, mut orientation: i64| {
        let mut columns = [ZERO; 8];
        for pair in 0..4 {
            let i = columns.iter().position(|x| *x == ZERO).unwrap();
            let image = if pair < 3 {
                mul(&read(&unit(i)), &unit(i))
            } else {
                let last = columns.iter().rposition(|x| *x == ZERO).unwrap();
                unit(last).map(|x| orientation * x)
            };
            let j = image.iter().position(|&x| x != 0).unwrap();
            let skipped = columns[i + 1..j].iter().filter(|x| **x == ZERO).count();
            orientation *= if skipped.is_multiple_of(2) {
                image[j]
            } else {
                -image[j]
            };
            columns[i] = image;
            columns[j] = unit(i).map(|x| -image[j] * x);
        }
        columns
    };
    let reference = super::left(&unit(1));
    let orientation = if complete(&|_| unit(1), 1) == reference {
        1
    } else {
        -1
    };
    for p in (0..8).map(unit) {
        for q in (0..8).map(unit).filter(|q| *q != p) {
            let read = |u: &Oct| shared_turn(&p, &q, u);
            let predicted = complete(&read, orientation);
            for (i, column) in predicted.iter().enumerate() {
                assert_eq!(fitted(&unit(i), column), read(&unit(i)));
            }
        }
    }
}

#[test]
fn carried_unit_packets_survive_independent_losses_on_both_inputs_and_output() {
    type Pair = [i64; 2];
    const AXES: [usize; 3] = [1, 2, 4];

    // Coordinates on p_j and p_j D, using the marked Wilson signs.
    fn plane(j: usize) -> (usize, usize, i64) {
        let p = AXES[j % 3];
        let (pd, sign) = super::unit_product(p, 3);
        (p, pd, sign)
    }

    fn packets(x: &Oct) -> [[Pair; 2]; 3] {
        let d = unit(3);
        let fixed = exchange(&d, &exchange(&d, x));
        std::array::from_fn(|j| {
            let p = unit(AXES[j]);
            let run = |v| exchange(&p, &exchange(&d, v));
            let moved = fitted(&run(&unit(0)), &run(x));
            let read = |i| {
                let (h, hd, sign) = plane(i);
                [
                    (moved[h] - fixed[h]) / 2,
                    sign * (moved[hd] - fixed[hd]) / 2,
                ]
            };
            let [re, im] = read(j + 2);
            [read(j + 1), [re + fixed[0], im + fixed[3]]]
        })
    }

    fn recover(j: usize, [u, v]: [Pair; 2], [w, t]: [Pair; 2]) -> Oct {
        let mut x = ZERO;
        x[0] = v[0] - w[0];
        x[3] = v[1] - w[1];
        let z = [t[0] - x[0], t[1] - x[3]];
        for (offset, [re, im]) in [z, u, w].into_iter().enumerate() {
            let (h, hd, sign) = plane(j + offset);
            x[h] = re;
            x[hd] = sign * im;
        }
        x
    }

    let views = |x: &Oct| {
        let sent = packets(x);
        [0, 1, 2].map(|j| recover(j, sent[j], sent[(j + 1) % 3]))
    };
    // Build the observation matrices column by column in the (a,z0,z1,z2) basis.
    let basis: [Oct; 8] = std::array::from_fn(|i| match i {
        0 => unit(0),
        1 => unit(3),
        _ => {
            let (h, hd, sign) = plane((i - 2) / 2);
            if i.is_multiple_of(2) {
                unit(h)
            } else {
                unit(hd).map(|v| sign * v)
            }
        }
    });
    let columns = basis.map(|x| packets(&x));
    for j in 0..3 {
        let first = 2 + 2 * ((j + 1) % 3);
        let second = 2 + 2 * ((j + 2) % 3);
        let rows: [[i64; 8]; 4] = std::array::from_fn(|r| columns.map(|p| p[j][r / 2][r % 2]));
        let minor = rows.map(|row| [first, first + 1, second, second + 1].map(|i| row[i]));
        let identity = std::array::from_fn(|r| std::array::from_fn(|c| i64::from(r == c)));
        assert_eq!(minor, identity);
        assert_eq!(rows.map(|r| [r[0], r[1]]), [[0, 0], [0, 0], [1, 0], [0, 1]]);
        assert!(rows.iter().all(|r| r[2 + 2 * j] == 0 && r[3 + 2 * j] == 0));
        for (x, p) in basis.into_iter().zip(columns) {
            assert_eq!(recover(j, p[j], p[(j + 1) % 3]), x);
        }
    }

    // A corrupted packet is ambiguous even when just one is wrong.
    let clean = packets(&ZERO);
    let other = packets(&basis[6]);
    let ambiguous = [other[0], clean[1], clean[2]];
    for valid in [clean, other] {
        let wrong = valid.into_iter().zip(ambiguous).filter(|(a, b)| a != b);
        assert_eq!(wrong.count(), 1);
    }

    assert_eq!(packets(&unit(1))[0], packets(&ZERO)[0]);
    assert_ne!(packets(&mul(&unit(1), &unit(2)))[0], packets(&ZERO)[0]);
    for x in samples() {
        assert_eq!(views(&x), [x; 3]);
    }
    for (a, b) in pairs() {
        let inputs = views(&b);
        let outputs = views(&mul(&a, &b));
        for x in views(&a) {
            for y in inputs {
                assert_eq!([mul(&x, &y); 3], outputs);
            }
        }
    }
}

#[test]
fn one_orbit_always_fits_a_single_left_step() {
    let starts = samples();
    for (a, b) in pairs().chain([(ZERO, unit(1)), ([2, 0, 0, 0, 0, 0, 0, 0], unit(0))]) {
        let step = |x: &Oct| mul(&a, &mul(&b, x));
        let q = mul(&a, &b)[0];
        let norm = dot(&a, &a) * dot(&b, &b);
        for start in &starts {
            // Carry |start|² as the denominator of the fitted multiplier.
            let scale = dot(start, start);
            let fit = fitted(start, &step(start));
            assert_eq!(fit[0], scale * q);
            assert_eq!(dot(&fit, &fit), scale * scale * norm);
            let mut x = *start;
            for _ in 0..6 {
                let y = step(&x);
                assert_eq!(mul(&fit, &x), y.map(|n| scale * n));
                assert_eq!(
                    step(&y),
                    std::array::from_fn(|i| 2 * q * y[i] - norm * x[i])
                );
                x = y;
            }
        }
    }
}

#[test]
fn the_fitted_action_is_a_hopf_reading_of_the_start() {
    // x = p + q e₃ with p,q on the quaternion axes 1,e₁,e₂,e₄.
    let k = unit(4);
    let ell = unit(3);
    let fit = |x: Oct| fitted(&x, &mul(&unit(1), &mul(&unit(2), &x)));
    assert_eq!(fit(unit(0)), k);
    assert_eq!(fit(ell), k.map(|n| -n));
    for x in samples() {
        let [a, b, c, _, d, ..] = x;
        let p = [a, b, c, 0, d, 0, 0, 0];
        let q = mul(&std::array::from_fn(|i| p[i] - x[i]), &ell);
        let mixed = mul(&mul(&mul(&q, &k), &p), &ell);
        let height = dot(&p, &p) - dot(&q, &q);
        assert_eq!(
            fit(x),
            std::array::from_fn(|i| height * k[i] - 2 * mixed[i])
        );
    }
}

#[test]
fn triality_calibration_from_five_lines_in_every_port_order() {
    let bar = |mut x: Oct| {
        for v in &mut x[1..] {
            *v = -*v;
        }
        x
    };
    let one = unit(0);
    let offset = |j| {
        let mut x = unit(j);
        x[0] = 1;
        x
    };
    // Orient a line of squared length two, then subtract the unit reference.
    let remove = |line: Oct, r: Oct| -> Oct {
        let sign = dot(&line, &r);
        assert_eq!(sign.abs(), 1);
        std::array::from_fn(|i| sign * line[i] - r[i])
    };
    // G_u times the cyclic shift of G_v in the symmetric convention.
    let (u, v) = (unit(1), unit(2));
    let symmetric = |role, x: Oct| match role {
        0 => mul(&u, &mul(&x, &v)),
        1 => mul(&mul(&mul(&bar(v), &x), &bar(v)), &u),
        _ => mul(&mul(&bar(u), &mul(&v, &x)), &bar(u)),
    };
    for first in 0..3 {
        for reverse in [false, true] {
            let port = |slot: usize, x: Oct| {
                let role = (first + if reverse { 3 - slot } else { slot }) % 3;
                if reverse != (slot == 2) {
                    bar(symmetric(role, bar(x)))
                } else {
                    symmetric(role, x)
                }
            };
            for (s, t) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let a = port(0, one).map(|x| s * x);
                let b = port(1, one).map(|x| t * x);
                let mut c = [ZERO; 8];
                c[0] = mul(&a, &b);
                c[1] = mul(&remove(port(0, offset(1)), a), &b);
                c[2] = mul(&a, &remove(port(1, offset(2)), b));
                c[3] = remove(port(2, offset(3)), c[0]);
                let left = |x: &Oct| mul(x, &bar(b));
                let right = |y: &Oct| mul(&bar(a), y);
                for (i, j) in [(1, 2), (1, 3), (2, 3), (4, 3)] {
                    let (k, sign) = super::unit_product(i, j);
                    c[k] = mul(&left(&c[i]), &right(&c[j])).map(|x| sign * x);
                }
                for (i, x) in c.iter().enumerate() {
                    assert_eq!(left(x), port(0, unit(i)).map(|n| s * n));
                    assert_eq!(right(x), port(1, unit(i)).map(|n| t * n));
                    for (j, y) in c.iter().enumerate() {
                        let image = port(2, mul(&unit(i), &unit(j)));
                        assert_eq!(mul(&left(x), &right(y)), image.map(|n| s * t * n));
                    }
                }
            }
        }
    }
}

#[test]
fn triality_calibration_can_miss_a_whole_quaternion_complement() {
    // Fix H = span(1, e1, e2, e1 e2); the first four queries stay in H.
    let flip = |mut x: Oct| {
        for i in [3, 5, 6, 7] {
            x[i] = -x[i];
        }
        x
    };
    for i in 0..8 {
        for j in 0..8 {
            let (x, y) = (unit(i), unit(j));
            assert_eq!(mul(&flip(x), &flip(y)), flip(mul(&x, &y)));
        }
    }
    for i in [0, 1, 2, 3] {
        let mut x = unit(i);
        x[0] = 1;
        if i == 3 {
            assert_eq!(dot(&x, &flip(x)), 0);
        } else {
            assert_eq!(flip(x), x);
        }
    }
}

#[test]
fn the_grouping_defect_is_a_scaled_isometry_off_the_quaternion_span() {
    for (a, b) in pairs() {
        let s = norm_squared(&a, &b);
        let columns: [Oct; 8] = std::array::from_fn(|j| defect(&a, &b, &unit(j)));
        if s == 0 {
            // Dependent imaginary parts commute and associate: no probe helps.
            assert_eq!(columns, [ZERO; 8]);
            continue;
        }
        let gram: [[i64; 8]; 8] = std::array::from_fn(|j| columns.map(|c| dot(&columns[j], &c)));
        let squared: [[i64; 8]; 8] = std::array::from_fn(|j| {
            std::array::from_fn(|k| (0..8).map(|m| gram[j][m] * gram[m][k]).sum())
        });
        // Eigenvalues 0 or s, four of each: DᵀD = s times a projector of rank 4.
        assert_eq!(squared, gram.map(|row| row.map(|v| s * v)));
        assert_eq!((0..8).map(|j| gram[j][j]).sum::<i64>(), 4 * s);
        // Its kernel holds the four independent vectors 1, a, b, ab.
        let mut span: Vec<Oct> = Vec::new();
        for h in [unit(0), a, b, mul(&a, &b)] {
            let at: Oct = std::array::from_fn(|j| dot(&gram[j], &h));
            assert_eq!(at, ZERO);
            let fresh = orthogonalize(&h, &span);
            assert_ne!(fresh, ZERO);
            span.push(fresh);
        }
    }
}

#[test]
fn two_probes_chosen_from_c_expose_every_two_step_action() {
    let squares = |x: &Oct, d: &Oct| (i128::from(dot(x, x)), i128::from(dot(d, d)));
    let mut unit_pair = false;
    let mut unequal = false;
    for (a, b) in pairs() {
        let s = i128::from(norm_squared(&a, &b));
        let c = mul(&a, &b);
        let Some((x, y)) = adaptive(&c) else {
            // A real product forces dependent imaginary parts.
            assert_eq!(s, 0);
            continue;
        };
        for (v, frame) in [(x, vec![unit(0), c]), (y, vec![unit(0), c, x, mul(&c, &x)])] {
            assert!(frame.iter().all(|f| dot(&v, f) == 0));
        }
        let ((xx, dx), (yy, dy)) = (
            squares(&x, &defect(&a, &b, &x)),
            squares(&y, &defect(&a, &b, &y)),
        );
        // |Dx̂|² + |Dŷ|² ≥ ‖D‖²: the larger unit defect is at least ‖D‖/√2.
        assert!(dx * yy + dy * xx >= s * xx * yy);

        // H contains the raw sum. The squared projections split in
        // proportion to xx and yy, so the defects split in reverse.
        let z: Oct = std::array::from_fn(|k| x[k] + y[k]);
        let tight = mul(&z, &c).map(|v| -v);
        let s = i128::from(norm_squared(&z, &tight));
        let ((_, dx), (_, dy)) = (
            squares(&x, &defect(&z, &tight, &x)),
            squares(&y, &defect(&z, &tight, &y)),
        );
        assert!(s > 0);
        assert_eq!(dx * (xx + yy), s * xx * yy);
        assert_eq!(dy * (xx + yy), s * xx * yy);
        if xx == 1 && yy == 1 {
            assert_eq!((2 * dx, 2 * dy), (s, s));
            unit_pair = true;
        } else if xx != yy {
            assert!(2 * (dx * yy).max(dy * xx) > s * xx * yy);
            unequal = true;
        }
    }
    assert!(unit_pair && unequal);
}

#[test]
fn one_chosen_or_two_fixed_probes_can_be_fooled_but_three_fixed_cannot() {
    let all = samples();
    // Clear the denominator in b = −ac/|a|², adjoining an imaginary
    // direction if x and c generate only a complex line.
    for c in all.iter().filter(|c| imaginary(c) != ZERO) {
        let w = imaginary(c);
        for x in &all {
            let mut a = orthogonalize(&imaginary(x), &[w]);
            if a == ZERO {
                a = off(&[unit(0), w]);
            }
            let b = mul(&a, c).map(|v| -v);
            let n = dot(&a, &a);
            assert_eq!(mul(&a, &b), c.map(|v| n * v));
            assert!(norm_squared(&a, &b) > 0);
            for p in [unit(0), *x] {
                assert_eq!(defect(&a, &b, &p), ZERO);
            }
        }
    }
    // Two fixed probes and the unit sit in one quaternion algebra.
    for p in &all {
        for q in &all {
            let mut a = imaginary(p);
            if a == ZERO {
                a = imaginary(q);
            }
            if a == ZERO {
                a = unit(1);
            }
            let mut b = orthogonalize(&imaginary(q), &[a]);
            if b == ZERO {
                b = off(&[unit(0), a]);
            }
            assert!(norm_squared(&a, &b) > 0);
            for r in [unit(0), *p, *q] {
                assert_eq!(defect(&a, &b, &r), ZERO);
            }
        }
    }
    // e₃ lies outside span(1, e₁, e₂, e₁e₂), the only quaternion algebra
    // holding e₁ and e₂.
    assert_eq!(mul(&unit(1), &unit(2)), unit(4));
    for (a, b) in pairs().filter(|(a, b)| norm_squared(a, b) > 0) {
        assert!((1..4).any(|k| defect(&a, &b, &unit(k)) != ZERO));
    }
}

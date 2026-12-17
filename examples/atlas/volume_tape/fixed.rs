//! Preset gain readings, allowing nonlinear recovery of the two dyads.
use super::{Row, determinant_in_place, from_fn, row, step};

pub(super) const PRIME: i128 = 101;

/// Same measurements as the linear forecast, but the unknowns here are the
/// actual matrix entries, ordered 11,22,33,12,13,23 for each block.
pub(super) fn rows<const N: usize>(word: &[u8; N]) -> [Row; N] {
    let mut columns = from_fn(|j| from_fn(|i| i64::from(i == j + 1)));
    word.map(|letter| {
        columns = columns.map(|x| step(letter == b'T', x));
        let [a, b, c, d, e, f, g, h, i, j, k, l] = row(&columns);
        [a, b, c, 2 * g, 2 * h, 2 * i, d, e, f, 2 * j, 2 * k, 2 * l]
    })
}

pub(super) fn rank<const N: usize>(rows: &mut [[i128; N]]) -> usize {
    reduce::<PRIME, N>(rows)
}

/// A pivot modulo a prime certifies a nonzero rational pivot;
/// a missing pivot need not certify dependence over the rationals.
pub(super) fn reduce<const P: i128, const N: usize>(rows: &mut [[i128; N]]) -> usize {
    for x in rows.iter_mut().flatten() {
        *x = x.rem_euclid(P);
    }
    let mut r = 0;
    for j in 0..N {
        let Some(i) = (r..rows.len()).find(|&i| rows[i][j] != 0) else {
            continue;
        };
        rows.swap(i, r);
        // Fermat inversion also works at the larger probe-certificate prime.
        let (mut inv, mut x, mut n) = (1, rows[r][j], P - 2);
        while n > 0 {
            if n & 1 != 0 {
                inv = inv * x % P;
            }
            x = x * x % P;
            n >>= 1;
        }
        for x in &mut rows[r][j..] {
            *x = *x * inv % P;
        }
        let (above, rest) = rows.split_at_mut(r);
        let (pivot, below) = rest.split_first_mut().unwrap();
        for other in above.iter_mut().chain(below) {
            let scale = other[j];
            if scale != 0 {
                for (x, y) in other[j..].iter_mut().zip(&pivot[j..]) {
                    *x = (*x - scale * y).rem_euclid(P);
                }
            }
        }
        r += 1;
    }
    r
}

/// Columns parametrize the kernel. Full row rank certifies that the same
/// pivot minor can be inverted over the rationals before reduction.
pub(super) fn kernel<const D: usize>(rows: &[Row]) -> [[i128; D]; 12] {
    let mut scratch = [[0; 12]; 12];
    let reduced = &mut scratch[..rows.len()];
    reduced.copy_from_slice(rows);
    assert_eq!(rank(reduced), rows.len());
    assert_eq!(rows.len() + D, 12);
    let mut pivot = [None; 12];
    for r in reduced.iter() {
        pivot[r.iter().position(|&x| x != 0).unwrap()] = Some(r);
    }
    let mut basis = [[0; D]; 12];
    for (k, j) in (0..12).filter(|&j| pivot[j].is_none()).enumerate() {
        basis[j][k] = 1;
        for (v, p) in basis.iter_mut().zip(&pivot) {
            if let Some(r) = p {
                v[k] = (-r[j]).rem_euclid(PRIME);
            }
        }
    }
    basis
}

fn det([a, b, c, d, e, f]: [i128; 6]) -> i128 {
    a * b * c + 2 * d * e * f - a * f * f - b * e * e - c * d * d
}

// Symmetric block in the same six coordinates as det.
fn norm([a, b, c, d, e, f]: [i128; 6]) -> i128 {
    (a.abs() + d.abs() + e.abs())
        .max(b.abs() + d.abs() + f.abs())
        .max(c.abs() + e.abs() + f.abs())
}

fn adj_norm([a, b, c, d, e, f]: [i128; 6]) -> i128 {
    norm([
        b * c - f * f,
        a * c - e * e,
        a * b - d * d,
        e * f - c * d,
        d * f - b * e,
        d * e - a * f,
    ])
}

// Cramer's rule: replacing row i gives coefficient i times the determinant.
fn weights(rows: &[Row; 12], target: Row) -> Row {
    from_fn(|i| {
        let mut m = *rows;
        m[i] = target;
        determinant_in_place(&mut m).unwrap()
    })
}

// Take the two triples in x+y and x−y. Scaling both markers' triples
// down to admit null completions multiplies every gap by the same square.
fn amplification(ten: &[Row], target: Row, x: [i128; 6], y: [i128; 6], lower: i128) {
    let dyads = |sign: i128| -> Row {
        let [a, b, c, d, e, f] = from_fn(|i| x[i] + sign * y[i]);
        [
            a * a,
            b * b,
            c * c,
            a * b,
            a * c,
            b * c,
            d * d,
            e * e,
            f * f,
            d * e,
            d * f,
            e * f,
        ]
    };
    let (p, q) = (dyads(1), dyads(-1));
    let gap = |r: &Row| (0..12).map(|i| r[i] * (p[i] - q[i])).sum::<i128>().abs();
    let epsilon = ten.iter().map(gap).max().unwrap();
    assert!(epsilon > 0 && gap(&target) > lower * epsilon);
}

#[test]
fn fixed_gains_bound_the_error_after_twelve_plastic_then_golden_then_plastic() {
    let tape = rows(b"TTTTTTTTTTTTGT");
    let target = tape[13];
    let linear: [Row; 12] = tape[..12].try_into().unwrap();
    let sum = |r: &[i128]| r.iter().map(|x| x.abs()).sum::<i128>();
    let scale = |mut m: [Row; 12]| determinant_in_place(&mut m).unwrap().abs();
    let d = scale(linear);
    assert_ne!(d, 0);
    let forecast = weights(&linear, target);
    assert_eq!(35 * sum(&forecast), 4563 * d);

    // Restrict c I + 4 X to (a,b,−a). Keep the determinant throughout;
    // its sign only exchanges opposite corners of the error cube.
    let axis = |i| from_fn(|j| i128::from(i == j));
    let [xx, yy, zz, xy, xz, yz] = from_fn(|i| weights(&linear, axis(i)));
    for mask in 0..1 << 12 {
        let at = |r: &Row| {
            (0..12)
                .map(|i| if mask & (1 << i) == 0 { r[i] } else { -r[i] })
                .sum::<i128>()
        };
        let slack = 68 * d - at(&forecast);
        let a = 2 * slack - 4 * (at(&xx) + at(&zz) - 2 * at(&xz));
        let b = slack - 4 * at(&yy);
        let cross = 4 * (at(&xy) - at(&yz));
        assert!(a >= 0 && b >= 0 && a * b >= cross * cross);
    }

    let circuit = rows(b"TTGTGGTTGTG");
    let measured: [Row; 10] = from_fn(|k| circuit[k + usize::from(k >= 6)]);
    amplification(
        &tape[..10],
        target,
        [308, -479, 96, 308, 633, 517],
        [-207, -379, 628, 359, -12, -633],
        100,
    );
    amplification(
        &measured,
        target,
        [-7662, 13842, -26613, 2661, -372, 24308],
        [19287, -26613, -25761, -22641, 17066, 15949],
        60_000,
    );
    for (ten, i, j, n, margin, budget) in [
        (from_fn(|k| tape[k]), 0, 8, 2048, 4200, 50_000),
        (measured, 2, 6, 8192, 150, 62_000_000),
    ] {
        let mut m = [[0; 12]; 12];
        m[..10].copy_from_slice(&ten);
        m[10] = axis(i);
        m[11] = axis(j);
        let d = scale(m);
        assert_ne!(d, 0);
        let adj: [Row; 12] = from_fn(|k| weights(&m, axis(k)));
        let blocks = |k| [0, 6].map(|b| from_fn(|r| adj[b + r][k]));
        let beta = [0, 6]
            .map(|b| norm(from_fn(|r| sum(&adj[b + r][..10]))))
            .into_iter()
            .max()
            .unwrap();
        // Cover both charts (1,t) and (t,1), up to overall sign.
        for (base, slope) in [(blocks(10), blocks(11)), (blocks(11), blocks(10))] {
            for k in -n..=n {
                assert!((0..2).any(|b| {
                    let z = from_fn(|r| n * base[b][r] + k * slope[b][r]);
                    let a = adj_norm(z);
                    a > 0 && 2 * det(z).abs() >= (2 * n * margin + norm(slope[b])) * a
                }));
            }
        }
        let forecast = weights(&m, target);
        assert!(sum(&forecast[..10]) * margin + sum(&forecast[10..]) * beta <= budget * d * margin);
    }
}

fn separates(ten: &[Row; 10]) {
    let basis = kernel::<2>(ten);
    // Evaluate the six quintics at (1,t), t = 0..5. Invertible evaluation
    // proves they span all binary quintics, including at the point (0,1).
    let mut values: [[i128; 6]; 6] = from_fn(|t| {
        let t = t as i128;
        let pair = basis.map(|[a, b]| a + t * b);
        let x = det(pair[..6].try_into().unwrap());
        let y = det(pair[6..].try_into().unwrap());
        [x, t * x, t * t * x, y, t * y, t * t * y]
    });
    assert_eq!(rank(&mut values), 6);
    // With zero data the minor equations are exactly their leading forms.
    assert_eq!(super::decoder::decode(ten, [0; 10]), [0; 12]);
}

#[test]
fn fixed_gains_at_opposite_stretches_read_slope_and_curvature() {
    // Coordinates are scaled by 5; H and K = H² by D. At exp(t) = 2,
    // 4D W(±t) = 4D I + K ± 3H. Compute the two actual Gram matrices.
    const D: i128 = 6 * 25;
    let mut ten = [[0; 12]; 10];
    for (pair, (x, y)) in ten
        .chunks_exact_mut(2)
        .zip([(5, 5), (5, -5), (-5, 5), (-5, -5), (7, 1)])
    {
        let a = [x, y, -10];
        let b = [-y, x, 0];
        let n = [x, y, 5];
        let id = |i, j| D * i128::from(i == j);
        let h = |i: usize, j: usize| a[i] * a[j] - 3 * b[i] * b[j];
        let k = |i: usize, j: usize| id(i, j) - 2 * n[i] * n[j];
        let w = |sign: i128, i, j| 4 * id(i, j) + k(i, j) + sign * 3 * h(i, j);
        for (col, (i, j)) in [(0, 0), (1, 1), (2, 2), (0, 1), (0, 2), (1, 2)]
            .into_iter()
            .enumerate()
        {
            let gram = |s, t| (0..3).map(|r| w(s, r, i) * w(t, r, j)).sum::<i128>();
            let baseline = 16 * D * id(i, j);
            assert_eq!(gram(1, -1), baseline);
            let plus = gram(1, 1) - baseline;
            let minus = gram(-1, -1) - baseline;
            assert_eq!(plus - minus, 60 * D * h(i, j));
            assert_eq!(plus + minus, 36 * D * k(i, j));
            let weight = if i == j { 1 } else { 2 };
            for (row, (p, q)) in pair.iter_mut().zip([(plus, minus), (minus, plus)]) {
                row[col] = weight * p;
                row[6 + col] = weight * q;
            }
        }
    }
    // Primal e1 and e2 tie at all strengths in the first four directions.
    assert!(ten[..8].iter().all(|r| r[0] == r[1]));
    assert_ne!(ten[8][0], ten[8][1]);
    let [next] = rows(b"T");
    assert_ne!(next[0], next[1]);
    separates(&ten);
}

// For rates (1,3,-4), return each signed exponent sum and its Gram weight.
fn flow_terms(primal: [[i128; 3]; 3], dual: [[i128; 3]; 3]) -> [(i128, i128); 12] {
    let dot = |a: [i128; 3], b: [i128; 3]| a.iter().zip(b).map(|(x, y)| x * y).sum::<i128>();
    for (i, &u) in primal.iter().enumerate() {
        for (j, &f) in dual.iter().enumerate() {
            assert_eq!(dot(u, f).rem_euclid(PRIME), i128::from(i == j));
        }
    }

    let rates = [1, 3, -4];
    let mut terms = [(0, 0); 12];
    for (offset, frame, sign) in [(0, primal, 1), (6, dual, -1)] {
        for (j, (a, b)) in [(0, 0), (1, 1), (2, 2), (0, 1), (0, 2), (1, 2)]
            .into_iter()
            .enumerate()
        {
            let weight = dot(frame[a], frame[b]) * if a == b { 1 } else { 2 };
            terms[offset + j] = (sign * (rates[a] + rates[b]), weight);
        }
    }
    terms
}

fn certify_flow(mut tape: [Row; 12]) {
    separates(tape[..10].try_into().unwrap());
    assert_eq!(rank(&mut tape), 12);
}

fn derivatives(terms: &[(i128, i128); 12]) -> [Row; 12] {
    from_fn(|k| terms.map(|(m, weight)| weight * m.pow(k as u32 + 1)))
}

#[test]
fn fixed_gains_from_one_flow_by_derivatives_or_equal_time_samples() {
    let terms = flow_terms(
        [[1, 1, 1], [1, 0, 1], [1, 1, 0]],
        [[-1, 1, 1], [1, -1, 0], [1, 0, -1]],
    );
    certify_flow(derivatives(&terms));
    let mut samples = [[0; 12]; 12];
    for (j, (m, weight)) in terms.into_iter().enumerate() {
        // Clear the denominator 2^(8k) of the whole kth sample row.
        let (mut power, mut baseline) = (1_i128, 1_i128);
        for row in &mut samples {
            power = (power << (8 + m)) % PRIME;
            baseline = (baseline << 8) % PRIME;
            row[j] = weight * (power - baseline);
        }
    }
    certify_flow(samples);

    // In the diagonal frame (1,±1,0) have identical squared coordinates.
    // Their normalized dyads differ by one in the 12 entry alone.
    let [plastic] = rows(b"T");
    let gains = [1, -1].map(|s| 2 + plastic[0] + plastic[1] + s * plastic[3]);
    assert_eq!(gains, [5, 1]); // in halves
}

#[test]
fn fixed_gains_on_every_real_logarithm_of_plastic() {
    // Reduce the eigenframe at a split prime. Specialize the free log
    // ratio to 3, not the roots themselves to logarithms in a finite field.
    let roots = [20_i128, 89, 93];
    let primal = roots.map(|x| {
        assert_eq!((x.pow(3) - x - 1) % PRIME, 0);
        [1, x, x * x % PRIME]
    });
    let dual = roots.map(|x| {
        let d = 3 * x * x - 1;
        let inverse = (1..PRIME).find(|v| v * d % PRIME == 1).unwrap();
        [x * x - 1, x, 1].map(|a| a * inverse % PRIME)
    });
    // The two complex projectors have distinct first diagonal entries.
    assert_ne!(dual[1][0], dual[2][0]);
    certify_flow(derivatives(&flow_terms(primal, dual)));
}

// The two late phases each hide a realizable difference through tick 12.
fn collision(tape: &[Row], difference: Row, gap: i128) {
    for block in difference.chunks_exact(6) {
        assert_eq!(det(block.try_into().unwrap()), 0);
        assert!(block[0] * block[1] < block[3].pow(2)); // indefinite restriction
    }
    let read = |r: &Row| r.iter().zip(difference).map(|(x, y)| x * y).sum::<i128>();
    assert!(tape[..12].iter().all(|r| read(r) == 0));
    assert_eq!(read(&tape[12]), gap);
}

#[test]
fn fixed_gains_separate_after_ten_plastic_ticks() {
    separates(&rows(b"TTTTTTTTTT"));
}

#[test]
fn fixed_gains_depend_on_the_starting_phase() {
    for (block, deadlines) in [
        (
            b"TTGTGG",
            [(11, 14), (11, 14), (13, 14), (12, 15), (12, 14), (11, 13)],
        ),
        (
            b"GGTGTT",
            [(12, 14), (11, 13), (11, 15), (11, 14), (12, 14), (13, 14)],
        ),
    ] {
        for (start, (nonlinear, linear)) in deadlines.into_iter().enumerate() {
            let word: [u8; 24] = from_fn(|i| block[(start + i) % 6]);
            let tape = rows(&word);
            // Only commands since the start count. The row at time zero is zero.
            let mut retained = (0..word.len()).filter(|&i| {
                if i < 2 || &word[i - 2..i] != b"GG" {
                    return true;
                }
                let old = if i == 2 { [0; 12] } else { tape[i - 3] };
                assert_eq!(
                    tape[i],
                    from_fn(|j| 4 * (tape[i - 1][j] - tape[i - 2][j]) + old[j])
                );
                false
            });
            let mut ticks: [usize; 12] = from_fn(|_| retained.next().unwrap());
            let mut ten = from_fn(|i| tape[ticks[i]]);
            if nonlinear == 13 {
                let (difference, gap) = match &word[..6] {
                    b"GTGGTT" => ([22, 10, -2, -15, -1, 0, -10, -22, 2, -15, 5, 9], 40),
                    b"TGGTGT" => ([-18, -10, -2, 15, -9, 5, -2, 22, 10, 9, 15, 20], 36),
                    _ => unreachable!(),
                };
                collision(&tape, difference, gap);
                assert_eq!(ticks[9] + 1, 12);
                ten[9] = tape[12];
            } else {
                assert_eq!(ticks[9] + 1, nonlinear);
            }
            separates(&ten);

            // Earlier prefixes have fewer than twelve retained rows. At two
            // starts even the twelfth is dependent; prove that over Z, not F₁₀₁.
            if linear == 15 {
                assert_eq!(ticks[11] + 1, 14);
                assert_eq!(determinant_in_place(&mut ticks.map(|i| tape[i])), Some(0));
                ticks[11] = retained.next().unwrap();
            }
            assert_eq!(ticks[11] + 1, linear);
            assert_ne!(
                determinant_in_place(&mut ticks.map(|i| tape[i])).unwrap(),
                0
            );
        }
    }
}

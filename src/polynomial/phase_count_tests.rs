use std::vec::Vec;

// Observe each basis opening after literal multiplication by 1+u,
// discarding u^D. No powers or Pascal coefficients are assumed by the referee.
fn native_rows<const D: usize>(m: i64, last: usize) -> Vec<[i64; D]> {
    let mut basis: [[i64; D]; D] =
        std::array::from_fn(|i| std::array::from_fn(|j| i64::from(i == j)));
    let mut rows = Vec::with_capacity(last + 1);
    rows.push(basis.map(|x| x[D - 1]));
    for _ in 0..last {
        for x in &mut basis {
            for j in (1..D).rev() {
                x[j] = (x[j] + x[j - 1]) % m;
            }
        }
        rows.push(basis.map(|x| x[D - 1]));
    }
    rows
}

fn rank<const D: usize>(p: i64, rows: impl Iterator<Item = [i64; D]>) -> usize {
    let mut pivots = [None::<[i64; D]>; D];
    let mut rank = 0;
    for mut row in rows {
        for j in 0..D {
            let entry = row[j];
            if entry == 0 {
                continue;
            }
            if let Some(pivot) = pivots[j] {
                for i in j..D {
                    row[i] = (pivot[j] * row[i] - entry * pivot[i]).rem_euclid(p);
                }
            } else {
                pivots[j] = Some(row);
                rank += 1;
                break;
            }
        }
    }
    rank
}

fn bank<const D: usize>(
    p: i64,
    rows: &[[i64; D]],
    stride: usize,
    phases: impl IntoIterator<Item = usize>,
) -> usize {
    rank(
        p,
        phases
            .into_iter()
            .flat_map(|t| (0..D).map(move |j| rows[t + stride * j])),
    )
}

fn field_family<const D: usize>() {
    for p in [2, 3, 5] {
        for k in 1..=25 {
            let (mut r, mut h) = (1, k);
            while h % p == 0 {
                h /= p;
                r *= p;
            }
            let rows = native_rows::<D>(p as i64, k * D - 1);
            for phase in 0..k {
                assert_eq!(bank(p as i64, &rows, k, [phase]), D.div_ceil(r));
            }
            let phases = r.min(D);
            assert_eq!(bank(p as i64, &rows, k, 0..phases), D);
            assert!(bank(p as i64, &rows, k, 0..phases - 1) < D);
        }
    }
}

#[test]
fn native_phase_count_recovers_directions_lost_by_stride() {
    field_family::<1>();
    field_family::<2>();
    field_family::<4>();
    field_family::<7>();
    field_family::<9>();
    let rows = native_rows::<7>(2, 7 * 8 - 1);
    assert_eq!(bank(2, &rows, 4, [0]), 2);
    for omitted in 0..4 {
        assert!(bank(2, &rows, 4, (0..4).filter(|&phase| phase != omitted)) < 7);
    }
    assert_eq!(bank(2, &rows, 4, 0..4), 7);
    assert_eq!(bank(2, &rows, 3, [0]), 7); // unaliased stride
    assert_eq!(&rows[..8], &rows[8..16]); // stride is the identity
    assert_eq!(bank(2, &rows, 8, [0]), 1);
    assert_eq!(bank(2, &rows, 8, 0..7), 7);
}

// The output lattice modulo m is generated over Z by the columns of
// the two-read matrix and m I. Its index is the gcd of its 2x2 minors.
fn two_read_image<const D: usize>(m: i64, [a, b]: [[i64; D]; 2]) -> i64 {
    let generators = a.into_iter().zip(b).chain([(m, 0), (0, m)]);
    let mut index = 0;
    for (i, (a, b)) in generators.clone().enumerate() {
        for (c, d) in generators.clone().skip(i + 1) {
            let mut minor = (a * d - b * c).abs();
            while minor != 0 {
                (index, minor) = (minor, index % minor);
            }
        }
    }
    m * m / index
}

fn wrapping_image<const D: usize>() -> (i64, i64) {
    let (m, k) = (25, 5);
    let rows = native_rows::<D>(m, 2 * k);
    let [a, b, c] = [rows[0], rows[k], rows[2 * k]];
    for j in 0..D {
        // Highest row times (T^k-I)^2 is zero. Multiplying by further
        // powers of T^k gives the same linear dependence at every sample.
        assert_eq!((c[j] - 2 * b[j] + a[j]).rem_euclid(m), 0);
    }
    (two_read_image(m, [a, b]), b[0])
}

#[test]
fn native_phase_count_short_log_fails_at_the_first_long_chain() {
    assert_eq!(wrapping_image::<4>(), (125, 10));
    assert_eq!(wrapping_image::<5>(), (125, 5));
    let (classes, newly_visible_coefficient) = wrapping_image::<6>();
    assert_eq!(newly_visible_coefficient, 1); // coefficient of u^5 in (1+u)^5
    let naively_extended = (0..6).map(|j| 2 - j.min(2)).sum::<u32>();
    assert_eq!(5_i64.pow(naively_extended), 125);
    assert_eq!(classes, 625);
    assert_ne!(classes, 5_i64.pow(naively_extended));
}

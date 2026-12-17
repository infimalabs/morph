use super::polynomial::{above, root_ceiling};
use super::splits::quartic_law;
use morph::experimental::star::Reading;

/// Multiply by y − e modulo the monic quartic h and the positive modulus p.
fn times_linear(v: [i64; 4], e: i64, h: &[i64; 4], p: i64) -> [i64; 4] {
    let top = v[3];
    let below = [0, v[0], v[1], v[2]];
    std::array::from_fn(|i| (below[i] - e * v[i] - top * h[i]).rem_euclid(p))
}

/// The determinant of multiplication by b modulo p, expanded along its
/// first two rows. Reduce only one factor of each product of minors: a
/// minor is bounded by 2p², so the whole sum is bounded by 12p³.
fn norm_modulo(b: [i64; 4], h: &[i64; 4], p: i64) -> i128 {
    let mut columns = [b; 4];
    for j in 1..4 {
        columns[j] = times_linear(columns[j - 1], 0, h, p);
    }
    let wide = columns.map(|column| column.map(i128::from));
    let minor =
        |r: usize, i: usize, j: usize| wide[i][r] * wide[j][r + 1] - wide[j][r] * wide[i][r + 1];
    let p = i128::from(p);
    // Laplace along rows 0 and 1: complementary column pairs, with signs.
    let pairs = [(0, 1, 2, 3, 1), (0, 2, 1, 3, -1), (0, 3, 1, 2, 1)];
    let mut sum = 0;
    for (i, j, k, l, sign) in pairs {
        sum += sign * minor(0, i, j) * (minor(2, k, l) % p);
        sum += sign * minor(0, k, l) * (minor(2, i, j) % p);
    }
    sum.rem_euclid(p)
}

pub(super) const ROOT_UNIT: i128 = 1 << 26;
pub(super) const SHARE_UNIT: i128 = 1 << 48;

/// Lower endpoint of the top root's dyadic bracket, and outward bounds
/// on SHARE_UNIT/(z-e) for each possible leaf count e. A larger e gives
/// z-e ≤ 1, already too small for even one such hub.
pub(super) fn connector_room(h: &[i128]) -> (i128, Vec<[i128; 2]>) {
    let roof = root_ceiling(h);
    let mut lo = (roof - 1) * ROOT_UNIT;
    let mut hi = roof * ROOT_UNIT;
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if above(h, mid, 26) == 0 {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    let numerator = SHARE_UNIT * ROOT_UNIT;
    let shares = (0..roof - 1)
        .map(|e| {
            [
                numerator / (hi - e * ROOT_UNIT),
                1 + (numerator - 1) / (lo - e * ROOT_UNIT),
            ]
        })
        .collect();
    (lo, shares)
}

/// Count every simple connector having positive pivot at the top root.
/// Prune only when its lower share bound reaches one; certify inclusion
/// with its upper bound. Compute the norm modulo p without expanding it.
fn simple_connectors_dividing(h: &[i128], p: i128) -> (usize, Vec<Vec<i128>>) {
    struct Scan {
        h: [i64; 4],
        p: i64,
        shares: Vec<[i128; 2]>,
        leaves: Vec<i128>,
        total: usize,
        hits: Vec<Vec<i128>>,
    }
    fn grow(scan: &mut Scan, from: usize, sum: [i128; 2], n: [i64; 4], s: [i64; 4]) {
        for i in from..scan.shares.len() {
            let e = i as i64;
            let next = std::array::from_fn(|j| sum[j] + scan.shares[i][j]);
            if next[0] >= SHARE_UNIT {
                break;
            }
            assert!(
                next[1] < SHARE_UNIT,
                "dyadic bracket does not decide the pivot"
            );
            let shifted = times_linear(s, e, &scan.h, scan.p);
            let s = std::array::from_fn(|k| {
                let sum = shifted[k] + n[k];
                if sum >= scan.p { sum - scan.p } else { sum }
            });
            let n = times_linear(n, e, &scan.h, scan.p);
            scan.leaves.push(i128::from(e));
            scan.total += 1;
            if norm_modulo(std::array::from_fn(|k| n[k] - s[k]), &scan.h, scan.p) == 0 {
                scan.hits.push(scan.leaves.clone());
            }
            grow(scan, i, next, n, s);
            scan.leaves.pop();
        }
    }
    let (_, shares) = connector_room(h);
    let coefficients: [i128; 4] = h[..4].try_into().unwrap();
    let largest = coefficients.into_iter().map(i128::abs).max().unwrap();
    // Check the word-size bounds once for the entire scan, not at every node.
    assert!(
        p > 0
            && p.checked_pow(3)
                .and_then(|cube| cube.checked_mul(12))
                .is_some()
    );
    assert!(p * (1 + shares.len() as i128 + largest) <= i128::from(i64::MAX));
    let mut scan = Scan {
        h: coefficients.map(|c| i64::try_from(c).unwrap()),
        p: i64::try_from(p).unwrap(),
        shares,
        leaves: Vec::new(),
        total: 0,
        hits: Vec::new(),
    };
    grow(&mut scan, 0, [0; 2], [1, 0, 0, 0], [0; 4]);
    (scan.total, scan.hits)
}

#[test]
fn branch_denominators_exclude_some_connectors_and_stop_at_integral_ones() {
    // A simple connector's term N/B is one element x/d of Q(θ), x integral
    // and d coprime to x's content; d divides the norm of B(θ). A prime
    // above every count that divides d for one type present at the center
    // alone leaves θ − ℓ with that prime in a denominator.
    for ((a, b, c), lone, x, d, count) in [
        (
            (18, 52, 17),
            [0, 1, 2],
            [129672227569, -32285428586, 2625905317, -67680719],
            6273115951,
            1042300,
        ),
        (
            (18, 46, 17),
            [0, 8, 9],
            [9059276115, -2479469932, 270846643, -8232731],
            3327317737,
            1669545,
        ),
        (
            (17, 24, 10),
            [0, 13, 14],
            [5024888077, -162625370, -40241675, 3478409],
            3800408483,
            2587991,
        ),
    ] {
        let h = quartic_law(a, b, c);
        assert!(d >= root_ceiling(&h) && (2..=d.isqrt()).all(|v| d % v != 0));
        let reading = Reading::simple_connector(&lone.map(|e| e as usize)).unwrap();
        let coords = reading.coordinates(&h).unwrap().unwrap();
        assert_eq!(
            (coords.numerator.as_slice(), coords.scale),
            (x.as_slice(), d)
        );
        assert_eq!(Reading::resultant(&h, &reading.denominator).unwrap() % d, 0);
        assert!(x.iter().any(|v| v % d != 0));
        let (total, hits) = simple_connectors_dividing(&h, d);
        assert_eq!(total, count);
        assert_eq!(hits, [lone.to_vec()], "{a} {b} {c}");
    }
    // Where it stops: these mixed connectors have integral terms, d = 1, so
    // no denominator argument can exclude them. Each term is below the top
    // root there, so one copy fits under the center.
    for ((a, b, c), leaves, x) in [
        ((18, 52, 17), vec![4, 4, 14], [2881, -974, 98, -3]),
        (
            (18, 46, 17),
            vec![2, 2, 2, 2, 13, 13],
            [4705, -1736, 188, -6],
        ),
        ((17, 24, 10), vec![3, 3, 6, 6], [1405, -708, 106, -4]),
    ] {
        let h = quartic_law(a, b, c);
        let counts: Vec<_> = leaves.iter().map(|&e| e as usize).collect();
        let coords = Reading::simple_connector(&counts)
            .unwrap()
            .coordinates(&h)
            .unwrap()
            .unwrap();
        assert_eq!(
            (coords.numerator.as_slice(), coords.scale),
            (x.as_slice(), 1)
        );
        let (lo, shares) = connector_room(&h);
        let upper: i128 = leaves.iter().map(|&e| shares[e as usize][1]).sum();
        // R = 1/(1-sum) < lo/ROOT_UNIT ≤ z, by integer cross-multiplication.
        assert!(SHARE_UNIT * ROOT_UNIT < lo * (SHARE_UNIT - upper));
    }
}

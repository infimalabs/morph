//! Finite order of a rational projective turn and the least positive dimension
//! of a rational *linear* turn. The two orders have different scalar conventions.

/// Order of the map `[x:y] ↦ [ax+by:cx+dy]`, not the order of the matrix.
/// Any integer representative of a rational projective map may be used. Returns
/// `None` for singular matrices and for maps that never return to the identity.
#[must_use]
pub fn mobius_order([[a, b], [c, d]]: [[i64; 2]; 2]) -> Option<u8> {
    let det = i128::from(a) * i128::from(d) - i128::from(b) * i128::from(c);
    if det == 0 {
        return None;
    }
    if b == 0 && c == 0 && a == d {
        return Some(1);
    }
    let tr = (i128::from(a) + i128::from(d)).unsigned_abs();
    if tr == 0 {
        return Some(2);
    }
    let det = u128::try_from(det).ok()?;
    // If tr² = 2^128, neither 1, 2 nor 3 times a positive i128 can equal it:
    // 1 and 2 would need a larger determinant; 3 does not divide a power of two.
    let square = tr.checked_mul(tr)?;
    if !square.is_multiple_of(det) {
        return None;
    }
    match square / det {
        1 => Some(3),
        2 => Some(4),
        3 => Some(6),
        _ => None,
    }
}

/// Smallest positive rank of a rational (equivalently integral) matrix with
/// exact order `k`. Zero is not an order. Counts all cyclotomic blocks, not
/// necessarily one primitive `k`-th root. O(√k) trial divisions; no allocation.
#[must_use]
pub fn min_linear_dimension(k: u32) -> Option<u32> {
    if k == 0 {
        return None;
    }
    if k == 1 {
        return Some(1);
    }
    let mut n = k;
    let mut dim = 0;
    let mut p = 2;
    while p <= n / p {
        if n.is_multiple_of(p) {
            n /= p;
            let mut phi = p - 1;
            while n.is_multiple_of(p) {
                n /= p;
                phi *= p;
            }
            dim += phi;
        }
        p = if p == 2 { 3 } else { p + 2 };
    }
    if n > 1 {
        dim += n - 1;
    }
    Some(dim - u32::from(k > 2 && k % 4 == 2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projective_orders_are_scalar_returns_not_matrix_returns() {
        let cases = [
            ([[1, 0], [0, 1]], 1),
            ([[0, -1], [1, 0]], 2),
            ([[0, -1], [1, 1]], 3),
            ([[1, -1], [1, 1]], 4),
            ([[2, -1], [1, 1]], 6),
        ];
        for (m, k) in cases {
            // Negative non-unit rescaling cannot change a projective return.
            let m = m.map(|r| r.map(|x| -7 * x));
            assert_eq!(mobius_order(m), Some(k));
            let [[a, b], [c, d]] = m.map(|r| r.map(i128::from));
            let mut t = [[1i128, 0], [0, 1]];
            for n in 1..=k {
                t = t.map(|[x, y]| [x * a + y * c, x * b + y * d]);
                assert_eq!(t[0][1] == 0 && t[1][0] == 0 && t[0][0] == t[1][1], n == k);
            }
        }
        assert_eq!(mobius_order([[1, 0], [0, -1]]), Some(2)); // negative determinant
        for m in [
            [[0, 0], [0, 0]],
            [[1, 2], [2, 4]],
            [[1, 1], [0, 1]],
            [[1, 0], [0, 2]],
            [[i64::MIN, 1], [0, i64::MIN]],
        ] {
            assert_eq!(mobius_order(m), None);
        }
        assert_eq!(mobius_order([[i64::MIN, 0], [0, i64::MIN]]), Some(1));
        assert_eq!(
            mobius_order([[i64::MAX, -i64::MAX], [i64::MAX, i64::MAX]]),
            Some(4)
        );
    }

    #[test]
    fn prime_power_cost_matches_minimum_over_cyclotomic_blocks() {
        fn gcd(a: usize, b: usize) -> usize {
            if b == 0 { a } else { gcd(b, a % b) }
        }
        // Shortest path in the divisor lattice: add an independent Φ_j block,
        // paying its degree, and take the lcm of the orders already represented.
        let mut cost = [usize::MAX; 61];
        cost[1] = 0;
        for m in 1..=60 {
            for j in 2..=60 {
                let next = m / gcd(m, j) * j;
                if next > m && next <= 60 {
                    let degree = (1..j).filter(|&r| gcd(r, j) == 1).count();
                    cost[next] = cost[next].min(cost[m] + degree);
                }
            }
        }
        assert_eq!(min_linear_dimension(0), None);
        for (k, &d) in cost.iter().enumerate().skip(1) {
            assert_eq!(
                min_linear_dimension(k as u32),
                Some(d.max(1) as u32),
                "order {k}"
            );
        }
        assert_eq!(min_linear_dimension(4_294_967_291), Some(4_294_967_290)); // largest u32 prime
    }
}

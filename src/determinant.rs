/// Signed determinant of a square integer matrix, using its rows as scratch.
///
/// Rows may be fixed arrays or mutable slices. The empty determinant is `Some(1)`;
/// a singular matrix gives `Some(0)` if elimination completes. A non-square
/// matrix or an unrepresentable `i128` intermediate or result gives `None`.
/// Scratch can be overwritten even on arithmetic refusal. No allocation is made.
///
/// The sign measures orientation relative to the supplied order, not the path
/// that produced the rows. Swapping two independent rows reverses the sign.
///
/// ```
/// use morph::determinant_in_place;
/// assert_eq!(determinant_in_place(&mut [[0, 2], [3, 1]]), Some(-6));
/// ```
pub fn determinant_in_place(m: &mut [impl AsMut<[i128]>]) -> Option<i128> {
    let n = m.len();
    if m.iter_mut().any(|row| row.as_mut().len() != n) {
        return None;
    }
    // Fraction-free Bareiss elimination; each cross product divides exactly
    // by the previous pivot. Row swaps change only the final sign.
    let (mut sign, mut previous) = (1i128, 1i128);
    for k in 0..n {
        let Some(p) = (k..n).find(|&i| m[i].as_mut()[k] != 0) else {
            return Some(0);
        };
        if p != k {
            m.swap(k, p);
            sign = -sign;
        }
        let (top, rest) = m.split_at_mut(k + 1);
        let pivot = top[k].as_mut();
        for row in rest {
            let row = row.as_mut();
            let lead = row[k];
            for (x, &y) in row[k + 1..].iter_mut().zip(&pivot[k + 1..]) {
                let cross = x.checked_mul(pivot[k])?.checked_sub(lead.checked_mul(y)?)?;
                *x = cross.checked_div(previous)?;
            }
        }
        previous = pivot[k];
    }
    sign.checked_mul(previous)
}

#[cfg(test)]
mod tests {
    use super::determinant_in_place as det;

    #[test]
    fn signed_volume_distinguishes_a_reversal_from_a_collapse() {
        assert_eq!(det(&mut [] as &mut [[i128; 0]]), Some(1));
        assert_eq!(det(&mut [[3, 1], [0, 2]]), Some(6));
        assert_eq!(det(&mut [[0, 2], [3, 1]]), Some(-6));
        assert_eq!(det(&mut [[1, 2], [2, 4]]), Some(0));
    }

    #[test]
    fn malformed_rows_and_arithmetic_exhaustion_do_not_report_zero() {
        assert_eq!(det(&mut [&mut [1, 2][..], &mut [3][..]]), None);
        assert_eq!(det(&mut [[i128::MAX, 0], [0, 2]]), None);
        assert_eq!(det(&mut [[i128::MIN]]), Some(i128::MIN));
    }
}

//! Certify that one scalar channel needs at least `k` state coordinates. The
//! model is a homogeneous autonomous linear system read by one fixed linear
//! meter, `y_t = c·Aᵗv`, each reading off by at most `error` in its own units.
//! The certificate is a lower bound only: it names no law and no upper bound,
//! and failing to certify proves nothing about smaller models.
//! Use [`super::Reader`] to compare named laws as words arrive.
//! For the proof and the effect of meter bias, see “The Hankel volume” in
//! `docs/math/recurrences/rulers.md` in the matching source checkout.

use std::vec::Vec;

use super::super::cartan::determinant;

/// What `2k − 1` consecutive readings certify about the model order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Certificate {
    /// Every model within the error budget carries at least `order` coordinates.
    AtLeast { order: usize, determinant: i64 },
    /// The minor does not exceed the error bound: neither a step up nor a step
    /// down follows.
    Inconclusive { determinant: i64 },
}

/// Why no reading was made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The window is empty or has even length.
    Window,
    /// A determinant intermediate did not fit `i128`, or the signed result
    /// did not fit `i64`. Neither refusal supplies evidence about order.
    Overflow,
}

/// Read the `k × k` Hankel matrix `H[i][j] = window[i + j]` of an odd window
/// of `2k − 1` readings. If the true model has fewer than `k` coordinates its
/// Hankel matrix has rank below `k`, so the measured one has a singular value
/// at most `k·error`; every other singular value is at most `B`, the largest
/// absolute row sum. Hence `|det H| > k·error·Bᵏ⁻¹` certifies order at least `k`.
///
/// ```
/// use morph::experimental::rank::{Certificate::*, certify};
/// // A lone pulse needs three coordinates even if each reading is off by one.
/// let pulse = [0, 0, 6, 0, 0];
/// assert_eq!(certify(&pulse, 1), Ok(AtLeast { order: 3, determinant: -216 }));
/// // Off by two, the order-two tape (−2, −2, 4, −2, −2) also fits.
/// assert_eq!(certify(&pulse, 2), Ok(Inconclusive { determinant: -216 }));
/// ```
pub fn certify(window: &[i64], error: u64) -> Result<Certificate, Refusal> {
    if window.len().is_multiple_of(2) {
        return Err(Refusal::Window);
    }
    let k = window.len().div_ceil(2);
    let hankel: Vec<Vec<i64>> = (0..k).map(|i| window[i..i + k].to_vec()).collect();
    let det = determinant(&hankel).ok_or(Refusal::Overflow)?;
    // A bound past u128 exceeds every i64 determinant: no certificate.
    let row = |i: usize| -> u128 {
        window[i..i + k]
            .iter()
            .map(|x| u128::from(x.unsigned_abs()))
            .sum()
    };
    let bound = (0..k).map(row).max().and_then(|b| {
        let mut bound = u128::try_from(k).ok()?.checked_mul(u128::from(error))?;
        for _ in 1..k {
            bound = bound.checked_mul(b)?;
        }
        Some(bound)
    });
    Ok(match bound {
        Some(bound) if u128::from(det.unsigned_abs()) > bound => Certificate::AtLeast {
            order: k,
            determinant: det,
        },
        _ => Certificate::Inconclusive { determinant: det },
    })
}

#[cfg(test)]
mod tests {
    use super::{Certificate::*, *};
    use std::vec;

    #[test]
    fn a_meter_offset_adds_visible_order_without_a_second_moving_coordinate() {
        let clean = [1, 2, 4];
        let biased = clean.map(|x| x + 1);
        assert_eq!(certify(&clean, 0), Ok(Inconclusive { determinant: 0 }));
        assert_eq!(
            certify(&biased, 0),
            Ok(AtLeast {
                order: 2,
                determinant: 1
            })
        );
        assert_eq!(certify(&biased, 1), Ok(Inconclusive { determinant: 1 }));
    }

    #[test]
    fn a_pulse_certifies_three_coordinates_until_an_order_two_tape_fits() {
        let pulse = [0, 0, 6, 0, 0];
        assert_eq!(
            certify(&pulse, 0),
            Ok(AtLeast {
                order: 3,
                determinant: -216
            })
        );
        assert_eq!(
            certify(&pulse, 1),
            Ok(AtLeast {
                order: 3,
                determinant: -216
            })
        );
        assert_eq!(certify(&pulse, 2), Ok(Inconclusive { determinant: -216 }));
        // The limit is attained: a third-turn tape (x² + x + 1) lies within two
        // of every reading, and its own three-by-three minor vanishes.
        let turn = [-2i64, -2, 4, -2, -2];
        for t in 2..5 {
            assert_eq!(turn[t], -turn[t - 1] - turn[t - 2]);
        }
        assert!(turn.iter().zip(pulse).all(|(a, b)| (a - b).abs() <= 2));
        assert_eq!(certify(&turn, 0), Ok(Inconclusive { determinant: 0 }));
        assert_eq!(
            certify(&turn[..3], 0),
            Ok(AtLeast {
                order: 2,
                determinant: -12
            })
        );
    }

    #[test]
    fn a_noiseless_cubic_certifies_three_but_a_hidden_mode_stays_unseen() {
        // Perrin counts obey x³ − x − 1: their minor is the discriminant.
        let mut perrin = vec![3i64, 0, 2];
        while perrin.len() < 7 {
            let n = perrin.len();
            perrin.push(perrin[n - 2] + perrin[n - 3]);
        }
        assert_eq!(
            certify(&perrin[..5], 0),
            Ok(AtLeast {
                order: 3,
                determinant: -23
            })
        );
        // Append a fourth coordinate the meter never reads (any law at all):
        // the readings are unchanged, so order four is not certified.
        assert_eq!(certify(&perrin, 0), Ok(Inconclusive { determinant: 0 }));
        // Silence certifies nothing and refutes nothing.
        assert_eq!(certify(&[0; 5], 0), Ok(Inconclusive { determinant: 0 }));
        // One reading: order one exactly when it exceeds the error.
        assert_eq!(
            certify(&[3], 2),
            Ok(AtLeast {
                order: 1,
                determinant: 3
            })
        );
        assert_eq!(certify(&[-3], 3), Ok(Inconclusive { determinant: -3 }));
    }

    #[test]
    fn malformed_windows_and_overflow_are_refusals_not_readings() {
        assert_eq!(certify(&[], 0), Err(Refusal::Window));
        assert_eq!(certify(&[1, 2], 0), Err(Refusal::Window));
        let huge = [i64::MAX, 0, i64::MAX];
        assert_eq!(certify(&huge, 0), Err(Refusal::Overflow));
        // A bound past u128 is no certificate: this window certifies order
        // three without error, but not at the widest error budget.
        let m = 1i64 << 40;
        let near = [m, m, m + 1, m, m];
        let det = -(3 * m + 1);
        assert_eq!(
            certify(&near, 0),
            Ok(AtLeast {
                order: 3,
                determinant: det
            })
        );
        assert_eq!(
            certify(&near, u64::MAX),
            Ok(Inconclusive { determinant: det })
        );
    }
}

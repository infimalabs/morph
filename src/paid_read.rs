//! Compare stopping now with paying for one prospective reply. No allocation or `std` required.

/// Risks before and after a prospective reading, excluding its fee.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadValue {
    /// Loss numerator for the best single action before the reply.
    pub stop: u64,
    /// Loss numerator when the action may depend on the reply.
    pub informed: u64,
    /// Whether the reduction in expected loss strictly exceeds the fee.
    pub buy: bool,
}

/// Price one prospective reading, not a receipt or authority to obtain it.
///
/// Each row names a possible reply, each column the same terminal action.
/// A cell is the sum of `joint_mass(world, reply) * loss(world, action)`;
/// `mass` is the total joint mass across worlds and replies. Dividing either
/// returned numerator by `mass` gives expected loss in the units of `fee`.
/// Do not normalize rows separately: that would give rare replies equal weight.
/// Include missing or late delivery as an outcome, using only information
/// available by the decision deadline. The fee is paid even then. An
/// impossible reply contributes a zero row.
///
/// Stopping minimizes the column totals. Reading lets each row take its own
/// minimum. Their difference is nonnegative because a reader can ignore every
/// reply.
/// Stop on a price tie. Returns `None` for no replies or actions, zero
/// total mass, or a column total or scaled fee that does not fit `u64`.
/// Calibration, loss units, and acquisition rights are the caller's.
///
/// ```
/// use morph::paid_read::{ReadValue, price_read};
///
/// // Equally likely states, unit mistake loss, perfect label at no cost.
/// assert_eq!(price_read(&[[0, 1], [1, 0]], 2, 0), Some(ReadValue {
///     stop: 1, informed: 0, buy: true,
/// }));
/// ```
pub fn price_read<const A: usize>(
    joint_loss: &[[u64; A]],
    mass: u64,
    fee: u64,
) -> Option<ReadValue> {
    if joint_loss.is_empty() || mass == 0 || A == 0 {
        return None;
    }
    let price = fee.checked_mul(mass)?;
    let mut columns = [0_u64; A];
    let mut informed = 0;
    for row in joint_loss {
        let mut best = u64::MAX;
        for (total, &loss) in columns.iter_mut().zip(row) {
            *total = total.checked_add(loss)?;
            best = best.min(loss);
        }
        // Row minima sum to at most any of the checked column totals.
        informed += best;
    }
    let stop = columns.into_iter().min()?;
    Some(ReadValue {
        stop,
        informed,
        buy: stop - informed > price,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn price_read_includes_missing_replies_and_charges_every_attempt() {
        // Loss 3 for a missed warrant, 2 for a false alarm. Four equally
        // weighted cases: one positive, one negative, and one of each missing.
        let rows = [[3, 0], [0, 2], [3, 2], [0, 0]];
        let quote = price_read(&rows, 4, 0).unwrap();
        assert_eq!((quote.stop, quote.informed, quote.buy), (4, 2, true));
        assert!(!price_read(&rows, 4, 1).unwrap().buy);
        let perfect = [[4, 0], [0, 4]];
        assert!(price_read(&perfect, 2, 1).unwrap().buy);
        assert!(!price_read(&perfect, 2, 2).unwrap().buy);
        let useless = price_read(&[[1, 3], [2, 4]], 3, 0).unwrap();
        assert_eq!((useless.stop, useless.informed, useless.buy), (3, 3, false));
        // The two truthful labels arrive too late. Only the common timeout is observable.
        assert_eq!(
            price_read(&[[0, 0], [0, 0], [4, 4]], 2, 0),
            Some(ReadValue {
                stop: 4,
                informed: 4,
                buy: false
            })
        );
    }

    #[test]
    fn price_read_matches_enumerating_every_contingent_action() {
        // Two replies, three actions. Enumerate all 3² policies directly.
        for mut code in 0..3_u32.pow(6) {
            let rows: [[u64; 3]; 2] = core::array::from_fn(|_| {
                core::array::from_fn(|_| {
                    let x = code % 3;
                    code /= 3;
                    u64::from(x) * 5
                })
            });
            let mut stop = u64::MAX;
            let mut informed = u64::MAX;
            for a in 0..3 {
                for b in 0..3 {
                    let loss = rows[0][a] + rows[1][b];
                    informed = informed.min(loss);
                    if a == b {
                        stop = stop.min(loss);
                    }
                }
            }
            for fee in [0, 1, 5] {
                let q = price_read(&rows, 2, fee).unwrap();
                let buy = informed + 2 * fee < stop;
                assert_eq!((q.stop, q.informed, q.buy), (stop, informed, buy));
                let doubled = [rows[0], rows[1], rows[0], rows[1]];
                let q2 = price_read(&doubled, 4, fee).unwrap();
                assert_eq!(
                    (q2.stop, q2.informed, q2.buy),
                    (2 * stop, 2 * informed, buy)
                );
            }
        }
    }

    #[test]
    fn price_read_refuses_undefined_or_unrepresentable_risks() {
        assert_eq!(price_read::<2>(&[], 1, 0), None);
        assert_eq!(price_read(&[[]], 1, 0), None);
        assert_eq!(price_read(&[[0, 0]], 0, 0), None);
        assert_eq!(price_read(&[[u64::MAX, 0], [1, 0]], 1, 0), None);
        assert_eq!(price_read(&[[0]], u64::MAX, 2), None);
        let max = price_read(&[[u64::MAX]], 1, u64::MAX).unwrap();
        assert_eq!(
            (max.stop, max.informed, max.buy),
            (u64::MAX, u64::MAX, false)
        );
    }
}

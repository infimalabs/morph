//! Use fixed [`Partition`] boundaries to locate a unit, [`Credit::grant`] to
//! grant against running entitlement, and [`settle`] to book a reserved turn's actual cost.
//!
//! [`Credit`] is what the first recipient is owed: its running entitlement
//! minus the units granted to it, held in [-1/2, 1/2) of one unit. Offering
//! `n` units at share `p` grants the first recipient `floor(c + n p + 1/2)`
//! and the second the rest, then carries the new difference. This is error
//! feedback on a running sum, the accumulator of Bresenham's line algorithm
//! and of a phase accumulator. Starting from [`Credit::EVEN`], the first
//! recipient's cumulative grant is its represented cumulative entitlement
//! rounded to the nearest unit, halves up. Restoring a credit continues that
//! history; it does not reset entitlement at the restore point.
//!
//! Entitlement is counted in the shares as represented by [`Share`] and in
//! the units actually offered. A recipient that splits its grants further is
//! fair to what it received, not to a product of nominal shares, so a nest
//! of splits carries no guarantee at its root. Keep one credit per fixed pair
//! of recipients and store the returned credit once per issued grant.
//!
//! With equal weights, a fixed one-slot partition always gives the slot to B.
//! For two successive one-unit offers, A gets the first unit. Restore the
//! credit after a restart so B gets the second.
//!
//! ```
//! use morph::{credit::{Credit, Share}, split::IntegerWeights};
//!
//! let weights = IntegerWeights::of(&[1, 1]).unwrap();
//! assert!(weights.ends(1).eq([0, 1])); // B owns rank zero
//!
//! let half = Share::of(1, 1).unwrap();
//! let (to_a, carry) = Credit::EVEN.grant(1, half);
//! assert_eq!(to_a, 1);
//! let saved = carry.bits();
//!
//! let (to_a, carry) = Credit::from_bits(saved).grant(1, half);
//! assert_eq!(to_a, 0); // B gets the unit
//! assert_eq!(carry, Credit::EVEN);
//! assert_eq!(Credit::EVEN.grant(1, half).0, 1); // resetting would pay A again
//! ```
//!
//! For many recipients, [`serve`] gives the next unit to whoever is owed most.
//! After [`reserve`] picks a recipient, [`settle`] adjusts the booked cost.
//! Refusal leaves the post-pick balances unchanged; it does not undo the pick.
//! The caller controls eligibility and verifies the receipt; a grant is not delivery.
//! Use [`Reservations`] to keep several turns open across changes of share or
//! eligibility, with a separate ticket for each correction.
//!
//! # Conservation cards
//! `CORE.CREDIT.GRANT`: [`Share`], [`Credit::grant`] and [`Credit::bits`] split
//! an offer and checkpoint its exact fractional remainder.
//! `CORE.CREDIT.SERVE`: [`serve`] moves a represented unit without changing
//! the sum of balance numerators. `CORE.CREDIT.SETTLE`: [`settle`] changes the
//! booked cost, not the sum. See `docs/proofs/credit/grant.md`,
//! `docs/proofs/credit/serve.md` and `docs/proofs/credit/settle.md` for the inverse data,
//! geometric-algebra reader, checked bounds and executable witnesses.

use crate::partition::Partition;

mod reservations;
pub use reservations::{
    OpenReservation, ReservationError, ReservationHeader, Reservations, Ticket, TicketParts,
};

/// A share of one whole as a multiple of 2^-64, from zero to one inclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Share(u128);

impl Share {
    /// Zero of the whole.
    pub const NOTHING: Self = Self(0);
    /// The whole.
    pub const ALL: Self = Self(1 << 64);

    /// Exact numerator on the `2^64` grid: zero for [`Self::NOTHING`],
    /// and `2^64` for [`Self::ALL`].
    pub const fn numerator(self) -> u128 {
        self.0
    }

    /// The first of two whole-number weights as a share of their sum,
    /// rounded down to a multiple of 2^-64. Two zero weights have no share.
    pub const fn of(first: u64, second: u64) -> Option<Self> {
        let sum = first as u128 + second as u128;
        if sum == 0 {
            return None;
        }
        Some(Self(((first as u128) << 64) / sum))
    }

    /// A binary64 fraction in [0, 1], rounded down to a multiple of 2^-64.
    /// Exact for zero and for every fraction of at least 2^-12; a smaller
    /// fraction loses less than 2^-64. Anything else returns None.
    pub fn from_fraction(fraction: f64) -> Option<Self> {
        if !(0.0..=1.0).contains(&fraction) {
            return None;
        }
        // Scaling by a power of two is exact, and the cast truncates.
        Some(Self((fraction * 18_446_744_073_709_551_616.0) as u128))
    }
}

/// The first recipient's entitlement minus its grants, in [-1/2, 1/2) of one
/// unit, stored with one half added as a multiple of 2^-64.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Credit(u64);

impl Credit {
    /// Nothing owed either way.
    pub const EVEN: Self = Self(1 << 63);

    /// Restore a stored credit.
    pub const fn from_bits(bits: u64) -> Self {
        Self(bits)
    }

    /// Exact checkpoint `(credit + 1/2) * 2^64`. Restore with [`Self::from_bits`].
    pub const fn bits(self) -> u64 {
        self.0
    }

    /// Units owed to the first recipient, negative when it is ahead, rounded
    /// to binary64. Display this value; save [`Self::bits`] to resume.
    ///
    /// Two checkpoints can display the same balance but grant the next unit
    /// to different recipients. The “Who gets the next unit after a restart?”
    /// example in `README.md` shows how to reach these checkpoints.
    ///
    /// ```
    /// use morph::credit::{Credit, Share};
    ///
    /// let exact = 3_u64 << 62;
    /// let quarter = Share::of(1, 3).unwrap();
    /// let three_quarters = Share::of(3, 1).unwrap();
    /// for (saved, expected) in [(exact, [1, 0]), (exact - 1, [0, 1])] {
    ///     let credit = Credit::from_bits(saved);
    ///     assert_eq!(credit.owed(), 0.25);
    ///     let (first, next) = credit.grant(1, quarter);
    ///     let (second, _) = next.grant(1, three_quarters);
    ///     assert_eq!([first, second], expected);
    /// }
    /// ```
    pub fn owed(self) -> f64 {
        (self.0 ^ (1 << 63)) as i64 as f64 / 18_446_744_073_709_551_616.0
    }

    /// Offer `units` at `share`: the first recipient's grant and the credit
    /// to carry. The second recipient receives the rest. The grant never
    /// exceeds `units`, and the sum cannot overflow.
    #[must_use]
    pub const fn grant(self, units: u64, share: Share) -> (u64, Self) {
        let owed = self.0 as u128 + units as u128 * share.0;
        ((owed >> 64) as u64, Self(owed as u64))
    }
}

/// Serve one unit to whichever of many recipients is owed most.
///
/// `owed[i]` is recipient `i`'s running entitlement minus the units it has
/// received, counted in units of `1 / shares.total()`. The call adds each
/// cell's width to its balance, subtracts the total from the largest balance
/// (the lowest index on a tie) and returns that index. The balances keep
/// their sum.
///
/// Supply only eligible recipients. Keep readiness and balances by identity:
/// zero width earns nothing this turn, but a ready recipient can still win on
/// earlier credit. Even a positive weight can round to zero width.
///
/// The following bounds require zero initial balances, the same `n` recipients
/// on every call and a fixed total. Shares may change. No recipient is ever
/// owed more than `1/2 + 1/3 + ... + 1/n` units or ahead by more than `1 - 1/n`.
/// When 2 through `n` all divide the total, no rule that never takes a unit
/// back can promise a smaller amount owed. No call is refused for overflow
/// while `floor(total * (1 + 1/2 + ... + 1/n))` fits `i64`. Every total up to
/// 2^57 qualifies on targets with at most 64-bit `usize`. Proofs: `docs/proofs/credit/serve.md`.
///
/// Returns None and changes nothing when the lengths differ, the total is
/// zero or above `i64::MAX`, or a balance would overflow.
///
/// ```
/// use morph::{credit::{reserve, serve, settle}, partition::Partition, split::IntegerWeights};
///
/// let mut owed = [0; 3]; // A, B, C in sevenths
/// assert_eq!(serve(&mut owed, Partition::from_ends(&[0, 3, 7]).unwrap()), Some(2));
/// assert_eq!(owed, [0, 3, -3]);
///
/// // Same ends as the byte example: B owns no byte but wins on scores [2, 3, 2].
/// for weights in [[2, 0, 5], [4, 1, 10]] {
///     assert!(IntegerWeights::of(&weights).unwrap().ends(7).eq([2, 2, 7]));
/// }
/// let all = Partition::from_ends(&[2, 2, 7]).unwrap();
/// let mut trial = owed;
/// let picked = reserve(&mut trial, all, 1).unwrap();
/// assert_eq!(picked, 1);
/// settle(&mut trial, all, picked, 1, 0).unwrap();
/// assert_eq!(trial, owed);
/// assert_eq!(serve(&mut trial, all), Some(1)); // unchanged retry
///
/// // If B is asleep, rank only A and C. Both score 2, so A wins.
/// let mut ready = [owed[0], owed[2]];
/// assert_eq!(serve(&mut ready, Partition::from_ends(&[2, 7]).unwrap()), Some(0));
/// owed = [ready[0], owed[1], ready[1]];
/// assert_eq!(owed, [-5, 3, 2]);
/// ```
pub fn serve(owed: &mut [i64], shares: Partition<'_>) -> Option<usize> {
    reserve(owed, shares, 1)
}

/// Pick one recipient for a turn provisionally charged at `units`.
///
/// Equivalent to [`serve`] with all the ends multiplied by `units`, without
/// constructing those ends. A tie selects the lowest index. The returned
/// index and the same partition and `units` can be passed to [`settle`] once
/// the actual cost is known. This books one turn, not `units` separate picks.
///
/// Supply only eligible recipients, regardless of width, and keep the same
/// index-to-recipient mapping through settlement. Settling at zero cost restores
/// the old balances, so retrying unchanged picks the same recipient again.
///
/// Returns `None` without changing any balance if the lengths differ, the
/// scaled total is outside `1..=i64::MAX`, or a provisional balance overflows.
pub fn reserve(owed: &mut [i64], shares: Partition<'_>, units: u64) -> Option<usize> {
    let total = scaled_total(shares.total(), units)?;
    if shares.range(owed.len()).is_some() || shares.range(owed.len().checked_sub(1)?).is_none() {
        return None;
    }
    // Every scaled width is at most the checked total.
    let widths = (0..owed.len()).map(|cell| {
        let range = shares.range(cell).unwrap();
        Some(((range.end - range.start) * units) as i64)
    });
    reserve_widths(owed, total, widths)
}

fn scaled_total(total: u64, units: u64) -> Option<i64> {
    i64::try_from(total.checked_mul(units)?)
        .ok()
        .filter(|&total| total > 0)
}

fn reserve_widths(
    owed: &mut [i64],
    total: i64,
    widths: impl Iterator<Item = Option<i64>> + Clone,
) -> Option<usize> {
    let mut most: Option<(usize, i64)> = None;
    for (cell, (&balance, width)) in owed.iter().zip(widths.clone()).enumerate() {
        let Some(width) = width else { continue };
        let due = balance.checked_add(width)?;
        if most.is_none_or(|(_, top)| due > top) {
            most = Some((cell, due));
        }
    }
    let (served, top) = most?;
    top.checked_sub(total)?;
    for (balance, width) in owed.iter_mut().zip(widths) {
        *balance += width.unwrap_or(0); // all eligible scores checked above
    }
    owed[served] -= total;
    Some(served)
}

/// Replace a served turn's provisional charge with its actual cost.
///
/// Pick with [`reserve`] on `shares` for `reserved` units. Pass its returned
/// index, the same balances, partition and reservation here, exactly once
/// before the next pick. A zero cost cancels the turn's charge. With total `W`
/// and width `w`, each recipient earns `(cost - reserved) * w` more, and the
/// served recipient also pays `(cost - reserved) * W`. The balance sum is unchanged.
///
/// Returns `None` without changing the **post-pick** balances if the lengths
/// differ, the index is missing, the scaled total is zero or exceeds `i64::MAX`,
/// or a final balance cannot fit `i64`. Does not verify the pick's history or
/// enforce a cost cap. For bounded costs see `docs/proofs/credit/settle.md`.
///
/// A wins twice and spends three units in both runs. B earns a tenth of
/// the first cost and three tenths of the second. Swapping the costs changes
/// the next winner, so save settled balances by identity on the same grid.
///
/// ```
/// use morph::{credit::{reserve, settle}, partition::Partition};
///
/// fn checkpoint(first: u64, second: u64, after_first: [i64; 2]) -> [i64; 2] {
///     let mut owed = [0; 2]; // A and B, in tenths
///     let shares = Partition::from_ends(&[9, 10]).unwrap();
///     let picked = reserve(&mut owed, shares, 2).unwrap();
///     assert_eq!((picked, owed), (0, [-2, 2]));
///     settle(&mut owed, shares, picked, 2, first).unwrap();
///     assert_eq!(owed, after_first);
///
///     let shares = Partition::from_ends(&[7, 10]).unwrap();
///     let picked = reserve(&mut owed, shares, 2).unwrap();
///     assert_eq!(picked, 0);
///     settle(&mut owed, shares, picked, 2, second).unwrap();
///     owed
/// }
///
/// let mut early = checkpoint(1, 2, [-1, 1]); // refund one unit on the first turn
/// let mut late = checkpoint(2, 1, [-2, 2]);  // refund it on the second
/// assert_eq!(early, [-7, 7]);
/// assert_eq!(late, [-5, 5]);
///
/// let next = Partition::from_ends(&[8, 10]).unwrap();
/// assert_eq!(reserve(&mut early, next, 2), Some(1)); // scores 9:11
/// assert_eq!(reserve(&mut late, next, 2), Some(0));  // scores 11:9
/// ```
pub fn settle(
    owed: &mut [i64],
    shares: Partition<'_>,
    served: usize,
    reserved: u64,
    cost: u64,
) -> Option<()> {
    let total = shares.total();
    if !(1..=i64::MAX as u64).contains(&total.checked_mul(reserved)?)
        || served >= owed.len()
        || shares.range(owed.len()).is_some()
        || shares.range(owed.len() - 1).is_none()
    {
        return None;
    }
    correct_widths(owed, total, served, reserved, cost, |i| {
        let range = shares.range(i).unwrap(); // lengths checked above
        range.end - range.start
    })
}

fn correct_widths(
    owed: &mut [i64],
    total: u64,
    served: usize,
    reserved: u64,
    cost: u64,
    width: impl Fn(usize) -> u64,
) -> Option<()> {
    let rest = i128::from(cost) - i128::from(reserved);
    if rest == 0 {
        return Some(());
    }
    let delta = |i| {
        let width = i128::from(width(i));
        rest * if i == served {
            width - i128::from(total)
        } else {
            width
        }
    };
    for i in 0..owed.len() {
        if let Ok(new) = i64::try_from(i128::from(owed[i]) + delta(i)) {
            owed[i] = new;
        } else {
            // Only refusal revisits the prefix; undo exactly the changes made.
            for (j, balance) in owed[..i].iter_mut().enumerate() {
                *balance = (i128::from(*balance) - delta(j)) as i64;
            }
            return None;
        }
    }
    Some(())
}

#[cfg(all(test, target_has_atomic = "64"))]
mod atomic_tests;

#[cfg(test)]
mod settlement_tests;

#[cfg(test)]
mod tests {
    use super::{Credit, Share, serve};
    use crate::partition::Partition;
    use crate::split::Weights;
    use crate::turn;
    use std::collections::BTreeSet;
    use std::vec;

    /// `1/2 + ... + 1/n` of `total`, exact when 2 through n all divide it.
    fn harmonic(total: i64, n: i64) -> i64 {
        (2..=n).map(|k| total / k).sum()
    }

    #[test]
    fn shrinking_support_meets_both_proved_bounds_exactly() {
        const TOTAL: i64 = 840; // divisible by 1 through 8
        for n in 2..=8usize {
            let (mut owed, mut waiting, mut left) = (vec![0i64; n], vec![true; n], n as u64);
            let mut ends = vec![0u64; n];
            while left > 1 {
                // Share evenly among recipients never yet served.
                let mut end = 0;
                for (slot, &waits) in ends.iter_mut().zip(&waiting) {
                    end += if waits { TOTAL as u64 / left } else { 0 };
                    *slot = end;
                }
                let served = serve(&mut owed, Partition::from_ends(&ends).unwrap()).unwrap();
                assert!(waiting[served]);
                waiting[served] = false;
                left -= 1;
            }
            assert_eq!(owed.iter().sum::<i64>(), 0);
            assert_eq!(owed.iter().max(), Some(&harmonic(TOTAL, n as i64)));
            assert_eq!(owed.iter().min(), Some(&(TOTAL / n as i64 - TOTAL)));
        }
    }

    #[test]
    fn every_reachable_state_of_three_on_sixths_stays_within_both_bounds() {
        // Total 6: owed at most 5/6 of a unit, ahead by at most 4/6.
        let mut seen = BTreeSet::from([[0i64; 3]]);
        let mut frontier = vec![[0i64; 3]];
        while let Some(state) = frontier.pop() {
            for first in 0..=6 {
                for second in first..=6 {
                    let mut owed = state;
                    serve(
                        &mut owed,
                        Partition::from_ends(&[first, second, 6]).unwrap(),
                    )
                    .unwrap();
                    assert!(owed.iter().all(|balance| (-4..=5).contains(balance)));
                    assert_eq!(owed.iter().sum::<i64>(), 0);
                    if seen.insert(owed) {
                        frontier.push(owed);
                    }
                }
            }
        }
        assert!(seen.iter().any(|state| state.contains(&5)));
        assert!(seen.iter().any(|state| state.contains(&-4)));
    }

    #[test]
    fn two_recipients_on_single_units_match_the_carried_credit() {
        // Shares in 256ths are exact in both forms.
        let (mut owed, mut credit) = ([0i64; 2], Credit::EVEN);
        for at in 0..1_000 {
            let first = turn::golden(at) >> 56;
            let served = serve(&mut owed, Partition::from_ends(&[first, 256]).unwrap()).unwrap();
            let (grant, carried) = credit.grant(1, Share::of(first, 256 - first).unwrap());
            credit = carried;
            assert_eq!(served == 0, grant == 1);
            assert_eq!(owed[0] as f64 / 256.0, credit.owed());
        }
    }

    #[test]
    fn changing_weights_conserve_units_within_the_bounds() {
        const TOTAL: i64 = 720_720; // divisible by 1 through 16
        let (mut owed, mut entitled, mut received) = ([0i64; 16], [0i64; 16], [0i64; 16]);
        let (mut ends, mut counter) = ([0u64; 16], 0);
        for at in 0..20_000 {
            // Fresh weights from 0 to 7 every turn, one of them forced positive.
            let mut weights = [0.0; 16];
            for weight in &mut weights {
                counter += 1;
                *weight = (turn::golden(counter) >> 61) as f64;
            }
            weights[at % 16] += 1.0;
            let locked = Weights::of(&weights).unwrap();
            for (slot, end) in ends.iter_mut().zip(locked.ends(TOTAL as u64)) {
                *slot = end;
            }
            let shares = Partition::from_ends(&ends).unwrap();
            let served = serve(&mut owed, shares).unwrap();
            received[served] += TOTAL;
            for cell in 0..16 {
                let range = shares.range(cell).unwrap();
                entitled[cell] += (range.end - range.start) as i64;
                assert_eq!(owed[cell], entitled[cell] - received[cell]);
                assert!((TOTAL / 16 - TOTAL..=harmonic(TOTAL, 16)).contains(&owed[cell]));
            }
        }
    }

    #[test]
    fn two_recipients_are_refused_only_above_the_safe_total() {
        // Largest total whose floored three-halves fits i64, then one more.
        const SAFE: u64 = 6_148_914_691_236_517_205;
        for (total, fits) in [(SAFE, true), (SAFE + 1, false)] {
            let mut owed = [0i64; 2];
            let near_even = [total.div_ceil(2), total];
            assert_eq!(
                serve(&mut owed, Partition::from_ends(&near_even).unwrap()),
                Some(0)
            );
            let waiting = owed;
            assert_eq!(waiting[1], (total / 2) as i64);
            // Everything to the recipient left waiting forms three halves of
            // the total on the way to a balance that fits either way.
            let served = serve(&mut owed, Partition::from_ends(&[0, total]).unwrap());
            assert_eq!(served, fits.then_some(1));
            assert_eq!(owed, waiting);
        }
    }

    #[test]
    fn a_refused_call_changes_nothing() {
        let ends = [2, 6];
        let shares = Partition::from_ends(&ends).unwrap();
        for mut owed in [
            vec![],
            vec![0],
            vec![0; 3],
            vec![i64::MAX, 0],
            vec![i64::MIN; 2],
        ] {
            let before = owed.clone();
            assert_eq!(serve(&mut owed, shares), None);
            assert_eq!(owed, before);
        }
        assert_eq!(
            serve(&mut [0, 0], Partition::from_ends(&[0, 0]).unwrap()),
            None
        );
        assert_eq!(
            serve(&mut [0], Partition::from_ends(&[u64::MAX]).unwrap()),
            None
        );
    }

    const HALF: i128 = 1 << 63;

    /// Offer one unit per share and return the widest gap between running
    /// entitlement and grants, in units of 2^-64.
    fn widest_gap(shares: impl Iterator<Item = Share>) -> i128 {
        let (mut credit, mut granted, mut entitled) = (Credit::EVEN, 0i128, 0i128);
        let mut widest = 0;
        for share in shares {
            let (grant, carried) = credit.grant(1, share);
            credit = carried;
            granted += i128::from(grant) << 64;
            entitled += share.0 as i128;
            let gap = entitled - granted;
            assert!((-HALF..HALF).contains(&gap));
            assert_eq!(i128::from(credit.bits()) - HALF, gap);
            widest = widest.max(gap.abs());
        }
        widest
    }

    #[test]
    fn every_prefix_is_within_half_a_unit_of_its_entitlement() {
        let (quarter, half) = (Share::of(1, 3).unwrap(), Share::of(1, 1).unwrap());
        let three_quarters = Share::of(3, 1).unwrap();

        assert_eq!(widest_gap((0..256).map(|_| quarter)), HALF);
        let switched = (0..256).map(|turn| if turn < 128 { quarter } else { three_quarters });
        assert_eq!(widest_gap(switched), HALF);
        // The share that defeats the memoryless golden step.
        let in_step = (1..=256).map(|at| {
            if turn::golden(at) < 1 << 63 {
                quarter
            } else {
                half
            }
        });
        assert_eq!(widest_gap(in_step), HALF);
        // A share with no finite binary expansion is rounded down once.
        assert!(widest_gap((0..100_000).map(|_| Share::of(1, 2).unwrap())) < HALF);
    }

    #[test]
    fn an_interrupted_grant_keeps_its_history() {
        // Checkpoint after a half-unit tie; resetting here changes the next grant.
        // Compare both paths against the rounded cumulative ledger, not two
        // implementations of the same per-call carry update.
        let mut live = Credit::EVEN;
        let mut saved = live.bits();
        let (mut earned, mut issued) = (0_i128, 0_i128);
        for (units, a, b) in [(4, 1, 3), (2, 1, 3), (6, 3, 1), (7, 1, 2), (1, 0, 1)] {
            let share = Share::of(a, b).unwrap();
            let p = (i128::from(a) << 64) / i128::from(a + b);
            earned += i128::from(units) * p;
            let rounded = (earned + HALF) >> 64;
            let (n, next) = live.grant(units, share);
            let (resumed, after) = Credit::from_bits(saved).grant(units, share);
            assert_eq!(i128::from(n), rounded - issued);
            assert_eq!((resumed, after.bits()), (n, next.bits()));
            assert_eq!(i128::from(after.bits()) - HALF, earned - (rounded << 64));
            live = next;
            saved = after.bits();
            issued = rounded;
        }
    }

    #[test]
    fn a_batch_and_its_single_units_end_alike() {
        for share in [Share::of(1, 2).unwrap(), Share::of(5, 1).unwrap()] {
            let (mut singly, mut credit) = (0, Credit::from_bits(12_345));
            for _ in 0..1_000 {
                let (grant, carried) = credit.grant(1, share);
                singly += grant;
                credit = carried;
            }
            assert_eq!(
                Credit::from_bits(12_345).grant(1_000, share),
                (singly, credit)
            );
        }
    }

    #[test]
    fn shares_have_denominator_two_to_the_sixty_four() {
        assert_eq!(Share::NOTHING.numerator(), 0);
        assert_eq!(Share::ALL.numerator(), 1_u128 << 64);
        assert_eq!(Share::of(1, 3), Some(Share(1 << 62)));
        assert_eq!(Share::of(7, 0), Some(Share::ALL));
        assert_eq!(Share::of(0, 7), Some(Share::NOTHING));
        assert_eq!(Share::of(u64::MAX, u64::MAX), Some(Share(1 << 63)));
        assert_eq!(Share::of(0, 0), None);
        // One third is rounded down.
        let third = Share::of(1, 2).unwrap();
        let p = third.numerator();
        assert!(p * 3 < 1 << 64 && (p + 1) * 3 > 1 << 64);

        assert_eq!(Share::from_fraction(1.0), Some(Share::ALL));
        assert_eq!(Share::from_fraction(0.25), Share::of(1, 3));
        assert_eq!(Share::from_fraction(0.0), Some(Share::NOTHING));
        let small = 2f64.powi(-12);
        assert_eq!(
            Share::from_fraction(small * (1.0 + f64::EPSILON)),
            Some(Share((1 << 52) + 1))
        );
        assert_eq!(Share::from_fraction(2f64.powi(-65)), Some(Share::NOTHING));
        for bad in [-f64::MIN_POSITIVE, 1.000_000_1, f64::NAN, f64::INFINITY] {
            assert_eq!(Share::from_fraction(bad), None);
        }
    }

    #[test]
    fn extreme_offers_stay_exact() {
        let credit = Credit::from_bits(u64::MAX);
        assert_eq!(credit.grant(0, Share::ALL), (0, credit));
        assert_eq!(credit.grant(u64::MAX, Share::NOTHING), (0, credit));
        assert_eq!(credit.grant(u64::MAX, Share::ALL), (u64::MAX, credit));
        // (2^64 - 1) + (2^64 - 1) * 2^63 = 2^63 * 2^64 + (2^63 - 1).
        let half = Share::of(1, 1).unwrap();
        assert_eq!(
            credit.grant(u64::MAX, half),
            (1 << 63, Credit::from_bits((1 << 63) - 1))
        );
        assert_eq!(Credit::EVEN.owed(), 0.0);
        assert_eq!(Credit::from_bits(0).owed(), -0.5);
    }

    #[test]
    fn a_nested_split_is_fair_only_to_what_it_received() {
        // A group receives half of single units, which lands on odd turns.
        // Inside it, one member asks for everything on even turns only.
        let half = Share::of(1, 1).unwrap();
        let (mut outer, mut inner, mut member) = (Credit::EVEN, Credit::EVEN, 0);
        for at in 1..=8 {
            let (arrived, carried) = outer.grant(1, half);
            outer = carried;
            assert_eq!(arrived, at % 2);
            let wants = if at % 2 == 0 {
                Share::ALL
            } else {
                Share::NOTHING
            };
            let (grant, carried) = inner.grant(arrived, wants);
            inner = carried;
            member += grant;
        }
        // Multiplying the nominal shares would promise two units.
        assert_eq!((member, inner), (0, Credit::EVEN));
    }
}

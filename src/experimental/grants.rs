//! Continue two-way grants from partial credit information, or repair a
//! distribution of interchangeable whole units with locks per owner.

use crate::credit::{Credit, Share};

/// All consecutive credit words between two inclusive endpoints.
/// Use [`Credit`] instead when you have the exact checkpoint.
///
/// ```
/// use morph::{credit::{Credit, Share}, experimental::grants::CreditRange};
///
/// // Two adjacent words display as a quarter. A live issuer knows which.
/// let cut = 3 << 62;
/// let range = CreditRange::new(Credit::from_bits(cut - 1), Credit::from_bits(cut)).unwrap();
/// let offer = range.grant(1, Share::of(1, 3).unwrap());
/// assert_eq!(offer.certain(), None); // don't choose a winner
/// let next = offer.after(1).unwrap(); // the issuer reports that A won
/// assert_eq!(next.grant(1, Share::of(3, 1).unwrap()).certain().unwrap().0, 0);
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CreditRange {
    low: Credit,
    high: Credit,
}

impl CreditRange {
    /// Reject reversed bounds. A range crossing word zero needs two pieces.
    pub fn new(low: Credit, high: Credit) -> Option<Self> {
        (low.bits() <= high.bits()).then_some(Self { low, high })
    }

    /// Least and greatest possible credits, in [`Credit::bits`] order.
    pub fn bounds(self) -> (Credit, Credit) {
        (self.low, self.high)
    }

    /// Express `word` at the same offset in `target`. Reject a word outside
    /// this range or unequal widths. Swapping the ranges undoes the change.
    ///
    /// This is a coordinate for comparison, not a payment or a replacement
    /// checkpoint. A fixed share can pay differently after translation.
    /// With [`Self::share_for_cut`] at the same offset in both ranges,
    /// the next one-unit payment and closing word agree.
    pub fn rebase(self, word: Credit, target: Self) -> Option<Credit> {
        let offset = word.bits().checked_sub(self.low.bits())?;
        let span = self.high.bits() - self.low.bits();
        if offset > span || span != target.high.bits() - target.low.bits() {
            return None;
        }
        Some(Credit::from_bits(target.low.bits() + offset))
    }

    /// Choose a one-unit offer that pays B on exactly the lowest `lower`
    /// opening words and A on the rest. Returns `None` unless both can win.
    /// `lower` counts possible credits, not units of service.
    ///
    /// Use only when free to set A's share. Moving the opening range changes
    /// this share but preserves the winner and closing credit at each offset.
    /// Feed the actual winner to [`GrantRange::after`] to cut again.
    pub fn share_for_cut(self, lower: u64) -> Option<Share> {
        let cut = self.low.bits().checked_add(lower)?;
        if lower == 0 || cut > self.high.bits() {
            return None;
        }
        // The two weights sum to 2^64. The word at the cut just pays A.
        Share::of(cut.wrapping_neg(), cut)
    }

    /// Quote one batch for the same two recipients, units and share at
    /// every opening. One [`Credit::grant`] and constant space. No payment
    /// is made, and agreement on a total need not imply the same order.
    #[must_use]
    pub fn grant(self, units: u64, share: Share) -> GrantRange {
        let (minimum, first) = self.low.grant(units, share);
        let span = self.high.bits() - self.low.bits();
        let last = Credit::from_bits(first.bits().wrapping_add(span));
        GrantRange {
            minimum,
            first,
            last,
        }
    }
}

/// Possible first-recipient totals and the closing credits attached to each.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GrantRange {
    minimum: u64,
    first: Credit,
    last: Credit,
}

impl GrantRange {
    /// The common grant and next range, or `None` if the openings disagree.
    pub fn certain(self) -> Option<(u64, CreditRange)> {
        CreditRange::new(self.first, self.last).map(|next| (self.minimum, next))
    }

    /// All possible totals: one amount or two consecutive amounts.
    pub fn amounts(self) -> core::ops::RangeInclusive<u64> {
        // A carry raises the minimum by one, still at most the units offered.
        self.minimum..=self.minimum + u64::from(self.first.bits() > self.last.bits())
    }

    /// Exact remaining credits given the amount actually paid to the first
    /// recipient. `None` contradicts the range or offer. A missing receipt
    /// is not a payment of zero; keep both possibilities if they differ.
    pub fn after(self, paid: u64) -> Option<CreditRange> {
        match (
            paid.checked_sub(self.minimum)?,
            self.first.bits() > self.last.bits(),
        ) {
            (0, false) => CreditRange::new(self.first, self.last),
            (0, true) => CreditRange::new(self.first, Credit::from_bits(u64::MAX)),
            (1, true) => CreditRange::new(Credit::from_bits(0), self.last),
            _ => None,
        }
    }
}

/// One owner's existing assignment and bounds on its final count.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Owner {
    pub assigned: u64,
    pub locked: u64,
    pub min: u64,
    pub max: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// A supplied output slice does not have one slot per owner.
    OutputLength,
    /// The owner at this index locks more units than it has.
    InvalidLock { owner: usize },
    /// The sum of the existing assignments exceeds `u64::MAX`.
    TotalOverflow,
    /// No allocation obeys the bounds, the locks, and the requested total.
    Infeasible,
    /// A feasible allocation exists but exceeds the transfer budget.
    BudgetExceeded { minimum: u64 },
}

/// Enough of a fixed set of owners to price a later repair, not to execute it.
///
/// Use [`Group::of`] at the leaves. Join disjoint groups and impose bounds on
/// their combined counts, working up the tree. Transfers may cross group
/// boundaries freely. Use [`Group::split`] on the children to pass a target
/// back down. Keep the leaves to know *which* grants move. A changed leaf
/// needs a fresh summary of its branch.
#[derive(Clone, Copy, Debug)]
pub struct Group {
    old: u64,
    lower: u64,
    upper: u64,
    // At total n, exactly min(kept, n - incoming) units can keep their owner.
    kept: u64,
    incoming: u64,
}

impl Group {
    /// Summarize a slice, checking locks and bounds as in [`repair`].
    /// An empty slice has only total zero. A lower sum wider than `u64`
    /// is infeasible; a wider upper sum still permits representable totals.
    pub fn of(owners: &[Owner]) -> Result<Self, Error> {
        let [mut old, mut lower, mut upper, mut kept, mut incoming] = [0_u128; 5];
        for (i, &owner) in owners.iter().enumerate() {
            let lo = owner.min.max(owner.locked);
            if owner.locked > owner.assigned {
                return Err(Error::InvalidLock { owner: i });
            }
            if lo > owner.max {
                return Err(Error::Infeasible);
            }
            old += u128::from(owner.assigned);
            lower += u128::from(lo);
            upper += u128::from(owner.max);
            kept += u128::from(owner.assigned.min(owner.max));
            incoming += u128::from(lo.saturating_sub(owner.assigned));
        }
        Ok(Self {
            old: old.try_into().map_err(|_| Error::TotalOverflow)?,
            lower: lower.try_into().map_err(|_| Error::Infeasible)?,
            upper: upper.min(u128::from(u64::MAX)) as u64,
            // kept <= old and incoming <= lower.
            kept: kept as u64,
            incoming: incoming as u64,
        })
    }

    /// Combine disjoint sets of owners. As in [`Group::of`], the old total
    /// must fit in `u64` and there must be a representable final total.
    /// The caller checks disjointness; no identities are stored.
    pub fn join(self, other: Self) -> Result<Self, Error> {
        let old = self
            .old
            .checked_add(other.old)
            .ok_or(Error::TotalOverflow)?;
        let lower = self
            .lower
            .checked_add(other.lower)
            .ok_or(Error::Infeasible)?;
        Ok(Self {
            old,
            lower,
            upper: self.upper.saturating_add(other.upper),
            kept: self.kept + other.kept,
            incoming: self.incoming + other.incoming,
        })
    }

    /// Restrict this group's final count, endpoints included, before joining
    /// it to another group. Refuses an empty intersection.
    pub fn restrict(mut self, min: u64, max: u64) -> Result<Self, Error> {
        self.lower = self.lower.max(min);
        self.upper = self.upper.min(max);
        if self.lower > self.upper {
            return Err(Error::Infeasible);
        }
        // A cap can force departures; a floor can force arrivals. Keep
        // those costs even when the parent has room to spare.
        self.kept = self.kept.min(self.upper - self.incoming);
        self.incoming = self.incoming.max(self.lower.saturating_sub(self.kept));
        Ok(self)
    }

    /// Fewest units changing owner at `total`, or [`Error::Infeasible`].
    /// New units and retirements are free, as in [`repair`]. Joining two
    /// groups can turn a retirement and an issue into a paid transfer.
    pub fn minimum(self, total: u64) -> Result<u64, Error> {
        if !(self.lower..=self.upper).contains(&total) {
            return Err(Error::Infeasible);
        }
        Ok(self.old.min(total) - self.kept.min(total - self.incoming))
    }

    /// Split `total` between `self` and `other`, in that order, attaining
    /// `self.join(other)?.minimum(total)?` with optimal plans below them.
    /// The same disjointness requirement and errors apply. Check any extra
    /// parent quota and the transfer budget at the parent before descending.
    ///
    /// Adjust `self` first, whether adding or removing. For contiguous slices
    /// without extra quotas this reproduces [`repair`]'s input-order ties.
    /// Reverse the arguments to adjust `other` first: every division between
    /// the two results (in the same coordinates) is optimal, and only those.
    pub fn split(self, other: Self, total: u64) -> Result<(u64, u64), Error> {
        self.join(other)?.minimum(total)?;
        // Leave the other child at its clamped count if possible. That
        // count can exceed u64::MAX, but the remaining supply never does.
        let left = total
            .saturating_sub(other.incoming)
            .saturating_sub(other.kept)
            .clamp(self.lower, self.upper);
        Ok((left, total - left))
    }

    /// Follow every feasible final supply through the same ordered splits.
    /// Start here after imposing root quotas. This tracks alternative plans
    /// from one snapshot, not the effects of applying them in succession.
    pub fn path(self) -> SupplyPath {
        let turn = self.kept.saturating_add(self.incoming);
        SupplyPath {
            min: self.lower,
            max: self.upper,
            base: self.lower,
            keep: self.lower..turn,
            add: turn..self.upper,
        }
    }
}

/// One group's count as root supply varies. At most two runs of one-unit
/// increases survive at any depth. Each run names totals *before* a step.
/// Rebuild the affected paths if bounds, opening counts or tie order change.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SupplyPath {
    min: u64,
    max: u64,
    base: u64,
    keep: core::ops::Range<u64>,
    add: core::ops::Range<u64>,
}

impl SupplyPath {
    /// Planned local count, or `None` outside the feasible root totals.
    pub fn target(&self, total: u64) -> Option<u64> {
        let through = |run: &core::ops::Range<u64>| total.clamp(run.start, run.end) - run.start;
        (self.min..=self.max)
            .contains(&total)
            .then(|| self.base + through(&self.keep) + through(&self.add))
    }

    /// Root total whose next unit raises this count from `local` to
    /// `local + 1`. `None` if that step never occurs on this path.
    pub fn rank(&self, local: u64) -> Option<u64> {
        let offset = local.checked_sub(self.base)?;
        let kept = self.keep.end - self.keep.start;
        if offset < kept {
            Some(self.keep.start + offset)
        } else {
            let extra = offset - kept;
            (extra < self.add.end - self.add.start).then(|| self.add.start + extra)
        }
    }

    /// Descend through the two disjoint summaries used at this fork, in
    /// [`Group::split`] order. Reject incompatible totals or a different
    /// number of owner-preserving steps. Counts cannot check identities.
    pub fn split(&self, left: Group, right: Group) -> Option<(Self, Self)> {
        let kept = self.keep.end - self.keep.start;
        let end = self.base + kept + (self.add.end - self.add.start);
        let (a, b) = left.split(right, self.base).ok()?;
        let (x, y) = left.split(right, end).ok()?;
        let turn = |g: Group, lo, hi| g.kept.saturating_add(g.incoming).clamp(lo, hi);
        let l = turn(left, a, x);
        let r = turn(right, b, y);
        if l + r != self.base + kept {
            return None;
        }
        // Undo removals right first, then make additions left first.
        let undo = self.keep.start + (r - b);
        let issue = self.add.start + (x - l);
        Some((
            Self {
                min: self.min,
                max: self.max,
                base: a,
                keep: undo..self.keep.end,
                add: self.add.start..issue,
            },
            Self {
                min: self.min,
                max: self.max,
                base: b,
                keep: self.keep.start..undo,
                add: issue..self.add.end,
            },
        ))
    }
}

/// Return the exact minimum number of old units changing owner.
///
/// `total` is the final supply. Any difference from existing supply is either
/// new unassigned units or retired unlocked units, not an owner change. Units
/// are otherwise interchangeable, with no eligibility or migration costs.
/// The effective lower bound is `max(min, locked)`; the upper bound is `max`.
/// The existing total and requested total must both fit in `u64`.
///
/// With `out: None`, compute the minimum without materializing an allocation.
/// If supplied, `out` must have one slot per owner; on success it contains an
/// attaining allocation in input order, with slack distributed in that order.
/// On every error `out` is unchanged. This is a plan, not an execution receipt.
/// O(n) time, O(1) auxiliary space, no allocation.
pub fn repair(
    owners: &[Owner],
    total: u64,
    budget: u64,
    out: Option<&mut [u64]>,
) -> Result<u64, Error> {
    if out.as_ref().is_some_and(|out| out.len() != owners.len()) {
        return Err(Error::OutputLength);
    }
    let group = Group::of(owners)?;
    let minimum = group.minimum(total)?;
    if minimum > budget {
        return Err(Error::BudgetExceeded { minimum });
    }
    if let Some(out) = out {
        // The clamped counts sum to kept + incoming, possibly wider than u64.
        let available = total - group.incoming;
        let mut add = available.saturating_sub(group.kept);
        let mut remove = group.kept.saturating_sub(available);
        for (&owner, slot) in owners.iter().zip(out) {
            let lo = owner.min.max(owner.locked);
            let count = owner.assigned.clamp(lo, owner.max);
            let up = add.min(owner.max - count);
            let down = remove.min(count - lo);
            add -= up;
            remove -= down;
            *slot = count + up - down;
        }
    }
    Ok(minimum)
}

/// One owner's part of a repair, without a lifetime count of spent grants.
///
/// Keep one per owner on a common grid. After [`crate::credit::serve`], use the
/// updated balances and include the pick in `movable` only if it can move.
/// Making a grant permanent decreases `movable` without changing `owed`.
/// To plan *before* issuing new units, add their earned ticks to `owed` and
/// include the new units in the final supply, not in `movable`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Queue {
    /// Assigned units that can still change owner.
    pub movable: u64,
    /// Entitlement minus **all** assignments, in ticks. Negative means ahead.
    pub owed: i64,
}

impl Queue {
    /// Bounds for [`repair`] that leave this balance within `tolerance` ticks
    /// of zero. Pass the final supply **excluding** all permanent grants.
    /// The resulting plan counts only movable units.
    ///
    /// Returns `None` for a grid outside `1..=i64::MAX` ticks per unit, a
    /// tolerance above `i64::MAX`, or no `u64` queue length meeting the bound.
    /// Individual bounds do not guarantee a feasible total.
    pub fn within(self, unit: u64, tolerance: u64) -> Option<Owner> {
        let (unit, earned) = self.net(unit)?;
        let limit = i128::from(i64::try_from(tolerance).ok()?);
        let min = ((earned - limit).max(0) + unit - 1) / unit;
        let max = (earned + limit).div_euclid(unit).min(i128::from(u64::MAX));
        if min > max {
            return None;
        }
        Some(Owner {
            assigned: self.movable,
            locked: 0,
            min: min as u64,
            max: max as u64,
        })
    }

    /// Replace the movable count at unchanged entitlement and permanent count.
    /// Returns `None` for a grid outside `1..=i64::MAX` or a balance outside `i64`.
    /// Check every owner before committing; this neither moves units nor
    /// verifies that the plan still applies.
    pub fn reassigned(self, unit: u64, movable: u64) -> Option<Self> {
        let (unit, earned) = self.net(unit)?;
        let owed = i64::try_from(earned - unit * i128::from(movable)).ok()?;
        Some(Self { movable, owed })
    }

    // Earned ticks less permanent grants. Even u64::MAX * i64::MAX leaves
    // room in i128 for both the signed balance and the tolerance.
    fn net(self, unit: u64) -> Option<(i128, i128)> {
        if unit == 0 {
            return None;
        }
        let unit = i128::from(i64::try_from(unit).ok()?);
        let earned = unit * i128::from(self.movable) + i128::from(self.owed);
        Some((unit, earned))
    }
}

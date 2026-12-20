//! Spend one window across independent menus. Keep child tables to replace
//! only the path to the root after a change. No table owns a permit.
//!
//! Use [`crate::choose`] for a single optional batch. Here **every** leaf must
//! choose one enabled entry, even at a loss. Include an explicit zero offer
//! first when waiting is legal. Index leaves and entries by stable positions;
//! disable an inadmissible transition with `None` instead of renumbering.

use crate::{Offer, Window};

/// Why no complete decision can be supplied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A required menu has no legal entry.
    Empty,
    /// A leaf was outside the caller's identity space.
    UnknownLeaf,
    /// Repeated leaf or declared dependency. Price the joint menu instead.
    Overlap,
    /// The table could not retain every attainable resource pair.
    TableFull,
    /// A resource or charge sum could not be represented.
    Overflow,
    /// The live commitments alone exceed the ceiling by this much.
    Overcommitted(usize),
    /// No plan passes the room test, even without a ceiling.
    NoRoom,
    /// Least extra ceiling needed with this reading and these menus.
    Shortfall(usize),
}

/// A complete selection within a subtree, not independent permissions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan<const N: usize> {
    /// Index in each leaf's menu. `None` means the leaf is outside this subtree.
    pub selected: [Option<usize>; N],
    /// Sum by field, with neither pressure nor transition charges discarded.
    pub offer: Offer,
}

impl<const N: usize> Plan<N> {
    fn key(&self) -> (i128, &[Option<usize>; N]) {
        (
            i128::from(self.offer.transition) - i128::from(self.offer.saving),
            &self.selected,
        )
    }

    fn pair(&self, other: &Self) -> Result<Self, Error> {
        let (a, b) = (self.offer, other.offer);
        Ok(Self {
            offer: Offer {
                starts: a.starts.checked_add(b.starts).ok_or(Error::Overflow)?,
                demand: a.demand.checked_add(b.demand).ok_or(Error::Overflow)?,
                saving: a.saving.checked_add(b.saving).ok_or(Error::Overflow)?,
                transition: a
                    .transition
                    .checked_add(b.transition)
                    .ok_or(Error::Overflow)?,
            },
            selected: core::array::from_fn(|i| self.selected[i].or(other.selected[i])),
        })
    }
}

/// The plan stays selected throughout `first..=last` with all else fixed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pick<'a, const N: usize> {
    /// One joint action to revalidate against the original snapshot.
    pub plan: &'a Plan<N>,
    /// Smallest hard ceiling admitting the selection, including active work.
    pub first: usize,
    /// Last ceiling before a strictly preferred action fits.
    pub last: usize,
}

/// Least net cost for each attainable `(starts, demand)` pair. `N` is the
/// global leaf count, `K` the caller's row limit **per retained node**.
/// The table is inline and uses no allocator. An error never returns a prefix.
#[derive(Debug)]
pub struct Table<const N: usize, const K: usize> {
    rows: [Plan<N>; K],
    len: usize,
    domains: u64,
}

impl<const N: usize, const K: usize> Table<N, K> {
    fn empty(domains: u64) -> Self {
        let blank = Plan {
            selected: [None; N],
            offer: Offer {
                starts: 0,
                demand: 0,
                saving: 0,
                transition: 0,
            },
        };
        Self {
            rows: [blank; K],
            len: 0,
            domains,
        }
    }

    fn retain(&mut self, candidate: Plan<N>) -> Result<(), Error> {
        let need = candidate.offer;
        for row in &mut self.rows[..self.len] {
            if row.offer.starts == need.starts && row.offer.demand == need.demand {
                if candidate.key() < row.key() {
                    *row = candidate;
                }
                return Ok(());
            }
        }
        *self.rows.get_mut(self.len).ok_or(Error::TableFull)? = candidate;
        self.len += 1;
        Ok(())
    }

    /// Declare legal alternatives for `id`. Set a bit in `domains` for each
    /// potentially shared job, exclusion or other coupling, **before** local
    /// pruning. Use zero for independent work. The caller must know that all
    /// remaining combinations are legal and their charges add.
    ///
    /// # Errors
    /// Refuses an invalid index, empty menu or insufficient table space.
    pub fn leaf(id: usize, domains: u64, menu: &[Option<Offer>]) -> Result<Self, Error> {
        if id >= N {
            return Err(Error::UnknownLeaf);
        }
        let mut table = Self::empty(domains);
        for (index, &entry) in menu.iter().enumerate() {
            if let Some(offer) = entry {
                let mut selected = [None; N];
                selected[id] = Some(index);
                table.retain(Plan { selected, offer })?;
            }
        }
        if table.len == 0 {
            Err(Error::Empty)
        } else {
            Ok(table)
        }
    }

    /// Attainable rows, in unspecified order. The identities, not row numbers,
    /// survive regrouping. Rebuild from the original menu on eligibility changes.
    #[must_use]
    pub fn plans(&self) -> &[Plan<N>] {
        &self.rows[..self.len]
    }

    /// Combine two independent subtrees. Every pair of rows is tried once;
    /// each candidate scans at most `K` rows and handles at most `N` identities.
    ///
    /// # Errors
    /// Rejects overlapping inputs, arithmetic overflow or insufficient rows.
    pub fn join(&self, other: &Self) -> Result<Self, Error> {
        if self.domains & other.domains != 0
            || self.rows[0]
                .selected
                .iter()
                .zip(&other.rows[0].selected)
                .any(|(a, b)| a.is_some() && b.is_some())
        {
            return Err(Error::Overlap);
        }
        let mut table = Self::empty(self.domains | other.domains);
        for a in self.plans() {
            for b in other.plans() {
                table.retain(a.pair(b)?)?;
            }
        }
        Ok(table)
    }

    /// Minimize transition minus saving, breaking ties lexicographically by
    /// menu indices in leaf order. Apply pressure and idle progress only here,
    /// not once per child. Count live work once in `window.active`.
    /// Idle progress bypasses the room estimate only for a profitable single
    /// start; a required loss still needs room.
    ///
    /// # Errors
    /// Reports existing excess, insufficient room, ceiling shortfall or overflow.
    pub fn select(&self, window: Window) -> Result<Pick<'_, N>, Error> {
        if window.active > window.ceiling {
            return Err(Error::Overcommitted(window.active - window.ceiling));
        }
        let eligible = self.plans().iter().filter(|p| {
            window.room.constraint(p.offer.demand).is_none()
                || window.progress
                    && window.active == 0
                    && p.offer.starts == 1
                    && p.offer.saving > p.offer.transition
        });
        let free = window.ceiling - window.active;
        let Some(plan) = eligible
            .clone()
            .filter(|p| p.offer.starts <= free)
            .min_by_key(|p| p.key())
        else {
            let least = eligible
                .map(|p| p.offer.starts)
                .min()
                .ok_or(Error::NoRoom)?;
            window.active.checked_add(least).ok_or(Error::Overflow)?;
            return Err(Error::Shortfall(least - free));
        };
        let next = eligible
            .filter(|p| p.key() < plan.key())
            .map(|p| p.offer.starts)
            .min();
        Ok(Pick {
            plan,
            first: window.active + plan.offer.starts,
            last: next
                .and_then(|n| window.active.checked_add(n))
                .map_or(usize::MAX, |n| n - 1),
        })
    }
}

/// Unpaid capacity at each common stage if every group may choose independently.
/// Each group lists mutually exclusive additional profiles, including temporary
/// peaks. Include outstanding exercisable rights until the host attests release;
/// count simultaneous commitments in `live`, not as mutually exclusive options.
/// Zero excess is a capacity check, not a release, fence or authorization.
///
/// # Errors
/// Refuses empty required menus and overflow of a simultaneous spend.
pub fn shortfall<const S: usize>(
    capacity: [usize; S],
    mut live: [usize; S],
    groups: &[&[[usize; S]]],
) -> Result<[usize; S], Error> {
    for group in groups {
        let (first, rest) = group.split_first().ok_or(Error::Empty)?;
        for (i, total) in live.iter_mut().enumerate() {
            let peak = rest.iter().fold(first[i], |m, p| m.max(p[i]));
            *total = total.checked_add(peak).ok_or(Error::Overflow)?;
        }
    }
    Ok(core::array::from_fn(|i| {
        live[i].saturating_sub(capacity[i])
    }))
}

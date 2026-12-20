//! Spend a shared allowance across independent menus of whole alternatives.
//! Keep child tables to replace only the path to the root after a change.
//!
//! Use [`single`] for a one-shot choice. In a [`Table`] **every** leaf must
//! choose one enabled entry, even at a loss. Include an explicit zero offer
//! first when waiting is legal. Index leaves and entries by stable positions;
//! disable an inadmissible transition with `None` instead of renumbering.
//! Repricing a menu requires the original offers, not just the retained rows.
//!
//! ```
//! use morph::menu::{Offer, Table};
//! let pair = Offer { spend: 2, saving: 3, ..Offer::default() };
//! let one = Offer { spend: 1, saving: 2, ..Offer::default() };
//! let wait = Some(Offer::default());
//! let a = Table::<2, 4>::leaf(0, 0, &[wait, Some(pair)]).unwrap();
//! let b = Table::leaf(1, 0, &[wait, Some(one)]).unwrap();
//! let both = a.join(&b).unwrap();
//! assert_eq!(both.select(2, 0, |_| true).unwrap().plan.selected, [Some(1), Some(0)]);
//! assert_eq!(both.select(1, 0, |_| true).unwrap().plan.selected, [Some(0), Some(1)]);
//! ```

/// Additive resource use and fixed charges. The default is a free entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Offer {
    /// Units drawn from the shared allowance.
    pub spend: usize,
    /// Units of a second resource. Set to zero if unused.
    pub demand: usize,
    /// Benefit in the caller's common unit.
    pub saving: u64,
    /// Cost in the same unit as `saving`.
    pub transition: u64,
}

impl Offer {
    fn net_cost(self) -> i128 {
        i128::from(self.transition) - i128::from(self.saving)
    }
}

/// Minimize transition minus saving among the supplied legal alternatives.
/// First tie wins. `None` entries retain their positions but cannot win.
/// Returns the index and bill, or `None` if no entry is enabled. Unlike a
/// table this consumes a stream once, in constant space, and cannot be requeried.
pub fn single(menu: impl IntoIterator<Item = Option<Offer>>) -> Option<(usize, Offer)> {
    menu.into_iter()
        .enumerate()
        .filter_map(|(index, entry)| Some((index, entry?)))
        .min_by_key(|(_, offer)| offer.net_cost())
}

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
    /// No attainable row is admissible even without a ceiling.
    Inadmissible,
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
        (self.offer.net_cost(), &self.selected)
    }

    fn pair(&self, other: &Self) -> Result<Self, Error> {
        let (a, b) = (self.offer, other.offer);
        Ok(Self {
            offer: Offer {
                spend: a.spend.checked_add(b.spend).ok_or(Error::Overflow)?,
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

/// Least net cost for each attainable `(spend, demand)` pair. `N` is the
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
            offer: Offer::default(),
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
            if row.offer.spend == need.spend && row.offer.demand == need.demand {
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
    /// menu indices in leaf order. `reserved` is already spoken for and
    /// does not appear in any leaf. Pass zero for an already net allowance.
    ///
    /// Apply `admit` at the root, independently of the ceiling. It must be
    /// stable and, at identical `(spend, demand)`, must never reject a better
    /// or tied row while accepting a worse one: only the best row survives.
    /// For instance, `|o| o.demand <= room` limits the second resource.
    /// To require a particular exact spend use `|o| o.spend == target`;
    /// changing the target, reserved units or predicate invalidates the range.
    /// A joint optimum does not grant the leaves independent spending rights.
    ///
    /// # Errors
    /// Reports prior excess, no admissible row, shortfall or overflow.
    pub fn select(
        &self,
        ceiling: usize,
        reserved: usize,
        admit: impl Fn(&Offer) -> bool,
    ) -> Result<Pick<'_, N>, Error> {
        if reserved > ceiling {
            return Err(Error::Overcommitted(reserved - ceiling));
        }
        let rows = self.plans().iter();
        let free = ceiling - reserved;
        let Some(plan) = rows
            .clone()
            .filter(|p| p.offer.spend <= free && admit(&p.offer))
            .min_by_key(|p| p.key())
        else {
            let least = rows
                .filter(|p| p.offer.spend > free && admit(&p.offer))
                .map(|p| p.offer.spend)
                .min()
                .ok_or(Error::Inadmissible)?;
            reserved.checked_add(least).ok_or(Error::Overflow)?;
            return Err(Error::Shortfall(least - free));
        };
        let next = rows
            .filter(|p| p.offer.spend > free && p.key() < plan.key() && admit(&p.offer))
            .map(|p| p.offer.spend)
            .min();
        Ok(Pick {
            plan,
            first: reserved + plan.offer.spend,
            last: next
                .and_then(|n| reserved.checked_add(n))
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

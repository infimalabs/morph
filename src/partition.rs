//! An ordered partition of a finite count: bytes, slots, samples, or ranks.
//! The caller supplies the unit, cell order, and cumulative exclusive ends.
//! Keep the same measurements and order when interpreting a saved address.
//! Proof card `CORE.PARTITION` (`docs/proofs/partition.md`):
//! [`Partition::locate`] and [`Partition::rank`] are inverse only when both
//! cell and offset are kept on the same frozen view, in the same unit.
//! Use [`RankSpan`] to change boundaries without guessing a lost offset.

use core::ops::Range;

pub mod ordered;
#[cfg(test)]
mod ordered_checks;

/// Borrowed cumulative ends. Empty cells have ranges but contain no ranks.
/// Raw ends are checked at construction; queries never allocate.
///
/// ```
/// use morph::partition::Partition;
///
/// // Three records cost 2, 0, and 5 bytes, in that order.
/// let p = Partition::from_ends(&[2, 2, 7]).unwrap();
/// assert_eq!(p.prefix_len(2), 2); // the first two records fit whole
/// assert_eq!(p.locate(2), Some((2, 0))); // byte 2 starts the third record
/// assert_eq!(p.rank((2, 0)), Some(2));
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Partition<'a> {
    ends: &'a [u64],
}

/// A nonempty interval of possible ranks in a domain of known size.
///
/// The host must check identity, generation, order and unit. Equal totals
/// cannot distinguish a repack from a rewrite. Keep EOF separately: it is
/// a boundary, not a unit, even on an empty domain.
///
/// ```
/// use morph::partition::{Partition, RankSpan, SpanError};
///
/// let old = Partition::from_ends(&[5, 8]).unwrap();
/// let new = Partition::from_ends(&[2, 2, 8]).unwrap();
/// let byte = old.point((1, 1)).unwrap();
/// let (chunk, offset) = byte.locate(new).unwrap();
/// assert_eq!((chunk, offset.exact()), (2, Some(4)));
///
/// // Only the old chunk survived. The new chunk is known, not its offset.
/// let possible = RankSpan::new(old.total(), old.range(1).unwrap()).unwrap();
/// let (chunk, offsets) = possible.locate(new).unwrap();
/// assert_eq!((chunk, offsets.ranks(), offsets.exact()), (2, 3..6, None));
/// assert_eq!(offsets.lift(new, chunk), Some(possible));
/// let bands = Partition::from_ends(&[4, 6]).unwrap();
/// assert_eq!(offsets.locate(bands), Err(SpanError::Split { cut: 4 }));
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RankSpan {
    total: u64,
    start: u64,
    end: u64,
}

/// Why a retained span cannot name a single cell in a new view.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpanError {
    /// The view does not cover the same number of units.
    UnequalTotal,
    /// Both `cut - 1` and `cut` are possible, in different cells.
    Split {
        /// First separating boundary in the queried view's coordinates.
        cut: u64,
    },
}

impl RankSpan {
    /// Restore a nonempty half-open interval contained in `0..total`.
    pub fn new(total: u64, ranks: Range<u64>) -> Option<Self> {
        (ranks.start < ranks.end && ranks.end <= total).then_some(Self {
            total,
            start: ranks.start,
            end: ranks.end,
        })
    }

    /// All ranks still possible, not the enclosing cell.
    pub fn ranks(self) -> Range<u64> {
        self.start..self.end
    }

    /// The unique rank, if determined.
    pub fn exact(self) -> Option<u64> {
        (self.end - self.start == 1).then_some(self.start)
    }

    /// Find the common cell and carry the remaining possibilities into its
    /// local coordinates. One binary search, even for a wide interval.
    /// The returned span can be queried on any partition of that cell.
    pub fn locate(self, view: Partition<'_>) -> Result<(usize, Self), SpanError> {
        if self.total != view.total() {
            return Err(SpanError::UnequalTotal);
        }
        // start < end <= total, so the first strictly larger end exists.
        let cell = view.prefix_len(self.start);
        let cut = view.ends[cell];
        if self.end > cut {
            return Err(SpanError::Split { cut });
        }
        let base = view.start(cell);
        Ok((
            cell,
            Self {
                total: cut - base,
                start: self.start - base,
                end: self.end - base,
            },
        ))
    }

    /// Undo a descent using the same parent and cell. Reject a missing
    /// cell or a width mismatch. The host binds the span to that cell.
    pub fn lift(self, parent: Partition<'_>, cell: usize) -> Option<Self> {
        let range = parent.range(cell)?;
        (range.end - range.start == self.total).then(|| Self {
            total: parent.total(),
            start: range.start + self.start,
            end: range.start + self.end,
        })
    }
}

impl<'a> Partition<'a> {
    /// Accept nondecreasing cumulative ends, measured from an implicit zero.
    pub fn from_ends(ends: &'a [u64]) -> Option<Self> {
        ends.is_sorted().then_some(Self { ends })
    }

    // Only for ends produced in nondecreasing order by the weight iterators.
    pub(crate) fn from_ordered(ends: &'a [u64]) -> Self {
        Self { ends }
    }

    /// Number of addressable units, not the number of cells.
    pub fn total(self) -> u64 {
        self.ends.last().copied().unwrap_or(0)
    }

    /// Longest whole-cell prefix costing at most `limit`, including all empty
    /// cells at the cut. A limit beyond the total admits every cell.
    pub fn prefix_len(self, limit: u64) -> usize {
        self.ends.partition_point(|&end| end <= limit)
    }

    fn start(self, cell: usize) -> u64 {
        if cell == 0 { 0 } else { self.ends[cell - 1] }
    }

    /// Half-open range occupied by a cell in the supplied order.
    pub fn range(self, cell: usize) -> Option<Range<u64>> {
        let &end = self.ends.get(cell)?;
        Some(self.start(cell)..end)
    }

    /// Address a unit by its cell and its offset inside that cell. The final
    /// endpoint is not a unit. An exact interior boundary belongs on the right.
    pub fn locate(self, rank: u64) -> Option<(usize, u64)> {
        let cell = self.prefix_len(rank);
        (cell < self.ends.len()).then(|| (cell, rank - self.start(cell)))
    }

    /// Recover a unit's absolute rank from its `(cell, offset)` address on
    /// this view. Reject a missing cell or an offset outside it rather than
    /// spilling into the next cell.
    pub fn rank(self, address: (usize, u64)) -> Option<u64> {
        let (cell, offset) = address;
        let range = self.range(cell)?;
        (offset < range.end - range.start).then(|| range.start + offset)
    }

    /// Carry a local unit address to another view with [`RankSpan::locate`].
    pub fn point(self, address: (usize, u64)) -> Option<RankSpan> {
        let start = self.rank(address)?;
        // An address is strictly below the exclusive end, even at u64::MAX.
        RankSpan::new(self.total(), start..start + 1)
    }

    /// Yield maximal ranges that change from one owner to another, in rank order.
    /// Compare stable owner labels, not cell indices: a label can span many cells.
    /// Both views must describe the same frozen rank space. Unequal totals or
    /// anything other than one label per cell (even an empty cell) returns `None`.
    /// Takes constant scratch and a linear walk over the ends, not the ranks.
    pub fn owner_changes<'id, T: Eq>(
        self,
        old_ids: &'id [T],
        after: Partition<'_>,
        new_ids: &'id [T],
    ) -> Option<impl Iterator<Item = (Range<u64>, &'id T, &'id T)>> {
        if self.total() != after.total()
            || self.ends.len() != old_ids.len()
            || after.ends.len() != new_ids.len()
        {
            return None;
        }
        let (mut i, mut j, mut start) = (0, 0, 0);
        let mut pieces = core::iter::from_fn(move || {
            while let (Some(&left), Some(&right)) = (self.ends.get(i), after.ends.get(j)) {
                let end = left.min(right);
                let range = start..end;
                let (from, to) = (&old_ids[i], &new_ids[j]);
                i += usize::from(left == end);
                j += usize::from(right == end);
                start = end;
                if !range.is_empty() && from != to {
                    return Some((range, from, to));
                }
            }
            None
        })
        .peekable();
        Some(core::iter::from_fn(move || {
            let (mut range, from, to) = pieces.next()?;
            while let Some((adjacent, _, _)) =
                pieces.next_if(|(next, a, b)| next.start == range.end && *a == from && *b == to)
            {
                range.end = adjacent.end;
            }
            Some((range, from, to))
        }))
    }
}

//! Choose a least-cost cover of an ordered run by nonempty contiguous spans.
//!
//! Use [`minimize`] for one bill or [`by_count`] to keep alternatives for
//! changing group allowances and common per-group fees.

use core::ops::Range;

/// The charge or status of a span after extending it to the supplied end.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Span {
    /// Legal span with a nonnegative, representable charge.
    Cost(u128),
    /// Illegal at this length; longer spans can still be tried.
    Skip,
    /// A barrier: this span and every longer span with the same start are illegal.
    End,
    /// Not enough evidence to price or admit this span.
    Unknown,
    /// Legal, but its charge alone exceeds `u128::MAX`.
    Overflow,
}

/// Refusal to quote a complete cover. Scratch contents are not a partial plan.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Insufficient scratch, including a size that cannot fit in `usize`.
    /// No span is visited.
    Storage,
    /// A visited span could not be evaluated. The end is exclusive.
    Unknown {
        /// The first index in the span.
        start: usize,
        /// One past the last index in the span.
        end: usize,
    },
    /// No legal cover of the run exists.
    NoCover,
    /// A legal cover exists, but every complete bill exceeds `u128::MAX`.
    Overflow,
}

// Order by preference, with the two non-finite states kept distinct.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
enum Value {
    Finite(u128),
    Overflow,
    #[default]
    Impossible,
}

impl Value {
    fn plus(self, right: Self) -> Self {
        match (self, right) {
            (Self::Impossible, _) | (_, Self::Impossible) => Self::Impossible,
            (Self::Finite(left), Self::Finite(right)) => {
                left.checked_add(right).map_or(Self::Overflow, Self::Finite)
            }
            _ => Self::Overflow,
        }
    }

    fn total(self) -> Result<u128, Error> {
        match self {
            Self::Finite(value) => Ok(value),
            Self::Overflow => Err(Error::Overflow),
            Self::Impossible => Err(Error::NoCover),
        }
    }
}

/// One suffix-cost scratch slot. Does not store a cut to reconstruct a plan.
#[derive(Clone, Copy, Debug, Default)]
pub struct CostCell(Value);

/// One scratch slot for a suffix cost and its selected first boundary.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cut {
    cost: u128,
    end: usize,
    overflow: bool,
}

trait Cell {
    fn value(&self) -> Value;
    fn set(&mut self, value: Value, end: usize);
}

impl Cell for CostCell {
    fn value(&self) -> Value {
        self.0
    }

    fn set(&mut self, value: Value, _: usize) {
        self.0 = value;
    }
}

impl Cell for Cut {
    fn value(&self) -> Value {
        if self.end != 0 {
            Value::Finite(self.cost)
        } else if self.overflow {
            Value::Overflow
        } else {
            Value::Impossible
        }
    }

    fn set(&mut self, value: Value, end: usize) {
        *self = match value {
            Value::Finite(cost) => Self {
                cost,
                end,
                overflow: false,
            },
            Value::Overflow => Self {
                overflow: true,
                ..Self::default()
            },
            Value::Impossible => Self::default(),
        };
    }
}

fn solve<E: FnMut(usize) -> Span>(
    cells: &mut [impl Cell],
    mut start_span: impl FnMut(usize) -> E,
) -> Result<u128, Error> {
    for start in (0..cells.len()).rev() {
        let mut extend = start_span(start);
        let mut best = Value::Impossible;
        let mut boundary = 0;
        for next in start..cells.len() {
            let end = next + 1;
            let charge = match extend(end) {
                Span::Cost(cost) => Value::Finite(cost),
                Span::Skip => continue,
                Span::End => break,
                Span::Unknown => return Err(Error::Unknown { start, end }),
                Span::Overflow => Value::Overflow,
            };
            let suffix = cells.get(end).map_or(Value::Finite(0), Cell::value);
            let value = charge.plus(suffix);
            if value <= best {
                best = value;
                boundary = end;
            }
        }
        cells[start].set(best, boundary);
    }
    cells.first().map_or(Ok(0), |cell| cell.value().total())
}

/// A complete quote on the specified input order, legality and charges.
#[derive(Clone, Copy, Debug)]
pub struct Plan<'a> {
    cuts: &'a [Cut],
    total: u128,
}

impl<'a> Plan<'a> {
    /// Minimum sum of the selected span charges.
    pub const fn cost(self) -> u128 {
        self.total
    }

    /// Replay the selected ranges from the beginning. To save the result,
    /// retain their exclusive ends and the caller's input identity.
    pub fn ranges(self) -> impl Iterator<Item = Range<usize>> + use<'a> {
        let mut start = 0;
        core::iter::from_fn(move || {
            let end = self.cuts.get(start)?.end;
            Some(core::mem::replace(&mut start, end)..end)
        })
    }
}

/// Return the least charge and a complete ordered cover. At equal costs
/// choose the longest first span, then apply the same rule to its suffix.
///
/// `start_span(start)` makes an incremental reader. The solver visits starts
/// in descending order. For each start, it calls the reader with exclusive
/// ends `start + 1` through `len`, in ascending order until a barrier.
/// Report the charge of the **whole span** at that end, not its increment.
/// `Skip` can be followed by a legal extension. `Unknown` aborts, even if
/// other spans have prices. Empty input costs zero and calls neither reader.
///
/// With constant-work readers this takes at most `len * (len + 1) / 2`
/// span visits, linear scratch, and no allocation. Scratch can be reused
/// for new charges or legality, but a saved winning cover alone does not
/// determine what wins after either changes.
///
/// # Errors
/// Refuses inadequate scratch, unknown evidence, infeasibility or a bill
/// that cannot fit in `u128`. An overflowing losing alternative is harmless.
pub fn minimize<'a, E: FnMut(usize) -> Span>(
    len: usize,
    scratch: &'a mut [Cut],
    start_span: impl FnMut(usize) -> E,
) -> Result<Plan<'a>, Error> {
    let cuts = scratch.get_mut(..len).ok_or(Error::Storage)?;
    let total = solve(cuts, start_span)?;
    Ok(Plan { cuts, total })
}

/// Compute the same minimum as [`minimize`] without writing any boundaries.
/// Takes one cost scratch slot per item, with the same reader and visit order.
///
/// # Errors
/// The same refusals as [`minimize`] apply.
pub fn minimum_cost<E: FnMut(usize) -> Span>(
    len: usize,
    scratch: &mut [CostCell],
    start_span: impl FnMut(usize) -> E,
) -> Result<u128, Error> {
    solve(scratch.get_mut(..len).ok_or(Error::Storage)?, start_span)
}

/// Best covers of a fixed run, indexed by exact group count.
/// Borrowing the scratch keeps the boundaries and their costs together.
#[derive(Clone, Copy, Debug)]
pub struct Counts<'a> {
    cuts: &'a [Cut],
    len: usize,
    horizon: usize,
}

/// Why a requested count cannot supply a plan.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CountError {
    /// The count exceeds the horizon passed to [`by_count`].
    BeyondHorizon,
    /// No complete cover has this many groups.
    NoCover,
    /// Every complete cover at this count overflows `u128`.
    Overflow,
}

impl<'a> Counts<'a> {
    /// Least base charge for exactly `groups` nonempty spans, in constant time.
    /// Zero groups cover only the empty run.
    ///
    /// # Errors
    /// Distinguishes an unsupported query from an impossible or overflowing bill.
    pub fn cost(self, groups: usize) -> Result<u128, CountError> {
        if groups > self.horizon {
            return Err(CountError::BeyondHorizon);
        }
        if groups == 0 && self.len == 0 {
            return Ok(0);
        }
        if groups == 0 || groups > self.len {
            return Err(CountError::NoCover);
        }
        match self.cuts[groups - 1].value() {
            Value::Finite(cost) => Ok(cost),
            Value::Overflow => Err(CountError::Overflow),
            Value::Impossible => Err(CountError::NoCover),
        }
    }

    /// Recover a complete choice in order, in constant work per group.
    ///
    /// # Errors
    /// The same refusals as [`Self::cost`], before yielding any range.
    pub fn ranges(
        self,
        groups: usize,
    ) -> Result<impl ExactSizeIterator<Item = Range<usize>> + use<'a>, CountError> {
        self.cost(groups)?;
        let width = self.len.min(self.horizon);
        let mut start = 0;
        Ok((0..groups).rev().map(move |remaining| {
            let end = self.cuts[start * width + remaining].end;
            core::mem::replace(&mut start, end)..end
        }))
    }
}

/// Retain the cheapest ordered cover for every count through `horizon`.
/// Supply `len * min(len, horizon)` [`Cut`] slots. Zero width needs no
/// scratch or observations. Otherwise the reader contract is [`minimize`]'s:
/// each start is extended once, not once per requested group count.
///
/// For fixed additive charges, after the first cut only the suffix and its
/// remaining count matter. At a tie take the latest first cut, recursively.
/// A common per-group fee cannot change the best cuts at any fixed count.
/// Rebuild if the order, eligibility or base costs change. When combining
/// runs, only claim a joint optimum if the horizons cover all feasible counts.
///
/// For `n` items and width `k = min(n, horizon)`, at most `n(n+1)/2`
/// span visits and `k` checked additions per visit. No allocation.
///
/// ```
/// use morph::partition::ordered::{Cut, Span, by_count};
/// let mut scratch = [Cut::default(); 9];
/// let plans = by_count(3, 3, &mut scratch, |start| {
///     move |end| Span::Cost([0, 6, 10][end - start - 1])
/// }).unwrap();
/// assert_eq!(plans.cost(2), Ok(6));
/// assert!(plans.ranges(2).unwrap().eq([0..2, 2..3]));
/// ```
///
/// # Errors
/// Refuses insufficient storage before reading, or the first unknown span
/// without returning a partial table. Infeasibility and overflow are local
/// to a count; see [`Counts::cost`].
pub fn by_count<'a, E: FnMut(usize) -> Span>(
    len: usize,
    horizon: usize,
    scratch: &'a mut [Cut],
    mut start_span: impl FnMut(usize) -> E,
) -> Result<Counts<'a>, Error> {
    let width = len.min(horizon);
    let slots = len.checked_mul(width).ok_or(Error::Storage)?;
    let cuts = scratch.get_mut(..slots).ok_or(Error::Storage)?;
    if width == 0 {
        return Ok(Counts { cuts, len, horizon });
    }
    for start in (0..len).rev() {
        let (row, later) = cuts[start * width..].split_at_mut(width);
        row.fill(Cut::default());
        let mut extend = start_span(start);
        for end in start + 1..=len {
            let charge = match extend(end) {
                Span::Cost(cost) => Value::Finite(cost),
                Span::Skip => continue,
                Span::End => break,
                Span::Unknown => return Err(Error::Unknown { start, end }),
                Span::Overflow => Value::Overflow,
            };
            if end == len {
                row[0].set(charge, end);
                break;
            }
            // Column j stores j+1 groups; the suffix needs one fewer.
            let offset = (end - start - 1) * width;
            let limit = (width - 1).min(len - end);
            for (best, suffix) in row[1..].iter_mut().zip(&later[offset..offset + limit]) {
                let candidate = charge.plus(suffix.value());
                if candidate <= best.value() {
                    best.set(candidate, end);
                }
            }
        }
    }
    Ok(Counts { cuts, len, horizon })
}

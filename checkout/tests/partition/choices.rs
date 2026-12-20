//! Three independent runs on one host. The first can change without rebuilding
//! the join of the other two. Stable run slots, not table order, name work.

use crate::retry_partition::{self, Estimate};
use morph::menu::{self, Offer, Table};
use morph::partition::ordered::{self, CountError, Counts, Cut, Span};
use morph::price::{self, Alternative, Price, Support};
use std::cell::Cell;

#[path = "choices/replay.rs"]
mod replay;

const RUNS: usize = 3;
const LIMIT: usize = 4;
const ROWS: usize = RUNS * LIMIT + 1;
type Scratch = [Cut; LIMIT * LIMIT];
type Joint = Table<RUNS, ROWS>;
type Ends = [Vec<usize>; RUNS];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Run {
    Proof(&'static [Estimate], u32),
    Archive(&'static [&'static [u8]], usize),
    ByLength(&'static [u128]),
}

impl Run {
    fn len(self) -> usize {
        match self {
            Self::Proof(items, _) => items.len(),
            Self::Archive(records, _) => records.len(),
            Self::ByLength(charges) => charges.len(),
        }
    }

    fn reader(self, start: usize) -> impl FnMut(usize) -> Span {
        let mut retry = match self {
            Self::Proof(items, deadline) => Some(retry_partition::extend(items, 0, deadline)),
            _ => None,
        };
        let mut bytes = 0;
        move |end| match self {
            Self::Proof(..) => retry.as_mut().unwrap()(end),
            Self::ByLength(charges) => Span::Cost(charges[end - start - 1]),
            Self::Archive(records, limit) => {
                let next = records[end - 1].len();
                if next > limit - bytes {
                    return Span::End;
                }
                bytes += next;
                // Read each record once, decoding its entire block. Omit the
                // requested bytes themselves: they cost the same for every cut.
                Span::Cost(bytes as u128 * (end - start - 1) as u128)
            }
        }
    }
}

// The host interns each disjoint source and input version. The outstanding
// grant owns a separate frozen range; it is not one of the proposed runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Input {
    runs: [Run; RUNS],
    domains: [u64; RUNS],
    epoch: u64,
    held: Option<(u64, usize)>, // domain mask and exclusive end of one issued group
}

impl Input {
    fn new(runs: [Run; RUNS]) -> Self {
        Self {
            runs,
            domains: [1, 2, 4],
            epoch: 1,
            held: None,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Error {
    Cover(ordered::Error),
    Menu(menu::Error),
    Price(price::Refusal),
    Arithmetic,
    Stale,
}

#[derive(Default, Debug)]
struct Work {
    spans: Cell<usize>,
    joins: usize,
    pairs: usize,
    rankings: usize,
}

impl Work {
    fn join(&mut self, a: &Joint, b: &Joint) -> Result<Joint, Error> {
        self.joins += 1;
        self.pairs += a.plans().len() * b.plans().len();
        a.join(b).map_err(Error::Menu)
    }

    fn leaf<'a>(
        &self,
        input: Input,
        slot: usize,
        scratch: &'a mut Scratch,
    ) -> Result<(Counts<'a>, Joint), Error> {
        let run = input.runs[slot];
        let counts = ordered::by_count(run.len(), run.len(), scratch, |start| {
            let mut read = run.reader(start);
            move |end| {
                self.spans.set(self.spans.get() + 1);
                read(end)
            }
        })
        .map_err(Error::Cover)?;
        let mut offers = [None; LIMIT + 1];
        for (spend, offer) in offers[..=run.len()].iter_mut().enumerate() {
            match counts.cost(spend) {
                Ok(cost) => {
                    *offer = Some(Offer {
                        spend,
                        transition: cost.try_into().map_err(|_| Error::Arithmetic)?,
                        ..Offer::default()
                    });
                }
                Err(CountError::NoCover) => {}
                Err(CountError::Overflow) => return Err(Error::Arithmetic),
                Err(CountError::BeyondHorizon) => unreachable!(),
            }
        }
        let leaf = Joint::leaf(slot, input.domains[slot], &offers).map_err(Error::Menu)?;
        Ok((counts, leaf))
    }
}

struct Prepared<'a> {
    input: Input,
    counts: [Counts<'a>; RUNS],
    right: Joint,
    root: Joint,
}

impl<'a> Prepared<'a> {
    fn build(
        input: Input,
        scratch: &'a mut [Scratch; RUNS],
        work: &mut Work,
    ) -> Result<Self, Error> {
        let [x, y, z] = scratch;
        let (a, left) = work.leaf(input, 0, x)?;
        let (b, middle) = work.leaf(input, 1, y)?;
        let (c, last) = work.leaf(input, 2, z)?;
        let right = work.join(&middle, &last)?;
        let root = work.join(&left, &right)?;
        Ok(Self {
            input,
            counts: [a, b, c],
            right,
            root,
        })
    }

    fn replace_first(
        &mut self,
        run: Run,
        slots: &'a mut Scratch,
        work: &mut Work,
    ) -> Result<(), Error> {
        let mut input = self.input;
        input.runs[0] = run;
        let (counts, leaf) = work.leaf(input, 0, slots)?;
        self.root = work.join(&leaf, &self.right)?;
        self.counts[0] = counts;
        self.input = input;
        Ok(())
    }

    fn market(&self, ceiling: usize) -> Result<Market<'_>, Error> {
        let reserved = usize::from(self.input.held.is_some());
        if let Some((mask, _)) = self.input.held
            && self.input.domains.iter().any(|d| d & mask != 0)
        {
            return Err(Error::Menu(menu::Error::Overlap));
        }
        let free = ceiling
            .checked_sub(reserved)
            .ok_or_else(|| Error::Menu(menu::Error::Overcommitted(reserved - ceiling)))?;
        // One winner per spend. Ascending total count owns price ties, then
        // menu's lexicographic run counts, then longest first within each run.
        let mut offers = [Alternative::Disabled; ROWS];
        for plan in self.root.plans() {
            let o = plan.offer;
            if o.spend <= free {
                offers[o.spend] = Alternative::Ready {
                    benefit: u64::MAX - o.transition,
                    units: o.spend.try_into().map_err(|_| Error::Arithmetic)?,
                };
            }
        }
        Ok(Market {
            prepared: self,
            ceiling,
            offers,
            support: None,
        })
    }
}

// A fresh market for a changed allowance. Borrowing the prepared inputs
// prevents reuse of a price interval across a leaf replacement.
struct Market<'a> {
    prepared: &'a Prepared<'a>,
    ceiling: usize,
    offers: [Alternative; ROWS],
    support: Option<Support>,
}

#[derive(Debug, PartialEq, Eq)]
struct Decision {
    input: Input,
    ceiling: usize,
    fee: Price,
    ends: Ends,
    numerator: u128,
}

impl Decision {
    fn resume(&self, current: Input, ceiling: usize, fee: Price) -> Result<&Ends, Error> {
        (self.input == current && self.ceiling == ceiling && self.fee == fee)
            .then_some(&self.ends)
            .ok_or(Error::Stale)
    }
}

impl Market<'_> {
    fn pick(&mut self, fee: Price, work: &mut Work) -> Result<Decision, Error> {
        let support = match self.support {
            // A wider scale may overflow even at the same rational price.
            Some(held) if i64::try_from(fee.units.get()).is_ok() && held.wins(fee) => held,
            _ => {
                work.rankings += 1;
                let best = price::select(&self.offers, fee).map_err(Error::Price)?;
                self.support = Some(best);
                best
            }
        };
        let plan = self
            .prepared
            .root
            .plans()
            .iter()
            .find(|row| row.offer.spend == support.index)
            .unwrap();
        let base = u128::from(plan.offer.transition) * u128::from(fee.units.get());
        let numerator = base
            .checked_add(support.index as u128 * u128::from(fee.points))
            .ok_or(Error::Arithmetic)?;
        let ends = std::array::from_fn(|i| {
            self.prepared.counts[i]
                .ranges(plan.selected[i].unwrap())
                .unwrap()
                .map(|r| r.end)
                .collect()
        });
        Ok(Decision {
            input: self.prepared.input,
            ceiling: self.ceiling,
            fee,
            ends,
            numerator,
        })
    }
}

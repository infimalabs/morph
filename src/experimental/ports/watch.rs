use super::{Error, Links, Reading, Relation, Term};
use std::{collections::VecDeque, vec, vec::Vec};

mod echoes;
pub use echoes::{Echo, EchoPlan, EchoSplit, Echoes, Suspect};

/// What one frozen equation says on this beat. A miss does not retire it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Residual {
    /// Zero, with no outstanding miss.
    Held,
    /// First observed zero since a miss, even if some checks were unavailable.
    Returned,
    /// Nonzero `level + Σ coefficient · sample`, not an attribution of blame.
    Miss(i128),
    /// A required sample was absent, including from the starting history.
    Missing,
    /// A checked product or sum did not fit.
    Refused,
}

/// One check on the latest receipt. The equation retains all its taps.
#[derive(Clone, Debug)]
pub struct Check<'a> {
    pub relation: &'a Relation,
    pub residual: Residual,
    latest: usize,
    outstanding: bool,
}

impl Check<'_> {
    /// All required readings as (age in ticks, term). Age zero is the
    /// receipt being checked; age one is the immediately preceding row.
    pub fn taps(&self) -> impl Iterator<Item = (usize, &Term)> {
        self.relation
            .terms
            .iter()
            .map(|t| (self.latest - t.offset, t))
    }

    /// Terms that use the new receipt, not an earlier sample.
    pub fn fresh(&self) -> impl Iterator<Item = &Term> {
        self.relation
            .terms
            .iter()
            .filter(|term| term.offset == self.latest)
    }

    fn observe(&mut self, past: &[VecDeque<Option<i64>>], row: &[Option<i64>]) {
        let mut total = Some(self.relation.level);
        for term in &self.relation.terms {
            let age = self.latest - term.offset;
            let sample = if age == 0 {
                row[term.port]
            } else {
                past[term.port][age - 1]
            };
            let Some(value) = sample else {
                self.residual = Residual::Missing;
                return;
            };
            total =
                total.and_then(|sum| sum.checked_add(term.coefficient.checked_mul(value.into())?));
        }
        self.residual = match total {
            None => Residual::Refused,
            Some(0) if self.outstanding => Residual::Returned,
            Some(0) => Residual::Held,
            Some(value) => Residual::Miss(value),
        };
        if let Some(value) = total {
            self.outstanding = value != 0;
        }
    }
}

/// Live checks of previously found relations. Keeps only the needed tail of
/// each port. No fitting or allocation on a new receipt.
pub struct Watch<'a> {
    checks: Vec<Check<'a>>,
    past: Vec<VecDeque<Option<i64>>>,
}

impl Reading {
    /// Keep each distinct direct link and filter, including tied offsets.
    /// Seed with the training prefix or just its tail, in the same port order.
    /// Short tails leave missing samples. Unequal lengths or the wrong port
    /// count give [`Error::Shape`]. A refused search supplies no equations;
    /// see [`Reading::relations`] and [`Reading::filters`] for those refusals.
    ///
    /// ```
    /// use morph::experimental::ports::{read, Limits, Residual};
    /// let samples = [3, 1, 4, 1, 5];
    /// let ports = [&samples[..]; 2];
    /// let limits = Limits { order: 2, delay: 0, stride: 1, readmit: false };
    /// let reading = read(&ports, limits).unwrap();
    /// let mut watch = reading.watch(&ports).unwrap();
    /// assert_eq!(watch.push(&[Some(9), Some(7)]).unwrap()[0].residual, Residual::Miss(2));
    /// assert_eq!(watch.push(&[Some(2), Some(2)]).unwrap()[0].residual, Residual::Returned);
    /// ```
    pub fn watch(&self, prefix: &[&[i64]]) -> Result<Watch<'_>, Error> {
        from_links(&self.relations, &self.shorter, prefix)
    }
}

pub(super) fn from_links<'a>(
    direct: &'a Links,
    shorter: &'a Links,
    prefix: &[&[i64]],
) -> Result<Watch<'a>, Error> {
    if prefix.len() != direct.len() || prefix.iter().any(|p| p.len() != prefix[0].len()) {
        return Err(Error::Shape);
    }
    // A link can occur under several ports. `shorter` holds only filters
    // not already supplied by the direct answer for that port.
    let mut links: Vec<_> = direct.iter().chain(shorter).flatten().flatten().collect();
    links.sort_unstable();
    links.dedup();
    let mut depths = vec![0; prefix.len()];
    let checks = links
        .into_iter()
        .map(|relation| {
            let latest = relation.terms.iter().map(|term| term.offset).max().unwrap();
            for term in &relation.terms {
                depths[term.port] = depths[term.port].max(latest - term.offset);
            }
            Check {
                relation,
                latest,
                residual: Residual::Missing,
                outstanding: false,
            }
        })
        .collect();
    let past = prefix
        .iter()
        .zip(depths)
        .map(|(samples, depth)| {
            samples
                .iter()
                .rev()
                .copied()
                .map(Some)
                .chain(std::iter::repeat(None))
                .take(depth)
                .collect()
        })
        .collect();
    Ok(Watch { checks, past })
}

impl<'a> Watch<'a> {
    /// Score the equations ending now, in relation order, then remember
    /// the actual samples, never a prediction. Pass `None` for a missing
    /// port. A malformed row gives [`Error::Shape`] without advancing.
    /// A delayed tap can echo an isolated miss on a later receipt; neither
    /// that nor a simultaneous miss proves a recurring or common cause.
    pub fn push(&mut self, row: &[Option<i64>]) -> Result<&[Check<'a>], Error> {
        self.observe(row)?;
        self.remember(row);
        Ok(&self.checks)
    }

    fn observe(&mut self, row: &[Option<i64>]) -> Result<(), Error> {
        if row.len() != self.past.len() {
            return Err(Error::Shape);
        }
        for check in &mut self.checks {
            check.observe(&self.past, row);
        }
        Ok(())
    }

    fn remember(&mut self, row: &[Option<i64>]) {
        for (tail, &value) in self.past.iter_mut().zip(row) {
            if !tail.is_empty() {
                tail.pop_back();
                tail.push_front(value);
            }
        }
    }
}

#[cfg(test)]
mod tests;

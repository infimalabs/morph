//! Keep only distinctions that can change a future reading or refusal.
//!
//! A row is a state, not a sample. Supply the **complete** table. Observe its
//! label initially and after each successful command. A refused command is
//! visible and leaves the state alone. Command numbers are column indices
//! local to a table. The caller assigns a common domain ID only to tables
//! with identical underlying states in identical row order, and binds each
//! checkpoint to the exact table that issued it. IDs do not authenticate data.
//!
//! ```
//! use morph::machine::{Machine, Migration};
//! // Both starts formerly read false and refused the only command.
//! let old = Machine::new(7, vec![(false, [None]), (false, [None])]).unwrap();
//! let saved = old.classes()[1];
//! let new = Machine::new(7, vec![(false, [None]), (false, [Some(0)])]).unwrap();
//! assert_eq!(old.migrate(saved, &new, 1).unwrap(),
//!     Migration::Split { starts: [0, 1], word: vec![0] });
//! // An authorized reading identifies start 1. Resume, then restrict again.
//! let next = new.step(new.classes()[1], 0).unwrap().unwrap();
//! assert_eq!(new.migrate(next, &old, 0), Ok(Migration::Ready(saved)));
//! ```

use std::{collections::HashSet, vec::Vec};

mod candidates;
pub use candidates::{Candidates, Observation, Prediction, Probe};

/// Invalid evidence or insufficient space, never evidence of a split.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// A command leaves the supplied state domain.
    BadTarget,
    /// The saved ID is not a class of the source table.
    UnknownClass,
    /// No such command column (distinct from a known refusal).
    UnknownCommand,
    /// State identities or row counts differ.
    DomainMismatch,
    /// A verified observation matches none of the remaining openings.
    Contradiction,
    /// Allocation failed or a caller's candidate or pair bound ran out.
    Workspace,
}

/// What the old class alone determines under the new commands and readings.
#[derive(Debug, Eq, PartialEq)]
pub enum Migration {
    /// Executable class in the target machine.
    Ready(usize),
    /// Two compatible old starts require different answers in the target.
    Split {
        /// Original row indices, not inferred values for the actual start.
        starts: [usize; 2],
        /// Target columns to replay. Empty means the initial readings differ.
        word: Vec<usize>,
    },
}

/// A closed partition of a complete deterministic table with `C` commands.
/// Class IDs are the least row indices in their classes, not dense ordinals.
#[derive(Debug)]
pub struct Machine<L, const C: usize> {
    domain: u64,
    rows: Vec<(L, [Option<usize>; C])>,
    classes: Vec<usize>,
}

impl<L: Ord, const C: usize> Machine<L, C> {
    /// Compile a table, where `None` is a refusal, not a missing observation.
    ///
    /// Start with all states together. After round `r`, equality means agreement
    /// on readings after fewer than `r` commands and refusals through `r`.
    /// Indeed, compare the current reading and the previous round's classes
    /// after each first command, with refusal separate. Thus classes only
    /// split. Stability gives closure by induction on words, and no split can
    /// separate equivalent starts. For `n > 0` at most `n` rounds are needed,
    /// each O((C+1) n log(n+1)) for constant-time labels. Three n-word arrays
    /// during preparation, one retained alongside the input table.
    pub fn new(domain: u64, rows: Vec<(L, [Option<usize>; C])>) -> Result<Self, Error> {
        let n = rows.len();
        if rows
            .iter()
            .any(|(_, steps)| steps.iter().flatten().any(|&j| j >= n))
        {
            return Err(Error::BadTarget);
        }
        let mut classes = Vec::new();
        let mut next = Vec::new();
        let mut order = Vec::new();
        for words in [&mut classes, &mut next, &mut order] {
            words.try_reserve_exact(n).map_err(|_| Error::Workspace)?;
        }
        classes.resize(n, 0);
        next.resize(n, 0);
        order.extend(0..n);
        loop {
            let key = |i: usize| {
                let (label, steps) = &rows[i];
                (label, steps.map(|s| s.map(|j| classes[j])))
            };
            order.sort_unstable_by_key(|&i| (key(i), i));
            let mut first = 0;
            for &i in &order {
                if key(first) != key(i) {
                    first = i;
                }
                next[i] = first;
            }
            if classes == next {
                return Ok(Self {
                    domain,
                    rows,
                    classes,
                });
            }
            core::mem::swap(&mut classes, &mut next);
        }
    }
}

impl<L, const C: usize> Machine<L, C> {
    /// Class to save for each original state. Equal entries are interchangeable
    /// for all words on this table only.
    pub fn classes(&self) -> &[usize] {
        &self.classes
    }

    /// Current reading of a valid class.
    pub fn read(&self, class: usize) -> Result<&L, Error> {
        if self.classes.get(class) != Some(&class) {
            return Err(Error::UnknownClass);
        }
        Ok(&self.rows[class].0)
    }

    /// Return the next class, or `Ok(None)` for a refused command.
    pub fn step(&self, class: usize, command: usize) -> Result<Option<usize>, Error> {
        self.read(class)?;
        let step = self.rows[class]
            .1
            .get(command)
            .ok_or(Error::UnknownCommand)?;
        Ok(step.map(|j| self.classes[j]))
    }

    /// Translate a saved class, not just its representative. A restriction can
    /// merge classes; expanding again cannot recreate the lost distinction.
    ///
    /// Scan at most `n` rows. On disagreement, search at most `pair_limit`
    /// distinct pairs of target classes. Each is visited once, so `n²` suffices;
    /// expected work O(n + (D+1) pairs), extra space O(pairs) including the word.
    ///
    /// On a split, [`Self::carry`] keeps every compatible opening, not just
    /// the two rows named by the diagnostic word.
    ///
    pub fn migrate<T: Eq, const D: usize>(
        &self,
        saved: usize,
        target: &Machine<T, D>,
        pair_limit: usize,
    ) -> Result<Migration, Error> {
        self.check_source(saved, target)?;
        let class = target.classes[saved];
        for (i, &old) in self.classes.iter().enumerate().skip(saved + 1) {
            if old == saved && target.classes[i] != class {
                let starts = [saved, i];
                let word = target.distinguish(starts, pair_limit)?;
                return Ok(Migration::Split { starts, word });
            }
        }
        Ok(Migration::Ready(class))
    }

    fn check_source<T, const D: usize>(
        &self,
        saved: usize,
        target: &Machine<T, D>,
    ) -> Result<(), Error> {
        if self.domain != target.domain || self.rows.len() != target.rows.len() {
            return Err(Error::DomainMismatch);
        }
        self.read(saved).map(|_| ())
    }
}

impl<L: Eq, const C: usize> Machine<L, C> {
    fn distinguish(&self, starts: [usize; 2], limit: usize) -> Result<Vec<usize>, Error> {
        if self.rows[starts[0]].0 != self.rows[starts[1]].0 {
            return Ok(Vec::new());
        }
        let mut seen = HashSet::new();
        let mut queue = Vec::new();
        let mut push = |queue: &mut Vec<_>, pair: [usize; 2], via| {
            if pair[0] != pair[1] && !seen.contains(&pair) {
                if queue.len() == limit {
                    return Err(Error::Workspace);
                }
                queue.try_reserve(1).map_err(|_| Error::Workspace)?;
                seen.try_reserve(1).map_err(|_| Error::Workspace)?;
                seen.insert(pair);
                queue.push((pair, via));
            }
            Ok(())
        };
        push(&mut queue, starts.map(|i| self.classes[i]), None)?;
        let mut at = 0;
        let mut word = Vec::new();
        // Equal successor pairs cannot separate. Unequal classes must have a
        // finite witness by refinement, even if neither command alone suffices.
        'search: loop {
            let ([a, b], _) = queue[at];
            if self.rows[a].0 != self.rows[b].0 {
                break;
            }
            for command in 0..C {
                match (self.step(a, command)?, self.step(b, command)?) {
                    (Some(x), Some(y)) => push(&mut queue, [x, y], Some((at, command)))?,
                    (None, None) => (),
                    _ => {
                        word.try_reserve(1).map_err(|_| Error::Workspace)?;
                        word.push(command);
                        break 'search;
                    }
                }
            }
            at += 1;
        }
        while let Some((parent, command)) = queue[at].1 {
            word.try_reserve(1).map_err(|_| Error::Workspace)?;
            word.push(command);
            at = parent;
        }
        word.reverse();
        Ok(word)
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod candidate_tests;

use super::{Error, Machine};
use std::vec::Vec;

/// A current read without a transition, or one command in the target table.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Probe {
    /// Read the current label without issuing a command.
    Read,
    /// Run the command at this target column.
    Command(usize),
}

/// A reading now or after success; a refused command leaves its state alone.
#[derive(Debug, Eq, PartialEq)]
pub enum Observation<'a, L> {
    /// The observed label, either current or following a successful command.
    Read(&'a L),
    /// A command refused without a transition.
    Refused,
}

/// What is determined before taking a reading or issuing a command.
#[derive(Debug, Eq, PartialEq)]
pub enum Prediction<'a, L> {
    /// Every compatible opening gives this observation.
    Common(Observation<'a, L>),
    /// Two incompatible modeled observations, not a list of possibilities.
    Disagreement([Observation<'a, L>; 2]),
}

/// All surviving `(opening row, current class)` pairs for one target machine.
/// Model and reply identity, command meaning, and permission belong to the host.
#[derive(Debug)]
pub struct Candidates<'a, L, const C: usize> {
    target: &'a Machine<L, C>,
    rows: Vec<(usize, usize)>,
}

impl<L, const C: usize> Machine<L, C> {
    /// Carry every row of `saved` into the target, without searching for a
    /// separating word. Scan at most twice through the source class indices,
    /// retaining two words per compatible opening. `limit` bounds their count.
    /// The host must supply a class from this exact source and attest that the
    /// common domain ID still means the same underlying rows in the same order.
    pub fn carry<'a, T, const D: usize>(
        &self,
        saved: usize,
        target: &'a Machine<T, D>,
        limit: usize,
    ) -> Result<Candidates<'a, T, D>, Error> {
        self.check_source(saved, target)?;
        let openings = self
            .classes
            .iter()
            .enumerate()
            .skip(saved)
            .filter_map(|(i, &class)| (class == saved).then_some(i));
        let count = openings.clone().take(limit.saturating_add(1)).count();
        if count > limit {
            return Err(Error::Workspace);
        }
        let mut rows = Vec::new();
        rows.try_reserve_exact(count)
            .map_err(|_| Error::Workspace)?;
        rows.extend(openings.map(|i| (i, target.classes[i])));
        Ok(Candidates { target, rows })
    }
}

impl<L, const C: usize> Candidates<'_, L, C> {
    /// Surviving pairs in opening row order, even after current classes merge.
    pub fn possibilities(&self) -> impl ExactSizeIterator<Item = (usize, usize)> + '_ {
        self.rows.iter().copied()
    }

    /// The determined current class, if all surviving openings have converged.
    pub fn unique_class(&self) -> Option<usize> {
        let class = self.rows[0].1;
        self.rows
            .iter()
            .all(|&(_, other)| other == class)
            .then_some(class)
    }

    /// Apply verified evidence about the opening, *not* the current state.
    /// The predicate is called once per surviving opening. If none matches,
    /// return `Contradiction` without changing the set.
    pub fn retain_openings(&mut self, mut permits: impl FnMut(usize) -> bool) -> Result<(), Error> {
        self.narrow(|(opening, class)| permits(opening).then_some(class))
    }

    fn narrow(
        &mut self,
        mut keep: impl FnMut((usize, usize)) -> Option<usize>,
    ) -> Result<(), Error> {
        let mut kept = 0;
        for i in 0..self.rows.len() {
            let pair = self.rows[i];
            if let Some(next) = keep(pair) {
                if kept != i || next != pair.1 {
                    self.rows[kept] = (pair.0, next);
                }
                kept += 1;
            }
        }
        if kept == 0 {
            return Err(Error::Contradiction);
        }
        self.rows.truncate(kept);
        Ok(())
    }
}

impl<'a, L: Eq, const C: usize> Candidates<'a, L, C> {
    /// Read-only forecast. Inspect at most one modeled outcome per survivor;
    /// equal readings do not imply equal successor classes.
    pub fn predict(&self, probe: Probe) -> Result<Prediction<'a, L>, Error> {
        check_command::<C>(probe)?;
        let outcome = |class| transition(self.target, class, probe).0;
        let first = outcome(self.rows[0].1);
        for &(_, class) in &self.rows[1..] {
            let next = outcome(class);
            if next != first {
                return Ok(Prediction::Disagreement([first, next]));
            }
        }
        Ok(Prediction::Common(first))
    }

    /// Apply a verified outcome, retaining and advancing exactly the matching
    /// openings. No allocation; one evaluation per survivor. Contradictory
    /// evidence or an invalid command leaves the candidates unchanged.
    /// The host admits freshness, identity and ordering before calling this.
    pub fn observe(&mut self, probe: Probe, observed: Observation<'_, L>) -> Result<(), Error> {
        check_command::<C>(probe)?;
        let target = self.target;
        self.narrow(|(_, class)| {
            let (outcome, next) = transition(target, class, probe);
            (outcome == observed).then_some(next)
        })
    }
}

fn check_command<const C: usize>(probe: Probe) -> Result<(), Error> {
    if matches!(probe, Probe::Command(i) if i >= C) {
        return Err(Error::UnknownCommand);
    }
    Ok(())
}

fn transition<L, const C: usize>(
    target: &Machine<L, C>,
    class: usize,
    probe: Probe,
) -> (Observation<'_, L>, usize) {
    let next = match probe {
        Probe::Read => class,
        Probe::Command(i) => match target.rows[class].1[i] {
            Some(row) => target.classes[row],
            None => return (Observation::Refused, class),
        },
    };
    (Observation::Read(&target.rows[next].0), next)
}

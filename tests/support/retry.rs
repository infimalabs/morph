//! Price a canonically ordered test run from child observations, not proof receipts.

use crate::retry_partition::Estimate;

/// Exact identities interned by the host, not timings or truncated digests.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Target {
    /// Target identity, including kind and configuration.
    pub id: u64,
    /// Relevant source, tool, environment and prerequisite identity.
    pub input: u64,
}

/// A finished child outcome, not timeout, cancellation, or receipt reuse.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    /// Successful execution.
    Passed,
    /// Failed execution.
    Failed,
}

/// A refused observation leaves the record unchanged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Ordered target or relevant input identity changed.
    Scope,
    /// Two target slots name the same required item.
    DuplicateTarget,
    /// The group is empty, out of order, or outside the selected run.
    Group,
    /// A preceding attempt is still open.
    Busy,
    /// The event is not for the current attempt, or a new ID was not fresh.
    Attempt,
    /// The retry does not name the last failure for this exact group.
    Retry,
    /// Child event out of order, duplicated, or missing its start.
    Order,
    /// Backward clock or elapsed ticks too wide for `Estimate`.
    Clock,
    /// The retry count cannot grow without overflowing.
    Exhausted,
}

#[derive(Clone, Copy, Debug)]
struct Active {
    next: usize,
    started: Option<u64>,
    last_end: Option<u64>,
    retry: Option<usize>,
}

#[derive(Clone, Copy, Debug)]
enum State {
    Idle,
    Running(Active),
    Failed(usize),
}

/// Bounded record for one serialized compatible run. It retains the latest
/// successful elapsed ticks and counted retries for each target, not history
/// or proof receipts. The host checkpoints the whole record and its input
/// identities together, resumes one writer, and retains the same tick epoch
/// until an active attempt ends. Attempt numbers increase across restarts
/// and input changes. No allocator is used.
#[derive(Clone, Debug)]
pub struct Evidence<const N: usize> {
    targets: [Target; N],
    samples: [Estimate; N],
    group: [bool; N],
    watermark: u64,
    state: State,
}

impl<const N: usize> Evidence<N> {
    /// Start without measurements, at the host's last issued attempt number.
    ///
    /// # Errors
    /// Refuses repeated target identity in the ordered run.
    pub fn new(targets: [Target; N], watermark: u64) -> Result<Self, Error> {
        for (index, target) in targets.iter().enumerate() {
            if targets[..index].iter().any(|before| before.id == target.id) {
                return Err(Error::DuplicateTarget);
            }
        }
        Ok(Self {
            targets,
            samples: [Estimate {
                ticks: None,
                retries: 0,
            }; N],
            group: [false; N],
            watermark,
            state: State::Idle,
        })
    }

    /// Read prices for this exact ordered input, leaving missing samples missing.
    ///
    /// # Errors
    /// Refuses any mismatch with the carried run.
    pub fn estimates(&self, targets: &[Target]) -> Result<&[Estimate; N], Error> {
        if self.targets != targets {
            return Err(Error::Scope);
        }
        Ok(&self.samples)
    }

    /// Highest accepted attempt number. Carry it forward when resetting scope.
    pub const fn watermark(&self) -> u64 {
        self.watermark
    }

    /// Observe a group after lease wait and shared prebuild. The group contains
    /// strictly increasing indices into `targets`. A retry names the preceding
    /// completed failure; cached groups do not open attempts.
    ///
    /// # Errors
    /// Refuses a changed scope, invalid group, overlapping attempt, stale ID or
    /// mismatched retry, including a retry after changing group membership.
    pub fn open(
        &mut self,
        id: u64,
        targets: &[Target],
        group: &[usize],
        retry_of: Option<u64>,
    ) -> Result<(), Error> {
        self.estimates(targets)?;
        if matches!(self.state, State::Running(_)) {
            return Err(Error::Busy);
        }
        if id <= self.watermark {
            return Err(Error::Attempt);
        }
        let Some(&first) = group.first() else {
            return Err(Error::Group);
        };
        if group.windows(2).any(|pair| pair[0] >= pair[1])
            || group.last().is_some_and(|&last| last >= N)
        {
            return Err(Error::Group);
        }
        let retry = if let Some(previous) = retry_of {
            match self.state {
                State::Failed(target)
                    if previous == self.watermark
                        && self
                            .group
                            .iter()
                            .enumerate()
                            .filter_map(|(i, &in_group)| in_group.then_some(i))
                            .eq(group.iter().copied()) =>
                {
                    Some(target)
                }
                _ => return Err(Error::Retry),
            }
        } else {
            self.group.fill(false);
            for &index in group {
                self.group[index] = true;
            }
            None
        };
        self.watermark = id;
        self.state = State::Running(Active {
            next: first,
            started: None,
            last_end: None,
            retry,
        });
        Ok(())
    }

    fn active(&self, id: u64) -> Result<Active, Error> {
        match self.state {
            State::Running(active) if id == self.watermark => Ok(active),
            _ => Err(Error::Attempt),
        }
    }

    /// Observe an actual start. Only reaching the failed child counts a retry.
    ///
    /// # Errors
    /// Refuses late, skipped, repeated or backward starts and retry overflow.
    pub fn start(&mut self, id: u64, target: usize, at: u64) -> Result<(), Error> {
        let mut active = self.active(id)?;
        if active.next != target || active.started.is_some() {
            return Err(Error::Order);
        }
        if active.last_end.is_some_and(|end| at < end) {
            return Err(Error::Clock);
        }
        if active.retry == Some(target) {
            let count = &mut self.samples[target].retries;
            *count = count.checked_add(1).ok_or(Error::Exhausted)?;
            active.retry = None;
        }
        active.started = Some(at);
        self.state = State::Running(active);
        Ok(())
    }

    /// Finish an observed child. A failure establishes a retry link but does
    /// not price a successful execution.
    ///
    /// # Errors
    /// Refuses stale or out-of-order completion or an unrepresentable time.
    pub fn finish(
        &mut self,
        id: u64,
        target: usize,
        at: u64,
        outcome: Outcome,
    ) -> Result<(), Error> {
        let active = self.active(id)?;
        if active.next != target {
            return Err(Error::Order);
        }
        let start = active.started.ok_or(Error::Order)?;
        let duration = at
            .checked_sub(start)
            .and_then(|ticks| u32::try_from(ticks).ok())
            .ok_or(Error::Clock)?;
        self.state = match outcome {
            Outcome::Failed => State::Failed(target),
            Outcome::Passed => {
                self.samples[target].ticks = Some(duration);
                if let Some(next) = self.group[target + 1..]
                    .iter()
                    .position(|&in_group| in_group)
                {
                    State::Running(Active {
                        next: target + 1 + next,
                        started: None,
                        last_end: Some(at),
                        ..active
                    })
                } else {
                    State::Idle
                }
            }
        };
        Ok(())
    }

    /// End after cancellation or timeout. No sample for the interrupted child
    /// or the unstarted suffix. Previously observed completions and starts stay.
    ///
    /// # Errors
    /// Refuses stale or already closed attempts.
    pub fn interrupt(&mut self, id: u64) -> Result<(), Error> {
        self.active(id)?;
        self.state = State::Idle;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saturated_retry_can_be_abandoned_but_never_wraps() {
        let targets = [Target { id: 0, input: 1 }];
        let mut record = Evidence::new(targets, 0).unwrap();
        record.samples[0].retries = u32::MAX;
        record.open(1, &targets, &[0], None).unwrap();
        record.start(1, 0, 1).unwrap();
        record.finish(1, 0, 2, Outcome::Failed).unwrap();
        record.open(2, &targets, &[0], Some(1)).unwrap();
        assert_eq!(record.start(2, 0, 1), Err(Error::Exhausted));
        assert_eq!(record.finish(2, 0, 2, Outcome::Passed), Err(Error::Order));
        record.interrupt(2).unwrap();
        record.open(3, &targets, &[0], None).unwrap();
        record.start(3, 0, 1).unwrap();
        record.finish(3, 0, 3, Outcome::Passed).unwrap();
        assert_eq!(
            record.estimates(&targets).unwrap()[0],
            Estimate {
                ticks: Some(2),
                retries: u32::MAX
            }
        );
    }
}

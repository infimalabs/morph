//! Price the next edits at a contested site, not the size of its file.
//!
//! Replay the same ordered pair on each legal layout. Keep a bounded prefix
//! per layout (or restore it by feeding the same observations again). This
//! compares one controlled opportunity, not a conflict rate inferred from
//! accepted commits. The host supplies identities, measurements and prices.

/// Identities assigned by the caller before applying any layout change.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Pair {
    /// Common ancestor revision.
    pub base: u64,
    /// Ordered logical edits, independent of their spelling in a layout.
    pub edits: [u64; 2],
    /// Site generation. Change it on a rename or attribution change.
    pub seam: u64,
}

/// One arm of a paired trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Arm {
    /// Untransformed starting point and proposed traffic.
    pub pair: Pair,
    /// Identity of this layout, including the transformed base.
    pub layout: u64,
}

/// One landing attempt, not one file touched or one conflict marker.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    /// Content overlap. Bytes actually read again before the next attempt.
    Overlap(u64),
    /// Published. Total dirty compiler units across the landing, including nonusers.
    Published(u64),
    /// Another publication moved the baseline. Rebind before trying again.
    Race,
    /// A path fell outside the permitted footprint.
    OutsideScope,
    /// The synthesized tree failed admission.
    Admission,
    /// Attempt or measurement unavailable.
    Unknown,
}

/// No comparison may be inferred from this observation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Equal edits or a different revision, site, edit order or layout.
    Attribution,
    /// Missing attempt, inconsistent duplicate, or attempt after a terminal result.
    Sequence,
    /// The caller's attempt budget was exhausted.
    Full,
    /// No publication observed yet.
    Incomplete,
    /// Not an attributable content retry. No cost assigned.
    Stopped(Outcome),
    /// A cost could not be represented.
    Overflow,
}

/// Keep the ordered outcomes of a single arm. Never evict a retry to make room.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Landing<const N: usize> {
    arm: Arm,
    attempts: [Outcome; N],
    len: usize,
}

impl<const N: usize> Landing<N> {
    /// Open an independent trial. No outcome is implied by an empty prefix.
    pub fn new(arm: Arm) -> Result<Self, Error> {
        if arm.pair.edits[0] == arm.pair.edits[1] {
            return Err(Error::Attribution);
        }
        Ok(Self {
            arm,
            attempts: [Outcome::Unknown; N],
            len: 0,
        })
    }

    /// Append by zero-based attempt number. Only an identical redelivery is
    /// idempotent. On error the prefix is unchanged; do not price a rejected stream.
    pub fn record(&mut self, arm: Arm, number: usize, outcome: Outcome) -> Result<(), Error> {
        if self.arm != arm {
            return Err(Error::Attribution);
        }
        if self.outcomes().get(number) == Some(&outcome) {
            return Ok(());
        }
        if number != self.len || !matches!(self.outcomes().last(), None | Some(Outcome::Overlap(_)))
        {
            return Err(Error::Sequence);
        }
        *self.attempts.get_mut(number).ok_or(Error::Full)? = outcome;
        self.len += 1;
        Ok(())
    }

    /// Persist together with the arm; replay in order after restart.
    pub fn outcomes(&self) -> &[Outcome] {
        &self.attempts[..self.len]
    }

    /// Price only observed work. A retry requires both the overlap and a
    /// subsequent attempt; no terminal refusal is counted as a clean merge.
    pub fn measured(&self, prices: Prices) -> Result<u64, Error> {
        let (last, retries) = self.outcomes().split_last().ok_or(Error::Incomplete)?;
        let dirty = match last {
            Outcome::Published(n) => *n,
            Outcome::Overlap(_) => return Err(Error::Incomplete),
            other => return Err(Error::Stopped(*other)),
        };
        let mut cost = charge(0, dirty, prices.unit)?;
        for retry in retries {
            let Outcome::Overlap(bytes) = retry else {
                unreachable!()
            };
            cost = charge(cost, *bytes, prices.byte)?
                .checked_add(prices.retry)
                .ok_or(Error::Overflow)?;
        }
        Ok(cost)
    }
}

/// Caller-chosen prices in one currency. Do not include rereads in the retry price.
#[derive(Clone, Copy, Debug)]
pub struct Prices {
    /// Per content retry.
    pub retry: u64,
    /// Per byte read again.
    pub byte: u64,
    /// Per dirty compiler unit.
    pub unit: u64,
}

/// A permitted alternative with the same observations as the unchanged layout.
pub struct Change<'a, const N: usize> {
    /// One-time migration cost excluding compiler work.
    pub setup: u64,
    /// Additional dirty units during migration, including unrelated targets.
    pub dirty: u64,
    /// Paired replay after migration.
    pub trial: &'a Landing<N>,
}

/// Conditional on repeating the observed pair at the supplied prices.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Advice {
    /// Index in the change menu; ties prefer no change, then declaration order.
    pub change: Option<usize>,
    /// Projected bill including setup.
    pub cost: u64,
    /// Earliest repeat count at which *any* candidate strictly beats staying.
    pub first_win: Option<u64>,
}

fn charge(base: u64, count: u64, price: u64) -> Result<u64, Error> {
    price
        .checked_mul(count)
        .and_then(|cost| base.checked_add(cost))
        .ok_or(Error::Overflow)
}

/// Choose the cheapest intervention for `pairs` future pairs of this kind.
/// Refuse a partial menu: a missing alternative is not an expensive one.
pub fn advise<const N: usize>(
    current: Arm,
    stay: &Landing<N>,
    changes: &[Change<'_, N>],
    prices: Prices,
    pairs: u64,
) -> Result<Advice, Error> {
    if current != stay.arm {
        return Err(Error::Attribution);
    }
    let baseline = stay.measured(prices)?;
    let mut best = Advice {
        change: None,
        cost: charge(0, pairs, baseline)?,
        first_win: None,
    };
    for (index, change) in changes.iter().enumerate() {
        let arm = change.trial.arm;
        if current.pair != arm.pair || current.layout == arm.layout {
            return Err(Error::Attribution);
        }
        let per_pair = change.trial.measured(prices)?;
        let setup = charge(change.setup, change.dirty, prices.unit)?;
        let cost = charge(setup, pairs, per_pair)?;
        if per_pair < baseline {
            let first = (setup / (baseline - per_pair))
                .checked_add(1)
                .ok_or(Error::Overflow)?;
            best.first_win = Some(best.first_win.map_or(first, |n| n.min(first)));
        }
        if cost < best.cost {
            best.cost = cost;
            best.change = Some(index);
        }
    }
    Ok(best)
}

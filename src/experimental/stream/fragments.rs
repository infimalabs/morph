use super::{Decision, Error, Reader, State};
use std::{collections::VecDeque, vec, vec::Vec};

/// Consecutive received samples that no law explained before a lost tick
/// or a refusal ended them. Never spans a lost tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    /// Tick of the first sample, counting lost ticks.
    pub start: u64,
    /// Samples received, including those no longer retained.
    pub len: u64,
    /// The oldest samples, at most `keep` of them.
    pub head: Vec<i64>,
    /// The newest samples, at most `keep`, ending at tick `start + len - 1`.
    pub tail: VecDeque<i64>,
}

impl Piece {
    fn new(start: u64, sample: i64) -> Self {
        Self {
            start,
            len: 1,
            head: vec![sample],
            tail: VecDeque::from([sample]),
        }
    }

    fn push(&mut self, sample: i64, keep: usize) {
        if self.head.len() < keep {
            self.head.push(sample);
        }
        if self.tail.len() == keep {
            self.tail.pop_front();
        }
        self.tail.push_back(sample);
        self.len += 1;
    }

    /// Retained samples as consecutive runs, each with its first tick.
    fn runs(&self) -> Vec<(u64, Vec<i64>)> {
        let gap = self.len - self.tail.len() as u64;
        let (head, tail) = (self.head.iter(), self.tail.iter().copied());
        if gap <= self.head.len() as u64 {
            let whole = head.take(gap as usize).copied().chain(tail).collect();
            vec![(self.start, whole)]
        } else {
            vec![
                (self.start, self.head.clone()),
                (self.start + gap, tail.collect()),
            ]
        }
    }
}

/// Why a retained piece is neither confirmed nor contradicted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unknown {
    /// No complete window of the law's length lies inside one retained run.
    TooShort,
    /// The oldest coefficient is not ±1: the law does not run backward in
    /// integers.
    NotInvertible,
    /// Checked arithmetic was exhausted. Not evidence either way.
    Overflow,
}

/// One comparison of retained samples with a law taught later.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Every compared sample agrees. Another phase or law may agree too.
    Agrees,
    /// The first disagreeing tick found.
    Contradicts {
        tick: u64,
    },
    Unknown(Unknown),
}

/// A retained piece judged when a later run first taught a law.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Check {
    /// Tick at which the law was taught: when this evidence arrived.
    pub at: u64,
    /// First tick of the piece.
    pub start: u64,
    /// The law with a free starting phase, on every complete window inside
    /// one retained run.
    pub law: Verdict,
    /// The newest samples run backward through the law over the true
    /// elapsed ticks, lost ticks included, against every retained sample.
    pub phase: Verdict,
}

/// A [`Reader`] that keeps the head and tail of each unresolved stretch for
/// a law learned later, without changing any forecast.
///
/// A stretch is unresolved while the reader is still learning. A lost tick
/// or a refusal ends it, and the stretch is kept as a [`Piece`]. When a run
/// teaches a law, the pieces kept so far are checked against it twice:
/// with a free phase, which needs a complete window of the law's length,
/// and against the one trajectory the newest samples bring back, which
/// decides on any retained sample but needs an integer inverse. A return
/// at another phase can pass the first and fail the second.
///
/// Retention: at most `count` pieces, each with at most `keep` samples at
/// either end; a new piece evicts the oldest. With `count` zero every short
/// stretch is dropped. Checks are replaced each time a law is taught.
/// Running back costs the elapsed ticks times the order, once per taught law.
/// Counts are read exactly. A lost tick restarts the reader: no window or
/// check glues samples across it, and projected samples are never observed.
pub struct Fragments {
    order: usize,
    keep: usize,
    count: usize,
    reader: Reader,
    taught: bool,
    tick: u64,
    recent: VecDeque<i64>,
    open: Option<Piece>,
    kept: VecDeque<Piece>,
    checks: Vec<Check>,
}

impl Fragments {
    /// Same order ceiling as [`Reader::new`], with no error budget. `keep`
    /// must be positive.
    pub fn new(order: usize, keep: usize, count: usize) -> Option<Self> {
        (keep > 0).then_some(())?;
        Some(Self {
            order,
            keep,
            count,
            reader: Reader::new(order, 0)?,
            taught: false,
            tick: 0,
            recent: VecDeque::with_capacity(order),
            open: None,
            kept: VecDeque::with_capacity(count),
            checks: Vec::new(),
        })
    }

    /// The reader's prediction for the next tick.
    pub fn forecast(&self) -> Option<i64> {
        self.reader.forecast()
    }

    /// Retained pieces, oldest first.
    pub fn kept(&self) -> impl Iterator<Item = &Piece> {
        self.kept.iter()
    }

    /// Checks made when the latest law was taught.
    pub fn checks(&self) -> &[Check] {
        &self.checks
    }

    /// Read one sample at the next tick.
    pub fn push(&mut self, sample: i64) -> Decision {
        let tick = self.tick;
        let Some(next) = tick.checked_add(1) else {
            return Decision::Refused(Error::ArithmeticLimit);
        };
        self.tick = next;
        let decision = self.reader.push(sample);
        if self.recent.len() == self.order {
            self.recent.pop_front();
        }
        self.recent.push_back(sample);
        match decision {
            Decision::Learning(_) => match &mut self.open {
                Some(piece) => piece.push(sample, self.keep),
                None => self.open = Some(Piece::new(tick, sample)),
            },
            Decision::Rejoined { .. } => {
                self.taught = false;
                self.open = Some(Piece::new(tick, sample));
            }
            Decision::Refused(_) => self.restart(),
            _ if !self.taught => {
                self.taught = true;
                self.open = None;
                self.reconsider(tick);
            }
            _ => {}
        }
        decision
    }

    /// One lost tick. The stretch it ends is kept and the reader restarts.
    pub fn miss(&mut self) {
        self.tick = self.tick.saturating_add(1);
        self.restart();
    }

    fn restart(&mut self) {
        self.reader = Reader::new(self.order, 0).unwrap();
        self.taught = false;
        self.recent.clear();
        if let Some(piece) = self.open.take() {
            if self.kept.len() == self.count {
                self.kept.pop_front();
            }
            if self.count > 0 {
                self.kept.push_back(piece);
            }
        }
    }

    fn reconsider(&mut self, at: u64) {
        let law: Option<Vec<i64>> = match &self.reader.state {
            State::Joint(Some(law)) => Some(law.clone()),
            State::Blocks(a) => a
                .split
                .law()
                .iter()
                .map(|&c| i64::try_from(c).ok())
                .collect(),
            State::Joint(None) => unreachable!("a taught reader has a law"),
        };
        self.checks.clear();
        let Some(law) = law else {
            let overflow = Verdict::Unknown(Unknown::Overflow);
            self.checks.extend(self.kept.iter().map(|p| Check {
                at,
                start: p.start,
                law: overflow,
                phase: overflow,
            }));
            return;
        };
        let d = law.len() - 1;
        let seed: Vec<i64> = self
            .recent
            .iter()
            .skip(self.recent.len() - d)
            .copied()
            .collect();
        let mut back = Back::new(&law, seed, at + 1 - d as u64);
        for piece in self.kept.iter().rev() {
            let runs = piece.runs();
            self.checks.push(Check {
                at,
                start: piece.start,
                law: free(&law, &runs),
                phase: back.compare(&runs),
            });
        }
        self.checks.reverse();
    }
}

fn residual(law: &[i64], words: &[i64]) -> Option<i128> {
    law.iter().zip(words).try_fold(0i128, |sum, (&c, &w)| {
        sum.checked_add(i128::from(c).checked_mul(i128::from(w))?)
    })
}

/// The law at any phase: every complete window inside one run.
fn free(law: &[i64], runs: &[(u64, Vec<i64>)]) -> Verdict {
    let mut checked = false;
    for (start, words) in runs {
        for (k, window) in words.windows(law.len()).enumerate() {
            checked = true;
            match residual(law, window) {
                None => return Verdict::Unknown(Unknown::Overflow),
                Some(0) => {}
                Some(_) => {
                    return Verdict::Contradicts {
                        tick: start + (k + law.len() - 1) as u64,
                    };
                }
            }
        }
    }
    if checked {
        Verdict::Agrees
    } else {
        Verdict::Unknown(Unknown::TooShort)
    }
}

/// The trajectory of the newest samples, run backward one tick at a time.
/// Shared by every piece, newest first, so each tick is computed once.
struct Back<'a> {
    law: &'a [i64],
    /// Values at ticks `first..first + d`, oldest first.
    window: VecDeque<i64>,
    first: u64,
    stuck: Option<Unknown>,
}

impl<'a> Back<'a> {
    fn new(law: &'a [i64], seed: Vec<i64>, first: u64) -> Self {
        let stuck = (!matches!(law[0], 1 | -1)).then_some(Unknown::NotInvertible);
        Self {
            law,
            window: seed.into(),
            first,
            stuck,
        }
    }

    /// Value at `tick`, which is at most the newest seed tick.
    fn at(&mut self, tick: u64) -> Result<i64, Unknown> {
        while self.first > tick {
            if let Some(why) = self.stuck {
                return Err(why);
            }
            // c0 x + sum c_i x_{+i} = 0 and c0 = ±1 is its own inverse.
            let x = residual(&self.law[1..], self.window.make_contiguous())
                .and_then(|r| r.checked_mul(-i128::from(self.law[0])))
                .and_then(|x| i64::try_from(x).ok());
            let Some(x) = x else {
                self.stuck = Some(Unknown::Overflow);
                return Err(Unknown::Overflow);
            };
            self.window.push_front(x);
            // Keep d values, or the one just computed for the zero law.
            if self.window.len() > (self.law.len() - 1).max(1) {
                self.window.pop_back();
            }
            self.first -= 1;
        }
        Ok(self.window[(tick - self.first) as usize])
    }

    /// Newest retained sample first, so a contradiction is the latest one.
    fn compare(&mut self, runs: &[(u64, Vec<i64>)]) -> Verdict {
        for (start, words) in runs.iter().rev() {
            for (k, &word) in words.iter().enumerate().rev() {
                let tick = start + k as u64;
                match self.at(tick) {
                    Err(why) => return Verdict::Unknown(why),
                    Ok(value) if value != word => return Verdict::Contradicts { tick },
                    Ok(_) => {}
                }
            }
        }
        Verdict::Agrees
    }
}

#[cfg(test)]
mod tests;

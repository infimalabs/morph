use super::parts::Assembly;
use super::{Decision, Error, InferError, Reader, State, rank};
use std::boxed::Box;
use std::vec::Vec;

mod challenge;
pub use challenge::Challenge;
mod spacing;
pub use spacing::Spacing;

#[cfg(test)]
mod tests;

/// Latest receipt at one node. Child clocks count only that child's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Ordinary joint or additive reading, including arithmetic refusal.
    Scalar(Decision),
    /// Each position has a forecast. Test one fresh round before admission.
    Proposed,
    /// Last position of a completely predicted first round.
    Admitted,
    /// The indicated position alone consumed this receipt.
    Strand { position: usize, missed: bool },
    /// A positional miss. The next prediction uses the newest seed of the old law.
    Reset,
    /// The trial round failed, or every position missed in succession.
    Rejoined,
}

#[derive(Default)]
struct Gaps {
    previous: Option<u64>,
    reader: Option<Reader>,
}

impl Gaps {
    fn mark(&mut self, at: u64, order: usize) -> Result<(), Error> {
        if let Some(last) = self.previous.replace(at) {
            let gap = i64::try_from(at - last).map_err(|_| Error::ArithmeticLimit)?;
            self.reader
                .get_or_insert_with(|| Reader::new(order, 0).unwrap())
                .push(gap);
        }
        Ok(())
    }
}

struct Round {
    due: usize,
    untested: usize,
    misses: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum Strands {
    Shared,
    Local,
    Waiting(usize),
    KeepLevel,
}

/// Read a scalar feed recursively, without supplying a width or a law.
///
/// A law in `T^k` acts separately on positions modulo `k`. Take the greatest
/// such `k`, then infer each position's shortest law: a level may be absent
/// from some positions. If joint inference fails, also try widths up to the
/// order ceiling, requiring identical nonconstant-order laws on every strand.
/// Width is a property of this description, not a count of physical sources.
/// Children are in arrival order starting at the beginning of the fit window.
///
/// A positional miss is observable immediately. Keep the other strands and
/// slide the affected strand's old law over its newest `d` words. After `d`
/// consecutive restored words its next prediction is restored too. This is
/// a provisional seat, not proof that the physical fault ended. Within a
/// strand, `breaks` and `returns` read gaps between starts and ends of runs
/// of missed forecasts. Exact matches, not the error budget, end a run.
///
/// If a strand's own positional split fails, its joint law keeps predicting.
/// After `d` consecutive hits the seed and those hits give a fresh `2d`-word
/// fit. Propose the same subdivision again, requiring one more unseen round
/// for admission. This tests the description, not independence: the joint
/// law already predicts each position from its own past. A permanent change
/// incompatible with the retained law can keep missing indefinitely unless
/// [`Chain::with_challenges`] lets a fresh joint fit compete for that position.
///
/// For an additive split, children read projected numerators in [`Reader::parts`]
/// order, **only** on confirmed sums. Their units are one parent unit divided
/// by that part's scale. These are conditional model readings, not independent
/// measurements. A missing projection interrupts the child feed. Error radii
/// remain on the parent parts; the derived integer sequences are read exactly.
///
/// Only the root tries widths beyond its joint fit. Each subsequent descent
/// divides the order among children, so paths have at most `order + 1` nodes
/// and default space is `O(order³)` including projectors and gap readers.
pub struct Chain {
    reader: Reader,
    children: Vec<Self>,
    round: Option<Round>,
    event: Event,
    // Only positional children need to keep a rolling seed for local repair.
    seat: Option<Vec<i64>>,
    retry_width: usize,
    missing: bool,
    breaks: Gaps,
    returns: Gaps,
    wide: bool,
    spacing: Option<Box<Spacing>>,
    policy: Strands,
    challenges: bool,
    trial: Option<Box<challenge::Trial>>,
}

impl Chain {
    /// Same order and measurement budget as [`Reader::new`].
    pub fn new(order: usize, error: u64) -> Option<Self> {
        Some(Self::node(Reader::new(order, error)?, true))
    }

    /// Let a sparse joint law suggest the width, not the order per position.
    /// Wait for `2 * order` rounds and refit each position independently
    /// before testing the next round. Only the first split gets this extra
    /// history (at most `2 * order²` words); deeper splits divide as usual.
    ///
    /// A constant phase in this split keeps its level through one miss.
    /// A second consecutive miss in that phase seats the newest reading.
    /// This avoids an echo from isolated damage but delays a real step.
    pub fn with_local_order(order: usize, error: u64) -> Option<Self> {
        let mut chain = Self::new(order, error)?;
        chain.policy = Strands::Local;
        Some(chain)
    }

    /// Joint law retained by a positional child, including while routed
    /// into subpositions. A root can route without any joint law.
    pub fn strand_law(&self) -> Option<&[i64]> {
        self.seat.as_ref()?;
        match &self.reader.state {
            State::Joint(law) => law.as_deref(),
            State::Blocks(_) => None,
        }
    }

    fn node(reader: Reader, wide: bool) -> Self {
        Self {
            reader,
            children: Vec::new(),
            round: None,
            event: Event::Scalar(Decision::Learning(InferError::TooShort)),
            seat: None,
            retry_width: 0,
            missing: false,
            breaks: Gaps::default(),
            returns: Gaps::default(),
            wide,
            spacing: None,
            policy: Strands::Shared,
            challenges: false,
            trial: None,
        }
    }

    /// Next unseen word of the due strand or the joint reader.
    pub fn forecast(&self) -> Option<i64> {
        match self.due() {
            Some(i) => self.children[i].forecast(),
            None => self.reader.forecast(),
        }
    }

    /// Position due next, or `None` for a scalar or additive node.
    pub fn due(&self) -> Option<usize> {
        self.round.as_ref().map(|r| r.due)
    }

    /// Positional strands if a position is due, otherwise additive parts.
    pub fn children(&self) -> &[Self] {
        &self.children
    }

    /// Scalar model, including its split and next contributions, if not routed.
    pub fn scalar(&self) -> Option<&Reader> {
        self.round.is_none().then_some(&self.reader)
    }

    /// Last local event, unchanged when a different strand consumes a word.
    pub fn event(&self) -> Event {
        self.event
    }

    /// Reader of intervals between first misses, in this node's own ticks.
    pub fn breaks(&self) -> Option<&Reader> {
        self.breaks.reader.as_ref()
    }

    /// Reader of intervals between first matches following a miss.
    pub fn returns(&self) -> Option<&Reader> {
        self.returns.reader.as_ref()
    }

    /// Score before advancing. Inspect the due position before this call to
    /// identify the recipient even when the round is discarded.
    pub fn push(&mut self, sample: i64) -> Event {
        let index = self.reader.index;
        self.event = match index
            .checked_add(1)
            .ok_or(Error::ArithmeticLimit)
            .and_then(|next| {
                let forecast = self.forecast();
                let missed = forecast.is_some_and(|v| v != sample);
                let keep = missed
                    && !self.missing
                    && self.policy == Strands::KeepLevel
                    && self.strand_law() == Some(&[-1, 1]);
                if let Some(search) = &mut self.spacing {
                    search.record(sample);
                }
                if forecast.is_some() && missed != self.missing {
                    let clock = if missed {
                        &mut self.breaks
                    } else {
                        &mut self.returns
                    };
                    clock.mark(index, self.reader.order)?;
                    self.missing = missed;
                }
                if let Some(seed) = &mut self.seat {
                    if !keep && !seed.is_empty() {
                        seed.rotate_left(1);
                        *seed.last_mut().unwrap() = sample;
                    }
                    if missed && self.round.is_none() {
                        self.reader.index = next;
                        return self.reset();
                    }
                }
                if self.round.is_some() {
                    self.reader.index = next;
                    return self.route(sample, missed);
                }
                if matches!(self.reader.state, State::Joint(None)) {
                    self.reader.index = next;
                    return self.learn(sample);
                }
                self.observe_parts(forecast == Some(sample))?;
                let decision = self.reader.push(sample);
                if self.retry_width != 0 && decision == Decision::Joint {
                    let degree = self.seat.as_ref().unwrap().len();
                    // Each miss restores exactly the seed. Once a full
                    // order matches, each position has twice its order in
                    // this window and predicts the same next word.
                    if self.reader.window.len() == 2 * degree {
                        let k = core::mem::take(&mut self.retry_width);
                        self.strands(k, degree / k, false)?;
                        return Ok(Event::Proposed);
                    }
                }
                if self.reader.split().is_none() {
                    self.children.clear();
                }
                Ok(Event::Scalar(decision))
            })
            .and_then(|event| {
                if let Some(search) = &mut self.spacing {
                    let width = self.round.as_ref().map(|_| self.children.len());
                    if let Some(children) =
                        search.search(event, self.reader.index, width, self.reader.error)?
                    {
                        self.clear();
                        self.start(children);
                        return Ok(Event::Proposed);
                    }
                }
                Ok(event)
            }) {
            Ok(event) => event,
            Err(e) => {
                self.clear();
                Event::Scalar(Decision::Refused(e))
            }
        };
        self.event
    }

    fn clear(&mut self) {
        if matches!(self.policy, Strands::Waiting(_)) {
            self.policy = Strands::Local;
        }
        self.round = None;
        self.seat = None;
        self.trial = None;
        self.retry_width = 0;
        self.children.clear();
        self.reader.window.clear();
        self.reader.state = State::Joint(None);
        self.reader.forecast = None;
    }

    fn route(&mut self, sample: i64, missed: bool) -> Result<Event, Error> {
        let k = self.children.len();
        let r = self.round.as_mut().unwrap();
        let position = r.due;
        let child = &mut self.children[position];
        if let Event::Scalar(Decision::Refused(e)) = child.push(sample) {
            return Err(e);
        }
        r.due = (position + 1) % k;
        r.misses = if missed { r.misses + 1 } else { 0 };
        if r.misses == k || (missed && r.untested != 0) {
            // A failed subdivision does not invalidate this position's
            // own law. Re-seat it from the words received while routing.
            if self.seat.is_some() {
                self.retry_width = k;
                self.round = None;
                self.children.clear();
                return self.reset();
            }
            self.clear();
            return Ok(Event::Rejoined);
        }
        if r.untested != 0 {
            r.untested -= 1;
            if r.untested == 0 {
                return Ok(Event::Admitted);
            }
        } else if self.challenges {
            child.compete(sample, missed);
        }
        Ok(Event::Strand { position, missed })
    }

    fn learn(&mut self, sample: i64) -> Result<Event, Error> {
        let d = self.reader.order;
        let capacity = 2 * d * if self.wide { d } else { 1 };
        let window = &mut self.reader.window;
        if window.len() == capacity {
            window.remove(0);
        }
        window.push(sample);
        let n = window.len();
        if let Strands::Waiting(width) = self.policy {
            return self.local(width);
        }
        if n < 2 * d {
            return Ok(Event::Scalar(Decision::Learning(InferError::TooShort)));
        }
        match rank::infer(&window[n - 2 * d..], d) {
            Ok(fit) => {
                window.drain(..n - 2 * d);
                self.fit(fit.law)
            }
            Err(reason) => {
                if self.wide && self.reader.index.is_multiple_of((2 * d) as u64) {
                    for k in 2..=n / (2 * d) {
                        if self.strands(k, d, true)? {
                            return Ok(Event::Proposed);
                        }
                    }
                }
                Ok(Event::Scalar(Decision::Learning(reason)))
            }
        }
    }

    fn local(&mut self, width: usize) -> Result<Event, Error> {
        let order = self.reader.order;
        let n = 2 * width * order;
        let window = &self.reader.window;
        if window.len() < n {
            self.policy = Strands::Waiting(width);
            return Ok(Event::Scalar(Decision::Learning(InferError::TooShort)));
        }
        self.policy = Strands::Local;
        let mut reason = None;
        let children = Self::positions(width, order, self.reader.error, false, |i, lane| {
            lane.extend(window[window.len() - n + i..].iter().step_by(width));
            match rank::infer(lane, order) {
                Ok(fit) => Ok(Some(fit.law)),
                Err(e) => {
                    reason = Some(e);
                    Ok(None)
                }
            }
        })?;
        if let Some(children) = children {
            self.start(children);
            Ok(Event::Proposed)
        } else {
            Ok(Event::Scalar(Decision::Learning(reason.unwrap())))
        }
    }

    fn fit(&mut self, law: Vec<i64>) -> Result<Event, Error> {
        let degree = law.len() - 1;
        for k in (2..=degree).rev() {
            if degree.is_multiple_of(k)
                && law.iter().enumerate().all(|(i, &a)| a == 0 || i % k == 0)
            {
                if self.policy == Strands::Local {
                    return self.local(k);
                }
                self.strands(k, degree / k, false)?;
                if self.seat.is_some() {
                    self.reader.state = State::Joint(Some(law));
                }
                return Ok(Event::Proposed);
            }
        }
        let event = self.reader.install(law)?;
        if let Some(split) = self.reader.split() {
            self.children = split
                .blocks()
                .iter()
                .map(|block| Self::node(Reader::new(block.power().len() - 1, 0).unwrap(), false))
                .collect();
        }
        Ok(Event::Scalar(event))
    }

    fn strands(&mut self, width: usize, order: usize, require_same: bool) -> Result<bool, Error> {
        let n = 2 * width * order;
        let words = &self.reader.window[self.reader.window.len() - n..];
        let children =
            Self::positions(width, order, self.reader.error, require_same, |i, lane| {
                lane.extend(words[i..].iter().step_by(width));
                Ok(rank::infer(lane, order).ok().map(|fit| fit.law))
            })?;
        if let Some(children) = children {
            self.start(children);
            return Ok(true);
        }
        if require_same {
            Ok(false)
        } else {
            Err(Error::ArithmeticLimit)
        }
    }

    fn positions(
        width: usize,
        order: usize,
        error: u64,
        require_same: bool,
        mut fit: impl FnMut(usize, &mut Vec<i64>) -> Result<Option<Vec<i64>>, Error>,
    ) -> Result<Option<Vec<Self>>, Error> {
        let mut children = Vec::with_capacity(width);
        let mut common = None;
        for i in 0..width {
            let mut reader = Reader::new(order, error).unwrap();
            let Some(law) = fit(i, &mut reader.window)? else {
                return Ok(None);
            };
            if require_same {
                if law.len() == 1 || common.as_ref().is_some_and(|other| *other != law) {
                    return Ok(None);
                }
                common.get_or_insert_with(|| law.clone());
            }
            reader.index = (2 * order) as u64;
            children.push(Self::position(reader, law)?);
        }
        Ok(Some(children))
    }

    fn position(reader: Reader, law: Vec<i64>) -> Result<Self, Error> {
        let start = reader.window.len() + 1 - law.len();
        let mut child = Self::node(reader, false);
        child.seat = Some(child.reader.window[start..].to_vec());
        child.event = child.fit(law)?;
        Ok(child)
    }

    fn start(&mut self, children: Vec<Self>) {
        let width = children.len();
        self.children = children;
        if self.policy == Strands::Local || self.policy == Strands::KeepLevel {
            for child in &mut self.children {
                child.keep_levels();
            }
        }
        self.reader.window.clear();
        self.round = Some(Round {
            due: 0,
            untested: width,
            misses: 0,
        });
    }

    fn keep_levels(&mut self) {
        self.policy = Strands::KeepLevel;
        if self.round.is_some() {
            for child in &mut self.children {
                child.keep_levels();
            }
        }
    }

    fn reset(&mut self) -> Result<Event, Error> {
        let seed = self.seat.as_ref().unwrap();
        let r = &mut self.reader;
        match core::mem::replace(&mut r.state, State::Joint(None)) {
            State::Joint(Some(law)) => {
                r.window.clone_from(seed);
                r.forecast = Some(rank::next_word(&law, seed).ok_or(Error::ArithmeticLimit)?);
                r.state = State::Joint(Some(law));
            }
            State::Blocks(a) => {
                let fresh = Assembly::new(a.split, seed, r.error)?;
                r.forecast = fresh.forecast();
                r.state = State::Blocks(fresh);
            }
            State::Joint(None) => unreachable!(),
        }
        self.restart_parts();
        Ok(Event::Reset)
    }

    fn restart_parts(&mut self) {
        for node in &mut self.children {
            node.clear();
            node.reader.index = 0;
            node.missing = false;
            node.breaks = Gaps::default();
            node.returns = Gaps::default();
            node.event = Event::Scalar(Decision::Learning(InferError::TooShort));
        }
    }

    fn observe_parts(&mut self, matched: bool) -> Result<(), Error> {
        if !matched {
            self.restart_parts();
        } else {
            for (node, part) in self.children.iter_mut().zip(self.reader.parts()) {
                let value = i64::try_from(part.value).map_err(|_| Error::ArithmeticLimit)?;
                node.push(value);
            }
        }
        Ok(())
    }
}

use super::{Adaptive, Forecast};
use crate::turn;
use std::collections::VecDeque;

/// Position of an absolute error among this port's recent errors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Band {
    /// No earlier scored receipts.
    Unranked,
    /// An exact hit, or the entire rank interval below the lower cut.
    Common,
    /// Between the cuts or a tie spanning a cut.
    Middle,
    /// Even the strict lower rank exceeds the upper cut.
    Extreme,
}

/// One settled forecast. The closed rank interval is
/// `[smaller, smaller + equal] / history`, undefined for empty history.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Surprise {
    pub issued: Forecast,
    /// Observed minus issued, in the original units.
    pub difference: i128,
    pub smaller: usize,
    pub equal: usize,
    pub history: usize,
}

impl Surprise {
    /// Cut at the ring positions for 1 − ρ⁻² and ρ⁻¹, where ρ is plastic.
    /// Extreme is a relative size, not a probability or evidence of a cause.
    pub fn band(self) -> Band {
        let n = self.history as u64;
        let (upper, complement) = turn::plastic(1);
        if n == 0 {
            Band::Unranked
        } else if self.difference == 0
            || (self.smaller + self.equal) as u64 <= turn::rank(complement.wrapping_neg(), n)
        {
            Band::Common
        } else if self.smaller as u64 > turn::rank(upper, n) {
            Band::Extreme
        } else {
            Band::Middle
        }
    }
}

/// Keep one per port. Push the same tick to each and compare the returned
/// signs and bands, not raw sizes in unrelated units. No repeat is needed.
/// Both the reader and the earlier absolute errors survive a surprise.
///
/// ```
/// use morph::experimental::stream::{Adaptive, Band, Ranked};
/// let mut port = Ranked::new(Adaptive::new(2, 0, 4, 16).unwrap(), 16).unwrap();
/// assert_eq!(port.push(5), None);
/// for _ in 0..16 { port.push(5); }
/// let beat = port.push(-8).unwrap();
/// assert_eq!((beat.difference, beat.smaller, beat.band()), (-13, 16, Band::Extreme));
/// ```
pub struct Ranked {
    reader: Adaptive,
    window: usize,
    errors: VecDeque<u64>,
}

impl Ranked {
    /// Start ranking now, even if the reader already has history. Reserve
    /// the last `window` scored errors; reject zero or an impossible size.
    pub fn new(reader: Adaptive, window: usize) -> Option<Self> {
        if window == 0 {
            return None;
        }
        let mut errors = VecDeque::new();
        errors.try_reserve_exact(window).ok()?;
        Some(Self {
            reader,
            window,
            errors,
        })
    }

    /// Inspect the next choice and the evidence behind its competitors.
    pub fn reader(&self) -> &Adaptive {
        &self.reader
    }

    /// On a consecutive stream only the first receipt lacks a forecast.
    /// A silent forecast contributes neither a zero nor a rank. One pass
    /// over the previous window, no sorting or allocation for ranking.
    pub fn push(&mut self, word: i64) -> Option<Surprise> {
        let issued = self.reader.forecast();
        let (_, error) = self.reader.push(word);
        let (issued, magnitude) = issued.zip(error)?;
        let mut beat = Surprise {
            issued,
            difference: super::beat::difference(word, issued.value),
            history: self.errors.len(),
            smaller: 0,
            equal: 0,
        };
        for &previous in &self.errors {
            beat.smaller += usize::from(previous < magnitude);
            beat.equal += usize::from(previous == magnitude);
        }
        if self.errors.len() == self.window {
            self.errors.pop_front();
        }
        self.errors.push_back(magnitude);
        Some(beat)
    }
}

use super::{Decision, Reader};
use std::{collections::VecDeque, vec::Vec};

mod spans;
pub use spans::{Span, Spans};

#[cfg(test)]
mod tests;

/// One way to continue the same stream of counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// Copy the reading this many ticks back. Delay one is persistence.
    Repeat(usize),
    /// Continue the line through the readings two delays and one delay back.
    Line(usize),
    /// Use the exact reader, including its independently tracked parts.
    Recurrence,
}

// Save the actual exact prediction, never a refit to the current window.
// Delay forecasts can instead be reconstructed as they leave the score.
type History = VecDeque<(i64, Option<i64>)>;

impl Method {
    fn predict(self, past: &History, at: usize, exact: Option<i64>) -> Option<i64> {
        let back = |n| Some(i128::from(past[at.checked_sub(n)?].0));
        match self {
            Self::Repeat(k) => Some(past[at.checked_sub(k)?].0),
            Self::Line(k) => i64::try_from(2 * back(k)? - back(2 * k)?).ok(),
            Self::Recurrence => exact,
        }
    }
}

/// An individual method's next word and evidence from earlier receipts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offer {
    pub method: Method,
    /// Scored value, including persistence if the method could not issue.
    pub value: i64,
    /// The method is silent now and cannot be chosen for this tick.
    pub fallback: bool,
    /// Sum of absolute errors over the common recent history.
    pub loss: u128,
    /// Number of fallbacks charged in that same sum.
    pub silent: usize,
}

impl Offer {
    // Same issued word for every scoring span. Reconstruct only the
    // expiring offer, while the preceding two delays are still in history.
    fn settle(
        &self,
        history: &History,
        horizon: usize,
        word: i64,
        (mut loss, mut silent): (u128, usize),
    ) -> (u128, usize) {
        if history.len() > horizon {
            let i = history.len() - horizon;
            let (old, issued) = history[i];
            let prediction = self.method.predict(history, i, issued);
            let value = prediction.unwrap_or(history[i - 1].0);
            loss -= u128::from(old.abs_diff(value));
            silent -= usize::from(prediction.is_none());
        }
        // At most usize::MAX errors of at most u64::MAX each.
        (
            loss + u128::from(word.abs_diff(self.value)),
            silent + usize::from(self.fallback),
        )
    }
}

/// A choice made before the next receipt, not a diagnosis of its source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Forecast {
    pub method: Method,
    pub value: i64,
    /// Number of issuing methods with the minimum loss, including the winner.
    pub tied: usize,
}

/// Compare exact recurrences, repeats and lines as the feed changes.
///
/// Every method pays absolute error from the second receipt on. Where a
/// prediction is missing (including a line outside `i64`), charge the error
/// of repeating the previous word. Only methods issuing now can win. Prefer
/// lower loss, then fewer silences, then the first in [`Self::offers`]. No
/// state is discarded on a switch. This is a comparison on recent history,
/// not a guarantee against the best method in hindsight.
///
/// ```
/// use morph::experimental::stream::Adaptive;
/// let mut r = Adaptive::new(2, 0, 4, 8).unwrap();
/// for word in 0..16 { r.push(word); }
/// assert_eq!(r.forecast().unwrap().value, 16);
/// assert_eq!(r.push(13).1, Some(3));
/// ```
pub struct Adaptive {
    reader: Reader,
    horizon: usize,
    history: History,
    offers: Vec<Offer>,
    forecast: Option<Forecast>,
}

impl Adaptive {
    /// `order` and `error` belong to [`Reader::new`]. Test delays from one
    /// through `max_delay` and score the last `horizon` settled predictions.
    /// Both must be positive. Storage beyond the reader is linear in their
    /// sum. Return `None` if the limits are invalid or cannot be reserved.
    pub fn new(order: usize, error: u64, max_delay: usize, horizon: usize) -> Option<Self> {
        if max_delay == 0 || horizon == 0 {
            return None;
        }
        let reader = Reader::new(order, error)?;
        let span = max_delay.checked_mul(2)?;
        let mut history = History::new();
        history.try_reserve_exact(horizon.checked_add(span)?).ok()?;
        let mut offers = Vec::new();
        offers.try_reserve_exact(span + 1).ok()?;
        let delays = 1..=max_delay;
        for method in delays
            .clone()
            .map(Method::Repeat)
            .chain(delays.map(Method::Line))
            .chain([Method::Recurrence])
        {
            offers.push(Offer {
                method,
                value: 0,
                fallback: true,
                loss: 0,
                silent: 0,
            });
        }
        Some(Self {
            reader,
            horizon,
            history,
            offers,
            forecast: None,
        })
    }

    /// Short to long repeats, short to long lines, then the recurrence.
    /// Empty until the first word supplies a persistence comparison.
    pub fn offers(&self) -> &[Offer] {
        if self.forecast.is_some() {
            &self.offers
        } else {
            &[]
        }
    }

    /// Prediction for the next word. Only the first word is unscored.
    pub fn forecast(&self) -> Option<Forecast> {
        self.forecast
    }

    /// Score all previously issued offers, advance every method and choose
    /// again. Return the exact reader's decision and the absolute error of
    /// the **previous** choice, if there was one.
    pub fn push(&mut self, word: i64) -> (Decision, Option<u64>) {
        let error = self.forecast.map(|f| word.abs_diff(f.value));
        let n = self.history.len();
        let exact = self.reader.forecast();
        if n != 0 {
            for offer in &mut self.offers {
                (offer.loss, offer.silent) = offer.settle(
                    &self.history,
                    self.horizon,
                    word,
                    (offer.loss, offer.silent),
                );
            }
        }
        if n == self.horizon + self.offers.len() - 1 {
            self.history.pop_front();
        }
        self.history.push_back((word, exact));
        let decision = self.reader.push(word);
        self.choose(word);
        (decision, error)
    }

    fn choose(&mut self, last: i64) {
        let exact = self.reader.forecast();
        let at = self.history.len();
        for offer in &mut self.offers {
            let value = offer.method.predict(&self.history, at, exact);
            offer.fallback = value.is_none();
            offer.value = value.unwrap_or(last);
        }
        self.forecast = self.winner(self.offers.iter().map(|o| (o.loss, o.silent)));
    }

    fn winner(&self, scores: impl Iterator<Item = (u128, usize)>) -> Option<Forecast> {
        let standings = self
            .offers
            .iter()
            .zip(scores)
            .map(|(o, score)| (!o.fallback).then_some(score));
        lead(standings).map(|(i, tied)| Forecast {
            method: self.offers[i].method,
            value: self.offers[i].value,
            tied,
        })
    }
}

/// The competition [`Adaptive`] runs, for callers scoring other losses:
/// given each competitor's loss and silences over the same recent history,
/// or `None` if it cannot issue now, the index of the issuing one with the
/// least loss, then the fewest silences, then the first; and how many
/// issuing competitors share that loss.
pub fn lead(standings: impl IntoIterator<Item = Option<(u128, usize)>>) -> Option<(usize, usize)> {
    let mut best: Option<(u128, usize, usize)> = None;
    let mut tied = 0;
    for (i, standing) in standings.into_iter().enumerate() {
        let Some((loss, silent)) = standing else {
            continue;
        };
        match best {
            Some((least, _, _)) if loss > least => {}
            Some((least, fewest, _)) if loss == least => {
                tied += 1;
                if silent < fewest {
                    best = Some((loss, silent, i));
                }
            }
            _ => {
                tied = 1;
                best = Some((loss, silent, i));
            }
        }
    }
    best.map(|(_, _, i)| (i, tied))
}

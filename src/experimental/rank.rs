//! Test named recurrences against a stream of signed counts at fixed cadence.
//!
//! The caller fixes candidate laws. Each law is an integer coefficient list
//! `c₀, …, c_d`, oldest word first, with leading coefficient ±1. A window
//! `w₀ … w_d` then has residual `Σ cᵢwᵢ`, and each law forces its next word.
//! The reader keeps at most a fixed number of the newest readings. Each
//! [`Reader::push`] returns one [`Verdict`] about the word not yet read, so a
//! word never helps form the forecast it tests. `law` indexes the caller's list.
//!
//! With a nonzero error budget, each residual is a **local rejection test**.
//! Passing every test need not give one latent trajectory within all the error
//! bands. A forecast continues the *measured* words, not a denoised state.
//!
//! For exact readings `a*x` of one unknown setting modulo a known positive
//! integer, [`Residues`] keeps all possible settings instead of fitting a law.
//!
//! ```
//! use morph::experimental::rank::{Abstain::TooFew, AfterMiss, Reader, Verdict};
//!
//! // Constant law: y[t+1] − y[t] = 0. Error: at most one count per reading.
//! let constant = || vec![vec![-1, 1]];
//! let mut sliding = Reader::new(constant(), 3, 1, AfterMiss::Slide).unwrap();
//! assert_eq!(sliding.push(0), Verdict::Abstain(TooFew));
//! assert_eq!(sliding.push(2), Verdict::Forecast { law: 0, value: 2 });
//! assert_eq!(sliding.push(4), Verdict::Forecast { law: 0, value: 4 });
//! // Each increment is within two, yet no constant is within one of both 0 and 4.
//!
//! let mut restarting = Reader::new(constant(), 3, 1, AfterMiss::Restart).unwrap();
//! restarting.push(0);
//! assert_eq!(restarting.push(2), Verdict::Forecast { law: 0, value: 2 });
//! // A true constant of 1 allows all three counts (0, 2, 1). Even so, 1 is
//! // not the point forecast 2: restart retains only the new count.
//! assert_eq!(restarting.push(1), Verdict::Abstain(TooFew));
//! ```

use std::collections::VecDeque;
use std::vec::Vec;

mod certificate;
pub use certificate::{Certificate, Refusal, certify};
mod clock;
pub use clock::Clock;
mod cusp;
pub use cusp::{CuspError, CuspNext, CuspPivot, cusp_next, cusp_pivots};
mod infer;
pub use infer::{InferError, Inference, infer};
mod level;
pub use level::{
    Agreement, Elapsed, LevelClock, LevelError, LevelRead, LevelRepair, LostTimestamp, Restoration,
    SplitRepair, correct_counts, correct_delayed, correct_split_counts, restore_delayed,
    restore_history, retransmission_gains, split_distance,
};
mod residues;
pub use residues::Residues;
mod stencil;
use stencil::Stencil;

/// Why the reader declines to forecast the next word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Abstain {
    /// Some candidate has no complete residual window yet.
    TooFew,
    /// Several candidates pass; no single exact step down is justified.
    Several,
    /// No candidate fits and no higher order was certified.
    Neither,
}

/// What the newest readings say about the next word. `law` indexes the caller's list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Exactly one candidate fits; `value` is the word it forces next.
    Forecast {
        law: usize,
        value: i64,
    },
    /// At zero read error, this shorter candidate fits exactly and divides all
    /// other survivors. Its own residual vanishes on the window. This licenses
    /// the forecast `value`, not a claim that a hidden mode is absent.
    StepDown {
        law: usize,
        value: i64,
    },
    /// No candidate fits. For one fixed linear meter on a homogeneous
    /// autonomous linear system, [`certify`] rules out every order
    /// below `at_least`. It names neither a law nor a next word.
    /// Certifying `k` requires at least `2*k - 1` consecutive readings.
    StepUp {
        at_least: usize,
    },
    Abstain(Abstain),
    /// Arithmetic needed for the decision exceeded its word range, including
    /// factor division or a Hankel determinant. No order or forecast follows.
    Overflow,
}

/// What the reader keeps after a forecast misses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfterMiss {
    /// Keep the older readings and retest every candidate on them.
    Slide,
    /// Restart on any difference from the point forecast, even with a nonzero
    /// reading-error budget. Keep only the new observation.
    Restart,
}

/// A rolling window of readings judged against fixed candidate laws.
/// Each push checks only the newest complete residual per law, using its
/// nonzero terms in order. If no law fits, the separate rank certificate
/// can cost more than checking the candidates.
#[derive(Clone, Debug)]
pub struct Reader {
    laws: Vec<Stencil>,
    tick: usize,
    /// Proper factor relations at zero error; `None` means division overflowed.
    divides: Vec<Vec<Option<bool>>>,
    window: VecDeque<i64>,
    capacity: usize,
    widest: usize,
    certify_order: bool,
    error: u64,
    after_miss: AfterMiss,
    fitting: Vec<usize>,
    pending: Option<i64>,
}

impl Reader {
    /// Judge `laws` on the newest `capacity` readings, each off by at most
    /// `error`. A law fits when every complete window's residual is at most
    /// `error` times the law's coefficient one-norm. Returns `None` when there
    /// is no law, when a law is constant or its leading coefficient is not ±1,
    /// or when `capacity` cannot hold one complete window of every law.
    ///
    /// ```
    /// use morph::experimental::rank::{Abstain, AfterMiss, Reader, Verdict};
    /// // The turn x² − x + 1, the cubic x³ − x − 1 and their product.
    /// let laws = vec![vec![1, -1, 1], vec![-1, -1, 0, 1], vec![-1, 0, 0, 0, -1, 1]];
    /// let mut reader = Reader::new(laws, 6, 0, AfterMiss::Restart).unwrap();
    /// let cubic = [1, -2, 3, -1, 1, 2];
    /// for &word in &cubic[..5] {
    ///     assert_eq!(reader.push(word), Verdict::Abstain(Abstain::TooFew));
    /// }
    /// // The product fits too, but its turn factor has stayed silent.
    /// assert_eq!(reader.push(cubic[5]), Verdict::StepDown { law: 1, value: 0 });
    /// ```
    pub fn new(
        laws: Vec<Vec<i64>>,
        capacity: usize,
        error: u64,
        after_miss: AfterMiss,
    ) -> Option<Self> {
        let valid =
            |law: &Vec<i64>| law.len() >= 2 && law.last().is_some_and(|c| c.unsigned_abs() == 1);
        let widest = laws.iter().map(Vec::len).max()?;
        if !laws.iter().all(valid) || capacity < widest {
            return None;
        }
        let divides = if error == 0 {
            laws.iter()
                .map(|a| laws.iter().map(|b| divides(a, b)).collect())
                .collect()
        } else {
            Vec::new()
        };
        Some(Self {
            divides,
            window: VecDeque::with_capacity(capacity),
            capacity,
            widest,
            error,
            after_miss,
            fitting: Vec::with_capacity(laws.len()),
            pending: None,
            laws: laws.iter().map(|law| Stencil::new(law, error)).collect(),
            certify_order: true,
            tick: 0,
        })
    }

    /// Compare the named laws only. When none fits, return
    /// [`Abstain::Neither`] without constructing a dense Hankel matrix.
    /// This does not change the window or which candidates fit.
    #[must_use]
    pub fn without_step_up(mut self) -> Self {
        self.certify_order = false;
        self
    }

    /// Discard observations and the pending forecast, retaining the bank.
    pub fn restart(&mut self) {
        self.window.clear();
        self.pending = None;
        for law in &mut self.laws {
            law.clear();
        }
    }

    /// Read one word and judge the next. A missed forecast is never repaired
    /// from its own prediction; under [`AfterMiss::Restart`] the refuting word
    /// starts a fresh window.
    pub fn push(&mut self, word: i64) -> Verdict {
        if self.after_miss == AfterMiss::Restart && self.pending.is_some_and(|f| f != word) {
            self.restart();
        }
        if self.window.len() == self.capacity {
            self.window.pop_front();
        }
        self.window.push_back(word);
        self.tick = self.tick.wrapping_add(1);
        // Even when a wider law is still warming up or an earlier law
        // overflows, every complete residual enters its own history.
        for law in &mut self.laws {
            law.observe(&self.window, self.tick, self.capacity);
        }
        let verdict = self.judge();
        self.pending = match verdict {
            Verdict::Forecast { value, .. } | Verdict::StepDown { value, .. } => Some(value),
            _ => None,
        };
        verdict
    }

    fn judge(&mut self) -> Verdict {
        if self.window.len() < self.widest {
            return Verdict::Abstain(Abstain::TooFew);
        }
        let (laws, fitting) = (&self.laws, &mut self.fitting);
        fitting.clear();
        for (i, law) in laws.iter().enumerate() {
            match law.fits() {
                Some(true) => fitting.push(i),
                Some(false) => {}
                None => return Verdict::Overflow,
            }
        }
        let forced = |law: usize, make: fn(usize, i64) -> Verdict| {
            laws[law]
                .forecast(&self.window)
                .map_or(Verdict::Overflow, |value| make(law, value))
        };
        match fitting[..] {
            [] if !self.certify_order || self.window.len().div_ceil(2) < self.widest => {
                Verdict::Abstain(Abstain::Neither)
            }
            [] => step_up(self.window.make_contiguous(), self.widest, self.error),
            [law] => forced(law, |law, value| Verdict::Forecast { law, value }),
            _ if self.error != 0 => Verdict::Abstain(Abstain::Several),
            _ => {
                // Only a strictly shortest survivor can divide every other one.
                let law = *fitting.iter().min_by_key(|&&i| laws[i].width).unwrap();
                let mut limited = false;
                for &other in fitting.iter().filter(|&&i| i != law) {
                    match self.divides[law][other] {
                        Some(false) => return Verdict::Abstain(Abstain::Several),
                        Some(true) => {}
                        None => limited = true,
                    }
                }
                if limited {
                    Verdict::Overflow
                } else {
                    forced(law, |law, value| Verdict::StepDown { law, value })
                }
            }
        }
    }
}

#[cfg(test)]
/// Whether every complete window's residual is within the error budget.
fn fits(law: &[i64], window: &[i64], error: u64) -> Option<bool> {
    let norm = law.iter().try_fold(0u128, |sum, c| {
        sum.checked_add(u128::from(c.unsigned_abs()))
    })?;
    let bound = norm.checked_mul(u128::from(error))?;
    for w in window.windows(law.len()) {
        if residual(law, w)?.unsigned_abs() > bound {
            return Some(false);
        }
    }
    Some(true)
}

fn residual<T: Copy + Into<i128>>(law: &[T], words: &[T]) -> Option<i128> {
    law.iter().zip(words).try_fold(0i128, |sum, (&c, &w)| {
        sum.checked_add(c.into().checked_mul(w.into())?)
    })
}

/// Continue a declared law from the newest words, without testing its fit.
///
/// Coefficients are oldest first, with a leading coefficient of `1` or `-1`.
/// Only the newest `law.len() - 1` words are used. The constant law `[1]`
/// forces zero even without history. Returns `None` for an empty law, another
/// leading coefficient, insufficient history, or exhausted arithmetic.
/// Accumulates in `i128` and checks that the result fits `i64`.
pub fn next_word(law: &[i64], window: &[i64]) -> Option<i64> {
    i64::try_from(continuation(law, window)?).ok()
}

/// Like [`next_word`], with `i128` coefficients, history and result.
/// Each product, each oldest-first partial sum and the final sign must
/// fit `i128`, even if later terms would cancel an overflow.
pub fn next_word_wide(law: &[i128], window: &[i128]) -> Option<i128> {
    continuation(law, window)
}

fn continuation<T: Copy + Into<i128>>(law: &[T], window: &[T]) -> Option<i128> {
    let (&lead, rest) = law.split_last()?;
    let lead = lead.into();
    if !matches!(lead, 1 | -1) {
        return None;
    }
    let tail = &window[window.len().checked_sub(rest.len())?..];
    let partial = residual(rest, tail)?;
    // The leading coefficient is its own inverse.
    partial.checked_mul(-lead)
}

/// Certify the largest order the newest readings demand beyond every
/// candidate, or abstain. An inconclusive minor licenses nothing.
fn step_up(window: &[i64], widest: usize, error: u64) -> Verdict {
    let mut overflowed = false;
    for k in (widest..=window.len().div_ceil(2)).rev() {
        match certify(&window[window.len() + 1 - 2 * k..], error) {
            Ok(Certificate::AtLeast { order, .. }) => return Verdict::StepUp { at_least: order },
            Ok(Certificate::Inconclusive { .. }) => {}
            Err(_) => overflowed = true,
        }
    }
    if overflowed {
        Verdict::Overflow
    } else {
        Verdict::Abstain(Abstain::Neither)
    }
}

/// Is `factor` a strictly lower-degree divisor? Both leading coefficients are ±1.
fn divides(factor: &[i64], law: &[i64]) -> Option<bool> {
    if factor.len() >= law.len() {
        return Some(false);
    }
    let (&lead, lower) = factor.split_last()?;
    let mut rest: Vec<i128> = law.iter().map(|&c| i128::from(c)).collect();
    for top in (lower.len()..rest.len()).rev() {
        let quotient = rest[top].checked_mul(i128::from(lead))?;
        if quotient == 0 {
            continue;
        }
        let shift = top - lower.len();
        for (slot, &c) in rest[shift..top].iter_mut().zip(lower) {
            *slot = slot.checked_sub(quotient.checked_mul(i128::from(c))?)?;
        }
    }
    Some(rest[..lower.len()].iter().all(|&c| c == 0))
}

#[cfg(test)]
mod tests {
    use super::Verdict::{Forecast, Overflow, StepDown, StepUp};
    use super::{Abstain::*, AfterMiss::*, Reader, Verdict, next_word, next_word_wide};
    use std::vec;
    use std::vec::Vec;

    const TURN: usize = 0;
    const CUBIC: usize = 1;

    fn joining(after_miss: super::AfterMiss, error: u64) -> Reader {
        let laws = vec![vec![1, -1, 1], vec![-1, -1, 0, 1], vec![-1, 0, 0, 0, -1, 1]];
        Reader::new(laws, 6, error, after_miss).unwrap()
    }

    fn cubic(len: usize) -> Vec<i64> {
        let mut s = vec![1i64, -2, 3];
        while s.len() < len {
            let n = s.len();
            s.push(s[n - 2] + s[n - 3]);
        }
        s
    }

    #[test]
    fn continuation_uses_the_newest_words_and_checks_its_domain() {
        assert_eq!(next_word(&[1, 1, -1], &[100, 3, 5]), Some(8));
        assert_eq!(next_word(&[1], &[]), Some(0));
        assert_eq!(next_word(&[-1, -1, 1], &[5]), None);
        assert_eq!(next_word(&[-1, 2], &[4]), None);
        assert_eq!(next_word(&[], &[4]), None);
        assert_eq!(next_word(&[-2, 1], &[i64::MAX]), None);
        assert_eq!(next_word(&[2, -1, -1], &[i64::MAX; 2]), Some(i64::MAX));
        assert_eq!(next_word(&[i64::MIN, i64::MIN, 1], &[i64::MIN; 2]), None);
    }

    #[test]
    fn wide_continuation_feeds_the_newest_words_back_without_narrowing() {
        let big = 1_i128 << 80;
        let mut tape = vec![i128::MAX, big, -7];
        let law = [2, 3, -1];
        tape.push(next_word_wide(&law, &tape).unwrap());
        assert_eq!(tape[3], 2 * big - 21);
        assert_eq!(next_word_wide(&law, &tape), Some(6 * big - 77));
        assert_eq!(next_word_wide(&[big, 1], &[2]), Some(-2 * big));
        assert_eq!(next_word_wide(&[1], &[]), Some(0));
        assert_eq!(next_word_wide(&[-1], &tape), Some(0));
    }

    #[test]
    fn wide_continuation_refuses_invalid_windows_and_intermediate_overflow() {
        assert_eq!(next_word_wide(&[], &[4]), None);
        assert_eq!(next_word_wide(&[1, i128::MIN], &[4]), None);
        assert_eq!(next_word_wide(&[1, 1, -1], &[4]), None);
        assert_eq!(next_word_wide(&[2, -1], &[i128::MAX]), None);
        assert_eq!(next_word_wide(&[1, 1, 1, -1], &[i128::MAX, 1, -1]), None);
        assert_eq!(next_word_wide(&[1, -1], &[i128::MIN]), Some(i128::MIN));
        assert_eq!(next_word_wide(&[1, 1], &[i128::MIN]), None);
    }

    #[test]
    fn too_few_reads_abstain_until_every_law_has_a_window() {
        let mut reader = joining(Slide, 0);
        for &word in &cubic(5) {
            assert_eq!(reader.push(word), Verdict::Abstain(TooFew));
        }
    }

    #[test]
    fn an_incomplete_window_takes_precedence_over_residual_overflow() {
        let short = vec![i64::MIN, i64::MIN, 1];
        let long = vec![0, 0, 0, 1];
        for laws in [vec![short.clone(), long.clone()], vec![long, short]] {
            let mut reader = Reader::new(laws, 4, 0, Slide).unwrap();
            // The short law's dot product reaches 2^127 on the third read.
            for word in [i64::MIN, i64::MIN, 0] {
                assert_eq!(reader.push(word), Verdict::Abstain(TooFew));
            }
            assert_eq!(reader.push(0), Overflow);
        }
    }

    #[test]
    fn an_exact_window_steps_down_to_the_factor_its_history_obeys() {
        let mut reader = joining(Slide, 0);
        let s = cubic(12);
        for t in 0..s.len() - 1 {
            let verdict = reader.push(s[t]);
            if t >= 5 {
                assert_eq!(
                    verdict,
                    StepDown {
                        law: CUBIC,
                        value: s[t + 1]
                    }
                );
            }
        }
        // A turn history steps down to the turn instead.
        let mut reader = joining(Slide, 0);
        let turn = [1, 0, -1, -1, 0, 1];
        let verdicts: Vec<_> = turn.iter().map(|&w| reader.push(w)).collect();
        assert_eq!(
            verdicts[5],
            StepDown {
                law: TURN,
                value: 1
            }
        );
        // A read-error budget can reject a law but never certify a drop.
        let mut reader = joining(Slide, 1);
        let verdicts: Vec<_> = cubic(6).iter().map(|&w| reader.push(w)).collect();
        assert_eq!(verdicts[5], Verdict::Abstain(Several));
    }

    #[test]
    fn silence_fits_every_law_and_selects_none() {
        let mut reader = joining(Slide, 0);
        let verdicts: Vec<_> = (0..8).map(|_| reader.push(0)).collect();
        assert!(
            verdicts[5..]
                .iter()
                .all(|v| *v == Verdict::Abstain(Several))
        );
    }

    #[test]
    fn a_refutation_restarts_from_the_refuting_word() {
        let s = cubic(9);
        let feed = |after_miss| {
            let mut reader = joining(after_miss, 0);
            let last = s[..8].iter().map(|&w| reader.push(w)).last();
            assert_eq!(
                last,
                Some(StepDown {
                    law: CUBIC,
                    value: s[8]
                })
            );
            reader
        };
        // Sliding retests the old words with the refuting one: nothing fits.
        assert_eq!(feed(Slide).push(s[8] + 1), Verdict::Abstain(Neither));
        // Restarting keeps only the refuting word, so five more reads are needed.
        let mut reader = feed(Restart);
        assert_ne!(s[8], 0);
        for _ in 0..5 {
            assert_eq!(reader.push(0), Verdict::Abstain(TooFew));
        }
        assert_eq!(reader.push(0), Verdict::Abstain(Several));
    }

    #[test]
    fn a_hankel_minor_certifies_a_step_up_and_an_inconclusive_one_does_not() {
        // Only the constant law x − 1 is offered; a lone pulse needs three.
        let constant = || vec![vec![-1, 1]];
        let pulse = [0, 0, 6, 0, 0];
        for (error, last) in [(1, StepUp { at_least: 3 }), (2, Verdict::Abstain(Neither))] {
            let mut reader = Reader::new(constant(), 5, error, Slide).unwrap();
            let verdicts: Vec<_> = pulse.iter().map(|&w| reader.push(w)).collect();
            assert_eq!(verdicts[4], last);
        }
        // Too short a window to certify more than the candidate carries.
        let mut reader = Reader::new(constant(), 2, 0, Slide).unwrap();
        let verdicts: Vec<_> = pulse.iter().map(|&w| reader.push(w)).collect();
        assert_eq!(verdicts[2], Verdict::Abstain(Neither));
        assert_eq!(verdicts[3], Verdict::Abstain(Neither));
        assert_eq!(verdicts[4], Forecast { law: 0, value: 0 });
    }

    #[test]
    fn an_unrepresentable_factor_comparison_matters_only_if_needed() {
        // The penultimate remainder coefficient reaches i128::MIN. Negating it
        // for the divisor's negative leading coefficient is not representable.
        let pair = || vec![vec![i64::MIN, -1], vec![0, i64::MIN, i64::MAX, i64::MAX, 1]];
        let last = |laws, words: [i64; 5], error| {
            let mut reader = Reader::new(laws, 5, error, Slide).unwrap();
            words.into_iter().map(|w| reader.push(w)).last().unwrap()
        };
        assert_eq!(last(pair(), [0; 5], 0), Overflow);
        assert_eq!(
            last(pair(), [1, 0, 0, 0, 0], 0),
            Forecast { law: 1, value: 0 }
        );
        assert_eq!(last(pair(), [0; 5], 1), Verdict::Abstain(Several));
        // x² + 1 is a known nonmultiple, so even perfect division of the
        // other pair could not justify a step down.
        let mut laws = pair();
        laws.push(vec![1, 0, 1]);
        assert_eq!(last(laws, [0; 5], 0), Verdict::Abstain(Several));
    }

    #[test]
    fn overflow_is_its_own_refusal_and_malformed_laws_are_refused() {
        // x − 2 doubles: the forced word 2⁶³ is not an i64.
        let mut reader = Reader::new(vec![vec![-2, 1]], 2, 0, Restart).unwrap();
        assert_eq!(reader.push(1 << 61), Verdict::Abstain(TooFew));
        assert_eq!(reader.push(1 << 62), Overflow);
        // No forecast was made, so the next word refutes nothing and the
        // window keeps both words.
        assert_eq!(reader.push(0), Verdict::Abstain(Neither));
        assert!(Reader::new(vec![], 4, 0, Slide).is_none());
        assert!(Reader::new(vec![vec![1]], 4, 0, Slide).is_none());
        assert!(Reader::new(vec![vec![1, 2]], 4, 0, Slide).is_none());
        assert!(Reader::new(vec![vec![1, -1, 1]], 2, 0, Slide).is_none());
    }
}

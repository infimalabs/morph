use std::collections::VecDeque;
use std::vec::Vec;

/// Only a new right endpoint needs a dot product. Keep failures in time
/// order: an older rejection masks a later overflow, and conversely.
#[derive(Clone, Debug)]
pub(super) struct Stencil {
    pub width: usize,
    taps: Vec<(usize, i64)>,
    bound: Option<u128>,
    failures: VecDeque<(usize, Failure)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Failure {
    Rejected,
    Overflow,
}

impl Stencil {
    pub fn new(law: &[i64], error: u64) -> Self {
        let taps: Vec<_> = law
            .iter()
            .copied()
            .enumerate()
            .filter(|&(_, c)| c != 0)
            .collect();
        let norm = taps.iter().try_fold(0u128, |sum, &(_, c)| {
            sum.checked_add(u128::from(c.unsigned_abs()))
        });
        Self {
            width: law.len(),
            taps,
            bound: norm.and_then(|n| n.checked_mul(u128::from(error))),
            failures: VecDeque::new(),
        }
    }

    pub fn clear(&mut self) {
        self.failures.clear();
    }

    pub fn observe(&mut self, words: &VecDeque<i64>, tick: usize, capacity: usize) {
        let Some(start) = words.len().checked_sub(self.width) else {
            return;
        };
        let Some(bound) = self.bound else { return };
        // Ages never exceed the capacity, even when the counter wraps.
        if let Some(&(end, _)) = self.failures.front()
            && tick.wrapping_sub(end) > capacity - self.width
        {
            self.failures.pop_front();
        }
        let failure = match dot(&self.taps, words, start) {
            Some(value) if value.unsigned_abs() <= bound => return,
            Some(_) => Failure::Rejected,
            None => Failure::Overflow,
        };
        // In a run of like failures only the last expiry matters.
        if let Some((end, last)) = self.failures.back_mut()
            && *last == failure
        {
            *end = tick;
        } else {
            self.failures.push_back((tick, failure));
        }
    }

    pub fn fits(&self) -> Option<bool> {
        self.bound?;
        match self.failures.front() {
            None => Some(true),
            Some((_, Failure::Rejected)) => Some(false),
            Some((_, Failure::Overflow)) => None,
        }
    }

    pub fn forecast(&self, words: &VecDeque<i64>) -> Option<i64> {
        // The final tap is the validated leading coefficient, ±1.
        let (&(degree, lead), rest) = self.taps.split_last()?;
        let partial = dot(rest, words, words.len() - degree)?;
        i64::try_from(partial.checked_mul(-i128::from(lead))?).ok()
    }
}

fn dot(taps: &[(usize, i64)], words: &VecDeque<i64>, start: usize) -> Option<i128> {
    taps.iter().try_fold(0i128, |sum, &(i, c)| {
        sum.checked_add(i128::from(c) * i128::from(words[start + i]))
    })
}

#[cfg(test)]
mod tests;

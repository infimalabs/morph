use super::{LEARN, capacity};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Search only when inference failed. A failed pair excludes a delay until
/// that pair leaves the required suffix. The bank can grow, never shrink,
/// so the suffix can only get longer. Both clocks count words since a gap.
#[derive(Debug, Default)]
pub(super) struct Delays {
    tried: usize,
    retry: BinaryHeap<Reverse<(usize, usize)>>,
    ready: BinaryHeap<Reverse<usize>>,
}

impl Delays {
    /// Return the shortest new delay. A successful one joins the bank and
    /// needn't be scheduled again, even if the reader restarts on a miss.
    pub fn learn(&mut self, words: &[i64], laws: &[Vec<i64>], error: u64) -> Option<Vec<i64>> {
        let n = words.len();
        let held = capacity(laws);
        if n < held + LEARN {
            return None;
        }
        while let Some(&Reverse((due, q))) = self.retry.peek() {
            if due > n {
                break;
            }
            self.retry.pop();
            self.ready.push(Reverse(q));
        }
        let bound = error.saturating_mul(2);
        loop {
            let q = if let Some(Reverse(q)) = self.ready.pop() {
                q
            } else {
                // A law of width q + 1 needs at least 2q + 4 held words.
                if 2 * (self.tried + 1) + 4 + LEARN > n {
                    return None;
                }
                self.tried += 1;
                self.tried
            };
            let required = held.max(2 * q + 4) + LEARN;
            let start = n - required;
            let pairs = words[start..n - q].iter().zip(&words[start + q..]);
            if let Some(i) = pairs.rev().position(|(&a, &b)| a.abs_diff(b) > bound) {
                // The failed pair ends i words ago; it must be followed by
                // required - q successful pairs before this delay can pass.
                self.retry.push(Reverse((n + required - q - i, q)));
                continue;
            }
            let mut law = vec![0; q + 1];
            (law[0], law[q]) = (-1, 1);
            if !laws.contains(&law) {
                return Some(law);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_times_preserve_the_shortest_fit_on_a_growing_bank() {
        for error in [0, 1, u64::MAX] {
            let mut search = Delays::default();
            let mut laws = vec![vec![-1, 1]];
            let mut words = Vec::new();
            for n in 1..=450 {
                let q = if n <= 160 { 7 } else { 13 };
                words.push(if n % 113 == 0 { i64::MIN } else { 7 * (n % q) });
                // Calls need not be consecutive, and a new law can enter
                // independently of the search.
                if n == 140 {
                    laws.push(vec![1; 41]);
                }
                if n % 5 == 0 || n % 7 == 0 {
                    continue;
                }
                let expected = (1..words.len()).find(|&q| {
                    let needed = capacity(&laws).max(2 * q + 4) + LEARN;
                    let Some(start) = words.len().checked_sub(needed) else {
                        return false;
                    };
                    let mut law = vec![0; q + 1];
                    (law[0], law[q]) = (-1, 1);
                    !laws.contains(&law)
                        && words[start..]
                            .windows(q + 1)
                            .all(|w| u128::from(w[0].abs_diff(w[q])) <= 2 * u128::from(error))
                });
                let next = search.learn(&words, &laws, error);
                assert_eq!(next.as_ref().map(|law| law.len() - 1), expected, "n={n}");
                if let Some(law) = next {
                    laws.push(law);
                }
            }
        }
    }
}

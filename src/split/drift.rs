use std::vec::Vec;

/// Largest absolute difference between a cell's actual and expected turn
/// counts, over every prefix of a stream with fixed cell shares.
/// Counts are whole; deviations are evaluated in binary64, so integer counts
/// above 2^53 may round. No storage is allocated while receiving turns.
#[derive(Debug, Default)]
pub struct PrefixDrift {
    cells: Vec<(f64, u64)>,
    turns: u64,
    peak: f64,
}

impl PrefixDrift {
    /// Begin a fresh stream with the given fractions (not raw weights),
    /// reusing storage. Fractions need not sum to exactly one after rounding.
    /// A fraction outside `[0, 1]`, including NaN, leaves the stream unchanged.
    pub fn reset(&mut self, shares: &[f64]) -> Option<()> {
        if shares.iter().any(|s| !(0.0..=1.0).contains(s)) {
            return None;
        }
        self.cells.clear();
        self.cells.extend(shares.iter().map(|&share| (share, 0)));
        self.turns = 0;
        self.peak = 0.;
        Some(())
    }

    /// Give the next turn to `cell`. A missing cell or exhausted `u64` turn
    /// count returns `None` without changing the reading.
    pub fn receive(&mut self, cell: usize) -> Option<()> {
        let (share, count) = self.cells.get_mut(cell)?;
        let next = self.turns.checked_add(1)?;
        self.peak = self
            .peak
            .max((*count as f64 - self.turns as f64 * *share).abs());
        *count += 1;
        self.turns = next;
        self.peak = self.peak.max((*count as f64 - next as f64 * *share).abs());
        Some(())
    }

    /// Read without ending the stream. Between receipts the *signed* error
    /// of a cell decreases linearly: its largest absolute error occurs just
    /// before or after a receipt, or at the current end. Thus receiving costs
    /// constant time; reading visits each cell once, even those never served.
    #[must_use]
    pub fn widest(&self) -> f64 {
        self.cells.iter().fold(self.peak, |peak, &(share, count)| {
            peak.max((count as f64 - self.turns as f64 * share).abs())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{partition::Partition, turn};

    #[test]
    fn prefix_drift_matches_a_scan_of_every_prefix() {
        let shares = [0.5, 0.3, 0.2];
        let ends = [3000, 5000, 6000];
        let partition = Partition::from_ends(&ends).unwrap();
        let mut drift = PrefixDrift::default();
        drift.reset(&shares).unwrap();
        let (mut counts, mut scanned) = ([0_u64; 3], 0.0_f64);
        for i in 0..5000 {
            let (cell, _) = partition.locate(turn::rank(turn::golden(i), 6000)).unwrap();
            drift.receive(cell).unwrap();
            counts[cell] += 1;
            for (&count, &share) in counts.iter().zip(&shares) {
                scanned = scanned.max((count as f64 - (i + 1) as f64 * share).abs());
            }
            assert_eq!(drift.widest(), scanned);
        }
        // An unserved cell, not the most recent recipient, sets the final peak.
        drift.reset(&[0.8, 0.1, 0.1]).unwrap();
        for cell in [1, 2, 1, 2] {
            drift.receive(cell).unwrap();
        }
        assert_eq!(drift.widest(), 3.2);
        assert_eq!(drift.receive(3), None);
        assert_eq!(drift.reset(&[f64::NAN]), None);
        assert_eq!(drift.widest(), 3.2);
    }
}

/// Exclusive end of the ranks still worth measuring. A refusal may move
/// earlier as holes fill; it cannot move later. The widths are scratch in
/// the existing, journal-ordered candidate list, not a delivery record.
pub struct Window {
    pub end: usize,
    remaining: usize,
}

impl Window {
    pub fn new(items: usize, bytes: usize) -> Self {
        Self {
            end: items,
            remaining: bytes,
        }
    }

    /// Called once per observed rank, after writing its width. Return the
    /// number of lower-bound widths inspected, for the replay bill.
    pub fn observe(&mut self, width: usize, budget: usize, at: impl Fn(usize) -> usize) -> usize {
        if let Some(left) = self.remaining.checked_sub(width) {
            self.remaining = left;
            return 0;
        }
        self.remaining = 0;
        let mut left = budget;
        for rank in 0..self.end {
            let Some(next) = left.checked_sub(at(rank)) else {
                // Rank zero is forced. If oversized, even a zero-byte
                // successor is withheld. Otherwise keep the refusing rank.
                self.end = rank + 1;
                return self.end;
            };
            left = next;
        }
        unreachable!("adding a width cannot remove a known overflow")
    }
}

//! A price test, not a predictor or permission to act. Inputs share one loss unit.
#[derive(Default)]
pub(super) struct Balance(i128);

impl Balance {
    pub(super) fn observe(&mut self, settled_excess: i128) {
        // Supported traces fit i128. Reject an out-of-range input.
        self.0 = self
            .0
            .checked_add(settled_excess)
            .expect("loss range")
            .max(0);
    }

    pub(super) fn due(&self, price: u128) -> bool {
        self.0 as u128 >= price
    }

    pub(super) fn committed(&mut self) {
        self.0 = 0;
    }
}

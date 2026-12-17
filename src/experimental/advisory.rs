//! A numeric readout for **one** optional worker preparation. No I/O, clock,
//! deduplication, budget reservation, or scheduler capability.
//! [Plain math](#hostadvm--a-suggestion-without-scheduling-authority) ·
//! [GA](#hostadvg--which-fields-survive-the-projection) ·
//! [Checkout example](#dry-run-example).
#![doc = ::core::include_str!("../../docs/proofs/advisory.md")]

/// Complete model reading: one possible worker change, predicted saving over
/// the named baseline and its symmetric error (both in sixteenths of a worker
/// minute). `reads_paid` is historical work, not a field to issue as a change.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Estimate {
    pub additional_workers: u8,
    pub saving: i64,
    pub error: u64,
    pub reads_paid: u64,
}

/// Numeric fields of a discardable suggestion, **not** an executable action.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Preparation {
    pub additional_workers: u8,
    pub saving: i64,
    pub error: u64,
}

impl Estimate {
    /// Project away audit-only reads. This does not refund them.
    pub const fn projected(self) -> Preparation {
        Preparation {
            additional_workers: self.additional_workers,
            saving: self.saving,
            error: self.error,
        }
    }
}

impl Preparation {
    /// Require one available budget unit and strictly positive worst-case saving.
    /// Eligibility, version, expiry, and actual capacity are separate host checks.
    ///
    /// ```
    /// use morph::experimental::advisory::Estimate;
    /// let p = Estimate { additional_workers: 1, saving: 4, error: 4, reads_paid: 2 }.projected();
    /// assert!(!p.worth_previewing(1)); // a tie with the baseline is not a gain
    /// ```
    pub const fn worth_previewing(self, budget_workers: u8) -> bool {
        self.additional_workers == 1
            && budget_workers >= 1
            && (self.saving as i128) > self.error as i128
    }
}

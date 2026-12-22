/// The first inverted `(lower, upper)` band in the input.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvertedBand {
    /// Zero-based position in the supplied slice.
    pub slot: usize,
}

/// Which candidate occurrences can fit at or below a cap.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CapFit {
    /// No band's lower endpoint fits.
    None,
    /// The only possible slot may still exceed the cap.
    Possible {
        /// Zero-based input position.
        slot: usize,
    },
    /// The only possible slot fits for every value in its band.
    Guaranteed {
        /// Zero-based input position.
        slot: usize,
    },
    /// At least two distinct slots are possible, whether or not either must fit.
    Multiple {
        /// First witness in order of (lower endpoint, input position).
        first: usize,
        /// Second witness in the same order.
        second: usize,
    },
}

/// Bounds retained for repeated cap changes over a complete, ordered input.
///
/// A single cheap query can scan directly. For repeated queries, preparation
/// takes one pass and constant space: retain the two least lower endpoints in
/// `(lower, slot)` order and the first slot's upper endpoint. Each chunk's later
/// entries already have two predecessors, so dropping them before comparing
/// disjoint chunks yields the same first two with global slots, including ties.
/// Querying the summary takes constant time and does not read the input again.
///
/// The caller supplies one exact closed band per occurrence, in common units,
/// with trusted coverage and calibration. Rebuild when the bands, identities or
/// order change; withhold on missing readings. An empty slice means no
/// candidates, not missing data. One possible slot is not proof of identity
/// without a separate promise that a candidate fits. This is a local query,
/// not a test for a global matching or authority to act.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CapSummary {
    first: Option<(usize, u128, u128)>,
    second: Option<(usize, u128)>,
}

impl CapSummary {
    /// Scan exact inclusive `(lower, upper)` bands. An inverted band is an error
    /// even if the slot would not be retained in the summary.
    pub fn prepare(bands: &[(u128, u128)]) -> Result<Self, InvertedBand> {
        let mut first: Option<(usize, u128, u128)> = None;
        let mut second = None;
        for (slot, &(lo, hi)) in bands.iter().enumerate() {
            if lo > hi {
                return Err(InvertedBand { slot });
            }
            // The scan is in slot order, so equality never replaces an earlier slot.
            if first.is_none_or(|(_, first_lo, _)| lo < first_lo) {
                second = first.map(|(first_slot, first_lo, _)| (first_slot, first_lo));
                first = Some((slot, lo, hi));
            } else if second.is_none_or(|(_, second_lo)| lo < second_lo) {
                second = Some((slot, lo));
            }
        }
        Ok(Self { first, second })
    }

    /// Decide at this inclusive cap, without rescanning the input.
    ///
    /// No slot qualifies below the first lower endpoint. At or past the second
    /// lower endpoint there are already two witnesses. In between, only the
    /// first can fit and it must fit exactly when its upper endpoint is at or
    /// below the cap. Without a second slot the middle case has no upper cutoff.
    pub fn at(&self, cap: u128) -> CapFit {
        let Some((slot, lo, hi)) = self.first else {
            return CapFit::None;
        };
        if cap < lo {
            CapFit::None
        } else if let Some((second, _)) = self.second.filter(|&(_, lo)| lo <= cap) {
            CapFit::Multiple {
                first: slot,
                second,
            }
        } else if cap < hi {
            CapFit::Possible { slot }
        } else {
            CapFit::Guaranteed { slot }
        }
    }
}

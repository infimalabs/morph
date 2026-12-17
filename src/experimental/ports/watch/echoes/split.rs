use super::{Echoes, Suspect};
use std::{collections::BTreeMap, vec::Vec};

/// First future equation separating at least two surviving explanations.
#[derive(Debug, Eq, PartialEq)]
pub struct EchoSplit {
    /// Additional rows from now, one for the very next beat.
    pub after: usize,
    /// Index in [`Echoes::checks`]. [`super::Check::taps`] gives the required ages
    /// relative to that beat, including any intervening readings to collect.
    pub check: usize,
    /// Predicted signed residual to the suspects consistent with that value
    /// on this equation alone. Zero means a held or returned check. A value
    /// outside the map would reject every explanation. Missing or refused
    /// checks do not select a branch.
    pub outcomes: BTreeMap<i128, Vec<Suspect>>,
}

/// Prospective search through the remaining taps, in time then check order.
/// Counts are per affected (beat, equation) examined, not per suspect.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct EchoPlan {
    /// None if no usable split remains, including when there is no tie.
    pub split: Option<EchoSplit>,
    /// An already absent sample prevents the comparison.
    pub missing: usize,
    /// A known product, partial sum or predicted contribution overflowed.
    pub refused: usize,
}

impl Echoes<'_> {
    /// Ask which check to watch without advancing or discarding a suspect.
    /// A split is conditional on receiving all needed samples and computing
    /// the residual. Call again after each [`Self::push`]: a gap can spoil
    /// a later check, and another equation can reject a whole branch.
    ///
    /// Only future uses of surviving samples can distinguish them. In the
    /// absence of gaps or refusals, no split for a tie means the remaining
    /// signatures are identical through their last taps.
    pub fn next_split(&self) -> EchoPlan {
        let mut plan = EchoPlan::default();
        if self.suspects.len() < 2 || self.remaining == 0 {
            return plan;
        }
        // Skip intervening ticks, even for widely separated taps. Several
        // suspects can contribute to the same equation at the same time.
        let mut uses = Vec::new();
        for (index, check) in self.checks().iter().enumerate() {
            for (age, term) in check.taps() {
                for s in &self.suspects {
                    let now = s.before + self.elapsed;
                    if term.port == s.port && age > now {
                        uses.push((age - now, index));
                    }
                }
            }
        }
        uses.sort_unstable();
        uses.dedup();
        let mut predictions = Vec::new();
        'checks: for (after, index) in uses {
            let check = &self.checks()[index];
            // Unknown future terms interrupt a known partial sum. A later
            // known product can still overflow, or require a missing word.
            let mut sum = Some(check.relation.level);
            let mut refused = false;
            for (age, term) in check.taps() {
                let Some(back) = age.checked_sub(after) else {
                    sum = None;
                    continue;
                };
                let Some(x) = self.watch.past[term.port][back] else {
                    plan.missing += 1;
                    continue 'checks;
                };
                if let Some(value) = term.coefficient.checked_mul(x.into()) {
                    if let Some(prefix) = sum {
                        sum = prefix.checked_add(value);
                        refused |= sum.is_none();
                    }
                } else {
                    refused = true;
                }
            }
            if refused {
                plan.refused += 1;
                continue;
            }
            predictions.clear();
            for s in &self.suspects {
                let Some(value) = s.contribution(check, self.elapsed + after) else {
                    plan.refused += 1;
                    continue 'checks;
                };
                predictions.push(value);
            }
            if predictions.iter().all(|&v| v == predictions[0]) {
                continue;
            }
            let mut outcomes = BTreeMap::new();
            for (&value, &suspect) in predictions.iter().zip(&self.suspects) {
                outcomes.entry(value).or_insert_with(Vec::new).push(suspect);
            }
            plan.split = Some(EchoSplit {
                after,
                check: index,
                outcomes,
            });
            break;
        }
        plan
    }
}

//! Compare one fixed arm for the whole trial. A fee is in refused units per
//! counted split or join. No fee is fed back into an allocation decision.

use super::Arm;
use std::cmp::Ordering;
use std::fmt;

// Leave a crossing unreduced: the numerator is extra units refused and the
// denominator is operations saved. Only the unbounded upper end has zero below.
#[derive(Clone, Copy)]
struct Fee(u64, u64);

impl Fee {
    fn below(self, other: Self) -> bool {
        u128::from(self.0) * u128::from(other.1) < u128::from(other.0) * u128::from(self.1)
    }
}

impl fmt::Display for Fee {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.0, self.1) {
            (_, 0) => f.write_str("unbounded"),
            (0, _) => f.write_str("0"),
            (n, d) => write!(f, "{n}/{d}"),
        }
    }
}

// Intersect refused + fee * work <= rival_refused + fee * rival_work
// against every rival. Closed ends retain ties, even price-zero-only ties.
fn interval(
    refused: u64,
    work: u64,
    totals: impl Iterator<Item = (Arm, u64, u64)>,
) -> Option<(Fee, Fee)> {
    let (mut low, mut high) = (Fee(0, 1), Fee(1, 0));
    for (_, r, w) in totals {
        match work.cmp(&w) {
            Ordering::Equal if refused > r => return None,
            Ordering::Greater => {
                let limit = Fee(r.checked_sub(refused)?, work - w);
                if limit.below(high) {
                    high = limit;
                }
            }
            Ordering::Less if refused > r => {
                let limit = Fee(refused - r, w - work);
                if low.below(limit) {
                    low = limit;
                }
            }
            _ => {}
        }
    }
    (!high.below(low)).then_some((low, high))
}

pub(super) fn report(
    totals: impl Iterator<Item = (Arm, u64, u64)> + Clone,
    label: impl Fn(Arm) -> String,
) {
    println!("9. What if each split or join costs the same fee?");
    println!(
        "  One arm throughout; cost = units refused + fee * (splits + joins). Finite endpoints included; overlapping rows tie."
    );
    println!(
        "  Never: this arm minimizes refusals at its own operation cap, but not at any nonnegative fee."
    );
    println!("  Fee from | Fee through | Arm | Units refused | Splits and joins");
    // The caller's rows are in order of refusals, hence of winning prices.
    for (arm, refused, work) in totals.clone() {
        if let Some((low, high)) = interval(refused, work, totals.clone()) {
            println!("  {low} | {high} | {} | {refused} | {work}", label(arm));
        } else if !totals
            .clone()
            .any(|(_, r, w)| r <= refused && w <= work && (r < refused || w < work))
        {
            println!("  never | never | {} | {refused} | {work}", label(arm));
        }
    }
}

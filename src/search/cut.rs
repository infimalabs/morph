use super::prefix::rank;
use core::ops::RangeInclusive;

/// The full choice of first cuts at one fixed pair of answer prices.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JointCut {
    /// Every optimal number of candidates to keep on a left answer.
    pub left: RangeInclusive<u64>,
    /// Least worst-case sum of answer prices through the final answer.
    pub worst: u128,
}

/// Find all first cuts minimizing both worst cost and uniform mean cost.
///
/// There are `n` ordered, equally likely targets. Every interior cut is legal.
/// Each truthful answer selects one side and costs that side's fixed price;
/// there is no separate equality answer. Stop at one target. Returns `None`
/// for fewer than two targets or a zero price.
///
/// Choose any count in [`JointCut::left`] and continue optimally on the
/// surviving side. Recheck each reached count after a price change: keeping
/// the first cut does not certify a saved subtree. The bill excludes planning,
/// obtaining prices and switching. A quote does not authorize a probe.
///
/// Uses constant space and at most 70 prefix counts to find the last expansion
/// cost, then at most four more to bound the cut. Each count has at most 64
/// binomial terms. For the proof see `docs/research/recursive/sparse-cut.md`
/// in the matching checkout.
///
/// ```
/// use morph::search::joint_cut;
///
/// let plan = joint_cut(6, 1, 2).unwrap();
/// assert_eq!(plan.worst, 5);
/// assert_eq!(plan.left, 3..=4); // keep either prepared cut
/// assert_eq!(joint_cut(6, 2, 1).unwrap().left, 2..=3);
/// ```
pub fn joint_cut(n: u64, left_price: u64, right_price: u64) -> Option<JointCut> {
    let a = u128::from(left_price.min(right_price));
    let b = u128::from(left_price.max(right_price));
    if n < 2 || a == 0 {
        return None;
    }

    // Expand the m cheapest prefixes. The all-cheap chain and the full
    // levels through floor(log2 m) each supply at least m prefixes.
    let m = u128::from(n - 1);
    let mut lo = 0;
    let mut hi = ((m - 1) * a).min(u128::from(m.ilog2()) * b);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if rank(mid, a, b, m) < m {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }

    // Each child starts with one leaf. Expansions below lo are mandatory;
    // those at lo are interchangeable. Intersect both children's bounds.
    let count = |offset| lo.checked_sub(offset).map_or(0, |t| rank(t, a, b, m));
    let first = (1 + count(a + 1)).max(m - count(b)) as u64;
    let last = (1 + count(a)).min(m - count(b + 1)) as u64;
    let left = if left_price <= right_price {
        first..=last
    } else {
        n - last..=n - first
    };
    Some(JointCut {
        left,
        worst: lo + b,
    })
}

//! One exact ordered query, without allocating a row per budget tick.
use core::ops::RangeInclusive;

// In cut, both live factors fit in u64. Other callers bound the product directly.
fn choose(top: u128, k: u128, cap: u128) -> u128 {
    let k = k.min(top - k);
    let mut value = 1;
    for i in 1..=k {
        value = value * (top - k + i) / i;
        if value >= cap {
            return cap;
        }
    }
    value
}

// Count affordable prefixes, including the empty one. Group by dear letters.
pub(super) fn rank(t: u128, a: u128, b: u128, cap: u128) -> u128 {
    let mut count = 0;
    for j in 0..=t / b {
        let cheap = (t - j * b) / a;
        count += choose(cheap + j + 1, j + 1, cap - count);
        if count == cap {
            break;
        }
    }
    count
}

pub(super) fn cut(n: u64, cheap: u64, dear: u64) -> Option<(RangeInclusive<u64>, u128)> {
    if n < 2 || cheap == 0 || cheap > dear {
        return None;
    }
    let (m, a, b) = (u128::from(n - 1), u128::from(cheap), u128::from(dear));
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
    let below = |offset| lo.checked_sub(offset).map_or(0, |t| rank(t, a, b, m));
    let first = (1 + below(a + 1)).max(m - below(b));
    let last = (1 + below(a)).min(m - below(b + 1));
    Some((first as u64..=last as u64, lo + b))
}

fn check_grid(c: super::Costs, top: usize) {
    let full = super::capacity(c, top as u128);
    let best = super::tried(c, top);
    let (a, b) = (c.cheap, c.dear);
    for n in 2..=top {
        let (range, worst) = cut(n as u64, a as u64, b as u64).unwrap();
        let t = full.partition_point(|&size| size < n as u128);
        assert_eq!(worst, t as u128);
        assert_eq!(worst, u128::from(best.worst[n]));
        assert_eq!(*range.end(), super::joint_cut(c, &full, n) as u64);
        let reserve = full[(t - a).saturating_sub(1)];
        let needed = (n as u128).saturating_sub(full[t - b]);
        assert_eq!(*range.start() as u128, reserve.max(needed));
        for k in 1..n {
            let peak = (a as u32 + best.worst[k]).max(b as u32 + best.worst[n - k]);
            let sum = (k * a + (n - k) * b) as u64 + best.sum[k] + best.sum[n - k];
            let optimal = peak == best.worst[n] && sum == best.sum[n];
            assert_eq!(range.contains(&(k as u64)), optimal, "{a}:{b}, {n} at {k}");
        }
    }
}

#[test]
fn sparse_cut_matches_both_bills_even_when_the_budget_is_wide() {
    const MAX_PRICE: usize = 12;
    const GRID: usize = 128;
    for dear in 1..=MAX_PRICE {
        for cheap in 1..=dear {
            check_grid(super::Costs { cheap, dear }, GRID);
        }
    }
    assert_eq!(cut(6, 1, 2), Some((3..=4, 5)));
    let n = u64::MAX;
    let wide = u128::from(n);
    let half = n.div_ceil(2);
    assert_eq!(cut(n, 1, n), Some((n - 1..=n - 1, 2 * wide - 2)));
    let balanced = (half - 1..=half, u128::from(u64::BITS) * wide);
    assert_eq!(cut(n, n, n), Some(balanced));
    assert_eq!(cut(2, 1, n), Some((1..=1, wide)));
    for (size, a, b) in [(0, 1, 1), (1, 1, 2), (2, 0, 1), (2, 1, 0), (2, 2, 1)] {
        assert_eq!(cut(size, a, b), None);
    }
}

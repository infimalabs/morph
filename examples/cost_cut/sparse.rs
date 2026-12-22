//! Check the library interval against the dense table and every first split.
use morph::search::{JointCut, joint_cut};

fn check_grid(c: super::Costs, top: usize) {
    let full = super::capacity(c, top as u128);
    let best = super::tried(c, top);
    let (a, b) = (c.cheap, c.dear);
    for n in 2..=top {
        let plan = joint_cut(n as u64, a as u64, b as u64).unwrap();
        let reversed = joint_cut(n as u64, b as u64, a as u64).unwrap();
        let t = full.partition_point(|&size| size < n as u128);
        assert_eq!(plan.worst, t as u128);
        assert_eq!(plan.worst, u128::from(best.worst[n]));
        assert_eq!(reversed.worst, plan.worst);
        let reserve = full[(t - a).saturating_sub(1)];
        let needed = (n as u128).saturating_sub(full[t - b]);
        let first = reserve.max(needed) as u64;
        let last = super::joint_cut(c, &full, n) as u64;
        assert_eq!(plan.left, first..=last);
        assert_eq!(reversed.left, n as u64 - last..=n as u64 - first);
        for k in 1..n {
            let peak = (a as u32 + best.worst[k]).max(b as u32 + best.worst[n - k]);
            let sum = (k * a + (n - k) * b) as u64 + best.sum[k] + best.sum[n - k];
            let optimal = peak == best.worst[n] && sum == best.sum[n];
            assert_eq!(
                plan.left.contains(&(k as u64)),
                optimal,
                "{a}:{b}, {n} at {k}"
            );
            assert_eq!(reversed.left.contains(&((n - k) as u64)), optimal);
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
    assert_eq!(joint_cut(6, 1, 2).unwrap().left, 3..=4);
    let n = u64::MAX;
    let wide = u128::from(n);
    let half = n.div_ceil(2);
    let chain = JointCut {
        left: n - 1..=n - 1,
        worst: 2 * wide - 2,
    };
    let reversed = JointCut {
        left: 1..=1,
        worst: chain.worst,
    };
    assert_eq!(joint_cut(n, 1, n), Some(chain));
    assert_eq!(joint_cut(n, n, 1), Some(reversed));
    let balanced = JointCut {
        left: half - 1..=half,
        worst: u128::from(u64::BITS) * wide,
    };
    assert_eq!(joint_cut(n, n, n), Some(balanced));
    for (a, b) in [(1, n), (n, 1), (n, n)] {
        let pair = joint_cut(2, a, b).unwrap();
        assert_eq!((pair.left, pair.worst), (1..=1, wide));
    }
    for (size, a, b) in [(0, 1, 1), (1, 1, 2), (2, 0, 1), (2, 1, 0)] {
        assert_eq!(joint_cut(size, a, b), None);
    }
}

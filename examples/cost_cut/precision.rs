//! Certify a rounded proportion against the legal cuts, not a real root.
use super::{Costs, Weights, bill, capacity, tried};
use morph::search::joint_cut;

// Cheap price, dear price, dear multiplier over 2^65, minimum bits, budget rows.
const RULES: [(usize, usize, u64, u32, usize); 5] = [
    (1, 2, 0xc391_0c8d_016b_07d4, 63, 92),
    (1, 3, 0xa2a5_ee1a_d076_686c, 63, 116),
    (1, 4, 0x8d0f_63d3_c170_a73c, 63, 137),
    (1, 5, 0x7d80_acad_fab3_9ae1, 65, 157),
    (2, 3, 0xdc3d_e4b4_70c3_09c6, 64, 157),
];

fn cheap_count(n: u64, multiplier: u64) -> u64 {
    let product = u128::from(n) * u128::from(multiplier);
    n - (((product + (1 << 64)) >> 65) as u64).max(1)
}

// Floor and ceiling of 2^65 x/y. The numerator before division could take 130 bits.
fn project(x: u128, y: u128) -> (u128, u128) {
    let (mut q, mut r) = (x / y, x % y);
    for _ in 0..65 {
        q *= 2;
        r *= 2;
        if r >= y {
            q += 1;
            r -= y;
        }
    }
    (q, q + u128::from(r != 0))
}

#[test]
fn all_u64_sizes_and_the_shallowest_grid() {
    let horizon = u128::from(u64::MAX);
    for (cheap, dear, multiplier, bits, rows) in RULES {
        let full = capacity(Costs { cheap, dear }, horizon);
        assert_eq!(full.len() - dear, rows, "{cheap}:{dear}");
        let m = u128::from(multiplier);
        let (mut first, mut last) = (0, 1_u128 << 65);
        for t in dear..full.len() {
            let n = full[t].min(horizon);
            // The interval here is on the dear side. Only the last row is partial.
            let (lo, hi) = if full[t] <= horizon {
                let forced = full[t - dear];
                (forced, forced)
            } else {
                let lo = full[t - dear - 1].max(n - full[t - cheap]);
                let hi = full[t - dear].min(n - full[t - cheap - 1]);
                let plan = joint_cut(u64::MAX, cheap as u64, dear as u64).unwrap();
                assert_eq!(plan.worst, t as u128);
                assert_eq!(plan.left, (n - hi) as u64..=(n - lo) as u64);
                (lo, hi)
            };
            let k = cheap_count(n as u64, multiplier);
            assert!((lo..=hi).contains(&(n - u128::from(k))));
            // Strict for the chosen rule; even favorable ties for its rivals.
            if lo > 1 {
                let (floor, ceil) = project(2 * lo - 1, 2 * n);
                assert!(m > floor);
                first = first.max(ceil);
            }
            if hi < n - 1 {
                let (floor, ceil) = project(2 * hi + 1, 2 * n);
                assert!(m < ceil);
                last = last.min(floor);
            }
        }
        let stride = 1_u128 << (65 - bits);
        assert!(m.is_multiple_of(stride));
        assert!(first.div_ceil(2 * stride) > last / (2 * stride));
    }
}

#[test]
fn exact_product_of_a_binary64_share_misses_a_forced_cut() {
    let n = 14_472_334_024_676_221;
    let forced = 8_944_394_323_791_464;
    assert_eq!(joint_cut(n, 1, 2).unwrap().left, forced..=forced);
    let q = f64::from_bits(0x3fe3_c6ef_372f_e950);
    let parts = [q, 1.0 - q];
    let weights = Weights::of(&parts).unwrap();
    assert_eq!(weights.ends(n).next(), Some(forced + 1));
    assert_eq!(cheap_count(n, RULES[0].2), forced);
}

#[test]
fn fitting_two_five_outlasts_rounding_the_root() {
    let prices = Costs { cheap: 2, dear: 5 };
    let full = capacity(prices, 429);
    // Sign of p^5 - (1-p)^2 at p=x/y, without approximating its unique zero.
    let above = |x: u128, y: u128| x.pow(5) > (y - x).pow(2) * y.pow(3);
    for t in prices.dear..25 {
        let (n, k) = (full[t], full[t - prices.cheap]);
        assert!(!above(2 * k - 1, 2 * n));
        assert!(above(2 * k + 1, 2 * n));
    }
    assert_eq!((full[25], full[23]), (120, 79));
    assert!(!above(155, 240) && above(157, 240));
    assert_eq!((full[31], full[29]), (429, 280));
    // At 120 require q >= 157/240; at 429 require q <= 561/858.
    let lower = (2 * full[23] - 1, 2 * full[25]);
    let upper = (2 * full[29] + 1, 2 * full[31]);
    assert!(lower.0 * upper.1 > upper.0 * lower.1);

    let cut = |n| (335 * n + 256) / 512;
    assert_eq!((cut(120), cut(429)), (79, 281));
    let fit = bill(prices, 429, cut);
    let best = tried(prices, 429);
    assert_eq!(fit.worst[..429], best.worst[..429]);
    assert_eq!(fit.sum[..429], best.sum[..429]);
    assert_eq!((fit.worst[429], fit.sum[429]), (32, 12_342));
    assert_eq!((best.worst[429], best.sum[429]), (31, 12_341));
}

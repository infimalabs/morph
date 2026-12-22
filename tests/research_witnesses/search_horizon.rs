//! One share for every querying size, not a separate fit at each cut.
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::ops::RangeInclusive;

const X: u128 = u64::MAX as u128;
const SCALE: u128 = 10_u128.pow(24);
const STABLE_LAYERS: u128 = 200; // i/400 < 1/2 while i < 200
const SMALL_HORIZON: usize = 256;
const REFIT: (u128, u128) = (22, 37);
type Row = (u128, u128); // total leaves, cheap leaves

fn choose(n: u128, k: u128) -> u128 {
    (1..=k.min(n - k)).fold(1, |c, i| c * (n + 1 - i) / i)
}

// In a tied layer s = i + 2j, raising the cheap price resolves ties by i.
// Include the first overshoot: its position matters at the clipped horizon.
fn layers(perturbed: bool) -> Vec<Row> {
    let mut rows = Vec::new();
    let (mut n, mut k) = (1, 1);
    for s in 0..STABLE_LAYERS {
        for i in (s % 2..=s).step_by(2) {
            let j = (s - i) / 2;
            n += choose(i + j, i);
            if i > 0 {
                k += choose(i + j - 1, i - 1);
            }
            if perturbed || i == s {
                rows.push((n, k));
                if n > X {
                    return rows;
                }
            }
        }
    }
    panic!("missing upper bracket for the last cut");
}

// Independent of word multiplicity and of any assumed order of price ties.
fn by_budget(a: u128, b: u128, limit: u128) -> Vec<Row> {
    let mut pending = BinaryHeap::from([Reverse(0)]);
    let mut times = Vec::new();
    let mut rows: Vec<Row> = Vec::new();
    loop {
        let Reverse(t) = pending.pop().unwrap();
        if times.last() == Some(&t) {
            continue;
        }
        let child = |cost| {
            let end = times.partition_point(|s| s + cost <= t);
            if end == 0 { 1 } else { rows[end - 1].0 }
        };
        let k = child(a);
        let n = k + child(b);
        rows.push((n, k));
        if n > limit {
            return rows;
        }
        times.push(t);
        pending.extend([Reverse(t + a), Reverse(t + b)]);
    }
}

fn cuts(rows: &[Row], n: u128) -> RangeInclusive<u128> {
    let end = rows.partition_point(|&(size, _)| size < n);
    if end == 0 {
        return 1..=1;
    }
    let (a, u) = rows[end - 1];
    let (b, v) = rows[end];
    u.max((n + v).saturating_sub(b))..=v.min(n - a + u)
}

fn nearest(range: RangeInclusive<u128>, n: u128, (p, q): (u128, u128)) -> u128 {
    ((n * p + q / 2) / q).clamp(*range.start(), *range.end())
}

#[test]
fn opening_ties_breaks_the_share_not_the_tree() {
    let tied = layers(false);
    let open = layers(true);
    assert_eq!(&open[..12], &by_budget(6, 11, 20));
    let (n, k) = open[9];
    let (m, l) = open[11];
    assert_eq!(((n, k), (m, l)), ((16, 9), (21, 13)));
    let (p, q) = REFIT;
    let radius = p * n - q * k;
    assert_eq!((radius, q * l - p * m), (19, 19));
    let short_fit = (2 * k + 1, 2 * n);
    for n in 2..=m {
        let k = nearest(cuts(&open, n), n, REFIT);
        assert!((q * k).abs_diff(p * n) <= radius);
        assert!(cuts(&tied, n).contains(&k), "no common continuation at {n}");
        let old = nearest(cuts(&tied, n), n, (l, m));
        assert!(2 * (m * old).abs_diff(l * n) <= m);
        let short = nearest(cuts(&open, n), n, short_fit);
        let (p, q) = short_fit;
        assert_eq!(2 * (q * short).abs_diff(p * n) <= q, n < m);
    }
}

#[test]
fn projected_cut_attains_both_independent_minima() {
    for (a, b) in [(1, 2), (6, 11), (403, 802), (SCALE / 2 + 1, SCALE)] {
        let rows = by_budget(a, b, SMALL_HORIZON as u128);
        let mut worst = [0; SMALL_HORIZON + 1];
        let mut total = [0; SMALL_HORIZON + 1];
        for n in 2..=SMALL_HORIZON {
            let peak = |k: usize| (a + worst[k]).max(b + worst[n - k]);
            let sum = |k: usize| a * k as u128 + b * (n - k) as u128 + total[k] + total[n - k];
            let w = (1..n).map(peak).min().unwrap();
            let t = (1..n).map(sum).min().unwrap();
            let range = cuts(&rows, n as u128);
            for k in 1..n {
                assert_eq!(range.contains(&(k as u128)), sum(k) == t);
            }
            let cut = nearest(range, n as u128, REFIT) as usize;
            assert_eq!((peak(cut), sum(cut)), (w, t));
            worst[n] = w;
            total[n] = t;
        }
    }
}

// Bound |q k - p n|, including the real (not rounded) interpolation at X.
// Divide before scaling the fractional part to avoid a three-factor product.
fn certify(rows: &[Row], p: u128, q: u128, bound: u128) {
    let (&(b, v), complete) = rows.split_last().unwrap();
    for &(n, k) in complete {
        assert!((q * k).abs_diff(p * n) <= bound, "at {n}");
    }
    let &(a, u) = complete.last().unwrap();
    assert!(a <= X && X < b);
    let width = b - a;
    let increment = (X - a) * (v - u);
    let whole = (u + increment / width) * q;
    let fraction = (increment % width) * q;
    let target = p * X;
    for scaled in [whole + fraction / width, whole + fraction.div_ceil(width)] {
        assert!(scaled.abs_diff(target) <= bound);
    }
}

#[test]
fn opposite_full_cuts_certify_the_refit_through_u64_max() {
    let tied = layers(false);
    let open = layers(true);
    assert_eq!(tied, by_budget(1, 2, X));
    assert_eq!(open, by_budget(403, 802, X));
    assert_eq!(open, by_budget(SCALE / 2 + 1, SCALE, X));
    assert_eq!((tied.len() - 1, open.len() - 1), (91, 2139));

    let (n, k) = (12_200_160_415_121_876_738, 7_540_113_804_746_346_429);
    let (m, l) = (15_508_605_915_909_400_764, 9_404_934_821_893_594_140);
    assert!(tied.contains(&(n, k)) && open.contains(&(n, k)) && open.contains(&(m, l)));
    let (p, q) = (k + l, n + m);
    let radius = k * m - l * n;
    assert_eq!(q, 2 * 13_854_383_165_515_638_751);
    assert_eq!(
        radius,
        2 * 1_097_470_019_025_891_606_006_415_733_431_078_218
    );
    certify(&open, p, q, radius);
    certify(&tied, k, n, n / 2);
}

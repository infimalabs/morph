use super::*;
use std::collections::BTreeMap;

fn compare(d: u128, k: u128, n: u128, mut points: Vec<u128>) {
    points.sort_unstable();
    let mut counts = BTreeMap::new();
    for pair in points.windows(2) {
        *counts.entry(pair[1] - pair[0]).or_insert(0u128) += 1;
    }
    *counts
        .entry(d - points.last().unwrap() + points[0])
        .or_default() += 1;
    let actual: BTreeMap<_, _> = gaps(d, k, n).into_iter().filter(|&(_, c)| c != 0).collect();
    assert_eq!(actual, counts, "grid {d}, step {k}, prefix {n}");
}

#[test]
fn complete_small_grids_match_sorted_positions() {
    for bits in 1..=7 {
        let d = 1 << bits;
        for k in (1..d).step_by(2) {
            for n in 1..=d {
                compare(d, k, n, (0..n).map(|i| i * k % d).collect());
            }
        }
    }
}

#[test]
fn real_prefixes_cross_the_plastic_y_extremum() {
    let n = 131_071;
    for f in [golden, |t| plastic(t).0, |t| plastic(t).1] {
        compare(
            D,
            f(1).into(),
            n,
            (0..n).map(|i| f(i as u64).into()).collect(),
        );
    }
}

#[test]
fn golden_horizons_are_for_points_including_zero() {
    let r = report(D, golden(1).into());
    assert_eq!((r.decimal, r.phi2), (24_157_817, 5));
    assert_eq!(r.worst, (6_239_955_765, 50_920_843));
    assert_eq!(r.span, (2_971_215_074, 4_106_118_242));
    assert_eq!(gaps(D, golden(1).into(), D)[0], (1, D));
}

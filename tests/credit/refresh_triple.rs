use super::{Columns, Plan, Saved, balanced_reports, mask, notices, pair, ratio, tickets, worst};

fn check<const D: usize>(m: u32, pair_support: u64, triple_support: u64, sealed_support: u64) {
    let rows = notices::<D>(m);
    let (double, _) = pair::tapes::<D>(m, mask::<D>());
    ratio(worst(&double, |_| true), 1, pair_support);

    let mut fresh = Columns::<D, 3>::new();
    let mut sealed = Columns::<D, 3>::new();
    for &s in &rows {
        let words = tickets(s, mask::<D>());
        for &(a, aw) in &words {
            let saved = Saved { epoch: 1, word: a };
            let replayed = saved.report(1).unwrap();
            *sealed
                .entry([a, replayed, replayed])
                .or_default()
                .entry(s)
                .or_default() += aw;
            for &(b, bw) in &words {
                for &(c, cw) in &words {
                    *fresh.entry([a, b, c]).or_default().entry(s).or_default() += aw * bw * cw;
                }
            }
        }
    }
    let all_distinct = |&[a, b, c]: &[Plan<D>; 3]| a != b && a != c && b != c;
    ratio(worst(&fresh, all_distinct), 1, triple_support);
    ratio(worst(&fresh, |_| true), 1, triple_support);
    ratio(worst(&sealed, |_| true), 1, sealed_support);

    let mut balanced = Columns::<D, 3>::new();
    for (s, report) in balanced_reports::<D>(&rows, m) {
        balanced.entry([report; 3]).or_default().insert(s, 1);
    }
    let h = D + 1 - m as usize;
    assert_eq!(balanced.len(), h);
    assert_eq!(rows.len() % h, 0);
    ratio(worst(&balanced, |_| true), 1, (rows.len() / h) as u64);
}

#[test]
fn third_fresh_grant_erases_the_two_report_gain_without_reissuing() {
    check::<6>(4, 6, 3, 10);
    check::<4>(3, 2, 1, 3); // Balance already wins at three owners per notice.
    check::<7>(5, 10, 6, 15); // Another integral cutoff, with a two-report gain.
}

#[test]
fn third_report_residual_outlet_obstruction_counts_literal_notices() {
    const D: usize = 6;
    const M: u32 = 4;
    const LIMIT: usize = 5;
    let rows = notices::<D>(M);
    let pairs = notices::<D>(2);
    for (i, &pair) in pairs.iter().enumerate() {
        let (paired, singles): (Vec<_>, Vec<_>) =
            rows.iter().copied().partition(|s| s & pair == pair);
        assert_eq!(paired.len(), LIMIT + 1); // All must use both omissions below 1/5.
        for &other in &pairs[i + 1..] {
            assert!(paired.iter().any(|&s| s & other == other)); // Would use at least three.
        }
        let outsiders = mask::<D>() ^ pair;
        assert!(singles.contains(&outsiders)); // An outside outlet is mandatory.
        assert_eq!(singles.len() / (LIMIT + 1), 1); // At most one outside outlet fits.
        for outlet in notices::<D>(1)
            .into_iter()
            .filter(|&bit| bit & outsiders != 0)
        {
            let must_use_pair = singles.iter().copied().filter(|s| s & outlet == 0);
            let endpoints = must_use_pair.fold(0, |seen, s| seen | (s & pair));
            assert_eq!(endpoints, pair); // Both repeated columns have unit mass somewhere.
        }
        // The non-pair outlet consumes at least six deterministic rows. Even
        // if each paired row contributes its full unit to the two repeated
        // columns combined, those columns cannot both exceed five.
        assert!(singles.len() - (LIMIT + 1) + paired.len() <= 2 * LIMIT);
    }
}

fn choose(n: u64, k: u64) -> u64 {
    (1..=k).fold(1, |count, j| count * (n + 1 - j) / j)
}

#[test]
fn third_report_uniform_refresh_still_beats_balance_outside_the_threshold() {
    let (d, m) = (14, 8);
    let h = d - m + 1;
    let n = choose(d, m);
    assert_eq!(n % h, 0);
    let balanced = n / h;
    let worst_uniform_support = choose(d - 3, m - 3);
    assert_eq!((balanced, worst_uniform_support), (429, 462));
    assert!(worst_uniform_support > balanced);
}

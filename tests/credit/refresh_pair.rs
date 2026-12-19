use super::{Owners, Plan, balanced_tape, mask, notices, ratio, tapes, tickets, worst};
use std::collections::BTreeMap;

fn check_enough_symbols<const D: usize>() {
    for m in 2..D as u32 {
        let (fresh, sealed) = tapes::<D, 2>(m, |s| tickets(s, mask::<D>()));
        let rows = notices::<D>(m);
        let [one, two] =
            [1, 3].map(|forced| rows.iter().filter(|&&s| s & forced == forced).count() as u128);
        for ([a, b], origins) in &fresh {
            assert_eq!(origins.len() as u128, if a == b { one } else { two });
        }
        ratio(worst(&fresh, |_| true), 1, two);
        ratio(worst(&sealed, |_| true), 1, one);
        if m == 3 {
            assert!((rows.len() / (D - 2)) as u128 >= two);
        }
    }
}

#[test]
fn enough_symbols_buy_the_two_draw_gap_but_three_owner_notices_do_not() {
    check_enough_symbols::<4>();
    check_enough_symbols::<5>();
    check_enough_symbols::<6>();
    check_enough_symbols::<7>();
}

#[test]
fn binding_issues_remove_omissions_even_with_three_symbols() {
    let same = |word: &[Plan<6>; 2]| word[0] == word[1];
    // At L=2 the same ordered issues also work with just two symbols at L=0.
    for (l, repeat, mixed, sealed) in [
        (0, (1, 10), (1, 6), (1, 10)),
        (1, (4, 33), (16, 75), (1, 9)),
        (2, (12, 71), (36, 109), (2, 15)),
    ] {
        let eligible = mask::<6>() ^ ((1 << l) - 1);
        let (fresh, saved) = tapes::<6, 2>(4, |s| tickets(s, eligible));
        for [word, _] in saved.keys() {
            assert!(word[1..=l].iter().copied().eq(0..l as u8));
            assert!(word[0] < 3 && (l != 2 || word[0] < 2));
        }
        ratio(worst(&fresh, same), repeat.0, repeat.1);
        ratio(worst(&fresh, |word| !same(word)), mixed.0, mixed.1);
        ratio(worst(&saved, |_| true), sealed.0, sealed.1);
    }
    // A tight mixed column must use every compatible notice. Count the
    // rows forced by each clique avoiding the first paid owner.
    let rows = notices::<6>(4);
    for (size, count) in [(2, 6), (3, 12), (4, 15), (5, 15)] {
        for clique in notices::<6>(size).into_iter().filter(|c| c & 1 == 0) {
            let mixed = rows.iter().filter(|&&s| (s & clique).count_ones() >= 2);
            assert_eq!(mixed.count(), count);
        }
    }
    let deterministic = balanced_tape::<6, 2>(4);
    assert!(
        deterministic
            .keys()
            .flatten()
            .all(|word| word[1..3] == [0, 1])
    );
    ratio(worst(&deterministic, |_| true), 1, 5);
    assert_eq!(deterministic.len(), 3);
}

#[test]
fn literal_forced_grant_pairs_have_large_sum_of_column_maxima() {
    const ELIGIBLE: Owners = 0b111100;
    const DENOM: u64 = 4;
    let rows = notices::<6>(4);
    let forced: Vec<_> = rows
        .iter()
        .filter(|&&s| (s & ELIGIBLE).count_ones() == 2)
        .map(|&s| {
            let [(a, _), (b, _)]: [_; 2] = tickets::<6>(s, ELIGIBLE).try_into().unwrap();
            assert_ne!(a, b);
            [a, b]
        })
        .collect();
    assert_eq!(forced.len(), 6);
    // Independent integer-grid audit: vary each forced row's probability
    // from zero to one and accumulate maxima by literal ordered report pair.
    let mut minimum = u64::MAX;
    let radix = DENOM + 1;
    for mut choice in 0..radix.pow(forced.len() as u32) {
        let mut maxima = BTreeMap::<_, u64>::new();
        for reports in &forced {
            let left = choice % radix;
            choice /= radix;
            let weights = [left, DENOM - left];
            for (i, &a) in reports.iter().enumerate() {
                for (j, &b) in reports.iter().enumerate() {
                    let best = maxima.entry([a, b]).or_default();
                    *best = (*best).max(weights[i] * weights[j]);
                }
            }
        }
        minimum = minimum.min(maxima.values().sum());
    }
    assert_eq!(minimum, 3 * DENOM * DENOM);

    let three = 0b111000;
    let singleton_words: Vec<_> = rows
        .iter()
        .filter(|&&s| (s & three).count_ones() == 1)
        .flat_map(|&s| tickets::<6>(s, three))
        .map(|(word, _)| word)
        .collect();
    assert_eq!(singleton_words.len(), 3);
    assert!(singleton_words.windows(2).all(|pair| pair[0] != pair[1]));
}

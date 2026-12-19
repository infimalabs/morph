use super::{Owners, balanced_tape, mask, notices, plan, ratio, tapes, tickets, worst};

fn check<const D: usize>(m: u32, pair_support: u128, triple_support: u128, sealed_support: u128) {
    let rows = notices::<D>(m);
    let whole = |s| tickets(s, mask::<D>());
    let (double, _) = tapes::<D, 2>(m, whole);
    ratio(worst(&double, |_| true), 1, pair_support);
    let (fresh, sealed) = tapes::<D, 3>(m, whole);
    ratio(
        worst(&fresh, |&[a, b, c]| a != b && a != c && b != c),
        1,
        triple_support,
    );
    ratio(worst(&fresh, |_| true), 1, triple_support);
    ratio(worst(&sealed, |_| true), 1, sealed_support);

    let balanced = balanced_tape::<D, 3>(m);
    let h = D + 1 - m as usize;
    assert_eq!(balanced.len(), h);
    assert_eq!(rows.len() % h, 0);
    ratio(worst(&balanced, |_| true), 1, (rows.len() / h) as u128);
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

#[test]
fn rounded_refresh_needs_a_fixed_deadline() {
    const D: usize = 7;
    const M: u32 = 4;
    const AB: Owners = 0b0011;
    const CD: Owners = 0b1100;
    const BEFG: Owners = 0b1110010;
    let rows = notices::<D>(M);
    let mixed = |s| s & AB == AB && s != (AB | CD);
    let exceptional = *rows.iter().find(|&&s| mixed(s)).unwrap();
    let split = rows.into_iter().filter(|&s| s & CD == CD).nth(4).unwrap();
    let law = |denom: u128, light: u128| {
        move |s| {
            let report = |j| plan(s, if j < 2 { AB } else { CD }, u8::from(j >= 2), j);
            if mixed(s) {
                let a = if s == exceptional { denom - 1 } else { light };
                return vec![(report(0), a), (report(1), denom - a)];
            }
            let j = match s & CD {
                _ if s == BEFG => 1,
                hit if s & AB == 1 && hit != CD => 0,
                CD if s <= split => 2,
                CD => 3,
                hit => hit.trailing_zeros() as usize,
            };
            vec![(report(j), denom)]
        }
    };
    let old = law(1 << 17, 1 << 12); // epsilon = 1/32, delta = 2^-17
    let next = law(1 << 23, 1 << 18);
    let (three, _) = tapes::<D, 3>(M, old);
    let (extended, sealed) = tapes::<D, 4>(M, old);
    let (four, _) = tapes::<D, 4>(M, next);
    let below = |mass: &std::collections::BTreeMap<Owners, u128>| {
        8 * mass.values().max().unwrap() < mass.values().sum::<u128>()
    };
    assert!(three.values().all(below) && sealed.values().all(below));
    assert!(extended.keys().eq(four.keys()));
    assert!(four.values().all(below));
    let a = plan(exceptional, AB, 0, 0);
    let overdue = &extended[&[a; 4]];
    assert!(8 * overdue.values().max().unwrap() > overdue.values().sum::<u128>());
    assert_eq!(overdue.len(), 16);
    ratio(worst(&balanced_tape::<D, 4>(M), |_| true), 1, 8);
    let (uniform, _) = tapes::<D, 3>(M, |s| tickets(s, mask::<D>()));
    ratio(worst(&uniform, |_| true), 1, 4);
}

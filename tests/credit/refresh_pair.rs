use super::{BTreeMap, Owners, Plan, Saved, balanced, notices, plan};

type Columns<const D: usize> = BTreeMap<[Plan<D>; 2], BTreeMap<Owners, u64>>;

fn tickets<const D: usize>(s: Owners, eligible: Owners) -> Vec<(Plan<D>, u64)> {
    let m = s.count_ones();
    let width = D - m as usize;
    let total = (1..=m).map(u64::from).product::<u64>();
    let weight = total / u64::from((s & eligible).count_ones());
    let mut words = Vec::new();
    let mut ungrouped = eligible;
    for symbol in 0.. {
        if ungrouped == 0 {
            return words;
        }
        let mut group = 0;
        for _ in 0..width {
            let next = ungrouped & ungrouped.wrapping_neg();
            group |= next;
            ungrouped ^= next;
        }
        for j in (0..D).filter(|&j| s & group & (1 << j) != 0) {
            words.push((plan::<D>(s, group, symbol, j), weight));
        }
    }
    unreachable!()
}

fn tapes<const D: usize>(m: u32, eligible: Owners) -> (Columns<D>, Columns<D>) {
    let mut fresh = Columns::<D>::new();
    let mut sealed = Columns::<D>::new();
    for s in notices::<D>(m) {
        let words = tickets(s, eligible);
        for &(a, aw) in &words {
            let saved = Saved { epoch: 1, word: a };
            *sealed
                .entry([a, saved.report(1).unwrap()])
                .or_default()
                .entry(s)
                .or_default() += aw;
            for &(b, bw) in &words {
                *fresh.entry([a, b]).or_default().entry(s).or_default() += aw * bw;
            }
        }
    }
    (fresh, sealed)
}

fn worst<const D: usize>(cols: &Columns<D>, include: impl Fn(&[Plan<D>; 2]) -> bool) -> (u64, u64) {
    cols.iter()
        .filter(|(word, _)| include(word))
        .map(|(_, weights)| {
            (
                *weights.values().max().unwrap(),
                weights.values().sum::<u64>(),
            )
        })
        .max_by(|&(n, d), &(m, e)| (n * e).cmp(&(m * d)))
        .unwrap()
}

fn ratio((numer, denom): (u64, u64), n: u64, d: u64) {
    assert_eq!(numer * d, denom * n, "{numer}/{denom} != {n}/{d}");
}

fn check_enough_symbols<const D: usize>() {
    for m in 2..D as u32 {
        let (fresh, sealed) = tapes::<D>(m, (1 << D) - 1);
        let repeated = fresh.iter().find(|(word, _)| word[0] == word[1]).unwrap().1;
        let mixed = fresh.iter().find(|(word, _)| word[0] != word[1]).unwrap().1;
        let containing = |forced: Owners| {
            notices::<D>(m)
                .iter()
                .filter(|&&s| s & forced == forced)
                .count() as u64
        };
        assert_eq!(repeated.len() as u64, containing(1));
        assert_eq!(mixed.len() as u64, containing(3));
        ratio(worst(&fresh, |_| true), 1, containing(3));
        ratio(worst(&sealed, |_| true), 1, containing(1));
        if m == 3 {
            assert!((notices::<D>(m).len() / (D - 2)) as u64 >= containing(3));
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
fn two_symbols_cannot_match_the_three_symbol_fresh_grant_at_six_choose_four() {
    const D: usize = 6;
    const M: u32 = 4;
    const TWO_GROUPS: Owners = 0b001111;
    const THREE_GROUPS: Owners = 0b111111;
    let same = |word: &[Plan<D>; 2]| word[0] == word[1];
    let (limited, limited_sealed) = tapes::<D>(M, TWO_GROUPS);
    let (full, full_sealed) = tapes::<D>(M, THREE_GROUPS);
    ratio(worst(&limited, &same), 12, 71);
    ratio(worst(&limited, |word| !same(word)), 36, 109);
    ratio(worst(&limited_sealed, |_| true), 2, 15);
    ratio(worst(&full, &same), 1, 10);
    ratio(worst(&full, |word| !same(word)), 1, 6);
    ratio(worst(&full_sealed, |_| true), 1, 10);

    let rows = notices::<D>(M);
    let mut deterministic = Columns::<D>::new();
    for (&s, j) in rows.iter().zip(balanced(&rows, 3)) {
        let report = plan(s, if j == 2 { 0b100 } else { 0b011 }, u8::from(j == 2), j);
        deterministic.entry([report; 2]).or_default().insert(s, 1);
    }
    ratio(worst(&deterministic, |_| true), 1, 5);
    assert_eq!(deterministic.len(), 3);
}

#[test]
fn literal_forced_grant_pairs_have_large_sum_of_column_maxima() {
    const ELIGIBLE: Owners = 0b001111;
    const DENOM: u64 = 4;
    let rows = notices::<6>(4);
    let mut forced = Vec::new();
    for (i, &s) in rows.iter().enumerate() {
        let pair = s & ELIGIBLE;
        if pair.count_ones() != 2 {
            continue;
        }
        let legal: Vec<_> = tickets::<6>(s, ELIGIBLE)
            .into_iter()
            .map(|(p, _)| p)
            .collect();
        assert_eq!(legal.len(), 2);
        assert_ne!(legal[0], legal[1], "notice {i}");
        forced.push(legal);
    }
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

    let three = 0b000111;
    let singleton_words: Vec<_> = rows
        .iter()
        .filter(|&&s| (s & three).count_ones() == 1)
        .flat_map(|&s| tickets::<6>(s, three))
        .map(|(word, _)| word)
        .collect();
    assert_eq!(singleton_words.len(), 3);
    assert!(singleton_words.windows(2).all(|pair| pair[0] != pair[1]));
}

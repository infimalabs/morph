//! A bound on distinct new cuts per original cell, not outstanding requests.
use super::tests::literal_words;

type Support = u16;
const DOMAIN: u8 = 12;
const OUTER: Support = 0b1100_0000_0011;
const INNER: Support = ((1 << DOMAIN) - 1) ^ OUTER;
const CELL: [u8; 2] = [2, 10];

fn below(cut: u8) -> Support {
    (1 << cut) - 1
}

fn totals(support: Support) -> impl DoubleEndedIterator<Item = u8> + Clone {
    (0..DOMAIN).filter(move |&sum| support & (1 << sum) != 0)
}

fn ends(support: Support, removals: usize, floor: usize) -> Support {
    let count = removals + floor;
    totals(support)
        .take(count)
        .chain(totals(support).rev().take(count))
        .fold(0, |kept, sum| kept | 1 << sum)
}

fn summarize(support: Support, menu: Support, removals: usize, floor: usize) -> Support {
    cells(support, menu).fold(0, |kept, cell| kept | ends(cell, removals, floor))
}

fn cells(support: Support, cuts: Support) -> impl Iterator<Item = Support> {
    totals(cuts).chain([DOMAIN]).scan(0, move |lo, hi| {
        let cell = support & (below(hi) ^ below(*lo));
        *lo = hi;
        Some(cell)
    })
}

fn admits(summary: Support, removed: Support, cuts: Support, floor: usize) -> bool {
    let survivors = summary & !removed;
    survivors != 0
        && cells(survivors, cuts).all(|cell| cell == 0 || cell.count_ones() as usize >= floor)
}

fn subsets(support: Support) -> impl Iterator<Item = Support> {
    std::iter::successors(Some(support), move |&m| (m != 0).then(|| (m - 1) & support))
}

fn literal(support: Support, cuts: Support, floor: usize) -> bool {
    literal_words(support, totals(cuts), floor)
}

fn profile(support: Support, d: usize, k: usize) -> [Support; 2] {
    [false, true].map(|high| {
        let sums = totals(support);
        let at = |rank| {
            if high {
                sums.clone().rev().nth(rank)
            } else {
                sums.clone().nth(rank)
            }
        };
        (0..=d)
            .chain(k - 1..k + d)
            .filter_map(at)
            .fold(0, |mask, sum| mask | 1 << sum)
    })
}

const MENU: Support = (1 << CELL[0]) | (1 << CELL[1]);

#[test]
fn meter_release_late_one_cut_after_certified_removals() {
    let domain: Support = (1 << 6) - 1;
    let menu = (1 << 2) | (1 << 5);
    for support in subsets(domain) {
        for limit in 0..=2 {
            let summary = summarize(support, menu, limit, 2);
            for removed in subsets(support).filter(|m| m.count_ones() as usize <= limit) {
                for fixed in subsets(menu) {
                    for cut in 0..=6 {
                        let cuts = fixed | 1 << cut;
                        assert_eq!(
                            admits(summary, removed, cuts, 2),
                            literal(support ^ removed, cuts, 2)
                        );
                    }
                }
            }
        }
    }

    // Both original cells can split, in either order. A second interior
    // cut in the first cell instead separates a singleton.
    let opening = 0b0011_1101_1111;
    let removed = 1 << 4;
    let summary = summarize(opening, 1 << 6, 1, 2);
    for cuts in [[6, 2, 8], [6, 8, 2], [6, 2, 3]] {
        let mask = cuts.into_iter().fold(0, |mask, cut| mask | 1 << cut);
        let expected = cuts[2] != 3;
        assert_eq!(
            literal_words(opening ^ removed, cuts.into_iter(), 2),
            expected
        );
        assert_eq!(admits(summary, removed, mask, 2), expected);
    }
}

#[test]
fn meter_release_late_one_cut_identifies_ends_but_not_the_middle() {
    for k in [2, 3] {
        for d in 0..=2 {
            let roomy = || subsets(INNER).filter(|s| s.count_ones() as usize >= d + 2 * k);
            for a in roomy() {
                for b in roomy().filter(|&b| b < a) {
                    let same = subsets(a & b)
                        .filter(|m| m.count_ones() as usize <= d)
                        .all(|r| {
                            (CELL[0]..=CELL[1]).all(|cut| {
                                literal(a ^ r, 1 << cut, k) == literal(b ^ r, 1 << cut, k)
                            })
                        });
                    assert_eq!(profile(a, d, k) == profile(b, d, k), same);
                }
            }
        }
    }
    let [a, b] = [3, 4].map(|x| 0b11_1100_0100 | 1 << x);
    assert_eq!(profile(a, 0, 3), profile(b, 0, 3));
    for cut in CELL[0]..=CELL[1] {
        assert_eq!(literal(a, 1 << cut, 3), literal(b, 1 << cut, 3));
    }
    assert!(literal(a | 1, 1 << 4, 3));
    assert!(!literal(b | 1, 1 << 4, 3));

    let [a, b] = [3, 5].map(|x| (1 << 2) | (1 << x) | (1 << 6));
    assert_ne!(ends(a, 0, 2), ends(b, 0, 2));
    for cut in CELL[0]..=CELL[1] {
        for cell in [a, b] {
            assert_eq!(
                !literal(cell | OUTER, MENU | 1 << cut, 2),
                (3..=6).contains(&cut)
            );
        }
    }
}

#[test]
fn meter_release_late_two_adjacent_cuts_recover_the_membership_vector() {
    for inner in subsets(INNER) {
        let opening = inner | OUTER;
        let mut recovered = 0;
        for z in CELL[0]..CELL[1] {
            assert!(literal(opening, 1 << z, 2));
            assert!(literal(opening, 1 << (z + 1), 2));
            let queued = literal(opening, 1 << z | 1 << (z + 1), 2);
            assert_eq!(queued, literal(opening & !below(z), 1 << (z + 1), 2));
            if !queued {
                recovered |= 1 << z;
            }
        }
        assert_eq!(recovered, inner);
    }
}

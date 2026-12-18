//! One undeclared cut per continuation, not one outstanding request at a time.

type Support = u16;
const FLOOR: u32 = 2;
const DOMAIN: u8 = 12;
const OUTER: Support = 0b1100_0000_0011;
const INNER: Support = ((1 << DOMAIN) - 1) ^ OUTER;
const CELL: [u8; 2] = [2, 10];

fn below(cut: u8) -> Support {
    (1 << cut) - 1
}

fn extremum(support: Support, high: bool) -> Support {
    if high {
        1 << (Support::BITS - 1 - support.leading_zeros())
    } else {
        support & support.wrapping_neg()
    }
}

fn ends(support: Support, removals: u32) -> Support {
    let mut kept = 0;
    for high in [false, true] {
        let mut side = support;
        for _ in 0..(removals + FLOOR).min(support.count_ones()) {
            let bit = extremum(side, high);
            kept |= bit;
            side ^= bit;
        }
    }
    kept
}

fn summarize(support: Support, menu: &[u8], removals: u32) -> Support {
    cells(support, menu).fold(0, |kept, cell| kept | ends(cell, removals))
}

fn cells(support: Support, cuts: &[u8]) -> impl Iterator<Item = Support> {
    cuts.iter().copied().chain([DOMAIN]).scan(0, move |lo, hi| {
        let cell = support & (below(hi) ^ below(*lo));
        *lo = hi;
        Some(cell)
    })
}

fn admits(summary: Support, removed: Support, fixed: &[u8], late: u8) -> bool {
    cells(summary & !removed, fixed).all(|cell| {
        [cell & below(late), cell & !below(late)]
            .into_iter()
            .all(|side| side.count_ones() != 1)
    })
}

// Independent referee: compare the exact Boolean reply vector for each
// distinct total with every other possible total, not with retained endpoints.
fn literal(support: Support, fixed: &[u8], extra: u8) -> bool {
    let records = || (0..DOMAIN).filter(|&sum| support & (1 << sum) != 0);
    records().all(|sum| {
        records()
            .filter(|&other| {
                fixed
                    .iter()
                    .copied()
                    .chain([extra])
                    .all(|cut| (sum >= cut) == (other >= cut))
            })
            .count() as u32
            >= FLOOR
    })
}

fn subsets(support: Support) -> impl Iterator<Item = Support> {
    std::iter::successors(Some(support), move |&m| (m != 0).then(|| (m - 1) & support))
}

// At the first differing order statistic j, delete the common j-2
// predecessors. Hold the most recent predecessor back to expose a pair.
fn separating_removals(a: Support, b: Support, limit: u32) -> Option<Support> {
    for high in [false, true] {
        let (mut a, mut b) = (a, b);
        let (mut removed, mut previous) = (0, 0);
        for _ in 0..limit + FLOOR {
            let (x, y) = (extremum(a, high), extremum(b, high));
            if x != y {
                return Some(removed);
            }
            removed |= previous;
            previous = x;
            a ^= x;
            b ^= y;
        }
    }
    None
}

#[test]
fn meter_release_late_one_cut_after_certified_removals() {
    let domain: Support = (1 << 6) - 1;
    let menu = [2, 5];
    for support in subsets(domain) {
        for limit in 0..=2 {
            let summary = summarize(support, &menu, limit);
            for removed in subsets(support).filter(|m| m.count_ones() <= limit) {
                for fixed in [&[][..], &menu[..1], &menu[1..], &menu] {
                    for cut in 0..=6 {
                        assert_eq!(
                            admits(summary, removed, fixed, cut),
                            literal(support ^ removed, fixed, cut),
                            "support={support:b} fixed={fixed:?} cut={cut} removed={removed:b}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn meter_release_late_one_cut_identifies_ends_but_not_the_middle() {
    for limit in 0..=2 {
        let roomy = || subsets(INNER).filter(|s| s.count_ones() >= limit + 4);
        for a in roomy() {
            for b in roomy() {
                let a_end = ends(a, limit);
                let b_end = ends(b, limit);
                if let Some(removed) = separating_removals(a, b, limit) {
                    assert_ne!(a_end, b_end);
                    assert!(removed.count_ones() <= limit && removed & !(a & b) == 0);
                    assert!((CELL[0]..=CELL[1]).any(|cut| {
                        literal((a ^ removed) | OUTER, &CELL, cut)
                            != literal((b ^ removed) | OUTER, &CELL, cut)
                    }));
                } else {
                    assert_eq!(a_end, b_end);
                    for removed in subsets(a & b).filter(|m| m.count_ones() <= limit) {
                        for cut in CELL[0]..=CELL[1] {
                            assert_eq!(
                                literal((a ^ removed) | OUTER, &CELL, cut),
                                literal((b ^ removed) | OUTER, &CELL, cut)
                            );
                        }
                    }
                }
            }
        }
    }
    let a = (1 << 2) | (1 << 3) | (1 << 6);
    let b = (1 << 2) | (1 << 5) | (1 << 6);
    assert_ne!(ends(a, 0), ends(b, 0));
    for cut in CELL[0]..=CELL[1] {
        let refused = (3..=6).contains(&cut);
        assert_eq!(!literal(a | OUTER, &CELL, cut), refused);
        assert_eq!(!literal(b | OUTER, &CELL, cut), refused);
    }
}

#[test]
fn meter_release_late_two_adjacent_cuts_recover_the_membership_vector() {
    for inner in subsets(INNER) {
        let opening = inner | OUTER;
        let mut recovered = 0;
        for z in CELL[0]..CELL[1] {
            assert!(literal(opening, &[], z));
            assert!(literal(opening, &[], z + 1));
            let queued = literal(opening, &[z], z + 1);
            // With only one outstanding cut, the first high reply can
            // arrive before a second request. Its committed split remains.
            let above: Support = (z..DOMAIN).map(|x| opening & (1 << x)).sum();
            assert_eq!(queued, literal(above, &[], z + 1));
            if !queued {
                recovered |= 1 << z;
            }
        }
        assert_eq!(recovered, inner);
    }
}

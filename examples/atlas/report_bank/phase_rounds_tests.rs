//! Two coordinates, with a bit per source in each issue mask.
use super::*;

type Wave = [u8; 2];

fn subsets(mask: u8) -> impl Iterator<Item = u8> {
    std::iter::successors(Some(mask), move |&s| (s != 0).then(|| (s - 1) & mask))
}

fn source_mask(n: u32) -> u8 {
    (1 << n) - 1
}

fn opening_orders(n: u32) -> impl Iterator<Item = Wave> {
    (0..=n).flat_map(move |both| {
        (0..=n - both).flat_map(move |x| {
            (0..=n - both - x).map(move |y| {
                let common = source_mask(both);
                [
                    source_mask(both + x),
                    common | (source_mask(y) << (both + x)),
                ]
            })
        })
    })
}

fn count(wave: Wave) -> u32 {
    wave.into_iter().map(u8::count_ones).sum()
}

fn excluding(menu: u8, first: Wave) -> Wave {
    first.map(|row| menu & !row)
}

fn replies(wave: Wave) -> impl Iterator<Item = Wave> {
    subsets(wave[0]).flat_map(move |x| subsets(wave[1]).map(move |y| [x, y]))
}

fn observed(truth: u8, wave: Wave) -> Wave {
    std::array::from_fn(|axis| {
        if truth & (1 << axis) == 0 {
            0
        } else {
            wave[axis]
        }
    })
}

fn forced_bad(wave: Wave, answers: Wave, truth: u8) -> u8 {
    let predicts = observed(truth, wave);
    (answers[0] ^ predicts[0]) | (answers[1] ^ predicts[1])
}

// For each axis, the two pairs of opposite parities that differ in that bit.
// The mask contains fresh separating sources, and the count is their minimum.
fn demands(first: Wave, answers: Wave, faults: u32) -> Option<[[(u8, u32); 2]; 2]> {
    let bad = [0, 1, 2, 3].map(|v| forced_bad(first, answers, v));
    if bad.iter().all(|b| b.count_ones() > faults) {
        return None;
    }
    let pair = |i: usize, j: usize| {
        let (left, right) = (bad[i].count_ones(), bad[j].count_ones());
        if left > faults || right > faults {
            (0, 0)
        } else {
            (!(bad[i] | bad[j]), (faults - left) + (faults - right) + 1)
        }
    };
    Some([[pair(0, 1), pair(2, 3)], [pair(0, 2), pair(1, 3)]])
}

fn buy_axis(available: u8, rules: [(u8, u32); 2]) -> Option<u8> {
    subsets(available)
        .filter(|&order| {
            rules
                .iter()
                .all(|&(fresh, need)| (order & fresh).count_ones() >= need)
        })
        .min_by_key(|order| order.count_ones())
}

fn second_order(menu: u8, first: Wave, rules: [[(u8, u32); 2]; 2]) -> Option<Wave> {
    let spare = excluding(menu, first);
    Some([buy_axis(spare[0], rules[0])?, buy_axis(spare[1], rules[1])?])
}

fn meets_bound(menu: u8, faults: u32, first: Wave, bound: u32) -> bool {
    count(first) <= bound
        && replies(first).all(|answers| {
            demands(first, answers, faults).is_none_or(|rules| {
                second_order(menu, first, rules)
                    .is_some_and(|last| count(first) + count(last) <= bound)
            })
        })
}

fn staggered_opening(faults: u32) -> Wave {
    let x = source_mask(faults + 1);
    [x, source_mask(2 * faults + 1) & !x]
}

fn majority_sources(bought: u8, ones: u8) -> u8 {
    let zeros = bought & !ones;
    if ones.count_ones() > zeros.count_ones() {
        ones
    } else {
        zeros
    }
}

fn keep(mut sources: u8, count: u32) -> u8 {
    while sources.count_ones() > count {
        sources &= sources - 1;
    }
    sources
}

fn staggered_follow(first: Wave, answers: Wave) -> Wave {
    let x = majority_sources(first[0], answers[0]);
    let y = majority_sources(first[1], answers[1]);
    let t = first[1].count_ones();
    let v = (first[0] & !x).count_ones();
    let u = (first[1] & !y).count_ones();
    if v > u {
        [keep(y, t - 2 * u), 0]
    } else {
        [0, keep(x, t + 1 - 2 * v)]
    }
}

#[test]
fn phase_purchase_opening_search_finds_the_sequential_bound() {
    for (faults, shapes, optimum, complete) in [(2, 56, 8, 8), (3, 120, 11, 12)] {
        let sources = 2 * faults + 1;
        let menu = source_mask(sources);
        let primary = source_mask(faults + 1);
        let staggered = staggered_opening(faults);
        assert_eq!(opening_orders(sources).count(), shapes);
        assert!(!opening_orders(sources).any(|order| meets_bound(
            menu,
            faults,
            order,
            optimum - 1
        )));
        assert!(meets_bound(menu, faults, [primary; 2], complete));
        assert!(!meets_bound(menu, faults, [primary; 2], complete - 1));
        assert!(meets_bound(menu, faults, staggered, optimum));
    }
}

// Literal referee for selected first transcripts: fix the faulty subset and
// enumerate delivered future bits; no pair thresholds or majority rule.
fn literal_suffices(faults: u32, first: Wave, prefix: Wave, second: Wave) -> bool {
    let menu = source_mask(2 * faults + 1);
    replies(second).all(|suffix| {
        let mut products = 0;
        for truth in 0_u8..4 {
            let fits = subsets(menu)
                .filter(|bad| bad.count_ones() <= faults)
                .any(|bad| {
                    let honest = !bad;
                    let orders = [first[0] | second[0], first[1] | second[1]];
                    let expected = observed(truth, orders);
                    (0..2).all(|i| ((prefix[i] | suffix[i]) ^ expected[i]) & honest == 0)
                });
            if fits {
                products |= 1 << (truth.count_ones() % 2);
            }
        }
        products != 0b11
    })
}

#[test]
fn phase_purchase_exact_disputed_followups_match_literal_fault_assignments() {
    for (faults, expected) in [(2, 2), (3, 4)] {
        let menu = source_mask(2 * faults + 1);
        let first = [source_mask(faults + 1); 2];
        // 00, 10, 01 at t=2; move the two single flips to the last two
        // sources so t=3 has 00, 00, 10, 01.
        let prefix = [1 << (faults - 1), 1 << faults];
        let rules = demands(first, prefix, faults).unwrap();
        let winner = second_order(menu, first, rules).unwrap();
        let literal = replies(excluding(menu, first))
            .filter(|&last| literal_suffices(faults, first, prefix, last))
            .map(count)
            .min();
        assert_eq!(literal, Some(expected));
        assert_eq!(count(winner), expected);
        assert!(literal_suffices(faults, first, prefix, winner));
    }
}

#[test]
fn phase_purchase_staggered_policy_survives_every_fixed_fault_assignment() {
    for faults in 0..=3 {
        let first = staggered_opening(faults);
        let spare = excluding(source_mask(2 * faults + 1), first);
        for prefix in replies(first) {
            let second = staggered_follow(first, prefix);
            assert_eq!(second[0] & !spare[0], 0);
            assert_eq!(second[1] & !spare[1], 0);
            assert!(count(first) + count(second) <= 3 * faults + 2);
            assert!(literal_suffices(faults, first, prefix, second));
        }
    }
}

fn record(run: &mut Run, wave: Wave, tape: Wave, turn: u8) {
    for (axis, mask) in wave.into_iter().enumerate() {
        let axis = axis as u8;
        for source in 0..u8::BITS as u8 {
            let bit = 1 << source;
            if mask & bit != 0 {
                run.log.push(Receipt {
                    frame: [
                        METER,
                        EPOCH,
                        axis * u8::BITS as u8 + source,
                        source,
                        axis,
                        axis + 1,
                        u8::from(tape[usize::from(axis)] & bit != 0),
                    ],
                    ordered: turn,
                    release: Some(turn + 1),
                });
            }
        }
    }
}

fn opening_reply(run: &Run) -> Wave {
    let mut received = [0; 2];
    for &[_, _, _, source, axis, _, sign] in run.delivered(ISSUE + 1) {
        received[usize::from(axis)] |= sign << source;
    }
    received
}

fn replay(faults: u32, first: Wave, tape: Wave, follow: impl FnOnce(Wave) -> Wave) -> Run {
    let mut run = Run::default();
    record(&mut run, first, tape, ISSUE);
    let wave = follow(opening_reply(&run));
    record(&mut run, wave, tape, ISSUE + 1);
    run.issue_at(CLOSE, faults);
    run
}

#[test]
fn phase_purchase_followup_uses_received_stamps_before_the_issue_turn() {
    for faults in [2, 3] {
        let first = staggered_opening(faults);
        let menu = [source_mask(2 * faults + 1); 2];
        let follow = |received| staggered_follow(first, received);
        let clean = replay(faults, first, observed(1, menu), follow);
        let clean_count = (3 * faults + 2) as usize;
        assert_eq!(clean.issued, Some((CLOSE, 1)));
        assert_eq!(
            clean.bill(),
            (clean_count, clean_count * 7, clean_count as u32 * 9)
        );
        let mut disputed = [1, 1 << (faults + 1)]; // true 00
        if faults == 3 {
            // Spend the last fault on the first purchased fresh y. Then
            // delaying the other fresh y leaves 01 possible as well.
            disputed[1] |= 1 << follow(disputed)[1].trailing_zeros();
        }
        let mut run = replay(faults, first, disputed, follow);
        let disputed_count = (3 * faults) as usize;
        assert_eq!(run.issued, Some((CLOSE, 0)));
        assert_eq!(run.product(ISSUE + 1, faults), None);
        assert_eq!(
            run.bill(),
            (
                disputed_count,
                disputed_count * 7,
                disputed_count as u32 * 9
            )
        );
        let last = run.log.last_mut().unwrap();
        assert_eq!((last.ordered, last.release), (ISSUE + 1, Some(CLOSE - 1)));
        // Delay an indispensable receipt beyond the only issue slot.
        last.release = Some(CLOSE + 1);
        run.issue_at(CLOSE, faults);
        assert_eq!(run.issued, None);
        assert_eq!(run.product(CLOSE + 1, faults), Some(0));
    }

    // Both coordinates each contain one zero and one one. Swapping the y
    // reports between A and B changes the only legal product, not the counts.
    let order = [source_mask(2); 2];
    let mut same = Run::default();
    let mut crossed = Run::default();
    record(&mut same, order, [0b01, 0b01], ISSUE);
    record(&mut crossed, order, [0b01, 0b10], ISSUE);
    same.issue_at(CLOSE, 1);
    crossed.issue_at(CLOSE, 1);
    assert_eq!(same.issued, Some((CLOSE, 0)));
    assert_eq!(crossed.issued, Some((CLOSE, 1)));
}

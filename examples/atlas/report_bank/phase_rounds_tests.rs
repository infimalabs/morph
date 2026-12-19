//! One bit per source in each coordinate's issue mask.
use super::*;

#[path = "phase_three_tests.rs"]
mod three;

type Order<const D: usize> = [u32; D];
type Wave = Order<2>;

fn subsets(mask: u32) -> impl Iterator<Item = u32> {
    std::iter::successors(Some(mask), move |&s| (s != 0).then(|| (s - 1) & mask))
}

fn source_mask(n: u32) -> u32 {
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

fn count<const D: usize>(wave: Order<D>) -> u32 {
    wave.into_iter().map(u32::count_ones).sum()
}

fn excluding<const D: usize>(menu: u32, first: Order<D>) -> Order<D> {
    first.map(|row| menu & !row)
}

fn replies<const D: usize>(wave: Order<D>) -> impl Iterator<Item = Order<D>> {
    std::iter::successors(Some(wave), move |answer| {
        let mut next = *answer;
        let i = next.iter().position(|&row| row != 0)?;
        next[..i].copy_from_slice(&wave[..i]);
        next[i] = (next[i] - 1) & wave[i];
        Some(next)
    })
}

fn observed<const D: usize>(truth: u8, wave: Order<D>) -> Order<D> {
    std::array::from_fn(|axis| {
        if truth & (1 << axis) == 0 {
            0
        } else {
            wave[axis]
        }
    })
}

fn forced_bad<const D: usize>(wave: Order<D>, answers: Order<D>, truth: u8) -> u32 {
    let predicts = observed(truth, wave);
    (0..D).fold(0, |bad, i| bad | (answers[i] ^ predicts[i]))
}

// A supplier outside both blame sets can spend one residual fault, even
// if it sells multiple differing signs. Dead pairs impose no obligation.
fn demand(a: u32, b: u32, faults: u32) -> (u32, u32) {
    let (left, right) = (a.count_ones(), b.count_ones());
    if left > faults || right > faults {
        (0, 0)
    } else {
        (!(a | b), (faults - left) + (faults - right) + 1)
    }
}

fn covers((fresh, need): (u32, u32), sources: u32, erasures: u32) -> bool {
    need == 0 || (sources & fresh).count_ones() >= need + erasures
}

// For each axis, the two pairs of opposite parities that differ in that bit.
// The mask contains fresh separating sources, and the count is their minimum.
fn demands(first: Wave, answers: Wave, faults: u32) -> Option<[[(u32, u32); 2]; 2]> {
    let bad = [0, 1, 2, 3].map(|v| forced_bad(first, answers, v));
    if bad.iter().all(|b| b.count_ones() > faults) {
        return None;
    }
    let pair = |i: usize, j: usize| demand(bad[i], bad[j], faults);
    Some([[pair(0, 1), pair(2, 3)], [pair(0, 2), pair(1, 3)]])
}

fn buy_axis<const N: usize>(available: u32, rules: [(u32, u32); N]) -> Option<u32> {
    let mut live = rules.into_iter().filter(|&(_, need)| need != 0);
    let Some((fresh, need)) = live.next() else {
        return Some(0);
    };
    if live.next().is_none() {
        let sites = fresh & available;
        return (sites.count_ones() >= need).then(|| keep(sites, need));
    }
    subsets(available)
        .filter(|&order| rules.iter().all(|&rule| covers(rule, order, 0)))
        .min_by_key(|order| order.count_ones())
}

fn second_order(menu: u32, first: Wave, rules: [[(u32, u32); 2]; 2]) -> Option<Wave> {
    let spare = excluding(menu, first);
    Some([buy_axis(spare[0], rules[0])?, buy_axis(spare[1], rules[1])?])
}

fn meets_bound(menu: u32, faults: u32, first: Wave, bound: u32) -> bool {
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

fn majority_sources(bought: u32, ones: u32) -> u32 {
    let zeros = bought & !ones;
    if ones.count_ones() > zeros.count_ones() {
        ones
    } else {
        zeros
    }
}

fn keep(mut sources: u32, count: u32) -> u32 {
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
fn literal_suffices<const D: usize>(
    faults: u32,
    first: Order<D>,
    prefix: Order<D>,
    second: Order<D>,
) -> bool {
    let menu = source_mask(2 * faults + 1);
    let orders: Order<D> = std::array::from_fn(|i| first[i] | second[i]);
    replies(second).all(|suffix| {
        let mut products = 0;
        for truth in 0_u8..1 << D {
            let expected = observed(truth, orders);
            let fits = subsets(menu)
                .filter(|bad| bad.count_ones() <= faults)
                .any(|bad| {
                    let honest = !bad;
                    (0..D).all(|i| ((prefix[i] | suffix[i]) ^ expected[i]) & honest == 0)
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
fn phase_purchase_bind_before_one_erasure_costs_an_extra_supplier() {
    // y = 011 forces A bad for both x values. Exhaust every physical x
    // order and every possible missing supplier, not just the cheapest.
    let first = [0, 0b111];
    let prefix = [0, 0b110];
    let rules = demands(first, prefix, 1).unwrap()[0];
    let wins = |order: u32, lost: u32| literal_suffices(1, first, prefix, [order & !lost, 0]);
    for order in subsets(first[1]) {
        for k in 0..=1 {
            let literal = subsets(first[1])
                .filter(|lost| lost.count_ones() <= k)
                .all(|lost| wins(order, lost));
            assert_eq!(rules.iter().all(|&r| covers(r, order, k)), literal);
            assert_eq!(literal, (order & 0b110).count_ones() > k);
        }
    }
    for lost in [0b010, 0b100] {
        for blind in [false, true] {
            let order = if blind { 0b110 } else { 0b110 ^ lost };
            let mut run = Run::default();
            record(&mut run, first, prefix, ISSUE);
            record(&mut run, [order, 0], [0; 2], ISSUE + 1);
            for receipt in &mut run.log {
                if receipt.ordered == ISSUE + 1 && lost & (1 << receipt.frame[3]) != 0 {
                    receipt.release = None;
                }
            }
            run.issue_at(2, CLOSE, 1);
            assert_eq!(run.issued, Some((CLOSE, 1)));
            assert_eq!(run.bill(), if blind { (5, 35, 45) } else { (4, 28, 36) });
        }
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

// Stamped replays use the original 16 source slots per sign. The wider
// masks above also cover the unstamped, larger-budget sweeps.
fn record<const D: usize>(run: &mut Run, wave: Order<D>, tape: Order<D>, turn: u8) {
    for (axis, mask) in wave.into_iter().enumerate() {
        for source in 0..u16::BITS {
            let bit = 1 << source;
            if mask & bit != 0 {
                let id = axis * u16::BITS as usize + source as usize;
                let value = u8::from(tape[axis] & bit != 0);
                let frame = Meter::stamp(EPOCH, id, source as u8, (axis, axis + 1), value);
                run.record(frame, turn, Some(turn + 1));
            }
        }
    }
}

fn opening_reply<const D: usize>(run: &Run) -> Order<D> {
    reply_by(run, ISSUE + 1)
}

fn reply_by<const D: usize>(run: &Run, by: u8) -> Order<D> {
    let mut received = [0; D];
    for &[_, _, _, source, axis, _, sign] in run.delivered(by) {
        received[usize::from(axis)] |= u32::from(sign) << source;
    }
    received
}

fn replay(faults: u32, first: Wave, tape: Wave, follow: impl FnOnce(Wave) -> Wave) -> Run {
    let mut run = Run::default();
    record(&mut run, first, tape, ISSUE);
    let wave = follow(opening_reply(&run));
    record(&mut run, wave, tape, ISSUE + 1);
    run.issue_at(2, CLOSE, faults);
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
        assert_eq!(run.product(2, ISSUE + 1, faults), None);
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
        run.issue_at(2, CLOSE, faults);
        assert_eq!(run.issued, None);
        assert_eq!(run.product(2, CLOSE + 1, faults), Some(0));
    }

    // Both coordinates each contain one zero and one one. Swapping the y
    // reports between A and B changes the only legal product, not the counts.
    let order = [source_mask(2); 2];
    let mut same = Run::default();
    let mut crossed = Run::default();
    record(&mut same, order, [0b01, 0b01], ISSUE);
    record(&mut crossed, order, [0b01, 0b10], ISSUE);
    same.issue_at(2, CLOSE, 1);
    crossed.issue_at(2, CLOSE, 1);
    assert_eq!(same.issued, Some((CLOSE, 0)));
    assert_eq!(crossed.issued, Some((CLOSE, 1)));
}

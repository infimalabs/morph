//! Reserve untouched suppliers for one loss of future read rights.
use super::*;

const OPEN: Triple = [XY; 3];
const UNTOUCHED: u32 = MENU ^ XY;
const MIDDLE_SOURCE: u32 = 1 << (FAULTS + 1);
const TWO_AXES: [u8; 3] = [0b011, 0b101, 0b110];
const ALL_AXES: u8 = 0b111;

fn viable(bad: [u32; 8]) -> u8 {
    bad.into_iter().enumerate().fold(0, |set, (word, sources)| {
        set | (u8::from(sources.count_ones() <= FAULTS) << word)
    })
}

fn words(set: u8) -> impl Iterator<Item = u8> {
    (0..8).filter(move |&word| set & (1 << word) != 0)
}

fn distinguishing_axes(set: u8) -> u8 {
    TWO_AXES
        .into_iter()
        .find(|&axes| {
            let projected = words(set).fold(0_u8, |mask, word| mask | (1 << (word & axes)));
            projected.count_ones() == set.count_ones()
        })
        .unwrap()
}

fn opposite_products(set: u8) -> bool {
    let products = words(set).fold(0, |mask, word| mask | (1 << (word.count_ones() % 2)));
    products == 0b11
}

fn separate_pair(bad: [u32; 8], set: u8, unused: u32) -> Triple {
    let mut pair = words(set);
    let (a, b) = (pair.next().unwrap(), pair.next().unwrap());
    let (_, need) = demand(bad[usize::from(a)], bad[usize::from(b)], FAULTS);
    let axis = (a ^ b).trailing_zeros() as usize;
    let mut order = [0; 3];
    order[axis] = keep(unused, need);
    order
}

fn second(opening: Triple, supplier: u32) -> Triple {
    let bad = conflicts(OPEN, opening);
    let set = viable(bad);
    if !opposite_products(set) {
        return [0; 3];
    }
    let axes = match set.count_ones() {
        2 => return separate_pair(bad, set, UNTOUCHED),
        3 => distinguishing_axes(set),
        4 => TWO_AXES[0],
        5 => ALL_AXES,
        _ => unreachable!("five complete replies have at most five distinct words"),
    };
    observed(axes, [supplier; 3])
}

fn after_outage(prior: Triple, prefix: Triple, rights: u32) -> Triple {
    let bad = conflicts(prior, prefix);
    let set = viable(bad);
    if !opposite_products(set) {
        return [0; 3];
    }
    let unused = rights & !(prior[0] | prior[1] | prior[2]);
    if set.count_ones() == 2 {
        return separate_pair(bad, set, unused);
    }
    observed(distinguishing_axes(set), [keep(unused, 1); 3])
}

fn hinted_site(revoked: u32) -> u32 {
    let doomed = revoked & UNTOUCHED;
    if doomed.count_ones() == 2 {
        keep(doomed & source_mask(MENU.count_ones() - 1), 1)
    } else {
        MIDDLE_SOURCE
    }
}

#[test]
fn phase_purchase_outage_covers_every_reply_and_supplier_loss() {
    let mut worst = [0; 3];
    for revoked in subsets(MENU).filter(|m| m.count_ones() <= 2) {
        let losses = revoked.count_ones() as usize;
        let rights = MENU ^ revoked;
        for opening in replies(OPEN) {
            let middle = second(opening, hinted_site(revoked));
            let prior = joined(OPEN, middle);
            assert!(middle.into_iter().all(|mask| mask & XY == 0));
            for reply in replies(middle) {
                let prefix = joined(opening, reply);
                let bad = conflicts(prior, prefix);
                if viable(bad) == 0 {
                    continue;
                }
                let last = after_outage(prior, prefix, rights);
                let legal = excluding(rights, prior);
                assert_eq!(joined(last, legal), legal);
                assert!(count(last) <= 2);
                assert!(
                    separates_all(bad, last, FAULTS),
                    "{prefix:?} {revoked:#x} {last:?}"
                );
                worst[losses] = worst[losses].max(count(prior) + count(last));
            }
        }
    }
    assert_eq!(worst, [SEQUENTIAL; 3]);
}

#[test]
fn phase_purchase_outage_hint_needs_three_values_at_the_complete_opening() {
    let opening = complete_opening([0, 0, 0, 1, 2]);
    for revoked in subsets(UNTOUCHED).filter(|m| m.count_ones() == 2) {
        let mut served = false;
        for middle in replies([UNTOUCHED; 3]).filter(|&order| count(order) <= 4) {
            let prior = joined(OPEN, middle);
            let legal = excluding(MENU ^ revoked, prior);
            let fits = [1_u8, 2].into_iter().all(|word| {
                // Agree with the singleton on its axis throughout order two.
                let bad = conflicts(prior, joined(opening, observed(word, middle)));
                let rule = demand(bad[0], bad[usize::from(word)], FAULTS);
                count(middle) + rule.1 <= 4
                    && covers(rule, legal[word.trailing_zeros() as usize], 0)
            });
            if fits {
                // Two fixed x suppliers cannot hit every pair of four.
                assert_eq!(middle.map(u32::count_ones), [1, 1, 0]);
                assert_eq!(middle[0] & revoked, middle[0]);
                served = true;
            }
        }
        assert!(served);
    }
}

#[test]
fn phase_purchase_outage_can_exhaust_the_old_antipodal_prefix() {
    let prefix = antipodal_prefix();
    let [_, _, z] = middle(prefix);
    let prior = [XY, XY, z];
    let unused = MENU & !(XY | z);
    assert_eq!(unused.count_ones(), 1);
    let bad = conflicts(prior, prefix);
    let intact = single_flips(prior, bad, FAULTS);
    assert!(separates_all(bad, intact, FAULTS));
    assert!(literal_suffices(FAULTS, prior, prefix, intact));
    let every_legal = excluding(MENU ^ unused, prior);
    assert!(!separates_all(bad, every_legal, FAULTS));
    assert!(!literal_suffices(FAULTS, prior, prefix, every_legal));
}

#[test]
fn phase_purchase_outage_early_expiry_cannot_replace_an_early_hint() {
    let opening = complete_opening([0, 0, 0, 1, 1]);
    let legal = excluding(MENU ^ keep(UNTOUCHED, 2), OPEN);
    let middle = second(opening, MIDDLE_SOURCE);
    assert!(literal_suffices(FAULTS, OPEN, opening, middle));
    assert!(!literal_suffices(FAULTS, OPEN, opening, legal));
}

#[test]
fn phase_purchase_outage_requires_five_pre_outage_reads_per_axis_on_honest_replies() {
    for axis in 0..3 {
        for bought in 0..=FAULTS {
            let mut prior = OPEN;
            prior[axis] = source_mask(bought);
            let revoked = 1 << bought;
            let every_legal = excluding(MENU ^ revoked, prior);
            assert!(!separates_all(
                conflicts(prior, [0; 3]),
                every_legal,
                FAULTS
            ));
        }
    }
    assert!(separates_all(conflicts(OPEN, [0; 3]), [0; 3], FAULTS));
}

fn complete_opening(votes: [u8; 5]) -> Triple {
    votes
        .into_iter()
        .enumerate()
        .fold([0; 3], |prefix, (source, word)| {
            joined(prefix, observed(word, [1 << source; 3]))
        })
}

#[test]
fn phase_purchase_outage_last_order_matches_literal_fault_tapes() {
    for (votes, middle_word) in [
        ([0, 0, 0, 1, 2], 1),
        ([0, 0, 1, 1, 2], 2),
        ([0, 0, 1, 5, 2], 1),
    ] {
        let opening = complete_opening(votes);
        let later = MIDDLE_SOURCE << 1;
        let twice = later | (later << 1);
        for lost in [0, later, twice] {
            let middle = second(opening, hinted_site(lost));
            assert_eq!(count(middle), 2);
            let orders = joined(OPEN, middle);
            let answers = joined(opening, observed(middle_word, middle));
            let last = after_outage(orders, answers, MENU ^ lost);
            assert_eq!(count(last), 2);
            assert!(literal_suffices(FAULTS, orders, answers, last));
        }
        let middle = second(opening, MIDDLE_SOURCE);
        let prior = joined(OPEN, middle);
        let prefix = joined(opening, observed(middle_word, middle));
        if votes == [0, 0, 0, 1, 2] {
            let legal = excluding(MENU ^ twice, prior);
            assert!(!literal_suffices(FAULTS, prior, prefix, legal));
        }
        let last = after_outage(prior, prefix, MENU ^ later);
        let axis = last.iter().position(|&row| row != 0).unwrap();
        let mut short = [0; 3];
        short[axis] = keep(last[axis], 1);
        assert!(!literal_suffices(FAULTS, prior, prefix, short));
    }
}

#[test]
fn phase_purchase_outage_cannot_spend_the_drain_turn() {
    let mut run = Run::default();
    record(&mut run, OPEN, complete_opening([0, 0, 0, 1, 2]), ISSUE);
    let follow = second(reply_by(&run, ISSUE + 1), MIDDLE_SOURCE);
    record(&mut run, follow, observed(1, follow), ISSUE + 1);
    let revoked = MIDDLE_SOURCE << 1;
    let last = after_outage(
        joined(OPEN, follow),
        reply_by(&run, ISSUE + 2),
        MENU ^ revoked,
    );
    assert_eq!(last, [MENU & !(XY | MIDDLE_SOURCE | revoked), 0, 0]);
    // Truth 000. Two opening suppliers, the middle one and one final one lie.
    let lie = keep(last[0], 1);
    record(&mut run, last, [lie, 0, 0], ISSUE + 2);
    assert_eq!(run.product(3, ISSUE + 2, FAULTS), None);
    run.issue_at(3, FINAL_ISSUE, FAULTS);
    assert_eq!(run.issued, Some((FINAL_ISSUE, 0)));
    assert_eq!(run.bill(), (19, 19 * 7, 19 * 9));

    // Unlike revocation, a late truthful reply was ordered and is still billed.
    let decisive = (last[0] ^ lie).trailing_zeros() as u8;
    let frame = run.log.iter_mut().find(|r| r.frame[3] == decisive).unwrap();
    assert_eq!(
        (frame.ordered, frame.release),
        (ISSUE + 2, Some(FINAL_ISSUE - 1))
    );
    frame.release = Some(FINAL_ISSUE + 1);
    run.issue_at(3, FINAL_ISSUE, FAULTS);
    assert_eq!(run.issued, None);
    assert_eq!(run.product(3, FINAL_ISSUE + 1, FAULTS), Some(0));
    assert_eq!(run.bill(), (19, 19 * 7, 19 * 9 + HOLD_LOSS));
}

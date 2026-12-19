//! Reserve untouched suppliers for one loss of future read rights.
use super::*;

const OPEN: Triple = [XY; 3];
const MIDDLE_SOURCE: u16 = 1 << (FAULTS + 1);
const TWO_AXES: [u8; 3] = [0b011, 0b101, 0b110];
const ALL_AXES: u8 = 0b111;

fn viable(bad: [u16; 8]) -> u8 {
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

fn separate_pair(bad: [u16; 8], set: u8, unused: u16) -> Triple {
    let mut pair = words(set);
    let (a, b) = (pair.next().unwrap(), pair.next().unwrap());
    let (_, need) = demand(bad[usize::from(a)], bad[usize::from(b)], FAULTS);
    let axis = (a ^ b).trailing_zeros() as usize;
    let mut order = [0; 3];
    order[axis] = keep(unused, need);
    order
}

fn second(opening: Triple) -> Triple {
    let bad = conflicts(OPEN, opening);
    let set = viable(bad);
    if !opposite_products(set) {
        return [0; 3];
    }
    let axes = match set.count_ones() {
        2 => return separate_pair(bad, set, MENU ^ XY),
        3 => distinguishing_axes(set),
        4 => TWO_AXES[0],
        5 => ALL_AXES,
        _ => unreachable!("five complete replies have at most five distinct words"),
    };
    observed(axes, [MIDDLE_SOURCE; 3])
}

fn after_outage(prior: Triple, prefix: Triple, rights: u16) -> Triple {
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

fn joined(left: Triple, right: Triple) -> Triple {
    std::array::from_fn(|i| left[i] | right[i])
}

#[test]
fn phase_purchase_outage_covers_every_reply_and_supplier_loss() {
    let mut worst = 0;
    for opening in replies(OPEN) {
        let middle = second(opening);
        let prior = joined(OPEN, middle);
        assert!(middle.into_iter().all(|mask| mask & XY == 0));
        for reply in replies(middle) {
            let prefix = joined(opening, reply);
            let bad = conflicts(prior, prefix);
            if viable(bad) == 0 {
                continue;
            }
            for revoked in (0..9).map(|source| 1 << source).chain([0]) {
                let rights = MENU ^ revoked;
                let last = after_outage(prior, prefix, rights);
                let legal = excluding(rights, prior);
                assert!((0..3).all(|i| last[i] & !legal[i] == 0));
                assert!(count(last) <= 2);
                assert!(separates_all(bad, last), "{prefix:?} {revoked:#x} {last:?}");
                worst = worst.max(count(prior) + count(last));
            }
        }
    }
    assert_eq!(worst, SEQUENTIAL);
}

#[test]
fn phase_purchase_outage_can_exhaust_the_old_antipodal_prefix() {
    let prefix = antipodal_prefix();
    let [_, _, z] = middle(prefix);
    let prior = [XY, XY, z];
    let unused = MENU & !(XY | z);
    assert_eq!(unused.count_ones(), 1);
    let bad = conflicts(prior, prefix);
    let intact = finish(prefix, z);
    assert!(separates_all(bad, intact));
    assert!(literal_suffices(FAULTS, prior, prefix, intact));
    let every_legal = excluding(MENU ^ unused, prior);
    assert!(!separates_all(bad, every_legal));
    assert!(!literal_suffices(FAULTS, prior, prefix, every_legal));
}

#[test]
fn phase_purchase_outage_requires_five_pre_outage_reads_per_axis_on_honest_replies() {
    for axis in 0..3 {
        for bought in 0..=FAULTS {
            let mut prior = OPEN;
            prior[axis] = source_mask(bought);
            let revoked = 1 << bought;
            let every_legal = excluding(MENU ^ revoked, prior);
            assert!(!separates_all(conflicts(prior, [0; 3]), every_legal));
        }
    }
    assert!(separates_all(conflicts(OPEN, [0; 3]), [0; 3]));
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
        let follow = second(opening);
        assert_eq!(count(follow), 2);
        let prior = joined(OPEN, follow);
        let prefix = joined(opening, observed(middle_word, follow));
        let revoked = MIDDLE_SOURCE << 1;
        let last = after_outage(prior, prefix, MENU ^ revoked);
        assert_eq!(count(last), 2);
        assert!(literal_suffices(FAULTS, prior, prefix, last));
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
    let follow = second(reply_by(&run, ISSUE + 1));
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
    assert_eq!(product(&run, ISSUE + 2), None);
    run.issued = product(&run, FINAL_ISSUE - 1).map(|p| (FINAL_ISSUE, p));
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
    run.issued = product(&run, FINAL_ISSUE - 1).map(|p| (FINAL_ISSUE, p));
    assert_eq!(run.issued, None);
    assert_eq!(product(&run, FINAL_ISSUE + 1), Some(0));
    assert_eq!(run.bill(), (19, 19 * 7, 19 * 9 + HOLD_LOSS));
}

//! Three atomic orders match the fully sequential receipt budget.
use super::*;

#[path = "phase_outage_tests.rs"]
mod outage;

const FIRST: Triple = [XY, XY, 0];
const FINAL_ISSUE: u8 = CLOSE + 1;

// Prefer low sites here, so a tied final order takes untouched sites first.
pub(super) fn middle([x, y, _]: Triple) -> Triple {
    let multiplicity = (0..4)
        .map(|word| (XY & !forced_bad(FIRST, [x, y, 0], word)).count_ones())
        .max()
        .unwrap();
    let z = if multiplicity == XY.count_ones() {
        MENU
    } else {
        source_mask(multiplicity) << XY.count_ones()
    };
    [0, 0, z]
}

fn antipodal_prefix() -> Triple {
    let runner_up = XY ^ source_mask(3);
    let [_, _, z] = middle([runner_up, runner_up, 0]);
    [runner_up, runner_up, keep(z, 1)]
}

#[test]
fn phase_purchase_three_waves_literal_referee_distinguishes_the_unused_domain() {
    let [_, _, tight_z] = middle(DISPUTE);
    let tight_prior = [XY, XY, tight_z];
    let tight = single_flips(tight_prior, conflicts(tight_prior, DISPUTE), FAULTS);
    assert_eq!(count(tight_prior) + count(tight), SEQUENTIAL);
    assert!(literal_suffices(FAULTS, tight_prior, DISPUTE, tight));
    assert!(!literal_suffices(
        FAULTS,
        tight_prior,
        DISPUTE,
        [tight[0], keep(tight[1], 2), tight[2]],
    ));

    let prefix = antipodal_prefix();
    let [_, _, z] = middle(prefix);
    let prior = [XY, XY, z];
    let final_order = single_flips(prior, conflicts(prior, prefix), FAULTS);
    assert!(literal_suffices(FAULTS, prior, prefix, final_order));
    // The same bill, but both z reports now come from domains that the
    // runner-up xy already blames. They cannot separate the antipodes.
    let both_modal = [0, 0, keep(XY & !prefix[0], 2)];
    assert_eq!(count(both_modal), count(final_order));
    assert!(!literal_suffices(FAULTS, prior, prefix, both_modal));
}

#[test]
fn phase_purchase_three_waves_buy_a_turn_not_a_free_drain() {
    let antipode = antipodal_prefix();
    for prefix in [DISPUTE, antipode] {
        let mut run = Run::default();
        record(&mut run, FIRST, prefix, ISSUE);
        let second = middle(reply_by(&run, ISSUE + 1));
        record(&mut run, second, prefix, ISSUE + 1);
        let prior = joined(FIRST, second);
        let last = single_flips(prior, conflicts(prior, reply_by(&run, ISSUE + 2)), FAULTS);
        let is_antipodal = prefix == antipode;
        let suffix = if is_antipodal {
            // Truth 001 in xyz order. The runner-up xy with z=0 survives
            // until the supplier not used by either earlier wave replies.
            last
        } else {
            // Truth 000. Two already faulty xy suppliers and two y lies.
            [0, keep(last[1], 2), 0]
        };
        record(&mut run, last, suffix, ISSUE + 2);
        let expected = u8::from(is_antipodal);
        let cost = if is_antipodal {
            15
        } else {
            SEQUENTIAL as usize
        };
        assert_eq!(run.product(3, CLOSE - 1, FAULTS), None);
        run.issue_at(3, FINAL_ISSUE, FAULTS);
        assert_eq!(run.issued, Some((FINAL_ISSUE, expected)));
        assert_eq!(run.bill(), (cost, cost * 7, cost as u32 * 9));

        let indispensable = if is_antipodal {
            (MENU & !(XY | second[2])).trailing_zeros() as u8
        } else {
            (last[1] ^ suffix[1]).trailing_zeros() as u8
        };
        let axis = if is_antipodal { 2 } else { 1 };
        let frame = run
            .log
            .iter_mut()
            .find(|r| r.ordered == ISSUE + 2 && r.frame[3] == indispensable && r.frame[4] == axis)
            .unwrap();
        assert_eq!(frame.release, Some(FINAL_ISSUE - 1));
        frame.release = Some(FINAL_ISSUE + 1);
        run.issue_at(3, FINAL_ISSUE, FAULTS);
        assert_eq!(run.issued, None);
        assert_eq!(run.product(3, FINAL_ISSUE + 1, FAULTS), Some(expected));
    }
}

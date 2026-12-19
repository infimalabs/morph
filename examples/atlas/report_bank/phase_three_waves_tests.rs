//! Three atomic orders match the fully sequential receipt budget.
use super::*;

#[path = "phase_outage_tests.rs"]
mod outage;

const FIRST: Triple = [XY, XY, 0];
const FINAL_ISSUE: u8 = CLOSE + 1;

fn xy_votes(prefix: Triple, answer: u8) -> u16 {
    let [x, y, _] = observed(answer, FIRST);
    XY & !((x ^ prefix[0]) | (y ^ prefix[1]))
}

fn modal_xy(prefix: Triple) -> (u8, u16) {
    (0..4)
        .map(|answer| (answer, xy_votes(prefix, answer)))
        .max_by_key(|(_, sources)| sources.count_ones())
        .unwrap()
}

fn middle(prefix: Triple) -> Triple {
    let multiplicity = modal_xy(prefix).1.count_ones();
    let z = if multiplicity == XY.count_ones() {
        MENU
    } else {
        keep(MENU ^ XY, multiplicity)
    };
    [0, 0, z]
}

fn finish(prefix: Triple, z_order: u16) -> Triple {
    let z = prefix[2];
    if z_order == MENU {
        return [0; 3];
    }
    if z == 0 || z == z_order {
        return single_flips([XY, XY, z_order], conflicts([XY, XY, z_order], prefix));
    }
    let (mode, agreeing) = modal_xy(prefix);
    let unused = MENU & !(XY | z_order);
    match agreeing.count_ones() {
        4 => [0, 0, keep(agreeing, 3)],
        3 => {
            let mut last = [0, 0, keep(agreeing, 1) | unused];
            let majority = majority_sources(z_order, z);
            for (axis, change) in [1, 2].into_iter().enumerate() {
                if xy_votes(prefix, mode ^ change).count_ones() == 2 {
                    last[axis] = majority;
                }
            }
            last
        }
        // On the two-way z split every viable world has already spent all
        // four faults. Any supplier not yet heard is truthful in all of them.
        2 => [keep(unused, 1); 3],
        _ => unreachable!("a feasible disputed prefix has multiplicity two to four"),
    }
}

fn separates_all(bad: [u16; 8], final_order: Triple) -> bool {
    separates_opposites(bad, final_order)
        && final_order.into_iter().enumerate().all(|(axis, order)| {
            EVEN.into_iter().all(|i| {
                let (fresh, need) = demand(bad[i], bad[i ^ (1 << axis)], FAULTS);
                (order & fresh).count_ones() >= need
            })
        })
}

#[test]
fn phase_purchase_three_waves_match_sequential_on_every_feasible_prefix() {
    let mut worst = 0;
    for [x, y, _] in replies(FIRST) {
        let middle_order = middle([x, y, 0]);
        let [_, _, z_order] = middle_order;
        let prior = [XY, XY, z_order];
        let spare = excluding(MENU, prior);
        for z in subsets(z_order) {
            let prefix = [x, y, z];
            let bad = conflicts(prior, prefix);
            if bad.iter().all(|b| b.count_ones() > FAULTS) {
                continue;
            }
            let last = finish(prefix, z_order);
            assert!((0..3).all(|i| last[i] & !spare[i] == 0));
            assert!(separates_all(bad, last), "{prefix:?} {last:?}");
            worst = worst.max(count(prior) + count(last));
        }
    }
    assert_eq!(worst, SEQUENTIAL);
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
    let tight = finish(DISPUTE, tight_z);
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
    let final_order = finish(prefix, z);
    assert!(literal_suffices(FAULTS, prior, prefix, final_order));
    // The same bill, but both z reports now come from domains that the
    // runner-up xy already blames. They cannot separate the antipodes.
    let both_modal = [0, 0, keep(xy_votes(prefix, 0), 2)];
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
        let last = finish(reply_by(&run, ISSUE + 2), second[2]);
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
        assert_eq!(product(&run, CLOSE - 1), None);
        run.issued = product(&run, FINAL_ISSUE - 1).map(|p| (FINAL_ISSUE, p));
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
        run.issued = product(&run, FINAL_ISSUE - 1).map(|p| (FINAL_ISSUE, p));
        assert_eq!(run.issued, None);
        assert_eq!(product(&run, FINAL_ISSUE + 1), Some(expected));
    }
}

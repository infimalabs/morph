use super::*;
use replay::{parse, play, train};

// For x=0,1,2 every pair bound is integral in half-slope units.
fn by_pairs(rows: &[Band]) -> Sign {
    let (mut lo, mut hi) = (i32::MIN, i32::MAX);
    for a in rows {
        for b in rows {
            let dx = b.x - a.x;
            let min = b.bounds().0 - a.bounds().1;
            if dx == 0 && min > 0 {
                return Sign::Conflict;
            }
            if dx > 0 {
                lo = lo.max(2 * min / dx);
                hi = hi.min(2 * (b.bounds().1 - a.bounds().0) / dx);
            }
        }
    }
    if lo > hi {
        Sign::Conflict
    } else if lo > 0 {
        Sign::Up
    } else if hi < 0 {
        Sign::Down
    } else {
        Sign::Uncertain
    }
}

#[test]
fn slope_requires_unanimity_not_one_witness() {
    let mut rows = Vec::new();
    for x in 0..=2 {
        for lo in 0..=3 {
            for hi in lo..=3 {
                rows.push(Band::new(x, lo, hi).unwrap());
            }
        }
    }
    for &a in &rows {
        for &b in &rows {
            for &c in &rows {
                let data = [a, b, c];
                assert_eq!(certify(&data), by_pairs(&data), "{data:?}");
            }
        }
    }
    let plateau = [-31, -30].map(|k| partition(dial(k).level()).0 as i32);
    assert_eq!(plateau, [17, 17]);
    assert_eq!(
        certify(&plateau.map(|x| Band::new(x, 63, 65).unwrap())),
        Sign::Uncertain
    );
}

fn sample(tick: usize, active: i32, measured: i32) -> Reading {
    Reading {
        tick,
        epoch: 0,
        active,
        measured,
    }
}

#[test]
fn trial_requires_current_rights_and_post_effect_evidence() {
    let mut c = Controller::new(Rule::Certified);
    let first = Some(sample(0, 64, 70));
    assert_eq!(c.decide(1, 0, first, false), Decision::Hold);
    assert_eq!(c.decide(2, 0, first, true), Decision::Hold); // expired
    assert_eq!(c.decide(3, 0, None, true), Decision::Hold);
    let fresh = Some(sample(3, 64, 70));
    assert_eq!(c.decide(4, 0, fresh, true), Decision::Trial);
    assert_eq!(c.decide(4, 0, fresh, true), Decision::Hold);
    assert_eq!(
        c.decide(5, 0, Some(sample(4, 64, 70)), true),
        Decision::Hold
    );
    assert_eq!(
        c.decide(6, 0, Some(sample(5, 67, 67)), false),
        Decision::Hold
    );
    assert_eq!(
        c.decide(7, 1, Some(sample(6, 67, 67)), true),
        Decision::Hold
    );
    assert_eq!(c.dial.k, 1);
    assert!(c.anchor.is_none());

    for (k, x, measured) in [(16, 128, 50), (-32, 16, 80)] {
        let mut c = Controller::new(Rule::Wait);
        c.dial = dial(k);
        assert_eq!(
            c.decide(1, 0, Some(sample(0, x, measured)), true),
            Decision::Hold
        );
        assert_eq!(c.dial.k, k);
    }
}

#[test]
fn identical_openings_require_opposite_adjustments() {
    let [up, down] = ["70:1:8", "70:-1:8"].map(|s| {
        let mut tape = Vec::new();
        play(Rule::Certified, &[parse(s).unwrap()], |e| tape.push(e));
        tape
    });
    assert_eq!(up[1].delivered, down[1].delivered);
    for tape in [&up, &down] {
        assert_eq!(tape[1].decision, Decision::Trial);
        assert_eq!(tape[2].next, 1);
        assert_eq!(tape[5].delivered.unwrap().active, tape[4].active);
        assert!(tape[4].service < tape[2].service);
    }
    assert_eq!(up[3].decision, Decision::Adjust(Sign::Up));
    assert_eq!(down[3].decision, Decision::Adjust(Sign::Down));
}

#[test]
fn priced_flips_reconcile_with_delivered_service() {
    let (fixed, setup) = train();
    assert_eq!(fixed, Rule::Fixed(-2));
    assert_eq!((setup.moves, setup.reads), (4, 5));
    let windows = ["70:1:14", "70:-1:24", "70:1:22"].map(|s| parse(s).unwrap());
    let [hold, wait, trained, _, signed] = [
        Rule::Hold,
        Rule::Wait,
        fixed,
        Rule::Difference,
        Rule::Certified,
    ]
    .map(|rule| {
        let mut expected_k = 0;
        let mut cost = 0;
        let mut previous = None;
        let scores = play(rule, &windows, |e| {
            assert_eq!(e.k, expected_k);
            assert!((-32..=16).contains(&e.next) && (e.next - e.k).abs() <= 1);
            let actual = (64.0 * 2.0_f64.powf(e.k as f64 / 16.0)).round_ties_even() as i32;
            assert_eq!(actual, e.active);
            let gain = if (14..38).contains(&e.tick) { -1 } else { 1 };
            assert_eq!(e.service, 70 + gain * (actual - 64));
            assert_eq!(e.delivered.map(|r| (r.tick, r.active)), previous);
            previous = e.requested.then_some((e.tick, actual));
            expected_k = e.next;
            cost += (e.service - 64).unsigned_abs() as usize
                + usize::from(e.requested)
                + 2 * usize::from(e.k != e.next);
        });
        assert_eq!(cost, scores.iter().map(|s| s.bill()).sum::<usize>());
        assert_eq!(previous, None);
        scores
    });
    for reference in [&hold, &wait, &trained] {
        assert!(signed[1].bill() < reference[1].bill());
    }
    assert!(signed[1].recovery.is_some() && signed[2].recovery.is_some());
    for s in ["64:1:12", "70:0:12"] {
        let w = [parse(s).unwrap()];
        let idle = play(Rule::Hold, &w, |_| {});
        let trial = play(Rule::Certified, &w, |_| {});
        assert!(idle[0].bill() < trial[0].bill());
        assert_eq!(trial[0].moves, usize::from(s == "70:0:12"));
    }
}

use super::*;

fn first_entry(x: u64, left: usize) -> Option<usize> {
    if left == 0 {
        return None;
    }
    (x - LIMIT..=x + LIMIT)
        .filter_map(|y| {
            if x <= HALF && y > HALF {
                Some(1)
            } else {
                first_entry(y, left - 1).map(|n| n + 1)
            }
        })
        .min()
}

#[test]
fn schedule_first_entry_matches_every_short_step_sequence() {
    for x in HALF - 10..=HALF + 9 {
        let at = Sample { tick: 0, x };
        assert_eq!(first_entry(x, 4), Some(at.entry()));
    }
    // Must arm on the last tick, not when its answer arrives.
    let mut trace = Vec::new();
    let bill = replay(&[HALF - LIMIT, HALF, HALF + 1], Rule::Safe, None, |d| {
        trace.push(d)
    });
    assert_eq!((trace[0].due, trace[0].next), (1, 2));
    assert_eq!((trace[1].due, trace[1].intervene), (3, true));
    assert_eq!(
        (bill.scans, bill.hits, bill.false_alarms, bill.misses),
        (2, 1, 0, 0)
    );
}

#[test]
fn schedule_a_blind_tick_hides_an_excursion_even_with_speed_magnitudes() {
    let quiet = [HALF, HALF - 1, HALF, HALF];
    let brief = [HALF, HALF + 1, HALF, HALF];
    for path in [quiet, brief] {
        assert_eq!(
            (path[0], path[2], path[2].abs_diff(path[1])),
            (HALF, HALF, 1)
        );
    }
    let endpoints = |xs: &[u64]| {
        let mut trace = Vec::new();
        let bill = replay(xs, Rule::Fixed, None, |d| trace.push(d));
        (trace, bill.misses)
    };
    let (a, b) = (endpoints(&quiet), endpoints(&brief));
    assert_eq!(a.0, b.0);
    assert_eq!((a.1, b.1), (0, 1));
    let every = replay(&brief, Rule::Every, None, |_| {});
    assert_eq!((every.hits, every.misses), (1, 0));
}

#[test]
fn schedule_late_side_costs_a_fallback_then_settles_before_the_next_decision() {
    let mut trace = Vec::new();
    let bill = replay(&[HALF, HALF, HALF + 1], Rule::Safe, Some(1), |d| {
        trace.push(d)
    });
    assert!(trace[1].fallback && trace[1].intervene);
    assert_eq!((trace[1].last.tick, trace[1].next), (0, 2));
    assert!(trace[2].intervene && !trace[2].fallback);
    assert_eq!((bill.hits, bill.false_alarms, bill.misses), (1, 1, 0));
    assert_eq!(bill.total(), 23); // scans 9, travel 1, late 1, fallback 4, false 8
}

#[test]
fn schedule_paid_speed_can_skip_a_real_reversal() {
    let xs = motion();
    let mut trace = Vec::new();
    let learned = replay(&xs, Rule::Empirical, Some(LATE_SLOT), |d| trace.push(d));
    let safe = replay(&xs, Rule::Safe, Some(LATE_SLOT), |_| {});
    assert_eq!((safe.hits, safe.misses, safe.late), (3, 0, 1));
    assert_eq!((learned.hits, learned.misses), (2, 1));
    assert_eq!(learned.audits, learned.scans - 1);
    assert!(
        trace
            .iter()
            .any(|d| (d.last.tick, d.speed, d.next) == (22, 1, 24))
    );
    assert!(
        trace
            .iter()
            .any(|d| (d.last.tick, d.speed, d.next) == (24, LIMIT, 25))
    );
    for t in 1..xs.len() {
        let run = replay(&xs, Rule::Safe, Some(t), |_| {});
        assert_eq!((run.hits, run.misses), (3, 0), "late tick {t}");
    }
    let quiet = |rule| replay(&xs[..8], rule, None, |_| {});
    assert!(quiet(Rule::Safe).total() < quiet(Rule::Every).total());
}

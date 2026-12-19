use super::*;

fn finite_scans(path: &[u64], speed: u64, forced: Option<usize>) -> Vec<usize> {
    let mut scans = vec![0];
    scans.extend(forced);
    loop {
        let tick = *scans.last().unwrap();
        let sample = Sample {
            tick,
            x: path[tick],
        };
        if sample.entry(speed) >= path.len() {
            return scans;
        }
        scans.push(sample.change(speed));
    }
}

#[test]
fn schedule_latest_scan_matches_literal_short_path_optimum() {
    for speed in [1, LIMIT] {
        for start in HALF - LIMIT..=HALF + LIMIT {
            let steps = |x| x - speed..=x + speed;
            let paths: Vec<_> = steps(start)
                .flat_map(|a| steps(a).flat_map(move |b| steps(b).map(move |c| [start, a, b, c])))
                .collect();
            let entry = |p: &[u64; 4], t: usize| p[t - 1] <= HALF && p[t] > HALF;
            for path in &paths {
                // Follow this mask until the first different receipt, then
                // scan every tick. If even that policy is ambiguous off the
                // target path, no exact policy can use this mask on it.
                let lawful = |mask: usize| {
                    let mut verdicts = std::collections::HashMap::new();
                    paths.iter().all(|peer| {
                        let mut seen = [None; 4];
                        let mut diverged = false;
                        (1..path.len()).all(|t| {
                            if diverged || mask & (1 << t) != 0 {
                                seen[t] = Some(peer[t]);
                                diverged |= peer[t] != path[t];
                            }
                            let answer = entry(peer, t);
                            *verdicts.entry((t, seen)).or_insert(answer) == answer
                        })
                    })
                };
                let greedy = finite_scans(path, speed, None);
                let mask = greedy.iter().fold(0, |mask, t| mask | 1 << t);
                assert!(lawful(mask), "{path:?} {greedy:?}");
                let least = (1..1 << path.len())
                    .step_by(2)
                    .filter(|&bits| lawful(bits))
                    .map(usize::count_ones)
                    .min()
                    .unwrap() as usize;
                assert_eq!(greedy.len(), least, "{path:?}");
            }
        }
    }
    // With disclosed end, the final entry needs a scan but an exit alone doesn't.
    assert_eq!(finite_scans(&[HALF, HALF + 1], LIMIT, None), [0, 1]);
    assert_eq!(finite_scans(&[HALF + 1, HALF], LIMIT, None), [0]);
    // Equal minimum counts do not imply equal travel.
    let falling = [HALF - LIMIT, HALF - 2 * LIMIT, HALF - 3 * LIMIT];
    let greedy = finite_scans(&falling, LIMIT, None);
    let earlier = finite_scans(&falling, LIMIT, Some(1));
    assert_eq!((&greedy[..], &earlier[..]), (&[0, 2][..], &[0, 1][..]));
    let travel = |times: &[usize]| {
        times
            .windows(2)
            .map(|p| falling[p[0]].abs_diff(falling[p[1]]))
            .sum::<u64>()
    };
    assert_eq!((travel(&greedy), travel(&earlier)), (2 * LIMIT, LIMIT));

    // The live controller must arm on the last tick, not when the answer arrives.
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

    let path = [HALF, HALF + 1, HALF + LIMIT];
    trace.clear();
    let learned = replay(&path, Rule::Empirical, Some(1), |d| trace.push(d));
    assert_eq!(
        (trace[1].next, trace[1].speed, trace[1].last.tick),
        (2, LIMIT, 0)
    );
    assert_eq!(
        (trace[2].speed, trace[2].last.tick, trace[2].intervene),
        (2, 2, false)
    );
    assert_eq!(
        (
            learned.scans,
            learned.audits,
            learned.changes,
            learned.travel
        ),
        (3, 2, 2, LIMIT)
    );
    let drained = replay(&path[..2], Rule::Empirical, Some(1), |_| {});
    assert_eq!(
        (drained.scans, drained.late, drained.changes, drained.travel),
        (2, 1, 1, 1)
    );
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

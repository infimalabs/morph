use super::replay::Entry;
use super::*;
use std::collections::VecDeque;

fn reachable(opening: [u64; 2], locked: [u64; 2], band: RangeInclusive<u64>) -> Vec<[u64; 2]> {
    let mut seen = vec![opening];
    let mut pending = VecDeque::from([opening]);
    while let Some(here) = pending.pop_front() {
        for up in [true, false] {
            let first = (0..2).find(|&i| {
                if up {
                    here[i] < CEILING
                } else {
                    here[i] > locked[i]
                }
            });
            if let Some(i) = first {
                let mut next = here;
                if up {
                    next[i] += 1;
                } else {
                    next[i] -= 1;
                }
                if band.contains(&next.iter().sum()) && !seen.contains(&next) {
                    seen.push(next);
                    pending.push_back(next);
                }
            }
        }
    }
    seen
}

#[test]
fn live_undo_turn_and_obstruction_match_locked_unit_walks() {
    let assignments: Vec<_> = (0..=CEILING)
        .flat_map(|a| (0..=CEILING).map(move |b| [a, b]))
        .collect();
    for &opening in &assignments {
        let total = opening.iter().sum::<u64>();
        for &locked in &assignments {
            if !locked.iter().zip(opening).all(|(&n, m)| n <= m) {
                continue;
            }
            for band in (0..=total).flat_map(|lo| (total..=2 * CEILING).map(move |hi| lo..=hi)) {
                let possible = reachable(opening, locked, band.clone());
                for &target in &assignments {
                    if target.iter().sum::<u64>() != total {
                        continue;
                    }
                    let mut current = opening;
                    for _ in 0..2 {
                        let Decision::Supply(supply) =
                            supply_leg(current, target, locked, band.clone())
                        else {
                            break;
                        };
                        assert_eq!(
                            repair(&owners(current, locked), supply, 0, Some(&mut current)),
                            Ok(0)
                        );
                    }
                    assert_eq!(
                        current == target,
                        possible.contains(&target),
                        "{opening:?} -> {target:?}, {locked:?}, {band:?}"
                    );
                }
            }
        }
    }
    assert_eq!(
        supply_leg([0, 2], [1, 1], [0, 0], 2..=4),
        Decision::OutsideBand(1)
    );
    assert_eq!(
        supply_leg([0, 2], [1, 1], [0, 0], 1..=4),
        Decision::Supply(1)
    );
}

#[test]
fn live_undo_restarts_receives_and_runs_the_literal_job_ledger() {
    for (arm, grants, finishes, restored, cost, peak_ticks, wait) in [
        (
            Arm::Borrow,
            &[(0, 1), (2, 2), (6, 3), (6, 4), (8, 5)][..],
            &[(6, 2), (8, 1), (8, 3), (9, 4), (11, 5)][..],
            Some(9),
            [2, 2, 0],
            3,
            4,
        ),
        (
            Arm::CapThree,
            &[(0, 1), (2, 2), (6, 4), (8, 3), (10, 5)],
            &[(6, 2), (8, 1), (9, 4), (10, 3), (13, 5)],
            None,
            [0, 0, 0],
            0,
            8,
        ),
        (
            Arm::Drain,
            &[(0, 1), (2, 2), (9, 3), (9, 5)],
            &[(6, 2), (8, 1), (11, 3), (12, 5)],
            Some(9),
            [2, 2, 0],
            1,
            8,
        ),
        (
            Arm::Transfer,
            &[(0, 1), (2, 2), (6, 3), (8, 5)],
            &[(6, 2), (8, 1), (8, 3), (11, 5)],
            Some(6),
            [0, 0, 1],
            0,
            4,
        ),
    ] {
        let mut log = Vec::new();
        let (desk, bill) = replay::replay(arm, |tick, entry| log.push((tick, entry)));
        let events = log.iter().filter_map(|(tick, entry)| match entry {
            Entry::Host(Note::Granted(id, _)) => Some((*tick, *id)),
            _ => None,
        });
        assert!(events.eq(grants.iter().copied()), "{arm:?}");
        let acknowledgments = log.iter().filter_map(|(tick, entry)| match entry {
            Entry::Host(Note::Completed(id, _, _)) => Some((*tick, *id)),
            _ => None,
        });
        assert!(acknowledgments.eq(finishes.iter().copied()), "{arm:?}");
        assert_eq!(bill.restored, restored);
        assert_eq!(bill.undo_cost, cost);
        assert_eq!(bill.temporary_ticks, peak_ticks);
        assert_eq!(bill.peak, if peak_ticks == 0 { 2 } else { 4 });
        assert_eq!(desk.saved.totals.job_wait, wait);
        assert_eq!(
            desk.saved.jobs[3].work,
            if matches!(arm, Arm::Borrow | Arm::CapThree) {
                Work::Done
            } else {
                Work::Waiting
            }
        );
        assert_eq!(
            desk.saved.installed,
            if arm == Arm::CapThree {
                [1, 1]
            } else {
                OPENING
            }
        );
        let mut installed = vec![(1, [0, 1]), (2, [1, 1])];
        match arm {
            Arm::Borrow => installed.extend([(6, [2, 2]), (9, OPENING)]),
            Arm::Drain => installed.extend([(8, [2, 2]), (9, OPENING)]),
            Arm::Transfer => installed.push((6, OPENING)),
            Arm::CapThree => {}
        }
        assert!(
            log.iter()
                .filter_map(|(tick, entry)| match entry {
                    Entry::Host(Note::Installed(counts)) => Some((*tick, *counts)),
                    _ => None,
                })
                .eq(installed)
        );

        assert_eq!(
            log[0],
            (0, Entry::Undo(OPENING, [0, 0], Decision::Restored))
        );
        assert!(log.contains(&(4, Entry::Host(Note::Restarted(2)))));
        let rejected = log.iter().filter_map(|(tick, entry)| match entry {
            Entry::Host(Note::Rejected(event, _)) => Some((*tick, *event)),
            _ => None,
        });
        assert!(rejected.eq([(5, Event::Done(1, 2)), (7, Event::Done(2, 2))]));
        if arm == Arm::Borrow {
            assert!(log.contains(&(5, Entry::Undo([1, 1], [1, 1], Decision::Pinned([1, 0])))));
            assert!(log.contains(&(6, Entry::Undo([1, 1], [0, 1], Decision::Supply(4)))));
            assert!(log.contains(&(7, Entry::Undo([2, 2], [1, 2], Decision::Pinned([1, 0])))));
        }
        if arm == Arm::CapThree {
            assert!(log.contains(&(6, Entry::Undo([1, 1], [0, 1], Decision::OutsideBand(4)))));
        }
    }
}

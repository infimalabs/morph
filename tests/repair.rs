//! Compare decisions, not gate standing. Prices are generated controls.
#[path = "repair/menu.rs"]
mod menu;
#[path = "repair/pinned.rs"]
mod pinned;
mod support;

use menu::*;

const FORECAST: Snapshot = Snapshot {
    debt: DEBT,
    committed: 1,
    avoided: Some([3, 0]),
};

// Enumerate both waves directly. Count each cold visit and each postponed
// review by subject, independently of the offer tables and their cost code.
fn exhaustive(state: Snapshot) -> (i64, Set) {
    let mut best = None;
    for now in 0..=DEBT | LAYOUT {
        if now & !(state.debt | LAYOUT) != 0
            || now & LAYOUT == LAYOUT
            || now.count_ones() as usize > 4 - state.committed
        {
            continue;
        }
        let avoided = match (now & LAYOUT, state.avoided) {
            (0, _) => 0,
            (_, None) => continue,
            (LEFT, Some([n, _])) | (RIGHT, Some([_, n])) => n,
            _ => unreachable!(),
        };
        let mut cost = i64::from(now & LAYOUT != 0) * 6 - (6 * avoided) as i64;
        let late = state.debt & !now;
        for (subject, file) in [(A, A | C), (B, B), (C, A | C), (ARM, ARM)] {
            if subject & state.debt == 0 {
                continue;
            }
            let wave = if subject & now != 0 { now } else { late };
            let peers = if subject & (A | B) != 0 {
                A | B
            } else {
                subject
            };
            let child = peers & wave;
            let cold = subject & (C | ARM | late) != 0;
            cost += 2 + i64::from(cold) + 2 * i64::from(late & subject != 0);
            cost += i64::from(child != file & state.debt);
            if child.trailing_zeros() == subject.trailing_zeros() {
                cost += 2 + 6 * i64::from(cold);
            }
        }
        let key = (cost, [now & (A | B | LAYOUT), now & C, now & ARM], now);
        best = Some(best.map_or(key, |old| key.min(old)));
    }
    let (cost, _, now) = best.unwrap();
    (cost, now)
}

#[test]
fn commitments_and_interference_before_pruning() {
    for debt in 0..=DEBT {
        for committed in 0..=4 {
            for avoided in [None, Some([0, 0]), Some([3, 0]), Some([2, 3]), Some([3, 3])] {
                let state = Snapshot {
                    debt,
                    committed,
                    avoided,
                };
                let plan = propose(state);
                let saved = match plan.now & LAYOUT {
                    LEFT => avoided.unwrap()[0],
                    RIGHT => avoided.unwrap()[1],
                    _ => 0,
                };
                let net = bill(&plan, &files(debt)).cost() as i64 - (6 * saved) as i64;
                assert_eq!((net, plan.now), exhaustive(state), "{state:?}");
            }
        }
    }
    let before = propose(FORECAST);
    assert_eq!(before.children, [A | B, C, ARM]);
    assert_eq!(before.now, A | B | LEFT);
    let after = propose(Snapshot {
        committed: 4,
        ..FORECAST
    });
    assert_eq!(after.now, 0);
    assert_eq!(after.children, before.children);
    assert_eq!(
        propose(Snapshot {
            avoided: None,
            ..FORECAST
        })
        .now & LAYOUT,
        0
    );
}

// Two contributors independently append from one observed base. Commit an
// append only at the expected length; a stale offset forces a reread and retry.
fn edits(layout: Set, hot: bool, reverse: bool, costs: &mut Bill) {
    let mut lists = [vec![], vec![]];
    let mut seen = vec![];
    for pair in 0..3 {
        // Two binary fields on each registration. Change only which field
        // distinguishes the next writers, not the layout selected above.
        let keys = if hot { [0_u8, 2] } else { [0, 1] };
        let buckets = keys.map(|key| match layout {
            LEFT => usize::from(key >> 1),
            RIGHT => usize::from(key & 1),
            _ => 0,
        });
        let bases = buckets.map(|i| lists[i].len());
        for i in if reverse { [1, 0] } else { [0, 1] } {
            let destination = &mut lists[buckets[i]];
            let mut expected = bases[i];
            if destination.len() != expected {
                costs.retries += 5;
                costs.rereads += 1;
                expected = destination.len();
            }
            destination.insert(expected, pair * 2 + i);
        }
    }
    seen.extend(lists.into_iter().flatten());
    seen.sort_unstable();
    assert_eq!(seen, [0, 1, 2, 3, 4, 5]);
}

fn greedy(order: Vec<Set>, capacity: usize) -> Schedule {
    let mut now: Set = 0;
    for &child in &order {
        if (now | child).count_ones() as usize <= capacity {
            now |= child;
        }
    }
    Schedule {
        children: order,
        now,
    }
}

#[test]
fn same_preview_then_a_different_edit() {
    let capacity = 4 - FORECAST.committed;
    let original = files(DEBT);
    // A direct rival takes a profitable layout first, then fills by reach.
    // The severity rival ranks the slow arm first, then C, B, A by current
    // excess. Neither the arm's median nor excess measures critical delay.
    let [left, right] = FORECAST.avoided.unwrap();
    let layout = if left.max(right) * 6 <= 6 {
        0
    } else if left >= right {
        LEFT
    } else {
        RIGHT
    };
    let mut direct = greedy(vec![A | B, C, ARM], capacity - usize::from(layout != 0));
    direct.now |= layout;
    let rules = [
        (
            "defer",
            Schedule {
                children: original.clone(),
                now: 0,
            },
            0,
        ),
        ("file", greedy(original.clone(), capacity), 0),
        ("worst", greedy(vec![ARM, C, B, A], capacity), 1),
        ("reach", greedy(vec![A | B, C, ARM], capacity), 1),
        ("direct", direct, 3),
        ("joint", propose(FORECAST), 3),
    ];
    for hot in [true, false] {
        let mut totals = vec![];
        for (rule, plan, measurement) in &rules {
            plan.check(FORECAST);
            let mut cost = bill(plan, &original);
            cost.measurement = *measurement;
            let mut reversed = bill(plan, &original);
            reversed.measurement = *measurement;
            edits(plan.now & LAYOUT, hot, false, &mut cost);
            edits(plan.now & LAYOUT, hot, true, &mut reversed);
            assert_eq!(cost.cost(), reversed.cost());
            println!(
                "hot={hot} {rule} now={} total={} {cost:?}",
                plan.now,
                cost.cost()
            );
            totals.push(cost.cost());
        }
        let joint = totals.pop().unwrap();
        assert_eq!(totals.pop(), Some(joint));
        let simple = totals.into_iter().min().unwrap();
        if hot {
            assert!(joint < simple);
        } else {
            assert!(joint > simple);
        }
    }
}

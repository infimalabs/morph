#[allow(dead_code)]
#[path = "support/admission.rs"]
mod admission;
#[allow(dead_code)]
#[path = "support/nested_load.rs"]
mod nested_load;

use crate::{
    admission::{Constraint, Room},
    nested_load::{Child, Load, peak},
};

const KEY: (u32, u32, u32) = (2, 3, 1);

fn child(id: u64, start: u64, end: u64) -> Child<(u32, u32, u32)> {
    Child {
        key: KEY,
        id,
        start,
        end,
    }
}

#[test]
fn complete_timeline_agrees_at_all_endpoint_orders() {
    let spans = || (0..4).flat_map(|a| (a + 1..=4).map(move |b| (a, b)));
    for (a, b) in spans() {
        for (c, d) in spans() {
            for (e, f) in spans() {
                let mut occupancy = [0; 4];
                for (left, right) in [(a, b), (c, d), (e, f)] {
                    for tick in left..right {
                        occupancy[tick as usize] += 1;
                    }
                }
                let mut records = [
                    child(8, c, d),
                    child(7, a, b),
                    child(8, c, d),
                    child(1, e, f),
                ];
                assert_eq!(
                    peak(&KEY, Some(3), &mut records),
                    Room::Fresh(*occupancy.iter().max().unwrap())
                );
            }
        }
    }
}

fn width(children: Room, occupied: Room, active: usize) -> crate::admission::Decision {
    Load {
        children,
        occupied,
        capacity: 8,
    }
    .width(2, active, 2)
}

#[test]
fn pending_child_survives_restart_and_replay() {
    let first = child(4, 0, 2);
    let delayed = child(5, 1, 2);
    let mut log = [first, first];
    let incomplete = peak(&KEY, Some(2), &mut log);
    assert_eq!(incomplete, Room::Missing);
    let early = width(incomplete, Room::Fresh(3), 1);
    assert_eq!(early.first, Some(Constraint::Missing));
    let restored = peak(&KEY, Some(2), &mut [log[0], delayed, log[1]]);
    assert_eq!(restored, Room::Fresh(2));
    assert_eq!(width(restored, Room::Fresh(3), 1).committed, 2);
    assert_eq!(early.committed, 1);
    assert_eq!(peak(&KEY, None, &mut [first]), Room::Missing);
    assert_eq!(peak(&KEY, Some(0), &mut []), Room::Fresh(0));
    assert_eq!(
        peak(&KEY, Some(1), &mut [first, child(4, 1, 2)]),
        Room::Missing
    );
    for end in [0, 1] {
        assert_eq!(peak(&KEY, Some(1), &mut [child(1, 1, end)]), Room::Missing);
    }
    for key in [(1, 3, 1), (2, 4, 1), (2, 3, 2)] {
        assert_eq!(peak(&key, Some(1), &mut [first]), Room::Stale);
    }
}

#[test]
fn same_load_different_fanout_and_hard_limits() {
    let used = Room::Fresh(3);
    assert_eq!(width(Room::Fresh(1), used, 0).committed, 2);
    assert_eq!(width(Room::Fresh(2), used, 0).committed, 1);
    for unknown in [Room::Missing, Room::Stale] {
        assert_eq!(width(unknown, used, 0).committed, 1);
        assert_eq!(width(Room::Fresh(0), unknown, 1).selected, None);
    }
    let enormous = Load {
        capacity: usize::MAX,
        occupied: Room::Fresh(0),
        children: Room::Fresh(usize::MAX),
    };
    assert_eq!(enormous.width(3, 1, 2).first, Some(Constraint::Pressure));
    assert_eq!(enormous.width(0, 0, 1).committed, 0);
    assert_eq!(
        enormous.width(0, 1, 2).first,
        Some(Constraint::Overcommitted)
    );
    for active in 0..=4 {
        for pending in 0..=5 {
            for occupied in 0..=9 {
                for children in 0..=5 {
                    let load = Load {
                        capacity: 8,
                        occupied: Room::Fresh(occupied),
                        children: Room::Fresh(children),
                    };
                    let expected = (0..=pending)
                        .filter(|&extra| {
                            extra == 0
                                || (active + extra <= 4
                                    && ((active == 0 && extra == 1)
                                        || ((extra + active) * (1 + children) <= 8
                                            && occupied + extra * (1 + children) <= 8)))
                        })
                        .max()
                        .unwrap();
                    assert_eq!(load.width(4, active, pending).committed, active + expected);
                }
            }
        }
    }
}

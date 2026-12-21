#[allow(dead_code)]
#[path = "support/admission.rs"]
mod admission;

use crate::admission::{Constraint, Decision, Offer, Room, Window, choose};

const ONE: Offer = Offer {
    starts: 1,
    demand: 2,
    saving: 4,
    transition: 1,
};
const PAIR: Offer = Offer {
    starts: 2,
    demand: 3,
    saving: 6,
    transition: 1,
};
const IDLE: Window = Window {
    ceiling: 2,
    active: 0,
    room: Room::Fresh(3),
    progress: true,
};

#[test]
fn restart_keeps_the_grant_until_return_not_just_the_new_limit() {
    let menu = [PAIR, ONE];
    let first = choose(IDLE, &menu);
    assert_eq!(first.committed, 2);
    let shrunk = Window {
        active: first.committed,
        ceiling: 1,
        ..IDLE
    };
    assert_eq!(
        choose(shrunk, &menu),
        Decision {
            selected: None,
            committed: 2,
            first: Some(Constraint::Overcommitted),
        }
    );
    let restored = Window {
        active: shrunk.active,
        ..IDLE
    };
    assert_eq!(choose(restored, &menu).selected, None);
    let returned = Window {
        active: restored.active - 1,
        ..restored
    };
    assert_eq!(
        choose(returned, &menu),
        Decision {
            selected: Some(1),
            committed: 2,
            first: Some(Constraint::Ceiling),
        }
    );
    assert_eq!(
        choose(
            Window {
                active: 0,
                ..returned
            },
            &menu
        ),
        first
    );
}

#[test]
fn idle_progress_overrides_only_the_estimate() {
    for (room, reason) in [
        (Room::Stale, Constraint::Stale),
        (Room::Missing, Constraint::Missing),
        (Room::Fresh(1), Constraint::Pressure),
    ] {
        let idle = Window { room, ..IDLE };
        let result = choose(idle, &[PAIR, ONE]);
        assert_eq!(
            result,
            Decision {
                selected: Some(1),
                committed: 1,
                first: Some(reason)
            }
        );
        for blocked in [
            Window { active: 1, ..idle },
            Window {
                progress: false,
                ..idle
            },
        ] {
            assert_eq!(choose(blocked, &[ONE]).selected, None);
        }
        let zero = choose(Window { ceiling: 0, ..idle }, &[ONE]);
        assert_eq!((zero.committed, zero.first), (0, Some(Constraint::Ceiling)));
        let free = Offer { demand: 0, ..PAIR };
        assert_eq!(choose(idle, &[free]).committed, 2);
    }
}

#[test]
fn an_overflow_is_not_a_cheap_offer() {
    let last = Window {
        active: usize::MAX - 1,
        ceiling: usize::MAX,
        ..IDLE
    };
    let result = choose(last, &[PAIR, ONE]);
    assert_eq!(
        result,
        Decision {
            selected: Some(1),
            committed: usize::MAX,
            first: Some(Constraint::Overflow),
        }
    );
    let costly = Offer {
        transition: u64::MAX,
        ..ONE
    };
    let tied = Offer {
        saving: u64::MAX,
        ..costly
    };
    assert_eq!(choose(IDLE, &[costly, tied]).selected, None);
    assert_eq!(choose(IDLE, &[]).committed, 0);
}

#[test]
fn signed_bills_agree_across_menu_order_and_switch_prices() {
    for transition in 0..=7 {
        let pair = Offer { transition, ..PAIR };
        for offers in [[ONE, pair], [pair, ONE]] {
            for active in 0..=2 {
                for free in 0..=3 {
                    let window = Window {
                        active,
                        room: Room::Fresh(free),
                        progress: false,
                        ..IDLE
                    };
                    let expected = offers
                        .iter()
                        .enumerate()
                        .filter(|(_, x)| x.starts <= 2 - active && x.demand <= free)
                        .map(|(i, x)| (i128::from(x.transition) - i128::from(x.saving), i))
                        .min()
                        .filter(|&(bill, _)| bill < 0)
                        .map(|(_, i)| i);
                    assert_eq!(choose(window, &offers).selected, expected);
                }
            }
        }
    }
}

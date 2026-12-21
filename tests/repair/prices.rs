//! One shared dial; two independently owned decisions in the scratch caller.
use super::*;
use crate::admission::{Offer, Room};
use morph::cubic::{CubicStep, Orientation};
use morph::price::{Alternative, Price, Refusal, select};
use std::{num::NonZeroU64, sync::Barrier};

// The host chooses quarter-point resolution, not the price operation.
fn quote(station: f64) -> Price {
    let scale = CubicStep::new(station, Orientation::Forward)
        .unwrap()
        .scale();
    Price {
        points: (4.0 * scale.factor().unwrap()).round_ties_even() as u64,
        units: NonZeroU64::new(4).unwrap(),
    }
}

fn offer(starts: usize, saving: u64, transition: u64) -> Offer {
    Offer {
        starts,
        demand: 0,
        saving,
        transition,
    }
}

fn eligible(o: Offer, free: usize, room: Room) -> Alternative {
    if o.starts <= free && (o.demand == 0 || matches!(room, Room::Fresh(n) if n >= o.demand)) {
        Alternative::Ready {
            benefit: o.saving,
            units: o.transition,
        }
    } else {
        Alternative::Disabled
    }
}

// Equal one-tick jobs. The supplied width is a ceiling inside existing
// rights, not permission to mint workers. Exercise the actual dispatch loop.
fn execute(width: usize) {
    let jobs = ["cargo:test:a", "cargo:test:b"];
    assert!(
        jobs.iter()
            .all(|name| schedule::Wave::of(name) == schedule::Wave::Test)
    );
    let pair = Barrier::new(width);
    let result = schedule::execute(
        jobs.to_vec(),
        schedule::fixture(width),
        || Some(0.0),
        |job| {
            pair.wait();
            job
        },
        |_| false,
    )
    .unwrap();
    assert_eq!(result, jobs);
}

pub(super) fn compare() {
    let (mut ledger, outstanding, _) = catalogue();
    // Two file visits or one shared repair; the slow arm keeps its own child.
    ledger.0.retain(|(key, _)| key.2 != C);
    let arms = timings();
    let state = Snapshot {
        debt: A | B | ARM,
        committed: 2,
        avoided: None,
    };
    let old = draft(&ledger, &arms, &outstanding, Some(90));
    let merged = proposed(state, &ledger, &arms, &outstanding, Some(90));
    assert_eq!(rows(&old), rows(&merged));
    let shared = merged.content.plan.2.as_ref().unwrap();
    assert_eq!(shared.now, A | B);
    let original = files(state.debt);
    let separate = Schedule {
        children: original.clone(),
        now: shared.now,
    };
    separate.check(state);
    let before = bill(&separate, &original);
    let after = bill(shared, &original);
    let repair = [
        offer(2, 0, 0),
        offer(2, before.review - after.review, after.regroup),
    ];
    // One fewer waiting tick, one additional concurrent worker. The two
    // domains own separate rights. Neither can consume a slot of the other.
    let checks = [offer(1, 0, 0), offer(2, 1, 1)];
    let incumbent = quote(2.0);
    let menus = [repair, checks];
    let local = |p| {
        menus.map(|menu| {
            select(&menu.map(|o| eligible(o, 2, Room::Fresh(0))), p)
                .unwrap()
                .index
        })
    };
    let low = quote(-2.0);
    let limited = checks.map(|o| eligible(o, 1, Room::Fresh(0)));
    assert_eq!(select(&limited, low).unwrap().index, 0);
    let lost = Offer {
        demand: 1,
        ..offer(1, 1, 2)
    };
    assert_eq!(
        select(&[eligible(lost, 0, Room::Fresh(2))], low),
        Err(Refusal::Empty)
    );
    assert_eq!(
        select(&[eligible(lost, 1, Room::Stale)], low),
        Err(Refusal::Empty)
    );
    assert_eq!(
        select(&[limited[0], Alternative::Unpriced], low),
        Err(Refusal::Unpriced(1))
    );
    let joint = Offer {
        demand: 1,
        ..offer(2, 6, 4)
    };
    let wait = offer(0, 0, 0);
    for rights in [1, 2] {
        let choices = [wait, joint].map(|o| eligible(o, rights, Room::Fresh(1)));
        assert_eq!(select(&choices, quote(0.0)).unwrap().index, rights - 1);
    }
    let fixed_low = local(quote(-2.0));
    for q in [-2.0, 1.0] {
        let price = quote(q);
        let previous = local(incumbent);
        let ids = local(price);
        let net = |o: Offer| 8 * o.saving as i64 - 2 * price.points as i64 * o.transition as i64;
        let direct = menus.map(|m| usize::from(net(m[1]) > net(m[0])));
        assert_eq!(ids, direct);
        assert_eq!(previous, [0, 0]);
        assert_eq!(ids, if q < 0.0 { [1, 1] } else { [0, 0] });
        for [r, w] in [previous, ids] {
            let preview = [&old, &merged][r];
            assert_eq!(preview.covers.len(), 3 - r);
            assert_eq!(preview.arm_child(SLOW), Some(2 - r));
            assert_eq!(preview.held, old.held);
            execute(checks[w].starts);
        }
        // Compare one price bulletin with one message per changed ID. Both
        // pay two eighths to enact each switch on top of local disruption.
        let cost = |choice: [usize; 2], messages: i64| {
            let mut value = -messages;
            for i in 0..2 {
                value += net(menus[i][choice[i]]) - 2 * i64::from(choice[i] != previous[i]);
            }
            value
        };
        let changed = i64::from(ids[0] != previous[0]) + i64::from(ids[1] != previous[1]);
        let bulletin = cost(ids, 1);
        let individual = cost(direct, changed);
        let fixed = cost(fixed_low, 0);
        let stay = cost(previous, 0);
        println!(
            "quote {price:?} IDs {ids:?}, eighths: bulletin {bulletin}, direct {individual}, fixed low {fixed}, keep {stay}"
        );
        if q < 0.0 {
            assert!(fixed > bulletin && bulletin > individual && individual > stay);
        } else {
            assert_eq!(stay, individual);
            assert!(stay > bulletin && bulletin > fixed);
        }
    }
}

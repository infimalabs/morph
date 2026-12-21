#[allow(dead_code)]
#[path = "support/admission.rs"]
mod admission;

use crate::admission::{Room, Window, choose};
use morph::menu::{Error, Offer, Pick, Plan, Table, shortfall};

fn select<const N: usize, const K: usize>(
    table: &Table<N, K>,
    w: Window,
) -> Result<Pick<'_, N>, Error> {
    table.select(w.ceiling, w.active, |o| {
        o.demand == 0
            || matches!(w.room, Room::Fresh(room) if o.demand <= room)
            || w.progress && w.active == 0 && o.spend == 1 && o.saving > o.transition
    })
}

const fn batch(starts: usize, demand: usize, saving: u64, transition: u64) -> Offer {
    Offer {
        spend: starts,
        demand,
        saving,
        transition,
    }
}
const WAIT: Offer = batch(0, 0, 0, 0);
const PAIR: Offer = batch(2, 2, 4, 1);
const SINGLE: Offer = batch(1, 1, 3, 1);
const WINDOW: Window = Window {
    active: 1,
    ceiling: 4,
    room: Room::Fresh(4),
    progress: false,
};

#[test]
fn a_fixed_price_table_is_not_the_menu_for_another_price() {
    let offers = [batch(1, 1, 5, 4), batch(1, 1, 2, 0), batch(1, 1, 1, 3)];
    let fixed = Table::<1, 1>::leaf(0, 0, &offers.map(Some)).unwrap();
    assert_eq!(fixed.plans()[0].selected, [Some(1)]);
    // A single common price cannot authorize two independent starts.
    assert_eq!(shortfall([1], [0], &[&[[0], [1]], &[[0], [1]]]), Ok([1]));
}

// Independent check waves. Dispatching a wave now saves its jobs one wait
// tick at their declared weights, at one point per group started. The last
// group has a required start in addition to the already live check.
type Waves = Table<4, 6>;
type Menus = [[Option<Offer>; 2]; 4];
const MENUS: Menus = [
    [Some(WAIT), Some(PAIR)],
    [Some(WAIT), Some(SINGLE)],
    [Some(WAIT), Some(PAIR)],
    [None, Some(batch(1, 0, 0, 1))],
];

fn wave(menus: &Menus, i: usize) -> Waves {
    Waves::leaf(i, 0, &menus[i]).unwrap()
}

fn join(a: &Waves, b: &Waves, work: &mut usize) -> Waves {
    *work += a.plans().len() * b.plans().len();
    a.join(b).unwrap()
}

// No subtree pruning. Enumerate all enabled tuples, including the mandatory
// start, and sum their bills independently of the planner.
fn exhaustive(menus: &Menus, window: Window) -> Option<Plan<4>> {
    let Room::Fresh(room) = window.room else {
        unreachable!()
    };
    (0..1 << menus.len())
        .filter_map(|mask: usize| {
            let selected = std::array::from_fn(|i| Some(mask >> i & 1));
            let mut offer = WAIT;
            for (menu, index) in menus.iter().zip(selected) {
                let job = menu[index?]?;
                offer.spend += job.spend;
                offer.demand += job.demand;
                offer.saving += job.saving;
                offer.transition += job.transition;
            }
            (offer.spend + window.active <= window.ceiling && offer.demand <= room)
                .then_some(Plan { selected, offer })
        })
        .min_by_key(|p| {
            (
                i128::from(p.offer.transition) - i128::from(p.offer.saving),
                p.selected,
            )
        })
}

fn check(menus: &Menus, tree: &Waves) {
    let max = WINDOW.active + MENUS.iter().map(|m| m[1].unwrap().spend).sum::<usize>();
    for room in 0..=max {
        let answers: Vec<_> = (0..=max)
            .map(|ceiling| {
                exhaustive(
                    menus,
                    Window {
                        ceiling,
                        room: Room::Fresh(room),
                        ..WINDOW
                    },
                )
            })
            .collect();
        for (ceiling, answer) in answers.iter().enumerate() {
            let got = select(
                tree,
                Window {
                    ceiling,
                    room: Room::Fresh(room),
                    ..WINDOW
                },
            );
            let Some(expected) = answer else {
                assert_eq!(
                    got.unwrap_err(),
                    if ceiling == 0 {
                        Error::Overcommitted(1)
                    } else {
                        Error::Shortfall(1)
                    }
                );
                continue;
            };
            let pick = got.unwrap();
            assert_eq!(pick.plan, expected);
            let first = answers.iter().position(|a| a == answer).unwrap();
            let last = answers.iter().rposition(|a| a == answer).unwrap();
            assert_eq!(
                (pick.first, pick.last),
                (first, if last == max { usize::MAX } else { last })
            );
        }
    }
}

#[test]
fn replacing_one_wave_reuses_only_unaffected_siblings() {
    let [a, b, c, d] = std::array::from_fn(|i| wave(&MENUS, i));
    let mut full = 0;
    let ab = join(&a, &b, &mut full);
    let cd = join(&c, &d, &mut full);
    let root = join(&ab, &cd, &mut full);
    let reversed = d.join(&b).unwrap().join(&c.join(&a).unwrap()).unwrap();
    let flat = a.join(&b).unwrap().join(&c).unwrap().join(&d).unwrap();
    for tree in [&root, &reversed, &flat] {
        check(&MENUS, tree);
    }
    let before = select(&root, WINDOW).unwrap();
    assert_eq!(before.plan.selected, [Some(0), Some(0), Some(1), Some(1)]);
    assert_eq!(
        (before.plan.offer.saving, before.plan.offer.transition),
        (4, 2)
    );
    // C's prerequisite disappears. A was tied with it, not interchangeable
    // with it. Rebuild from C's menu, not the old root winner.
    let mut changed = MENUS;
    changed[2][1] = None;
    let c = wave(&changed, 2);
    let mut path = 0;
    let cd = join(&c, &d, &mut path);
    let updated = join(&ab, &cd, &mut path);
    let mut rebuilt = 0;
    let [ra, rb, rc, rd] = std::array::from_fn(|i| wave(&changed, i));
    let fresh = join(
        &join(&ra, &rb, &mut rebuilt),
        &join(&rc, &rd, &mut rebuilt),
        &mut rebuilt,
    );
    for tree in [&updated, &fresh] {
        check(&changed, tree);
    }
    let after = select(&updated, WINDOW).unwrap();
    assert_eq!(after.plan.selected, [Some(1), Some(0), Some(0), Some(1)]);
    let messages = before
        .plan
        .selected
        .iter()
        .zip(after.plan.selected)
        .filter(|(a, b)| **a != *b)
        .count();
    assert_eq!((messages, full, path, rebuilt), (2, 14, 5, 9));
    println!(
        "table={} bytes; joint candidates initial={full} path={path} rebuilt={rebuilt}; changed owners={messages}",
        size_of::<Waves>()
    );
    // The previous winner alone overspends on the cut, then misses
    // profitable work on expansion. Reopening the same table needs no joins.
    let mut previous = *after.plan;
    let mut misses = 0;
    for ceiling in [3, 4, 7, 4] {
        let window = Window { ceiling, ..WINDOW };
        let resumed = *select(&updated, window).unwrap().plan;
        assert_eq!(resumed, *select(&fresh, window).unwrap().plan);
        assert_eq!(Some(resumed), exhaustive(&changed, window));
        misses += usize::from(previous != resumed);
        previous = resumed;
    }
    assert_eq!(misses, 4);
    let restored = join(&ab, &join(&wave(&MENUS, 2), &d, &mut path), &mut path);
    assert_eq!(select(&restored, WINDOW).unwrap(), before);
    check(&MENUS, &restored);
}

#[test]
fn an_indivisible_wave_can_beat_density_and_equal_division() {
    let [a, b, c, d] = std::array::from_fn(|i| wave(&MENUS, i));
    let joint = a.join(&b).unwrap().join(&c).unwrap().join(&d).unwrap();
    for free in 0..=5 {
        let window = Window {
            ceiling: free + 2,
            room: Room::Fresh(free),
            ..WINDOW
        };
        let best = select(&joint, window).unwrap().plan.offer;
        let mut remaining = free;
        let mut greedy = 0;
        // Whole waves in descending net saving per start, then leaf order.
        for offer in [SINGLE, PAIR, PAIR] {
            if offer.spend <= remaining {
                greedy += offer.saving - offer.transition;
                remaining -= offer.spend;
            }
        }
        let mut fixed = 0;
        for (i, offer) in [PAIR, SINGLE, PAIR].into_iter().enumerate() {
            let ceiling = free / 3 + usize::from(i < free % 3);
            let local = Window {
                ceiling,
                active: 0,
                ..window
            };
            let candidate = crate::admission::Offer {
                starts: offer.spend,
                demand: offer.demand,
                saving: offer.saving,
                transition: offer.transition,
            };
            if choose(local, &[candidate]).selected.is_some() {
                fixed += offer.saving - offer.transition;
            }
        }
        let pooled = best.saving + 1 - best.transition;
        println!("extra={free} pooled={pooled} greedy={greedy} fixed={fixed}");
        assert!(pooled >= greedy && pooled >= fixed);
        if free == 2 {
            assert_eq!((pooled, greedy, fixed), (3, 2, 2));
        }
        if free == 3 {
            assert_eq!((pooled, greedy, fixed), (5, 5, 2));
        }
    }
    // A local ceiling is a new constraint, not a change of parentheses.
    let only_c = select(
        &c,
        Window {
            active: 0,
            ceiling: 1,
            ..WINDOW
        },
    )
    .unwrap();
    assert_eq!(only_c.plan.selected[2], Some(0));
    assert_eq!(select(&joint, WINDOW).unwrap().plan.selected[2], Some(1));
}

#[test]
fn charge_a_shared_compile_once_or_refuse_the_join() {
    type Builds = Table<2, 4>;
    // Same demand, identical required output. A private job costs two;
    // both consumers can also use exactly the same three-unit artifact.
    let private = Some(batch(1, 1, 0, 2));
    let shared = Some(batch(1, 1, 0, 3));
    let menu = [private, shared];
    let a = Builds::leaf(0, 1, &menu).unwrap();
    let b = Builds::leaf(1, 1, &menu).unwrap();
    assert_eq!(
        a.plans()[0].offer.transition + b.plans()[0].offer.transition,
        4
    );
    assert_eq!(a.join(&b).unwrap_err(), Error::Overlap);
    // One caller enumerates the four *joint* alternatives by artifact ID.
    let choices = [[0, 1], [0, 2], [2, 1], [2, 2]];
    let joint = choices.map(|[x, y]| {
        let cost = [2, 2, 3];
        let jobs = 1 + usize::from(x != y);
        Some(batch(
            jobs,
            jobs,
            0,
            cost[x] + if x == y { 0 } else { cost[y] },
        ))
    });
    let bundle = Builds::leaf(0, 1, &joint).unwrap();
    let pick = select(&bundle, WINDOW).unwrap();
    assert_eq!(choices[pick.plan.selected[0].unwrap()], [2, 2]);
    assert_eq!(pick.plan.offer.transition, 3);
    // If the bill is elapsed time instead, concurrent private builds end
    // after two ticks. Neither total work nor two locally optimal rows encode it.
    let elapsed = choices.map(|[x, y]| [2, 2, 3][x].max([2, 2, 3][y]));
    assert_eq!(elapsed, [2, 3, 3, 3]);
    let tied = Builds::leaf(0, 0, &[private, private]).unwrap();
    let next = Builds::leaf(0, 0, &[None, private]).unwrap();
    assert_eq!(select(&tied, WINDOW).unwrap().plan.selected[0], Some(0));
    assert_eq!(select(&next, WINDOW).unwrap().plan.selected[0], Some(1));
}

#[test]
fn no_pressure_or_storage_shortcut_can_create_capacity() {
    type Small = Table<2, 2>;
    let idle = Window {
        active: 0,
        progress: true,
        room: Room::Stale,
        ..WINDOW
    };
    let menu = [Some(WAIT), Some(SINGLE)];
    let a = Small::leaf(0, 0, &menu).unwrap();
    let b = Small::leaf(1, 0, &menu).unwrap();
    assert_eq!(a.join(&b).unwrap_err(), Error::TableFull);
    assert_eq!(a.join(&a).unwrap_err(), Error::Overlap);
    assert_eq!(Small::leaf(1, 0, &[None]).unwrap_err(), Error::Empty);
    assert_eq!(Small::leaf(2, 0, &menu).unwrap_err(), Error::UnknownLeaf);
    assert_eq!(select(&a, idle).unwrap().plan.offer, SINGLE);
    let both = Waves::leaf(0, 0, &menu)
        .unwrap()
        .join(&Waves::leaf(1, 0, &menu).unwrap())
        .unwrap();
    assert_eq!(select(&both, idle).unwrap().plan.offer, SINGLE);
    let must = Small::leaf(1, 0, &[Some(PAIR)]).unwrap();
    assert_eq!(select(&must, idle), Err(Error::Inadmissible));
    let alternatives = [Some(SINGLE), Some(batch(1, 2, 5, 1))];
    let choices = Small::leaf(0, 0, &alternatives).unwrap();
    let narrow = Window {
        room: Room::Fresh(1),
        ..WINDOW
    };
    assert_eq!(select(&choices, narrow).unwrap().plan.offer, SINGLE);
    assert_eq!(select(&choices, WINDOW).unwrap().plan.offer.saving, 5);
    let huge = Small::leaf(0, 0, &[Some(batch(usize::MAX, 0, 1, 0))]).unwrap();
    assert_eq!(huge.join(&b).unwrap_err(), Error::Overflow);
    assert_eq!(select(&huge, WINDOW).unwrap_err(), Error::Overflow);
    for large in [
        batch(0, usize::MAX, 0, 0),
        batch(0, 0, u64::MAX, 0),
        batch(0, 0, 0, u64::MAX),
    ] {
        let overflow = Small::leaf(0, 0, &[Some(large)]).unwrap();
        assert_eq!(overflow.join(&b).unwrap_err(), Error::Overflow);
    }
    assert_eq!(
        select(
            &must,
            Window {
                ceiling: 1,
                ..WINDOW
            }
        )
        .unwrap_err(),
        Error::Shortfall(2)
    );
}

#[test]
fn idle_progress_needs_a_gain_even_when_the_start_is_required() {
    let idle = Window {
        ceiling: 1,
        active: 0,
        progress: true,
        room: Room::Fresh(1),
    };
    for saving in 0..=2 {
        let offer = batch(1, 1, saving, 1);
        let required = Table::<1, 1>::leaf(0, 0, &[Some(offer)]).unwrap();
        for room in [Room::Stale, Room::Fresh(0)] {
            let constrained = select(&required, Window { room, ..idle });
            if saving > offer.transition {
                assert_eq!(constrained.unwrap().plan.offer, offer);
            } else {
                assert_eq!(constrained, Err(Error::Inadmissible));
            }
        }
        assert_eq!(select(&required, idle).unwrap().plan.offer, offer);
    }
}

#[test]
fn two_safe_schedules_need_not_offer_independent_choice() {
    // Two live four-block builds briefly need two more blocks during a copy.
    let early = [2, 0];
    let late = [0, 2];
    let both = [early, late];
    let cap = [10; 2];
    let live = [8; 2];
    for (a, b) in [(early, late), (late, early)] {
        assert_eq!(shortfall(cap, live, &[&[a], &[b]]), Ok([0; 2]));
    }
    let mut worst = [0; 2];
    for a in both {
        for b in both {
            for i in 0..2 {
                worst[i] = worst[i].max((live[i] + a[i] + b[i]).saturating_sub(cap[i]));
            }
        }
    }
    assert_eq!(shortfall(cap, live, &[&both, &both]), Ok(worst));
    assert_eq!(worst, [2, 2]);
    assert_eq!(shortfall(cap, live, &[&[early], &[early]]), Ok([2, 0]));
    assert_eq!(shortfall(cap, live, &[&[]]), Err(Error::Empty));
    assert_eq!(
        shortfall(cap, [usize::MAX, 0], &[&both]),
        Err(Error::Overflow)
    );
}

// The host, not the planner, attests the end of one outstanding use. A
// restart must preserve these identities, not only how many are active.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Ticket {
    slot: usize,
    owner: char,
    generation: usize,
}

fn release(slots: &mut [Option<Ticket>], receipt: Ticket) -> bool {
    let current = &mut slots[receipt.slot];
    if *current != Some(receipt) {
        return false;
    }
    *current = None;
    true
}

#[test]
fn reversing_a_partial_transfer_waits_for_the_right_release() {
    let old = Ticket {
        slot: 0,
        owner: 'A',
        generation: 1,
    };
    let kept = Ticket { slot: 1, ..old };
    let other = Ticket {
        slot: 2,
        owner: 'C',
        ..old
    };
    let mut slots = [Some(old), Some(kept), Some(other)];
    let accept = |tickets: &[Option<Ticket>], ceiling| {
        let active = tickets.iter().flatten().count();
        let required = Waves::leaf(0, 0, &[Some(SINGLE)]).unwrap();
        select(
            &required,
            Window {
                active,
                ceiling,
                ..WINDOW
            },
        )
        .map(|p| p.first)
    };
    assert_eq!(accept(&slots, 2), Err(Error::Overcommitted(1)));
    assert!(release(&mut slots, old));
    assert_eq!(accept(&slots, 2), Err(Error::Shortfall(1)));
    assert_eq!(accept(&slots, 3), Ok(3));
    let moved = Ticket {
        owner: 'B',
        generation: 2,
        ..old
    };
    slots[0] = Some(moved);

    // Reverse the decision while B is still draining. Reopen the snapshot.
    let mut reopened = slots;
    assert!(!release(&mut reopened, old));
    assert_eq!(accept(&reopened, 3), Err(Error::Shortfall(1)));
    // C can finish and start again without waiting for B.
    assert!(release(&mut reopened, other));
    assert_eq!(accept(&reopened, 3), Ok(3));
    let sibling = Ticket {
        generation: 2,
        ..other
    };
    reopened[2] = Some(sibling);
    assert_eq!(accept(&reopened, 3), Err(Error::Shortfall(1)));
    assert!(release(&mut reopened, moved));
    assert_eq!(accept(&reopened, 3), Ok(3));
    let restored = Ticket {
        generation: 3,
        ..old
    };
    reopened[0] = Some(restored);
    for stale in [old, moved] {
        assert!(!release(&mut reopened, stale));
    }
    assert_eq!(reopened, [Some(restored), Some(kept), Some(sibling)]);
    assert_eq!(accept(&reopened, 3), Err(Error::Shortfall(1)));
}

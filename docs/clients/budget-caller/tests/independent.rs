// Check independently of the fixture's host policy.
#![no_std]
use morph::menu::{Offer, Table, single};
use morph::partition::{
    Partition,
    ordered::{Cut, Span, minimize},
};

#[test]
fn independent_menus_and_a_single_stream() {
    let wait = Some(Offer::default());
    let a = Offer {
        spend: 2,
        saving: 3,
        ..Offer::default()
    };
    let b = Offer {
        spend: 1,
        saving: 2,
        ..Offer::default()
    };
    let left = [wait, None, Some(a)];
    let right = [wait, Some(b)];
    let joint = Table::<2, 4>::leaf(0, 0, &left)
        .unwrap()
        .join(&Table::leaf(1, 0, &right).unwrap())
        .unwrap();
    let pick = joint.select(2, 0, |_| true).unwrap();
    assert_eq!(
        (pick.plan.selected, pick.first, pick.last),
        ([Some(2), Some(0)], 2, 2)
    );
    let offers = [wait, None, Some(a), Some(b), Some(b)];
    assert_eq!(single(offers), Some((2, a))); // infeasible without the caller's filter
    let held = 2;
    for (ceiling, may_wait, expected) in [(3, true, Some(3)), (2, true, Some(0)), (2, false, None)]
    {
        let room = ceiling - held;
        let direct = offers
            .into_iter()
            .enumerate()
            .filter_map(|(i, entry)| entry.map(|offer| (i, offer)))
            .filter(|&(i, offer)| (i != 0 || may_wait) && offer.spend <= room)
            .min_by_key(|&(i, offer)| (i128::from(offer.transition) - i128::from(offer.saving), i));
        let feasible = core::array::from_fn::<_, 5, _>(|i| {
            offers[i].filter(|offer| offer.spend <= room && (i != 0 || may_wait))
        });
        assert_eq!(direct.map(|(i, _)| i), expected);
        assert_eq!(single(feasible), direct);
    }
}

#[test]
fn replay_after_restart() {
    let ends = {
        let mut scratch = [Cut::default(); 3];
        let plan = minimize(3, &mut scratch, |start| {
            move |end| {
                if start == 0 && end == 3 {
                    Span::End
                } else {
                    Span::Cost(1)
                }
            }
        })
        .unwrap();
        assert_eq!(plan.cost(), 2);
        let mut spans = plan.ranges();
        let ends: [u64; 2] = core::array::from_fn(|_| spans.next().unwrap().end as u64);
        assert_eq!(spans.next(), None);
        ends
    };
    let restored = Partition::from_ends(&ends).unwrap();
    assert_eq!(restored.range(0), Some(0..2));
    assert_eq!(restored.range(1), Some(2..3));
}

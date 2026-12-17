//! Which picks and permanent grants survive a change of grid?
use morph::{credit::serve, partition::Partition};
use std::cmp::Reverse;

fn pick(owed: &mut [i64; 3], [a, b, c]: [u64; 3]) -> usize {
    let ends = [a, a + b, a + b + c];
    serve(owed, Partition::from_ends(&ends).unwrap()).unwrap()
}

// Exact debts are on the common grid. One new tick is `scale` old subunits.
fn split(exact: [i64; 3], scale: i64) -> ([usize; 3], [i64; 3]) {
    let mut order = [0, 1, 2];
    order.sort_unstable_by_key(|&i| (Reverse(exact[i].rem_euclid(scale)), i));
    (order, order.map(|i| exact[i].div_euclid(scale)))
}

fn rows(total: u64) -> impl Iterator<Item = [u64; 3]> {
    (0..=total).flat_map(move |a| (0..=total - a).map(move |b| [a, b, total - a - b]))
}

#[test]
fn a_fixed_residue_order_preserves_each_pick_and_successor() {
    for old in 1..=10 {
        for opening in rows(old) {
            let mut debt = [0; 3];
            pick(&mut debt, opening);
            for new in 1..=5 {
                let start = debt.map(|b| b * new as i64);
                let scale = old as i64;
                let (order, initial) = split(start, scale);
                let step = |mut exact, mut floors, widths: [u64; 3]| {
                    let winner = pick(&mut exact, widths.map(|w| w * old));
                    let slot = pick(&mut floors, order.map(|i| widths[i]));
                    assert_eq!(order[slot], winner);
                    assert_eq!((order, floors), split(exact, scale));
                    (exact, floors)
                };
                for first in rows(new) {
                    let (exact, floors) = step(start, initial, first);
                    for second in rows(new) {
                        step(exact, floors, second);
                    }
                }
            }
        }
    }
}

#[test]
fn the_order_matters_now_and_the_fractions_can_matter_again() {
    let halves = [1, 1, 0];
    let openings = [[2, 3, 5], [3, 2, 5], [1, 4, 5]].map(|opening| {
        let mut tenths = [0; 3];
        assert_eq!(pick(&mut tenths, opening), 2);
        tenths
    });
    let mut histories = openings;
    let mut floors = histories.map(|row| row.map(|b| b.div_euclid(5)));
    assert_eq!(floors, [[0, 0, -1]; 3]);
    assert_eq!(pick(&mut floors[0], halves), 0);
    let widths = halves.map(|w| w * 5);
    let winners = histories.each_mut().map(|row| pick(row, widths));
    assert_eq!(winners, [1, 0, 1]);

    let [left, _, right] = histories;
    assert_eq!(split(left, 5), split(right, 5));
    // Twentieths can express both the old debts and quarter widths (0, 3, 1).
    let next = [left, right].map(|row| pick(&mut row.map(|b| b * 2), [0, 15, 5]));
    assert_eq!(next, [0, 1]);

    // Convert once to fourths. Keep twentieths only as an independent oracle.
    for (i, priority) in [(0, [0, 1, 2]), (2, [1, 0, 2])] {
        let mut exact = openings[i].map(|b| b * 2);
        let (order, mut saved) = split(exact, 5);
        assert_eq!(order, priority);
        assert_eq!(saved, order.map(|j| [0, 1, -2][j]));
        for (total, widths) in [(2, halves), (4, [0, 3, 1]), (2, halves)] {
            let winner = pick(&mut exact, widths.map(|w| w * (20 / total)));
            let slot = pick(&mut saved, order.map(|j| widths[j] * (4 / total)));
            assert_eq!(order[slot], winner);
            assert_eq!((order, saved), split(exact, 5));
        }
    }
}

// Enumerate actual assignments, independently of the rounding test.
fn fits(t: u64, claims: [u64; 3], locked: [u64; 3]) -> bool {
    let limit = t - t.div_ceil(3);
    rows(claims.iter().sum::<u64>() / t).any(|paid| {
        (0..3).all(|i| paid[i] >= locked[i] && claims[i].abs_diff(t * paid[i]) <= limit)
    })
}

#[test]
fn two_more_grants_expose_every_unsafe_lock_on_three_recipients() {
    for t in 1u64..=6 {
        let h = t.div_ceil(3) as i64 - 1;
        for claims in rows(2 * t) {
            for locked in (0..=2).flat_map(rows) {
                if !fits(t, claims, locked) {
                    continue;
                }
                let forced: i64 = (0..3)
                    .map(|i| ((t * locked[i]) as i64 - claims[i] as i64).max(h))
                    .sum();
                let safe = (1..=2).all(|b| {
                    rows(b * t)
                        .all(|extra| fits(t, std::array::from_fn(|i| claims[i] + extra[i]), locked))
                });
                assert_eq!(safe, forced < t as i64, "{t}: {claims:?} {locked:?}");
            }
        }
    }
}

#[test]
fn c_can_keep_the_fifth_turn_allocation_only_on_the_promised_grid() {
    let c = [0, 0, 1];
    let shares = [5, 3, 1];
    let after = |turn: u64, scale: u64, extra: [u64; 3]| {
        std::array::from_fn(|i| turn * scale * shares[i] + extra[i])
    };
    assert!(fits(9, after(4, 1, [0; 3]), c));
    assert!(!fits(9, after(4, 1, [5, 4, 0]), c));
    for extra in (0..=2).flat_map(|n| rows(9 * n)) {
        assert!(fits(9, after(5, 1, extra), c));
    }
    let sixth = after(5, 2, [17, 1, 0]);
    assert!(fits(18, sixth, [0; 3]));
    assert!(!fits(18, sixth, c));
}

#[cfg(feature = "experimental-grants")]
#[test]
fn the_next_pick_depends_on_whether_c_actually_gave_the_unit_back() {
    use morph::experimental::grants::{Error, Queue, repair};

    let mut owed = [0; 3];
    for expected in [0, 1, 0, 2, 0] {
        let winner = pick(&mut owed, [5, 3, 1]);
        assert_eq!(winner, expected);
    }
    owed = owed.map(|b| 2 * b);
    let sixth = pick(&mut owed, [17, 1, 0]);
    assert_eq!(sixth, 0);
    assert_eq!(owed, [-5, 13, -8]);

    let queues = |donor| {
        [0, 1, 2].map(|i| Queue {
            movable: u64::from(i == donor),
            owed: owed[i],
        })
    };
    let live = queues(2);
    let owners = live.map(|q| q.within(18, 12).unwrap());
    assert_eq!(
        repair(&owners, 1, 0, None),
        Err(Error::BudgetExceeded { minimum: 1 })
    );
    let mut plan = [0; 3];
    assert_eq!(repair(&owners, 1, 1, Some(&mut plan)), Ok(1));
    assert_eq!(plan, [0, 1, 0]);
    // Same debt and one movable unit, but A's instead of C's.
    let wrong = queues(0).map(|q| q.within(18, 12).unwrap());
    assert_eq!(repair(&wrong, 1, 6, None), Err(Error::Infeasible));

    let mut applied = std::array::from_fn(|i| live[i].reassigned(18, plan[i]).unwrap().owed);
    assert_eq!(applied, [-5, -5, 10]);
    assert_eq!(pick(&mut owed, [6; 3]), 1);
    assert_eq!(pick(&mut applied, [6; 3]), 2);
    assert_eq!(applied, [1, 1, -2]);
    assert_eq!(owed, applied);
}

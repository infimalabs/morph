//! Does retaining the last tournament replace either consumer's scan?
#[path = "frontier/cost.rs"]
mod cost;
#[path = "frontier/pinned.rs"]
mod pinned;
#[allow(dead_code)]
mod support;
#[path = "frontier/tree.rs"]
mod tree;

use tree::{Tree, space};

#[test]
fn edits_match_a_fresh_scan_in_both_orders() {
    for n in 0..=65 {
        let mut expected = vec![Some(0); n];
        let mut entries = expected.clone();
        let mut nodes = vec![usize::MAX; space(n).unwrap()];
        for reverse in [false, true] {
            let order = |x: &i32| if reverse { -*x } else { *x };
            let scan = |rows: &[Option<i32>]| {
                (0..n)
                    .filter(|&i| rows[i].is_some())
                    .min_by_key(|&i| order(rows[i].as_ref().unwrap()))
            };
            let mut tree = Tree::new(&mut entries, &mut nodes, Option::as_ref, |a, b| {
                order(a).cmp(&order(b))
            })
            .unwrap();
            assert_eq!(tree.winner(), scan(&expected));
            for step in 0..n * 4 {
                let i = step % n;
                let key = match step / n {
                    0 => None,
                    1 => Some(i as i32),
                    2 => Some(1 - i as i32),
                    _ => Some((i % 3) as i32),
                };
                expected[i] = key;
                *tree.edit(i) = key;
                assert_eq!(tree.winner(), scan(&expected));
            }
        }
    }
}

#[test]
fn winner_alone_loses_the_next_choice() {
    for (mut rows, next) in [([0, 1, 2], 1), ([0, 2, 1], 2)] {
        let mut nodes = [0; 2];
        let mut tree = Tree::new(&mut rows, &mut nodes, |x| Some(x), Ord::cmp).unwrap();
        assert_eq!(tree.winner(), Some(0));
        *tree.edit(0) = 3;
        assert_eq!(tree.winner(), Some(next));
        *tree.edit(1) = 4;
        *tree.edit(2) = 5;
        assert_eq!(tree.winner(), Some(0));
    }
}

#[test]
fn refuse_before_inspecting_entries_or_writing_short_scratch() {
    let mut short = [99];
    let mut entries = [1, 2, 3];
    assert!(Tree::new(&mut entries, &mut short, |x| Some(x), |_, _| panic!()).is_none());
    assert_eq!(short, [99]);
    let max = usize::MAX / 2;
    assert_eq!(space(max), Some(max - 1));
    assert_eq!(space(max + 1), None);
    assert_eq!(space(usize::MAX), None);
}

#[test]
fn one_replacement_only_replays_its_ancestors() {
    use std::cell::Cell;

    for n in 2_usize..=65 {
        let mut rows = vec![0; n];
        let mut nodes = vec![0; n - 1];
        let comparisons = Cell::new(0);
        let mut tree = Tree::new(
            &mut rows,
            &mut nodes,
            |x| Some(x),
            |a, b| {
                comparisons.set(comparisons.get() + 1);
                a.cmp(b)
            },
        )
        .unwrap();
        assert_eq!(comparisons.take(), n - 1);
        for i in 0..n {
            assert_eq!(tree.winner(), Some(i));
            assert_eq!(comparisons.take(), 0);
            *tree.edit(i) = 1;
            assert_eq!(tree.winner(), Some((i + 1) % n));
            assert!(comparisons.take() <= n.next_power_of_two().ilog2() as usize);
        }
    }
}

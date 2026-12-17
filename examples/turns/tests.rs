use super::*;

const SHORT: u64 = 20_000;

fn shapes() -> Vec<(Shape, u32)> {
    let four = Shape::Fork(vec![
        (4.0, chain(3, 1.0, 3.0)),
        (2.0, Shape::Leaf),
        (1.0, balanced(1, &[5.0, 2.0, 1.0])),
        (1.0, Shape::Leaf),
    ]);
    vec![
        (balanced(4, &[1.0, 1.0]), 1),
        (balanced(3, &[3.0, 1.0]), 2),
        (balanced(2, &[5.0, 2.0, 1.0]), 3),
        (chain(10, 1.0, 15.0), 4),
        (chain(8, 3.0, 5.0), 3),
        (four, 3),
    ]
}

/// `1/2 + ... + 1/n` and `1 - 1/n` as multiples of `1 / 720720`, n up to 16.
fn flat_limit(n: usize) -> (i128, i128) {
    let unit = 720_720;
    (
        (2..=n as i128).map(|k| unit / k).sum(),
        unit - unit / n as i128,
    )
}

#[test]
fn every_fork_hands_out_the_whole_and_refuses_what_it_cannot_hold() {
    for (shape, bits) in shapes() {
        let tree = Tree::new(&shape, bits).unwrap();
        assert_eq!(tree.leaf_ends().last(), Some(&tree.whole()));
    }
    assert!(Tree::new(&Shape::Leaf, 4).is_none());
    assert!(Tree::new(&balanced(2, &[0.0, 0.0]), 4).is_none());
    assert!(Tree::new(&chain(14, 1.0, 15.0), 4).is_some());
    assert!(Tree::new(&chain(15, 1.0, 15.0), 4).is_none());
}

#[test]
fn fork_by_fork_stays_inside_the_limit_proved_for_fixed_shares() {
    for (shape, bits) in shapes() {
        let tree = Tree::new(&shape, bits).unwrap();
        let limits = tree.nested_limits().unwrap();
        let (meter, _) = run(tree, Rule::Nested, SHORT, steady);
        for (leaf, &(behind, ahead)) in limits.iter().enumerate() {
            assert!(
                12 * meter.behind[leaf] as u128 <= behind,
                "leaf {leaf} behind"
            );
            assert!(12 * meter.ahead[leaf] as u128 <= ahead, "leaf {leaf} ahead");
        }
    }
    // The limit is not slack: a short chain's deepest leaf comes within a
    // twentieth of it in this run.
    let tree = Tree::new(&chain(4, 1.0, 15.0), 4).unwrap();
    let limit = tree.nested_limits().unwrap()[4].0;
    let (meter, _) = run(tree, Rule::Nested, SHORT, steady);
    assert!(20 * 12 * meter.behind[4] as u128 >= 19 * limit);
}

#[test]
fn the_flat_list_stays_inside_the_kernel_limit_whatever_the_shares_do() {
    for (shape, bits) in shapes() {
        let tree = Tree::new(&shape, bits).unwrap();
        let (whole, (behind, ahead)) = (i128::from(tree.whole()), flat_limit(tree.leaves.len()));
        let (meter, _) = run(tree, Rule::Flat, SHORT, steady);
        assert!(
            meter
                .behind
                .iter()
                .all(|&lag| 720_720 * lag <= behind * whole)
        );
        assert!(
            meter
                .ahead
                .iter()
                .all(|&lag| 720_720 * lag <= ahead * whole)
        );
    }
    let (behind, ahead) = flat_limit(3);
    for opponent in [
        Opponent::LowFirst,
        Opponent::HighFirst,
        Opponent::PassedOver,
    ] {
        let (most_behind, most_ahead, whole) = opposed(Rule::Flat, SHORT, opponent).unwrap();
        assert!(720_720 * most_behind <= behind * i128::from(whole));
        assert!(720_720 * most_ahead <= ahead * i128::from(whole));
    }
}

#[test]
fn a_chain_puts_its_deepest_leaf_turns_behind_fork_by_fork_but_not_in_a_flat_list() {
    let lag = |rule| {
        let tree = Tree::new(&chain(12, 1.0, 15.0), 4).unwrap();
        let whole = i128::from(tree.whole());
        let (meter, _) = run(tree, rule, SHORT, steady);
        (meter.behind[12], meter.ahead[12], whole)
    };
    let (behind, ahead, whole) = lag(Rule::Nested);
    assert!(behind > 3 * whole && ahead > 3 * whole);
    let (behind, ahead, whole) = lag(Rule::Flat);
    assert!(behind < whole && ahead < whole);
}

#[test]
fn a_share_that_alternates_with_the_root_starves_a_leaf_fork_by_fork() {
    // v earns 1/4 of a turn a turn and is served on one turn in eight.
    let (behind, _, whole) = opposed(Rule::Nested, 8_000, Opponent::LowFirst).unwrap();
    assert_eq!(behind, 1_000 * i128::from(whole));
    let (_, ahead, whole) = opposed(Rule::Nested, 8_000, Opponent::HighFirst).unwrap();
    assert!(ahead >= 1_000 * i128::from(whole));
}

#[test]
fn gap_credits_match_charging_every_node_even_when_its_fork_sleeps() {
    for (shape, bits) in shapes() {
        let mut tree = Tree::new(&shape, bits).unwrap();
        let mut gaps = vec![0; tree.leaves.len() - 1];
        let mut owed = vec![0_i128; tree.kids.len()];
        for turn in 0..512 {
            let fork = turn % tree.kids.len();
            let n = tree.kids[fork].len();
            if n > 0 {
                let mut weights = [1.0; 4];
                weights[(turn / tree.kids.len()) % n] = (turn % 7) as f64;
                tree.retune(&mut gaps, fork, &weights[..n]);
            }
            // Slow control: explicitly earn every path product, then spend
            // one whole at every node on the selected path.
            for (node, debt) in owed.iter_mut().enumerate() {
                *debt += i128::from(tree.share(node));
            }
            let mut node = 0;
            loop {
                owed[node] -= i128::from(tree.whole());
                let Some(&kid) = tree.kids[node].iter().min_by_key(|&&i| -owed[i]) else {
                    break;
                };
                node = kid;
            }
            assert_eq!(tree.grant(&mut gaps), tree.place[node]);
            for (node, &debt) in owed.iter().enumerate() {
                assert_eq!(tree.lag(&gaps, node), debt);
            }
        }
    }
}

#[test]
fn gap_credits_retain_an_edit_between_visits_across_restart() {
    let run = |middle: [f64; 2]| {
        let mut tree = Tree::new(&opponent_tree(), 2).unwrap();
        let mut gaps = [0; 2];
        tree.retune(&mut gaps, 1, &[0.0, 1.0]);
        assert_eq!(tree.grant(&mut gaps), 1);
        tree.retune(&mut gaps, 1, &middle);
        assert_eq!(tree.grant(&mut gaps), 2);
        tree.retune(&mut gaps, 1, &[0.0, 1.0]);
        gaps
    };
    let mut same = run([0.0, 1.0]);
    let mut changed = run([1.0, 1.0]);
    let mut restored = Tree::new(&opponent_tree(), 2).unwrap();
    restored.set(2, 0.0);
    assert_eq!(restored.grant(&mut same), 1);
    assert_eq!(restored.grant(&mut changed), 0);

    let mut alternating = Tree::new(&opponent_tree(), 2).unwrap();
    let mut gaps = [0; 2];
    for weights in [[1.0, 3.0], [3.0, 1.0]].into_iter().cycle().take(8) {
        alternating.retune(&mut gaps, 1, &weights);
        alternating.grant(&mut gaps);
    }
    assert_eq!(gaps, [0; 2]); // no drift, unlike the visit-only rule
}

#[test]
fn gap_credits_pay_the_sharp_price_of_preserving_the_root_choice() {
    for bits in 1..=28 {
        let mut tree = Tree::new(&opponent_tree(), bits).unwrap();
        let mut gaps = [0; 2];
        let mut flat = Turns::new(Rule::Flat, &tree, 1);
        let unit = 1_u64 << bits;
        tree.retune(&mut gaps, 1, &[1.0, 1.0]);
        flat.refresh(&tree);
        assert_eq!(tree.grant(&mut gaps), 0);
        assert_eq!(flat.next(&tree), Some(2));
        tree.retune(&mut gaps, 0, &[(unit - 1) as f64, 1.0]);
        tree.retune(&mut gaps, 1, &[0.0, 1.0]);
        flat.refresh(&tree);
        assert_eq!(tree.grant(&mut gaps), 2);
        assert_eq!(flat.next(&tree), Some(1));
        let whole = i128::from(tree.whole());
        assert_eq!(tree.lag(&gaps, 3), 5 * whole / 4 - i128::from(unit));
    }
}

// Ordered positive ends, full binary tree, known prime-power grid.
// Emit a fork only when its left width is exact. No search over roots.
fn recover<T>(
    ends: &[u64],
    grid: u64,
    leaf: impl Fn() -> T,
    fork: impl Fn(T, u64, T) -> T,
) -> Option<T> {
    let mut stack: Vec<(u64, T)> = Vec::new();
    let mut start = 0;
    for &end in ends {
        if end <= start {
            return None;
        }
        let (mut mass, mut branch) = (end - start, leaf());
        while let Some(&(left, _)) = stack.last() {
            let total = left + mass;
            let scaled = u128::from(grid) * u128::from(left);
            if !scaled.is_multiple_of(total.into()) {
                break;
            }
            let width = (scaled / u128::from(total)) as u64;
            branch = fork(stack.pop().unwrap().1, width, branch);
            mass = total;
        }
        stack.push((mass, branch));
        start = end;
    }
    let (_, root) = stack.pop()?;
    stack.is_empty().then_some(root)
}

// Independent top-down count: try every boundary and every issued width.
fn count(ends: &[u64], start: u64, grid: u64) -> usize {
    if ends.len() == 1 {
        return 1;
    }
    let mass = ends.last().unwrap() - start;
    (1..ends.len())
        .map(|i| {
            let cut = ends[i - 1];
            if (1..grid).any(|w| mass * w == grid * (cut - start)) {
                count(&ends[..i], start, grid) * count(&ends[i..], cut, grid)
            } else {
                0
            }
        })
        .sum()
}

#[test]
fn gap_credits_recover_exactly_the_possible_layouts() {
    for grid in [2, 3, 4, 5, 8, 9] {
        for mask in 1_u32..1 << 12 {
            let ends: Vec<_> = (1..=12).filter(|n| mask & (1 << (n - 1)) != 0).collect();
            let accepted = recover(&ends, grid, || (), |_, _, _| ()).is_some();
            assert_eq!(count(&ends, 0, grid), usize::from(accepted));
        }
    }
}

// A preorder mixed-radix number, least significant digit first. Also
// return the number of layouts and deepest scale carrying a choice.
fn unpack(
    scales: &[u32],
    base: u32,
    p: u64,
    w: u32,
    code: &mut u64,
) -> Option<(Shape, u64, Option<u32>)> {
    let Some((i, &e)) = scales.iter().enumerate().min_by_key(|&(_, s)| s) else {
        return Some((Shape::Leaf, 1, None));
    };
    if e <= base || e - base > w {
        return None;
    }
    let units = p.pow(e - base);
    let radix = units - units / p;
    let digit = *code % radix;
    *code /= radix;
    let left = 1 + digit + digit / (p - 1);
    let (a, m, l) = unpack(&scales[..i], e, p, w, code)?;
    let (b, n, r) = unpack(&scales[i + 1..], e, p, w, code)?;
    let pair = vec![(left as f64, a), ((units - left) as f64, b)];
    Some((
        Shape::Fork(pair),
        radix * m * n,
        l.max(r).max((radix > 1).then_some(e)),
    ))
}

// Trusted scales and total, inside the correction radius. Pass the
// corrected total down, never the sum of the damaged receipts.
fn repair_counts(scales: &[u32], base: u32, p: u64, total: u64, counts: &mut [u64]) {
    let Some((i, &e)) = scales.iter().enumerate().min_by_key(|&(_, s)| s) else {
        counts[0] = total;
        return;
    };
    let (left, right) = counts.split_at_mut(i + 1);
    let units = p.pow(e - base);
    let step = total / units;
    let a = if units == 2 {
        1 // forced, even if this entire branch lost its receipts
    } else {
        let twice = total + left.iter().sum::<u64>() - right.iter().sum::<u64>();
        if p == 2 {
            1 + 2 * (twice / (4 * step)) // nearest odd numerator
        } else {
            (twice + step) / (2 * step) // nearest integer
        }
    };
    repair_counts(&scales[..i], e, p, a * step, left);
    repair_counts(&scales[i + 1..], e, p, total - a * step, right);
}

#[test]
fn gap_credits_recover_every_scale_payload_by_the_last_denominator() {
    use std::collections::BTreeMap;

    for (p, w) in [(2_u64, 1), (2, 2), (3, 1)] {
        let grid = p.pow(w);
        let whole = grid.pow(3); // four leaves, at most three forks deep
        let mut possible = BTreeMap::new();
        for a in 1..whole {
            for b in a + 1..whole {
                for c in b + 1..whole {
                    if count(&[a, b, c, whole], 0, grid) != 0 {
                        let scales = [a, b, c].map(|x| {
                            (1..=3 * w)
                                .find(|e| (x * p.pow(*e)).is_multiple_of(whole))
                                .unwrap()
                        });
                        possible.insert([a, b, c], scales);
                    }
                }
            }
        }
        for mut index in 0..(3 * w).pow(3) {
            let scales = std::array::from_fn::<_, 3, _>(|_| {
                let e = 1 + index % (3 * w);
                index /= 3 * w;
                e
            });
            let Some((_, size, deepest)) = unpack(&scales, 0, p, w, &mut 0) else {
                continue;
            };
            let deadline = p.pow(*scales.iter().max().unwrap());
            let predicted = deepest.map(|e| (if p == 2 { 2 } else { 1 }) * (deadline / p.pow(e)));
            let mut histograms: Vec<[u64; 4]> = Vec::new();
            let mut closest = None;
            for payload in 0..size {
                let mut code = payload;
                let (shape, ..) = unpack(&scales, 0, p, w, &mut code).unwrap();
                assert_eq!(code, 0);
                let tree = Tree::on_grid(&shape, grid).unwrap();
                let mut gaps = [0; 3];
                let mut paid = [0; 4];
                for t in 0..deadline {
                    let winner = tree.grant(&mut gaps);
                    if p == 2 && scales == [2, 1, 3] && t < 2 {
                        assert_eq!(winner, [0, 3 - payload as usize][t as usize]);
                    }
                    paid[winner] += 1;
                }
                assert_eq!(gaps, [0; 3]);
                let mut prefix = 0;
                for (n, end) in paid.into_iter().zip(tree.leaf_ends()) {
                    prefix += n * (whole / deadline);
                    assert_eq!(prefix, end * (whole / tree.whole()));
                }
                for other in &histograms {
                    let moves = (0..4).map(|i| other[i].abs_diff(paid[i])).sum::<u64>() / 2;
                    closest = Some(closest.map_or(moves, |d: u64| d.min(moves)));
                }
                histograms.push(paid);
                // Four periods guarantee room for one loss and one
                // substitution even for the closest odd-prime layouts.
                let original = paid.map(|n| 4 * n);
                for lost in 0..4 {
                    for from in 0..4 {
                        for to in 0..4 {
                            let mut report = original;
                            report[lost] -= 1;
                            report[from] -= 1;
                            report[to] += 1;
                            repair_counts(&scales, 0, p, 4 * deadline, &mut report);
                            assert_eq!(report, original);
                        }
                    }
                }
                let [x, y, z, _] = paid.map(|n| n * (whole / deadline));
                assert_eq!(possible.remove(&[x, x + y, x + y + z]), Some(scales));
            }
            assert_eq!(closest, predicted);
        }
        assert!(possible.is_empty());
    }
}

fn restore(ends: &[u64], grid: u64) -> Option<Tree> {
    // These small issued widths are exactly representable as fresh weights.
    let shape = recover(
        ends,
        grid,
        || Shape::Leaf,
        |l, w, r| Shape::Fork(vec![(w as f64, l), ((grid - w) as f64, r)]),
    )?;
    Tree::on_grid(&shape, grid)
}

#[test]
fn gap_credits_recover_below_the_receipt_limit_but_timestamps_can_do_better() {
    let scales = [3, 2, 3];
    let tapes = [0, 1].map(|payload| {
        let mut code = payload;
        let (shape, ..) = unpack(&scales, 0, 2, 2, &mut code).unwrap();
        let tree = Tree::on_grid(&shape, 4).unwrap();
        let mut gaps = [0; 3];
        let tape: [usize; 8] = std::array::from_fn(|_| tree.grant(&mut gaps));
        let mut paid = [0_u64; 4];
        for leaf in tape {
            paid[leaf] += 1;
        }
        // Two lost and one moved: the same report fits both layouts.
        let common = [1_u64, 2, 1, 2];
        assert_eq!(paid, [[1, 1, 3, 3], [3, 3, 1, 1]][payload as usize]);
        assert_eq!(paid.iter().sum::<u64>() - common.iter().sum::<u64>(), 2);
        assert_eq!(
            (0..4)
                .map(|i| common[i].saturating_sub(paid[i]))
                .sum::<u64>(),
            1
        );

        // One lost and one moved: restore without consulting the tape.
        let mut report = paid;
        report[0] -= 1;
        report[1] -= 1;
        report[2] += 1;
        repair_counts(&scales, 0, 2, 8, &mut report);
        let mut end = 0;
        let ends = report.map(|n| {
            end += n;
            end
        });
        let resumed = restore(&ends, 4).unwrap();
        assert_eq!(resumed.grant(&mut [0; 3]), tree.grant(&mut gaps));
        tape
    });
    assert!(tapes[0].iter().zip(tapes[1]).all(|(&a, b)| a != b));
}

#[test]
fn gap_credits_recover_the_next_payment_not_the_tuning_weights() {
    for (shape, grid) in [
        (chain(8, 1.0, 2.0), 3),
        (asymmetric(&[1.0, 3.0]), 4),
        (balanced(3, &[2.0, 7.0]), 9),
    ] {
        let mut tree = Tree::on_grid(&shape, grid).unwrap();
        let mut gaps = vec![0; tree.leaves.len() - 1];
        for _ in 0..17 {
            tree.grant(&mut gaps);
        }
        tree.retune(&mut gaps, 0, &[5.0, 4.0]);
        let ends = tree.leaf_ends();
        let rebuilt = restore(&ends, grid).unwrap();
        assert_eq!(rebuilt.whole(), tree.whole());
        assert_eq!(rebuilt.kids, tree.kids);
        assert_eq!(rebuilt.width, tree.width);
        let mut resumed = gaps.clone();
        for _ in 0..64 {
            assert_eq!(rebuilt.grant(&mut resumed), tree.grant(&mut gaps));
            assert_eq!(resumed, gaps);
        }
    }

    // Same masses and even the same powers of two at the leaves.
    let a = restore(&[1, 4, 6, 7, 8], 4).unwrap();
    let b = restore(&[1, 2, 4, 7, 8], 4).unwrap();
    assert_ne!(a.kids, b.kids);
    assert_eq!(a.grant(&mut [0; 4]), 1);
    assert_eq!(b.grant(&mut [0; 4]), 0);

    let with_zero = brackets([1, 0, 1], || Shape::Leaf);
    let [left, right] = with_zero.map(|s| Tree::on_grid(&s, 2).unwrap());
    assert_eq!(left.leaf_ends(), right.leaf_ends());
    assert_ne!(left.kids, right.kids);
    assert!(restore(&left.leaf_ends(), 2).is_none());
}

fn brackets([x, y, z]: [u64; 3], middle: impl Fn() -> Shape) -> [Shape; 2] {
    use Shape::{Fork, Leaf};
    let pair = |a: u64, left, b: u64, right| Fork(vec![(a as f64, left), (b as f64, right)]);
    [
        pair(x + y, pair(x, Leaf, y, middle()), z, Leaf),
        pair(x, Leaf, y + z, pair(y, middle(), z, Leaf)),
    ]
}

#[test]
fn gap_credits_rotate_without_reopening_the_middle_branch() {
    use Shape::{Fork, Leaf};
    for w in [2_u64, 3, 4, 6, 8, 9, 10, 12] {
        for x in 0..w {
            for z in 0..=(w - x).min(w - 1) {
                let y = w - x - z;
                let [left, right] = brackets([x, y, z], || balanced(1, &[1.0, 1.0]))
                    .map(|group| Tree::on_grid(&Fork(vec![(1.0, group), (1.0, Leaf)]), w).unwrap());
                let mut gaps = [0; 4];
                let exact = (w * x).is_multiple_of(x + y) && (w * z).is_multiple_of(y + z);
                assert_eq!(left.rotate(&mut gaps, 1, 0, &right).is_some(), exact);
                if !exact {
                    continue;
                }
                assert!(matches!(w, 6 | 10 | 12) || x * y * z == 0);
                let ends = left.leaf_ends();
                assert_eq!(ends, right.leaf_ends());
                let mut ledger = Meter::new(&left);
                for _ in 0..4 * w {
                    let saved = gaps;
                    left.rotate(&mut gaps, 1, 0, &right).unwrap();
                    assert_eq!((gaps[1], gaps[3]), (saved[1], saved[3]));
                    for (place, &leaf) in right.leaves.iter().enumerate() {
                        assert_eq!(right.lag(&gaps, leaf), ledger.lag(place));
                    }
                    // Independent scores: charge every leaf, then sum by branch.
                    let [a, b, c, d, outside] = std::array::from_fn(|i| {
                        ledger.lag(i) + i128::from(right.share(right.leaves[i]))
                    });
                    let middle = if b >= c { 1 } else { 2 };
                    let (l, r) = if a + b + c + d < outside {
                        (4, 4)
                    } else {
                        let l = if a + b + c < d {
                            3
                        } else if a >= b + c {
                            0
                        } else {
                            middle
                        };
                        let r = if a >= b + c + d {
                            0
                        } else if b + c >= d {
                            middle
                        } else {
                            3
                        };
                        (l, r)
                    };
                    let mut other = gaps;
                    assert_eq!(right.grant(&mut other), r);
                    for (i, score) in [a, b, c, d, outside].into_iter().enumerate() {
                        let paid = if r == i { i128::from(right.whole()) } else { 0 };
                        assert_eq!(right.lag(&other, right.leaves[i]), score - paid);
                    }
                    right.rotate(&mut gaps, 1, 1, &left).unwrap();
                    assert_eq!(gaps, saved);
                    assert_eq!(left.grant(&mut gaps), l);
                    ledger.count(&ends, Some(l));
                }
            }
        }
    }
}

#[test]
fn gap_credits_rotate_the_past_not_the_next_tie() {
    let build = |w| brackets([1; 3], || Shape::Leaf).map(|shape| Tree::on_grid(&shape, w).unwrap());
    let [mut left, right] = build(6);
    let mut gaps = [0; 2];
    assert_eq!(left.leaf_ends(), right.leaf_ends());
    assert_eq!(left.grant(&mut gaps), 0);
    assert_eq!(gaps, [-18, -12]);
    let mut moved = gaps;
    left.rotate(&mut moved, 0, 0, &right).unwrap();
    assert_eq!(moved, [-24, 0]);
    assert_eq!(left.grant(&mut gaps), 2);
    assert_eq!(right.grant(&mut moved), 1);

    // Earn 1/36 at X before switching to thirds. The new YZ lag
    // cannot even be halved on the old grid.
    let mut gaps = [0; 2];
    left.retune(&mut gaps, 0, &[1.0, 5.0]);
    left.retune(&mut gaps, 1, &[1.0, 5.0]);
    assert_eq!(left.grant(&mut gaps), 2);
    left.retune(&mut gaps, 0, &[2.0, 1.0]);
    left.retune(&mut gaps, 1, &[1.0, 1.0]);
    let saved = gaps;
    assert_eq!(left.rotate(&mut gaps, 0, 0, &right), None);
    assert_eq!(gaps, saved);
    let [wide, target] = build(36);
    assert_eq!(left.rotate(&mut gaps, 0, 0, &target), None);
    assert_eq!(gaps, saved);
    let mut scaled = gaps.map(|r| 36 * r);
    wide.rotate(&mut scaled, 0, 0, &target).unwrap();
    assert_eq!(scaled, [36, 198]);
    target.rotate(&mut scaled, 0, 1, &wide).unwrap();
    assert_eq!(scaled, saved.map(|r| 36 * r));
}

#[test]
fn an_opponent_that_knows_the_next_turn_starves_every_rule_but_the_flat_list() {
    let behind = |rule, opponent| {
        let (behind, _, whole) = opposed(rule, 8_000, opponent).unwrap();
        (behind, i128::from(whole))
    };
    for rule in [Rule::Nested, Rule::Golden, Rule::Lottery] {
        let (lag, whole) = behind(rule, Opponent::PassedOver);
        assert!(lag > 400 * whole);
    }
    // Observed with these two seeds, not proved: without the seed the same
    // opponent leaves the lottery's leaf within its usual wander.
    let (lag, whole) = behind(Rule::Lottery, Opponent::Guessing);
    assert!(lag < 100 * whole);
}

#[test]
fn a_change_in_one_half_moves_the_other_halfs_turns_only_in_a_flat_list() {
    let shape = balanced(3, &[5.0, 3.0]);
    for rule in [Rule::Nested, Rule::Golden, Rule::Lottery] {
        assert_eq!(disturbed(rule, &shape), Some(0));
    }
    assert!(disturbed(Rule::Flat, &shape).unwrap() > 0);
}

#[test]
fn settling_a_cancelled_leaf_keeps_the_balances_and_gives_it_no_turn() {
    let shape = balanced(3, &[5.0, 3.0]);
    for rule in [Rule::Flat, Rule::Nested] {
        let (_, wasted, balance) = cancelled(rule, true, &shape, 1_000).unwrap();
        assert_eq!((wasted, balance), (0, 0));
    }
    let (_, wasted, _) = cancelled(Rule::Flat, false, &shape, 1_000).unwrap();
    assert!(wasted > 0);
}

#[test]
fn a_fork_whose_leaves_have_all_left_gives_its_share_to_its_siblings() {
    let mut tree = Tree::new(&balanced(2, &[1.0, 1.0]), 4).unwrap();
    let mut state = Turns::new(Rule::Nested, &tree, 1);
    let mut meter = Meter::new(&tree);
    let step = |state: &mut Turns, tree: &Tree, meter: &mut Meter| {
        let served = state.next(tree);
        meter.count(state.ends(), served);
    };
    for leaf in [0, 1] {
        for _ in 0..5 {
            step(&mut state, &tree, &mut meter);
        }
        tree.set(tree.leaves[leaf], 0.0);
        state.refresh(&tree);
        state.settle(&tree, leaf);
    }
    assert_eq!(state.ends(), [0, 0, 128, 256]);
    assert_eq!(state.balance(), 0);
    let before = meter.taken();
    for _ in 0..100 {
        step(&mut state, &tree, &mut meter);
    }
    let after = meter.taken();
    assert_eq!((after[0], after[1]), (before[0], before[1]));
    assert_eq!(after[2] + after[3] - before[2] - before[3], 100);
}

#[test]
fn every_file_is_read_to_its_last_line_and_no_turn_is_wasted() {
    let groups = vec![
        vec![vec!["a", "bb", "ccc", "dd", "e"], vec!["only"]],
        vec![vec!["x", "y", "zz"]],
    ];
    for (rule, _) in RULES {
        let outcome = work(&groups, rule, WeightBy::Lines).unwrap();
        let mut done: Vec<usize> = outcome.finished.iter().map(|&(_, leaf)| leaf).collect();
        done.sort();
        assert_eq!(done, [0, 1, 2]);
        assert_eq!((outcome.bytes, outcome.wasted), (17, 0));
        assert_eq!(outcome.finished[2].0, 9);
    }
    // One line among more than 2^17 has no whole share of its folder.
    let long = vec!["line"; 140_000];
    assert!(work(&[vec![long, vec!["one"]]], Rule::Flat, WeightBy::Lines).is_none());
}

#[test]
fn moving_share_prefixes_include_the_visit_phase_and_tie() {
    for (high_first, sign, residual) in [
        (false, 1, [0, 0, 2, -6, -4, -4, -2, -2]),
        (true, -1, [0, -4, -2, -6, -4, 0, 2, -2]),
    ] {
        let mut tree = Tree::new(&opponent_tree(), 2).unwrap();
        let mut state = Turns::new(Rule::Nested, &tree, 1);
        let mut meter = Meter::new(&tree);
        for t in 1..=24 {
            let high = (t % 2 == 1) == high_first;
            tree.set(2, if high { 3.0 } else { 1.0 });
            tree.set(3, if high { 1.0 } else { 3.0 });
            state.refresh(&tree);
            let served = state.next(&tree);
            meter.count(state.ends(), served);
            let eighths = sign * t as i128 + residual[t % 8];
            assert_eq!(8 * meter.lag(0), eighths * i128::from(tree.whole()));
        }
    }
}

#[test]
fn gap_needs_two_visits_to_the_same_leaf() {
    let tree = Tree::new(&chain(2, 1.0, 1.0), 1).unwrap();
    let order = [Some(1), Some(2), Some(1), Some(0), None, None, None];
    let mut meter = Meter::new(&tree);
    let ends = tree.leaf_ends();
    for &served in &order {
        meter.count(&ends, served);
    }
    let levels = depth::profile(&tree, &meter);
    assert_eq!(levels[1].gap, 0); // No pair, despite a four-turn first wait.
    assert_eq!(levels[2].gap, 2); // Neither interleaved visits nor the tail count.
}

#[test]
fn byte_weights_change_finishing_order_for_the_same_lines() {
    let groups = [vec![vec!["a\r\n", "b\n"], vec!["long record\n", "last"]]];
    let lines = work(&groups, Rule::Flat, WeightBy::Lines).unwrap();
    let bytes = work(&groups, Rule::Flat, WeightBy::Bytes).unwrap();
    assert_eq!(lines.finished, [(3, 0), (4, 1)]);
    assert_eq!(bytes.finished, [(2, 1), (4, 0)]);
    assert_eq!((lines.bytes, bytes.bytes), (21, 21));
}

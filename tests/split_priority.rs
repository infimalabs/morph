//! When is splitting the largest cell optimal at every budget?
//!
//! Fix a finite binary tree of known positive masses. A cut starts at the
//! root; one unit replaces one splittable leaf by its two children. For a
//! uniform query on a unit interval the missing square in a cell of width m
//! at local coordinate u is m·u(1−u). Integrating with dx = m du gives m²/6.
//! Thus minimize the sum of squared leaf masses. Rescaling all masses by the
//! same factor changes no comparison. This does not score distances between
//! tile marks, learn demand online or price splits at unequal costs.
//!
//! Proof. A split saves (L+R)² − L² − R² = 2LR, independent of the other
//! leaves. Savings telescope. If gains never increase down a path, order all
//! splits by decreasing gain with ancestors first at ties. Each prefix is
//! legal and attains the sum of the largest gains, an upper bound even without
//! ancestry. Equivalently, every hidden split is dominated by its first
//! unsplit ancestor, so any largest available gain works. For fixed shares
//! p,q the gain is 2pq·m². Largest mass therefore suffices, including for the
//! two shares ρ⁻³ and ρ⁻² of the plastic cover. With varying shares, mass can
//! misorder even decreasing gains. And a small gain can unlock a larger one,
//! leaving no single schedule best at every budget.

// Heap addresses: root 1, children 2i and 2i+1. Zero denotes an absent node.
// Bit i records a split, not an occupied leaf. Only slots 1..=7 can split.
fn compare(mass: [u32; 16]) -> Vec<(u32, u32, Vec<u16>)> {
    let present = |cut: u16, i: usize| i == 1 || cut & (1 << (i / 2)) != 0;
    let available = |cut: u16, i: usize| mass[2 * i] != 0 && present(cut, i) && cut & (1 << i) == 0;
    let error = |cut: u16| -> u32 {
        (1..16)
            .filter(|&i| present(cut, i) && cut & (1 << i) == 0)
            .map(|i| mass[i].pow(2))
            .sum()
    };
    for i in 1..8 {
        if mass[2 * i] != 0 {
            assert_eq!(mass[i], mass[2 * i] + mass[2 * i + 1]);
        }
    }

    // Score every legal cut directly from its leaves, not by summing gains.
    // Each budget row keeps the greedy error, the minimum and all minimizers.
    let mut rows = Vec::new();
    let mut greedy = 0;
    loop {
        rows.push((error(greedy), u32::MAX, Vec::new()));
        let Some(next) = (1..8)
            .filter(|&i| available(greedy, i))
            .max_by_key(|&i| 2 * mass[2 * i] * mass[2 * i + 1])
        else {
            break;
        };
        greedy |= 1 << next;
    }
    for cut in (0u16..256).step_by(2) {
        if (1..8).any(|i| cut & (1 << i) != 0 && (!present(cut, i) || mass[2 * i] == 0)) {
            continue;
        }
        let (_, best, winners) = &mut rows[cut.count_ones() as usize];
        let cost = error(cut);
        if cost < *best {
            *best = cost;
            winners.clear();
        }
        if cost == *best {
            winners.push(cut);
        }
    }
    rows
}

#[test]
fn decreasing_gains_suffice_even_when_largest_mass_fails() {
    let fixed = compare([0, 27, 18, 9, 12, 6, 6, 3, 8, 4, 4, 2, 4, 2, 2, 1]);
    // 110 saves 2,000, less than 90 saves (4,050). The gain at 100
    // stays below its parent's; the gain at 45 does too.
    let varying = compare([0, 200, 110, 90, 100, 10, 45, 45, 90, 10, 0, 0, 25, 20, 0, 0]);
    assert_eq!(varying[2].2, [(1 << 1) | (1 << 3)]);
    for (greedy, best, _) in fixed.into_iter().chain(varying) {
        assert_eq!(greedy, best);
    }
}

#[test]
fn the_unique_best_next_cut_cannot_start_the_best_two_moves() {
    // After the root, right saves 768 against left's 392. But left opens
    // a gain of 4,802 at 98; right opens only 190 at 96.
    let rows = compare([0, 200, 100, 100, 98, 2, 96, 4, 49, 49, 0, 0, 95, 1, 0, 0]);
    let root = 1 << 1;
    assert_eq!(rows[2].2, [root | (1 << 3)]);
    assert_eq!(rows[3].2, [root | (1 << 2) | (1 << 4)]);
    for (budget, (greedy, best, winners)) in rows.iter().enumerate() {
        println!("{budget} splits: greedy {greedy}, best {best}, optimal masks {winners:?}");
        assert_eq!(greedy - best, if budget == 3 { 4_034 } else { 0 });
    }
    assert_eq!((rows[3].0, rows[3].1), (18_840, 14_806));
}

#[test]
fn a_tied_descendant_can_wait_for_its_parent() {
    // All four splits below the root save 3,200. At budget three, two
    // siblings or either ancestor with its child give the same minimum.
    let rows = compare([0, 200, 100, 100, 80, 20, 80, 20, 40, 40, 0, 0, 40, 40, 0, 0]);
    assert_eq!(rows[3].2.len(), 3);
    for (greedy, best, _) in rows {
        assert_eq!(greedy, best);
    }
}

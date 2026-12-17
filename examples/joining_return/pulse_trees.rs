//! Read split counts and labeled trees back from a super-ratio arrival tape.
//!
//! One pulse starts at cost 0. A split replaces a pulse at cost t by p labeled
//! short pulses at t + 1 and one long pulse at t + 3. The unsplit pulses by
//! cost, F, and the splits by cost, Q, obey F - 1 = (C - 1)Q with C = pz + z^3.
use std::collections::HashMap;

/// What one arrival tape admits.
#[derive(Debug, PartialEq)]
enum Boundary {
    /// The discounted mass is not one, so C - 1 does not divide F - 1.
    NotUnitMass,
    /// Unit mass, but more pulses must stay unsplit at this cost than arrive.
    Overfull(usize),
    /// Splits by cost, and how many labeled trees leave this tape.
    Trees { splits: Vec<i128>, count: i128 },
}

/// Unique, tied and impossible tapes, each with its short-child count p.
const TAPES: [(i128, &[u64]); 5] = [
    (1, &[0, 0, 1, 1, 1]),
    (1, &[0, 0, 0, 1, 2, 1, 1]),
    (2, &[0, 1, 2, 1, 1]),
    (1, &[0, 0, 2, 0, 0, 0, 0, 1]),
    (2, &[0, 0, 3, 4, 0, 0, 1, 0, 1]),
];

/// Q_t = N_t - F_t, where N_t = [t = 0] + p Q_(t-1) + Q_(t-3) pulses arrive at t.
fn recover(tape: &[u64], p: i128) -> Boundary {
    let arrivals = |splits: &[i128], t: usize| {
        let at = |lag| {
            t.checked_sub(lag)
                .and_then(|s| splits.get(s))
                .copied()
                .unwrap_or(0)
        };
        i128::from(t == 0) + p * at(1) + at(3)
    };
    let len = tape.len();
    let mut splits = Vec::with_capacity(len);
    for (t, &leaves) in tape.iter().enumerate() {
        splits.push(arrivals(&splits, t) - i128::from(leaves));
    }
    // No pulse may arrive after the tape ends, or C - 1 does not divide F - 1.
    if (len..len + 3).any(|t| arrivals(&splits, t) != 0) {
        return Boundary::NotUnitMass;
    }
    if let Some(cost) = splits.iter().position(|&q| q < 0) {
        return Boundary::Overfull(cost);
    }
    // Choose which Q_t of the N_t arrivals split; each step stays integral.
    let count = (0..len).fold(1i128, |count, t| {
        let (n, k) = (arrivals(&splits, t), splits[t]);
        (0..k).fold(count, |c, i| {
            c.checked_mul(n - i).expect("tree count fits") / (i + 1)
        })
    });
    while splits.last() == Some(&0) {
        splits.pop();
    }
    Boundary::Trees { splits, count }
}

// Bounded example: root 1, append two bits for a child (shorts 0..p,
// long p). Seven splits fit comfortably; a tree is its set of split paths.
fn child(path: u32, label: usize) -> u32 {
    (path << 2) | label as u32
}

impl Boundary {
    fn bits(&self) -> Option<u32> {
        match self {
            Self::Trees { count, .. } => Some(i128::BITS - (count - 1).leading_zeros()),
            _ => None,
        }
    }

    // Split-first subset order, earliest cost most significant. The callback
    // sees the first address of the leaf branch in the current interval.
    fn walk(&self, p: usize, mut split: impl FnMut(u32, i128) -> bool) -> Option<i128> {
        let Self::Trees { splits, count } = self else {
            return None;
        };
        let (mut start, mut width) = (0, *count);
        let mut pending = vec![Vec::new(); splits.len().max(1)];
        pending[0].push(1);
        for (t, &k) in splits.iter().enumerate() {
            let (past, future) = pending.split_at_mut(t + 1);
            let paths = &mut past[t];
            paths.sort_unstable();
            let mut needed = k;
            for (i, &path) in paths.iter().enumerate() {
                // C(n-1,k-1)/C(n,k) = k/n; later radices stay in width.
                let first = width * needed / (paths.len() - i) as i128;
                if split(path, start + first) {
                    needed -= 1;
                    width = first;
                    if let Some(short) = future.first_mut() {
                        short.extend((0..p).map(|i| child(path, i)));
                    }
                    if let Some(long) = future.get_mut(2) {
                        long.push(child(path, p));
                    }
                } else {
                    start += first;
                    width -= first;
                }
                if width == 0 {
                    return None;
                }
            }
        }
        Some(start)
    }

    fn rank(&self, p: usize, tree: &[u32]) -> Option<i128> {
        let mut found = 0;
        let rank = self.walk(p, |path, _| {
            let chosen = tree.contains(&path);
            found += usize::from(chosen);
            chosen
        })?;
        (found == tree.len()).then_some(rank)
    }

    fn unrank(&self, p: usize, rank: i128) -> Option<Vec<u32>> {
        let Self::Trees { count, .. } = self else {
            return None;
        };
        if !(0..*count).contains(&rank) {
            return None;
        }
        let mut tree = Vec::new();
        self.walk(p, |path, cut| {
            if rank < cut {
                tree.push(path);
            }
            rank < cut
        })?;
        Some(tree)
    }
}

/// Every labeled tree with at most `budget` splits, counted by its tape.
fn enumerate(p: usize, budget: usize) -> HashMap<Vec<u64>, (Boundary, i128)> {
    fn grow(
        pending: &mut Vec<(usize, u32)>,
        tree: &mut Vec<u32>,
        tape: &mut [u64],
        budget: usize,
        p: usize,
        seen: &mut HashMap<Vec<u64>, (Boundary, i128)>,
    ) {
        let Some((cost, path)) = pending.pop() else {
            let end = tape.iter().rposition(|&n| n > 0).map_or(0, |e| e + 1);
            let leaves = &tape[..end];
            let (boundary, count) = match seen.get_mut(leaves) {
                Some(entry) => entry,
                None => seen
                    .entry(leaves.to_vec())
                    .or_insert_with(|| (recover(leaves, p as i128), 0)),
            };
            let rank = boundary.rank(p, tree).unwrap();
            let decoded = boundary.unrank(p, rank).unwrap();
            assert_eq!(decoded.len(), tree.len());
            assert!(decoded.iter().all(|x| tree.contains(x)));
            *count += 1;
            return;
        };
        tape[cost] += 1;
        grow(pending, tree, tape, budget, p, seen);
        tape[cost] -= 1;
        if budget > 0 {
            let before = pending.len();
            tree.push(path);
            pending.extend((0..p).map(|i| (cost + 1, child(path, i))));
            pending.push((cost + 3, child(path, p)));
            grow(pending, tree, tape, budget - 1, p, seen);
            tree.pop();
            pending.truncate(before);
        }
        pending.push((cost, path));
    }
    let (mut seen, mut tape) = (HashMap::new(), vec![0; 3 * budget + 1]);
    grow(
        &mut vec![(0, 1)],
        &mut Vec::with_capacity(budget),
        &mut tape,
        budget,
        p,
        &mut seen,
    );
    seen
}

/// Checks every enumerated tape against `recover`; returns trees and tapes.
fn agree(seen: &HashMap<Vec<u64>, (Boundary, i128)>) -> (i128, usize) {
    let mut total = 0;
    for (tape, (boundary, count)) in seen {
        let Boundary::Trees { count: product, .. } = boundary else {
            panic!("{tape:?} has a tree");
        };
        assert_eq!(product, count, "{tape:?}");
        total += count;
    }
    (total, seen.len())
}

pub(super) fn report() {
    for (p, tape) in TAPES {
        let boundary = recover(tape, p);
        println!("p={p} tape {tape:?}: {boundary:?}");
        if let Some(bits) = boundary.bits() {
            let first = boundary.unrank(p as usize, 0).unwrap();
            println!("  {bits} address bits; address 0 splits paths {first:?}");
        }
    }
    for p in [1, 2] {
        let (trees, tapes) = agree(&enumerate(p, 7));
        println!(
            "p={p}: {trees} labeled trees with at most 7 splits leave {tapes} tapes; counts and address round trips agree."
        );
    }
}

#[test]
fn a_tape_fixes_every_split_and_counts_its_trees() {
    let trees = |splits: &[i128], count| Boundary::Trees {
        splits: splits.to_vec(),
        count,
    };
    for p in [1, 2] {
        assert_eq!(recover(&[1], p), trees(&[], 1));
        assert_eq!(recover(&[0, p as u64, 0, 1], p), trees(&[1], 1));
        assert_eq!(recover(&[0, 2], p), Boundary::NotUnitMass);
    }
    let expected = [
        trees(&[1, 1], 1),
        trees(&[1, 1, 1, 1], 2),
        trees(&[1, 1], 2),
        Boundary::Overfull(2),
        Boundary::Overfull(3),
    ];
    for ((p, tape), expected) in TAPES.into_iter().zip(expected) {
        assert_eq!(recover(tape, p), expected, "{tape:?}");
    }
}

#[test]
fn bounded_enumeration_agrees_with_the_product_of_choices() {
    let seen = [1, 2].map(|p| enumerate(p, 7));
    assert_eq!(agree(&seen[0]), (626, 341));
    assert_eq!(agree(&seen[1]), (9525, 645));
    for (p, tape) in TAPES {
        let found = seen[p as usize - 1].get(tape).map(|(_, count)| *count);
        match recover(tape, p) {
            Boundary::Trees { count, .. } => assert_eq!(found, Some(count)),
            _ => assert_eq!(found, None),
        }
    }
}

#[test]
fn pulse_addresses_distinguish_ties_and_reject_unused_patterns() {
    for (p, tape, first, second) in [
        (1, TAPES[1].1, &[1, 4, 16, 5][..], &[1, 4, 16, 64][..]),
        (2, TAPES[2].1, &[1, 4][..], &[1, 5][..]),
    ] {
        let tape = recover(tape, p as i128);
        assert_eq!(tape.bits(), Some(1));
        for (address, tree) in [(0, first), (1, second)] {
            assert_eq!(tape.rank(p, tree), Some(address));
            assert_eq!(tape.unrank(p, address).as_deref(), Some(tree));
        }
        let root = recover(&[1], p as i128);
        assert_eq!(root.bits(), Some(0));
        assert_eq!(root.unrank(p, 0), Some(vec![]));
        assert_eq!(root.unrank(p, 1), None);
    }
    let three = recover(&[0, 0, 0, 0, 2, 2, 2, 1], 1);
    assert_eq!(three.bits(), Some(2));
    assert_eq!(three.unrank(1, 2), Some(vec![1, 4, 16, 5, 64, 256]));
    assert_eq!(three.unrank(1, 3), None);
    for (p, tape) in [TAPES[3], TAPES[4], (1, &[0, 2][..])] {
        let bad = recover(tape, p);
        assert_eq!(bad.bits(), None);
        assert_eq!(bad.unrank(p as usize, 0), None);
    }
}

#[test]
fn one_wrong_count_is_located_before_tree_admission() {
    use super::register_walk::read;

    // Nine bins, including trailing zeros. All arithmetic fits for these fixtures.
    #[derive(Debug, PartialEq)]
    enum Verdict {
        Clean,
        Corrected(usize, i64),
        Rejected,
    }
    use Verdict::*;

    fn repair(mut tape: [i64; 9], p: i64) -> Verdict {
        let [a, b, c, _] = read(&tape, &[-1, p, 0, 1]);
        let discrepancy = [a - 1, b, c];
        let magnitude = discrepancy.into_iter().fold(0, |mut x, y| {
            let mut y = y.abs();
            while y != 0 {
                (x, y) = (y, x % y);
            }
            x
        });
        let mut verdict = Clean;
        if magnitude != 0 {
            let mut power = [1, 0, 0];
            for (t, count) in tape.iter_mut().enumerate() {
                if let Some(d) = [magnitude, -magnitude]
                    .into_iter()
                    .find(|&d| power.map(|x| d * x) == discrepancy)
                {
                    *count -= d;
                    verdict = Corrected(t, d);
                    break;
                }
                let [a, b, c] = power;
                power = [c, a - p * c, b];
            }
            if verdict == Clean {
                return Rejected;
            }
        }
        if tape.iter().any(|&n| n < 0)
            || !matches!(
                recover(&tape.map(|n| n as u64), p.into()),
                Boundary::Trees { .. }
            )
        {
            return Rejected;
        }
        verdict
    }

    for p in [1, 2] {
        let split = [0, p, 0, 1, 0, 0, 0, 0, 0];
        assert_eq!(repair(split, p), Clean);
        for (t, &count) in split.iter().enumerate() {
            let mut damaged = split;
            let delta = if count == 0 { 7 } else { -count };
            damaged[t] += delta;
            assert_eq!(repair(damaged, p), Corrected(t, delta));
        }
        // Primitive discrepancy 1+z exceeds every positive power, including z⁰.
        assert_eq!(repair([2, 1, 0, 0, 0, 0, 0, 0, 0], p), Rejected);
        // Two changes from the unsplit root look like one missing long child.
        assert_eq!(repair([0, p, 0, 0, 0, 0, 0, 0, 0], p), Corrected(3, -1));
    }
    for (p, impossible) in [TAPES[3], TAPES[4]] {
        let mut tape = [0; 9];
        for (slot, &count) in tape.iter_mut().zip(impossible) {
            *slot = count as i64;
        }
        assert_eq!(repair(tape, p as i64), Rejected);
        tape[0] += 1;
        assert_eq!(repair(tape, p as i64), Rejected);
    }
}

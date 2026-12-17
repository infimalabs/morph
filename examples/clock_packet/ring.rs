//! Spatial counterpart to the duration clock: a labeled site, not a time origin.

#[path = "ring/residues.rs"]
mod residues;

// Count closed walks in the gap countdown. At zero (an occupied site) choose a
// gap; all remaining sites before the next token have a forced successor.
fn trace(n: usize, a: usize, b: usize, long_weight: i32) -> i32 {
    let mut count = 0;
    for start in 0..b {
        let mut v = [0; 3];
        v[start] = 1;
        for _ in 0..n {
            let mut next = [v[1], v[2], 0];
            next[a - 1] += v[0];
            next[b - 1] += long_weight * v[0];
            v = next;
        }
        count += v[start];
    }
    count
}

// The literal ring knows nothing about the countdown or its characteristic law.
fn gap(mask: usize, n: usize, i: usize, clockwise: bool) -> usize {
    (1..=n)
        .find(|&d| mask & (1 << ((i + if clockwise { d } else { n - d }) % n)) != 0)
        .unwrap()
}

fn long_gaps(mask: usize, n: usize, a: usize, b: usize) -> Option<usize> {
    if mask == 0 {
        return None;
    }
    let mut long = 0;
    for i in (0..n).filter(|i| mask & (1 << i) != 0) {
        let d = gap(mask, n, i, true);
        if d == b {
            long += 1;
        } else if d != a {
            return None;
        }
    }
    Some(long)
}

// Exchange the two gaps incident to token i. Equal gaps have no move.
fn exchange(mask: usize, n: usize, i: usize) -> Option<(usize, usize)> {
    let left = gap(mask, n, i, false);
    let right = gap(mask, n, i, true);
    let to = (i + n - left + right) % n;
    (left != right).then(|| (mask ^ (1 << i) ^ (1 << to), to))
}

#[test]
fn cyclic_gap_counts_and_local_exchanges() {
    for (a, b) in [(1, 2), (2, 3), (1, 3)] {
        for n in 3..=12 {
            let mut counts = vec![0; n + 1];
            let mut hits = vec![vec![0; n]; n + 1];
            let mut parity = [0; 2];
            for mask in 1usize..1 << n {
                let Some(j) = long_gaps(mask, n, a, b) else {
                    continue;
                };
                let k = mask.count_ones() as usize;
                assert_eq!(n, a * k + (b - a) * j);
                parity[j % 2] += 1;
                counts[k] += 1;
                for i in (0..n).filter(|i| mask & (1 << i) != 0) {
                    hits[k][i] += 1;
                    if let Some((moved, to)) = exchange(mask, n, i) {
                        assert_eq!(moved.count_ones(), mask.count_ones());
                        assert_eq!(long_gaps(moved, n, a, b), Some(j));
                        assert_eq!(exchange(moved, n, to), Some((mask, i)));
                    }
                }
            }
            assert_eq!(trace(n, a, b, 1), parity[0] + parity[1]);
            assert_eq!(trace(n, a, b, -1), parity[0] - parity[1]);
            for (k, &states) in counts.iter().enumerate().filter(|&(_, &c)| c != 0) {
                assert!(hits[k].iter().all(|&occupied| occupied * n == k * states));
                if n == 8 {
                    println!(
                        "gaps=({a},{b}) N=8 K={k} states={states} occupied_at_0={}/{states} long_gap_parity={}",
                        hits[k][0],
                        ((n - a * k) / (b - a)) % 2
                    );
                }
            }
        }
    }
}

#[test]
fn cyclic_gap_seam_and_frozen_alternation() {
    // Tokens at 0,2,5. The gap through the seam is 3; exchanging it
    // with the next gap of 2 moves site 0's token back across the seam.
    assert_eq!(exchange(0b0010_0101, 8, 0), Some((0b1010_0100, 7)));
    assert_eq!(exchange(0b1010_0100, 8, 7), Some((0b0010_0101, 0)));
    assert_eq!(exchange(0b0101_0101, 8, 0), None);
    assert_eq!(long_gaps(0b0101_0110, 8, 2, 3), None); // attempted unit hop creates adjacency
}

// Mark site zero occupied. Split at the last gap: a gap of length l
// contributes one additive statistic to the marked arrangement.
const H: usize = 16;
type Tape = [usize; H + 1];

fn free_sites(length: usize) -> usize {
    length.saturating_sub(3)
}

// Every marked arrangement of length n, the mark duplicated at n, with the
// sites no token touches.
fn marked(n: usize) -> impl Iterator<Item = (usize, usize)> {
    (1usize..1 << n).step_by(2).filter_map(move |mask| {
        let closed = mask | (1 << n);
        let free = !(closed | (closed >> 1) | (closed << 1)) & ((1 << n) - 1);
        (closed & (closed >> 1) == 0).then_some((closed, free))
    })
}

// Subsets of the free sites that keep tokens two apart, by size.
fn extensions(free: usize) -> Vec<i64> {
    let mut count = vec![0; free.count_ones() as usize + 1];
    let mut added = free;
    loop {
        if added & (added >> 1) == 0 {
            count[added.count_ones() as usize] += 1;
        }
        if added == 0 {
            break;
        }
        added = (added - 1) & free;
    }
    while count.last() == Some(&0) {
        count.pop();
    }
    count
}

fn times(a: &[i64], b: &[i64], len: usize) -> Vec<i64> {
    let mut product = vec![0; len];
    for (i, &x) in a.iter().enumerate().take(len) {
        for (j, &y) in b.iter().enumerate().take(len - i) {
            product[i + j] += x * y;
        }
    }
    product
}

fn layers<const N: usize>(charge: impl Fn(usize) -> usize) -> [[usize; N]; N] {
    let mut count = [[0; N]; N];
    count[0][0] = 1;
    for n in 2..N {
        for length in 2..=n {
            let cost = charge(length);
            for j in 0..=n - length {
                count[n][j + cost] += count[n - length][j];
            }
        }
    }
    count
}

#[test]
fn marked_insertions_distinguish_free_sites_from_capacity() {
    let sites = layers::<{ H + 1 }>(free_sites);
    let capacity = layers(|length| length / 2 - 1);
    assert_eq!(sites[..5], capacity[..5]);
    assert_eq!(sites[5][..3], [2, 0, 1]);
    assert_eq!(capacity[5][..3], [2, 1, 0]);

    for n in 2..=H {
        let mut singles = [0; H + 1];
        let mut together = [0; H + 1];
        for (_, free) in marked(n) {
            singles[free.count_ones() as usize] += 1;
            // Count the original mask once, even if several subsets tie.
            together[extensions(free).len() - 1] += 1;
        }
        assert_eq!(singles, sites[n], "sites at {n}");
        assert_eq!(together, capacity[n], "capacity at {n}");
        assert_eq!(singles[0], together[0]);
        assert_eq!(
            singles.iter().sum::<usize>(),
            together.iter().sum::<usize>()
        );
    }
}

// Index K+1 means unlimited, not just one more retained layer.
fn cutoffs(k: usize) -> Vec<Tape> {
    let count = layers::<{ H + 1 }>(free_sites);
    (0..=k)
        .chain([H])
        .map(|limit| std::array::from_fn(|n| count[n][1..1 + limit].iter().sum()))
        .collect()
}

#[test]
fn marked_insertions_separate_every_pair_of_cutoffs() {
    for k in 1..=H - 4 {
        let tapes = cutoffs(k);
        for end in k + 4..=H {
            let mut minimum = usize::MAX;
            for (i, a) in tapes.iter().enumerate() {
                for (j, b) in tapes[..i].iter().enumerate() {
                    let distance = (0..=end).filter(|&n| a[n] != b[n]).count();
                    minimum = minimum.min(distance);
                    assert_eq!(a[end] == b[end], end == k + 4 && (j, i) == (k - 1, k));
                    assert!((k + 3..=end).filter(|&n| a[n] != b[n]).count() >= end - k - 3);
                }
            }
            assert_eq!(minimum, end - k - 3);
        }
    }
}

#[test]
fn marked_insertions_keep_a_misleading_receipt_until_the_next_decides() {
    let k = 3;
    let tapes = cutoffs(k);
    for errors in 0..=3 {
        for erased in 0..=2 {
            let end = k + 4 + 2 * errors + erased;
            let mut mismatches = vec![0; tapes.len()];
            for n in 0..=end {
                if n == end {
                    assert_eq!(mismatches[k..], [errors, errors]);
                }
                // Erase the first disagreements. Copy the next few from K
                // even though the true counter has no cutoff.
                if (k + 4..k + 4 + erased).contains(&n) {
                    continue;
                }
                let source = if n < k + 4 + erased + errors {
                    k
                } else {
                    k + 1
                };
                for (missed, tape) in mismatches.iter_mut().zip(&tapes) {
                    *missed += usize::from(tape[n] != tapes[source][n]);
                }
            }
            assert_eq!(mismatches[k..], [errors + 1, errors]);
            assert!(mismatches[..k].iter().all(|&m| m > errors));
        }
    }
}

// An old arrangement grows to a final one by additions alone. Spread m
// choices over subsets of each size j, skipping the first `skip` entries.
fn subsets(table: &[Tape; H + 1], skip: usize) -> [Tape; H + 1] {
    let choose = |m: usize, j: usize| (0..j).fold(1, |c, i| c * (m - i) / (i + 1));
    std::array::from_fn(|n| {
        std::array::from_fn(|j| {
            (j..=H - skip)
                .map(|m| table[n][m + skip] * choose(m, j))
                .sum()
        })
    })
}

// Squared volume of the ring directions e_i − e_(i+1) at the tokens.
fn gram(mask: usize, n: usize) -> i128 {
    let sites: Vec<usize> = (0..n).filter(|&i| (mask >> i) & 1 == 1).collect();
    let mut rows: Vec<Vec<i128>> = sites
        .iter()
        .map(|&i| {
            let entry = |j: usize| match (i + n - j) % n {
                0 => 2,
                d if d == 1 || d == n - 1 => -1,
                _ => 0,
            };
            sites.iter().map(|&j| entry(j)).collect()
        })
        .collect();
    morph::determinant_in_place(&mut rows).unwrap()
}

fn weigh(row: &Tape, u: i64) -> i64 {
    row.iter()
        .enumerate()
        .map(|(j, &c)| c as i64 * u.pow(j as u32))
        .sum()
}

#[test]
fn marked_extensions_choose_the_final_arrangement_first() {
    // Arbitrary subsets of the free sites, or compatible finals. A final
    // arrangement's tokens past the mark are each old or added: one per gap
    // after the first.
    let arbitrary = subsets(&layers(free_sites), 0);
    let compatible = subsets(&layers(|_| 1), 1);
    for n in 2..=H {
        let (mut singles, mut together, mut volume) = ([0; H + 1], [0; H + 1], 0);
        for (closed, free) in marked(n) {
            let old = closed ^ (1 << n);
            let mut added = free;
            loop {
                singles[added.count_ones() as usize] += 1;
                let last = closed | added;
                if last & (last >> 1) == 0 {
                    together[added.count_ones() as usize] += 1;
                    let (before, after) = (gram(old, n), gram(old | added, n));
                    assert_eq!(after % before, 0);
                    volume += after / before;
                }
                if added == 0 {
                    break;
                }
                added = (added - 1) & free;
            }
        }
        assert_eq!(singles, arbitrary[n], "arbitrary at {n}");
        assert_eq!(together, compatible[n], "compatible at {n}");
        // Each compatible addition doubles the squared volume: weight two.
        assert_eq!(volume as i64, weigh(&together, 2), "volume at {n}");
    }
    // Sites two and three of a five-gap are free but neighbors.
    assert_eq!(arbitrary[2..5], compatible[2..5]);
    assert_eq!((arbitrary[5][2], compatible[5][2]), (1, 0));

    // Weight u per addition, y = 1 + u. Arbitrary subsets keep the site
    // law at y; compatible finals sum ordered gaps of at least two.
    for u in 0..=2 {
        let y = 1 + u;
        let a: Vec<i64> = arbitrary.iter().map(|row| weigh(row, u)).collect();
        let c: Vec<i64> = compatible.iter().map(|row| weigh(row, u)).collect();
        for n in 3..=H {
            assert_eq!(a[n], y * a[n - 1] + a[n - 2] - (y - 1) * a[n - 3], "u={u}");
        }
        assert_eq!(c[2..4], [1, 1]);
        for n in 4..=H {
            assert_eq!(c[n], c[n - 1] + y * c[n - 2], "u={u}");
        }
    }
}

#[test]
fn marked_modes_count_the_surviving_roots_of_each_cost() {
    let sites = layers(free_sites);
    let capacity = layers(|length| length / 2 - 1);
    for u in 0..=2 {
        for (table, [p, q, shift]) in [(&sites, [u, 1, 1 - u]), (&capacity, [0, 1 + u, 1])] {
            let tape = table.each_ref().map(|row| weigh(row, u));
            for [a, b, c, d] in tape.array_windows() {
                assert_eq!(*d, p * c + q * b + shift * a);
            }
            let mut expected = u - 1;
            for w @ &[a, b, c, d, e] in tape.array_windows() {
                let det = a * (c * e - d * d) - b * (b * e - c * d) + c * (b * d - c * c);
                assert_eq!(det, expected, "weight {u}, window {w:?}");
                expected *= shift;
            }
            if u == 1 {
                assert_eq!(tape[0] * tape[2] - tape[1] * tape[1], 1);
                for w in tape.windows(3) {
                    assert_eq!(w[2], w[1] + w[0]);
                }
            }
        }
    }
}

#[test]
fn marked_modes_rounding_misses_the_four_ring_volume() {
    let mark = 0b0001;
    let pair = 0b0101;
    let exact: i128 = [(mark, mark), (mark, pair), (pair, pair)]
        .map(|(old, new)| gram(new, 4) / gram(old, 4))
        .into_iter()
        .sum();
    // λ₊³/√13 = 2 + 5/√13. Round by flooring twice the positive surd.
    let rounded = 2 + ((100_i128 / 13).isqrt() + 1) / 2;
    assert_eq!((rounded, exact), (3, 4));
}

#[test]
fn marked_extensions_keep_two_of_four_histories_at_volume_two() {
    let (n, last) = (6, 0b010101);
    let mirror = |mask: usize| {
        (0..n)
            .filter(|&i| (mask >> i) & 1 == 1)
            .fold(0, |m, i| m | (1 << ((n - i) % n)))
    };
    let histories: Vec<usize> = (0..=last)
        .filter(|&old| old & 1 == 1 && old & !last == 0)
        .collect();
    let ratios: Vec<i128> = histories
        .iter()
        .map(|&old| gram(last, n) / gram(old, n))
        .collect();
    assert_eq!(ratios, [4, 2, 2, 1]);
    let kept: Vec<usize> = (0..4)
        .filter(|&i| ratios[i] == 2)
        .map(|i| histories[i])
        .collect();
    assert_eq!(kept, [0b000101, 0b010001]);
    // One old reading at site two separates them. Both end at the same final
    // arrangement, and the mirror fixing the mark fixes it while swapping
    // the two histories.
    assert_ne!((kept[0] >> 2) & 1, (kept[1] >> 2) & 1);
    assert_eq!(mirror(last), last);
    assert_eq!(mirror(kept[0]), kept[1]);
}

#[test]
fn marked_insertions_differ_by_one_delayed_unit() {
    let (mut sites, mut capacity) = ([[0; H + 1]; H + 1], [[0; H + 1]; H + 1]);
    (sites[0][0], capacity[0][0]) = (1, 1);
    for n in 2..=H {
        let (mut free_total, mut token_total) = (0, 0);
        for (closed, free) in marked(n) {
            sites[n][free.count_ones() as usize] += 1;
            capacity[n][extensions(free).len() - 1] += 1;
            free_total += free.count_ones();
            token_total += closed.count_ones() - 2;
        }
        // Fill a free site or empty an interior token: one bijection.
        assert_eq!(free_total, token_total, "length {n}");
    }
    let len = H + 1;
    let series = |table: &[Tape; H + 1], t: i64| table.iter().map(|row| weigh(row, t)).collect();
    let delayed = |at: usize, by: i64| {
        let mut tape = vec![0; len];
        tape[at] = by;
        tape
    };
    for t in 0..=3 {
        let a: Vec<i64> = series(&sites, t);
        for s in 0..=3 {
            // (1 − tz)(1 − sz)(A_t − A_s) = (t − s) z⁴ A_t A_s
            let b: Vec<i64> = series(&sites, s);
            let gap: Vec<i64> = a.iter().zip(&b).map(|(x, y)| x - y).collect();
            let left = times(&times(&[1, -t], &[1, -s], len), &gap, len);
            let right = times(&times(&a, &b, len), &delayed(4, t - s), len);
            assert_eq!(left, right, "t={t}, s={s}");
        }
        // (P − tB)(P − tz²)(A_t − Ã_t) = t(t − 1) z⁵
        let full: Vec<i64> = series(&capacity, t);
        let gap: Vec<i64> = a.iter().zip(&full).map(|(x, y)| x - y).collect();
        let denominators = times(&[1, -t, -1, t - 1], &[1, 0, -1 - t, -1], len);
        assert_eq!(times(&denominators, &gap, len), delayed(5, t * (t - 1)));
    }
    // The derivative at zero is the exactly-one layer z⁴/P².
    let one: Vec<i64> = sites.iter().map(|row| row[1] as i64).collect();
    let square = times(&[1, 0, -1, -1], &[1, 0, -1, -1], len);
    assert_eq!(times(&square, &one, len), delayed(4, 1));
}

#[test]
fn marked_insertions_recover_the_state_at_a_cut() {
    // A selected start, then read only paths ending at a selection.
    for t in [-2_i64, 0, 1, 2, 4] {
        let step = |[a, b, c]: [i64; 3]| [b + c, a, b + t * c];
        let recover = |[s0, s1, s2]: [i64; 3]| {
            let residual = s2 - s1 - s0;
            if t == 1 || residual % (t - 1) != 0 {
                return None;
            }
            let c = residual / (t - 1);
            Some([s0, s1 - c, c])
        };
        let mut state = [1, 0, 0];
        for len in 1..=H {
            state = step(state);
            let mut row = [0; H + 1];
            for (_, free) in marked(len) {
                row[free.count_ones() as usize] += 1;
            }
            assert_eq!(state[0], weigh(&row, t), "length {len}, weight {t}");
        }
        for x in [[-2, 1, 0], [0, -3, 2], [1, 0, -1]] {
            let tape = [x[0], step(x)[0], step(step(x))[0]];
            if t == 1 {
                assert_eq!(tape[2], tape[1] + tape[0]);
                assert_eq!(step([0, 1, -1]), [0; 3]);
            } else {
                assert_eq!(recover(tape), Some(x));
            }
        }
        if (t - 1).abs() > 1 {
            assert_eq!(recover([0, 0, 1]), None);
        }
    }
}

#[test]
fn marked_insertions_at_a_third_turn_require_one_congruence() {
    // Pairs are coefficients of 1, ω. Multiplication by ω sends (x,y)
    // to (−y,x−y); division by ω−1 is partial on integer pairs.
    type Pair = [i64; 2];
    let add = |[a, b]: Pair, [x, y]: Pair| [a + x, b + y];
    let turn = |[x, y]: Pair| [-y, x - y];
    let step = |[a, b, c]: [Pair; 3]| [add(b, c), a, add(b, turn(c))];
    let recover = |[a, s, end]: [Pair; 3]| {
        let [u, v] = [0, 1].map(|i| end[i] - s[i] - a[i]);
        if (u + v) % 3 != 0 {
            return None;
        }
        let y = -(u + v) / 3;
        let c = [-u - y, y];
        Some([a, [s[0] - c[0], s[1] - c[1]], c])
    };
    let mut state = [[1, 0], [0, 0], [0, 0]];
    for len in 1..=H {
        state = step(state);
        let mut bins = [0; 3];
        for (_, free) in marked(len) {
            bins[free.count_ones() as usize % 3] += 1;
        }
        assert_eq!(state[0], [bins[0] - bins[2], bins[1] - bins[2]]);
    }
    for x in [
        [[1, 0], [0, 0], [1, 0]],
        [[1, 0], [0, -1], [1, 1]],
        [[-1, 2], [1, 3], [0, 0]],
        [[0, 0], [-2, 0], [1, -2]],
    ] {
        assert_eq!(recover([x[0], step(x)[0], step(step(x))[0]]), Some(x));
    }
    assert_eq!(recover([[0, 0], [0, 0], [1, 0]]), None);
    assert_eq!(recover([[0, 0], [0, 0], [0, 1]]), None);
}

// (1 − q)^k (1 + q)^(n − 2k) I(−q/(1 + q)²), through the last requested degree.
fn gap_product(n: usize, k: usize, counts: &[i64], len: usize) -> Vec<i64> {
    let mut product = vec![0; len];
    for (j, &c) in counts.iter().take(len).enumerate() {
        if c == 0 {
            continue;
        }
        let mut term = vec![0; len];
        term[j] = if j % 2 == 0 { c } else { -c };
        for _ in 0..k {
            term = times(&term, &[1, -1], len);
        }
        for _ in 0..n - 2 * k - 2 * j {
            term = times(&term, &[1, 1], len);
        }
        product.iter_mut().zip(term).for_each(|(x, y)| *x += y);
    }
    product
}

fn possible_multisets(n: usize, k: usize, prefix: &[i64]) -> usize {
    let mut product = gap_product(n, k, prefix, prefix.len());
    let (mut r, mut remaining) = (k, n);
    for j in 1..prefix.len() {
        let multiplicity = usize::try_from(-product[j]).unwrap();
        r -= multiplicity;
        remaining -= (j + 1) * multiplicity;
        for _ in 0..multiplicity {
            // Divide by 1 − q^j, keeping only the observed prefix.
            for i in j..product.len() {
                product[i] += product[i - j];
            }
        }
    }
    let slack = remaining - r * (prefix.len() + 1);
    // Conjugate partitions: count parts of size at most r.
    let mut ways = [0_usize; H + 1];
    ways[0] = 1;
    for part in 1..=r {
        for sum in part..=slack {
            ways[sum] += ways[sum - part];
        }
    }
    ways[slack]
}

fn gap_order(closed: usize, n: usize) -> Vec<usize> {
    let mut gaps = Vec::with_capacity(closed.count_ones() as usize - 1);
    let mut last = 0;
    for i in 1..=n {
        if closed & (1 << i) != 0 {
            gaps.push(i - last);
            last = i;
        }
    }
    gaps
}

// Keep just the least word under rotation and reversal, ignoring the mark.
fn representative(gaps: &[usize]) -> bool {
    (0..gaps.len()).all(|i| {
        let turn = gaps[i..].iter().chain(&gaps[..i]);
        turn.clone().ge(gaps) && turn.rev().ge(gaps)
    })
}

#[test]
fn marked_extensions_first_hide_gap_order_on_ten_sites() {
    let mut first_tie = None;
    let mut first_reordering = None;
    for n in 2..=12 {
        let mut classes = std::collections::BTreeMap::new();
        for (closed, free) in marked(n) {
            let gaps = gap_order(closed, n);
            if representative(&gaps) {
                classes
                    .entry(extensions(free))
                    .or_insert_with(Vec::new)
                    .push(gaps);
            }
        }
        for words in classes.values_mut() {
            words.sort_unstable();
            for (i, a) in words.iter().enumerate() {
                for b in &words[i + 1..] {
                    if n == *first_tie.get_or_insert(n) {
                        assert_eq!(a, &[2, 2, 2]);
                        assert_eq!(b, &[3, 3]);
                    }
                    if a.len() == b.len() && n == *first_reordering.get_or_insert(n) {
                        assert_eq!(a, &[2, 2, 3, 3]);
                        assert_eq!(b, &[2, 3, 2, 3]);
                    }
                }
            }
        }
    }
    assert_eq!((first_tie, first_reordering), (Some(6), Some(10)));
}

#[test]
fn marked_extensions_read_the_gaps_but_not_their_order() {
    let mut seen = std::collections::BTreeMap::new();
    for n in 2..=H {
        for (closed, free) in marked(n) {
            let mut gaps = gap_order(closed, n);
            let (count, k) = (extensions(free), gaps.len());
            let left = gap_product(n, k, &count, n + 1);
            let right = gaps.iter().fold(vec![1], |product, &l| {
                let mut factor = vec![0; l];
                (factor[0], factor[l - 1]) = (1, -1);
                times(&product, &factor, n + 1)
            });
            assert_eq!(left, right, "gaps {gaps:?}");
            gaps.sort_unstable();
            let mut padded = [0; H + 1];
            padded[..count.len()].copy_from_slice(&count);
            seen.entry((n, k, padded))
                .and_modify(|old| assert_eq!(*old, gaps))
                .or_insert(gaps);
        }
    }
    // One entry per multiset: its full counts determine it, and the
    // product above shows why reordering cannot change those counts.
    let mut worst = std::collections::BTreeMap::new();
    for d in 0..=H {
        let mut groups = std::collections::BTreeMap::new();
        for (n, k, counts) in seen.keys() {
            if d <= *n {
                *groups.entry((*n, *k, &counts[..=d])).or_insert(0) += 1;
            }
        }
        for ((n, k, prefix), size) in groups {
            assert_eq!(possible_multisets(n, k, prefix), size, "{n} {k} {prefix:?}");
            let last = worst.entry((n, k)).or_insert(0);
            if size > 1 {
                *last = d + 1;
            }
        }
    }
    for ((n, k), depth) in worst {
        assert_eq!(depth, if k == 1 { 0 } else { n / 2 - k });
    }
    assert_eq!(possible_multisets(10, 2, &[1, 4]), 3);
    assert_eq!(possible_multisets(10, 2, &[1, 4, 3]), 1);
    assert_eq!(possible_multisets(10, 2, &[1, 4, 4]), 2);
    assert_eq!(possible_multisets(12, 4, &[1, 2, 1]), 1);

    let free = |n: usize, tokens: &[usize]| {
        let closed = tokens.iter().fold(1 | 1 << n, |c, &i| c | 1 << i);
        marked(n).find(|&(c, _)| c == closed).unwrap().1
    };
    // Gaps (3, 7) and (5, 5): four free sites and room for two each, but one
    // path of four free sites against two paths of two.
    let (narrow, even) = (free(10, &[3]), free(10, &[5]));
    assert_eq!([narrow, even], [0b1_1110_0000, 0b1_1000_1100]);
    assert_eq!(extensions(narrow), [1, 4, 3]);
    assert_eq!(extensions(even), [1, 4, 4]);
    // Gaps (2, 2, 4, 4) and (2, 4, 2, 4) agree at every size, and no turn or
    // reflection of the ring carries one order to the other.
    assert_eq!(
        extensions(free(12, &[2, 4, 8])),
        extensions(free(12, &[2, 6, 8]))
    );
    let mut order = [2, 2, 4, 4];
    for _ in 0..2 {
        for _ in 0..4 {
            order.rotate_left(1);
            assert_ne!(order, [2, 4, 2, 4]);
        }
        order.reverse();
    }
}

use super::{Parts, split};

// Indexed by exponent, with all pieces on the same declared exponent grid.
const CELLS: usize = 7;
type Inventory = [i64; CELLS];

fn pieces(exponents: &[usize]) -> Inventory {
    let mut counts = [0; CELLS];
    for &e in exponents {
        counts[e] += 1;
    }
    counts
}

fn forces(before: Inventory, after: Inventory) -> Option<[i64; CELLS - 2]> {
    let mut residual: Inventory = core::array::from_fn(|j| after[j] - before[j]);
    let splits = core::array::from_fn(|j| {
        let take = -residual[j];
        residual[j] += take;
        residual[j + 1] -= take;
        residual[j + 2] -= take;
        take
    });
    (residual[CELLS - 2..] == [0, 0]).then_some(splits)
}

fn forward(mut from: Inventory, schedule: &[usize]) -> Inventory {
    for &j in schedule {
        assert!(from[j] > 0, "cannot split a piece the center does not have");
        from[j] -= 1;
        from[j + 1] += 1;
        from[j + 2] += 1;
    }
    from
}

#[test]
fn centers_need_net_inventory_not_a_returned_catalyst() {
    let start = pieces(&[0]);
    let target = pieces(&[3, 3, 3, 3, 6]);
    assert_eq!(forces(start, target), Some([1, 1, 2, -1, 1]));
    // Borrowing then returning the very same inventory has zero net ledger.
    // Even an unchanged extra inventory left in both endpoints cancels.
    let catalyst = pieces(&[3, 4, 5, 6]);
    let add = |inventory: Inventory| core::array::from_fn(|i| inventory[i] + catalyst[i]);
    assert_eq!(forces(add(start), add(target)), Some([1, 1, 2, -1, 1]));

    let mut local = forward(start, &[0, 1, 2, 2, 4]);
    let peer_start = pieces(&[3]);
    let mut peer = peer_start;
    let before_exchange = local;
    let to_local = pieces(&[3]);
    let to_peer = pieces(&[4, 5]);
    for i in 0..CELLS {
        assert!(local[i] >= to_peer[i] && peer[i] >= to_local[i]);
        local[i] += to_local[i] - to_peer[i];
        peer[i] += to_peer[i] - to_local[i];
        assert_eq!(local[i] + peer[i], before_exchange[i] + peer_start[i]);
    }
    assert_eq!(local, target);
    assert_eq!(peer, pieces(&[4, 5]));
    assert_eq!(forces(start, before_exchange), Some([1, 1, 2, 0, 1]));
    assert_eq!(forces(peer_start, peer), Some([0, 0, 0, 1, 0]));
}

fn taps<const N: usize>(words: [i64; N]) -> [i64; N] {
    let mut sum = 0;
    words.map(|word| {
        sum += word;
        sum
    })
}

fn prefixes_inverse<const N: usize>(sums: [i64; N]) -> [i64; N] {
    core::array::from_fn(|j| sums[j] - if j == 0 { 0 } else { sums[j - 1] })
}

fn golden_ticks<const N: usize>(mut seeds: [[i64; N]; 2]) -> [[i64; N]; 8] {
    core::array::from_fn(|_| {
        let [a, b] = seeds;
        seeds = [b, core::array::from_fn(|i| a[i] + b[i])];
        a
    })
}

fn check_golden_centers<const N: usize>(seed: [[i64; N]; 2]) {
    let original = golden_ticks(seed);
    let reads = original.map(taps);
    assert_eq!(
        [prefixes_inverse(reads[0]), prefixes_inverse(reads[1])],
        seed
    );
    // These 2(N - 1) directions independently move an initial word between
    // one label and the last, leaving every aggregate word unchanged.
    for i in 0..N - 1 {
        for t in 0..2 {
            let mut changed = seed;
            changed[t][i] += 1;
            changed[t][N - 1] -= 1;
            let alternative = golden_ticks(changed).map(taps);
            for k in 0..8 {
                assert_eq!(reads[k][N - 1], alternative[k][N - 1]);
            }
            assert_ne!(reads[t][i], alternative[t][i]);
        }
    }
    // The first tick, even with all channels, cannot distinguish a change
    // confined to the second initial word. At the next tick it becomes visible.
    let mut changed = seed;
    changed[1][0] += 1;
    let alternative = golden_ticks(changed).map(taps);
    assert_eq!(reads[0], alternative[0]);
    assert_ne!(reads[1], alternative[1]);
}

#[test]
fn centers_need_independent_taps_for_equal_laws() {
    check_golden_centers([[1, 3], [2, -1]]);
    check_golden_centers([[1, 3, -2], [2, -1, 4]]);
}

#[test]
fn centers_with_coprime_laws_need_only_one_aligned_tap() {
    let mut golden = [1, 3];
    let mut plastic = [2, -1, 4];
    let sum: [i64; 6] = core::array::from_fn(|_| {
        let word = golden[0] + plastic[0];
        golden = [golden[1], golden[0] + golden[1]];
        plastic = [plastic[1], plastic[2], plastic[0] + plastic[1]];
        word
    });
    let mut parts = split(sum[..5].try_into().unwrap());
    assert_eq!(
        parts,
        Parts {
            golden: [1, 3],
            plastic: [2, -1, 4]
        }
    );
    for _ in 0..5 {
        parts = parts.step().unwrap();
    }
    assert_eq!(parts.sample(), Some(i128::from(sum[5])));
}

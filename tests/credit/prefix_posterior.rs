//! A shared final allocation need not be a shared public completion trace.
use super::{Owners, booked, issue, live_records, mask};

type Menus = [u8; 3];
type Mass = [u8; 3];

const HALF: (u8, u8) = (1, 2);

fn hall_witness(menus: Menus, mass: Mass, (p, q): (u8, u8)) -> Option<u8> {
    let neighbors: [u8; 3] = core::array::from_fn(|i| {
        (0..3)
            .filter(|&j| i != j && menus[i] & menus[j] != 0)
            .fold(0, |set, j| set | (1 << j))
    });
    let weight = |set| {
        (0..3)
            .filter(|&i| set & (1 << i) != 0)
            .map(|i| mass[i])
            .sum::<u8>()
    };
    (1u8..1 << 3).find(|&set| {
        let adjacent = (0..3)
            .filter(|&i| set & (1 << i) != 0)
            .fold(0, |union, i| union | neighbors[i]);
        set & adjacent == 0 && (q - p) * weight(set) > p * weight(adjacent)
    })
}

// Independent referee: enumerate every row's allocation of mass units to actual
// trace columns, then test the posterior directly. No pairings or neighbor sets.
fn literal(menus: Menus, mass: Mass, cap: (u8, u8), split: bool) -> bool {
    fn search(
        menus: &[u8],
        mass: &[u8],
        cap: (u8, u8),
        split: bool,
        columns: &mut [Mass; 3],
    ) -> bool {
        let i = columns.len() - menus.len();
        if i == columns.len() {
            return columns.iter().all(|column| {
                cap.1 * column.iter().max().unwrap() <= cap.0 * column.iter().sum::<u8>()
            });
        }
        let total = mass[i];
        for a in 0..=total {
            for b in 0..=total - a {
                let row = [a, b, total - a - b];
                if !split && !row.contains(&total) {
                    continue;
                }
                if row
                    .iter()
                    .enumerate()
                    .any(|(j, &amount)| amount != 0 && menus[0] & (1 << j) == 0)
                {
                    continue;
                }
                for (column, amount) in columns.iter_mut().zip(row) {
                    column[i] = amount;
                }
                if search(&menus[1..], mass, cap, split, columns) {
                    return true;
                }
            }
        }
        false
    }

    search(&menus, &mass, cap, split, &mut [[0; 3]; 3])
}

const PREFIX: Owners = 0b1001;
// Owner numbers in the prose are one-based. The middle notice can omit either
// remaining owner; the outer notices force different omissions.
const NOTICES: [Owners; 3] = [0b1010, 0b0110, 0b1100];

fn grant_menus(delayed_middle: bool) -> Menus {
    // Each trace spends the one remaining issue. Tick two is still before the
    // common cutoff, but an issue at tick two is visible as a different trace.
    let traces = [(2, 1), (1, 1), (2, 2)];
    let stock = booked::<4>(PREFIX, true);
    core::array::from_fn(|i| {
        let required = mask::<4>() ^ NOTICES[i];
        let mut allowed = 0;
        for (j, (owner, tick)) in traces.into_iter().enumerate() {
            let required_tick = 1 + u8::from(delayed_middle && i == 1 && owner == 2);
            if tick != required_tick {
                continue;
            }
            let mut installed = stock;
            issue(&mut installed, owner, true);
            if live_records(&installed) & required == required {
                allowed |= 1 << j;
            }
        }
        allowed
    })
}

#[test]
fn fixed_prefix_weights_and_public_timing_change_the_answer() {
    let menus = grant_menus(false);
    let uniform = [2, 2, 2];
    for (cap, failure) in [(HALF, Some(0b101)), ((3, 5), Some(0b101)), ((2, 3), None)] {
        assert_eq!(hall_witness(menus, uniform, cap), failure);
        assert_eq!(literal(menus, uniform, cap, true), failure.is_none());
    }

    let balanced = [2, 4, 2];
    assert_eq!(hall_witness(menus, balanced, HALF), None);
    assert!(literal(menus, balanced, HALF, true));
    assert!(!literal(menus, balanced, HALF, false));

    let delayed = grant_menus(true);
    let omit_only = delayed.map(|row| (row & 0b011) | (row >> 2));
    assert!(literal(omit_only, balanced, HALF, true));
    assert_eq!(hall_witness(delayed, balanced, HALF), Some(0b001));
    assert!(!literal(delayed, balanced, HALF, true));
}

#[test]
fn weighted_hall_matches_literal_posterior_on_small_menus() {
    for a in 0..8 {
        for b in 0..8 {
            for c in 0..8 {
                let menus = [a, b, c];
                // Independent integer prior weights 1 or 2, measured in half
                // units. Symmetrizing an integral transport needs at most halves.
                for profile in 0..8 {
                    let mass = core::array::from_fn(|i| 2 + 2 * ((profile >> i) & 1));
                    assert_eq!(
                        hall_witness(menus, mass, HALF).is_none(),
                        literal(menus, mass, HALF, true),
                        "{menus:?}, {mass:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn three_pairwise_shared_traces_do_not_share_one_trace() {
    let pairwise = [0b011, 0b110, 0b101];
    let mass = [2; 3];
    assert!(literal(pairwise, mass, HALF, true));
    assert!(!literal(pairwise, mass, (1, 3), true));
    assert!(literal([0b001; 3], mass, (1, 3), false));
}

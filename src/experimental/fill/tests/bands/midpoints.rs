//! Three ticks on one clock, before the dealer wraps a turn or ranks an address.
//! See docs/research/phase/laws.md for the bounds that end each search.

use super::laws::LAWS;
use crate::cover;
use std::collections::{BTreeMap, BTreeSet};

// Ascending coefficients of x^i modulo x^d - q, padded to the largest degree.
type Address = [i128; 6];

fn powers<const N: usize>(q: &[i128]) -> [Address; N] {
    let d = q.len();
    let mut rows = [[0_i128; 6]; N];
    rows[0][0] = 1;
    for i in 1..N {
        let last = rows[i - 1][d - 1];
        for (j, &factor) in q.iter().enumerate() {
            let shift = if j == 0 { 0 } else { rows[i - 1][j - 1] };
            let x = last
                .checked_mul(factor)
                .unwrap()
                .checked_add(shift)
                .unwrap();
            assert!(x.unsigned_abs() < 1 << 126);
            rows[i][j] = x;
        }
    }
    rows
}

fn halves(rows: &[Address], gap: usize) -> impl Iterator<Item = (usize, usize)> {
    (1..rows.len() - gap).flat_map(move |m| {
        let mut end = rows[m].map(|x| 2 * x);
        end[0] -= 1;
        (m + 1..=m + gap)
            .filter(move |&n| rows[n] == end)
            .map(move |n| (m, n))
    })
}

#[test]
fn only_two_mapped_steps_have_a_midpoint() {
    const { assert!(5_u128.pow(11) > 3_u128.pow(16)) };
    let mut hits = BTreeSet::new();
    for (name, q, _, _) in LAWS {
        match name {
            "sixth" => assert_eq!(q, [-1, 1]),
            "28" => assert_eq!(q[0].abs(), 7),
            _ => {
                assert_eq!(q[0].abs(), 1);
                let rows = powers::<65>(q);
                let trace: i128 = (0..q.len()).map(|i| rows[16 + i][i]).sum();
                assert!(trace.abs() >= 5 * q.len() as i128, "{name}");
                hits.extend(halves(&rows, 10).map(|pair| (name, pair)));
            }
        }
    }
    assert_eq!(
        hits,
        BTreeSet::from([("golden", (2, 3)), ("plastic", (5, 7))])
    );
}

#[test]
fn the_six_oriented_unit_cubics_and_their_lab_entries() {
    // (53/49)^14 > 2.99, so the 29th power exceeds nine without forming 53^29.
    const {
        assert!(100 * 53_i128.pow(14) > 299 * 49_i128.pow(14));
        assert!(299_i128.pow(2) * 53 > 9 * 100_i128.pow(2) * 49);
        assert!(53_i128.pow(15) > 3 * 49_i128.pow(15));
    }
    let mut hits = BTreeSet::new();
    for a in -7..=7 {
        for b in -7..=7 {
            for c in [-1, 1] {
                if 1 + a + b + c == 0 || -1 + a - b + c == 0 {
                    continue;
                }
                let rows = powers::<43>(&[i128::from(-c), i128::from(-b), i128::from(-a)]);
                for (m, n) in halves(&rows, 14) {
                    hits.insert(([a, b, c], m, n));
                    hits.insert(([b * c, a * c, c], n - m, n));
                }
            }
        }
    }
    let expected = [
        ([0, -1, -1], 5, 7, true),
        ([1, 0, -1], 2, 7, false),
        ([-1, -1, -1], 3, 4, true),
        ([1, 1, -1], 1, 4, false),
        ([1, 0, 1], 5, 7, false),
        ([0, 1, 1], 2, 7, false),
    ];
    for ([a, b, c], m, n, admitted) in expected {
        assert!(hits.remove(&([a, b, c], m, n)));
        assert_eq!(cover::powers([c, b, a]).is_some(), admitted);
    }
    assert!(hits.is_empty(), "{hits:?}");
}

#[test]
fn the_only_plastic_lines_are_the_half_and_the_three_quarters() {
    const {
        let a = 100_i128.pow(2);
        let b = 87_i128.pow(2);
        assert!(a.pow(3) < a * b.pow(2) + b.pow(3));
        // At (1,14) both long powers are below (1/2)^4. At (14,1) clear 100^17.
        assert!(2 * 87_i128.pow(7) < 100_i128.pow(7));
        assert!(87 * 2_i128.pow(4) + 2 * 100 < 100 * 2_i128.pow(4));
        assert!(
            87_i128.pow(14) * 100_i128.pow(3) + b * 100_i128.pow(15) + 87_i128.pow(17)
                < 100_i128.pow(17)
        );
    }
    let rows = powers::<15>(super::laws::law("plastic"));
    let mut first = BTreeMap::new();
    let mut repeats = BTreeMap::new();
    for (i, &[a, b, c, ..]) in rows.iter().enumerate().skip(1) {
        let delta = [a - 1, b, c];
        let content = delta.iter().fold(0, |mut u, v| {
            let mut v = v.abs();
            while v != 0 {
                (u, v) = (v, u % v);
            }
            u
        });
        let direction = delta.map(|x| x / content);
        if let Some(previous) = first.insert(direction, (i, content)) {
            assert!(
                repeats
                    .insert(direction, (previous, (i, content)))
                    .is_none()
            );
        }
    }
    assert_eq!(
        repeats,
        BTreeMap::from([
            ([0, 1, 1], ((5, 1), (7, 2))),
            ([2, 4, 3], ((13, 3), (14, 4))),
        ])
    );
}

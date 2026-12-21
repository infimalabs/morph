//! Compare the two pinned streaming callers without depending on Spice at build time.

#[path = "cutoff/pinned.rs"]
mod pinned;
#[path = "cutoff/prefix.rs"]
mod prefix;
#[allow(dead_code)]
mod support;

use morph::partition::Partition;
use prefix::{Cut, take};

// Independently sum every prefix in a wider type. Only the indexed control
// has cumulative ends; the streaming caller sees widths on demand.
fn check(widths: &[usize], rows: usize, budget: usize) -> (usize, usize) {
    let total = |n: usize| widths[..n].iter().map(|&w| w as u128).sum::<u128>();
    let expected = (0..=rows.min(widths.len()))
        .rev()
        .find(|&n| total(n) <= budget as u128)
        .unwrap();
    let ends: Result<Vec<u64>, _> = (1..=widths.len()).map(|n| total(n).try_into()).collect();
    if let Ok(ends) = ends {
        let index = Partition::from_ends(&ends).unwrap();
        assert_eq!(index.prefix_len(budget as u64).min(rows), expected);
    }
    let mut used = 0;
    let mut calls = 0;
    for (i, &width) in widths.iter().enumerate() {
        let cut = take(i, &mut used, rows, budget, || {
            calls += 1;
            Ok::<_, ()>(width)
        })
        .unwrap();
        if i == expected {
            assert_eq!(
                cut,
                if i == rows {
                    Cut::Rows
                } else {
                    Cut::Bytes(width)
                }
            );
            break;
        }
        assert_eq!(cut, Cut::Admit(width));
    }
    assert_eq!(calls, (expected + 1).min(rows).min(widths.len()));
    assert_eq!(used as u128, total(expected));
    (expected, used)
}

#[test]
fn whole_prefix_or_first_refusal() {
    for n in 0..=5 {
        for mut code in 0..4usize.pow(n) {
            let widths: Vec<_> = (0..n)
                .map(|_| {
                    let width = code % 4;
                    code /= 4;
                    width
                })
                .collect();
            for rows in 0..=widths.len() + 1 {
                for bytes in 0..=6 {
                    check(&widths, rows, bytes);
                }
            }
        }
    }
    let max = usize::MAX;
    assert_eq!(check(&[1, max, 0], max, max), (1, 1));
    assert_eq!(check(&[max, 0, 1], max, max), (2, max));
    let mut used = 2;
    assert_eq!(take(1, &mut used, 2, 3, || Err("length")), Err("length"));
    assert_eq!(used, 2);
    for (budget, cut) in [(3, (1, 2)), (5, (3, 5)), (3, (1, 2))] {
        assert_eq!(check(&[2, 2, 1], 3, budget), cut);
    }
}

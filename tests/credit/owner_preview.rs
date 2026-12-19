//! Publish the preview and the ordered issues, not just the omitted owner.
use super::{Owners, booked, issue, live_records, mask, notices, serve_rows};
use shared_preview::frontier;

#[path = "shared_preview.rs"]
mod shared_preview;

// By symmetry fix the first L recipients. Search all continuations of those
// issues, giving each symbol its own prefix and every notice its own suffix.
fn feasible<const D: usize>(
    rows: &[Owners],
    early: usize,
    installed: usize,
    symbols: usize,
) -> bool {
    let mut menus = Vec::new();
    for prefix in notices::<D>(early as u32) {
        if prefix.trailing_ones() < installed as u32 {
            continue;
        }
        let mut served = 0;
        for (i, &s) in rows.iter().enumerate() {
            if serve_rows::<D>(prefix, &[s]) {
                served |= 1 << i;
            }
        }
        menus.push(served);
    }
    fn cover(menus: &[usize], left: usize, budget: usize) -> bool {
        left == 0
            || (budget > 0
                && menus
                    .iter()
                    .enumerate()
                    .any(|(i, &served)| cover(&menus[i + 1..], left & !served, budget - 1)))
    }
    cover(&menus, (1 << rows.len()) - 1, symbols)
}

// The last entry records the unserved owner. Every other entry is an
// irreversible issue; the receiver fixes the first m using the symbol alone.
pub(super) fn order<const D: usize>(m: usize, group: Owners, omit: usize) -> [usize; D] {
    let mut word = [omit; D];
    let mut prefix = 0;
    let available = (0..D).filter(|i| group & (1 << i) == 0);
    for (slot, i) in word[..m].iter_mut().zip(available) {
        *slot = i;
        prefix |= 1 << i;
    }
    let late = (0..D).filter(|&i| i != omit && prefix & (1 << i) == 0);
    for (slot, i) in word[m..].iter_mut().zip(late) {
        *slot = i;
    }
    word
}

pub(super) fn install<const D: usize>(word: [usize; D], s: Owners) {
    let mut stock = booked::<D>(0, true);
    for &i in &word[..D - 1] {
        issue(&mut stock, i, true);
    }
    let paid = live_records(&stock);
    assert_eq!(paid | s, mask::<D>());
    assert_eq!(paid ^ mask::<D>(), 1 << word[D - 1]);
}

// Split the consecutive eligible owners into groups of at most d-m.
pub(super) fn group_for(eligible: Owners, width: usize, j: usize) -> (usize, Owners) {
    let first = eligible.trailing_zeros() as usize;
    let symbol = (j - first) / width;
    let group = ((1 << width) - 1) << (first + symbol * width);
    (symbol, eligible & group)
}

fn deadlines<const D: usize>() {
    for m in 1..D {
        let rows = notices::<D>(m as u32);
        for installed in 0..=m {
            for symbols in 1..=D {
                let r = (D - installed).min(symbols * (D - m));
                assert_eq!(feasible::<D>(&rows, m, installed, symbols), r > D - m);
                if r > D - m {
                    let (num, den) = frontier::<D>(m, installed, symbols, 1, false);
                    assert_eq!(num * rows.len() * (m + r - D), den * r);
                }
            }
        }
    }
}

#[test]
fn preview_deadlines_match_literal_grants_and_trace_counts() {
    deadlines::<2>();
    deadlines::<3>();
    deadlines::<4>();
    deadlines::<5>();
}

#[test]
fn same_final_assignment_can_disclose_the_entire_notice() {
    const D: usize = 5;
    let (num, den) = frontier::<D>(2, 0, 2, 1, false);
    assert_eq!(num * (D - 1), den);
    let (late, total) = frontier::<D>(2, 1, 2, 1, false);
    assert!(late * den > num * total);
    let (leaked, total) = frontier::<D>(2, 0, 2, 1, true);
    assert_eq!(leaked, total);
}

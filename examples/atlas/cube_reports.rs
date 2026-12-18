//! Compare equal-count box banks against a direct sum over cube cells.

use std::{iter::Sum, num::Wrapping, ops::Sub};

// A box has free axes and fixed-one axes; all remaining axes are fixed zero.
fn box_sum<T: Copy + Sum>(cells: &[T], free: usize, ones: usize) -> T {
    cells
        .iter()
        .enumerate()
        .filter_map(|(v, &value)| (v & !free == ones).then_some(value))
        .sum()
}

fn anchored_reports<T: Copy + Sum>(cells: &[T]) -> Vec<T> {
    (0..cells.len())
        .map(|free| box_sum(cells, free, 0))
        .collect()
}

fn decode_anchored<T: Copy + Sub<Output = T>>(reports: &mut [T]) {
    let mut bit = 1;
    while bit < reports.len() {
        for v in 0..reports.len() {
            if v & bit != 0 {
                reports[v] = reports[v] - reports[v ^ bit];
            }
        }
        bit <<= 1;
    }
}

fn edge_reports<T: Copy + Sum>(cells: &[T], parents: &[usize]) -> Vec<T> {
    std::iter::once(box_sum(cells, 0, 0))
        .chain(parents.iter().enumerate().map(|(i, &p)| {
            let child = i + 1;
            box_sum(cells, child ^ p, p)
        }))
        .collect()
}

fn decode_edges<T: Copy + Sub<Output = T>>(reports: &mut [T], parents: &[usize]) {
    for (i, &p) in parents.iter().enumerate() {
        let child = i + 1;
        reports[child] = reports[child] - reports[p];
    }
}

fn first_parents(size: usize) -> Vec<usize> {
    (1..size).map(|v| v & (v - 1)).collect()
}

fn check_round_trip<T: Copy + Eq + std::fmt::Debug + Sum + Sub<Output = T>>(
    cells: &[T],
    parents: &[usize],
) {
    let mut anchored = anchored_reports(cells);
    let mut edges = edge_reports(cells, parents);
    decode_anchored(&mut anchored);
    decode_edges(&mut edges, parents);
    assert_eq!(anchored, cells);
    assert_eq!(edges, cells);
}

fn signed_cells(size: usize) -> Vec<i64> {
    (0..size as i64).map(|v| v * v - size as i64).collect()
}

fn parity(v: usize) -> i64 {
    if v.count_ones().is_multiple_of(2) {
        1
    } else {
        -1
    }
}

#[test]
fn cube_reports_recover_exact_integers_and_wrapping_words() {
    for d in 1..=5 {
        let size = 1 << d;
        let parents = first_parents(size);
        let cells = signed_cells(size);
        check_round_trip(&cells, &parents);

        // These positive summands cross the signed word boundary in both banks.
        let base = Wrapping(i64::MAX / 2 + 1 + size as i64);
        let wrapped: Vec<_> = cells.iter().map(|&x| base + Wrapping(x)).collect();
        assert!(box_sum(&wrapped, 1, 0).0 < 0);
        check_round_trip(&wrapped, &parents);
    }
}

#[test]
fn cube_reports_all_small_parent_banks_recover_basis_vectors() {
    for d in 1..=3 {
        let size = 1usize << d;
        let banks: usize = (1..size).map(|v| v.count_ones() as usize).product();
        let mut cells = vec![0i64; size];
        for mut bank in 0..banks {
            let parents: Vec<_> = (1..size)
                .map(|v| {
                    let choices = v.count_ones() as usize;
                    let which = bank % choices;
                    bank /= choices;
                    let bit = (0..d)
                        .map(|axis| 1 << axis)
                        .filter(|bit| v & bit != 0)
                        .nth(which)
                        .unwrap();
                    v ^ bit
                })
                .collect();
            for source in 0..size {
                cells[source] = 1;
                check_round_trip(&cells, &parents);
                cells[source] = 0;
            }
        }
    }
}

#[test]
fn cube_reports_signed_errors_attain_each_gain() {
    for d in 1..=5 {
        let size = 1 << d;
        let cells = signed_cells(size);
        let parents = first_parents(size);
        let mut anchored = anchored_reports(&cells);
        let mut edges = edge_reports(&cells, &parents);
        for v in 0..size {
            anchored[v] += parity(v);
            edges[v] += parity(v);
        }
        decode_anchored(&mut anchored);
        decode_edges(&mut edges, &parents);
        for (v, &truth) in cells.iter().enumerate() {
            assert_eq!(anchored[v] - truth, parity(v) * (1 << v.count_ones()));
            assert_eq!(edges[v] - truth, parity(v) * i64::from(1 + v.count_ones()));
            let direct = box_sum(&cells, 0, v) + parity(v);
            assert_eq!((direct - truth).abs(), 1);
        }
    }
}

#[test]
fn cube_reports_every_authorized_box_has_the_same_noisy_reply() {
    for d in 1..=5 {
        let size = 1 << d;
        let alternating: Vec<_> = (0..size).map(parity).collect();
        let plus: Vec<_> = (0..size)
            .map(|v| parity(v) * i64::from(1 + v.count_ones()))
            .collect();
        let minus: Vec<_> = plus.iter().map(|&x| -x).collect();
        for free in 0..size {
            for ones in (0..size).filter(|&v| v & free == 0) {
                if free != 0 {
                    assert_eq!(box_sum(&alternating, free, ones), 0);
                } else if ones != 0 {
                    continue; // Only the zero-corner singleton is authorized.
                }
                let exact = if free.count_ones() <= 1 { 1 } else { 0 };
                for cells in [&plus, &minus] {
                    assert_eq!(box_sum(cells, free, ones).abs(), exact);
                }
            }
        }
        assert_eq!(plus[size - 1].abs_diff(minus[size - 1]), 2 * (d + 1));
    }
}

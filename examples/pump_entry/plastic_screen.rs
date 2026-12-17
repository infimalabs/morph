//! A fixed six-node corpus. Both arms use the same exact polynomial and factor test.
use super::{Cartan, MAX, Plastic, exact};
use std::{hint::black_box, time::Instant};

#[path = "plastic_order.rs"]
mod circular_orders;

type Edges = &'static [(usize, usize)];
const BOX: [Edges; 4] = [
    &[
        (0, 2),
        (0, 3),
        (0, 4),
        (0, 5),
        (1, 2),
        (1, 3),
        (1, 4),
        (1, 5),
    ], // K2,4
    &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 0), (0, 5)],
    &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0)],
    &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0), (0, 2)], // second cycle: order screen inapplicable
];
const POS: [[usize; 6]; 4] = [
    [0, 1, 2, 3, 4, 5],
    [0, 2, 1, 3, 4, 5],
    [0, 3, 1, 4, 2, 5],
    [5, 4, 3, 2, 1, 0],
];
const WEIGHTS: usize = 8;

fn pop(mask: &mut u8) -> usize {
    let v = mask.trailing_zeros() as usize;
    *mask &= *mask - 1;
    v
}

fn matching(adj: &[u8; 6], mut left: u8) -> bool {
    if left == 0 {
        return true;
    }
    let first = pop(&mut left);
    let mut partners = left & adj[first];
    while partners != 0 {
        let partner = pop(&mut partners);
        if matching(adj, left & !(1 << partner)) {
            return true;
        }
    }
    false
}

// All corpus supports are connected. Six edges then means exactly one cycle.
// Peel leaves, then recover its cyclic order once, before assigning weights.
fn cycle(edges: Edges, adj: &[u8; 6]) -> ([usize; 6], usize) {
    let mut order = [0; 6];
    if edges.len() != 6 {
        return (order, 0);
    }
    let mut live = 0b11_1111u8;
    while let Some(v) = (0..6).find(|&v| live & (1 << v) != 0 && (adj[v] & live).count_ones() == 1)
    {
        live &= !(1 << v);
    }
    let n = live.count_ones() as usize;
    let mut v = live.trailing_zeros() as usize;
    for slot in &mut order[..n] {
        *slot = v;
        live &= !(1 << v);
        v = (live & adj[v]).trailing_zeros() as usize;
    }
    (order, n)
}

fn exempt(cycle: &[usize], pos: &[usize; 6]) -> bool {
    if cycle.is_empty() {
        return false;
    }
    let ups = cycle
        .iter()
        .zip(cycle.iter().cycle().skip(1))
        .filter(|&(i, j)| pos[*i] < pos[*j])
        .count();
    let h = ups.min(cycle.len() - ups);
    2 * h == cycle.len() || (cycle.len() == 5 && h == 1)
}

fn positive(law: &[i128]) -> bool {
    Plastic::from_polynomial(law).unwrap() == Plastic([0; 3])
}

#[derive(Debug, Default, PartialEq, Eq)]
struct ResultSet {
    rejected_supports: usize,
    rejected_orders: usize, // after the support check
    exact_calls: usize,
    hits: Vec<(usize, usize, usize)>,
}

fn search(corpus: &[Edges], screen: bool) -> ResultSet {
    let mut result = ResultSet::default();
    for (graph, &edges) in corpus.iter().enumerate() {
        let (ring, n) = if screen {
            let mut adj = [0; 6];
            for &(i, j) in edges {
                adj[i] |= 1 << j;
                adj[j] |= 1 << i;
            }
            if !matching(&adj, 0b11_1111) {
                result.rejected_supports += 1;
                continue;
            }
            cycle(edges, &adj)
        } else {
            ([0; 6], 0)
        };
        for (order, pos) in POS.iter().enumerate() {
            if screen && exempt(&ring[..n], pos) {
                result.rejected_orders += 1;
                continue;
            }
            for w in 0..WEIGHTS {
                let mut a: Cartan = [[0; MAX]; MAX];
                for (i, row) in a[..6].iter_mut().enumerate() {
                    row[i] = 2;
                }
                for (k, &(u, v)) in edges.iter().enumerate() {
                    let (i, j) = (pos[u], pos[v]);
                    a[i][j] = -1 - i64::from(k < 2 && w & (1 << k) != 0);
                    a[j][i] = -1 - i64::from(k == 2 && w & 4 != 0);
                }
                result.exact_calls += 1;
                if positive(&exact(6, &a)) {
                    result.hits.push((graph, order, w));
                }
            }
        }
    }
    result
}

#[test]
fn plastic_screen_compares_the_same_weighted_candidates() {
    assert!(positive(&[-1, -1, 0, 1]));
    assert!(!positive(&[1, -1, 0, 1])); // reflected cubic is not the target
    for (name, corpus, rejected) in [
        ("mixed", BOX.as_slice(), (1, 3)),
        ("two-cycle", &BOX[3..], (0, 0)),
    ] {
        let total = corpus.len() * POS.len() * WEIGHTS;
        let mut samples = [[0u128; 7]; 2];
        for round in 0..7 {
            let mut pair = [ResultSet::default(), ResultSet::default()];
            for arm in [round % 2, 1 - round % 2] {
                let start = Instant::now();
                pair[arm] = black_box(search(black_box(corpus), black_box(arm == 1)));
                samples[arm][round] = start.elapsed().as_nanos();
            }
            let [plain, filtered] = pair;
            assert_eq!(plain.hits, filtered.hits);
            assert_eq!(plain.exact_calls, total);
            assert_eq!(
                (filtered.rejected_supports, filtered.rejected_orders),
                rejected
            );
            let skipped = (rejected.0 * POS.len() + rejected.1) * WEIGHTS;
            assert_eq!(filtered.exact_calls, total - skipped);
            if round == 6 {
                for arm in &mut samples {
                    arm.sort_unstable();
                }
                println!(
                    "{name}: supports/orders rejected {:?}, weights skipped {skipped}, exact {total}->{}, hits {}, median ns plain/screen {}/{}",
                    rejected,
                    filtered.exact_calls,
                    plain.hits.len(),
                    samples[0][3],
                    samples[1][3]
                );
            }
        }
    }
}

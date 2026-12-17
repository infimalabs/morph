use std::{vec, vec::Vec};

pub(super) fn nesting(adjacency: &[Vec<usize>], v: usize, parent: usize) -> Vec<u8> {
    let mut children: Vec<Vec<u8>> = adjacency[v]
        .iter()
        .filter(|&&u| u != parent)
        .map(|&u| nesting(adjacency, u, v))
        .collect();
    children.sort();
    let mut nested = vec![b'('];
    nested.extend(children.concat());
    nested.push(b')');
    nested
}

/// A tree's nesting read from its center, the same for isomorphic trees and no others.
pub(super) fn canonical(adjacency: &[Vec<usize>]) -> Vec<u8> {
    let mut degree: Vec<usize> = adjacency.iter().map(Vec::len).collect();
    let mut layer: Vec<usize> = (0..adjacency.len()).filter(|&v| degree[v] <= 1).collect();
    let mut left = adjacency.len();
    while left > 2 {
        left -= layer.len();
        let mut next = Vec::new();
        for &v in &layer {
            for &u in &adjacency[v] {
                degree[u] -= 1;
                if degree[u] == 1 {
                    next.push(u);
                }
            }
        }
        layer = next;
    }
    layer
        .iter()
        .map(|&c| nesting(adjacency, c, usize::MAX))
        .min()
        .unwrap()
}

/// Adding one leaf to each smaller tree reaches all trees within the degree cap.
pub(super) fn trees_up_to(vertices: usize, cap: usize) -> Vec<Vec<Vec<Vec<usize>>>> {
    let mut by_size = vec![vec![vec![Vec::new()]]];
    for n in 2..=vertices {
        let mut seen = std::collections::BTreeMap::new();
        for tree in &by_size[n - 2] {
            for v in (0..n - 1).filter(|&v| tree[v].len() < cap) {
                let mut grown = tree.clone();
                grown[v].push(n - 1);
                grown.push(vec![v]);
                seen.entry(canonical(&grown)).or_insert(grown);
            }
        }
        by_size.push(seen.into_values().collect());
    }
    by_size
}

use super::hypertrees::tree;
use super::polynomial::{Poly, cubic, divide, radius_law};
use morph::experimental::cartan::Cartan;
use morph::experimental::star::BranchTree;

/// A tree: connected, with one edge fewer than nodes.
pub(super) fn assert_tree(adjacency: &[Vec<usize>]) {
    let n = adjacency.len();
    assert_eq!(adjacency.iter().map(Vec::len).sum::<usize>(), 2 * (n - 1));
    let mut reached = vec![false; n];
    let mut stack = vec![0];
    reached[0] = true;
    while let Some(v) = stack.pop() {
        for &w in &adjacency[v] {
            if !reached[w] {
                reached[w] = true;
                stack.push(w);
            }
        }
    }
    assert!(reached.iter().all(|&r| r));
}

pub(super) fn tree_cartan(adjacency: &[Vec<usize>]) -> Cartan {
    let n = adjacency.len();
    let mut form = vec![vec![0_i64; n]; n];
    for (v, row) in form.iter_mut().enumerate() {
        row[v] = 2;
        for &w in &adjacency[v] {
            row[w] = -1;
        }
    }
    Cartan::new(form).unwrap()
}

/// Whether the crate's squared law contains the factor, if it fits 128 bits.
pub(super) fn squared_divides(adjacency: &[Vec<usize>], factor: &[i128]) -> Option<bool> {
    let law = tree_cartan(adjacency).squared_law().ok()?;
    Some(
        morph::polynomial::exact_quotient(&law, factor)
            .unwrap()
            .is_some(),
    )
}

pub(super) fn assert_squared_factor(adjacency: &[Vec<usize>], factor: &[i128]) {
    assert_eq!(squared_divides(adjacency, factor), Some(true), "{factor:?}");
}

/// Whether the expanded Coxeter polynomial contains both factors, if it fits.
pub(super) fn divides(adjacency: &[Vec<usize>], p: &[i128], reversed: &[i128]) -> Option<bool> {
    let law: Poly = tree_cartan(adjacency)
        .coxeter_law()?
        .into_iter()
        .map(i128::from)
        .collect();
    Some(divide(&law, p).is_some_and(|rest| divide(&rest, reversed).is_some()))
}

/// [`divides`] for the cubic x³ − t·x² + s·x − 1.
pub(super) fn carries(adjacency: &[Vec<usize>], t: i128, s: i128) -> Option<bool> {
    let (p, reversed) = cubic(t, s);
    divides(adjacency, &p, &reversed)
}

/// Certify that a tree's squared spectral radius is the top root of `law`,
/// the law of `p`, and return its node count: by [`carried`], and by the
/// Coxeter polynomial's division by p and by its reversal.
pub(super) fn certify_tree(
    law: &[i128],
    p: &[i128],
    reversed: &[i128],
    connectors: &[u32],
    degrees: &[i128],
) -> usize {
    let adjacency = tree(connectors, degrees);
    assert!(carried(&adjacency, law), "{p:?}");
    assert_eq!(divides(&adjacency, p, reversed), Some(true), "{p:?}");
    adjacency.len()
}

/// [`certify_tree`] for the cubic x³ − t·x² + s·x − 1.
pub(super) fn certify(t: i128, s: i128, connectors: &[u32], degrees: &[i128]) -> usize {
    let (p, reversed) = cubic(t, s);
    certify_tree(&radius_law(t, s), &p, &reversed, connectors, degrees)
}

/// The tree whose edges join each node after the first to an earlier parent,
/// in order.
pub(super) fn tree_of(edges: impl IntoIterator<Item = (usize, usize)>) -> Vec<Vec<usize>> {
    let mut adjacency = vec![Vec::new()];
    for (parent, child) in edges {
        assert_eq!(child, adjacency.len());
        adjacency.push(vec![parent]);
        adjacency[parent].push(child);
    }
    adjacency
}

/// Whether the library's branch certificate puts the top root of the monic
/// `law` at the top of the tree's squared spectrum. The tree must be one.
pub(super) fn carried(adjacency: &[Vec<usize>], law: &[i128]) -> bool {
    let edges = adjacency
        .iter()
        .enumerate()
        .flat_map(|(v, near)| near.iter().filter(move |&&w| v < w).map(move |&w| (v, w)));
    BranchTree::from_edges(edges)
        .expect("a tree")
        .carries(law)
        .unwrap()
}

/// A new node joined to `parent`.
pub(super) fn grow(adjacency: &mut Vec<Vec<usize>>, parent: usize) -> usize {
    let node = adjacency.len();
    adjacency.push(vec![parent]);
    adjacency[parent].push(node);
    node
}

/// The rooted tree below `v` up to isomorphism.
pub(super) fn shape(adjacency: &[Vec<usize>], v: usize, parent: usize) -> String {
    let mut below: Vec<String> = adjacency[v]
        .iter()
        .filter(|&&w| w != parent)
        .map(|&w| shape(adjacency, w, v))
        .collect();
    below.sort();
    format!("({})", below.concat())
}

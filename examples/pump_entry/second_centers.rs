//! Inertia of 2I − A for a rooted tree; parents precede their children.
use super::exact::{Q, int};
use std::cmp::Ordering;

fn inertia(parents: &[usize]) -> (usize, usize) {
    let mut pivots: Vec<Option<Q>> = vec![Some(int(2)); parents.len() + 1];
    let (mut negative, mut null) = (0, 0);
    for v in (0..pivots.len()).rev() {
        let Some(pivot) = pivots[v] else { continue };
        let parent = v.checked_sub(1).map(|i| parents[i]);
        if pivot == int(0) {
            if let Some(p) = parent.filter(|&p| pivots[p].is_some()) {
                // The leaf/parent block has determinant −1. Its inverse's
                // parent diagonal is zero, so no surviving neighbor changes.
                pivots[p] = None;
                negative += 1;
            } else {
                null += 1;
            }
        } else {
            negative += usize::from(pivot < int(0));
            if let Some(value) = parent.and_then(|p| pivots[p].as_mut()) {
                *value = *value - int(1) / pivot;
            }
        }
    }
    (negative, null)
}

fn arm(parents: &mut Vec<usize>, mut parent: usize, length: usize) {
    for _ in 0..length {
        parents.push(parent);
        parent = parents.len();
    }
}

#[test]
fn a_second_center_crosses_the_threshold_only_far_down_the_long_arm() {
    for n in 6..=20 {
        let c = n - 4;
        let mut parents = Vec::with_capacity(n + 8);
        for len in [1, 2, c] {
            arm(&mut parents, 0, len);
        }
        for v in 0..n {
            for s in 1..=4 {
                for t in s..=4 {
                    parents.push(v); // New center n, joined by one edge.
                    arm(&mut parents, n, s);
                    arm(&mut parents, n, t);
                    let expected = if v > 3 + 6 {
                        let d = v - 3;
                        let (l, r) = (d - 6, c + 1 - d);
                        match ((s + 1) * (t + 1) * l * r).cmp(&((s + t + 2) * (l + r))) {
                            Ordering::Greater => (2, 0),
                            Ordering::Equal => (1, 1),
                            Ordering::Less => (1, 0),
                        }
                    } else {
                        (1, 0)
                    };
                    assert_eq!(inertia(&parents), expected, "E{n}, site {v}, arms {s},{t}");
                    parents.truncate(n - 1);
                }
            }
        }
    }
}

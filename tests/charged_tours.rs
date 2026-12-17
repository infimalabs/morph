//! Reconstruct a tree's lifted law using only the lengths of its charged tours.
#[path = "../src/experimental/star/tests/tree_shapes.rs"]
mod tree_shapes;
use std::collections::BTreeMap;

fn choose(n: usize, k: usize) -> i128 {
    (0..k).fold(1, |v, j| v * (n - j) as i128 / (j + 1) as i128)
}

fn tour_law(tree: &[Vec<usize>]) -> Vec<i128> {
    let n = tree.len();
    let sites: Vec<_> = (0..n).filter(|&i| tree[i].len() != 2).collect();
    let q: Vec<_> = sites.iter().map(|&i| tree[i].len() as i128 - 2).collect();
    let distance: Vec<Vec<_>> = sites
        .iter()
        .map(|&i| {
            let mut steps = vec![usize::MAX; n];
            steps[i] = 0;
            let mut queue = vec![i];
            while let Some(v) = queue.pop() {
                for &w in &tree[v] {
                    if steps[w] == usize::MAX {
                        steps[w] = steps[v] + 1;
                        queue.push(w);
                    }
                }
            }
            sites.iter().map(|&j| steps[j]).collect()
        })
        .collect();
    let unit: i128 = (1..=n as i128).product(); // clear the k in tr(B^k)/k
    let mut log = vec![0; n + 1];
    for (m, v) in log.iter_mut().enumerate().skip(1) {
        *v = unit / m as i128;
    } // -log(1-x)
    for start in 0..sites.len() {
        let empty = || vec![vec![0; 2 * n + 1]; sites.len()];
        let mut state = empty();
        state[start][0] = 1;
        for k in 1..=n {
            let mut next = empty();
            for (i, row) in state.iter().enumerate() {
                for (j, dest) in next.iter_mut().enumerate() {
                    let d = distance[i][j];
                    for (v, &w) in dest.iter_mut().skip(d).zip(row) {
                        *v += q[j] * w;
                    }
                }
            }
            state = next;
            for half in 0..=n - k {
                let weight = state[start][2 * half] * (unit / k as i128);
                for (m, v) in log.iter_mut().enumerate().skip(k + half) {
                    *v += weight * choose(m - half - 1, k - 1);
                }
            }
        }
    }
    let mut law = vec![1];
    for m in 1..=n {
        let v: i128 = (1..=m).map(|j| j as i128 * log[j] * law[m - j]).sum();
        let d = unit * m as i128;
        assert_eq!(v % d, 0);
        law.push(-v / d);
    }
    law
}

// In det((1+x)I-uA) only fixed points and disjoint edge transpositions survive.
fn matching_law(tree: &[Vec<usize>]) -> Vec<i128> {
    let edges: Vec<_> = tree
        .iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.iter()
                .filter_map(move |&j| (i < j).then_some((1 << i) | (1 << j)))
        })
        .collect::<Vec<usize>>();
    let n = tree.len();
    let mut law = vec![0; n + 1];
    for mask in 0usize..1 << edges.len() {
        let mut used = 0;
        if edges
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .all(|(_, e)| {
                let free = used & e == 0;
                used |= e;
                free
            })
        {
            let k = mask.count_ones() as usize;
            for j in 0..=n - 2 * k {
                law[k + j] += (-1i128).pow(k as u32) * choose(n - 2 * k, j);
            }
        }
    }
    law
}

#[test]
fn tours_recover_the_law_and_its_first_collision() {
    let mut duplicates = vec![];
    for (size, trees) in tree_shapes::trees_up_to(8, usize::MAX).iter().enumerate() {
        assert_eq!(trees.len(), [1, 1, 1, 2, 3, 6, 11, 23][size]);
        let mut seen = BTreeMap::new();
        for tree in trees {
            let law = tour_law(tree);
            assert_eq!(law, matching_law(tree));
            let mut degrees: Vec<_> = tree.iter().map(Vec::len).collect();
            degrees.sort();
            if let Some(other) = seen.insert(law, degrees.clone()) {
                let mut pair = [other, degrees];
                pair.sort();
                duplicates.push(pair);
            }
        }
    }
    assert_eq!(
        duplicates,
        [[vec![1, 1, 1, 1, 1, 1, 4, 4], vec![1, 1, 1, 1, 1, 2, 2, 5]]]
    );
}

#[test]
fn pendant_and_internal_extensions_move_oppositely() {
    // Integer Collatz bounds on A at 9/4. Entrywise inequalities, one
    // strict, imply strict Perron inequalities on a connected tree.
    let bounds = |edges: &[(usize, usize)], v: &[i32]| {
        let mut residual: Vec<_> = v.iter().map(|x| -9 * x).collect();
        for &(i, j) in edges {
            residual[i] += 4 * v[j];
            residual[j] += 4 * v[i];
        }
        (
            *residual.iter().min().unwrap(),
            *residual.iter().max().unwrap(),
        )
    };
    // Subdivide the edge joining two hubs, each with three leaves.
    let mut edges = vec![(0, 2), (0, 3), (0, 4), (1, 5), (1, 6), (1, 7), (0, 1)];
    assert_eq!(bounds(&edges, &[9, 9, 4, 4, 4, 4, 4, 4]), (0, 3));
    edges.pop();
    edges.extend([(0, 8), (8, 1)]);
    assert_eq!(bounds(&edges, &[9, 9, 4, 4, 4, 4, 4, 4, 8]), (-1, 0));
    // Subdivide a leaf edge of K1,5. Both radii exceed 2 (the first is √5).
    let mut star: Vec<_> = (1..=5).map(|i| (0, i)).collect();
    assert_eq!(bounds(&star, &[9, 4, 4, 4, 4, 4]), (-1, 0));
    star.push((5, 6));
    let (lo, hi) = bounds(&star, &[90, 40, 40, 40, 40, 47, 20]);
    assert!(lo >= 0 && hi > 0);
}

//! Replay the construction in docs/math/trees.md. Class i owns a contiguous
//! interval of vertex labels; the order within it has no significance.

fn lift<const K: usize>(b: [[u32; K]; K], n: [u32; K]) -> Option<Vec<(usize, usize)>> {
    if K == 0 || n.contains(&0) {
        return None;
    }
    let mut degree = b.map(|row| row.into_iter().map(u64::from).sum::<u64>());
    let count: u64 = n.into_iter().map(u64::from).sum();
    let mut ends = 0_u128;
    for i in 0..K {
        ends += u128::from(n[i]) * u128::from(degree[i]);
        for j in 0..i {
            if u64::from(n[i]) * u64::from(b[i][j]) != u64::from(n[j]) * u64::from(b[j][i]) {
                return None;
            }
        }
    }
    if ends != 2 * u128::from(count - 1) {
        return None;
    }

    let mut active = [true; K];
    let mut peeled = Vec::with_capacity(K - 1);
    while peeled.len() < K - 1 {
        let i = (0..K).find(|&i| active[i] && degree[i] == 1 && b[i][i] == 0)?;
        let j = (0..K).find(|&j| active[j] && b[i][j] == 1)?;
        degree[j] -= u64::from(b[j][i]);
        active[i] = false;
        peeled.push((i, j));
    }
    let root = active.iter().position(|&x| x)?;
    let mut offset = 0;
    let start = n.map(|size| {
        let first = offset;
        offset += size as usize;
        first
    });
    let mut edges = Vec::with_capacity(offset - 1);
    match (n[root], degree[root]) {
        (1, 0) => {}
        (2, 1) => edges.push((start[root], start[root] + 1)),
        _ => return None,
    }
    for (i, j) in peeled.into_iter().rev() {
        let mut child = start[i];
        for parent in start[j]..start[j] + n[j] as usize {
            for _ in 0..b[j][i] {
                edges.push((parent, child));
                child += 1;
            }
        }
    }
    Some(edges)
}

fn check<const K: usize>(b: [[u32; K]; K], n: [u32; K]) {
    let classes: Vec<_> = (0..K)
        .flat_map(|i| std::iter::repeat_n(i, n[i] as usize))
        .collect();
    let edges = lift(b, n).unwrap();
    assert_eq!(edges.len(), classes.len() - 1);
    let mut adjacent = vec![vec![]; classes.len()];
    for (v, w) in edges {
        adjacent[v].push(w);
        adjacent[w].push(v);
    }
    let mut seen = vec![false; classes.len()];
    let mut stack = vec![0];
    while let Some(v) = stack.pop() {
        if std::mem::replace(&mut seen[v], true) {
            continue;
        }
        let mut row = [0; K];
        for &w in &adjacent[v] {
            row[classes[w]] += 1;
            stack.push(w);
        }
        assert_eq!(row, b[classes[v]]);
    }
    assert!(seen.into_iter().all(|v| v));
}

#[test]
fn restored_leaves_have_the_prescribed_parents() {
    check([[0]], [1]);
    check([[1]], [2]);
    check([[0, 1, 0], [3, 0, 2], [0, 1, 0]], [3, 1, 2]);
    check([[1, 2, 0], [1, 0, 3], [0, 1, 0]], [2, 4, 12]);
}

#[test]
fn balance_budget_and_connectivity_are_distinct() {
    assert_eq!(lift([[0, 1], [2, 0]], [2, 2]), None); // 6 ends, asymmetric edge totals
    assert_eq!(lift([[0, 2], [2, 0]], [2, 2]), None); // balanced but 8 ends, not 6
    assert_eq!(lift([[0, 0], [0, 2]], [1, 3]), None); // isolated vertex and triangle
}

#[cfg(feature = "experimental")]
#[test]
fn vertex_split_has_no_candidate_on_the_next_salem_rung() {
    use morph::experimental::cartan::Cartan;

    let old = Cartan::star([1, 2, 6]).unwrap();
    let new = Cartan::star([1, 2, 7]).unwrap();
    assert_eq!(new.rank(), old.rank() + 1);
    assert!(old.rows().iter().enumerate().all(|(i, row)| row[i] == 2));
    for (i, a) in new.rows().iter().enumerate() {
        for (j, b) in new.rows()[..i].iter().enumerate() {
            // An edge inside the fiber would push to a loop. Otherwise any
            // different neighbor is a singleton and distinguishes the rows.
            assert!(
                a[j] < 0 || a.iter().zip(b).any(|(&x, &y)| (x < 0) != (y < 0)),
                "indistinguishable vertices {i}, {j}"
            );
        }
    }
}

#[test]
fn vertex_split_can_preserve_every_row_and_stationary_mass() {
    // Units of 1/50 for K, 1/100 for pi. From a star's hub K is
    // proportional to edge weight squared; from any leaf it is deterministic.
    let old = [5_u32, 5].map(|w| w * w);
    let new = [3_u32, 4, 5].map(|w| w * w);
    let total = old.iter().sum::<u32>();
    assert_eq!(new.iter().sum::<u32>(), total);
    let parent = [0, 1, 1, 2];
    let push = |m: [u32; 4]| {
        let mut out = [0; 3];
        for (mass, p) in m.into_iter().zip(parent) {
            out[p] += mass;
        }
        out
    };
    for (i, p) in parent.into_iter().enumerate() {
        let row = if i == 0 {
            [0, new[0], new[1], new[2]]
        } else {
            [total, 0, 0, 0]
        };
        let expected = if p == 0 {
            [0, old[0], old[1]]
        } else {
            [total, 0, 0]
        };
        assert_eq!(push(row), expected);
    }
    assert_eq!(
        push([total, new[0], new[1], new[2]]),
        [total, old[0], old[1]]
    );
}

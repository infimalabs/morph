//! Fixed directed arcs. Each fresh walk must start at an authorized gap.
use std::collections::HashSet;

type Walks = Vec<Vec<usize>>;
type Edge = (usize, usize);

// When hubs are scarce, match across a pivot with two ordinary endpoints.
fn pair(mut ends: Vec<usize>, hubs: &[usize]) -> Vec<Edge> {
    let s = ends.len() / 2;
    let hub = |v: &usize| hubs.contains(v);
    if hubs.len() == s {
        return (0..s).map(|i| (ends[i], ends[i + s])).collect();
    }
    let pivot = (0..s)
        .find(|&i| !hub(&ends[i]) && !hub(&ends[i + s]))
        .unwrap();
    ends.rotate_left(pivot);
    let (left, right) = ends.split_at_mut(s);
    left[1..].sort_unstable_by_key(hub);
    right[1..].sort_unstable_by_key(|v| !hub(v));
    left.iter().copied().zip(right.iter().copied()).collect()
}

// Subdivide the first edge by all unused vertices. No extra endpoints.
fn span(edges: &mut Vec<Edge>, n: usize) {
    let mut used = vec![false; n];
    for &(x, y) in edges.iter() {
        used[x] = true;
        used[y] = true;
    }
    for (v, present) in used.into_iter().enumerate() {
        if !present {
            let end = std::mem::replace(&mut edges[0].1, v);
            edges.push((v, end));
        }
    }
}

// Route two surplus sends per donor by alternating sources and sinks.
fn layer(n: usize, donors: &[usize], tails: &[usize]) -> Vec<Edge> {
    if tails.is_empty() {
        return (0..n).map(|i| (i, (i + 1) % n)).collect();
    }
    let mut edges = Vec::with_capacity(n);
    for (i, &tail) in tails.iter().enumerate() {
        edges.push((donors[i], tail));
        edges.push((donors[(i + 1) % tails.len()], tail));
    }
    span(&mut edges, n);
    edges
}

fn trails(n: usize, edges: Vec<Edge>) -> Walks {
    let mut out = vec![Vec::new(); n + 1];
    let mut incoming = vec![0; n];
    for (x, y) in edges {
        out[x].push(y);
        incoming[y] += 1;
    }
    for (i, degree) in incoming.into_iter().enumerate() {
        let sends = out[i].len();
        out[n].extend(std::iter::repeat_n(i, sends.saturating_sub(degree)));
        if degree > sends {
            out[i].resize(degree, n);
        }
    }
    let mut path = vec![n];
    let mut tour = Vec::new();
    while let Some(&i) = path.last() {
        if let Some(j) = out[i].pop() {
            path.push(j);
        } else {
            tour.push(path.pop().unwrap());
        }
    }
    assert!(out.iter().all(Vec::is_empty));
    tour.reverse();
    tour.split(|&x| x == n)
        .filter(|w| !w.is_empty())
        .map(<[_]>::to_vec)
        .collect()
}

fn plan(n: usize, allowed: &[usize], k: usize, d: usize) -> Walks {
    let t = d / 2;
    if d.is_multiple_of(2) {
        return vec![(0..=t * n).map(|i| (allowed[0] + i) % n).collect()];
    }
    let g = allowed.len();
    let s = (n / 2).min(k).min((k + g) / 2).min(g * (t + 1));
    let hubs = &allowed[..g.min(s)];
    let mut ends = hubs.to_vec();
    ends.extend(
        (0..n)
            .filter(|v| !hubs.contains(v))
            .take(2 * s - hubs.len()),
    );
    ends.sort_unstable();
    let mut forest = pair(ends, hubs);
    let mut donors = Vec::new();
    let mut tails = Vec::new();
    for (x, y) in &mut forest {
        match (hubs.contains(x), hubs.contains(y)) {
            (true, true) => donors.push(*y),
            (false, true) => std::mem::swap(x, y),
            (false, false) => tails.push(*x),
            (true, false) => (),
        }
    }
    if hubs.len() < s {
        assert!(donors.is_empty());
        donors.extend_from_slice(hubs);
    }
    span(&mut forest, n);
    for _ in 0..t {
        let take = donors.len().min(tails.len());
        forest.extend(layer(n, &donors, &tails[..take]));
        tails.drain(..take);
    }
    assert!(tails.is_empty());
    let paths = trails(n, forest);
    assert_eq!(paths.len(), 2 * s - hubs.len());
    paths
}

fn answer(n: usize, rank: usize, a: usize, b: usize) -> bool {
    (rank + n - a) % n < (b + n - a) % n
}

fn check(n: usize, allowed: &[usize], k: usize, d: usize, walks: Walks) -> usize {
    assert!(walks.len() <= k);
    let mut words = vec![Vec::new(); n];
    for walk in walks {
        assert!(walk.len() >= 2 && allowed.contains(&walk[0]));
        for pair in walk.windows(2) {
            assert_ne!(pair[0], pair[1]);
            for (rank, word) in words.iter_mut().enumerate() {
                word.push(answer(n, rank, pair[0], pair[1]));
            }
        }
    }
    for (i, x) in words.iter().enumerate() {
        for y in &words[..i] {
            assert!(x.iter().zip(y).filter(|(a, b)| a != b).take(d).count() == d);
        }
    }
    words[0].len()
}

// At distance one, enumerate partitions into authorized components. A
// proper interval closed under membership would merge its bounding ranks.
fn honest(n: usize, allowed: &[usize], k: usize) -> Walks {
    for s in (1..=(n / 2).min(k).min(allowed.len())).rev() {
        for mut code in 0..s.pow((n - 1) as u32) {
            let mut groups = vec![Vec::new(); s];
            for i in 0..n {
                groups[code % s].push(i);
                code /= s;
            }
            if groups
                .iter()
                .any(|g| g.len() < 2 || !g.iter().any(|v| allowed.contains(v)))
            {
                continue;
            }
            let closed = (0..n).any(|a| {
                ((a + 1)..n).any(|b| {
                    groups.iter().all(|g| {
                        let inside = |v: &usize| (a..b).contains(v);
                        g.iter().all(inside) || !g.iter().any(inside)
                    })
                })
            });
            if !closed {
                for group in &mut groups {
                    let i = group.iter().position(|v| allowed.contains(v)).unwrap();
                    group.swap(0, i);
                }
                return groups;
            }
        }
    }
    unreachable!()
}

// Independent breadth-first enumeration of every next endpoint, either
// continuing or spending a fresh walk (including another from the same gap).
fn optimum(n: usize, allowed: &[usize], k: usize, d: usize) -> usize {
    let pairs: Vec<_> = (0..n).flat_map(|i| (0..i).map(move |j| (i, j))).collect();
    let mut frontier = HashSet::from([(n, 0, vec![d; pairs.len()])]);
    for length in 1.. {
        let mut next = HashSet::new();
        for (head, used, need) in frontier {
            let starts = (head < n)
                .then_some((head, used))
                .into_iter()
                .chain(allowed.iter().filter(|_| used < k).map(|&v| (v, used + 1)));
            for (a, count) in starts {
                for b in (0..n).filter(|&v| v != a) {
                    let mut remaining = need.clone();
                    for (r, &(i, j)) in remaining.iter_mut().zip(&pairs) {
                        if answer(n, i, a, b) != answer(n, j, a, b) {
                            *r = r.saturating_sub(1);
                        }
                    }
                    if remaining.iter().all(|&r| r == 0) {
                        return length;
                    }
                    next.insert((b, count, remaining));
                }
            }
        }
        frontier = next;
    }
    unreachable!()
}

#[test]
fn ring_inspections_authorized_starts() {
    for n in 2..=4 {
        // Rotate any one authorized start to zero.
        for mask in (1..1 << n).step_by(2) {
            let allowed: Vec<_> = (0..n).filter(|v| mask & (1 << v) != 0).collect();
            for k in 1..=3 {
                for d in 1..=3 {
                    let walks = if d == 1 {
                        honest(n, &allowed, k)
                    } else {
                        plan(n, &allowed, k, d)
                    };
                    assert_eq!(check(n, &allowed, k, d, walks), optimum(n, &allowed, k, d));
                }
            }
        }
    }
    for (gaps, cost) in [([0, 1], 2), ([0, 2], 3)] {
        assert_eq!(check(4, &gaps, 2, 1, honest(4, &gaps, 2)), cost);
    }
    for n in [9, 10, 11, 12, 128] {
        for allowed in [vec![0], vec![0, 1], vec![0, n / 2], (0..n).collect()] {
            for k in [1, 2, 3, n] {
                for d in 2..=7 {
                    let length = check(n, &allowed, k, d, plan(n, &allowed, k, d));
                    let g = allowed.len();
                    let saving = (n / 2).min(k).min((k + g) / 2).min(g * d.div_ceil(2));
                    assert_eq!(length, n * d.div_ceil(2) - (d % 2) * saving);
                }
            }
        }
    }
}

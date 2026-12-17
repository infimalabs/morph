use super::polynomial::{above, characteristic, reduce, top_root_is};
use std::collections::BTreeSet;

/// The hub matrix: degrees on the diagonal, 1 where two hubs share a connector.
fn hub_matrix(connectors: &[u32], degrees: &[i128]) -> Vec<Vec<i128>> {
    let k = degrees.len();
    let mut m = vec![vec![0; k]; k];
    for (i, row) in m.iter_mut().enumerate() {
        row[i] = degrees[i];
    }
    for &c in connectors {
        for i in (0..k).filter(|&i| c >> i & 1 == 1) {
            for j in (0..k).filter(|&j| j != i && c >> j & 1 == 1) {
                m[i][j] = 1;
            }
        }
    }
    m
}

/// The tree: hubs first, then one node per connector, then each hub's leaves.
pub(super) fn tree(connectors: &[u32], degrees: &[i128]) -> Vec<Vec<usize>> {
    let k = degrees.len();
    let mut adjacency = vec![Vec::new(); k];
    for &c in connectors {
        let node = adjacency.len();
        adjacency.push(Vec::new());
        for hub in (0..k).filter(|&i| c >> i & 1 == 1) {
            adjacency[hub].push(node);
            adjacency[node].push(hub);
        }
    }
    for (hub, &d) in degrees.iter().enumerate() {
        while (adjacency[hub].len() as i128) < d {
            let leaf = adjacency.len();
            adjacency.push(vec![hub]);
            adjacency[hub].push(leaf);
        }
    }
    adjacency
}

pub(super) fn permutations(k: usize) -> Vec<Vec<usize>> {
    if k == 0 {
        return vec![Vec::new()];
    }
    let mut out = Vec::new();
    for p in permutations(k - 1) {
        for at in 0..k {
            let mut q = p.clone();
            q.insert(at, k - 1);
            out.push(q);
        }
    }
    out
}

/// Every hypertree on k hubs up to relabeling, each connector a bitmask of at
/// least two hubs. Connectors joining hubs of distinct components keep a
/// hyperforest, and weights |C| − 1 summing to k − 1 leave one component.
fn shapes(k: usize) -> Vec<Vec<u32>> {
    fn grow(
        k: usize,
        subsets: &[u32],
        from: usize,
        chosen: &mut Vec<u32>,
        root: &mut Vec<usize>,
        weight: usize,
        out: &mut BTreeSet<Vec<u32>>,
    ) {
        if weight == k - 1 {
            out.insert(chosen.clone());
            return;
        }
        for (i, &c) in subsets.iter().enumerate().skip(from) {
            let size = c.count_ones() as usize;
            if weight + size - 1 > k - 1 {
                continue;
            }
            let hubs: Vec<usize> = (0..k).filter(|&h| c >> h & 1 == 1).collect();
            let mut parts: Vec<usize> = hubs.iter().map(|&h| root[h]).collect();
            parts.sort_unstable();
            parts.dedup();
            if parts.len() < size {
                continue;
            }
            let saved = root.clone();
            for r in root.iter_mut() {
                if parts.contains(r) {
                    *r = parts[0];
                }
            }
            chosen.push(c);
            grow(k, subsets, i + 1, chosen, root, weight + size - 1, out);
            chosen.pop();
            *root = saved;
        }
    }
    let subsets: Vec<u32> = (1_u32..1 << k).filter(|c| c.count_ones() >= 2).collect();
    let mut labeled = BTreeSet::new();
    grow(
        k,
        &subsets,
        0,
        &mut Vec::new(),
        &mut (0..k).collect(),
        0,
        &mut labeled,
    );
    let perms = permutations(k);
    // The least remaining labeling is the minimum of its entire orbit:
    // every earlier step removed a whole orbit. Visit the k! permutations
    // once per shape, not once per labeling of that shape.
    let mut canonical = Vec::new();
    let mut image: Vec<u32> = Vec::with_capacity(k - 1);
    while let Some(shape) = labeled.pop_first() {
        for p in &perms {
            image.clear();
            for &c in &shape {
                let mask = (0..k).filter(|&h| c >> h & 1 == 1).map(|h| 1 << p[h]).sum();
                image.push(mask);
            }
            image.sort_unstable();
            labeled.remove(&image);
        }
        canonical.push(shape);
    }
    canonical
}

fn last_degrees<const D: usize>(
    [a, b]: [[i128; D]; 2],
    low: i128,
    top: i128,
) -> Option<std::ops::RangeInclusive<i128>> {
    // table[0] + d·table[1] ≡ 0 modulo g.
    let mut solution = None;
    for j in 0..D {
        if b[j] == 0 {
            if a[j] != 0 {
                return None;
            }
        } else if a[j] % b[j] != 0 {
            return None;
        } else {
            let d = -a[j] / b[j];
            if solution.is_some_and(|e| e != d) {
                return None;
            }
            solution = Some(d);
        }
    }
    Some(match solution {
        Some(d) if (low..=top).contains(&d) => d..=d,
        Some(_) => return None,
        None => low..=top,
    })
}

fn fix_penultimate<const D: usize>(
    [a, b, c, e]: [&[i128; D]; 4],
    low: i128,
    top: i128,
    mut visit: impl FnMut(i128),
) -> bool {
    // Eliminate the final degree between two remainder coordinates.
    // Every solution is a root of every minor, so one nonzero minor
    // suffices. The leaf still checks the full remainder.
    for i in 0..D {
        for j in i + 1..D {
            let u = b[i] * e[j] - b[j] * e[i];
            let v = a[i] * e[j] - a[j] * e[i] + b[i] * c[j] - b[j] * c[i];
            let w = a[i] * c[j] - a[j] * c[i];
            let mut quotient = |n: i128, den: i128| {
                if n % den == 0 && (low..=top).contains(&(n / den)) {
                    visit(n / den);
                }
            };
            if u != 0 {
                let disc = v * v - 4 * u * w;
                if disc >= 0 {
                    let s = disc.isqrt();
                    if s * s == disc {
                        quotient(-v - s, 2 * u);
                        if s != 0 {
                            quotient(-v + s, 2 * u);
                        }
                    }
                }
            } else if v != 0 {
                quotient(-w, v);
            } else if w == 0 {
                continue;
            }
            return true;
        }
    }
    false
}

fn descend<const D: usize>(
    hub: usize,
    table: &[[i128; D]],
    scratch: &mut [[i128; D]],
    bounds: &[(i128, Option<usize>)],
    top: i128,
    degrees: &mut Vec<i128>,
    found: &mut Vec<Vec<i128>>,
) {
    let k = degrees.len();
    let (minimum, twin) = bounds[hub];
    let low = twin.map_or(minimum, |i| minimum.max(degrees[i]));
    if hub == k - 1 {
        if let Some(range) = last_degrees([table[0], table[1]], low, top) {
            for d in range {
                degrees[hub] = d;
                found.push(degrees.clone());
            }
        }
        return;
    }
    let (next, rest) = scratch.split_at_mut(table.len() / 2);
    let mut visit = |d| {
        degrees[hub] = d;
        for (row, pair) in next.iter_mut().zip(table.chunks_exact(2)) {
            *row = std::array::from_fn(|j| pair[0][j] + d * pair[1][j]);
        }
        descend(hub + 1, next, rest, bounds, top, degrees, found);
    };
    if let [a, b, c, e] = table
        && fix_penultimate([a, b, c, e], low, top, &mut visit)
    {
        return;
    }
    for d in low..=top {
        visit(d);
    }
}

/// One degree vector per permutation class of twin hubs, in nondecreasing
/// order within each class, for every realization of g's top root as the
/// hub matrix's top eigenvalue. The characteristic polynomial
/// det(B − D) = Σ_S (−1)^|S| Π_{i∈S} d_i det(B[V∖S]) with B = yI − N
/// is affine in each degree, as is its remainder modulo monic g. This leaves a linear
/// condition on the last one and a bilinear condition on the last two.
fn realizations<const D: usize>(
    connectors: &[u32],
    k: usize,
    g: &[i128],
    top: i128,
) -> Vec<Vec<i128>> {
    let zero = hub_matrix(connectors, &vec![0; k]);
    let count = (0..k).map(|h| {
        let incident = connectors.iter().filter(|&&c| c >> h & 1 == 1).count();
        (incident as i128).max(1)
    });
    // Connectors are distinct. A transposition preserving their set preserves
    // the shape; sorting degrees within each such class preserves tree size.
    let bounds: Vec<_> = count
        .zip((0..k).map(|j| {
            (0..j).rev().find(|&i| {
                let mask = (1 << i) | (1 << j);
                connectors.iter().all(|&c| {
                    let swapped = if (c & mask).count_ones() == 1 {
                        c ^ mask
                    } else {
                        c
                    };
                    connectors.contains(&swapped)
                })
            })
        }))
        .collect();
    let table: Vec<[i128; D]> = (0..1_u32 << k)
        .map(|fixed| {
            let keep: Vec<usize> = (0..k).filter(|&h| fixed >> h & 1 == 0).collect();
            let minor: Vec<Vec<i128>> = keep
                .iter()
                .map(|&i| keep.iter().map(|&j| zero[i][j]).collect())
                .collect();
            let sign = if fixed.count_ones() % 2 == 0 { 1 } else { -1 };
            reduce(&characteristic(&minor), g).map(|c| sign * c)
        })
        .collect();
    let mut found = Vec::new();
    let mut degrees = vec![0; k];
    // Successive tables take 64 + 32 + ... + 2 rows at seven hubs.
    let mut scratch = [[0; D]; 126];
    descend(
        0,
        &table,
        &mut scratch,
        &bounds,
        top,
        &mut degrees,
        &mut found,
    );
    found
        .into_iter()
        .filter(|d| top_root_is(&characteristic(&hub_matrix(connectors, d)), g))
        .collect()
}

fn nodes(connectors: &[u32], degrees: &[i128]) -> usize {
    let incidences: u32 = connectors.iter().map(|c| c.count_ones()).sum();
    degrees.len() + connectors.len() + degrees.iter().sum::<i128>() as usize - incidences as usize
}

/// The fewest nodes of a tree with a color class of three to seven nodes
/// whose squared spectral radius is the top root of `law`, monic of degree D.
/// The shape lists are the hypertrees on three to seven hubs.
pub(super) fn fewest<const D: usize>(shape_lists: &[Vec<Vec<u32>>], law: &[i128]) -> Option<usize> {
    let top = (0..).take_while(|&y| above(law, y, 0) > 0).last().unwrap();
    let mut fewest: Option<usize> = None;
    for (k, list) in (3..).zip(shape_lists) {
        for shape in list {
            for d in realizations::<D>(shape, k, law, top) {
                let n = nodes(shape, &d);
                fewest = Some(fewest.map_or(n, |f| f.min(n)));
            }
        }
    }
    fewest
}

/// Unlabeled hypertrees on three to seven nodes, as OEIS A035053 counts them.
/// One or two hubs give a hub matrix of order at most two, whose eigenvalues
/// are at most quadratic.
pub(super) fn shape_lists() -> Vec<Vec<Vec<u32>>> {
    let lists: Vec<Vec<Vec<u32>>> = (3..=7).map(shapes).collect();
    assert_eq!(
        lists.iter().map(Vec::len).collect::<Vec<_>>(),
        [2, 4, 9, 22, 59]
    );
    lists
}

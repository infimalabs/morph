const TREE: [(usize, usize); 2] = [(0, 1), (1, 2)];
const SQUARE: [(usize, usize); 4] = [(0, 1), (1, 2), (2, 3), (3, 0)];
const BRIDGED_SQUARE: [(usize, usize); 5] = [(0, 1), (1, 2), (2, 3), (3, 0), (0, 4)];
const MARKS: u64 = 3;

// Each fixture is completed to trivalent by leaves. Only the two edited
// leaves can be nonzero, so their vertex sums specify all the local tests.
fn fillings<const E: usize>(edges: &[(usize, usize); E], boundary: &[u64]) -> Vec<[u64; E]> {
    (0..MARKS.pow(E as u32))
        .filter_map(|mut code| {
            let mut sums = boundary.to_vec();
            let word = edges.map(|(a, b)| {
                let mark = code % MARKS;
                code /= MARKS;
                sums[a] += mark;
                sums[b] += mark;
                mark
            });
            sums.iter().all(|sum| sum % MARKS == 0).then_some(word)
        })
        .collect()
}

// Ignore exactly the edges in `open`. Count passing pairs for each test mask.
fn pair_counts<const E: usize>(left: &[[u64; E]], right: &[[u64; E]]) -> Vec<u64> {
    (0..1 << E)
        .map(|open| {
            left.iter()
                .flat_map(|a| right.iter().map(move |b| (a, b)))
                .filter(|(a, b)| (0..E).all(|i| open & (1 << i) != 0 || a[i] == b[i]))
                .count() as u64
        })
        .collect()
}

fn reachable(edges: &[(usize, usize)], open: usize, start: usize) -> usize {
    let mut seen = 1 << start;
    loop {
        let previous = seen;
        for (i, &(a, b)) in edges.iter().enumerate() {
            let endpoints = (1 << a) | (1 << b);
            if open & (1 << i) != 0 && seen & endpoints != 0 {
                seen |= endpoints;
            }
        }
        if seen == previous {
            return seen;
        }
    }
}

fn cluster_counts(edges: &[(usize, usize)], vertices: usize, open: usize) -> (u64, usize) {
    let mut remaining = (1usize << vertices) - 1;
    let mut components = 0;
    while remaining != 0 {
        remaining &= !reachable(edges, open, remaining.trailing_zeros() as usize);
        components += 1;
    }
    let free = open.count_ones() + components as u32 - vertices as u32;
    (MARKS.pow(free), components)
}

fn shortest_paths(edges: &[(usize, usize)], a: usize, b: usize, visited: usize) -> (u32, u64) {
    if a == b {
        return (0, 1);
    }
    let visited = visited | (1 << a);
    let mut best = (u32::MAX, 0);
    for &(x, y) in edges {
        let next = if x == a {
            y
        } else if y == a {
            x
        } else {
            continue;
        };
        if visited & (1 << next) == 0 {
            let (steps, count) = shortest_paths(edges, next, b, visited);
            if count != 0 {
                keep_min(&mut best, steps + 1, count);
            }
        }
    }
    best
}

fn keep_min(best: &mut (u32, u64), size: u32, count: u64) {
    if size < best.0 {
        *best = (size, count);
    } else if size == best.0 {
        best.1 += count;
    }
}

fn smallest_cuts(edges: &[(usize, usize)], vertices: usize, a: usize, b: usize) -> (u32, u64) {
    let mut best = (u32::MAX, 0);
    for side in 0..1 << vertices {
        if side & (1 << a) != 0 && side & (1 << b) == 0 {
            let size = edges
                .iter()
                .filter(|&&(x, y)| (side >> x ^ side >> y) & 1 != 0);
            keep_min(&mut best, size.count() as u32, 1);
        }
    }
    best
}

// Integer numerators over den^E, before dividing by the number of legal pairs.
fn pass_weight(counts: &[u64], edges: u32, skip: u64, den: u64) -> u64 {
    counts
        .iter()
        .enumerate()
        .map(|(open, count)| {
            let k = open.count_ones();
            count * skip.pow(k) * (den - skip).pow(edges - k)
        })
        .sum()
}

fn compare<const E: usize>(
    edges: &[(usize, usize); E],
    boundary: &[u64],
    [a, b]: [usize; 2],
    half: [u64; 4],
    endpoints: [(u32, u64); 2],
) {
    let vertices = boundary.len();
    let baseline = fillings(edges, &vec![0; vertices]);
    let changed = fillings(edges, boundary);
    let pairs = baseline.len() as u64 * changed.len() as u64;
    let equal = pair_counts(&baseline, &baseline);
    let edit = pair_counts(&baseline, &changed);
    let mut low = (u32::MAX, 0);
    let mut high = (u32::MAX, 0);
    let mut independent = vec![0; 1 << E];
    for (open, reaches) in independent.iter_mut().enumerate() {
        let (flows, components) = cluster_counts(edges, vertices, open);
        *reaches = u64::from(reachable(edges, open, a) & (1 << b) != 0);
        assert_eq!(equal[open], baseline.len() as u64 * flows);
        assert_eq!(edit[open], equal[open] * *reaches);
        if *reaches != 0 {
            keep_min(&mut low, open.count_ones(), flows);
        } else {
            let closed = E as u32 - open.count_ones();
            keep_min(&mut high, closed, flows);
            assert!(components >= 2);
        }
    }
    let d = shortest_paths(edges, a, b, 0);
    let cut = smallest_cuts(edges, vertices, a, b);
    assert_eq!([d, cut], endpoints);
    assert_eq!(low, d);
    assert_eq!(high.0, cut.0);
    assert_eq!(high.1 * MARKS.pow(cut.0 - 1), baseline.len() as u64 * cut.1);

    let all_trials = pairs * 2u64.pow(E as u32);
    let [den, same, edited, rival] = half;
    assert_eq!(pass_weight(&equal, E as u32, 1, 2) * den, same * all_trials);
    assert_eq!(
        pass_weight(&edit, E as u32, 1, 2) * den,
        edited * all_trials
    );
    assert_eq!(
        pass_weight(&independent, E as u32, 1, 2) * den,
        rival * 2u64.pow(E as u32)
    );
    assert_eq!(pass_weight(&edit, E as u32, 0, 1), 0);
    assert_eq!(pass_weight(&edit, E as u32, 1, 1), pairs);
}

#[test]
fn random_cluster_pair_passes_match_flows_routes_and_cuts() {
    compare(&TREE, &[1, 0, 2], [0, 2], [4, 4, 1, 1], [(2, 1), (1, 2)]);
    compare(
        &SQUARE,
        &[1, 0, 2, 0],
        [0, 2],
        [16, 6, 3, 7],
        [(2, 2), (2, 4)],
    );
    compare(
        &BRIDGED_SQUARE,
        &[0, 0, 1, 0, 1],
        [4, 2],
        [32, 12, 3, 7],
        [(3, 2), (1, 1)],
    );
}

#[test]
fn random_cluster_coincident_edits_and_independent_mark_frames_erase_the_signal() {
    // At vertex 0 the two remaining leaves change by 1 and 2: the same sum.
    let fills = fillings(&TREE, &[0; 3]);
    assert_eq!(fills, fillings(&TREE, &[1 + 2, 0, 0]));
    // For any fixed recorded mark and hidden mark, exactly two of the six
    // independently uniform wire renamings agree. This includes unequal marks.
    let renamings = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    for left in 0..3 {
        for right in 0..3 {
            assert_eq!(renamings.iter().filter(|p| p[right] == left).count(), 2);
        }
    }
}

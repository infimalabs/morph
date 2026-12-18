//! Fixed inspections for a destination rather than a precise rank.
use super::physical;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Travel {
    Jump,
    Slide,
    Home,
}

// An arm includes its useful tip, but not zero. Retracing it repeats
// zero and each interior read, saving a hold only at useful separators.
#[derive(Clone, Copy, Default)]
struct Arm {
    length: usize,
    extra: usize,
}

fn route(labels: &[u8], faults: usize, travel: Travel) -> Vec<usize> {
    let n = labels.len();
    let m = n / 2;
    let copies = 2 * faults + 1;
    let mut need = vec![0usize; m];
    for (g, &label) in labels.iter().enumerate() {
        if labels[(g + n - 1) % n] != label {
            need[g % m] = copies;
        }
    }
    if travel == Travel::Jump || need.iter().all(|&v| v == 0) {
        return need
            .iter()
            .enumerate()
            .flat_map(|(g, &k)| std::iter::repeat_n(g, k))
            .collect();
    }
    let stops: Vec<_> = (1..m).filter(|&g| need[g] > 0).collect();
    let arm = |length: usize, count: usize| {
        if count == 0 {
            return Arm::default();
        }
        let saved = if faults == 0 {
            0
        } else {
            count - 1 + usize::from(need[0] > 0)
        };
        Arm {
            length,
            extra: length - saved,
        }
    };
    // Split the sorted stops once between the two arms. The cost for
    // first visits to zero and for the remaining holds is common.
    let (right, left) = (0..=stops.len())
        .map(|i| {
            let r = if i == 0 { 0 } else { stops[i - 1] };
            let l = stops.get(i).map_or(0, |&g| m - g);
            (arm(r, i), arm(l, stops.len() - i))
        })
        .min_by_key(|(r, l)| {
            r.length
                + l.length
                + if travel == Travel::Home {
                    r.extra + l.extra
                } else {
                    r.extra.min(l.extra)
                }
        })
        .unwrap();
    let mut arms = [(right, 1), (left, n - 1)];
    if left.extra < right.extra {
        arms.swap(0, 1);
    }
    let mut walk = vec![0];
    for (i, (a, step)) in arms.into_iter().enumerate() {
        walk.extend((1..=a.length).map(|j| j * step % n));
        if i == 0 || travel == Travel::Home {
            walk.extend((0..a.length).rev().map(|j| j * step % n));
        }
    }
    for &g in &walk {
        need[g % m] = need[g % m].saturating_sub(1);
    }
    let mut reads = Vec::with_capacity(walk.len() + need.iter().sum::<usize>());
    for g in walk {
        reads.extend(std::iter::repeat_n(g, 1 + std::mem::take(&mut need[g % m])));
    }
    reads
}

fn sees(n: usize, gap: usize, bin: usize) -> bool {
    physical((n / 2) as u32, gap as u32, bin as u32)
}

// Breadth-first search over physical routes. Charge each conflicting
// pair separately, with no use of transition counts or route shape.
fn shortest(labels: &[u8], faults: usize, travel: Travel) -> usize {
    use std::collections::HashSet;
    let n = labels.len();
    let pairs: Vec<_> = (0..n)
        .flat_map(|i| (0..i).map(move |j| (i, j)))
        .filter(|&(i, j)| labels[i] != labels[j])
        .collect();
    if pairs.is_empty() {
        return 0;
    }
    let mut layer = vec![(n, vec![2 * faults + 1; pairs.len()])];
    let mut seen = HashSet::new();
    for length in 1.. {
        let mut next = Vec::new();
        for (head, need) in layer {
            for gap in 0..n {
                if travel != Travel::Jump
                    && if head == n {
                        gap != 0
                    } else {
                        !step(n, head, gap)
                    }
                {
                    continue;
                }
                let mut rest = need.clone();
                for (due, &(a, b)) in rest.iter_mut().zip(&pairs) {
                    if sees(n, gap, a) != sees(n, gap, b) {
                        *due = due.saturating_sub(1);
                    }
                }
                if rest.iter().all(|&d| d == 0) && (travel != Travel::Home || gap == 0) {
                    return length;
                }
                if seen.insert((gap, rest.clone())) {
                    next.push((gap, rest));
                }
            }
        }
        layer = next;
    }
    unreachable!()
}

fn step(n: usize, a: usize, b: usize) -> bool {
    let d = a.abs_diff(b);
    d.min(n - d) <= 1
}

fn replay(labels: &[u8], faults: usize, travel: Travel) -> usize {
    let n = labels.len();
    let gaps = route(labels, faults, travel);
    if !gaps.is_empty() && travel != Travel::Jump {
        assert_eq!(gaps[0], 0);
        assert!(gaps.windows(2).all(|p| step(n, p[0], p[1])));
        if travel == Travel::Home {
            assert_eq!(gaps.last(), Some(&0));
        }
    }
    let words: Vec<_> = (0..n)
        .map(|rank| {
            gaps.iter()
                .fold(0u64, |w, &g| (w << 1) | u64::from(sees(n, g, rank)))
        })
        .collect();
    assert!(gaps.len() < u64::BITS as usize);
    for (rank, &word) in words.iter().enumerate() {
        for (other, &candidate) in words.iter().enumerate() {
            if labels[rank] == labels[other] {
                continue;
            }
            assert!((word ^ candidate).count_ones() as usize > 2 * faults);
            if faults == 1 {
                for bit in 0..gaps.len() {
                    let damaged = word ^ (1 << bit);
                    assert!((damaged ^ candidate).count_ones() > 1);
                }
            }
        }
    }
    gaps.len()
}

#[test]
fn ring_inspections_destination_routes_match_ordered_search() {
    for n in [2, 4, 6] {
        // Complementing all destinations does not change any conflict.
        for mask in 0..1 << (n - 1) {
            let labels: Vec<_> = (0..n).map(|i| ((mask >> i) & 1) as u8).collect();
            for faults in 0..=1 {
                for travel in [Travel::Jump, Travel::Slide, Travel::Home] {
                    assert_eq!(
                        replay(&labels, faults, travel),
                        shortest(&labels, faults, travel),
                        "{labels:?} {faults} {travel:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn ring_inspections_destination_pairing_and_distance() {
    for (labels, cost) in [
        (b"AAAAAAAA", [0, 0, 0]),
        (b"AAAABBBB", [3, 3, 3]),
        (b"BBAAAABB", [3, 5, 7]),
        (b"BAAAAAAA", [6, 6, 6]),
        (b"ABCAABCA", [9, 10, 11]),
        (b"ABABABAB", [12, 12, 12]),
        (b"ABCDEFGH", [12, 12, 12]),
    ] {
        let counts = [Travel::Jump, Travel::Slide, Travel::Home].map(|t| replay(labels, 1, t));
        assert_eq!(counts, cost, "{labels:?}");
        println!(
            "{} jump/slide/home {counts:?}",
            std::str::from_utf8(labels).unwrap()
        );
    }
    for labels in [b"ABCDABCD", b"ABCABBCD"] {
        for travel in [Travel::Slide, Travel::Home] {
            replay(labels, 2, travel);
        }
    }
}

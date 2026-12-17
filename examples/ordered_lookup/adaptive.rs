use super::{BUCKETS, Directory, first_byte};
use morph::cubic::{
    CubicStep,
    Orientation::{Forward, Reciprocal},
};
use morph::split::shares;

// At most a fixed directory's fence count, with no storage at cold start.
const FENCES: usize = BUCKETS - 1;
const WINDOW: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fence {
    key: u64,
    end: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    Keep,
    Add(usize),
    Remove(usize),
}

// Indexed partition search with a known comparison count for any answer.
// The policy evaluates that same search in rank space, without rereading keys.
fn partition(mut len: usize, mut less: impl FnMut(usize) -> bool) -> usize {
    if len == 0 {
        return 0;
    }
    let mut lo = 0;
    while len > 1 {
        let half = len / 2;
        if less(lo + half) {
            lo += half;
        }
        len -= half;
    }
    lo + usize::from(less(lo))
}

fn steps(len: usize) -> usize {
    if len == 0 {
        0
    } else {
        (usize::BITS - (len - 1).leading_zeros()) as usize + 1
    }
}

fn bucket(
    n: usize,
    fence_count: usize,
    leaf: usize,
    end: impl Fn(usize) -> usize,
) -> (usize, usize) {
    let lo = if leaf == 0 { 0 } else { end(leaf - 1) };
    let hi = if leaf == fence_count { n } else { end(leaf) };
    (lo, hi)
}

fn cost(n: usize, ends: &[usize], rank: usize) -> usize {
    // keys[end - 1] < q exactly when end <= rank, even for duplicate keys.
    let leaf = partition(ends.len(), |i| ends[i] <= rank);
    let (lo, hi) = bucket(n, ends.len(), leaf, |i| ends[i]);
    steps(ends.len()) + steps(hi - lo)
}

struct Adaptive {
    resident: Box<[Fence]>,
    ranks: [usize; WINDOW],
    seen: usize,
    build: usize,
    comparisons: usize,
    analysis: usize,
    added: usize,
    removed: usize,
    peak: usize,
    peak_fences: usize,
}

impl Adaptive {
    fn new() -> Self {
        Self {
            resident: Box::default(),
            ranks: [0; WINDOW],
            seen: 0,
            build: 0,
            comparisons: 0,
            analysis: 0,
            added: 0,
            removed: 0,
            peak: 0,
            peak_fences: 0,
        }
    }

    fn rank(&mut self, keys: &[u64], query: u64) -> usize {
        if self.resident.is_empty() {
            let mut reads = 0;
            let rank = keys.partition_point(|&k| {
                reads += 1;
                k < query
            });
            self.comparisons += reads;
            return rank;
        }
        let leaf = partition(self.resident.len(), |i| self.resident[i].key < query);
        let (lo, hi) = bucket(keys.len(), self.resident.len(), leaf, |i| {
            self.resident[i].end
        });
        self.comparisons += steps(self.resident.len()) + steps(hi - lo);
        lo + partition(hi - lo, |i| keys[lo + i] < query)
    }

    fn delivered(&mut self, keys: &[u64], rank: usize) -> Option<Change> {
        self.ranks[self.seen] = rank;
        self.seen += 1;
        if self.seen < WINDOW {
            return None;
        }
        self.seen = 0;
        let change = self.review(keys.len());
        match change {
            Change::Keep => return Some(change),
            Change::Add(end) => {
                let p = self.resident.partition_point(|f| f.end < end);
                let fence = Fence {
                    end,
                    key: keys[end - 1],
                };
                self.build += 1;
                self.added += 1;
                self.peak = self
                    .peak
                    .max((self.resident.len() * 2 + 1) * size_of::<Fence>());
                self.resident = self.resident[..p]
                    .iter()
                    .copied()
                    .chain([fence])
                    .chain(self.resident[p..].iter().copied())
                    .collect();
            }
            Change::Remove(p) => {
                self.removed += 1;
                self.peak = self
                    .peak
                    .max((self.resident.len() * 2 - 1) * size_of::<Fence>());
                self.resident = self.resident[..p]
                    .iter()
                    .chain(&self.resident[p + 1..])
                    .copied()
                    .collect();
            }
        }
        self.peak_fences = self.peak_fences.max(self.resident.len());
        Some(change)
    }

    fn review(&mut self, n: usize) -> Change {
        self.ranks.sort_unstable_by(|a, b| {
            self.analysis += 1;
            a.cmp(b)
        });
        let mut ends = [0; FENCES];
        let len = self.resident.len();
        for (end, fence) in ends.iter_mut().zip(&self.resident) {
            *end = fence.end;
        }
        let ranks = &self.ranks;
        let mut score = |ends: &[usize]| {
            // Count one evaluation per historical query, including the keep arm.
            self.analysis += ranks.len();
            ranks.iter().map(|&rank| cost(n, ends, rank)).sum::<usize>()
        };
        let mut best = (score(&ends[..len]), len);
        let mut chosen = Change::Keep;
        let mut trial = [0; FENCES];
        for i in 0..len {
            trial[..i].copy_from_slice(&ends[..i]);
            trial[i..len - 1].copy_from_slice(&ends[i + 1..len]);
            let bid = (score(&trial[..len - 1]), len - 1);
            if bid < best {
                (best, chosen) = (bid, Change::Remove(i));
            }
        }
        if len < FENCES && n > 1 {
            let mut previous = 0;
            let cuts = (0..=4).flat_map(|k| {
                let rank = ranks[k * (WINDOW - 1) / 4];
                [rank, rank + 1]
            });
            for end in cuts.map(|rank| rank.clamp(1, n - 1)) {
                if end == previous {
                    continue;
                }
                previous = end;
                let Err(i) = ends[..len].binary_search(&end) else {
                    continue;
                };
                trial[..i].copy_from_slice(&ends[..i]);
                trial[i] = end;
                trial[i + 1..=len].copy_from_slice(&ends[i..len]);
                let bid = (1 + score(&trial[..=len]), len + 1);
                if bid < best {
                    (best, chosen) = (bid, Change::Add(end));
                }
            }
        }
        chosen
    }
}

pub(super) fn run(keys: &[u64], train: &[u64], held: &[u64], absent: &[u64]) {
    let mut first_build = 0;
    let prefix = first_byte(keys, |k, b| {
        first_build += 1;
        k >> 56 < b
    });
    let mut trained_build = FENCES;
    let trained = Directory::trained_by(keys, train, |k, q| {
        trained_build += 1;
        k < q
    });
    let root_dirs = [
        ("golden", 2., Forward),
        ("inverse-golden", 2., Reciprocal),
        ("plastic", 1., Forward),
        ("inverse-plastic", 1., Reciprocal),
    ]
    .map(|(name, charge, orient)| {
        let scale = CubicStep::new(charge, orient).unwrap().scale();
        (name, Directory::at_share(keys, shares(scale)[0]))
    });
    let edge_switch = switch_edges(keys, held.len());
    println!(
        "{} keys, up to {FENCES} fences; {WINDOW} ranks per review, at most one new fence read. Analysis counts rank evaluations and sort comparisons, not elapsed time.",
        keys.len()
    );
    println!(
        "stream arm | service-comparisons build-key-reads total delta-v-ordinary | resident-bytes peak-policy-bytes | analyses adds drops hold max-analysis-price-v-ordinary"
    );
    for (case, queries) in [
        ("held", held),
        ("absent", absent),
        ("edge-switch", edge_switch.as_slice()),
    ] {
        let (
            adaptive,
            Counts {
                ordinary,
                byte,
                legacy,
                holds,
                roots,
            },
        ) = compare(keys, queries, &prefix, &trained, &root_dirs);
        println!("{case} ordinary | {ordinary} 0 {ordinary} 0 | 0 0 | 0 0 0 0 -");
        for (arm, service, build, resident, peak) in [
            ("first-byte", byte, first_build, size_of_val(&prefix), 0),
            (
                "trained",
                legacy,
                trained_build,
                size_of::<Directory>(),
                (keys.len() + 1) * size_of::<usize>(),
            ),
        ] {
            println!(
                "{case} {arm} | {service} {build} {} {:+} | {resident} {} | 0 0 0 0 -",
                service + build,
                (service + build) as i64 - ordinary as i64,
                resident + peak
            );
        }
        for ((arm, _), service) in root_dirs.iter().zip(roots) {
            let total = service + FENCES;
            let bytes = size_of::<Directory>();
            println!(
                "{case} {arm} | {service} {FENCES} {total} {:+} | {bytes} {bytes} | 0 0 0 0 -",
                total as i64 - ordinary as i64
            );
        }
        print_adaptive(case, &adaptive, ordinary, holds);
    }
}

fn switch_edges(keys: &[u64], count: usize) -> Vec<u64> {
    let edge = keys.len() / 64;
    (0..count)
        .map(|i| {
            keys[if i < count / 2 {
                i % edge
            } else {
                keys.len() - 1 - i % edge
            }]
        })
        .collect()
}

struct Counts {
    ordinary: usize,
    byte: usize,
    legacy: usize,
    holds: usize,
    roots: [usize; 4],
}

fn compare(
    keys: &[u64],
    queries: &[u64],
    prefix: &[usize; 257],
    trained: &Directory,
    root_dirs: &[(&str, Directory); 4],
) -> (Adaptive, Counts) {
    let mut adaptive = Adaptive::new();
    let (mut ordinary, mut byte, mut legacy, mut holds) = (0, 0, 0, 0);
    let mut roots = [0; 4];
    for &q in queries {
        let expected = keys.partition_point(|&k| {
            ordinary += 1;
            k < q
        });
        let b = (q >> 56) as usize;
        let first = prefix[b]
            + keys[prefix[b]..prefix[b + 1]].partition_point(|&k| {
                byte += 1;
                k < q
            });
        let fixed = trained.rank(keys, q, |k, q| {
            legacy += 1;
            k < q
        });
        let chosen = adaptive.rank(keys, q);
        assert_eq!([chosen, first, fixed], [expected; 3]);
        for ((_, dir), count) in root_dirs.iter().zip(&mut roots) {
            assert_eq!(
                dir.rank(keys, q, |k, q| {
                    *count += 1;
                    k < q
                }),
                expected
            );
        }
        holds += usize::from(adaptive.delivered(keys, chosen) == Some(Change::Keep));
    }
    (
        adaptive,
        Counts {
            ordinary,
            byte,
            legacy,
            holds,
            roots,
        },
    )
}

fn print_adaptive(case: &str, adaptive: &Adaptive, ordinary: usize, holds: usize) {
    let journal = size_of_val(&adaptive.ranks);
    let scratch = 2 * FENCES * size_of::<usize>();
    let bytes = size_of_val(adaptive.resident.as_ref());
    let total = adaptive.comparisons + adaptive.build;
    let payback = if total < ordinary {
        format!(
            "{:.6}",
            (ordinary - total) as f64 / adaptive.analysis as f64
        )
    } else {
        "-".into()
    };
    let peak = journal
        + adaptive
            .peak
            .max(scratch + adaptive.peak_fences * size_of::<Fence>());
    println!(
        "{case} adaptive | {} {} {total} {:+} | {} {peak} | {} {} {} {holds} {payback}",
        adaptive.comparisons,
        adaptive.build,
        total as i64 - ordinary as i64,
        journal + bytes,
        adaptive.analysis,
        adaptive.added,
        adaptive.removed
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changing_fences_preserves_all_ranks_even_on_duplicate_boundaries() {
        let keys = (1..=129).map(|k| k / 3 * 2).collect::<Vec<_>>();
        let mut policy = Adaptive::new();
        assert!(policy.resident.is_empty());
        for q in std::iter::repeat_n(2, WINDOW)
            .chain(std::iter::repeat_n(80, WINDOW))
            .chain(0..=90)
        {
            let rank = policy.rank(&keys, q);
            assert_eq!(rank, keys.partition_point(|&k| k < q));
            policy.delivered(&keys, rank);
        }
        assert!(policy.added > 0);
        assert!(policy.resident.len() <= FENCES);
    }

    #[test]
    fn subsequent_observations_can_make_a_fence_not_worth_keeping() {
        let keys = (1..=128).collect::<Vec<_>>();
        let mut policy = Adaptive::new();
        for q in std::iter::repeat_n(1, WINDOW) {
            let r = policy.rank(&keys, q);
            policy.delivered(&keys, r);
        }
        assert_eq!(policy.resident.as_ref(), &[Fence { key: 1, end: 1 }]);
        for q in std::iter::repeat_n(65, WINDOW) {
            let r = policy.rank(&keys, q);
            assert_eq!(r, 64);
            policy.delivered(&keys, r);
        }
        assert!(policy.resident.is_empty());
        assert_eq!(policy.build, 1);
    }

    #[test]
    fn suffix_traffic_cannot_change_prefix_fences() {
        let keys = (1..=1024).collect::<Vec<_>>();
        let (mut a, mut b) = (Adaptive::new(), Adaptive::new());
        for i in 0..3 * WINDOW {
            let q = if i < 2 * WINDOW { 2 } else { 1024 };
            let ar = a.rank(&keys, q);
            let br = b.rank(&keys, 2);
            let x = a.delivered(&keys, ar);
            let y = b.delivered(&keys, br);
            if i < 2 * WINDOW {
                assert_eq!((x, &a.resident), (y, &b.resident));
            }
        }
        assert_ne!(a.resident, b.resident);
    }
}

//! Exact lower bounds of eight-byte text keys. Run with `cargo run --release --example ordered_lookup`.
use morph::cubic::{CubicStep, Orientation};
use morph::split::shares;
use std::collections::HashSet;
use std::hint::black_box;
use std::time::Instant;

#[path = "ordered_lookup/adaptive.rs"]
mod adaptive;
#[path = "ordered_lookup/endpoints.rs"]
mod endpoints;
#[path = "ordered_lookup/extended.rs"]
mod extended;
#[path = "support/snapshot.rs"]
pub mod snapshot;

use snapshot::FIELD_RECORDS;

const BUCKETS: usize = 16;

fn words(text: &[u8]) -> impl Iterator<Item = u64> + '_ {
    text.windows(8)
        .map(|w| u64::from_be_bytes(w.try_into().unwrap()))
}

fn text_streams() -> (Vec<u64>, Vec<u64>, Vec<u64>) {
    let (training, fresh) = FIELD_RECORDS.split_at(16 * 1024);
    let held = &fresh[..8 * 1024];
    let reuse = &training[..held.len()];
    const PASSAGE: usize = 80;
    let passages: HashSet<_> = training.windows(PASSAGE).collect();
    for (name, text) in [("held", held), ("reuse", reuse)] {
        // Count the union of eight-byte query starts covered by matching passages.
        let (mut covered, mut end) = (0, 0);
        for (start, passage) in text.windows(PASSAGE).enumerate() {
            if passages.contains(passage) {
                let next = start + PASSAGE - size_of::<u64>() + 1;
                covered += next - start.max(end);
                end = next;
            }
        }
        println!(
            "{name}: {covered}/{} query windows in verbatim training passages of 80+ bytes",
            words(text).count()
        );
        if name == "held" {
            assert_eq!(covered, 0, "held-out records contain a training passage");
        }
    }
    (
        words(training).collect(),
        words(held).collect(),
        words(reuse).collect(),
    )
}

// One fixed-depth search of sorted fence keys, then the standard search in one bucket.
// The fence key belongs to its left bucket: equality must not skip it.
struct Directory {
    fence: [u64; BUCKETS - 1],
    end: [usize; BUCKETS + 1],
}

impl Directory {
    fn at_share(keys: &[u64], share: f64) -> Self {
        Self::build(keys, |lo, hi| {
            lo + ((hi - lo) as f64 * share).round() as usize
        })
    }

    fn build(keys: &[u64], cut: impl Fn(usize, usize) -> usize) -> Self {
        let mut d = Self {
            fence: [0; BUCKETS - 1],
            end: [0; BUCKETS + 1],
        };
        d.end[BUCKETS] = keys.len();
        for depth in 0..BUCKETS.ilog2() {
            let count = 1 << depth;
            let width = BUCKETS / count;
            for j in 0..count {
                let b = j * width;
                let (lo, hi) = (d.end[b], d.end[b + width]);
                // Leave at least one key per descendant bucket, even under a point mass.
                let m = cut(lo, hi).clamp(lo + width / 2, hi - width / 2);
                d.end[b + width / 2] = m;
                d.fence[count - 1 + j] = keys[m - 1];
            }
        }
        d
    }

    fn trained_by(keys: &[u64], train: &[u64], mut less: impl FnMut(u64, u64) -> bool) -> Self {
        let mut mass = vec![1usize; keys.len() + 1]; // one pseudocount per key
        mass[0] = 0;
        for q in train {
            let rank = keys.partition_point(|&k| less(k, *q)).min(keys.len() - 1);
            mass[rank + 1] += 1;
        }
        for i in 1..mass.len() {
            mass[i] += mass[i - 1];
        }
        Self::build(keys, |lo, hi| {
            let half = mass[lo] + (mass[hi] - mass[lo]).div_ceil(2);
            lo + mass[lo..=hi].partition_point(|&w| w < half)
        })
    }

    fn rank(&self, keys: &[u64], q: u64, mut lt: impl FnMut(u64, u64) -> bool) -> usize {
        let mut node = 0;
        for _ in 0..BUCKETS.ilog2() {
            node = 2 * node + 1 + usize::from(lt(self.fence[node], q));
        }
        let b = node - (BUCKETS - 1);
        self.end[b] + keys[self.end[b]..self.end[b + 1]].partition_point(|&k| lt(k, q))
    }
}

/// Nanoseconds for the fastest, median and slowest of the same seven batches.
fn batch_times<T>(mut run: impl FnMut() -> T) -> (T, [f64; 3]) {
    let mut times = [0.0; 7];
    let mut sample = || {
        let start = Instant::now();
        let result = black_box(run());
        (result, start.elapsed().as_secs_f64() * 1e9)
    };
    let (mut result, time) = sample();
    times[0] = time;
    for time in &mut times[1..] {
        (result, *time) = sample();
    }
    times.sort_unstable_by(f64::total_cmp);
    (
        result,
        [times[0], times[times.len() / 2], times[times.len() - 1]],
    )
}

struct Stream<'a> {
    name: &'static str,
    q: &'a [u64],
    expected: Vec<usize>,
    baseline_ns: Option<f64>,
}

impl<'a> Stream<'a> {
    fn new(name: &'static str, q: &'a [u64], keys: &[u64]) -> Self {
        let expected = q.iter().map(|q| keys.partition_point(|k| k < q)).collect();
        Self {
            name,
            q,
            expected,
            baseline_ns: None,
        }
    }

    fn measure(
        &mut self,
        arm: &str,
        index_bytes: usize,
        build_ns: f64,
        rank: impl Fn(u64) -> usize,
        mut counted_rank: impl FnMut(u64, &mut usize) -> usize,
    ) {
        let mut comparisons = 0;
        for (&q, &want) in self.q.iter().zip(&self.expected) {
            assert_eq!(rank(q), want);
            assert_eq!(counted_rank(q, &mut comparisons), want);
        }
        let (sum, ns) = batch_times(|| black_box(self.q).iter().map(|&q| rank(q)).sum::<usize>());
        assert_eq!(sum, self.expected.iter().sum());
        let [min, ns, max] = ns.map(|time| time / self.q.len() as f64);
        let base = *self.baseline_ns.get_or_insert(ns);
        let amortize = if ns < base {
            format!("{:.0}", (build_ns / (base - ns)).ceil())
        } else {
            "-".into()
        };
        println!(
            "{:8} {arm:14} {index_bytes:6} {:10.2} {min:8.2} {ns:8.2} {max:8.2} {:7.2} {:7.2} {amortize:>10}",
            self.name,
            build_ns / 1000.,
            1000. / ns,
            comparisons as f64 / self.q.len() as f64
        );
    }
}

fn first_byte(keys: &[u64], mut less: impl FnMut(u64, u64) -> bool) -> [usize; 257] {
    let mut end = [0; 257];
    for (byte, limit) in end.iter_mut().enumerate().take(256).skip(1) {
        *limit = keys.partition_point(|&key| less(key, byte as u64));
    }
    end[256] = keys.len();
    end
}

fn main() {
    let mode = std::env::args_os().nth(1);
    let is = |arm: &str| mode.as_ref().is_some_and(|arg| arg == arm);
    let mut dict: Vec<_> = words(FIELD_RECORDS).collect();
    dict.sort_unstable();
    dict.dedup();
    let (train, held, reuse) = text_streams();
    for n in [256, 4096, 60000, 65536] {
        assert!(dict.len() >= n);
        let keys: Vec<_> = (0..n as u64)
            .map(|i| dict[(i * dict.len() as u64 / n as u64) as usize])
            .collect();
        // Deterministic random ranks, rejecting successors that actually exist.
        let mut seed = 42u64;
        let absent: Vec<_> = std::iter::from_fn(|| {
            loop {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let i = ((u128::from(seed) * n as u128) >> 64) as usize;
                if let Some(q) = keys[i].checked_add(1)
                    && keys.get(i + 1) != Some(&q)
                {
                    return Some(q);
                }
            }
        })
        .take(held.len())
        .collect();
        if is("--adaptive-fences") {
            adaptive::run(&keys, &train, &held, &absent);
            continue;
        }
        if is("--endpoints") {
            endpoints::run(&keys, &train, &held, &reuse, &absent);
            continue;
        }
        ordinary(&keys, &train, &held, &reuse, &absent);
    }
}

fn ordinary(keys: &[u64], train: &[u64], held: &[u64], reuse: &[u64], absent: &[u64]) {
    let n = keys.len();
    let mut streams = [
        Stream::new("held", held, keys),
        Stream::new("reuse", reuse, keys),
        Stream::new("absent", absent, keys),
    ];
    println!(
        "\n{n} keys ({} shared bytes); {} training, {} queries per stream",
        size_of_val(keys),
        train.len(),
        held.len()
    );
    println!(
        "stream   arm             indexB   build_us    min/q median/q    max/q    Mq/s   cmp/q  payback_q"
    );
    for s in &mut streams {
        s.measure(
            "standard",
            0,
            0.,
            |q| keys.partition_point(|&k| k < q),
            |q, count| {
                keys.partition_point(|&k| {
                    *count += 1;
                    k < q
                })
            },
        );
    }
    let (prefix, [_, ns, _]) =
        batch_times(|| first_byte(black_box(keys), |key, byte| key >> 56 < byte));
    for s in &mut streams {
        let bucket = |q: u64| {
            let b = (q >> 56) as usize;
            prefix[b]..prefix[b + 1]
        };
        s.measure(
            "first-byte",
            size_of_val(&prefix),
            ns,
            |q| {
                let r = bucket(q);
                r.start + keys[r].partition_point(|&k| k < q)
            },
            |q, count| {
                let r = bucket(q);
                r.start
                    + keys[r].partition_point(|&k| {
                        *count += 1;
                        k < q
                    })
            },
        );
    }
    directories(keys, train, &mut streams);
}

fn directories(keys: &[u64], train: &[u64], streams: &mut [Stream<'_>]) {
    use Orientation::{Forward, Reciprocal};
    for (name, charge, dir) in [
        ("balanced", 0., Forward),
        ("golden", 2., Forward),
        ("inv-golden", 2., Reciprocal),
        ("plastic", 1., Forward),
        ("inv-plastic", 1., Reciprocal),
        ("trained", 0., Forward),
    ] {
        let (d, [_, ns, _]) = batch_times(|| {
            if name == "trained" {
                return Directory::trained_by(black_box(keys), black_box(train), |k, q| k < q);
            }
            let share = shares(CubicStep::new(black_box(charge), dir).unwrap().scale())[0];
            Directory::at_share(black_box(keys), share)
        });
        for s in &mut *streams {
            s.measure(
                name,
                size_of_val(&d),
                ns,
                |q| d.rank(keys, q, |a, b| a < b),
                |q, count| {
                    d.rank(keys, q, |a, b| {
                        *count += 1;
                        a < b
                    })
                },
            );
        }
    }
}

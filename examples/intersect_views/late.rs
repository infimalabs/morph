use core::ops::Range;
use morph::split::{GOLDEN, IntegerWeights, PLASTIC};

#[derive(Clone, Copy)]
struct Source<'a> {
    generation: u64,
    flags: &'a [bool],
}

fn ones(flags: &[bool]) -> usize {
    flags.iter().filter(|&&flag| flag).count()
}

struct Capture<const B: usize> {
    generation: u64,
    bins: [(usize, usize); B], // exclusive end and count
}

impl<const B: usize> Capture<B> {
    fn new(source: Source<'_>, ends: [usize; B]) -> Self {
        let mut start = 0;
        let bins = ends.map(|end| {
            let count = ones(&source.flags[start..end]);
            start = end;
            (end, count)
        });
        assert_eq!(start, source.flags.len());
        Self {
            generation: source.generation,
            bins,
        }
    }

    fn ask(&self, range: Range<usize>) -> Query {
        assert!(range.start <= range.end && range.end <= self.bins.last().map_or(0, |b| b.0));
        let mut query = Query {
            generation: self.generation,
            low: 0,
            high: 0,
            partial: [None, None],
        };
        let mut slots = query.partial.iter_mut();
        let mut start = 0;
        for &(end, k) in &self.bins {
            let bin = start..end;
            start = end;
            let inside = bin.start.max(range.start)..bin.end.min(range.end);
            if inside.is_empty() {
                continue;
            }
            let low = k.saturating_sub(bin.len() - inside.len());
            let high = k.min(inside.len());
            query.low += low;
            query.high += high;
            if low != high {
                // A single interval can cut at most two nonempty bins.
                *slots.next().unwrap() = Some(Boundary {
                    bin,
                    inside,
                    k,
                    low,
                });
            }
        }
        query
    }
}

struct Boundary {
    bin: Range<usize>,
    inside: Range<usize>,
    k: usize,
    low: usize,
}

struct Query {
    generation: u64,
    low: usize,
    high: usize,
    partial: [Option<Boundary>; 2],
}

impl Query {
    // Count and number of individual flags acquired after capture.
    fn count(&self, source: Option<Source<'_>>) -> Option<(usize, usize)> {
        let (mut count, mut reads) = (self.low, 0);
        for b in self.partial.iter().flatten() {
            let flags = source.filter(|s| s.generation == self.generation)?.flags;
            let outside = b.bin.len() - b.inside.len();
            let exact = if b.inside.len() <= outside {
                reads += b.inside.len();
                ones(&flags[b.inside.clone()])
            } else {
                reads += outside;
                b.k - ones(&flags[b.bin.start..b.inside.start])
                    - ones(&flags[b.inside.end..b.bin.end])
            };
            count += exact - b.low;
        }
        Some((count, reads))
    }

    fn at_least(&self, threshold: usize, source: Option<Source<'_>>) -> Option<(bool, usize)> {
        if self.low >= threshold {
            return Some((true, 0));
        }
        if self.high < threshold {
            return Some((false, 0));
        }
        self.count(source).map(|(n, reads)| (n >= threshold, reads))
    }
}

fn panel<const B: usize>(name: &str, source: Source<'_>, weights: [u64; B], prefix: &[usize]) {
    let mut edges = IntegerWeights::of(&weights)
        .unwrap()
        .ends(source.flags.len() as u64);
    let ends: [usize; B] = core::array::from_fn(|_| edges.next().unwrap() as usize);
    let captured = Capture::new(source, ends);
    println!(
        "{name}: ends={ends:?}, setup={} flag reads, retained={} words (ends + counts)",
        source.flags.len(),
        2 * B
    );
    for (range, threshold) in [
        (0..0, 1),
        (0..256, 1),
        (57..60, 1),
        (32..100, 10),
        (112..208, 32),
        (192..256, 22),
        (192..256, 23),
    ] {
        let q = captured.ask(range.clone());
        let from_counts = q.at_least(threshold, None);
        let (yes, reads) = q.at_least(threshold, Some(source)).unwrap();
        let direct = ones(&source.flags[range.clone()]);
        assert_eq!(direct, prefix[range.end] - prefix[range.start]);
        assert_eq!(q.count(Some(source)).unwrap().0, direct);
        assert_eq!(yes, direct >= threshold);
        assert_eq!(from_counts.is_some(), reads == 0);
        println!(
            "  {range:?} >= {threshold}: {}..={}, {} -> {yes}, later flags={reads} (direct reads={})",
            q.low,
            q.high,
            if from_counts.is_some() {
                "settled"
            } else {
                "unresolved"
            },
            range.len()
        );
    }
}

pub(super) fn run(flags: &[bool; 256]) {
    // Tags name an immutable flag sequence, including its ordering and predicate.
    let source = Source {
        generation: 1,
        flags,
    };
    let mut prefix = [0; 257];
    for (i, &flag) in flags.iter().enumerate() {
        prefix[i + 1] = prefix[i] + usize::from(flag);
    }
    println!(
        "direct recount: setup=0, retained=0 words; prefix: setup=256 flag reads, retained=257 words, later=2 prefix loads/query, 0 flag reads"
    );
    panel("golden", source, GOLDEN, &prefix);
    panel("plastic", source, PLASTIC, &prefix);
    let [a, b, c] = PLASTIC;
    panel("plastic grouped last two", source, [a, b + c], &prefix);
    panel("plastic grouped first two", source, [a + b, c], &prefix);
    panel("equal", source, [1, 1, 1], &prefix);
    panel("custom", source, [1, 4, 2], &prefix);
    panel("custom matching golden ends", source, [158, 98], &prefix);
}

#[cfg(test)]
#[path = "late_tests.rs"]
mod tests;

use super::tree::{Tree, space};
use std::cell::Cell;
use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, binary_heap::PeekMut};

// One comparison of complete keys, including any ordinal tie. The synthetic
// timestamp and source are sortable words, not cloned strings or records.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Key(u64, usize);

thread_local! { static COMPARISONS: Cell<usize> = const { Cell::new(0) }; }

impl Ord for Key {
    fn cmp(&self, other: &Self) -> Ordering {
        COMPARISONS.set(COMPARISONS.get() + 1);
        (self.0, self.1).cmp(&(other.0, other.1))
    }
}

impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Copy, Debug)]
enum Job {
    Merge,
    Uneven,
    Sparse,
    Shards,
}

const ROWS: usize = 32;
const CAP: usize = 8;
const FIRST_HELD_OUT: usize = 17;
const SOURCE_LIMIT: usize = 64;

fn uneven_length(i: usize) -> usize {
    // Coprime stride visits all lengths before repeating.
    const STRIDE: usize = 7;
    1 + i * STRIDE % ROWS
}

impl Job {
    fn initial(self, n: usize) -> Vec<Option<Key>> {
        (0..n)
            .map(|i| match self {
                Self::Shards => Some(Key(0, 0)),
                Self::Sparse if i != 0 => None,
                _ => Some(Key(0, (n - i) / 2)),
            })
            .collect()
    }

    fn advance(self, n: usize, step: usize, i: usize, entry: &mut Option<Key>) {
        let key = entry.as_mut().unwrap();
        match self {
            Self::Shards => {
                key.0 = key.0.saturating_add(((n * CAP - step) / 3 + 1) as u64);
                key.1 += 1;
                if key.1 == CAP {
                    *entry = None;
                }
            }
            _ => {
                key.0 += 1;
                let length = if matches!(self, Self::Uneven) {
                    uneven_length(i)
                } else {
                    ROWS
                };
                if key.0 == length as u64 {
                    *entry = None;
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Method {
    Scan,
    Heap,
    Tree,
}

#[derive(Default)]
struct Bill {
    comparisons: usize,
    probes: Cell<usize>,
    copies: usize,
    bytes: usize,
}

impl Bill {
    fn read<'a>(&self, slot: &'a Option<Key>) -> Option<&'a Key> {
        self.probes.set(self.probes.get() + 1);
        slot.as_ref()
    }
}

fn run(job: Job, n: usize, method: Method) -> (Vec<usize>, usize) {
    let mut slots = job.initial(n);
    let steps = match job {
        Job::Shards => n * CAP,
        Job::Sparse => ROWS,
        Job::Merge => n * ROWS,
        Job::Uneven => (0..n).map(uneven_length).sum(),
    };
    let mut trace = Vec::with_capacity(steps);
    let mut bill = Bill::default();
    let mut builds = [0; 2];
    COMPARISONS.set(0);
    for (phase, end) in [steps / 2, steps].into_iter().enumerate() {
        let before = COMPARISONS.get();
        let mut take = |i: usize, slot: &mut Option<Key>| {
            job.advance(n, trace.len(), i, slot);
            trace.push(i);
        };
        let start = phase * (steps / 2);
        let check_empty = end == steps && !matches!(job, Job::Shards);
        match method {
            Method::Scan => {
                for _ in start..end {
                    let (_, i) = slots
                        .iter()
                        .enumerate()
                        .filter_map(|(i, s)| Some((bill.read(s)?, i)))
                        .min()
                        .unwrap();
                    take(i, &mut slots[i]);
                }
                if check_empty {
                    assert!(slots.iter().all(|s| bill.read(s).is_none()));
                }
            }
            Method::Heap => {
                let mut live = Vec::with_capacity(n);
                for (i, s) in slots.iter().enumerate() {
                    if let Some(&key) = bill.read(s) {
                        live.push(Reverse((key, i)));
                    }
                }
                bill.bytes = live.capacity() * size_of::<Reverse<(Key, usize)>>();
                bill.copies += live.len();
                let mut heap = BinaryHeap::from(live);
                builds[phase] = COMPARISONS.get() - before;
                for step in start..end {
                    let mut first = heap.peek_mut().unwrap();
                    let Reverse((_, i)) = *first;
                    take(i, &mut slots[i]);
                    // Like the lazy tree, don't repair a ranking that no
                    // caller will consult before the reset or final shard.
                    if step + 1 == end && !check_empty {
                        break;
                    }
                    if let Some(&key) = bill.read(&slots[i]) {
                        *first = Reverse((key, i));
                        bill.copies += 1;
                    } else {
                        PeekMut::pop(first);
                    }
                }
                if check_empty {
                    assert!(heap.peek().is_none());
                }
            }
            Method::Tree => {
                let mut nodes = vec![0; space(n).unwrap()];
                bill.bytes = size_of_val(nodes.as_slice());
                let mut tree =
                    Tree::new(&mut slots, &mut nodes, |s| bill.read(s), Ord::cmp).unwrap();
                builds[phase] = COMPARISONS.get() - before;
                for _ in start..end {
                    let i = tree.winner().unwrap();
                    take(i, tree.edit(i));
                }
                if check_empty {
                    assert_eq!(tree.winner(), None);
                }
            }
        }
    }
    assert!(slots.iter().all(Option::is_none));
    bill.comparisons = COMPARISONS.get();
    println!(
        "{job:?} {n} {method:?}: {} comparisons (build/recover {builds:?}), {} probes, {} copied keys, {} scratch bytes",
        bill.comparisons,
        bill.probes.get(),
        bill.copies,
        bill.bytes
    );
    (trace, bill.comparisons)
}

#[test]
fn same_decisions_including_first_after_rebuilding() {
    for n in [1, 2, FIRST_HELD_OUT, SOURCE_LIMIT] {
        for job in [Job::Merge, Job::Uneven, Job::Sparse, Job::Shards] {
            let (direct, scan) = run(job, n, Method::Scan);
            let (heap_trace, heap) = run(job, n, Method::Heap);
            let (tree_trace, tree) = run(job, n, Method::Tree);
            assert_eq!(direct, heap_trace);
            assert_eq!(direct, tree_trace);
            if n >= FIRST_HELD_OUT && !matches!(job, Job::Sparse) {
                println!("{job:?} {n} comparison test: {}", tree < scan.min(heap));
            }
        }
    }
}

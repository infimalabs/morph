//! Deliver delayed readings and settle each worker command on the replay clock.
use super::throttle::Reading;
use crate::{DAY, Did, Pool, Size};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};

// Counts requested storage, not allocator metadata or process RSS. The example
// is single threaded; snapshots, timers and output are outside the hot path.
struct Counter;
#[global_allocator]
static ALLOC: Counter = Counter;
static CALLS: AtomicUsize = AtomicUsize::new(0);
pub(super) static BYTES: AtomicUsize = AtomicUsize::new(0);
// SAFETY: forward each unchanged request to the same System allocator;
// bookkeeping uses only nonallocating atomic operations.
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        BYTES.fetch_add(layout.size(), Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        BYTES.fetch_add(layout.size(), Relaxed);
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        BYTES.fetch_add(size, Relaxed);
        unsafe { System.realloc(ptr, layout, size) }
    }
}

#[derive(Default)]
pub(crate) struct Service {
    pub(crate) base: u128,
    moves: u128,
    pub(crate) allocations: usize,
}

impl Service {
    pub(crate) fn bill(&self, price: u64) -> u128 {
        self.base + self.moves * u128::from(price)
    }
}

pub(crate) fn run(
    jobs: &[u64],
    warm: u64,
    delay: usize,
    mut decide: impl FnMut(usize, u64, Option<Reading>) -> u64,
) -> Service {
    let mut plant = Pool::with_warmup(warm as usize);
    let mut line = vec![None; delay + 1];
    let mut score = Service::default();
    let initial = CALLS.load(Relaxed);
    for t in 0.. {
        if t >= jobs.len() && plant.waiting == 0 {
            break;
        }
        let offered = jobs.get(t).copied().unwrap_or(0);
        let frame = Reading {
            waiting: plant.waiting + offered,
            previous: if (1..jobs.len()).contains(&t) {
                Some(jobs[t - 1])
            } else {
                None
            },
        };
        let n = line.len();
        line[t % n] = Some(frame);
        let next = decide(t, plant.held, line[(t + 1) % n]);
        let mut charge = Did::default();
        plant.minute(Size::Fixed(next), warm, t as u64, offered, &mut charge);
        if t >= DAY {
            score.base += charge.paid + charge.waited;
            score.moves += charge.moved();
        }
    }
    score.allocations = CALLS.load(Relaxed) - initial;
    assert_eq!(score.allocations, 0, "allocation after initialization");
    score
}

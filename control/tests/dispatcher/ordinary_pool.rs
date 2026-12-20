//! Compiled only beside the pinned worker scheduler in the scratch consumer.
use super::{WorkerScheduler, worker_scheduler::WorkerPermit};
use morph_control::permits::{Admit, Event, Pool, Receipt};
use std::{mem::size_of, num::NonZeroU64};

const CAPACITY: usize = 2;
// (consumer, ready tick, duration). Both consumers must finish every job.
const JOBS: [(usize, usize, usize); 5] = [(0, 0, 2), (0, 0, 1), (0, 1, 1), (1, 1, 1), (1, 1, 1)];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Rule {
    Slices,
    Direct,
    Fold,
}

struct Running {
    permit: WorkerPermit,
    receipt: Option<Receipt>,
    ends: usize,
}

fn run(rule: Rule) -> ([usize; JOBS.len()], usize, usize) {
    let scheduler = WorkerScheduler::new(CAPACITY);
    let mut fold =
        (rule == Rule::Fold).then(|| Pool::<CAPACITY>::new(NonZeroU64::MIN, CAPACITY).unwrap());
    let mut running: [Option<Running>; JOBS.len()] = std::array::from_fn(|_| None);
    let mut ends = [0; JOBS.len()];
    let mut used = [0_usize; 2];
    let mut widths = 0;
    let mut inspected = 0;
    for tick in 0..=JOBS.len() {
        for (id, live) in running.iter_mut().enumerate() {
            if live.as_ref().is_some_and(|r| r.ends == tick) {
                let Running {
                    permit,
                    receipt,
                    ends: end,
                } = live.take().unwrap();
                drop(permit);
                if let Some(receipt) = receipt {
                    fold.as_mut()
                        .unwrap()
                        .observe(receipt, Event::ConfirmReturn)
                        .unwrap();
                }
                used[JOBS[id].0] -= 1;
                ends[id] = end;
            }
        }
        if ends.iter().all(|end| *end != 0) {
            break;
        }
        for consumer in 0..used.len() {
            let ready = |id: usize| JOBS[id].0 == consumer && JOBS[id].1 <= tick && ends[id] == 0;
            let ready: [bool; JOBS.len()] =
                std::array::from_fn(|id| ready(id) && running[id].is_none());
            let waiting = ready.iter().filter(|ready| **ready).count();
            if waiting == 0 {
                continue;
            }
            widths += 1;
            let total = used.iter().sum::<usize>();
            let width = match rule {
                Rule::Slices => waiting.min(1 - used[consumer]),
                Rule::Direct => waiting.min(CAPACITY - total),
                Rule::Fold => {
                    inspected += CAPACITY;
                    let usage = fold.as_ref().unwrap().usage();
                    assert_eq!(usage.committed(), total);
                    super::CargoBudget::plan(usage.window(), waiting)
                }
            };
            assert!(width <= CAPACITY - total);
            for (id, _) in ready
                .into_iter()
                .enumerate()
                .filter(|(_, ready)| *ready)
                .take(width)
            {
                let receipt = fold.as_mut().map(|pool| {
                    inspected += CAPACITY;
                    let accepted = pool
                        .accept(pool.next_request(id as u64).unwrap(), Admit::Start)
                        .unwrap();
                    assert!(!accepted.replay);
                    accepted.receipt
                });
                let permit = scheduler.acquire().unwrap();
                if let Some(receipt) = receipt {
                    fold.as_mut()
                        .unwrap()
                        .observe(receipt, Event::Running)
                        .unwrap();
                }
                running[id] = Some(Running {
                    permit,
                    receipt,
                    ends: tick + JOBS[id].2,
                });
                used[consumer] += 1;
            }
        }
    }
    assert!(ends.iter().all(|end| *end != 0));
    assert_eq!(used, [0, 0]);
    assert!(fold.is_none_or(|pool| pool.usage().free == CAPACITY));
    (ends, widths, inspected)
}

pub(super) fn compare() {
    let (slices, slice_widths, _) = run(Rule::Slices);
    let (direct, direct_widths, _) = run(Rule::Direct);
    let (fold, fold_widths, inspected) = run(Rule::Fold);
    assert_eq!(slices, [2, 3, 4, 2, 3]);
    assert_eq!(direct, [2, 1, 2, 3, 3]);
    assert_eq!((fold, fold_widths), (direct, direct_widths));
    println!(
        "ordinary pooled roots: slices {slices:?}/{slice_widths} width reads; direct and fold {fold:?}/{fold_widths}; fold {inspected} slot inspections, {} bytes + {} per carried receipt; direct {} bytes in owner counts",
        size_of::<Pool<CAPACITY>>(),
        size_of::<Receipt>(),
        size_of::<[usize; 2]>()
    );
}

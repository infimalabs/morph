//! Deterministic host-side controls, not a second scheduler for the consumer.
use crate::{
    admission::{Offer, choose},
    permits::{Admit, Event, Pool, Receipt},
};
use std::num::NonZeroU64;

#[derive(Clone, Copy, Debug)]
enum Policy {
    Slices,
    Eager,
    Reserved,
    Imported,
}

#[derive(Clone, Copy)]
struct Job {
    lane: usize,
    arrival: usize,
    duration: usize,
    deadline: usize,
}

impl Job {
    const fn new(lane: usize, arrival: usize, duration: usize, deadline: usize) -> Self {
        Self {
            lane,
            arrival,
            duration,
            deadline,
        }
    }
}

#[derive(Debug, Default, Eq, PartialEq)]
struct Bill {
    wait: usize,
    reserved: usize,
    late: usize,
    switches: usize,
    done: Vec<(usize, usize)>,
}

fn trial(
    jobs: &[Job],
    ceiling: usize,
    lane_count: usize,
    reserve_at_zero: bool,
    policy: Policy,
) -> Bill {
    let mut bill = Bill::default();
    let mut pool = Pool::<4>::new(NonZeroU64::MIN, ceiling).unwrap();
    let mut running: Vec<(usize, usize, Receipt)> = Vec::new();
    let mut reservation = None;
    let mut started = vec![false; jobs.len()];
    let mut previous = 0;
    for tick in 0..=jobs
        .iter()
        .map(|job| job.arrival + job.duration)
        .max()
        .unwrap()
        + jobs.iter().map(|job| job.duration).sum::<usize>()
    {
        if let Some(receipt) = reservation.take() {
            pool.observe(receipt, Event::ConfirmReturn).unwrap();
        }
        running.retain(|&(id, end, grant)| {
            if end != tick {
                return true;
            }
            pool.observe(grant, Event::ConfirmReturn).unwrap();
            bill.late += usize::from(end > jobs[id].deadline);
            bill.done.push((id, end));
            false
        });
        if bill.done.len() == jobs.len() {
            break;
        }
        let mut waiting: Vec<_> = jobs
            .iter()
            .enumerate()
            .filter(|&(id, job)| !started[id] && job.arrival <= tick)
            .map(|(id, _)| id)
            .collect();
        // Only arrived jobs enter the ranking. Duration never enters admission.
        waiting.sort_by_key(|&id| (jobs[id].deadline, jobs[id].arrival, id));
        if tick == 0 && reserve_at_zero && matches!(policy, Policy::Reserved | Policy::Imported) {
            reservation = Some(
                pool.accept(pool.next_request(u64::MAX).unwrap(), Admit::Reserve)
                    .unwrap()
                    .receipt,
            );
        }
        let usage = pool.usage();
        let open = usage.free.min(waiting.len());
        let starts = if matches!(policy, Policy::Imported) {
            let offers: Vec<_> = (1..=open)
                .map(|starts| Offer {
                    starts,
                    demand: starts,
                    saving: starts as u64,
                    transition: 0,
                })
                .collect();
            choose(usage.window(), &offers).committed - usage.committed()
        } else {
            open
        };
        let mut admitted = 0;
        for id in waiting.iter().copied() {
            if admitted == starts {
                break;
            }
            if matches!(policy, Policy::Slices) {
                let lane = jobs[id].lane;
                let slice = ceiling / lane_count + usize::from(lane < ceiling % lane_count);
                if running
                    .iter()
                    .filter(|&&(other, _, _)| jobs[other].lane == lane)
                    .count()
                    >= slice
                {
                    continue;
                }
            }
            let grant = pool
                .accept(pool.next_request(id as u64).unwrap(), Admit::Start)
                .unwrap()
                .receipt;
            pool.observe(grant, Event::Running).unwrap();
            running.push((id, tick + jobs[id].duration, grant));
            bill.wait += tick - jobs[id].arrival;
            started[id] = true;
            admitted += 1;
        }
        let active = pool.usage().active;
        bill.switches += usize::from(active != previous);
        previous = active;
        bill.reserved += usage.reserved * usize::from(admitted < waiting.len());
    }
    assert_eq!(bill.done.len(), jobs.len());
    assert_eq!(pool.usage().committed(), 0);
    bill
}

#[test]
fn ordinary_rights_reservations_have_a_price_on_indistinguishable_prefixes() {
    let jobs = [
        Job::new(0, 0, 4, 9),
        Job::new(0, 0, 4, 9),
        Job::new(1, 1, 1, 2),
    ];
    for (n, eager_ends, reserved_ends) in [
        (2, &[(0, 4), (1, 4)][..], &[(0, 4), (1, 5)][..]),
        (
            3,
            &[(0, 4), (1, 4), (2, 5)][..],
            &[(2, 2), (0, 4), (1, 6)][..],
        ),
    ] {
        let jobs = &jobs[..n];
        let eager = trial(jobs, 2, 2, true, Policy::Eager);
        let reserved = trial(jobs, 2, 2, true, Policy::Reserved);
        assert_eq!(eager.done, eager_ends);
        assert_eq!(reserved.done, reserved_ends);
        assert_eq!(eager.late, usize::from(n == 3));
        assert_eq!(reserved.late, 0);
        assert_eq!(reserved.reserved, 1);
        assert_eq!(trial(jobs, 2, 2, true, Policy::Imported), reserved);
        assert_eq!(trial(jobs, 2, 2, false, Policy::Imported), eager);
        let slices = trial(jobs, 2, 2, false, Policy::Slices);
        assert_eq!(slices.done.last(), Some(&(1, 8)));
        assert_eq!(slices.late, 0);
        println!(
            "jobs {n}: slices {slices:?}; eager {eager:?}; reserved and imported {reserved:?}"
        );
    }
}

#[test]
fn ordinary_rights_held_out_bursts_keep_the_same_legal_starts() {
    let jobs = [
        Job::new(0, 0, 5, 14),
        Job::new(0, 0, 4, 14),
        Job::new(0, 0, 3, 14),
        Job::new(2, 0, 3, 14),
        Job::new(3, 1, 1, 2),
        Job::new(2, 2, 2, 5),
        Job::new(0, 4, 2, 10),
        Job::new(3, 4, 1, 5),
        Job::new(3, 5, 2, 10),
    ];
    for jobs in [&jobs[..], &jobs[..7]] {
        for reserve in [false, true] {
            let reference = trial(jobs, 4, 4, reserve, Policy::Reserved);
            assert_eq!(trial(jobs, 4, 4, reserve, Policy::Imported), reference);
            let slices = trial(jobs, 4, 4, reserve, Policy::Slices);
            assert!(slices.wait > reference.wait);
            println!(
                "burst {} reserve={reserve}: slices {slices:?}; pooled/imported {reference:?}",
                jobs.len()
            );
        }
    }
}

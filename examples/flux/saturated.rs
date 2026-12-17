//! Capacity, service and admission on the continuously busy host.
use super::throttle::{Bill as Work, band};
use crate::{DAY, pool, shop::Crew};

// The host supplies both limits, not the arrival file or an inferred optimum.
pub(crate) const CAP: u64 = 10;
pub(crate) const BUFFER: u64 = 300;
pub(crate) const SHED: u64 = 60; // price of refusing one job, in worker-minutes
pub(crate) const HOUR: usize = 60;
pub(crate) const READY: u64 = 8; // inherited ready workers, identical in every arm

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(crate) struct Bill {
    pub(crate) work: Work,
    pub(crate) shed: u64,
    pub(crate) served: u64,
}

impl Bill {
    pub(crate) fn total(self, moving: u64) -> u64 {
        self.work.priced(moving) + SHED * self.shed
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Target {
    Clear(u64),
    Range(u64),
    Upper,
    Close(usize),
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Run {
    pub(crate) bill: Bill,
    pub(crate) start: u64,
    pub(crate) end: u64,
    pub(crate) minimum: u64,
    pub(crate) last: u64,
}

// Use an already-settled hour to set the NEXT hour's allowed range. The fixed
// thresholds are part of this host, not recommendations for operating a pool.
pub(crate) fn bounds(previous_hour: u64) -> (u64, u64) {
    if previous_hour >= 900 {
        (9, CAP)
    } else {
        (6, 8)
    }
}

pub(crate) fn run(jobs: &[u64], warm: u64, score_from: usize, target: Target) -> Run {
    measure(
        jobs,
        jobs,
        warm,
        score_from,
        |t, held, q, range| match target {
            Target::Clear(spare) => pool::sized(band(spare), held, q.into()).unwrap().min(CAP),
            Target::Range(spare) => held.clamp(range.0, (range.0 + spare).min(range.1)),
            Target::Close(at) if (at..at + HOUR).contains(&t) => 0,
            Target::Upper | Target::Close(_) => range.1,
        },
    )
}

// The parent observes external offers, even when an arm stages some of those
// offers for later admission. Holding work back cannot buy a different grant.
pub(crate) fn measure(
    deliveries: &[u64],
    offers: &[u64],
    warm: u64,
    score_from: usize,
    mut command: impl FnMut(usize, u64, u64, (u64, u64)) -> u64,
) -> Run {
    assert_eq!(deliveries.len(), offers.len());
    let mut crew = Crew::default();
    let (mut q, mut held) = (BUFFER, READY);
    crew.hold(held, 0, 0);
    let (mut bill, mut start, mut minimum) = (Bill::default(), q, q);
    let (mut range, mut hour) = (bounds(0), 0); // the host opens on its quiet grant
    for (t, &delivered) in deliveries.iter().enumerate() {
        if t > 0 && t.is_multiple_of(HOUR) {
            range = bounds(hour);
            hour = 0;
        }
        hour += offers[t];
        if t == score_from {
            start = q;
        }
        let admitted = delivered.min(BUFFER - q);
        q += admitted;
        let next = command(t, held, q, range);
        assert!(next <= CAP);
        let ready = crew.hold(next, t as u64, t as u64 + warm);
        let served = q.min(ready);
        q -= served;
        minimum = minimum.min(q);
        if t >= score_from {
            bill.work.rent += next;
            bill.work.grow += next.saturating_sub(held);
            bill.work.shrink += held.saturating_sub(next);
            bill.work.wait += q;
            bill.shed += delivered - admitted;
            bill.served += served;
        }
        held = next;
    }
    assert_eq!(
        start + deliveries[score_from..].iter().sum::<u64>(),
        bill.shed + bill.served + q
    );
    assert!(minimum > 0, "the fixture failed to stay soaked");
    Run {
        bill,
        start,
        end: q,
        minimum,
        last: held,
    }
}

pub(crate) fn release_cost(
    deliveries: &[u64],
    offers: &[u64],
    warm: u64,
) -> (u64, u64, u64, u64, u64) {
    let r = measure(deliveries, offers, warm, 0, |_, held, _, (lo, hi)| {
        held.clamp(lo, hi)
    });
    let b = r.bill;
    (
        b.total(0),
        b.work.grow + b.work.shrink,
        b.served,
        b.shed,
        r.end,
    )
}

pub(crate) fn fixed_cost(jobs: &[u64], warm: u64, request: Option<u64>) -> (u64, u64) {
    let r = measure(jobs, jobs, warm, DAY, |t, held, _, (lo, hi)| {
        if t < DAY {
            held
        } else {
            request.unwrap_or(held)
        }
        .clamp(lo, hi)
    });
    (r.bill.total(0), r.bill.work.grow + r.bill.work.shrink)
}

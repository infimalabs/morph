//! Defer every fourth arrival in a marked busy spell; charge its wait until release.
use super::throttle::band;
use crate::carried::cost;
use crate::{Did, MOVES, Pool, WARM};

const HOUR: usize = 60;
const SPANS: [usize; 4] = [1, 4, 16, 64];

struct Holds {
    direct: Vec<u64>,
    batches: Vec<(usize, u64)>,
    forced: u64,
    arrival_moment: u64,
}

fn mark(jobs: &[u64]) -> Holds {
    let mut h = Holds {
        direct: Vec::with_capacity(jobs.len()),
        batches: Vec::new(),
        forced: 0,
        arrival_moment: 0,
    };
    let (mut older, mut previous) = (0, 0);
    let (mut busy, mut remainder, mut pending) = (false, 0, 0);
    for (hour, chunk) in jobs.chunks(HOUR).enumerate() {
        let at = hour * HOUR;
        // Classification at the boundary uses only the two completed hours.
        if hour >= 2 && previous != older {
            let next = previous > older;
            if busy && !next {
                h.batches.push((at, pending));
                pending = 0;
            }
            busy = next;
        }
        for (i, &count) in chunk.iter().enumerate() {
            let mut held = 0;
            if busy {
                let total = remainder + count;
                held = total / 4;
                remainder = total % 4;
            }
            pending += held;
            h.arrival_moment += held * (at + i) as u64;
            h.direct.push(count - held);
        }
        (older, previous) = (previous, chunk.iter().sum());
    }
    h.forced = pending;
    h
}

impl Holds {
    fn releases(&self, span: usize, horizon: usize) -> (Vec<u64>, u64) {
        let mut jobs = Vec::with_capacity(horizon);
        jobs.extend_from_slice(&self.direct);
        jobs.resize(horizon, 0);
        let mut release_moment = 0;
        for (at, batch) in self
            .batches
            .iter()
            .copied()
            .chain([(self.direct.len(), self.forced)])
        {
            let mut sent = 0;
            for i in 0..span {
                let due = (batch * (i + 1) as u64).div_ceil(span as u64);
                if due > sent {
                    jobs[at + i] += due - sent;
                    release_moment += (at + i) as u64 * (due - sent);
                    sent = due;
                }
            }
        }
        (jobs, release_moment - self.arrival_moment)
    }
}

fn serve(jobs: &[u64], horizon: usize, warm: u64) -> Did {
    let (mut pool, mut did, mut now) = (Pool::default(), Did::default(), 0);
    let size = band(15);
    while now < horizon || pool.waiting > 0 {
        pool.minute(
            size,
            warm,
            now as u64,
            jobs.get(now).copied().unwrap_or(0),
            &mut did,
        );
        now += 1;
    }
    did.stopped += u128::from(pool.held); // same empty exit, including retirement
    did
}

pub(crate) fn print(jobs: &[u64]) {
    let h = mark(jobs);
    println!(
        "Release deferred arrivals: {} marked lulls. Minute and held jobs:",
        h.batches.len()
    );
    for (minute, batch) in &h.batches {
        println!("lull {minute} {batch}");
    }
    println!("Forced final batch (not a lull): {}", h.forced);
    let last = if h.forced > 0 {
        jobs.len()
    } else {
        h.batches.last().map_or(0, |b| b.0)
    };
    let horizon = jobs.len().max(last + SPANS[3]);
    let count: u64 = jobs.iter().sum();
    println!("{count} jobs; common horizon {horizon} minutes before drain and retirement");
    println!("span warm price paid pool-wait outside-wait moves pool-bill total");
    let report = |span, released: &[u64], outside: u64| {
        assert_eq!(released.iter().sum::<u64>(), count);
        for warm in WARM {
            let did = serve(released, horizon, warm);
            for price in MOVES {
                let bill = cost(did, price.into());
                println!(
                    "{span:4} {warm:4} {price:5} {} {} {outside} {} {bill} {}",
                    did.paid,
                    did.waited,
                    did.moved(),
                    bill + u128::from(outside)
                );
            }
        }
    };
    report(0, jobs, 0);
    for span in SPANS {
        let (released, outside) = h.releases(span, horizon);
        report(span, &released, outside);
    }
}

pub(crate) fn soaked(jobs: &[u64]) {
    let h = mark(jobs);
    let last = if h.forced > 0 {
        jobs.len()
    } else {
        h.batches.last().map_or(0, |b| b.0)
    };
    let horizon = jobs.len().max(last + SPANS[3]);
    println!(
        "Lull release: span/warm/move; finite (drained) and open (week cutoff) total; open served/refused/inside/outside. Waiting outside is charged every tick in both hosts."
    );
    for span in [0, 1, 4, 16, 64] {
        let staged;
        let (released, outside) = if span == 0 {
            (jobs, 0)
        } else {
            staged = h.releases(span, horizon);
            (staged.0.as_slice(), staged.1)
        };
        let need = &released[..jobs.len()];
        let (mut outside_now, mut outside_wait) = (0_u64, 0_u64);
        for (&offered, &released) in jobs.iter().zip(need) {
            outside_now = (outside_now + offered).checked_sub(released).unwrap();
            outside_wait += outside_now;
        }
        for warm in WARM {
            let finite = serve(released, horizon, warm);
            let (base, moves, served, refused, end) =
                super::saturated::release_cost(need, jobs, warm);
            for price in MOVES {
                println!(
                    "{span} {warm} {price} | {} {} | {served} {refused} {end} {outside_now}",
                    cost(finite, price.into()) + u128::from(outside),
                    base + moves * price + outside_wait
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_past_rise_holds_work_until_the_next_detected_fall_or_the_trace_end() {
        let mut arrivals = [0; 181];
        arrivals[60] = 8;
        arrivals[120] = 4;
        arrivals[180] = 1;
        let end = mark(&arrivals[..180]);
        assert!(end.batches.is_empty());
        assert_eq!(end.forced, 1);
        let full = mark(&arrivals);
        assert_eq!(full.batches, [(180, 1)]);
        assert_eq!(full.forced, 0);
        let (released, waited) = full.releases(4, 184);
        assert_eq!((released[120], released[180], waited), (3, 2, 60));
        assert_eq!(end.releases(4, 184).1, waited);
    }
}

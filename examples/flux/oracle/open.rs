//! The oracle's per-minute headcount plan on known arrivals, on the open
//! service window of [`measure`].
//!
//! Same model as the open arms. Start: `BUFFER` queued jobs and `READY` ready
//! workers. Each minute: admit arrivals up to the buffer and refuse the rest,
//! hold a headcount, and let workers started `warm` minutes ago or earlier
//! serve the queue. Feasible headcounts: `0..=CAP` on the capped host, or the
//! host's hourly grant `lo..=hi` on the ranged host. Billed from `score_from`
//! to the end: rent, waiting (the queue after service), the move price per
//! worker started or stopped, and `SHED` per refusal. The final queue stays;
//! nothing drains. This differs from `--sessions`, which serves every job
//! without preemption and bills day two plus a drain. It also differs from
//! `readiness.rs`, which closes only when nothing is held and the queue is
//! empty.
//!
//! **Certificate.** Let `top` hold the top of the allowed range every minute.
//! `measure` asserts the run stays soaked, so `top` serves every ready worker
//! every minute. No feasible plan has more ready workers in any minute: a
//! worker ready at `t` was held throughout `t - warm..=t`. So every plan
//! serves at most `top`'s count each minute. The queue before service is
//! `min(BUFFER, previous_queue + arrivals)`, nondecreasing in the previous
//! queue. Inductively, no plan refuses fewer arrivals or queues fewer jobs
//! before service. Its post-service queue exceeds `top`'s by at least the
//! difference in jobs served. Since rent covers every worker that served,
//! rent plus waiting is at least `top`'s served count plus its waiting.
//! Thus we may subtract `top`'s warming rent from its bill, and replace its
//! movement charge with the fewest feasible moves.
use super::Least;
use crate::trials::saturated::{BUFFER, CAP, HOUR, READY, Run, SHED, bounds, measure};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Host {
    /// Any headcount up to `CAP`.
    Capped,
    /// The host's hourly grant.
    Ranged,
}

impl Host {
    fn allowed(self, grant: (u64, u64)) -> (u64, u64) {
        match self {
            Self::Capped => (0, CAP),
            Self::Ranged => grant,
        }
    }
}

/// The plan holding the top of every allowed range, and its certificate.
pub(crate) struct Oracle {
    top: Run,
    /// Billed worker-minutes `top` rents while they warm up.
    warming: u64,
    /// Billed starts and stops of `top`.
    moves: u64,
    /// Fewest billed starts and stops of any feasible plan.
    fewest: u64,
}

impl Oracle {
    pub(crate) fn new(host: Host, jobs: &[u64], warm: u64, score_from: usize) -> Self {
        let top = measure(jobs, jobs, warm, score_from, |_, _, _, grant| {
            host.allowed(grant).1
        });
        let work = top.bill.work;
        Self {
            // Soaked: every ready worker serves, so the rest are warming.
            warming: work.rent - top.bill.served,
            moves: work.grow + work.shrink,
            fewest: fewest(host, jobs, score_from),
            top,
        }
    }

    /// Price the lower bound and the replayed plan at this move price.
    pub(in crate::trials) fn between(&self, moving: u64) -> Least {
        let attained = self.top.bill.total(moving);
        let slack = self.warming + moving * (self.moves - self.fewest);
        Least::certified(attained - slack, attained)
    }
}

/// Fewest billed starts and stops over every headcount path the host allows.
fn fewest(host: Host, jobs: &[u64], score_from: usize) -> u64 {
    const SIZES: usize = CAP as usize + 1;
    let mut least = [None; SIZES];
    least[READY as usize] = Some(0);
    let (mut grant, mut hour) = (bounds(0), 0);
    for (t, &offered) in jobs.iter().enumerate() {
        if t > 0 && t.is_multiple_of(HOUR) {
            grant = bounds(hour);
            hour = 0;
        }
        hour += offered;
        let (lo, hi) = host.allowed(grant);
        let billed = u64::from(t >= score_from);
        let mut next = [None; SIZES];
        for to in lo..=hi {
            next[to as usize] = (0..=CAP)
                .filter_map(|from| Some(least[from as usize]? + billed * from.abs_diff(to)))
                .min();
        }
        least = next;
    }
    least.into_iter().flatten().min().unwrap()
}

/// Exact short-window bill. Keep the cheapest prefix reaching each queue and
/// recent sequence of headcounts. With newest workers stopped first, the ready
/// count is the minimum headcount held across the warm-up, including this tick.
pub(in crate::trials) fn short(
    host: Host,
    jobs: &[u64],
    warm: usize,
    score_from: usize,
    moving: u64,
) -> u64 {
    const LIMIT: usize = 5;
    assert!(jobs.len() <= LIMIT && LIMIT <= HOUR && score_from <= jobs.len());
    // One prior count suffices to price moves even when service is immediate.
    let keep = warm.clamp(1, LIMIT);
    let mut states = HashMap::from([(([READY; LIMIT], BUFFER), 0)]);
    let (lo, hi) = host.allowed(bounds(0)); // no hour boundary in this window
    for (t, &arrivals) in jobs.iter().enumerate() {
        let mut next = HashMap::new();
        for ((prior, queue), cost) in states {
            let admitted = arrivals.min(BUFFER - queue);
            let before = queue + admitted;
            let mature = prior[..warm.min(LIMIT)]
                .iter()
                .copied()
                .min()
                .unwrap_or(CAP);
            for held in lo..=hi {
                let after = before.saturating_sub(held.min(mature));
                let mut recent = prior;
                recent[..keep].rotate_right(1);
                recent[0] = held;
                let bill = if t < score_from {
                    cost
                } else {
                    cost + held
                        + after
                        + moving * held.abs_diff(prior[0])
                        + SHED * (arrivals - admitted)
                };
                let best = next.entry((recent, after)).or_insert(bill);
                *best = bill.min(*best);
            }
        }
        states = next;
    }
    states.into_values().min().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MOVES;

    // Every plan within the allowed range over five minutes, through `measure`.
    #[test]
    fn exhaustive() {
        const TICKS: u32 = 5;
        let mut exact = 0;
        for host in [Host::Capped, Host::Ranged] {
            let (lo, hi) = host.allowed(bounds(0));
            let sizes = hi - lo + 1;
            for jobs in [[0; 5], [40, 0, 25, 3, 60]] {
                for warm in [0, 1, 3] {
                    for score_from in [0, 2] {
                        let mut least = [u64::MAX; MOVES.len()];
                        for code in 0..sizes.pow(TICKS) {
                            let run = measure(&jobs, &jobs, warm, score_from, |t, _, _, _| {
                                lo + code / sizes.pow(t as u32) % sizes
                            });
                            for (best, &moving) in least.iter_mut().zip(&MOVES) {
                                *best = (*best).min(run.bill.total(moving));
                            }
                        }
                        let certificate = Oracle::new(host, &jobs, warm, score_from);
                        for (&best, &moving) in least.iter().zip(&MOVES) {
                            let (lower, attained) = certificate.between(moving).bounds();
                            assert!(lower <= best && best <= attained);
                            assert_eq!(short(host, &jobs, warm as usize, score_from, moving), best);
                            exact += u32::from(lower == attained);
                        }
                    }
                }
            }
        }
        assert!(exact > 0);
    }

    #[test]
    fn warming_is_not_service() {
        let hold = |size| measure(&[0], &[0], 3, 0, |_, _, _, _| size).bill;
        let (eight, ten) = (hold(8), hold(10));
        assert_eq!((eight.served, eight.work.wait), (8, 292));
        assert_eq!((ten.served, ten.work.wait), (8, 292));
        assert_eq!((eight.total(0), ten.total(0)), (300, 302));
        assert_eq!(short(Host::Capped, &[0], 3, 0, 0), 300);
    }
}

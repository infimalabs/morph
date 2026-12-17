//! Apply the existing choice of bands one level higher. A counterfactual
//! owns its workers and backlog; it borrows only the actual arrival and
//! startup observations and its governor's advice as issued at the time.
use super::live_rule::{BandGovernor, Ladder, Launcher, Measure, Menu, Span};
use super::thread_host::{GRANT, Host, Starts};
use super::throttle::{DWELLS, Reading, station};
use crate::{DAY, Pool};

pub(super) const N: usize = 2 + DWELLS.len();
pub(super) const SCORES: usize = 1 + DWELLS.len();

pub(super) fn menu(i: usize) -> Menu {
    match i {
        0 => Menu::Counts,
        _ => Menu::Measured(
            Measure::RootMeanSquare,
            Ladder::Proportions,
            if i == 1 {
                Span::Ever
            } else {
                Span::Last(DWELLS[i - 2])
            },
        ),
    }
}

struct Shadow {
    governor: BandGovernor,
    pool: Pool,
    pending: u64,
}

#[derive(Clone, Default)]
struct Frame {
    spare: [u64; N],
    backlog: [u64; N],
}

pub(super) struct Parent {
    shadows: [Shadow; N],
    starter: Launcher,
    // At decision t we can first settle tick k=t-age-1. Read its saved
    // action before overwriting that slot with the new advice at t.
    frames: Vec<Frame>,
    over: Option<usize>,
    history: Vec<[u64; N]>,
    bills: [u64; N],
    pub(super) settled: usize,
    pick: usize,
    applied: Option<u64>,
}

impl Parent {
    pub(super) fn new(host: Host, score: usize) -> Self {
        let over = score.checked_sub(1).map(|i| DWELLS[i]);
        Self {
            shadows: std::array::from_fn(|i| Shadow {
                governor: BandGovernor::new(host.ticks as u64, menu(i)),
                pool: Pool::with_warmup(host.ticks),
                pending: 0,
            }),
            // All three declared hosts have constant warm-up. We only need
            // their startup capacity up to the maximum grant.
            starter: Launcher {
                rate: (host.at_once as u64).min(GRANT),
                ticks: host.ticks as u64,
            },
            frames: Vec::new(),
            over,
            history: vec![[0; N]; over.unwrap_or(0)],
            bills: [0; N],
            settled: 0,
            pick: 0,
            applied: None,
        }
    }

    fn settle(&mut self, jobs: u64) {
        let t = self.settled;
        let slots = self.frames.len();
        let slot = t % slots;
        let old = (t + 1) % slots;
        // The original decision at t could see only a backlog from t-age.
        // The arriving jobs pay for this tick once, not once per layer.
        let mut cost = [0; N];
        for (i, shadow) in self.shadows.iter_mut().enumerate() {
            self.frames[slot].backlog[i] = shadow.pool.waiting + jobs;
            let held = shadow.pool.held + shadow.pending;
            let next = if t + 1 < slots {
                held
            } else {
                station(
                    self.frames[slot].spare[i],
                    held,
                    self.frames[old].backlog[i],
                )
                .min(GRANT)
            };
            cost[i] = self
                .starter
                .bill(&mut shadow.pool, &mut shadow.pending, next, t as u64, jobs)
                as u64;
        }
        if let Some(span) = self.over {
            let expired = &mut self.history[t % span];
            for ((sum, previous), paid) in self.bills.iter_mut().zip(expired).zip(cost) {
                *sum = *sum - *previous + paid;
                *previous = paid;
            }
        } else {
            for (sum, paid) in self.bills.iter_mut().zip(cost) {
                *sum += paid;
            }
        }
        self.settled += 1;
        if self.settled >= DAY && (self.over.is_some() || self.settled.is_multiple_of(DAY)) {
            self.pick = (0..N).min_by_key(|&i| self.bills[i]).unwrap();
        }
    }

    pub(super) fn tick(
        &mut self,
        t: usize,
        held: u64,
        reading: Option<Reading>,
        starts: Starts,
    ) -> u64 {
        if reading.is_some() && self.frames.is_empty() {
            self.frames.resize(t + 1, Frame::default());
        }
        if let Some(jobs) = reading.and_then(|r| r.previous) {
            self.settle(jobs);
        }
        let mut next = held;
        let slots = self.frames.len();
        for (i, shadow) in self.shadows.iter_mut().enumerate() {
            let spare = shadow.governor.spare(self.applied, held, reading, starts);
            if let Some(r) = reading {
                self.frames[t % slots].spare[i] = spare;
                if i == self.pick {
                    next = station(spare, held, r.waiting).min(GRANT);
                }
            }
        }
        self.applied = Some(next);
        next
    }
}

pub(crate) use super::squared_report::print;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trials::{
        kept::THREE,
        live::queued_ticks,
        live_rule::{Changes, rule},
        thread_host::{CROWDED, INSTANT, SESSION},
    };

    #[test]
    fn imagined_governor_matches_its_own_replay_tick_for_tick() {
        let jobs = crate::tests::stimulus(DAY + 600);
        for (host, age, i) in [(INSTANT, 0, 0), (SESSION, 4, 2), (CROWDED, 16, N - 1)] {
            let mut reference = rule(
                host.ticks as u64,
                Changes {
                    menu: menu(i),
                    ..THREE
                },
            );
            let mut parent = Parent::new(host, 0);
            let mut priced = Vec::new();
            let mut sizes = Vec::new();
            let mut service = Vec::new();
            queued_ticks(
                &jobs,
                age,
                host,
                |t, held, reading, starts| {
                    let next = reference(t, held, reading, starts).min(GRANT);
                    parent.tick(t, held, reading, starts);
                    // Supply precisely the observations the candidate would generate alone.
                    parent.applied = Some(next);
                    if reading.is_some_and(|r| r.previous.is_some()) {
                        let s = &parent.shadows[i];
                        let head = s.pool.held + s.pending;
                        priced.push((head, head + s.pool.waiting));
                    }
                    next
                },
                |size| sizes.push(size),
                |_, bill| service.push(bill.iter().sum::<u64>()),
            );
            assert!(
                priced.len() > DAY,
                "exercise the learned choices after day one"
            );
            for (t, (head, paid)) in priced.into_iter().enumerate() {
                assert_eq!(head, sizes[t], "age {age}, tick {t}");
                if t >= DAY {
                    assert_eq!(paid, service[t - DAY], "age {age}, tick {t}");
                }
            }
        }
    }
}

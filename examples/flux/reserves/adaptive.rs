//! Change three decisions independently: reserve probes, evidence span and review time.
use super::{DAY, FIRST, MOVES, Pool, STATIONS, WARM, helios};
use crate::trials::{
    live_rule::{Ladder, Measure},
    thread_host::GRANT,
};
use crate::{Did, Follow, HORIZON, Size, carried::cost};
use std::collections::VecDeque;
use std::ops::Range;

// A host grant, not a learned boundary or stride. A review may replay at
// most this many pool-minutes, including reconstructing its suffix opening.
const WORK: usize = 8 * DAY;
const FEE_DENOMINATOR: u128 = 256;
const FIXED_SPAN: usize = 240;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Menu {
    Generate,
    Five,
    Rms,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Clock {
    Evidence,
    Daily,
    Once,
}

#[derive(Clone, Copy)]
struct Rule {
    menu: Menu,
    fixed_span: Option<usize>,
    clock: Clock,
    priced_review: bool,
}

const ADAPTIVE: Rule = Rule {
    menu: Menu::Generate,
    fixed_span: None,
    clock: Clock::Evidence,
    priced_review: true,
};
const ARMS: [(&str, Rule); 7] = [
    ("adaptive", ADAPTIVE),
    (
        "five-menu",
        Rule {
            menu: Menu::Five,
            ..ADAPTIVE
        },
    ),
    (
        "fixed-240",
        Rule {
            fixed_span: Some(FIXED_SPAN),
            ..ADAPTIVE
        },
    ),
    (
        "daily-clock",
        Rule {
            clock: Clock::Daily,
            ..ADAPTIVE
        },
    ),
    (
        "first-pick",
        Rule {
            clock: Clock::Once,
            ..ADAPTIVE
        },
    ),
    (
        "five-daily",
        Rule {
            menu: Menu::Five,
            fixed_span: Some(DAY),
            clock: Clock::Daily,
            priced_review: false,
        },
    ),
    (
        "RMS-240",
        Rule {
            menu: Menu::Rms,
            fixed_span: Some(FIXED_SPAN),
            clock: Clock::Daily,
            priced_review: false,
        },
    ),
];

#[derive(Clone, Copy)]
struct Host {
    warm: u64,
    moves: u64,
    cap: u64,
}

impl Host {
    fn band(self, slack: u64) -> Size {
        Size::Follow(Follow {
            slack,
            cap: Some(self.cap),
            ..Follow::at(HORIZON)
        })
    }

    fn advance(self, pool: &mut Pool, at: usize, jobs: u64, spare: u64, did: &mut Did) {
        pool.minute(self.band(spare), self.warm, at as u64, jobs, did);
    }

    fn response(self) -> usize {
        self.warm as usize + 1
    }
}

#[derive(Clone, Copy)]
struct Receipt {
    at: usize,
    jobs: u64,
    spare: u64,
    headroom: u64,
    pressure: u128,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Review {
    at: usize,
    from: usize,
    edge: Option<usize>,
    upper: u64,
    stride: u64,
    probes: usize,
    work: usize,
    start: u64,
    end: u64,
    gain: u128,
    next: Option<usize>,
}

#[derive(Default)]
struct Work {
    reviews: usize,
    changes: usize,
    missing: usize,
    reads: usize,
    checkpoints: usize,
    candidates: usize,
    replayed: usize,
    maintenance: usize,
    peak_history: usize,
}

struct Picker {
    rule: Rule,
    host: Host,
    history: VecDeque<Receipt>,
    opening: Pool,
    suffix: Pool,
    trial: Pool,
    spare: u64,
    edge: Option<usize>,
    cadence: Option<usize>,
    needs_checkpoint: bool,
    last_review: Option<usize>,
    due: Option<usize>,
    counts: Work,
}

impl Picker {
    fn new(rule: Rule, host: Host) -> Self {
        let pool = || Pool::with_warmup(host.warm as usize);
        Self {
            rule,
            host,
            history: VecDeque::with_capacity(DAY),
            opening: pool(),
            suffix: pool(),
            trial: pool(),
            spare: FIRST.min(host.cap),
            edge: None,
            cadence: None,
            needs_checkpoint: false,
            last_review: None,
            due: Some(DAY),
            counts: Work::default(),
        }
    }

    fn reading(&mut self, receipt: Receipt) {
        self.counts.reads += 1;
        if self.due.is_none() || self.needs_checkpoint {
            return;
        }
        if let Some(previous) = self.history.back()
            && previous.pressure.abs_diff(receipt.pressure) > u128::from(self.host.moves)
        {
            self.cadence = self.edge.map(|old| receipt.at - old);
            self.edge = Some(receipt.at);
        }
        if self.history.len() == DAY {
            let oldest = self.history.pop_front().unwrap();
            self.host.advance(
                &mut self.opening,
                oldest.at,
                oldest.jobs,
                oldest.spare,
                &mut Did::default(),
            );
            self.counts.maintenance += 1;
        }
        self.history.push_back(receipt);
        self.counts.peak_history = self.counts.peak_history.max(self.history.len());
    }

    fn gap(&mut self) {
        self.counts.missing += 1;
        self.history.clear();
        self.needs_checkpoint = true;
        self.edge = None;
        self.cadence = None;
    }

    fn span(&self, now: usize) -> usize {
        if let Some(span) = self.rule.fixed_span {
            return self.history.len().min(span);
        }
        let age = self.edge.map_or(self.history.len(), |edge| now - edge);
        // A load change needs two receipts; the plant needs time to react.
        self.history.len().min(age.max(self.host.response()).max(2))
    }

    fn bill(&mut self, skip: usize, spare: u64) -> u128 {
        self.trial.clone_from(&self.suffix);
        let mut did = Did::default();
        for receipt in self.history.iter().skip(skip) {
            self.host
                .advance(&mut self.trial, receipt.at, receipt.jobs, spare, &mut did);
        }
        cost(did, u128::from(self.host.moves))
    }

    fn restore_prefix(&mut self, skip: usize) {
        self.suffix.clone_from(&self.opening);
        for receipt in self.history.iter().take(skip) {
            self.host.advance(
                &mut self.suffix,
                receipt.at,
                receipt.jobs,
                receipt.spare,
                &mut Did::default(),
            );
        }
    }

    fn next_review(&mut self, now: usize, span: usize) -> Option<usize> {
        match self.rule.clock {
            Clock::Once => {
                self.history.clear();
                None
            }
            Clock::Daily => Some(now + DAY),
            Clock::Evidence => {
                let next_edge = self.edge.zip(self.cadence).and_then(|(edge, cadence)| {
                    (edge + cadence).checked_sub(now).filter(|&left| left > 0)
                });
                // After a predicted edge fails to materialize, use the
                // growing stable suffix, not a stale rapid cadence.
                Some(
                    now + next_edge
                        .map_or(span, |left| span.min(left))
                        .max(self.host.response()),
                )
            }
        }
    }

    fn review(&mut self, now: usize) -> Option<Review> {
        let due = self.due?;
        if now < due
            && !(self.rule.clock == Clock::Evidence
                && self.edge.is_some_and(|edge| edge + 1 == now)
                && self
                    .last_review
                    .is_some_and(|last| now - last >= self.host.response()))
        {
            return None;
        }
        let span = self.span(now);
        if span < self.host.response() {
            return None;
        }
        let skip = self.history.len() - span;
        self.restore_prefix(skip);
        let start = self.spare;
        let incumbent = self.bill(skip, start);
        let mut end = start;
        let mut cheapest = incumbent;
        let mut probes = 1;
        let mut upper = 0;
        let historical_ties = !self.rule.priced_review;
        let candidate = |me: &mut Self, reserve: u64| {
            upper = upper.max(reserve);
            if reserve != start {
                let bill = me.bill(skip, reserve);
                probes += 1;
                if bill < cheapest
                    || (bill == cheapest && (historical_ties || end != start) && reserve < end)
                {
                    (cheapest, end) = (bill, reserve);
                }
            }
        };
        let stride = self.probe_menu(skip, span, candidate);
        let work = skip + span * probes;
        assert!(work <= WORK);
        let gain = incumbent - cheapest;
        if self.rule.priced_review && gain <= work as u128 / FEE_DENOMINATOR {
            end = start;
        }
        self.spare = end;
        self.counts.reviews += 1;
        self.counts.changes += usize::from(start != end);
        self.counts.replayed += work;
        self.counts.candidates += probes;
        self.last_review = Some(now);
        self.due = self.next_review(now, span);
        Some(Review {
            at: now,
            from: now - span,
            edge: self.edge,
            upper,
            stride,
            probes,
            work,
            start,
            end,
            gain,
            next: self.due,
        })
    }

    fn probe_menu(
        &mut self,
        skip: usize,
        span: usize,
        mut candidate: impl FnMut(&mut Self, u64),
    ) -> u64 {
        let mut stride = 0;
        match self.rule.menu {
            Menu::Five | Menu::Rms => {
                let menu = if self.rule.menu == Menu::Five {
                    STATIONS
                } else {
                    let sum = self
                        .history
                        .iter()
                        .skip(skip)
                        .map(|r| u128::from(r.jobs).pow(2))
                        .sum();
                    Ladder::Proportions.multiples().map(|ratio| {
                        Measure::checked_rms_workers(sum, span as u128, ratio)
                            .unwrap_or(self.host.cap)
                    })
                };
                let mut previous = None;
                for reserve in menu.map(|n| n.min(self.host.cap)) {
                    if previous != Some(reserve) {
                        candidate(self, reserve);
                        previous = Some(reserve);
                    }
                }
            }
            Menu::Generate => {
                // Cover both adjacent changes in clearance load and idle
                // headroom the plant actually retained. A constant stream
                // can have excess headroom even when arrivals never change.
                let mut previous = None::<u64>;
                let range = self.history.iter().skip(skip).fold(0, |range, r| {
                    let load = r.jobs.div_ceil(HORIZON).min(self.host.cap);
                    let change = previous.replace(load).map_or(0, |old| load.abs_diff(old));
                    range.max(change).max(r.headroom)
                });
                // After the incumbent, leave room for both endpoints, then
                // divide the range into as many intervals as the grant buys.
                let intervals = (WORK - skip) / span - 2;
                stride = range.div_ceil(intervals as u64).max(1);
                let mut reserve = 0;
                while reserve < range {
                    candidate(self, reserve);
                    reserve = reserve.saturating_add(stride);
                }
                candidate(self, range);
            }
        }
        stride
    }
}

struct Outcome {
    did: Did,
    work: Work,
    missed: u128,
    drain: usize,
}

fn replay(
    jobs: &[u64],
    gap: Range<usize>,
    host: Host,
    rule: Rule,
    checkpoint_fee: Option<u64>,
    mut audit: impl FnMut(Review),
) -> Outcome {
    let mut plant = Pool::with_warmup(host.warm as usize);
    let mut picker = Picker::new(rule, host);
    let mut did = Did::default();
    let mut missed = 0;
    let mut drain = 0;
    for (at, jobs) in jobs
        .iter()
        .copied()
        .map(Some)
        .chain(std::iter::repeat(None))
        .enumerate()
    {
        if jobs.is_none() && plant.waiting == 0 {
            break;
        }
        if jobs.is_some() {
            if let Some(review) = picker.review(at) {
                audit(review);
            }
        } else {
            drain += 1;
        }
        let arrivals = jobs.unwrap_or(0);
        let observe = jobs.is_some() && !gap.contains(&at);
        if observe && picker.needs_checkpoint && picker.due.is_some() && checkpoint_fee.is_some() {
            // A distinct pre-minute receipt, not part of the ordinary arrival
            // and cost sample. The initial empty plant needs no checkpoint.
            picker.opening.clone_from(&plant);
            picker.needs_checkpoint = false;
            picker.counts.checkpoints += 1;
        }
        let mut tick = Did::default();
        let demand =
            (u128::from(plant.waiting) + u128::from(arrivals)).div_ceil(u128::from(HORIZON));
        host.advance(&mut plant, at, arrivals, picker.spare, &mut tick);
        if at >= DAY {
            did = did.then(tick);
            missed += demand.saturating_sub(u128::from(plant.ready()));
        }
        if observe {
            picker.reading(Receipt {
                at,
                jobs: arrivals,
                spare: picker.spare,
                headroom: tick.paid.saturating_sub(demand) as u64,
                pressure: tick.paid + tick.waited,
            });
        } else if jobs.is_some() {
            picker.gap();
        }
    }
    Outcome {
        did,
        work: picker.counts,
        missed,
        drain,
    }
}

fn study(
    name: &str,
    jobs: &[u64],
    gap: Range<usize>,
    checkpoint_fee: Option<u64>,
    cases: impl IntoIterator<Item = (u64, u64)>,
) {
    println!(
        "\n{name}: {} minutes, hidden receipt interval {gap:?}, checkpoint fee {checkpoint_fee:?} worker-minutes (None: no checkpoint right)",
        jobs.len()
    );
    println!(
        "warm moves arm | rent waiting starts stops bill | readiness-shortfall drain | reads reviews changes candidates replay maintenance peak-history | checkpoint-reads fee | bill-with-decision-cost (worker-minute numerator over {FEE_DENOMINATOR})"
    );
    for (warm, moves) in cases {
        let host = Host {
            warm,
            moves,
            cap: GRANT,
        };
        for (name, rule) in ARMS {
            let mut limits = None::<(Review, Review)>;
            let result = replay(jobs, gap.clone(), host, rule, checkpoint_fee, |review| {
                limits = Some((limits.map_or(review, |pair| pair.0), review));
            });
            let Did {
                paid,
                waited,
                started,
                stopped,
                ..
            } = result.did;
            let Work {
                reviews,
                changes,
                missing,
                reads,
                candidates,
                checkpoints,
                replayed,
                maintenance,
                peak_history,
            } = result.work;
            let priced = cost(result.did, u128::from(moves));
            let fee = checkpoints as u128 * u128::from(checkpoint_fee.unwrap_or(0));
            let with_decisions =
                (priced + fee) * FEE_DENOMINATOR + replayed as u128 + maintenance as u128;
            println!(
                "{warm} {moves} {name} | {paid} {waited} {started} {stopped} {priced} | {} {} | {reads} {reviews} {changes} {candidates} {replayed} {maintenance} {peak_history} | {checkpoints} {fee} | {with_decisions}",
                result.missed, result.drain
            );
            if let Some((first, last)) = limits {
                println!("  missing {missing}; first {first:?}; last {last:?}");
            }
        }
    }
}

fn planted(at: usize) -> u64 {
    if (DAY + 17..DAY + DAY / 2).contains(&at) {
        if at.is_multiple_of(11) { 240 } else { 12 }
    } else {
        12
    }
}

pub(crate) fn print() -> Result<(), String> {
    let google = crate::google_minutes()?;
    let earth = helios()?;
    println!(
        "Host grant: {GRANT} workers, {DAY} retained minutes, {WORK} shadow steps/review. Price: one worker-minute per {FEE_DENOMINATOR} scanned steps; keep 15 the first day."
    );
    let grid = || {
        WARM.into_iter()
            .flat_map(|warm| MOVES.map(|moves| (warm, moves)))
    };
    study("Google", &google, 0..0, None, grid());
    study("Helios", &earth, 0..0, None, grid());
    let mut shape = vec![12; 2 * DAY];
    study("flat", &shape, 0..0, None, [(3, 4)]);
    for (at, jobs) in shape.iter_mut().enumerate() {
        *jobs = planted(at);
    }
    study("shift and return", &shape, 0..0, None, [(3, 4)]);
    for fee in [None, Some(1)] {
        study(
            "same shift with dropped receipts",
            &shape,
            DAY + 17..DAY + 49,
            fee,
            [(3, 4)],
        );
    }
    Ok(())
}

pub(crate) fn trace() -> Result<(), String> {
    let host = Host {
        warm: 3,
        moves: 4,
        cap: GRANT,
    };
    for (name, jobs) in [("Google", crate::google_minutes()?), ("Helios", helios()?)] {
        println!("{name}: warm-up 3, move price 4; every adaptive review, before its next receipt");
        replay(&jobs, 0..0, host, ADAPTIVE, None, |review| {
            println!("{review:?}")
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOST: Host = Host {
        warm: 3,
        moves: 4,
        cap: 256,
    };

    fn fixture() -> Vec<u64> {
        (0..2 * DAY).map(planted).collect()
    }

    #[test]
    fn a_changed_future_cannot_change_any_review_already_issued() {
        let branch = DAY + DAY / 4;
        let mut jobs = fixture();
        let prefix = |jobs: &[u64]| {
            let mut reviews = Vec::new();
            replay(jobs, 0..0, HOST, ADAPTIVE, None, |review| {
                if review.at <= branch {
                    reviews.push(review);
                }
            });
            reviews
        };
        let original = prefix(&jobs);
        assert_eq!(original[0].at, DAY);
        jobs[branch..].fill(100);
        assert_eq!(original, prefix(&jobs));
    }

    #[test]
    fn a_gap_does_not_replay_missing_work_as_known_zeros() {
        let gap = DAY + 17..DAY + 49;
        let result = replay(&fixture(), gap.clone(), HOST, ADAPTIVE, Some(1), |review| {
            assert!(review.at <= gap.start || review.from >= gap.end);
        });
        assert_eq!(result.work.missing, gap.len());
        assert_eq!(result.work.checkpoints, 1);
        assert_eq!(result.work.reads, 2 * DAY - gap.len());
        assert!(result.did.waited > 0);
    }

    #[test]
    fn hidden_paths_do_not_become_free_checkpoint_reads() {
        let gap = DAY + 17..DAY + 49;
        let host = Host {
            warm: 0,
            cap: 4,
            ..HOST
        };
        let mut jobs = vec![4; 2 * DAY + 1]; // include the next flat-stream review
        jobs[gap.clone()].fill(0);
        let run = |jobs: &[u64], fee| {
            let mut decisions = Vec::new();
            let result = replay(jobs, gap.clone(), host, ADAPTIVE, fee, |r| {
                decisions.push(r)
            });
            (result, decisions)
        };
        let (quiet, a) = run(&jobs, None);
        // The burst drains under the cap before the next visible receipt:
        // same physical opening and ordinary reports, different hidden bill.
        jobs[gap.start] = 40;
        let (burst, b) = run(&jobs, None);
        assert!(burst.did.waited > quiet.did.waited);
        assert_eq!(a, b);
        assert!(a.iter().all(|r| r.at <= gap.start));
        assert_eq!(burst.work.checkpoints, 0);
        let (resumed, paid) = run(&jobs, Some(1));
        assert_eq!(burst.work.reads, resumed.work.reads);
        assert_eq!(resumed.work.checkpoints, 1);
        assert!(paid.iter().any(|r| r.from >= gap.end));
    }

    #[test]
    fn reserve_probes_expand_on_steps_and_contract_when_they_fall_out() {
        let mut traces = Vec::new();
        let result = replay(&fixture(), 0..0, HOST, ADAPTIVE, None, |review| {
            traces.push(review)
        });
        let initial = traces[0].upper;
        let widest = traces.iter().map(|review| review.upper).max().unwrap();
        assert!(widest > initial);
        assert!(traces.last().unwrap().upper < widest);
        assert!(traces.windows(2).any(|pair| pair[0].at + DAY != pair[1].at));
        assert!(traces.iter().all(|review| review.work <= WORK));
        assert_eq!(result.work.peak_history, DAY);
    }

    #[test]
    fn a_flat_stream_does_not_inherit_the_startup_review_cadence() {
        let outcome = replay(&vec![12; 3 * DAY], 0..0, HOST, ADAPTIVE, None, |review| {
            if review.at >= 2 * DAY {
                assert!(review.next.unwrap() - review.at > HOST.response());
            }
        });
        assert_eq!(outcome.work.reads, 3 * DAY);
        assert!(outcome.work.reviews <= DAY / HOST.response());
    }

    #[test]
    fn grants_bind_but_do_not_erase_or_discard_waiting_work() {
        let host = Host { cap: 3, ..HOST };
        let mut jobs = vec![0; DAY + 2];
        jobs[DAY + 1] = 200;
        let result = replay(&jobs, 0..0, host, ADAPTIVE, None, |review| {
            assert!(review.end <= host.cap && review.upper <= host.cap);
        });
        assert!(result.missed > 0 && result.drain >= 200usize.div_ceil(3) - 1);
        assert!(result.did.paid <= u128::from(host.cap) * (2 + result.drain) as u128);
    }
}

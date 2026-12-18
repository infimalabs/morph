//! An optional audit buys a real suffix, including when no alarm needs it.
use super::*;
use crate::{BANDS, Ends};
use std::collections::VecDeque;

const TICKS: usize = 12;
const BUDGET: usize = 3;
const CHANGE: usize = 5;
const TRANSIENT_END: usize = 7;
const GOOD: u8 = DEADLINE;
const SLOW: u8 = DEADLINE + 1;

fn schedule(ticks: usize, budget: usize) -> impl Iterator<Item = usize> {
    (1..=budget).map(move |i| (i * ticks).div_ceil(budget))
}

#[derive(Clone, Copy, Debug)]
enum Channel {
    Timely,
    Late,
    Changed,
    Transient,
}

impl Channel {
    fn delay(self, tick: usize) -> u8 {
        let timely = match self {
            Self::Timely => true,
            Self::Late => false,
            Self::Changed => tick >= CHANGE,
            Self::Transient => (CHANGE..TRANSIENT_END).contains(&tick),
        };
        if timely { GOOD } else { SLOW }
    }
}

#[derive(Clone, Copy, Debug)]
enum Policy {
    Hold,
    Always,
    Stacked,
    Audited,
}

#[derive(Debug, PartialEq, Eq)]
struct Audit {
    issued: usize,
    arrival: usize,
}

impl Audit {
    fn timely(&self) -> bool {
        self.arrival - self.issued <= usize::from(DEADLINE)
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Replay {
    public: [([u8; 4], Option<u64>); TICKS],
    bill: Bill,
    audits: usize,
}

impl Replay {
    fn cost(&self) -> u64 {
        self.bill.fees + self.bill.misses as u64 * MISS
    }
}

fn replay(
    chart: &Chart<'_>,
    query: Request,
    channel: Channel,
    policy: Policy,
    mut log: impl FnMut(&Audit, usize),
) -> Replay {
    let mut planned = schedule(TICKS, BUDGET).peekable();
    let mut pending = VecDeque::<Audit>::new();
    let mut eligible = false;
    let mut settle = |tick, pending: &mut VecDeque<Audit>| {
        while pending.front().is_some_and(|audit| audit.arrival <= tick) {
            let audit = pending.pop_front().unwrap();
            log(&audit, tick);
            eligible = audit.timely();
        }
        eligible
    };
    let mut bill = Bill::default();
    let mut audits = 0;
    let public = std::array::from_fn(|i| {
        let tick = i + 1;
        let timely = settle(tick, &mut pending);
        let audit = matches!(policy, Policy::Audited) && planned.next_if_eq(&tick).is_some();
        let mode = match policy {
            Policy::Always => Mode::Full(FEE),
            Policy::Stacked => Mode::Staged(FEE),
            Policy::Audited if audit => Mode::Full(FEE),
            Policy::Audited if timely => Mode::Staged(FEE),
            Policy::Hold | Policy::Audited => Mode::Coarse,
        };
        let x = WINDOW_LO - 1 + (tick % 2) as u64;
        let tag = [tick as u8, TAG[1]];
        let (prefix, suffix) = capture(chart, x, tag);
        let answer = decide(
            chart,
            prefix,
            query,
            0,
            |request| {
                assert_eq!(request, tag);
                // The channel is sampled only here, after an authorized purchase.
                let delay = channel.delay(tick);
                if audit {
                    audits += 1;
                    pending.push_back(Audit {
                        issued: tick,
                        arrival: tick + usize::from(delay),
                    });
                }
                (delay, suffix)
            },
            mode,
            &mut bill,
        );
        let Request::Alarm(lo, hi) = query else {
            unreachable!()
        };
        assert!(answer.is_none_or(|a| a == u64::from((lo..hi).contains(&x))));
        (prefix.0, answer)
    });
    for tick in TICKS + 1..=TICKS + usize::from(SLOW) {
        settle(tick, &mut pending);
    }
    Replay {
        public,
        bill,
        audits,
    }
}

pub(crate) fn run() {
    let ends = Ends::new(N / 2, [[0.5; BANDS / 2]; 2]);
    let chart = ends.view();
    println!(
        "Audits at {:?}; same suffix fee={FEE}, miss charge={MISS}, deadline=issue+{DEADLINE}",
        schedule(TICKS, BUDGET).collect::<Vec<_>>()
    );
    for (label, query) in [("split window", WINDOW), ("aligned window", ALIGNED)] {
        for channel in [
            Channel::Timely,
            Channel::Late,
            Channel::Changed,
            Channel::Transient,
        ] {
            for policy in [
                Policy::Hold,
                Policy::Always,
                Policy::Stacked,
                Policy::Audited,
            ] {
                let scored = replay(&chart, query, channel, policy, |a, settled| {
                    println!(
                        "  audit issue={} arrival={} settle={settled} timely={}",
                        a.issued,
                        a.arrival,
                        a.timely()
                    );
                });
                println!(
                    "{label}, {channel:?}, {policy:?}: audits={} attempts={} bytes={}/{}/{} misses={} total={}",
                    scored.audits,
                    scored.bill.attempts,
                    scored.bill.prefix,
                    scored.bill.request,
                    scored.bill.suffix,
                    scored.bill.misses,
                    scored.cost()
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Independent subset enumeration, and for each candidate scan each onset
    // against the actual retained ticks instead of using its largest gap.
    fn loss(ticks: usize, contains: impl Fn(usize) -> bool) -> usize {
        (1..=ticks)
            .map(|onset| (onset..=ticks).find(|&tick| contains(tick)).unwrap() - onset)
            .max()
            .unwrap()
    }

    #[test]
    fn refinement_audit_balanced_gaps_match_the_finite_oracle() {
        for ticks in 1_usize..=8 {
            for budget in 1..=ticks {
                let optimal = (1_usize << (ticks - 1)..1 << ticks)
                    .filter(|m| m.count_ones() as usize == budget)
                    .map(|m| loss(ticks, |t| m & (1 << (t - 1)) != 0))
                    .min()
                    .unwrap();
                let actual: Vec<_> = schedule(ticks, budget).collect();
                assert_eq!(loss(ticks, |t| actual.contains(&t)), optimal);
                assert_eq!(optimal, ticks.div_ceil(budget) - 1);
            }
        }
    }

    #[test]
    fn refinement_audit_quiet_transcripts_cannot_distinguish_channels() {
        let ends = Ends::new(N / 2, [[0.5; BANDS / 2]; 2]);
        let chart = ends.view();
        let check = |query, channel, policy| replay(&chart, query, channel, policy, |_, _| {});
        for query in [WINDOW, ALIGNED] {
            assert_eq!(
                check(query, Channel::Timely, Policy::Hold),
                check(query, Channel::Late, Policy::Hold)
            );
        }
        let hold = check(WINDOW, Channel::Timely, Policy::Hold);
        let fast = check(WINDOW, Channel::Timely, Policy::Always);
        let late = check(WINDOW, Channel::Late, Policy::Always);
        assert!(fast.cost() < hold.cost());
        assert!(hold.cost() < late.cost());
        assert_eq!(late.public, hold.public);
        assert_eq!(late.cost() - hold.cost(), TICKS as u64 * FEE);
        let fixed = check(ALIGNED, Channel::Timely, Policy::Stacked);
        let audits = check(ALIGNED, Channel::Timely, Policy::Audited);
        assert_eq!(fixed.public, audits.public);
        assert_eq!(audits.cost() - fixed.cost(), BUDGET as u64 * FEE);
    }

    #[test]
    fn refinement_audit_uses_only_delivered_timing_and_can_miss_a_transient() {
        let ends = Ends::new(N / 2, [[0.5; BANDS / 2]; 2]);
        let chart = ends.view();
        let run = |channel| {
            let mut receipts = Vec::new();
            let scored = replay(&chart, WINDOW, channel, Policy::Audited, |a, settle| {
                receipts.push((a.issued, a.arrival, settle, a.timely()));
            });
            (scored, receipts)
        };
        assert_eq!(run(Channel::Transient), run(Channel::Late));
        let (scored, receipts) = run(Channel::Changed);
        assert_eq!(
            receipts,
            [(4, 6, 6, false), (8, 9, 9, true), (12, 13, 13, true)]
        );
        let first_answer = scored
            .public
            .iter()
            .position(|(_, answer)| answer.is_some())
            .unwrap()
            + 1;
        assert_eq!(first_answer, 8);
        assert_eq!(scored.bill.attempts, 6); // audits at 4/8/12 and regular attempts at 9/10/11
        assert_eq!(scored.audits, BUDGET);
    }
}

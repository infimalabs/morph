//! Adjust a band from the surprise in one delivered bill or arrival.
use super::throttle::{START, STATIONS};
use crate::{DAY, Pool, step};
use std::cmp::Ordering;

#[derive(Default)]
pub(crate) struct Trial {
    pub(crate) bill: u128,
    pub(crate) ticks: usize,
    pub(crate) reads: usize,
    pub(crate) moves: usize,
    pub(crate) bits: [f64; 3],
    pub(crate) wrong: usize,
    pub(crate) missed: usize,
    pub(crate) audit: usize,
    pub(crate) first: [Option<(usize, u64, u64, u128)>; 2],
}

#[derive(Clone, Copy)]
pub(crate) enum Signal {
    RawBill,
    CenteredBill,
    CenteredArrivals,
}

// Every forecast and direction convention is fixed before scoring.
pub(crate) fn trial(
    jobs_by_minute: &[u64],
    warm: u64,
    price: u64,
    signal: Signal,
    work_per_bit: f64,
    audit: bool,
) -> Trial {
    let mut result = Trial::default();
    let mut pool = Pool::default();
    let (mut previous, mut debt) = (1u128, 0.0);
    let (mut last, mut at) = (START, START);
    for now in 0.. {
        let arrival = jobs_by_minute.get(now);
        if arrival.is_none() && pool.waiting == 0 {
            break;
        }
        let jobs = arrival.copied().unwrap_or(0);
        let mut best = None;
        if audit && now >= DAY && arrival.is_some() {
            // Retrospective one-minute audit, including holding. Never feeds the rule.
            for (i, &spare) in STATIONS
                .iter()
                .enumerate()
                .take(last + 2)
                .skip(last.saturating_sub(1))
            {
                if i != at {
                    let cost = step(&mut pool.clone(), spare, warm, now, jobs).cost(price);
                    result.audit += 1;
                    if best.is_none_or(|(_, old)| cost < old) {
                        best = Some((i, cost));
                    }
                }
            }
        }
        let cost = step(&mut pool, STATIONS[at], warm, now, jobs).cost(price);
        result.ticks += 1;
        if now >= DAY {
            result.bill += cost;
            result.moves += usize::from(at != last);
            if let Some((other, cheaper)) = best.filter(|(_, c)| *c < cost) {
                let missed = at == last;
                result.missed += usize::from(missed);
                result.wrong += usize::from(!missed);
                result.first[usize::from(missed)].get_or_insert((
                    now,
                    STATIONS[at],
                    STATIONS[other],
                    cost - cheaper,
                ));
            }
        }
        let observed = match signal {
            Signal::CenteredArrivals => u128::from(jobs),
            Signal::RawBill | Signal::CenteredBill => cost,
        };
        last = at;
        if now + 1 >= DAY && now + 1 < jobs_by_minute.len() {
            // Geometric counts with mean forecast before this observation.
            let mean = previous.max(1);
            let slope = (1.0 / mean as f64).ln_1p() / std::f64::consts::LN_2;
            let raw_bits = || (1.0 + mean as f64).log2() + observed as f64 * slope;
            let sign = observed.cmp(&mean);
            let bits = if audit || matches!(signal, Signal::RawBill) {
                raw_bits()
            } else {
                0.0
            };
            if audit {
                result.bits[(sign as i8 + 1) as usize] += bits;
                result.reads += 1;
            }
            let weight = match signal {
                Signal::RawBill => bits,
                Signal::CenteredBill | Signal::CenteredArrivals => {
                    observed.abs_diff(mean) as f64 * slope
                }
            };
            match sign {
                Ordering::Greater => debt += weight,
                Ordering::Less => debt -= weight,
                Ordering::Equal => (),
            }
            let next = if debt > 0.0 {
                (at + 1).min(STATIONS.len() - 1)
            } else if debt < 0.0 {
                at.saturating_sub(1)
            } else {
                at
            };
            // Buy a change in slack, not a worker start. Price and converted debt are in work units.
            if debt.abs() * work_per_bit
                >= price as f64 * STATIONS[next].abs_diff(STATIONS[at]) as f64
            {
                at = next;
                debt = 0.0;
            }
        }
        previous = observed;
    }
    result
}

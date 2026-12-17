//! Suspend the eleven counterfactual pools between looks; replay the missing
//! arrivals from their last states before making another recommendation.

use super::plans::Rng;
use super::throttle::{Cursor, SHADOWS, START, STATIONS};
use crate::{DAY, MOVES, Pool, WARM, step};

#[derive(Default)]
struct Bill {
    service: u128,
    looks: usize,
    last: usize,
    replayed: usize,
    skipped: usize,
}

impl Bill {
    // Hundredths of a worker-minute. The tariff is a stated scenario, not a CPU benchmark.
    fn priced(&self) -> u128 {
        self.service * 100 + self.replayed as u128
    }
}

fn run(jobs: &[u64], warm: u64, price: u64, mut due: impl FnMut(usize) -> bool) -> Bill {
    let mut cursor = None;
    let mut bill = Bill::default();
    let (mut pool, mut spare) = (Pool::default(), STATIONS[START]);
    for t in 0.. {
        let arrivals = jobs.get(t);
        if arrivals.is_none() && pool.waiting == 0 {
            break;
        }
        if t >= DAY && arrivals.is_some() && due(t) {
            let c = cursor.get_or_insert_with(|| Cursor::new(warm));
            let gap = t - c.now;
            bill.replayed += SHADOWS * gap;
            // Of these, all but the newest minute would already have been
            // processed at an immediately preceding look. Includes startup.
            bill.skipped += SHADOWS * gap.saturating_sub(1);
            spare = c.catch_up(t, jobs, warm, price);
            bill.looks += 1;
            bill.last = t;
        }
        let tick = step(&mut pool, spare, warm, t, arrivals.copied().unwrap_or(0));
        if t >= DAY {
            bill.service += tick.cost(price);
        }
    }
    bill
}

pub(crate) fn print(jobs: &[u64]) {
    println!(
        "All act at 15 spare on day one. Service = rent + waiting + priced worker moves through drain, no teardown. Each look resumes 5 station + 6 rule snapshots and replays every unseen arrival before choosing. Priced total = service + all replayed pool-ticks / 100 (assumed worker-minutes; not CPU time). Catch-up column is the subset older than the newest observed minute, including startup."
    );
    println!(
        "Trigger: absolute centered geometric surprise about last minute's arrivals, mean = previous minute (floor 1). Bank magnitudes; clear on a look at the cost of one worker move, 1 bit per worker-minute. Timer and seeded draw are given the trigger's count and last look afterwards, so all three pay exactly the same replay charge. No caller tuning; fixed by experiment: prices, bit conversion, pool-tick tariff and random seed 1."
    );
    println!("warm price arm looks all-shadow-ticks catch-up-ticks service priced-total");
    let mut worst = (f64::NEG_INFINITY, 0, 0);
    let mut wins = [0; 2];
    let mut ties = [0; 2];
    let mut sums = [(0_u128, 0_u128, 0_usize); 5];
    for warm in WARM {
        for price in MOVES {
            let all = run(jobs, warm, price, |_| true);
            let none = run(jobs, warm, price, |_| false);
            let mut balance = 0.0;
            let trigger = run(jobs, warm, price, |t| {
                let mean = jobs[t - 2].max(1);
                balance += jobs[t - 1].abs_diff(mean) as f64 * (1.0 / mean as f64).ln_1p()
                    / std::f64::consts::LN_2;
                if balance >= price as f64 {
                    balance = 0.0;
                    true
                } else {
                    false
                }
            });
            let (last, count) = (trigger.last, trigger.looks);
            // Place count-1 looks in [DAY,last), then one at last. Integer
            // cumulative quotas give a timer without rounding the count.
            let slots = last.saturating_sub(DAY);
            let timer = run(jobs, warm, price, |t| {
                if count == 0 || t > last {
                    return false;
                }
                let i = t - DAY;
                t == last || (i + 1) * (count - 1) / slots != i * (count - 1) / slots
            });
            let mut rng = Rng(1);
            let mut remaining = count.saturating_sub(1);
            let random = run(jobs, warm, price, |t| {
                if count == 0 || t > last {
                    return false;
                }
                if t == last {
                    return true;
                }
                let selected = rng.below(last - t) < remaining;
                remaining -= usize::from(selected);
                selected
            });
            for (i, control) in [&timer, &random].into_iter().enumerate() {
                assert_eq!((control.looks, control.replayed), (count, trigger.replayed));
                wins[i] += usize::from(trigger.priced() < control.priced());
                ties[i] += usize::from(trigger.priced() == control.priced());
            }
            let best = [&all, &none, &timer, &random]
                .map(Bill::priced)
                .into_iter()
                .min()
                .unwrap();
            let gap = (trigger.priced() as f64 / best as f64 - 1.0) * 100.0;
            if gap > worst.0 {
                worst = (gap, warm, price);
            }
            for ((name, b), sum) in [
                ("always", all),
                ("never", none),
                ("trigger", trigger),
                ("timer", timer),
                ("draw", random),
            ]
            .into_iter()
            .zip(&mut sums)
            {
                println!(
                    "{warm} {price} {name} {} {} {} {} {}.{:02}",
                    b.looks,
                    b.replayed,
                    b.skipped,
                    b.service,
                    b.priced() / 100,
                    b.priced() % 100
                );
                sum.0 += b.service;
                sum.1 += b.priced();
                sum.2 += b.replayed;
            }
        }
    }
    for (name, (service, priced, ticks)) in ["always", "never", "trigger", "timer", "draw"]
        .into_iter()
        .zip(sums)
    {
        println!(
            "sum {name}: service {service}; shadow ticks {ticks}; priced {}.{:02}",
            priced / 100,
            priced % 100
        );
    }
    println!(
        "Trigger cheaper/tied vs matched timer {}/{}, vs matched draw {}/{} of 16. Worst priced gap {:+.2}% at warm {} price {} vs cheapest other arm afterwards.",
        wins[0], ties[0], wins[1], ties[1], worst.0, worst.1, worst.2
    );
}

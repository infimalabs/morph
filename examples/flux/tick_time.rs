//! An online tick consumes at most one delivered reading, never a catch-up loop.
use super::replay::{BYTES, run};
use super::throttle::{Decision, START, STATIONS, fixed_band};
use crate::{DAY, MOVES, WARM};
use std::{hint::black_box, sync::atomic::Ordering::Relaxed, time::Instant};

const DELAYS: [usize; 9] = [0, 1, 2, 4, 8, 16, 60, 240, DAY];

pub(crate) fn print(jobs: &[u64]) {
    println!(
        "One decision incorporates at most one prior arrival in 11 shadow pools, selects a spare and sizes the actual pool from the delivered backlog. The host settles it later. Counts arrive in order after a fixed delay; before first delivery, retain the current command. Same delay for every arm; same 15 spare through recorded day one. Drain accepted jobs, no forced retirement. Caller-set numbers: 0."
    );
    println!(
        "Fixed-menu comparator chosen after scoring, not a time bound. ns are wall time per whole on-time call on days 2–7, including day boundaries. State = decision object + reserved heap bytes; excludes host, transport and timing samples. Alloc/realloc calls after start counted for decision and service loop."
    );
    println!(
        "warm price delay | bill on-time hold-at-delay best-fixed-at-delay | signed gap to fixed %"
    );
    let mut totals = [[0u128; 2]; DELAYS.len()];
    let mut worst = [f64::NEG_INFINITY; DELAYS.len()];
    for warm in WARM {
        let fixed = DELAYS
            .map(|delay| STATIONS.map(|spare| run(jobs, warm, delay, fixed_band(spare, delay))));
        for price in MOVES {
            let mut on_time = 0;
            let mut first = None;
            for (i, delay) in DELAYS.into_iter().enumerate() {
                let before = BYTES.load(Relaxed);
                let mut d = Decision::new(warm);
                let bytes = size_of::<Decision>() + BYTES.load(Relaxed) - before;
                let mut samples = Vec::with_capacity(if delay == 0 { jobs.len() - DAY } else { 0 });
                let service = run(jobs, warm, delay, |t, held, r| {
                    if delay == 0 && (DAY..jobs.len()).contains(&t) {
                        let start = Instant::now();
                        let command = black_box(d.tick(held, r, warm, price));
                        samples.push(start.elapsed().as_nanos());
                        command
                    } else {
                        d.tick(held, r, warm, price)
                    }
                });
                let bill = service.bill(price);
                if delay == 0 {
                    on_time = bill;
                    samples.sort_unstable();
                    let n = samples.len();
                    let median = (samples[(n - 1) / 2] + samples[n / 2]) as f64 / 2.0;
                    println!(
                        "  timing warm {warm} price {price}: n {n}, median {median:.1} ns, max {} ns, state {bytes} bytes, alloc/realloc {}",
                        samples[n - 1],
                        service.allocations
                    );
                }
                let best = fixed[i].iter().map(|s| s.bill(price)).min().unwrap();
                let hold = fixed[i][START].bill(price);
                let gap = (bill as f64 / best as f64 - 1.0) * 100.0;
                worst[i] = worst[i].max(gap);
                totals[i][0] += bill;
                totals[i][1] += hold;
                if bill >= hold && first.is_none() {
                    first = Some(delay);
                }
                println!("{warm} {price} {delay} | {bill} {on_time} {hold} {best} | {gap:+.2}");
            }
            println!(
                "  first tested delay no cheaper than holding (zero means no initial gain): {first:?}"
            );
        }
    }
    println!("delay | chooser / hold, sums over 16 cases | worst gap to fixed %");
    for ((delay, [chosen, held]), gap) in DELAYS.into_iter().zip(totals).zip(worst) {
        println!("{delay} | {chosen} / {held} | {gap:+.2}");
    }
    let first = totals.iter().position(|&[c, h]| c >= h).map(|i| DELAYS[i]);
    println!(
        "First tested delay with no aggregate saving: {first:?} (None = not reached; not a monotonicity claim)."
    );
}

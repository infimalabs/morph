//! Steering from one observed bill or arrival count. Other pools only enter the audit.

use super::innovation::{Signal, trial};
use super::ranking::{case, least};
use super::throttle::{LOOKS, START, STATIONS};
use crate::{HORIZON, MOVES, WARM, Week, percent};

pub(crate) fn print(jobs: &[u64]) {
    println!(
        "Recorded counts: pay days 2–7 through queue drain, no forced retirement. Same stations {STATIONS:?}, start {}, horizon {HORIZON}; warm-ups {WARM:?}, move prices {MOVES:?}.",
        STATIONS[START]
    );
    println!(
        "Caller policy numbers 0. Geometric forecast: previous reading as mean (floor 1); 1 bit = 1 worker-minute. Raw bill or centered bill: dearer votes wider. Centered arrivals: more jobs than forecast votes wider, fewer votes narrower. Ties abstain. Price × adjacent spare difference triggers; reset on trigger or outward boundary vote."
    );
    println!(
        "warm price | best spare/bill | past-cost, raw bill, centered bill, centered arrivals, hold: bill (signed gap to hindsight best)"
    );
    let mut sums = [0u128; 6];
    let mut worst = [(f64::NEG_INFINITY, 0, 0); 5];
    for warm in WARM {
        let week = Week::new(warm, jobs, &[]);
        let shared: usize = week.bands.iter().map(|h| h.line.len()).sum();
        println!(
            "shared fixed-station comparison updates at warm {warm}: {shared} (once across prices)"
        );
        for price in MOVES {
            let base = case(&week, price);
            let (station, bound) = least(base.stations);
            let raw = trial(jobs, warm, price, Signal::RawBill, 1.0, true);
            let centered = trial(jobs, warm, price, Signal::CenteredBill, 1.0, true);
            let arrivals = trial(jobs, warm, price, Signal::CenteredArrivals, 1.0, true);
            let bills = [
                base.chosen,
                raw.bill,
                centered.bill,
                arrivals.bill,
                base.stations[START],
            ];
            print!("{warm:>4} {price:>5} | {}/{bound} |", STATIONS[station]);
            for (i, b) in bills.into_iter().enumerate() {
                let gap = b as i128 - bound as i128;
                let pct = percent(gap, bound);
                print!(" {b} ({gap:+})");
                sums[i] += b;
                if pct > worst[i].0 {
                    worst[i] = (pct, warm, price);
                }
            }
            sums[5] += bound;
            println!("; comparison updates {} beyond shared", base.updates);
            for (name, run) in [
                ("raw bill", raw),
                ("centered bill", centered),
                ("centered arrivals", arrivals),
            ] {
                println!(
                    "  {name}: bits below/equal/above forecast {:.1}/{:.1}/{:.1}; {} forecasts, {} pool ticks; {} moves, {} wrong, {} missed. First (minute, chosen spare, better spare, saved): wrong {:?}, missed {:?}. Offline alternative ticks {}.",
                    run.bits[0],
                    run.bits[1],
                    run.bits[2],
                    run.reads,
                    run.ticks,
                    run.moves,
                    run.wrong,
                    run.missed,
                    run.first[0],
                    run.first[1],
                    run.audit
                );
            }
        }
    }
    println!("summed past-cost/raw bill/centered bill/centered arrivals/hold/hindsight {sums:?}");
    println!("Worst percentage gap by arm (warm,price):");
    for (name, (pct, warm, price)) in [
        "past-cost",
        "raw bill",
        "centered bill",
        "centered arrivals",
        "hold",
    ]
    .into_iter()
    .zip(worst)
    {
        println!("  {name}: {pct:+.2}% ({warm},{price})");
    }
    println!(
        "Online work per input minute: past-cost 1 acting + {} station + {LOOKS} lookback pools, daily choice; each surprise rule 1 acting pool, one log-score on each steering tick, no shadows; hold 1 acting pool, no score. Offline one-minute probes are not in the control loop. Station changes are not worker starts.",
        STATIONS.len()
    );
}

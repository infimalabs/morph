//! Fixed capacities picked from day one, compared from an identical boundary state.
use super::ranking::{at, pick, shadows};
use super::throttle::{START, STATIONS, band};
use crate::carried::cost;
use crate::{DAY, Did, MOVES, Pool, Size, WARM, Week};

const LABELS: [&str; 7] = [
    "peak minute",
    "minute +25%",
    "peak hour",
    "hour +25%",
    "day mean",
    "mean +25%",
    "hindsight",
];

fn capacities(day: &[u64]) -> [u64; 6] {
    let peak = *day.iter().max().unwrap();
    let mut hour: u64 = day[..60].iter().sum();
    let mut busiest = hour;
    for (&new, &old) in day[60..].iter().zip(day) {
        hour = hour - old + new;
        busiest = busiest.max(hour);
    }
    let rates = [
        (peak, 1),
        (busiest, 60),
        (day.iter().sum(), day.len() as u64),
    ];
    std::array::from_fn(|i| {
        let (n, d) = rates[i / 2];
        let (p, q) = if i % 2 == 0 { (1, 1) } else { (5, 4) };
        (n * p).div_ceil(d * q).max(1)
    })
}

#[derive(Clone, Copy, Default)]
struct Meter {
    did: Did,
    idle: u128,
    warming: u128,
}

fn measure(week: &Week, entry: &Pool, mut size: impl FnMut(usize) -> Size) -> Meter {
    let mut pool = entry.clone();
    let mut m = Meter::default();
    for t in DAY.. {
        let arrivals = week.jobs.get(t).copied();
        if arrivals.is_none() && pool.waiting == 0 {
            break;
        }
        let jobs = arrivals.unwrap_or(0);
        let available = pool.waiting + jobs;
        pool.minute(size(t), week.warm, t as u64, jobs, &mut m.did);
        let served = available - pool.waiting;
        m.idle += u128::from(pool.ready() - served);
        m.warming += u128::from(pool.held - pool.ready());
    }
    m
}

fn acting(week: &Week, entry: &Pool, price: u64) -> Meter {
    let shadows = shadows(week, price, &mut 0);
    let mut rule = 0;
    measure(week, entry, |t| {
        if t < week.jobs.len() && t.is_multiple_of(DAY) {
            rule = pick(&shadows, t / DAY, false);
        }
        band(at(&shadows[rule].0, t))
    })
}

fn row(label: &str, size: impl std::fmt::Display, meter: Meter, price: u64) {
    println!(
        "  {label:12} {size:>6} {:>10} {:>10} {:>10} {:>10} {:>8} {:>7.2}%",
        cost(meter.did, price.into()),
        meter.did.waited,
        meter.did.paid,
        meter.idle,
        meter.warming,
        100.0 * meter.idle as f64 / meter.did.paid as f64
    );
}

pub(crate) fn print(jobs: &[u64]) {
    let sizes = capacities(&jobs[..DAY]);
    let mut worst = [(i128::MIN, 0, 0); 7];
    let mut cheaper = [0; 7];
    println!(
        "Day-one rates rounded up, at least one worker. Caller inputs: 0 for this replay. Set-once policy: choose 1 statistic and 1 reserve (0 or 25%); hindsight chooses 1 capacity after scoring; throttle chooses 0 policy numbers."
    );
    println!(
        "Score days 2–7 plus each queue's drain, no final retirement. Ready-idle and warming are disjoint paid worker-minutes. Idle % divides ready-idle by all paid. Wait in job-minutes."
    );
    for warm in WARM {
        let week = Week::new(warm, jobs, &[DAY]);
        let entry = &week.held(STATIONS[START]).pools[0];
        let fixed = |n| measure(&week, entry, |_| Size::Fixed(n));
        let named = sizes.map(fixed);
        // At capacity n rent alone is at least n * remaining input minutes, even before drain.
        // Bound by a tested fixed bill at the most expensive move price. All lower prices fit.
        let bound = named
            .iter()
            .map(|m| cost(m.did, u128::from(MOVES[MOVES.len() - 1])))
            .min()
            .unwrap()
            / (jobs.len() - DAY) as u128;
        let mut best = [(u128::MAX, 0, Meter::default()); MOVES.len()];
        for n in 1..=u64::try_from(bound).unwrap() {
            let measured = sizes
                .iter()
                .position(|&s| s == n)
                .map_or_else(|| fixed(n), |i| named[i]);
            for (record, price) in best.iter_mut().zip(MOVES) {
                let bill = cost(measured.did, price.into());
                if bill < record.0 {
                    *record = (bill, n, measured);
                }
            }
        }
        for (price, (_, best_size, best_meter)) in MOVES.into_iter().zip(best) {
            let throttle = acting(&week, entry, price);
            let bill = cost(throttle.did, price.into());
            println!(
                "warm={warm}, move={price} | arm size bill wait paid ready-idle warming idle%"
            );
            for (i, (size, m)) in sizes
                .into_iter()
                .zip(named)
                .chain([(best_size, best_meter)])
                .enumerate()
            {
                row(LABELS[i], size, m, price);
                let delta = bill as i128 - cost(m.did, price.into()) as i128;
                cheaper[i] += usize::from(delta > 0);
                if delta > worst[i].0 {
                    worst[i] = (delta, warm, price);
                }
            }
            row("throttle", "varies", throttle, price);
        }
    }
    println!(
        "Worst throttle minus each fixed bill (positive means fixed cheaper); count of fixed wins in 16:"
    );
    for ((label, (d, w, p)), wins) in LABELS.into_iter().zip(worst).zip(cheaper) {
        println!("  {label}: {d:+} at warm={w} move={p}; {wins}/16");
    }
}

pub(crate) fn soaked(jobs: &[u64]) {
    let sizes = capacities(&jobs[..DAY]);
    println!(
        "Six fixed requests from day one: {sizes:?}. Subsequent requests are clipped to the common service grant. Finite / open bill, with the actual finite chooser and the open station-equivalent command."
    );
    for warm in WARM {
        let week = Week::new(warm, jobs, &[DAY]);
        let entry = &week.held(STATIONS[START]).pools[0];
        let old = sizes.map(|n| measure(&week, entry, |_| Size::Fixed(n)));
        let open = sizes.map(|n| super::saturated::fixed_cost(jobs, warm, Some(n)));
        let (base, moves) = super::saturated::fixed_cost(jobs, warm, None);
        for price in MOVES {
            let active = cost(acting(&week, entry, price).did, price.into());
            println!(
                "warm {warm} move {price}: chooser {active}/{}",
                base + price * moves
            );
            for ((name, m), (base, moves)) in LABELS.iter().zip(&old).zip(open) {
                println!(
                    "  {name}: {}/{}",
                    cost(m.did, price.into()),
                    base + price * moves
                );
            }
        }
    }
}

//! Blind picks replayed on the recorded week of job submissions.
use super::{LADDERS, Pick, week};
#[path = "../notice/log_bits.rs"]
mod log_bits;

/// Prices of one change, unknown to whoever picks: a grid, not a setting.
const PRICES: [u128; 4] = [0, 4, 16, 64];
/// What a worker added and a worker removed cost: a grid, not a setting.
const MOVES: [[u128; 2]; 4] = [[0, 0], [16, 0], [0, 16], [16, 16]];
/// Fraction bits of a forecast error and of a bit.
const FRACTION: u32 = 16;

fn names(controls: &[&str]) -> Vec<String> {
    let ladders = LADDERS.iter().map(|ladder| ladder.name);
    ladders
        .chain(controls.iter().copied())
        .map(String::from)
        .collect()
}

/// Which sizes to offer. Each minute takes the smallest size offered that
/// holds its jobs; a change of size from the minute before is priced.
pub(super) fn sizes(jobs: &[u64]) -> Pick {
    let top = jobs.iter().copied().max().unwrap_or(0).max(1);
    // Each day: capacity taken, and changes of size.
    let run = |rungs: Option<Vec<u64>>| {
        let mut days = vec![[0u128; 2]; jobs.len().div_ceil(week::DAY)];
        let mut last = None;
        for (now, &jobs) in jobs.iter().enumerate() {
            let size = match &rungs {
                Some(rungs) if jobs > 0 => rungs[rungs.partition_point(|&rung| rung < jobs)],
                _ => jobs,
            };
            let day = &mut days[now / week::DAY];
            day[0] += u128::from(size);
            day[1] += u128::from(last.is_some_and(|last| last != size));
            last = Some(size);
        }
        days
    };
    // A ladder's last size within three times the largest minute holds it.
    let ladders = LADDERS
        .iter()
        .map(|ladder| run(Some(ladder.rungs(3 * top))));
    let days: Vec<_> = ladders.chain([run(None)]).collect();
    let offered =
        |ladder: &super::Ladder| ladder.rungs(3 * top).partition_point(|&rung| rung < top) + 1;
    let work: Vec<usize> = LADDERS.iter().map(offered).chain([top as usize]).collect();
    let (mut cases, mut cost) = (Vec::new(), Vec::new());
    for day in 0..days[0].len() {
        for price in PRICES {
            cases.push(format!("day {}, price {price}", day + 1));
            cost.push(days.iter().map(|d| d[day][0] + price * d[day][1]).collect());
        }
    }
    Pick {
        title: "1. Which sizes to offer",
        counts: "recorded week; cost = capacity taken each minute, the smallest size offered that holds the minute's jobs, plus price x changes of size".into(),
        names: names(&["every size"]),
        cases,
        cost,
        ideal: None,
        unit: 1,
        work: Some(("sizes offered up to the largest minute", work)),
        list: true,
    }
}

/// Which lengths of memory to keep. The forecast of a minute is the mean of
/// the window that has erred least so far, the shortest on a tie.
pub(super) fn windows(jobs: &[u64]) -> Pick {
    let mut before = vec![0u128];
    for &jobs in jobs {
        before.push(before[before.len() - 1] + u128::from(jobs));
    }
    let run = |lengths: Vec<u64>| {
        let mut days = vec![0u128; jobs.len().div_ceil(week::DAY)];
        let mut erred = vec![0u128; lengths.len()];
        for (now, &jobs) in jobs.iter().enumerate() {
            let error = |&length: &u64| {
                let span = (length as usize).min(now);
                let seen = before[now] - before[now - span];
                let span = span.max(1) as u128;
                ((u128::from(jobs) * span).abs_diff(seen) << FRACTION) / span
            };
            let errors: Vec<u128> = lengths.iter().map(error).collect();
            let leader = (0..lengths.len())
                .min_by_key(|&at| erred[at])
                .expect("a window");
            days[now / week::DAY] += errors[leader];
            erred
                .iter_mut()
                .zip(errors)
                .for_each(|(sum, error)| *sum += error);
        }
        days
    };
    let day = week::DAY as u64;
    let ladders = LADDERS.iter().map(|ladder| run(ladder.rungs(day)));
    let controls = [run(vec![1]), run((1..=day).collect())];
    let days: Vec<_> = ladders.chain(controls).collect();
    let count = days[0].len();
    let kept = LADDERS.iter().map(|ladder| ladder.rungs(day).len());
    let work: Vec<usize> = kept.chain([1, week::DAY]).collect();
    Pick {
        title: "2. Which lengths of memory to keep",
        counts: "recorded week; cost = jobs by which the forecast of each minute missed, forecasting with the window that has erred least so far; windows up to one day".into(),
        names: names(&["last minute", "every length"]),
        cases: (0..count).map(|day| format!("day {}", day + 1)).collect(),
        cost: (0..count).map(|day| days.iter().map(|d| d[day]).collect()).collect(),
        ideal: None,
        unit: 1 << FRACTION,
        work: Some(("lengths kept and scored every minute", work)),
        list: true,
    }
}

/// How fast a pool may change. The pool wants the backlog plus the jobs of
/// the last minute, and may grow or shrink by at most the ratio each minute.
pub(super) fn limits(jobs: &[u64]) -> Pick {
    /// The widest and narrowest pool allowed next, from the pool now.
    type Bound = Box<dyn Fn(u64) -> (u64, u64)>;
    // Each day: workers paid plus jobs left waiting, workers added, workers removed.
    let run = |bound: Bound| {
        let mut days = vec![[0u128; 3]; jobs.len().div_ceil(week::DAY)];
        let (mut pool, mut queue, mut last) = (0u64, 0u64, 0u64);
        for (now, &jobs) in jobs.iter().enumerate() {
            let (most, fewest) = bound(pool);
            let next = (queue + last).clamp(fewest, most);
            let day = &mut days[now / week::DAY];
            day[1] += u128::from(next.saturating_sub(pool));
            day[2] += u128::from(pool.saturating_sub(next));
            pool = next;
            queue = (queue + jobs).saturating_sub(pool);
            day[0] += u128::from(pool) + u128::from(queue);
            last = jobs;
        }
        days
    };
    let ratio = |(top, bottom): (u64, u64)| -> Bound {
        let times =
            |pool: u64, a: u64, b: u64| (u128::from(pool) * u128::from(a) / u128::from(b)) as u64;
        Box::new(move |pool| {
            (
                (pool + 1).max(times(pool, top, bottom)),
                times(pool, bottom, top),
            )
        })
    };
    let ladders = LADDERS.iter().map(|ladder| run(ratio(ladder.ratio())));
    let controls = [
        run(Box::new(|_| (u64::MAX, 0))),
        run(Box::new(|pool| (pool + 1, pool.saturating_sub(1)))),
    ];
    let days: Vec<_> = ladders.chain(controls).collect();
    let (mut cases, mut cost) = (Vec::new(), Vec::new());
    for day in 0..days[0].len() {
        for [add, remove] in MOVES {
            cases.push(format!("day {}, add {add}, remove {remove}", day + 1));
            let bill = |d: &Vec<[u128; 3]>| d[day][0] + add * d[day][1] + remove * d[day][2];
            cost.push(days.iter().map(bill).collect());
        }
    }
    Pick {
        title: "3. How fast a pool may grow and shrink",
        counts: "recorded week; a job is one worker-minute; cost = workers paid + jobs left waiting each minute + a price for each worker added + a price for each removed; the pool wants the backlog plus last minute's jobs".into(),
        names: names(&["no limit", "one at a time"]),
        cases,
        cost,
        ideal: None,
        unit: 1,
        work: None,
        list: true,
    }
}

/// Every order of four things.
fn orders() -> Vec<[usize; 4]> {
    let mut orders = Vec::new();
    for a in 0..4 {
        for b in (0..4).filter(|&b| b != a) {
            for c in (0..4).filter(|&c| c != a && c != b) {
                orders.push([a, b, c, 6 - a - b - c]);
            }
        }
    }
    orders
}

/// The first split over the four job classes, held for a day with no data.
/// Shares fall by the default's ratio. With the order `known`, the largest
/// share goes to the class that was largest the day before; otherwise every
/// order of the classes is a case.
pub(super) fn split(rows: &[Vec<u64>], known: bool) -> Pick {
    let days: Vec<[u64; 4]> = rows
        .chunks(week::DAY)
        .map(|day| std::array::from_fn(|class| day.iter().map(|row| row[class]).sum()))
        .collect();
    // Four late sizes of each ladder, largest first; then equal shares.
    let late =
        |rungs: Vec<u64>| -> [u64; 4] { std::array::from_fn(|at| rungs[rungs.len() - 1 - at]) };
    let ladders = LADDERS.iter().map(|ladder| late(ladder.rungs(1 << 20)));
    let shares: Vec<[u64; 4]> = ladders.chain([[1; 4]]).collect();
    // Bits to name the day's jobs when class `order[rank]` has the share of that rank.
    let bits = |shares: &[u64; 4], jobs: &[u64; 4], order: &[usize; 4]| -> u128 {
        let log2 = log_bits::log2::<FRACTION>;
        let all = log2(shares.iter().sum());
        let class =
            |rank: usize| u128::from(jobs[order[rank]]) * u128::from(all - log2(shares[rank]));
        (0..4).map(class).sum()
    };
    let ranked = |jobs: &[u64; 4]| {
        let mut order = [0, 1, 2, 3];
        order.sort_by_key(|&class| std::cmp::Reverse(jobs[class]));
        order
    };
    let (mut cases, mut cost, mut ideal) = (Vec::new(), Vec::new(), Vec::new());
    for (day, jobs) in days.iter().enumerate() {
        let orders = match known {
            true if day == 0 => Vec::new(),
            true => vec![ranked(&days[day - 1])],
            false => orders(),
        };
        for order in orders {
            let order_name: String = order.iter().map(|class| class.to_string()).collect();
            cases.push(match known {
                true => format!("day {}", day + 1),
                false => format!("day {}, order {order_name}", day + 1),
            });
            cost.push(
                shares
                    .iter()
                    .map(|shares| bits(shares, jobs, &order))
                    .collect(),
            );
            // No split names the day in fewer bits than the day's own shares.
            ideal.push(bits(jobs, jobs, &[0, 1, 2, 3]));
        }
    }
    let week: [u64; 4] = std::array::from_fn(|class| days.iter().map(|day| day[class]).sum());
    Pick {
        title: match known {
            true => "5. The first split, yesterday's order known",
            false => "4. The first split, nothing known",
        },
        counts: match known {
            true => format!(
                "recorded week, days 2 to 7; cost = bits to name the day's jobs by class; the largest share goes to yesterday's largest class; the week's classes hold {week:?} jobs"
            ),
            false => "recorded week; cost = bits to name a day's jobs by class with shares falling by the ratio; every order of the four classes on every day is a case".into(),
        },
        names: names(&["even"]),
        cases,
        cost,
        ideal: Some(("the day's own shares, known only when the day is over", ideal)),
        unit: 1 << FRACTION,
        work: None,
        list: known,
    }
}

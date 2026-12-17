//! Keep block totals fixed; price the loss of ordering on matched carried pools.
use super::jitter::halfway_size;
use super::plans::{Rng, SEEDS};
use super::ranking::{matched, pick, shadows};
use super::throttle::{LOOKS, START, STATIONS, look};
use crate::carried::cost;
use crate::{DAY, Did, MOVES, Size, WARM, Week};

const CHOSEN: usize = 0;
const FROZEN: usize = 1;
const HOLD: usize = 2;
const STATION: usize = 3;
const FIXED: usize = 5;
const ARMS: usize = FIXED + LOOKS;
const BLOCKS: [usize; LOOKS - 1] = [5, 8, 60, 240, DAY];
const NAMES: [&str; ARMS] = [
    "unattended",
    "frozen",
    "hold",
    "best station",
    "halfway",
    "1 min",
    "5 min",
    "15 min",
    "60 min",
    "240 min",
    "1440 min",
];

#[derive(Default)]
struct Grid {
    bills: [i128; ARMS],
    plain: i128,
}

impl Grid {
    fn gap(&self, arm: usize) -> f64 {
        crate::percent(self.bills[arm] - self.plain, self.plain as u128)
    }
}

// No move price enters the halfway action. Meter its path once per startup delay.
fn halfway(week: &Week) -> (Did, Did) {
    let mut pool = week.held(STATIONS[START]).pools[0].clone();
    let mut did = Did::default();
    let mut cutoff = Did::default();
    for t in DAY.. {
        if t == week.jobs.len() {
            cutoff = did;
        }
        let arrivals = week.jobs.get(t).copied();
        if arrivals.is_none() && pool.waiting == 0 {
            return (cutoff, did);
        }
        let jobs = arrivals.unwrap_or(0);
        let count = halfway_size(pool.held, pool.waiting + jobs);
        pool.minute(Size::Fixed(count), week.warm, t as u64, jobs, &mut did);
    }
    unreachable!()
}

fn score(jobs: &[u64], recorded: bool) -> Grid {
    let mut grid = Grid::default();
    for warm in WARM {
        let week = Week::new(warm, jobs, &[DAY]);
        let (cutoff, half) = halfway(&week);
        if recorded && warm == 0 {
            assert_eq!(cost(cutoff, 1), 191_261, "published halfway cutoff");
            println!("Recorded halfway at published cutoff, readiness 0, price 1: 191261");
        }
        for price in MOVES {
            let mut updates = 0;
            let histories = shadows(&week, price, &mut updates);
            let picks: Vec<_> = (1..jobs.len() / DAY)
                .map(|d| pick(&histories, d, false))
                .collect();
            let (chooser, rules, stations) =
                matched(&week, price, &histories, &picks, &mut updates);
            let fixed = *stations.iter().min().unwrap();
            let half_bill = cost(half, price.into());
            grid.plain += fixed.min(half_bill) as i128; // starting station already in fixed set
            for (total, bill) in grid.bills.iter_mut().zip(
                [chooser, rules[picks[0]], stations[START], fixed, half_bill]
                    .into_iter()
                    .chain(rules),
            ) {
                *total += bill as i128;
            }
        }
    }
    grid
}

fn shuffled(jobs: &[u64], output: &mut [u64], width: usize, seed: u64) {
    output.copy_from_slice(jobs);
    assert!(DAY.is_multiple_of(width));
    let mut rng = Rng(seed);
    for block in output.chunks_exact_mut(width) {
        for end in (1..width).rev() {
            block.swap(end, rng.below(end + 1));
        }
    }
}

fn contrast(base: &Grid, trials: &[Grid], long: usize, short: usize) {
    let loss = |g: &Grid, arm: usize| g.bills[arm] - base.bills[arm];
    let extra = |g: &Grid| loss(g, long) - loss(g, short);
    let own = trials.iter().map(|g| loss(g, long)).min().unwrap();
    let low = trials.iter().map(extra).min().unwrap();
    let high = trials.iter().map(extra).max().unwrap();
    let lead = base.bills[short] - base.bills[long];
    let spread = high - low;
    let pass = lead > 0 && own > 0 && low > spread;
    println!(
        "{} vs {}: recorded lead {lead}, minimum own loss {own}, paired extra [{low}, {high}], spread {spread}: {}",
        NAMES[long],
        NAMES[short],
        if pass { "pass" } else { "no" }
    );
}

pub(crate) fn print(jobs: &[u64]) {
    assert_eq!(jobs.len(), 7 * DAY);
    assert_eq!(
        std::array::from_fn::<_, LOOKS, _>(look),
        [1, 5, 15, 60, 240, 1440]
    );
    println!(
        "Recorded week; then synthetic reorderings within blocks {BLOCKS:?}, SplitMix64 seeds 1..={SEEDS}. Readiness {WARM:?}, move prices {MOVES:?}."
    );
    let base = score(jobs, true);
    assert_eq!(base.bills[CHOSEN], 3_806_943);
    assert_eq!(base.bills[FROZEN], 3_808_500);
    assert_eq!(base.bills[HOLD], 4_186_586);
    assert_eq!(base.bills[STATION], 3_812_063);
    assert_eq!(
        base.bills[FIXED..],
        [
            5_449_610, 4_777_927, 4_238_507, 3_899_102, 3_798_491, 3_810_778
        ]
    );
    println!(
        "Recorded plain bill {}. Rule | recorded bill | gap %",
        base.plain
    );
    for (arm, name) in NAMES.iter().enumerate() {
        println!("{name} | {} | {:+.2}", base.bills[arm], base.gap(arm));
    }
    let mut reordered = jobs.to_vec();
    for (i, width) in BLOCKS.into_iter().enumerate() {
        let trials: Vec<_> = (1..=SEEDS)
            .map(|seed| {
                shuffled(jobs, &mut reordered, width, seed);
                score(&reordered, false)
            })
            .collect();
        println!("Synthetic reorderings: {width} min. Rule | bill min..max | gap % min..max");
        for (arm, name) in NAMES.iter().enumerate() {
            let bills = trials.iter().map(|g| g.bills[arm]);
            let gaps = trials.iter().map(|g| g.gap(arm));
            println!(
                "{name} | {}..{} | {:+.2}..{:+.2}",
                bills.clone().min().unwrap(),
                bills.max().unwrap(),
                gaps.clone().fold(f64::INFINITY, f64::min),
                gaps.fold(f64::NEG_INFINITY, f64::max)
            );
        }
        contrast(&base, &trials, FIXED + i + 1, FIXED + i);
        if width == DAY {
            contrast(&base, &trials, CHOSEN, FROZEN);
        }
    }
}

#[test]
#[ignore = "requires the prepared Google recording"]
fn first_staffing_change_from_order() {
    use super::{plans::requests, ranking::scored};
    use crate::{Change, Minute};

    const BLOCK: usize = 240;
    const WARMUP: u64 = 3;
    const PRICE: u64 = 4;
    let plan = |week: &Week| -> Vec<Change> {
        let choices = requests(week, BLOCK, BLOCK, PRICE).filter(|&(at, _)| at >= DAY);
        std::iter::once((0, STATIONS[START]))
            .chain(choices)
            .collect()
    };
    let total = |line: &[Minute]| line[DAY..].iter().map(|m| m.cost(PRICE)).sum::<u128>();

    // Reconstruct one order from each completed histogram. Do not feed
    // this artificial order to the acting pool, even during warm-up.
    let recorded = crate::google_minutes().unwrap();
    let mut sorted = recorded.clone();
    for block in sorted.chunks_exact_mut(BLOCK) {
        block.sort_unstable();
    }
    let mut jobs = vec![0; recorded.len()];
    shuffled(&sorted, &mut jobs, BLOCK, 0);
    let counts = plan(&Week::new(WARMUP, &jobs, &[]));
    let mut wins = [0; 2];
    for seed in 0..=SEEDS {
        if seed == 0 {
            jobs.copy_from_slice(&recorded);
        } else {
            shuffled(&recorded, &mut jobs, BLOCK, seed);
        }
        for (block, expected) in jobs.chunks_exact(BLOCK).zip(sorted.chunks_exact(BLOCK)) {
            let mut actual = [0; BLOCK];
            actual.copy_from_slice(block);
            actual.sort_unstable();
            assert_eq!(actual, expected);
        }

        let week = Week::new(WARMUP, &jobs, &[]);
        let ordered = plan(&week);
        let a = week.run(&counts);
        let b = week.run(&ordered);
        let first = a
            .iter()
            .zip(&b)
            .position(|(x, y)| x.size != y.size)
            .unwrap();
        assert_eq!(a[..first], b[..first]);
        let block = |t| counts.partition_point(|&(at, _)| at <= t) - 1;
        let frozen = scored(&week, PRICE, &mut 0, |_| STATIONS[START]);
        // Change only this action. Resume the original targets, not the
        // original workers. Keep the last target until this queue drains.
        let once = scored(&week, PRICE, &mut 0, |t| {
            if t == first {
                ordered[block(t)].1
            } else {
                counts[block(t)].1
            }
        });
        let bills = [frozen, total(&a), total(&b)];
        let immediate = [a[first].cost(PRICE), b[first].cost(PRICE)];
        let delta = once as i128 - bills[1] as i128;
        let input = if seed == 0 { "recorded" } else { "shuffled" };
        println!("{input} {seed}: {bills:?}, first {first}, minute {immediate:?}, once {delta:+}");
        if seed == 0 {
            assert_eq!(bills, [248_197, 238_449, 236_612]);
            let change = counts.iter().zip(&ordered).find(|(x, y)| x != y).unwrap();
            assert_eq!(change, (&(2880, 20), &(2880, 24)));
            assert_eq!((first, a[first - 1].size, jobs[first]), (2907, 27, 10));
            assert_eq!((a[first].size, b[first].size), (25, 27));
            assert_eq!((immediate, delta), ([33, 27], 6));
        } else {
            wins[0] += usize::from(once < bills[1]);
            wins[1] += usize::from(bills[2] < bills[1]);
            assert_ne!(once, bills[1]);
            assert_ne!(bills[2], bills[1]);
        }
    }
    assert_eq!(wins, [4, 8]);
}

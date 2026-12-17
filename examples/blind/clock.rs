//! Blind settings from the fixed-clock, 240-minute-lookback pool replay.
#[allow(dead_code)]
#[path = "../restraint/carried.rs"]
mod carried;
#[allow(dead_code)]
#[path = "../follow/plant.rs"]
mod plant;
#[allow(dead_code)]
#[path = "../classes/pool.rs"]
mod pool;
#[allow(dead_code)]
#[path = "../redivide/rules.rs"]
mod rules;
#[allow(dead_code)]
#[path = "../hunt/shop.rs"]
mod shop;

use super::Pick;
use carried::{Did, Pool, cost};
use plant::{Follow, Size};

const SPARES: [u64; 5] = [7, 10, 15, 20, 24];
const GAPS: [usize; 5] = [1, 5, 15, 60, 240];
const MEMORY: usize = 240;

fn minute(pool: &mut Pool, spare: u64, warm: u64, now: usize, jobs: u64, did: &mut Did) {
    let band = Size::Follow(Follow {
        slack: spare,
        ..Follow::at(2)
    });
    pool.minute(band, warm, now as u64, jobs, did);
}

pub(super) fn picks(jobs: &[u64]) -> [Pick; 2] {
    let new = |title, counts: &str, names| Pick {
        title,
        counts: counts.into(),
        names,
        cases: Vec::new(),
        cost: Vec::new(),
        ideal: None,
        unit: 1,
        work: None,
        list: true,
    };
    let mut launch = new(
        "9. Which spare setting to start on",
        "Recorded week: start with the chosen allowance; first review at minute 240, then every 240. Each review uses only the preceding 240 minutes. Same initially empty pool, warm-up, move price, drain and service across all arms.",
        SPARES.iter().map(ToString::to_string).collect(),
    );
    let mut spacing = new(
        "10. How many minutes between reviews",
        "Recorded week: all start at 15 spare with a 240-minute scoring window. Review at positive multiples of the chosen gap. No polling fee or forced release. All jobs must finish.",
        GAPS.iter().map(ToString::to_string).collect(),
    );
    for warm in [0, 1, 3, 10] {
        let mut pools: [Pool; 5] = Default::default();
        let mut cumulative = [Did::default(); 5];
        let mut history = Vec::with_capacity(jobs.len() + 1);
        history.push(cumulative);
        for (now, &arrivals) in jobs.iter().enumerate() {
            for (i, &spare) in SPARES.iter().enumerate() {
                minute(
                    &mut pools[i],
                    spare,
                    warm,
                    now,
                    arrivals,
                    &mut cumulative[i],
                );
            }
            history.push(cumulative);
        }
        for price in [0, 1, 4, 16] {
            let bill = |mut spare, gap: usize| {
                let (mut pool, mut did) = (Pool::default(), Did::default());
                for (now, &arrivals) in jobs.iter().enumerate() {
                    if now != 0 && now % gap == 0 {
                        let start = now.saturating_sub(MEMORY);
                        let score = |&i: &usize| {
                            cost(history[now][i], price) - cost(history[start][i], price)
                        };
                        spare = SPARES[(0..SPARES.len()).min_by_key(score).unwrap()];
                    }
                    minute(&mut pool, spare, warm, now, arrivals, &mut did);
                }
                let mut now = jobs.len();
                while pool.waiting != 0 {
                    minute(&mut pool, spare, warm, now, 0, &mut did);
                    now += 1;
                }
                cost(did, price)
            };
            let name = format!("warm {warm}, move {price}");
            launch.cases.push(name.clone());
            spacing.cases.push(name);
            launch.cost.push(SPARES.map(|s| bill(s, MEMORY)).to_vec());
            spacing.cost.push(GAPS.map(|g| bill(15, g)).to_vec());
        }
    }
    [launch, spacing]
}

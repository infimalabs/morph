//! Score settings against the pool that would actually inherit them.
use super::{BASE, Did, MEMORY, Pool, STATIONS, backoff_gap, band};
use crate::Size;
use crate::trials::daily::StationBook;
use std::collections::HashMap;
use std::path::Path;

const TRAIN: usize = 3;
const FORECAST: usize = 3;
const MAX_ROWS: usize = 10;
const MAX_ARRIVALS: u64 = 64;
const WAIT_PRICE: u128 = 3;
const MODEL_FEE: u128 = 1;
const REVIEW_FEE: u128 = 1;

struct Workload {
    label: &'static str,
    jobs: [u64; 8],
}

const WORKLOADS: [Workload; 5] = [
    Workload {
        label: "steady",
        jobs: [16; 8],
    },
    Workload {
        label: "surge",
        jobs: [16, 16, 16, 48, 48, 48, 48, 48],
    },
    Workload {
        label: "return",
        jobs: [16, 16, 16, 48, 48, 16, 16, 16],
    },
    Workload {
        label: "quiet",
        jobs: [0; 8],
    },
    Workload {
        label: "release",
        jobs: [64, 0, 0, 0, 0, 24, 0, 0],
    },
];

#[derive(Clone, Copy)]
struct Tariff {
    warm: u64,
    moving: u64,
}

impl Tariff {
    fn service(self, did: Did) -> u128 {
        did.paid + WAIT_PRICE * did.waited + u128::from(self.moving) * did.moved()
    }
}

// Finish queued jobs with the last allowed band, then really stop all held
// workers (including pending starts). Price this obligation in every rollout.
fn finish(pool: &mut Pool, spare: u64, tariff: Tariff, mut now: usize, did: &mut Did) -> usize {
    let start = now;
    while pool.waiting != 0 {
        pool.minute(band(spare), tariff.warm, now as u64, 0, did);
        now += 1;
    }
    pool.minute(Size::Fixed(0), tariff.warm, now as u64, 0, did);
    now - start + 1
}

#[derive(Clone)]
struct Entry {
    pool: Pool,
    spare: u64,
    now: usize,
    last: u64,
    due: usize,
    gap: usize,
}

impl Entry {
    fn after_prefix(prefix: &[u64], tariff: Tariff) -> Self {
        let mut entry = Self {
            pool: Pool::default(),
            spare: BASE.slack,
            now: 0,
            last: 0,
            due: prefix.len(),
            gap: 1,
        };
        for &arrivals in prefix {
            entry.advance(arrivals, tariff, &mut Did::default());
        }
        entry
    }

    fn advance(&mut self, arrivals: u64, tariff: Tariff, did: &mut Did) -> u64 {
        self.pool.minute(
            band(self.spare),
            tariff.warm,
            self.now as u64,
            arrivals,
            did,
        );
        self.last = arrivals;
        self.now += 1;
        // FIFO: only service beyond the opening backlog is same-minute.
        arrivals.saturating_sub(self.pool.waiting)
    }

    fn review(&mut self, spare: u64) {
        self.gap = backoff_gap(self.gap, spare != self.spare);
        self.spare = spare;
        self.due = self.now + self.gap;
    }

    fn physical_choice(&self, tariff: Tariff) -> (u64, usize) {
        let mut scratch = Pool::default();
        let mut best = (u128::MAX, false, self.spare);
        let mut minutes = 0;
        for spare in STATIONS {
            scratch.clone_from(&self.pool);
            let mut did = Did::default();
            for now in self.now..self.now + FORECAST {
                scratch.minute(band(spare), tariff.warm, now as u64, self.last, &mut did);
            }
            minutes +=
                FORECAST + finish(&mut scratch, spare, tariff, self.now + FORECAST, &mut did);
            best = best.min((tariff.service(did), spare != self.spare, spare));
        }
        (best.2, minutes)
    }
}

#[derive(Clone, Copy)]
enum Choice {
    Hold,
    Trained,
    Shadow,
    Physical,
}

impl Choice {
    const ALL: [Self; 4] = [Self::Hold, Self::Trained, Self::Shadow, Self::Physical];

    fn label(self) -> &'static str {
        match self {
            Self::Hold => "hold",
            Self::Trained => "trained",
            Self::Shadow => "backoff",
            Self::Physical => "physical",
        }
    }
}

#[derive(Default)]
struct Bill {
    did: Did,
    timely: u64,
    reviews: usize,
    maintenance: usize,
    first: Option<(usize, u64)>,
}

impl Bill {
    fn total(&self, tariff: Tariff) -> u128 {
        tariff.service(self.did)
            + self.maintenance as u128 * MODEL_FEE
            + self.reviews as u128 * REVIEW_FEE
    }
}

fn train(prefix: &[u64], tariff: Tariff, bill: &mut Bill) -> u64 {
    STATIONS
        .into_iter()
        .min_by_key(|&spare| {
            let mut pool = Pool::default();
            let mut did = Did::default();
            for (t, &jobs) in prefix.iter().enumerate() {
                pool.minute(band(spare), tariff.warm, t as u64, jobs, &mut did);
            }
            bill.maintenance +=
                prefix.len() + finish(&mut pool, spare, tariff, prefix.len(), &mut did);
            tariff.service(did)
        })
        .unwrap()
}

fn play(jobs: &[u64], tariff: Tariff, choice: Choice, mut entry: Entry) -> Bill {
    let opening = entry.pool.held;
    let (prefix, suffix) = jobs.split_at(entry.now);
    let mut bill = Bill::default();
    let mut shadow = matches!(choice, Choice::Shadow).then(|| {
        let mut book = StationBook::new(prefix.len() + suffix.len());
        for &jobs in prefix {
            book.record(tariff.warm, jobs);
        }
        bill.maintenance += prefix.len() * STATIONS.len();
        book
    });
    if matches!(choice, Choice::Trained) {
        entry.spare = train(prefix, tariff, &mut bill);
    }
    for &arrivals in suffix {
        if entry.now == entry.due {
            let pick = match choice {
                Choice::Hold | Choice::Trained => None,
                Choice::Shadow => Some(shadow.as_ref().unwrap().pick(
                    MEMORY,
                    WAIT_PRICE,
                    tariff.moving,
                )),
                Choice::Physical => {
                    let (spare, minutes) = entry.physical_choice(tariff);
                    bill.maintenance += minutes;
                    Some(spare)
                }
            };
            if let Some(spare) = pick {
                bill.reviews += 1;
                bill.first.get_or_insert((entry.now, spare));
                entry.review(spare);
            }
        }
        bill.timely += entry.advance(arrivals, tariff, &mut bill.did);
        if let Some(shadow) = &mut shadow {
            shadow.record(tariff.warm, arrivals);
            bill.maintenance += STATIONS.len();
        }
    }
    finish(
        &mut entry.pool,
        entry.spare,
        tariff,
        entry.now,
        &mut bill.did,
    );
    assert_eq!(bill.did.stopped, u128::from(opening) + bill.did.started);
    bill
}

// A perfect-information scorer. Minute is implicit in the layer. Pool's
// key includes waiting work, ready crew and the ordered due-date cohorts.
fn offline(suffix: &[u64], tariff: Tariff, entry: Entry) -> u128 {
    let mut frontier = HashMap::from([((entry.pool, entry.spare), 0)]);
    for (t, &jobs) in suffix.iter().enumerate() {
        let mut next = HashMap::<_, u128>::new();
        for ((pool, _), prior) in frontier {
            for spare in STATIONS {
                let mut pool = pool.clone();
                let mut did = Did::default();
                pool.minute(
                    band(spare),
                    tariff.warm,
                    (entry.now + t) as u64,
                    jobs,
                    &mut did,
                );
                let total = prior + tariff.service(did);
                next.entry((pool, spare))
                    .and_modify(|bill| *bill = (*bill).min(total))
                    .or_insert(total);
            }
        }
        frontier = next;
    }
    frontier
        .into_iter()
        .map(|((mut pool, spare), prior)| {
            let mut did = Did::default();
            finish(&mut pool, spare, tariff, entry.now + suffix.len(), &mut did);
            prior + tariff.service(did)
        })
        .min()
        .unwrap()
}

fn compare(label: &str, jobs: &[u64], tariff: Tariff) -> [u128; 4] {
    let entry = Entry::after_prefix(&jobs[..TRAIN], tariff);
    let due = jobs[TRAIN..].iter().sum::<u64>();
    let oracle = offline(&jobs[TRAIN..], tariff, entry.clone());
    Choice::ALL.map(|choice| {
        let bill = play(jobs, tariff, choice, entry.clone());
        let d = bill.did;
        let total = bill.total(tariff);
        println!(
            "{label} {} {} {} {} {} {} {} {} {} {} {} {oracle} {:?}",
            tariff.warm,
            tariff.moving,
            choice.label(),
            d.paid,
            d.waited,
            d.started,
            d.stopped,
            bill.maintenance,
            bill.reviews,
            due - bill.timely,
            total,
            bill.first
        );
        total
    })
}

pub(crate) fn print(path: Option<&Path>) -> Result<(), String> {
    let file = path.map(crate::read_counts).transpose()?;
    if let Some(rows) = &file
        && (!(TRAIN + 1..=MAX_ROWS).contains(&rows.len()) || rows.iter().any(|&n| n > MAX_ARRIVALS))
    {
        return Err(format!(
            "expected {}..={MAX_ROWS} rows of at most {MAX_ARRIVALS} arrivals",
            TRAIN + 1
        ));
    }
    println!(
        "trace warm move policy worker-minutes job-minutes starts stops model-minutes reviews late-jobs total oracle-service first-review"
    );
    for tariff in [Tariff { warm: 0, moving: 0 }, Tariff { warm: 2, moving: 4 }] {
        if let Some(jobs) = &file {
            compare("file", jobs, tariff);
        } else {
            let mut worst = [0; 4];
            for workload in &WORKLOADS {
                for (slot, total) in
                    worst
                        .iter_mut()
                        .zip(compare(workload.label, &workload.jobs, tariff))
                {
                    *slot = (*slot).max(total);
                }
            }
            println!("worst episode total (hold, trained, backoff, physical): {worst:?}");
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "clock_retune_test.rs"]
mod tests;

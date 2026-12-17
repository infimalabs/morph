//! Compare worker-pool settings without replacing the pool.
//!
//! ```sh
//! cargo run --release --example flux
//! ```

#[allow(dead_code)]
#[path = "restraint/carried.rs"]
mod carried;
#[path = "flux/command.rs"]
mod command;
#[allow(dead_code)]
#[path = "follow/plant.rs"]
mod plant;
#[allow(dead_code)]
#[path = "classes/pool.rs"]
mod pool;
#[cfg(test)]
#[path = "flux/retained_bins.rs"]
mod retained_bins;
#[allow(dead_code)]
#[path = "redivide/rules.rs"]
mod rules;
#[allow(dead_code)]
#[path = "hunt/shop.rs"]
mod shop;
#[path = "flux/soaked_branches.rs"]
mod soaked_branches;
#[cfg(test)]
#[path = "flux/tests.rs"]
mod tests;
#[allow(dead_code)]
#[path = "day_ahead/week.rs"]
mod week;

#[path = "flux/mod.rs"]
mod trials;
use carried::{Did, Pool};
use plant::{Follow, Size};
use trials::throttle::band;
use week::DAY;

/// Minutes a new worker takes to become ready.
const WARM: [u64; 4] = [0, 1, 3, 10];
/// Minutes in which every band here would clear the jobs waiting.
const HORIZON: u64 = 2;
/// The fewest and the most spare workers a band here keeps; every whole
/// number from one to the other is held for the week.
const LEAST: u64 = 7;
const MOST: u64 = 24;
/// Prices of one worker started or stopped, in worker-minutes.
const MOVES: [u64; 4] = [0, 1, 4, 16];

/// One minute of a run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Minute {
    /// The pool's size.
    size: u64,
    /// Jobs left waiting when the minute ended.
    waiting: u64,
    /// Workers started or stopped.
    moved: u64,
}

/// Integer price numerators; a common denominator does not affect a choice.
#[derive(Clone, Copy)]
struct Tariff {
    paid: u64,
    waited: u64,
    moved: u64,
}

impl From<u64> for Tariff {
    fn from(moved: u64) -> Self {
        Self {
            paid: 1,
            waited: 1,
            moved,
        }
    }
}

impl Minute {
    fn cost(self, tariff: impl Into<Tariff>) -> u128 {
        let p = tariff.into();
        u128::from(p.paid) * u128::from(self.size)
            + u128::from(p.waited) * u128::from(self.waiting)
            + u128::from(p.moved) * u128::from(self.moved)
    }
}

/// One minute of `pool` under the band of `spare`.
fn step(pool: &mut Pool, spare: u64, warm: u64, now: usize, jobs: u64) -> Minute {
    let moved = pool.minute(band(spare), warm, now as u64, jobs, &mut Did::default());
    Minute {
        size: pool.held,
        waiting: pool.waiting,
        moved,
    }
}

/// From this minute on the pool keeps this many spare workers.
type Change = (usize, u64);

/// What a plan of changes added above the stitched baseline: at every
/// minute, that minute of the run that held the band then in force for the
/// whole stream.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Price {
    /// Worker-minutes paid above the baseline.
    paid: i128,
    /// Job-minutes waited above it.
    waited: i128,
    /// Workers started or stopped above it.
    moved: i128,
    /// Minutes from the last change through the last observed unequal
    /// (size, waiting, moved) tuple; zero if no such minute was observed.
    felt: usize,
    /// Whether the run ended before they agreed.
    open: bool,
}

impl Price {
    /// The price in worker-minutes with each worker moved at `moving`.
    fn at(self, moving: u64) -> i128 {
        self.paid + self.waited + i128::from(moving) * self.moved
    }

    fn add(&mut self, mine: Minute, base: Minute) {
        self.paid += i128::from(mine.size) - i128::from(base.size);
        self.waited += i128::from(mine.waiting) - i128::from(base.waiting);
        self.moved += i128::from(mine.moved) - i128::from(base.moved);
    }
}

/// A band held for a whole stream.
struct Held {
    /// Every minute until no job is left.
    line: Vec<Minute>,
    /// The pool as it stood before each of the minutes asked for.
    pools: Vec<Pool>,
}

/// One stream at one warm-up: every band from LEAST to MOST spare held
/// throughout, and the pool each had before each minute of `times`.
struct Week<'a> {
    warm: u64,
    jobs: &'a [u64],
    /// Minutes a change may begin at, rising.
    times: &'a [usize],
    bands: Vec<Held>,
}

impl<'a> Week<'a> {
    fn new(warm: u64, jobs: &'a [u64], times: &'a [usize]) -> Self {
        let held = |spare| {
            let (mut pool, mut asked) = (Pool::default(), times.iter().peekable());
            let mut held = Held {
                line: Vec::with_capacity(jobs.len()),
                pools: Vec::with_capacity(times.len()),
            };
            for now in 0.. {
                if asked.next_if_eq(&&now).is_some() {
                    held.pools.push(pool.clone());
                }
                let arriving = jobs.get(now).copied();
                if arriving.is_none() && pool.waiting == 0 {
                    break;
                }
                let minute = step(&mut pool, spare, warm, now, arriving.unwrap_or(0));
                held.line.push(minute);
            }
            held
        };
        Week {
            warm,
            jobs,
            times,
            bands: (LEAST..=MOST).map(held).collect(),
        }
    }

    fn held(&self, spare: u64) -> &Held {
        &self.bands[(spare - LEAST) as usize]
    }

    /// The minutes of the band held throughout.
    fn line(&self, spare: u64) -> &[Minute] {
        &self.held(spare).line
    }

    /// What the band held throughout cost in `len` minutes from `from`.
    fn span(&self, spare: u64, from: usize, len: usize, moving: impl Into<Tariff> + Copy) -> u128 {
        let minutes = self.line(spare).iter().skip(from).take(len);
        minutes.map(|minute| minute.cost(moving)).sum()
    }

    /// Every minute of a pool that starts empty and follows `plan`, whose
    /// first change is at minute zero, until no job is left.
    fn run(&self, plan: &[Change]) -> Vec<Minute> {
        let (mut pool, mut changes) = (Pool::default(), plan.iter().peekable());
        let (mut spare, mut line) = (LEAST, Vec::with_capacity(self.jobs.len()));
        for now in 0.. {
            while let Some(&(_, to)) = changes.next_if(|&&(at, _)| at <= now) {
                spare = to;
            }
            let arriving = self.jobs.get(now).copied();
            if arriving.is_none() && pool.waiting == 0 {
                break;
            }
            line.push(step(
                &mut pool,
                spare,
                self.warm,
                now,
                arriving.unwrap_or(0),
            ));
        }
        line
    }

    /// The price of `plan` for a pool that held `from` until the plan's
    /// first change. The pool is carried from that minute. After the last
    /// change the sum stops once the pool's minutes have equalled the
    /// baseline's for one more minute than the warm-up: the two then hold
    /// the same workers, ready and warming, and the same jobs, so they run
    /// alike from there and nothing more is added.
    fn price(&self, from: u64, plan: &[Change]) -> Price {
        let mut price = Price::default();
        let (Some(&(start, first)), Some(&(last, _))) = (plan.first(), plan.last()) else {
            return price;
        };
        let asked = self.times.binary_search(&start);
        let mut pool = self.held(from).pools[asked.expect("a minute asked for")].clone();
        let (mut spare, mut changes) = (first, plan.iter().peekable());
        // Minutes in a row, ending now, that equalled the baseline's.
        let mut alike = 0;
        for now in start.. {
            while let Some(&(_, to)) = changes.next_if(|&&(at, _)| at <= now) {
                spare = to;
            }
            let base = self.line(spare).get(now).copied();
            let arriving = self.jobs.get(now).copied();
            let live = arriving.is_some() || pool.waiting > 0;
            if !live && base.is_none() {
                price.open = true;
                break;
            }
            let mine = if live {
                step(&mut pool, spare, self.warm, now, arriving.unwrap_or(0))
            } else {
                Minute::default()
            };
            price.add(mine, base.unwrap_or_default());
            if now >= last && mine != base.unwrap_or_default() {
                price.felt = now - last + 1;
            }
            alike = if now >= last && live && base == Some(mine) {
                alike + 1
            } else {
                0
            };
            if alike > self.warm as usize {
                break;
            }
        }
        price
    }
}

/// `part` as a percent of `whole`, for display.
fn percent(part: i128, whole: u128) -> f64 {
    part as f64 * 100.0 / whole as f64
}

/// Each hour of days 2 to `last`, as a minute of the stream.
fn hours(last: usize) -> impl Iterator<Item = usize> {
    (1..last).flat_map(|day| (0..24).map(move |hour| day * DAY + hour * 60))
}

fn google_minutes() -> Result<Vec<u64>, String> {
    trials::recording::trace(|row| row.into_iter().sum()).map_err(|error| error.to_string())
}

fn read_counts(path: &std::path::Path) -> Result<Vec<u64>, String> {
    std::fs::read_to_string(path)
        .map_err(|error| error.to_string())
        .and_then(|text| trials::unattended::parse(&text))
        .and_then(|jobs| {
            jobs.iter()
                .copied()
                .try_fold(0u64, u64::checked_add)
                .map(|_| jobs)
                .ok_or_else(|| "total arrivals exceed u64 capacity".into())
        })
        .map_err(|error| format!("{}: {error}", path.display()))
}

fn main() {
    if let Err(error) = command::run(std::env::args_os().skip(1)) {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn changes(jobs: &[u64]) {
    let mut times: Vec<usize> = trials::once::times()
        .chain(trials::parts::times())
        .collect();
    times.sort_unstable();
    times.dedup();
    let weeks: Vec<Week> = std::thread::scope(|scope| {
        let times = &times;
        let runs = WARM.map(|warm| scope.spawn(move || Week::new(warm, jobs, times)));
        runs.into_iter()
            .map(|run| run.join().expect("a week replayed"))
            .collect()
    });
    let total: u64 = jobs.iter().sum();
    println!("What a change of setting costs when it is made midway, taken back, split");
    println!("into steps or never stops");
    println!();
    println!(
        "The need is a recorded week: {total} jobs in {} minutes, taken as one stream.",
        jobs.len()
    );
    println!("One pool is carried throughout. A worker finishes one job a minute, a new");
    println!("worker is ready after the warm-up, and the pool is counted until no job is");
    println!("left. Every setting is a band at one horizon: the pool stays from the");
    println!("workers that would clear the jobs waiting in {HORIZON} minutes to a stated number");
    println!("of spare workers more. A change of setting changes that number while the");
    println!("pool runs. Warm-ups 0, 1, 3 and 10 minutes; a worker started or stopped");
    println!("priced at 0, 1, 4 and 16 worker-minutes.");
    println!();
    println!("The price of a plan of changes is its cost above the stitched baseline: at");
    println!("each minute, that minute's cost in the run that held the band then in");
    println!("force for the whole week. Cost is workers paid plus jobs left waiting plus");
    println!("workers moved at the price. A plan that never changes has price 0. A");
    println!("change is felt through the last minute in which its pool's size, jobs");
    println!("waiting or workers moved differ from the pool's that held the entered band");
    println!("all week. Once the two have been alike for one minute more than the");
    println!("warm-up they hold the same workers, ready and warming, and run alike from");
    println!("there, so the sum stops. A negative price is a saving.");
    trials::once::print(&weeks);
    trials::parts::print(&weeks);
    trials::always::print(&weeks);
}

//! Measure the selectors on the readings their own commands produced.
use super::super::{cpu_us, throttle::station};
use super::{DAY, Daily, Did, FIRST, Lookback, MOVES, Pool, STATIONS, WARM, WIDE, recorded};
use crate::{Size, carried::cost};
use std::{cmp::Ordering, hint::black_box};

// Both capture and playback call the service replay's selectors. Only Daily
// asks for an opening snapshot, and only when the previous day is complete.
trait Selector {
    fn fresh(menu: &[u64], warm: u64) -> Self;
    fn reserve<'a>(
        &mut self,
        menu: &[u64],
        previous: Option<u64>,
        opening: impl FnOnce() -> &'a Pool,
        warm: u64,
        price: u64,
    ) -> u64;
}

impl Selector for Lookback {
    fn fresh(menu: &[u64], warm: u64) -> Self {
        Self::new(menu, warm)
    }

    fn reserve<'a>(
        &mut self,
        menu: &[u64],
        previous: Option<u64>,
        _: impl FnOnce() -> &'a Pool,
        warm: u64,
        price: u64,
    ) -> u64 {
        self.choose(menu, previous, warm, price)
    }
}

impl Selector for Daily {
    fn fresh(_: &[u64], warm: u64) -> Self {
        Self::new(warm)
    }

    fn reserve<'a>(
        &mut self,
        menu: &[u64],
        previous: Option<u64>,
        opening: impl FnOnce() -> &'a Pool,
        warm: u64,
        price: u64,
    ) -> u64 {
        self.choose(menu, previous, opening, warm, price)
    }
}

struct Frame {
    previous: Option<u64>,
    held: u64,
    waiting: u64,
}

struct Tape {
    warm: u64,
    price: u64,
    frames: Vec<Frame>,
    openings: Vec<Pool>,
    service: u128,
}

impl Tape {
    fn verified<P: Selector>(jobs: &[u64], menu: &[u64], warm: u64, price: u64) -> Self {
        let mut tape = Self {
            warm,
            price,
            frames: Vec::with_capacity(jobs.len()),
            openings: Vec::new(),
            service: 0,
        };
        let mut reference = Vec::with_capacity(jobs.len());
        let mut policy = P::fresh(menu, warm);
        let bills = recorded(
            jobs,
            warm,
            |now, previous, pool| {
                tape.frames.push(Frame {
                    previous,
                    held: pool.held,
                    waiting: pool.waiting + jobs.get(now).copied().unwrap_or(0),
                });
                policy.reserve(
                    menu,
                    previous,
                    || {
                        tape.openings.push(pool.clone());
                        pool
                    },
                    warm,
                    price,
                )
            },
            |count| reference.push(count),
        );
        let mut pool = Pool::with_warmup(warm as usize);
        let mut replayed = [Did::default(); 2];
        tape.commands::<P>(menu, |now, count| {
            assert_eq!(
                count, reference[now],
                "command at {now}, warm {warm}, price {price}"
            );
            pool.minute(
                Size::Fixed(count),
                warm,
                now as u64,
                jobs.get(now).copied().unwrap_or(0),
                &mut replayed[usize::from(now >= DAY)],
            );
        });
        assert_eq!(
            (replayed[0], replayed[1]),
            bills,
            "day one / day two through drain"
        );
        tape.service = cost(bills.1, price.into());
        tape
    }

    fn commands<P: Selector>(&self, menu: &[u64], mut issue: impl FnMut(usize, u64)) {
        let mut policy = P::fresh(menu, self.warm);
        let mut openings = self.openings.iter();
        for (now, f) in self.frames.iter().enumerate() {
            let spare = policy.reserve(
                menu,
                f.previous,
                || openings.next().unwrap(),
                self.warm,
                self.price,
            );
            issue(
                now,
                station(if now < DAY { FIRST } else { spare }, f.held, f.waiting),
            );
        }
    }
}

fn batch<P: Selector>(tapes: &[Tape], menu: &[u64]) -> Option<i64> {
    let start = cpu_us()?;
    for tape in tapes {
        tape.commands::<P>(menu, |_, count| {
            black_box(count);
        });
    }
    i64::try_from(cpu_us()?.checked_sub(start)?).ok()
}

#[derive(Debug, PartialEq)]
enum Choice {
    Tie,
    Cheaper(&'static str),
    Crossing {
        below: &'static str,
        above: &'static str,
        micros: f64,
    },
}

// For a positive host price p in CPU microseconds per worker-minute,
// lookback minus daily costs p * service_difference + cpu_difference.
fn choice(service_difference: i128, cpu_difference: i64) -> Choice {
    use Ordering::{Equal, Greater, Less};
    match (service_difference.cmp(&0), cpu_difference.cmp(&0)) {
        (Equal, Equal) => Choice::Tie,
        (Less, Less | Equal) | (Equal, Less) => Choice::Cheaper("lookback"),
        (Greater, Greater | Equal) | (Equal, Greater) => Choice::Cheaper("daily"),
        (a, _) => {
            let (below, above) = if a == Less {
                ("daily", "lookback")
            } else {
                ("lookback", "daily")
            };
            Choice::Crossing {
                below,
                above,
                micros: cpu_difference.unsigned_abs() as f64
                    / service_difference.unsigned_abs() as f64,
            }
        }
    }
}

fn compare(trace: &str, jobs: &[u64], name: &str, menu: &[u64]) -> Option<()> {
    let mut look = Vec::new();
    let mut daily = Vec::new();
    for warm in WARM {
        for price in MOVES {
            look.push(Tape::verified::<Lookback>(jobs, menu, warm, price));
            daily.push(Tape::verified::<Daily>(jobs, menu, warm, price));
        }
    }
    let total = |tapes: &[Tape]| {
        tapes
            .iter()
            .map(|t| i128::try_from(t.service).unwrap())
            .sum::<i128>()
    };
    let (a, b) = (total(&look), total(&daily));
    const PAIRS: usize = 8;
    let mut differences = [0; PAIRS];
    println!("{trace}, {name}: lookback service {a}, daily service {b} worker-minutes");
    for (i, difference) in differences.iter_mut().enumerate() {
        let l = || batch::<Lookback>(&look, menu);
        let d = || batch::<Daily>(&daily, menu);
        let (first, second) = if i % 2 == 0 {
            (l()?, d()?)
        } else {
            let daily_us = d()?;
            (l()?, daily_us)
        };
        *difference = first - second;
        println!(
            "  pair {}: lookback {first}, daily {second}, difference {difference} CPU us",
            i + 1
        );
    }
    differences.sort_unstable();
    // Keep both middle observations: twice the median is an integer.
    let twice_median = differences[PAIRS / 2 - 1] + differences[PAIRS / 2];
    println!(
        "  lookback minus daily CPU us: min {}, median {:.1}, max {}",
        differences[0],
        twice_median as f64 / 2.,
        differences[PAIRS - 1]
    );
    match choice(2 * (a - b), twice_median) {
        Choice::Tie => println!("  Equal cost at every positive worker-minute value."),
        Choice::Cheaper(winner) => {
            println!("  {winner} costs less at every positive worker-minute value.")
        }
        Choice::Crossing {
            below,
            above,
            micros,
        } => println!(
            "  Break-even {micros:.6} CPU us per worker-minute; {below} cheaper below, {above} above."
        ),
    }
    Some(())
}

pub(super) fn print(traces: &[(&str, &[u64])]) {
    println!(
        "Matched reserve decisions; process CPU on {} {}. Each batch covers all 16 cases.",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    if cpu_us().is_some() {
        for &(name, jobs) in traces {
            if compare(name, jobs, "five", &STATIONS).is_none()
                || compare(name, jobs, "0-24", &WIDE).is_none()
            {
                println!("Process CPU unavailable; no timing for the unfinished comparison.");
                return;
            }
        }
    } else {
        println!("Process CPU unavailable; no elapsed-time substitute.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn price_can_reverse_either_winner_or_leave_no_positive_crossing() {
        assert_eq!(
            choice(-4, 10),
            Choice::Crossing {
                below: "daily",
                above: "lookback",
                micros: 2.5
            }
        );
        assert_eq!(
            choice(4, -10),
            Choice::Crossing {
                below: "lookback",
                above: "daily",
                micros: 2.5
            }
        );
        for (service, cpu) in [(-4, -10), (-4, 0), (0, -10)] {
            assert_eq!(choice(service, cpu), Choice::Cheaper("lookback"));
            assert_eq!(choice(-service, -cpu), Choice::Cheaper("daily"));
        }
        assert_eq!(choice(0, 0), Choice::Tie);
    }
}

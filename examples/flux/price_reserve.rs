//! Change the menu that is ranked, not the prices used to rank it.
use super::super::live_rule::{Ladder, Measure, Menu, Span};
use super::{Changes, HORIZON, Host, PRICES, Prices, RECOMMENDED, SPAN};
use super::{arm, did, gap, on_hosts, paid, run, stream_sets};

const ARMS: [&str; 4] = ["current", "wait root", "wait + start root", "proportional"];

/// Squared factors on the RMS, including the unmodified arm. Restricted
/// to this trial's positive prices of holding and small whole numbers.
fn factors(p: Prices, start_time: usize) -> [(u32, u32); 4] {
    let t = HORIZON + start_time as u64;
    let h = p.held;
    let w = p.waited;
    [(1, 1), (w, h), (t * w + p.started, t * h), (w * w, h * h)].map(|(n, d)| {
        (
            u32::try_from(n).expect("trial numerator"),
            u32::try_from(d).expect("trial denominator"),
        )
    })
}

#[derive(Clone, Copy, Default)]
struct Bills {
    arms: [u64; 4],
    best: u64,
}

impl Bills {
    fn add(&mut self, other: Self) {
        for (sum, bill) in self.arms.iter_mut().zip(other.arms) {
            *sum += bill;
        }
        self.best += other.best;
    }
}

fn replay(jobs: &[u64], host: Host, delay: usize) -> [Bills; PRICES.len()] {
    let current = run(jobs, host, delay);
    std::array::from_fn(|at| {
        let p = PRICES[at].1;
        let scales = factors(p, host.ticks);
        let mut arms = [paid(p, current.told[at]); 4];
        for i in 1..4 {
            let (n, d) = scales[i];
            if let Some(j) = scales[..i].iter().position(|&(a, b)| n * b == d * a) {
                // Same prices, same effective menu: reuse the whole run, not an imagined state.
                arms[i] = arms[j];
            } else {
                let menu = Menu::Measured(
                    Measure::PricedRms(n, d),
                    Ladder::Proportions,
                    Span::Last(SPAN),
                );
                let decide = arm(
                    host.ticks as u64,
                    Some(Changes {
                        prices: p,
                        menu,
                        ..RECOMMENDED
                    }),
                )();
                arms[i] = paid(p, did(jobs, delay, host, decide));
            }
        }
        Bills {
            arms,
            best: current.best(p).0,
        }
    })
}

#[derive(Clone, Copy, Default)]
struct Test {
    cheaper: usize,
    saved: usize,
    lost: usize,
}

impl Test {
    fn record(&mut self, current: u64, other: u64) {
        let scaled = u128::from(other) * 100;
        self.cheaper += usize::from(other < current);
        self.saved += usize::from(scaled < u128::from(current) * 99);
        self.lost += usize::from(scaled > u128::from(current) * 101);
    }
}

pub(crate) fn print(classes: &[Vec<u64>]) {
    println!("Should the five reserve counts change when the caller states its prices?");
    println!(
        "All arms know h (per worker-tick), w (per waiting job-tick), s (per start begun). Scale the unrounded reserve by 1, sqrt(w/h), sqrt((w+s/t)/h), or w/h. Here t = {HORIZON} ticks to clear the queue + the host's stated startup ticks, not an observed job wait. Round once, nearest worker, halves up. No new caller setting."
    );
    println!(
        "Test fixed before scoring, for each challenger on 15 non-even set/price pairs: no bill more than 1% above current; at least 8 bills strictly more than 1% below. Exact integer bills decide. A tie with proportional does not establish a benefit from the square root."
    );
    println!(
        "Same streams, hosts, ages, grant, charged days, drain and three fully repriced hindsight alternatives as --live-prices. Each distinct menu runs its own closed loop; equal factors at the same prices use the identical trajectory."
    );
    println!(
        "set | prices (h,w,s) | menu | bill | change from current | gap to alternatives added | largest stream gap"
    );
    let mut tests = [Test::default(); 3];
    for (set, streams) in stream_sets(classes) {
        let mut totals = [Bills::default(); PRICES.len()];
        let mut worst = [[f64::NEG_INFINITY; 4]; PRICES.len()];
        for (_, jobs) in streams {
            let mut stream = [Bills::default(); PRICES.len()];
            for host in on_hosts(|h, d| replay(&jobs, h, d)) {
                for (sum, bill) in stream.iter_mut().zip(host) {
                    sum.add(bill);
                }
            }
            for (at, bill) in stream.into_iter().enumerate() {
                totals[at].add(bill);
                for (largest, arm) in worst[at].iter_mut().zip(bill.arms) {
                    *largest = largest.max(gap(arm, bill.best));
                }
            }
        }
        for (at, (name, p)) in PRICES.into_iter().enumerate() {
            let Bills { arms, best } = totals[at];
            let base = arms[0];
            for (i, bill) in arms.into_iter().enumerate() {
                if at != 0 && i != 0 {
                    tests[i - 1].record(base, bill);
                }
                println!(
                    "{set} | {name} ({},{},{}) | {} | {bill} | {:+} ({:+.2}%) | {:+.2}% | {:+.2}%",
                    p.held,
                    p.waited,
                    p.started,
                    ARMS[i],
                    i128::from(bill) - i128::from(base),
                    gap(bill, base),
                    gap(bill, best),
                    worst[at][i]
                );
            }
        }
    }
    println!("Over the 15 non-even pairs: menu | any saving | saving >1% | increase >1% | passes");
    for (name, test) in ARMS[1..].iter().zip(tests) {
        println!(
            "{name} | {} | {} | {} | {}",
            test.cheaper,
            test.saved,
            test.lost,
            if test.lost == 0 && test.saved >= 8 {
                "yes"
            } else {
                "no"
            }
        );
    }
}

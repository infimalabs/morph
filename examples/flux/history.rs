//! Reach the same size by different paths in the existing whole-worker actuator.
use crate::shop::Crew;

const WARM: u64 = 3;
const SIZES: [u64; 5] = [6, 8, 10, 12, 14];
const PATHS: [(&str, [u64; 4]); 3] = [
    ("grew late", [6, 6, 6, 10]),
    ("shrank", [14, 14, 14, 10]),
    ("grew early", [6, 6, 10, 10]),
];

#[derive(Clone, Copy, Default)]
struct Bill {
    rent: u64,
    wait: u64,
    moved: u64,
    left: u64,
}

impl Bill {
    fn cost(self, fee: u64) -> u64 {
        self.rent + 3 * self.wait + fee * self.moved
    }
}

// Reuse the actuator's cohort storage, not any workers from the previous arm.
fn enter(crew: &mut Crew, sizes: [u64; 4], start: u64) -> u64 {
    crew.hold(0, 0, 0);
    for tick in 0..start {
        let size = sizes.get(tick as usize).copied().unwrap_or(10);
        crew.hold(size, tick, tick + WARM);
    }
    crew.hold(10, start, start + WARM)
}

pub(crate) fn print() {
    println!("Ten workers on the roster. What did the last move leave behind?");
    println!(
        "Constructed two-tick service window, not measured arrivals. Start empty; command the four sizes at ticks 0..3 with no jobs. New hires mature after three ticks; newest workers leave first. Earlier costs are sunk."
    );
    println!(
        "Offer ten jobs on each scored tick. Commit to one of five sizes for both ticks. Bill = rent + 3 per queued job per tick + fee per worker moved. Show remaining jobs; no terminal drain, retirement or value for future readiness."
    );
    let mut crew = Crew::with_warmup(WARM as usize);
    for (control, start) in [("inherited", 4), ("matched", 6)] {
        println!(
            "\n{control}: start at tick {start}; hold the last size after tick 3 until then. Common starting queue 0."
        );
        for (name, path) in PATHS {
            let mut ready = 0;
            let bills = SIZES.map(|size| {
                ready = enter(&mut crew, path, start);
                let mut bill = Bill {
                    moved: size.abs_diff(10),
                    ..Bill::default()
                };
                for tick in start..start + 2 {
                    let serving = crew.hold(size, tick, tick + WARM);
                    bill.left = (bill.left + 10).saturating_sub(serving);
                    bill.rent += size;
                    bill.wait += bill.left;
                }
                bill
            });
            println!(
                "{name}: path {path:?}, size 10, ready {ready}. Candidate sizes {SIZES:?}; final queues {:?}.",
                bills.map(|b| b.left)
            );
            for fee in [0, 1, 2] {
                let costs = bills.map(|b| b.cost(fee));
                let least = costs.iter().copied().min().unwrap();
                print!("  {control}, {name}, fee {fee}: bills {costs:?}, least {least} at");
                for (size, cost) in SIZES.into_iter().zip(costs) {
                    if cost == least {
                        print!(" {size}");
                    }
                }
                println!();
            }
        }
    }
    println!(
        "Ready count alone misses when the next cohort matures. Once all ten are ready, the same prices and permitted commands give the same bills, regardless of direction of entry."
    );
}

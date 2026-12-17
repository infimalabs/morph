//! One local controller across delayed plants. All prices use tracking-error units.
use std::cmp::Ordering;

#[path = "revision/balance.rs"]
mod balance;
#[path = "six_parts/quantity.rs"]
mod quantity;
#[path = "feedback_population/revision.rs"]
mod revision;
#[path = "feedback_population/state.rs"]
mod state;

const TICKS: usize = 96;
const DELAYS: [usize; 4] = [0, 1, 4, 12];
const DIVISORS: [i32; 5] = [1, 2, 4, 8, 16];
const PRICES: [i64; 3] = [0, 1, 8];
const REVIEW: usize = 16;

#[derive(Clone, Copy, Debug)]
enum Load {
    Steady,
    Alternate(usize),
    Unreachable,
    Reversed,
}

const LOADS: [Load; 10] = [
    Load::Steady,
    Load::Alternate(48),
    Load::Alternate(24),
    Load::Alternate(16),
    Load::Alternate(8),
    Load::Alternate(4),
    Load::Alternate(2),
    Load::Alternate(1),
    Load::Unreachable,
    Load::Reversed,
];

#[derive(Clone, Copy, Debug)]
struct Plant {
    goal: i32,
    speed: i32,
    delay: usize,
    load: Load,
}

impl Plant {
    fn output(self, active: i32, t: usize) -> i32 {
        match self.load {
            Load::Steady => active,
            Load::Alternate(gap) if (t / gap).is_multiple_of(2) => active * 3 / 4,
            Load::Alternate(_) => active * 3 / 2,
            _ if t < TICKS / 2 => active,
            Load::Unreachable => active / 4,
            Load::Reversed => (2 * self.goal - active) * 3 / 4,
        }
    }

    fn service_after(self, active: i32, t: usize, previous: i32) -> i32 {
        previous + (self.output(active, t) - previous).clamp(-self.speed, self.speed)
    }

    fn observe(self, active: i32, t: usize, service: &mut i32, sensor: &mut [i32; 13]) -> i32 {
        *service = self.service_after(active, t, *service);
        sensor[t % sensor.len()] = *service;
        sensor[(t + sensor.len() - self.delay) % sensor.len()]
    }
}

fn population(offset: i32, mut visit: impl FnMut(usize, Plant)) {
    for (id, load) in LOADS.into_iter().enumerate() {
        for level in 1..=16 {
            let goal = 8 * level + offset;
            for divisor in [1, 3, 9, 27] {
                for delay in DELAYS {
                    visit(
                        id,
                        Plant {
                            goal,
                            speed: (goal / divisor).max(1),
                            delay,
                            load,
                        },
                    );
                }
            }
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Bill {
    error: i64,
    movement: i64,
    decisions: i64,
    retunes: i64,
}

impl Bill {
    fn cost(self, price: i64) -> i64 {
        self.error + price * self.movement + self.decisions + self.retunes
    }

    fn add(&mut self, other: Self) {
        self.error += other.error;
        self.movement += other.movement;
        self.decisions += other.decisions;
        self.retunes += other.retunes;
    }
}

#[derive(Clone, Copy)]
enum Rule {
    Hold,
    Fixed(usize),
    Local,
    Refit(usize),
}

#[derive(Clone, Copy)]
struct SignStep {
    step: i32,
    last: i32,
}

impl SignStep {
    fn next(&mut self, sign: i32, limit: i32) -> bool {
        let old = self.step;
        if self.last == sign {
            self.step = (2 * old).min(limit);
        } else if self.last != 0 {
            self.step = (old / 2).max(1);
        }
        self.last = sign;
        old != self.step
    }
}

// A separate, causal retuning alternative. Try a neighboring fixed divisor for a
// block. Reverse the search on a non-improving bill; never reset the plant.
struct Refit {
    index: usize,
    direction: isize,
    previous: Option<i64>,
}

impl Refit {
    fn choose(&mut self, bill: i64) {
        if self.previous.is_some_and(|past| bill >= past) {
            self.direction = -self.direction;
        }
        self.previous = Some(bill);
        let mut next = self.index as isize + self.direction;
        if !(0..DIVISORS.len() as isize).contains(&next) {
            self.direction = -self.direction;
            next = self.index as isize + self.direction;
        }
        self.index = next as usize;
    }
}

fn run(p: Plant, rule: Rule, price: i64) -> Bill {
    counted_run(p, rule, price).0
}

fn counted_run(p: Plant, rule: Rule, price: i64) -> (Bill, usize) {
    let mut changes = 0;
    let mut bill = Bill::default();
    let mut sign_step = SignStep { step: 1, last: 0 };
    let mut fit = Refit {
        index: if let Rule::Refit(i) = rule { i } else { 0 },
        direction: 1,
        previous: None,
    };
    let (mut active, mut service) = (p.goal, p.goal);
    let slew = p.goal.div_euclid(8).max(1);
    let mut sensor = [p.goal; 13]; // prehistory at target, delay at most 12
    let (mut eligible, mut block_cost) = (0, 0_i64);
    for t in 0..TICKS {
        let reading = p.observe(active, t, &mut service, &mut sensor);
        bill.error += i64::from((p.goal - service).abs());
        // Only completed, delivered samples enter refitting, never current hidden service.
        if matches!(rule, Rule::Refit(_)) {
            if t != 0 && t % REVIEW == 0 {
                fit.choose(block_cost);
                bill.decisions += 1;
                bill.retunes += 1;
                block_cost = 2; // one review decision and one change of divisor
            }
            block_cost += i64::from((p.goal - reading).abs());
        }
        if matches!(rule, Rule::Hold) || t < eligible || t + 1 == TICKS {
            continue;
        }
        bill.decisions += 1;
        if matches!(rule, Rule::Refit(_)) {
            block_cost += 1;
        }
        let sign = (p.goal - reading).signum();
        if sign == 0 {
            continue;
        }
        let step = match rule {
            Rule::Local => {
                bill.retunes += i64::from(sign_step.next(sign, slew));
                sign_step.step
            }
            Rule::Fixed(i) => (slew / DIVISORS[i]).max(1),
            Rule::Refit(_) => (slew / DIVISORS[fit.index]).max(1),
            Rule::Hold => unreachable!(),
        };
        let next = (active + sign * step).clamp(0, 2 * p.goal);
        assert!(next.abs_diff(active) <= slew as u32 && (0..=2 * p.goal).contains(&next));
        if active != next {
            changes += 1;
            let distance = i64::from(next.abs_diff(active));
            bill.movement += distance;
            if matches!(rule, Rule::Refit(_)) {
                block_cost += price * distance;
            }
            // The new command first affects service at t+1, visible at t+1+delay.
            eligible = t + 1 + p.delay;
            active = next;
        }
    }
    // Common teardown: after the service horizon return to the initial command,
    // using bounded steps. The unit-distance bill is independent of step grouping.
    bill.movement += i64::from(active.abs_diff(p.goal));
    (bill, changes)
}

fn best(bills: &[Bill; 5], price: i64) -> usize {
    (0..bills.len())
        .min_by_key(|&i| bills[i].cost(price))
        .unwrap()
}

#[derive(Default)]
struct Score {
    sums: [Bill; 5],
    against: [[usize; 3]; 4],
    worst: Option<(i64, Plant, i64, i64)>,
}

impl Score {
    fn record(&mut self, p: Plant, arms: [Bill; 5], price: i64) {
        let local = arms[0].cost(price);
        for (sum, arm) in self.sums.iter_mut().zip(arms) {
            sum.add(arm);
        }
        for (counts, other) in self.against.iter_mut().zip(&arms[1..]) {
            let index = match local.cmp(&other.cost(price)) {
                Ordering::Less => 0,
                Ordering::Equal => 1,
                Ordering::Greater => 2,
            };
            counts[index] += 1;
        }
        let fixed = arms[2].cost(price);
        if self.worst.is_none_or(|(gap, ..)| local - fixed > gap) {
            self.worst = Some((local - fixed, p, local, fixed));
        }
    }
}

fn main() {
    match std::env::args_os().nth(1).as_deref() {
        Some(mode) if mode == "--revision" => return revision::report(),
        Some(mode) if mode == "--state" => return state::report(),
        Some(mode) => {
            eprintln!("unknown feedback_population mode {mode:?}");
            std::process::exit(2);
        }
        None => {}
    }
    let mut training = [Bill::default(); 5];
    population(0, |_, p| {
        for (i, bill) in training.iter_mut().enumerate() {
            bill.add(run(p, Rule::Fixed(i), 0));
        }
    });
    let mut scores = PRICES.map(|_| Score::default());
    let mut groups = [[(Bill::default(), Bill::default()); LOADS.len()]; PRICES.len()];
    let picks = PRICES.map(|price| best(&training, price));
    population(4, |group, p| {
        let local = run(p, Rule::Local, 0);
        let held = run(p, Rule::Hold, 0);
        let fixed = std::array::from_fn(|i| run(p, Rule::Fixed(i), 0));
        for (k, &price) in PRICES.iter().enumerate() {
            let picked = picks[k];
            let refit = run(p, Rule::Refit(picked), price);
            let arms = [
                local,
                held,
                fixed[picked],
                fixed[best(&fixed, price)],
                refit,
            ];
            scores[k].record(p, arms, price);
            groups[k][group].0.add(local);
            groups[k][group].1.add(fixed[picked]);
        }
    });
    println!(
        "2560 training plants (goals 8..128 by 8), 2560 scored (12..132 by 8); 96 ticks. Same ten loads, four speed classes and four delays in both. Training: 12800 fixed-policy trajectories."
    );
    println!(
        "Shared bounds checked on every proposed command; zero violations. Local step memory {} bytes plus command and eligibility timestamp; delay line 13 integer samples in simulator.",
        size_of::<SignStep>()
    );
    for (k, score) in scores.iter().enumerate() {
        let price = PRICES[k];
        println!(
            "\nprice {price}, training divisor {}. arm error movement decisions retunes bill | local cheaper/tied/dearer",
            DIVISORS[picks[k]]
        );
        for (i, (name, b)) in [
            "local",
            "hold",
            "fixed",
            "hindsight-fixed",
            "periodic-refit",
        ]
        .into_iter()
        .zip(score.sums)
        .enumerate()
        {
            print!(
                "{name:16} {} {} {} {} {}",
                b.error,
                b.movement,
                b.decisions,
                b.retunes,
                b.cost(price)
            );
            if let Some(j) = i.checked_sub(1) {
                let [wins, ties, losses] = score.against[j];
                print!(" | {wins}/{ties}/{losses}");
            }
            println!();
        }
        println!(
            "load: local minus trained fixed, error / movement / decisions / retunes / bill (256 plants each)"
        );
        for (load, (a, b)) in LOADS.iter().zip(groups[k]) {
            println!(
                "{load:?}: {} {} {} {} {}",
                a.error - b.error,
                a.movement - b.movement,
                a.decisions - b.decisions,
                a.retunes - b.retunes,
                a.cost(price) - b.cost(price)
            );
        }
        let (gap, p, a, b) = score.worst.unwrap();
        println!("Worst local minus fixed {gap}: {p:?}; bills {a} vs {b}.");
    }
}

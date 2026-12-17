//! Root budget, nested learning, and the cost of pooling the evidence before a decision.
use morph::LogScale;
#[path = "tree_learn/adaptive.rs"]
mod adaptive;
#[path = "tree_learn/grid.rs"]
mod grid;
const LEAVES: usize = 64;
const CAP: u16 = 256;
const ROUNDS: usize = 160;
const SEEDS: usize = 5;
const RATE: f64 = 0.30;
type Outcomes = [[u16; CAP as usize + 1]; LEAVES];

#[derive(Clone, Copy)]
enum Kind {
    Flat,
    Nested,
    Even,
}

struct Learner {
    kind: Kind,
    log: [LogScale; 85],
    successes: u32,
    first: Option<usize>,
}
impl Learner {
    fn new(kind: Kind) -> Self {
        Self {
            kind,
            log: [LogScale::IDENTITY; 85],
            successes: 0,
            first: None,
        }
    }
    fn distribute<const N: usize>(&self, start: usize, budget: f64) -> [f64; N] {
        let slice = &self.log[start..start + N];
        let max = slice
            .iter()
            .map(|g| g.ln())
            .fold(f64::NEG_INFINITY, f64::max);
        let w: [f64; N] = std::array::from_fn(|i| (slice[i].ln() - max).exp());
        let scale = budget / w.iter().sum::<f64>();
        w.map(|p| p * scale)
    }
    fn masses(&self) -> [f64; LEAVES] {
        let budget = f64::from(CAP) - LEAVES as f64; // one common exploration unit per leaf
        let learned = match self.kind {
            Kind::Even => [budget / LEAVES as f64; LEAVES],
            Kind::Flat => self.distribute(21, budget),
            Kind::Nested => {
                let mut mass = [0.0; 85];
                mass[0] = budget;
                for i in 0..21 {
                    let children = self.distribute::<4>(4 * i + 1, mass[i]);
                    mass[4 * i + 1..=4 * i + 4].copy_from_slice(&children);
                }
                mass[21..].try_into().unwrap()
            }
        };
        learned.map(|x| 1.0 + x)
    }
    fn play(&mut self, frame: &Outcomes, round: usize, worst: &mut [[f64; 3]; 2]) {
        let desired = self.masses();
        let counts = grid::shared(&desired);
        let allocation = grid::totals(&counts);
        assert_eq!(allocation[0], CAP);
        let success = grid::totals(&std::array::from_fn(|i| frame[i][usize::from(counts[i])]));
        self.successes += u32::from(success[0]);
        if counts[0] > CAP / 2 && self.first.is_none() {
            self.first = Some(round);
        }
        let mut begin = 0;
        for (leaf, &n) in counts.iter().enumerate() {
            begin += n;
            // Check each completed block of 4 or 16 leaves against its range on the shared grid.
            if (leaf + 1).is_multiple_of(4) {
                let j = leaf / 4;
                assert_eq!(allocation[5..=5 + j].iter().sum::<u16>(), begin);
            }
            if (leaf + 1).is_multiple_of(16) {
                let j = leaf / 16;
                assert_eq!(allocation[1..=1 + j].iter().sum::<u16>(), begin);
            }
        }
        if matches!(self.kind, Kind::Nested) {
            grid::errors(&desired, &allocation, worst);
        }
        self.update(&allocation, &success);
    }

    fn update(&mut self, allocation: &[u16; 85], success: &[u16; 85]) {
        let from = match self.kind {
            Kind::Flat => 21,
            Kind::Nested => 1,
            Kind::Even => return,
        };
        for i in from..85 {
            if allocation[i] != 0 {
                let rate = f64::from(success[i]) / f64::from(allocation[i]);
                self.log[i] = self.log[i]
                    .compose(LogScale::from_ln(RATE * (rate - 0.5)).unwrap())
                    .unwrap();
            }
        }
    }
}

#[derive(Clone, Copy)]
enum World {
    Cluster,
    Scatter,
    Hidden,
    Sparse,
}

fn rates(world: World, seed: u64) -> [u32; LEAVES] {
    // Probabilities in thousandths. The same histogram in Cluster and Scatter.
    let mut layout: [usize; LEAVES] = std::array::from_fn(|i| i);
    if matches!(world, World::Scatter) {
        let mut random = seed ^ 0x54cc_d721_a538_e410;
        for i in (2..LEAVES).rev() {
            let j = 1 + (draw(&mut random) % i as u64) as usize;
            layout.swap(i, j);
        }
    }
    layout.map(|i| {
        if i == 0 {
            if matches!(world, World::Sparse) {
                250
            } else {
                930
            }
        } else {
            match world {
                World::Cluster | World::Scatter => {
                    [740, 510, 320, 150][i / 16] + 10 * (i % 4) as u32
                }
                World::Hidden => [30, 650, 510, 490][i / 16] + 10 * (i % 4) as u32,
                World::Sparse => 2 + (i % 4) as u32,
            }
        }
    })
}

fn draw(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e3779b97f4a7c15);
    let mut x = *state;
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

fn draw_frame(frame: &mut Outcomes, thresholds: &[u64; LEAVES], state: &mut u64) {
    for (row, &threshold) in frame.iter_mut().zip(thresholds) {
        for j in 1..row.len() {
            row[j] = row[j - 1] + u16::from(draw(state) < threshold);
        }
    }
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    if let Some(mode) = args.next() {
        if mode == "--adaptive" && args.next().is_none() {
            adaptive::print();
            return;
        }
        eprintln!("usage: tree_learn [--adaptive]");
        std::process::exit(2);
    }
    for (name, world) in [
        ("clustered", World::Cluster),
        ("scattered", World::Scatter),
        ("best leaf in worst group", World::Hidden),
    ] {
        let mut worst = [[0.0_f64; 3]; 2];
        let mut scores = [[0; SEEDS]; 4];
        let mut majority = [[None; SEEDS]; 3];
        for seed in 0..SEEDS {
            let mut state = (seed + 1) as u64;
            let thresholds = rates(world, state).map(|r| ((u128::from(r) << 64) / 1000) as u64);
            let mut arms = [Kind::Flat, Kind::Nested, Kind::Even].map(Learner::new);
            let mut hindsight = [0u32; LEAVES];
            let mut frame = [[0; CAP as usize + 1]; LEAVES];
            for round in 1..=ROUNDS {
                // Draw the entire potential outcome table before any allocation sees this round.
                draw_frame(&mut frame, &thresholds, &mut state);
                for (total, row) in hindsight.iter_mut().zip(&frame) {
                    *total += u32::from(row[CAP as usize]);
                }
                for arm in &mut arms {
                    arm.play(&frame, round, &mut worst);
                }
            }
            for (j, arm) in arms.iter().enumerate() {
                scores[j][seed] = arm.successes;
                majority[j][seed] = arm.first;
            }
            scores[3][seed] = *hindsight.iter().max().unwrap();
        }
        println!(
            "\n{name}; {} total attempts per seed, seeds 1 through {SEEDS}",
            usize::from(CAP) * ROUNDS
        );
        for (i, label) in ["flat", "nested", "even", "best fixed in hindsight"]
            .iter()
            .enumerate()
        {
            let s = scores[i];
            println!(
                "{label:24} successes {s:?}, range {}..{}",
                s.iter().min().unwrap(),
                s.iter().max().unwrap()
            );
            if i < 3 {
                println!(
                    "                         first round over half on best leaf: {:?}",
                    majority[i]
                );
            } else {
                println!(
                    "                         assigns all attempts to its chosen fixed leaf from round 1 (offline)"
                );
            }
        }
        println!(
            "maximum count error from the same nested targets by depth 1,2,3: shared {:.4?}; per-fork {:.4?}",
            worst[0], worst[1]
        );
    }
}

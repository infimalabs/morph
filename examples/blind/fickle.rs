//! What happens when the same two local demands change direction more often?
use super::{LADDERS, report::excess, week};

#[path = "pulse.rs"]
mod pulse;

const RATIOS: usize = LADDERS.len();
const HOLD: usize = RATIOS;
const FOLLOW: usize = HOLD + 1;
const PREDICT: usize = FOLLOW + 1;
const ARMS: usize = PREDICT + 1;

/// Rank the actual boundaries, biggest change first. Hash only breaks ties;
/// all rates share the permutation, so increasing the rate only adds flips.
fn ranks(jobs: &[u64]) -> Vec<usize> {
    let mut order: Vec<_> = (1..jobs.len()).collect();
    order.sort_unstable_by_key(|&t| (std::cmp::Reverse(jobs[t].abs_diff(jobs[t - 1])), bits(t)));
    let mut ranks = vec![usize::MAX; jobs.len()];
    for (i, t) in order.into_iter().enumerate() {
        ranks[t] = i;
    }
    ranks
}

/// SplitMix64 finalizer on a counter; deterministic control, not fresh entropy.
fn bits(t: usize) -> u64 {
    let x = (t as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

#[derive(Clone, Copy)]
enum Pair {
    Agree,
    Offset,
    Cancel,
}

impl Pair {
    fn name(self) -> &'static str {
        match self {
            Self::Agree => "agree",
            Self::Offset => "offset",
            Self::Cancel => "oppose",
        }
    }

    fn demand(self, signs: &[bool], t: usize, low: u64, high: u64) -> u64 {
        let a = signs[t];
        let b = match self {
            Self::Agree => a,
            Self::Offset => signs[(t + signs.len() / 2) % signs.len()],
            Self::Cancel => !a,
        };
        2 * low + (u64::from(a) + u64::from(b)) * (high - low)
    }
}

struct Board {
    lo: u64,
    hi: u64,
    // For each possible current size, the exact allowed next interval.
    bounds: Vec<[(u64, u64); RATIOS]>,
}

pub(super) fn interval(lo: u64, hi: u64, n: u64, (a, b): (u64, u64)) -> (u64, u64) {
    let scale = |a, b| (u128::from(n) * u128::from(a) / u128::from(b)) as u64;
    (scale(b, a).max(lo), scale(a, b).max(n + 1).min(hi))
}

impl Board {
    fn new(low: u64, high: u64) -> Self {
        let ratios = LADDERS.map(|ladder| ladder.ratio());
        let lo = 2 * low;
        let hi = 2 * high;
        let bounds = (lo..=hi)
            .map(|n| ratios.map(|r| interval(lo, hi, n, r)))
            .collect();
        Self { lo, hi, bounds }
    }

    /// Exhaust all reachable sizes, not just the paths taken this week.
    fn aliases(&self) {
        for (arm, ladder) in LADDERS
            .iter()
            .enumerate()
            .filter(|(_, l)| l.plain.is_none())
        {
            let equal = |&r: &(u64, u64)| {
                self.bounds
                    .iter()
                    .enumerate()
                    .all(|(i, row)| row[arm] == interval(self.lo, self.hi, self.lo + i as u64, r))
            };
            let found = (1..=2 * self.hi)
                .flat_map(|b| ((b + 1)..=3 * b).map(move |a| (a, b)))
                .find(equal);
            if let Some((a, b)) = found {
                println!(
                    "{} and {a}:{b} have identical move bounds at every size {}..{}",
                    ladder.name, self.lo, self.hi
                );
            }
        }
    }

    fn request(&self, arm: usize, now: u64, last: u64, previous: u64, age: usize) -> u64 {
        match arm {
            HOLD => now,
            FOLLOW => last,
            PREDICT => {
                let delta = last as i64 - previous as i64;
                (last as i64 + age as i64 * delta).clamp(self.lo as i64, self.hi as i64) as u64
            }
            _ => {
                let (min, max) = self.bounds[(now - self.lo) as usize][arm];
                last.clamp(min, max)
            }
        }
    }
}

#[derive(Default)]
struct Scores {
    sum: [u64; ARMS],
    worst: [f64; ARMS],
    fixed: [f64; ARMS],
}

fn miss(a: u64, b: u64) -> f64 {
    excess(a.into(), b.into())
}

impl Scores {
    fn replay(&mut self, demands: &[u64], board: &Board, ages: [usize; 2]) {
        // A causal arm starts knowing only the initial size. Carry state over days.
        let mut held = [[demands[0]; ARMS]; 2];
        for (day, chunk) in demands.chunks(week::DAY).enumerate() {
            let mut bill = [0; ARMS];
            let mut constant = [0; 3];
            for (i, &target) in chunk.iter().enumerate() {
                let tick = day * week::DAY + i;
                for (cost, capacity) in
                    constant
                        .iter_mut()
                        .zip([board.lo, (board.lo + board.hi) / 2, board.hi])
                {
                    // The daily median minimizes absolute error; a median is a target level.
                    *cost += 2 * (target + target.abs_diff(capacity));
                }
                for (host, age) in held.iter_mut().zip(ages) {
                    let seen = tick.saturating_sub(age);
                    for (arm, (state, cost)) in host.iter_mut().zip(&mut bill).enumerate() {
                        let next = board.request(
                            arm,
                            *state,
                            demands[seen],
                            demands[seen.saturating_sub(1)],
                            age,
                        );
                        // Rent + twice unmet service = demand + absolute tracking error.
                        *cost += target
                            + target.abs_diff(next)
                            + next.abs_diff(*state)
                            + u64::from(arm == PREDICT);
                        *state = next;
                    }
                }
            }
            let least = *bill.iter().min().unwrap();
            let fixed = *constant.iter().min().unwrap();
            for (arm, cost) in bill.into_iter().enumerate() {
                self.worst[arm] = self.worst[arm].max(miss(cost, least));
                let gap = miss(cost, fixed);
                if self.sum[arm] == 0 || self.fixed[arm] < gap {
                    self.fixed[arm] = gap;
                }
                self.sum[arm] += cost;
            }
        }
    }
}

fn sweep(rate: &str, signs: &[bool], board: &Board) {
    let flips = signs.windows(2).filter(|s| s[0] != s[1]).count();
    let names = |arm: usize| match arm {
        HOLD => "hold",
        FOLLOW => "follow",
        PREDICT => "predict",
        i => LADDERS[i].name,
    };
    let mut load = vec![0; signs.len()];
    for pair in [Pair::Agree, Pair::Offset, Pair::Cancel] {
        for (t, v) in load.iter_mut().enumerate() {
            *v = pair.demand(signs, t, board.lo / 2, board.hi / 2);
        }
        for ages in [[1, 1], [1, 4]] {
            let mut scores = Scores::default();
            for _ in 0..2 {
                scores.replay(&load, board, ages);
                // Mirror the whole trace; across the two entries every minute has equal mean.
                for q in &mut load {
                    *q = board.lo + board.hi - *q;
                }
            }
            println!(
                "rate {rate}, {flips}/{} local flips; {}, ages {ages:?}: bill | saved vs hold | worst % over daily least listed / least constant",
                signs.len() - 1,
                pair.name()
            );
            for arm in 0..ARMS {
                println!(
                    "  {:8} {} | {:+} | {:+.2} / {:+.2}",
                    names(arm),
                    scores.sum[arm],
                    scores.sum[HOLD] as i64 - scores.sum[arm] as i64,
                    scores.worst[arm],
                    scores.fixed[arm]
                );
            }
            let best = |recurrence| {
                (0..RATIOS)
                    .filter(|&i| LADDERS[i].plain.is_none() == recurrence)
                    .min_by(|&i, &j| scores.worst[i].total_cmp(&scores.worst[j]))
                    .unwrap()
            };
            let (r, p) = (best(true), best(false));
            println!(
                "  compare {rate} {} {ages:?}: {} minus {} = {:+.2} percentage points",
                pair.name(),
                names(r),
                names(p),
                scores.worst[r] - scores.worst[p]
            );
        }
    }
}

pub(super) fn print() {
    let jobs: Vec<u64> = week::submits().iter().map(|row| row.iter().sum()).collect();
    let mut sorted = jobs.clone();
    sorted.sort_unstable();
    let [low, median, high] = [1, 2, 3].map(|q| sorted[q * jobs.len() / 4]);
    let board = Board::new(low, high);
    println!(
        "Recorded {} minutes: lower quartile {low}, median {median}, upper quartile {high}. Two sources take the quartile sizes. Static entry is known; a later observation costs at least a tick.",
        jobs.len()
    );
    println!(
        "Two receivers track the sum, each with the same size range {}..{}. Rent 1, unmet service 2, move 1 per unit. Extra forecast: budget 1 extrapolation and price 1 per receiver-minute, even if it changes nothing. No queue or warm-up. No caller settings.",
        board.lo, board.hi
    );
    println!(
        "Seven ratios from blind. Third recurrence: silver. Same ages [1,1] or [1,4]. Source B copies A, shifts by half a week, or opposes it. Two polarities, seven daily score windows. Neither today’s best rule nor today’s best constant is known in advance."
    );
    board.aliases();
    let ranks = ranks(&jobs);
    let mut signs = vec![false; jobs.len()];
    for (label, parts) in [
        ("still", 0),
        ("1/64", 1),
        ("1/16", 4),
        ("1/4", 16),
        ("1/2", 32),
        ("every", 64),
    ] {
        let n = (jobs.len() - 1) * parts / 64;
        let mut high = false;
        for (sign, &rank) in signs.iter_mut().zip(&ranks) {
            high ^= rank < n;
            *sign = high;
        }
        sweep(label, &signs, &board);
    }
    for (t, sign) in signs.iter_mut().enumerate() {
        *sign = bits(t) >> 63 != 0;
    }
    sweep("seeded-bits", &signs, &board);
    for (sign, count) in signs.iter_mut().zip(&jobs) {
        *sign = *count > median;
    }
    sweep("recorded-above-median", &signs, &board);
    pulse::print();
}

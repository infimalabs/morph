//! Choose among leaf, four-leaf and sixteen-leaf success estimates. Only
//! `observe` changes a selector, and it receives only its own executed counts.
use super::{CAP, Kind, LEAVES, Learner, Outcomes, ROUNDS, SEEDS, World, draw_frame, grid, rates};
use grid::Grid;
use std::array;

const FREEZE: usize = ROUNDS / 4;
const LABELS: [&str; 6] = [
    "even",
    "flat .30",
    "nested .30",
    "learned",
    "freeze",
    "golden retention",
];

fn path(i: usize) -> [usize; 3] {
    [1 + i / 16, 5 + i / 4, 21 + i]
}

struct Pooled {
    rate: [f64; 85],
    weight: [f64; 85],
    loss: [[f64; 3]; LEAVES],
    // None derives retention from the receipts; the golden arm fixes it.
    retention: Option<f64>,
}

impl Pooled {
    fn new(retention: Option<f64>) -> Self {
        Self {
            rate: [0.5; 85],
            weight: [2.; 85],
            loss: [[0.; 3]; LEAVES],
            retention,
        }
    }

    fn grants(&self) -> Grid {
        let rates: [f64; LEAVES] = array::from_fn(|i| {
            // Equal evidence favors the coarsest pool; ignore branch labels in ties.
            let d = (0..3)
                .min_by(|&a, &b| self.loss[i][a].total_cmp(&self.loss[i][b]))
                .unwrap();
            self.rate[path(i)[d]]
        });
        let best = rates.iter().copied().fold(0., f64::max);
        let ties = rates.iter().filter(|&&r| r == best).count();
        let extra = (usize::from(CAP) - LEAVES) as f64 / ties as f64;
        grid::shared(&rates.map(|r| if r == best { 1. + extra } else { 1. }))
    }

    fn observe(&mut self, n: &[u16; 85], s: &[u16; 85]) {
        // Compare predictions made *before* this grant. Every level is
        // scored on the same leaf outcomes, not on its own pooled outcome.
        for (i, losses) in self.loss.iter_mut().enumerate() {
            let y = f64::from(s[21 + i]) / f64::from(n[21 + i]);
            for (loss, k) in losses.iter_mut().zip(path(i)) {
                let p = self.rate[k];
                *loss += y * (1. - p).powi(2) + (1. - y) * p * p;
            }
        }
        for k in 1..85 {
            let size = f64::from(n[k]);
            let y = f64::from(s[k]) / size;
            let p = self.rate[k];
            let gain = if let Some(retain) = self.retention {
                1. - retain
            } else {
                // Estimate the sampling variance with one success and one
                // failure added. Discount stale counts when surprise exceeds it.
                let smoothed = (f64::from(s[k]) + 1.) / (size + 2.);
                let variance = smoothed * (1. - smoothed) / size;
                let surprise = (y - p).powi(2);
                let keep = if surprise > variance {
                    variance / surprise
                } else {
                    1.
                };
                self.weight[k] = self.weight[k] * keep + size;
                size / self.weight[k]
            };
            self.rate[k] += gain * (y - p);
        }
    }
}

// Only the evaluator can access the unbought part of the opportunity table.
fn receipt(frame: &Outcomes, counts: &Grid) -> [u16; 85] {
    grid::totals(&array::from_fn(|i| frame[i][usize::from(counts[i])]))
}

#[derive(Default)]
struct Work {
    updates: usize,
    scored: usize,
    compared: usize,
}

struct Score {
    wins: [u32; LEAVES],
    first: [Option<usize>; 3],
    work: Work,
}
impl Default for Score {
    fn default() -> Self {
        Self {
            wins: [0; LEAVES],
            first: [None; 3],
            work: Work::default(),
        }
    }
}

fn run(world: World, shift: bool, seed: u64) -> [Score; 6] {
    let mut state = seed;
    let mut thresholds = rates(world, seed).map(|r| ((u128::from(r) << 64) / 1000) as u64);
    let mut offset = 0;
    let mut frozen = None;
    let mut fixed = [Kind::Even, Kind::Flat, Kind::Nested].map(Learner::new);
    let mut pooled = [None, None, Some(2. / (1. + 5_f64.sqrt()))].map(Pooled::new);
    let mut scores: [Score; 6] = array::from_fn(|_| Score::default());
    let mut frame = [[0; CAP as usize + 1]; LEAVES];
    for t in 0..ROUNDS {
        let phase = if shift {
            usize::from(t >= ROUNDS / 3) + usize::from(t >= 2 * ROUNDS / 3)
        } else {
            0
        };
        let best = if phase == 1 { LEAVES / 2 } else { 0 };
        if best != offset {
            thresholds.rotate_left(LEAVES / 2);
            offset = best;
        }
        draw_frame(&mut frame, &thresholds, &mut state);
        for (a, score) in scores.iter_mut().enumerate() {
            let counts = if a < 3 {
                grid::shared(&fixed[a].masses())
            } else if a == 4 && t >= FREEZE {
                *frozen.get_or_insert_with(|| pooled[1].grants())
            } else {
                pooled[a - 3].grants()
            };
            let n = grid::totals(&counts);
            assert_eq!(n[0], CAP);
            assert!(counts.iter().all(|&c| c >= 1));
            let s = receipt(&frame, &counts);
            for (total, &success) in score.wins.iter_mut().zip(&s[21..]) {
                *total += u32::from(success);
            }
            if score.first[phase].is_none()
                && (0..LEAVES).all(|i| i == best || counts[i] < counts[best])
            {
                score.first[phase] = Some(t - [0, ROUNDS / 3, 2 * ROUNDS / 3][phase]);
            }
            if a < 3 {
                fixed[a].update(&n, &s);
                score.work.updates += [0, 64, 84][a];
            } else {
                if a != 4 || t <= FREEZE {
                    score.work.compared += 2 * LEAVES;
                }
                if a != 4 || t < FREEZE {
                    pooled[a - 3].observe(&n, &s);
                    score.work.updates += 84;
                    score.work.scored += 3 * LEAVES;
                }
            }
        }
    }
    scores
}

pub(super) fn print() {
    println!(
        "Each row: seed, arm, successes, least-served leaf successes, rounds to first unique plurality on best leaf by regime (None: never or no regime); rate updates / forecast-loss scores / depth comparisons. Each arm buys 256 grants per round, minimum one per leaf."
    );
    for (name, world, shift) in [
        ("cluster", World::Cluster, false),
        ("scatter", World::Scatter, false),
        ("sparse", World::Sparse, false),
        ("shift and unannounced return", World::Cluster, true),
    ] {
        println!("{name}");
        for seed in 1..=SEEDS {
            for (name, s) in LABELS.into_iter().zip(run(world, shift, seed as u64)) {
                println!(
                    "{seed} {name}: {} {} {:?}; {} / {} / {}",
                    s.wins.iter().sum::<u32>(),
                    s.wins.iter().min().unwrap(),
                    s.first,
                    s.work.updates,
                    s.work.scored,
                    s.work.compared
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unseen_opportunities_cannot_change_a_grant() {
        let mut a = Pooled::new(None);
        let mut b = Pooled::new(None);
        let mut varied = [[0; CAP as usize + 1]; LEAVES];
        let mut zeros = varied;
        for t in 0..12 {
            let c = a.grants();
            assert_eq!(c, b.grants());
            for (i, (x, y)) in zeros.iter_mut().zip(&mut varied).enumerate() {
                let n = usize::from(c[i]);
                for j in 0..=usize::from(CAP) {
                    x[j] = if i == t / 4 { j.min(n) as u16 } else { 0 };
                    y[j] = x[j] + j.saturating_sub(n) as u16;
                }
            }
            let n = grid::totals(&c);
            a.observe(&n, &receipt(&zeros, &c));
            b.observe(&n, &receipt(&varied, &c));
        }
        assert_eq!(a.grants(), b.grants());
        assert!(a.grants().iter().any(|&n| n > CAP / LEAVES as u16));
    }
}

use super::{AGES, errors, minus, norm, split};
use crate::scene::stream::ordered::sample;
use std::collections::VecDeque;

#[derive(Default)]
struct Trial {
    issued: usize,
    hits: usize,
    wins: usize,
    ties: usize,
    // Transfer ratio, added step, subtracted step, local ratio, line, repeat.
    loss: [f64; 6],
    gain: [f64; 4],
    peak: f64,
}

// A missing receipt starts a new history. A measured zero is a target
// like any other, but disqualifies a pair when used as a ratio input.
fn replay(rows: impl Iterator<Item = Option<[i128; 2]>>) -> [Trial; 5] {
    let mut trials: [Trial; 5] = Default::default();
    let capacity = 1 + AGES[AGES.len() - 1];
    let mut past = VecDeque::with_capacity(capacity);
    for (t, row) in rows.enumerate() {
        let Some(c) = row else {
            past.clear();
            continue;
        };
        let n = past.len();
        if t >= 2000 && n >= 2 {
            let b = past[n - 1];
            if let Some(local) = errors([past[n - 2], b], b, c) {
                let [ratio, repeat, line] = local.numerators;
                let base = local.denominator;
                for (k, trial) in AGES.into_iter().zip(&mut trials) {
                    if n <= k {
                        break;
                    }
                    let (a, d) = (past[n - 1 - k], past[n - k]);
                    let Some(old) = errors([a, d], b, c) else {
                        continue;
                    };
                    let [turn, _, plus] = old.numerators;
                    let scale = old.denominator;
                    let minus_step = norm(minus(minus(c, b), minus(a, d)));
                    trial.issued += 1;
                    trial.hits += usize::from(turn == 0);
                    // Exact comparison at these bounded one-tick errors.
                    let lhs = turn.checked_mul(base).unwrap();
                    let rhs = ratio.checked_mul(scale).unwrap();
                    trial.wins += usize::from(lhs < rhs);
                    trial.ties += usize::from(lhs == rhs);
                    let costs = [
                        turn as f64 / scale as f64,
                        plus as f64 / scale as f64,
                        minus_step as f64,
                        ratio as f64 / base as f64,
                        line as f64 / base as f64,
                        repeat as f64 / base as f64,
                    ];
                    trial.gain[(t - 2000) / 750] += costs[3] - costs[0];
                    trial.peak = trial.peak.max(costs[0]);
                    for (sum, cost) in trial.loss.iter_mut().zip(costs) {
                        *sum += cost;
                    }
                }
            }
        }
        if n == capacity {
            past.pop_front();
        }
        past.push_back(c);
    }
    trials
}

pub(super) fn survey(z: impl Fn(usize) -> [i128; 2], expected: [usize; 5]) {
    let trials = replay((0..5000).map(|t| Some(z(t))));
    for ((k, s), wins) in AGES.into_iter().zip(trials).zip(expected) {
        let means = s.loss.map(|sum| sum / s.issued as f64);
        println!(
            "age {k}: {} issued; means {means:?}; wins/ties against local ratio {}/{}; \
             gains {:?}; peak {}",
            s.issued, s.wins, s.ties, s.gain, s.peak
        );
        assert_eq!(s.wins, wins);
        if k == 1 {
            assert_eq!(s.ties, s.issued);
            assert_eq!(means[..2], means[3..5]);
        }
    }
}

#[test]
fn curvature_transfer_keeps_the_deadline_through_damage_and_restarts_after_gaps() {
    let wave = |t| Some(split(sample(t)).1);
    let clean = replay((0..5000).map(wave));
    let damaged = replay((0..5000).map(|t| if t == 2100 { Some([1, 0]) } else { wave(t) }));
    let interrupted = |middle| replay((0..5000).map(|t| if t == 1999 { middle } else { wave(t) }));
    let gap = interrupted(None);
    let zero = interrupted(Some([0, 0]));
    for (i, k) in AGES.into_iter().enumerate() {
        assert_eq!(clean[i].hits, 3000);
        // Damage enters the target, last value and two old inputs. At k=1
        // the old step ends on the last value, so two of these coincide.
        assert_eq!(damaged[i].hits, if k == 1 { 2997 } else { 2996 });
        assert_eq!(gap[i].issued, 3000 - (k + 1));
        assert_eq!(zero[i].issued, if k == 1 { 2998 } else { 2996 });
    }
}

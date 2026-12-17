//! A launch annotation is independent of what the downstream golden tap sees.

#[cfg(test)]
#[path = "parity_center.rs"]
mod parity_center;

#[path = "split_return.rs"]
mod split_return;
pub(super) use split_return::impulse_structure::run as run_structure;

#[cfg(test)]
#[path = "unmarked_returns.rs"]
mod unmarked_returns;

use crate::golden_receiver::advance;

#[cfg(test)]
pub(super) fn receive(pulses: &[(usize, i64)], delay: usize) -> ([i64; 16], [i64; 16]) {
    let mut input = [0; 16];
    for &(tick, weight) in pulses {
        input[tick + delay] += weight;
    }
    let mut previous = [0; 3];
    let mut state = [0; 16];
    let mut read = [0; 16];
    for (tick, &u) in input.iter().enumerate() {
        (state[tick], read[tick]) = advance(&mut previous, u);
    }
    (state, read)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Split {
    Short,
    Long,
}
use Split::{Long, Short};

impl Split {
    fn pulses(self) -> [(usize, i64); 2] {
        match self {
            Short => [(2, 1), (3, 1)],
            Long => [(1, 1), (5, 1)],
        }
    }
}

// All trials share one enable at tick 0, unit visible plastic value, a reset
// receiver, and nominal extra transit 0. Predictions cannot access the log.
#[cfg(test)]
#[derive(Clone, Copy)]
struct Prediction {
    branch: Split,
    launch: usize,
    latency: usize,
}

#[cfg(test)]
fn predict(phase: Option<i8>) -> Prediction {
    let (branch, latency) = match phase {
        Some(1) => (Long, 1),
        _ => (Short, 2), // Fixed short guess when the phase is withheld.
    };
    Prediction {
        branch,
        launch: 0,
        latency,
    }
}

// Score each quantity on its own clock. A truncated tap record is not a miss
// and never overwrites a branch tag. `launch` is logged at the emitter.
#[cfg(test)]
fn score(
    p: Prediction,
    (branch, launch): (Split, usize),
    tap: &[i64],
) -> (bool, bool, Option<bool>) {
    let latency = tap.iter().position(|&value| value != 0).map(|t| t - launch);
    (
        p.branch == branch,
        p.launch == launch,
        latency.map(|t| t == p.latency),
    )
}

#[test]
fn predicts_before_revealing_independent_launch_labels() {
    let phases = [-1, 1, 1, -1];
    let aware = phases.map(|p| predict(Some(p)));
    let blind = predict(None);
    // Forced calibration: these are settings on the launcher, not labels
    // reconstructed from tap readings and not outputs from a feedback model.
    let log = [(Short, 0), (Long, 0), (Long, 0), (Short, 0)];
    let mut hits = [[0; 3]; 2];
    for (p, event) in aware.into_iter().zip(log) {
        let (_, tap) = receive(&event.0.pulses(), event.1);
        for (total, forecast) in hits.iter_mut().zip([p, blind]) {
            let (branch, launch, latency) = score(forecast, event, &tap);
            for (n, hit) in total.iter_mut().zip([branch, launch, latency.unwrap()]) {
                *n += usize::from(hit);
            }
        }
    }
    assert_eq!(hits, [[4, 4, 4], [2, 4, 2]]);
}

#[test]
fn launch_and_transit_changes_are_not_branch_changes() {
    let p = predict(Some(-1));
    let original = (Short, 0);
    let late = (Short, 1);
    let observed = |(branch, t): (Split, usize), path| receive(&branch.pulses(), t + path).1;
    let baseline = observed(original, 0);
    let later_launch = observed(late, 0);
    let later_path = observed(original, 1);
    assert_ne!(baseline, later_launch);
    assert_eq!(later_launch, later_path); // Even the complete pulse histories tie.
    assert_eq!(score(p, original, &baseline), (true, true, Some(true)));
    assert_eq!(score(p, late, &later_launch), (true, false, Some(true)));
    assert_eq!(score(p, original, &later_path), (true, true, Some(false)));
    assert_eq!(score(p, late, &later_launch[..3]), (true, false, None));
}

#[cfg(test)]
mod marked_returns {
    use super::*;

    // The source and meter use the native cubic, not the decoder's predictions.
    fn tape<const N: usize>(marks: [usize; N], choices: [Split; N], delay: usize) -> [i64; 16] {
        let pulses = std::array::from_fn::<_, N, _>(|i| {
            choices[i].pulses().map(|(lag, w)| (marks[i] + lag, w))
        });
        receive(pulses.as_flattened(), delay).1
    }

    // Reset history, sorted distinct marks, samples in hundredths of a tap unit,
    // with absolute error strictly below 50. Nothing after `samples` is read.
    fn decode(marks: &[usize], delay: usize, samples: &[i64], mut emit: impl FnMut(usize, Split)) {
        let mut marks = marks.iter().copied().peekable();
        let mut previous = 0;
        let mut due = [0; 5];
        for (tick, &sample) in samples.iter().enumerate() {
            // r(t) = arrivals(t) - r(t-1). Only model values enter this update.
            let baseline = due[0] - previous;
            if marks.next_if(|&s| s + delay + 1 == tick).is_some() {
                let branch = if sample - 100 * baseline > 50 {
                    Long
                } else {
                    Short
                };
                for (lag, weight) in branch.pulses() {
                    due[lag - 1] += weight;
                }
                emit(tick, branch);
            }
            previous = due[0] - previous;
            due.rotate_left(1);
            due[4] = 0;
        }
    }

    #[test]
    fn marked_returns_decode_only_the_eligible_prefix() {
        let marks = [0, 1, 4, 6];
        for mask in 0..16 {
            let choices = std::array::from_fn(|i| if mask & (1 << i) == 0 { Short } else { Long });
            for delay in [0, 2] {
                let clean = tape(marks, choices, delay);
                for (i, s) in marks.into_iter().enumerate() {
                    let mut other = choices;
                    other[i] = if choices[i] == Short { Long } else { Short };
                    let rival = tape(marks, other, delay);
                    let first = s + delay + 1;
                    assert_eq!(clean[..first], rival[..first]);
                    assert_eq!((clean[first] - rival[first]).abs(), 1);
                }
                for sign in [-1, 1] {
                    let noisy: [_; 16] = std::array::from_fn(|t| {
                        100 * clean[t] + if t % 2 == 0 { sign * 49 } else { -sign * 49 }
                    });
                    for end in 0..=noisy.len() {
                        let mut expected = marks
                            .into_iter()
                            .zip(choices)
                            .map(|(s, b)| (s + delay + 1, b))
                            .take_while(|&(t, _)| t < end);
                        decode(&marks, delay, &noisy[..end], |t, b| {
                            assert_eq!(expected.next(), Some((t, b)));
                        });
                        assert_eq!(expected.next(), None);
                    }
                }
            }
        }
    }

    #[test]
    fn marked_returns_share_a_midpoint_at_half_a_unit() {
        let delay = 2;
        let ss = tape([0, 1], [Short; 2], delay);
        let ll = tape([0, 1], [Long; 2], delay);
        for (t, (s, l)) in ss.into_iter().zip(ll).enumerate() {
            let delta = match t.checked_sub(delay) {
                Some(1 | 5) => 1,
                Some(2 | 3) => -1,
                _ => 0,
            };
            assert_eq!(l - s, delta);
            let midpoint = 50 * (s + l);
            assert!((midpoint - 100 * s).abs() <= 50 && (midpoint - 100 * l).abs() <= 50);
        }
    }
}

#[test]
fn clipped_copy_phase_and_minimum_grid_pulse() {
    let step = |[x, y]: [f64; 2], cap: f64| {
        [
            (-x + 0.5 * y).clamp(-cap, cap),
            (-y + 0.5 * x).clamp(-cap, cap),
        ]
    };
    let advance_even = |mut pair, cap| {
        for _ in 0..128 {
            pair = step(pair, cap);
        }
        pair
    };
    for cap in [0.5, 1.0, 2.0] {
        for i in 1..=64 {
            for sign in [-1.0, 1.0] {
                let seed = sign * f64::from(i) / 1_048_576.0;
                let settled = advance_even([seed, -seed], cap);
                assert_eq!(settled, [sign * cap, -sign * cap]);
                assert_eq!(step(settled, cap), [-sign * cap, sign * cap]);
            }
        }
        assert_eq!(advance_even([0.0; 2], cap), [0.0; 2]);
        let common = advance_even([cap; 2], cap);
        assert!(common[0].abs().max(common[1].abs()) <= cap * 2.0_f64.powi(-128));
        for sign in [-1.0, 1.0] {
            let settle_after = |pulse| {
                let displaced = sign * (cap - pulse);
                advance_even([displaced, -displaced], cap)
            };
            assert_eq!(settle_after(cap - 0.25), [sign * cap, -sign * cap]);
            assert_eq!(settle_after(cap), [0.0; 2]);
            assert_eq!(settle_after(cap + 0.25), [-sign * cap, sign * cap]);
        }
    }
}

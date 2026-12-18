//! Recover displacement and velocity coefficients from independent signed reads.
use super::{BASE, joined_neighbors};
use std::f64::consts::PI;

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

struct Mode {
    omega: f64,
    shape: Vec<f64>,
}

fn dark_mode(p: usize, length: usize, theta: f64, arm_len: usize) -> Mode {
    let mut shape = vec![0.0; length + 1 + 2 * p];
    let sine = |j: usize| (theta * j as f64).sin();
    for (j, x) in shape[1..length].iter_mut().enumerate() {
        *x = sine(j + 1);
    }
    let arm = usize::from(arm_len > 1); // short arm first, then the long one
    for (base, pull) in [(length + 1, sine(1)), (length + 1 + p, sine(length - 1))] {
        for (j, x) in shape[base + arm..][..arm_len].iter_mut().enumerate() {
            *x = -pull * sine(j + 1) / sine(1);
        }
    }
    let omega = (BASE - 2.0 * theta.cos()).sqrt();
    Mode { omega, shape }
}

// `sites` holds sites 1..g-1, plus site g when there is a half-turn mode.
fn spatial(g: usize, mut sites: Vec<f64>) -> Vec<f64> {
    let extra = (sites.len() == g).then(|| {
        let at_g = sites.pop().unwrap();
        let half_turn = |site: usize| [0.0, 1.0, 0.0, -1.0][site % 4];
        let amplitude = at_g * half_turn(g);
        for (j, read) in sites.iter_mut().enumerate() {
            *read -= amplitude * half_turn(j + 1);
        }
        amplitude
    });
    let mut amplitudes: Vec<_> = (1..g)
        .map(|k| {
            let theta = PI * k as f64 / g as f64;
            2.0 * sites
                .iter()
                .enumerate()
                .map(|(j, &x)| x * (theta * (j + 1) as f64).sin())
                .sum::<f64>()
                / g as f64
        })
        .collect();
    amplitudes.extend(extra);
    amplitudes
}

fn site(modes: &[Mode], values: &[[f64; 2]], node: usize, time: f64) -> f64 {
    modes
        .iter()
        .zip(values)
        .map(|(m, &[x, v])| {
            let (s, c) = (m.omega * time).sin_cos();
            m.shape[node] * (x * c + v / m.omega * s)
        })
        .sum()
}

fn port(modes: &[Mode], values: &[[f64; 2]], left: usize, time: f64) -> f64 {
    site(modes, values, left, time) + site(modes, values, left + 1, time)
}

fn sequential(modes: &[Mode], left: usize, step: f64, tape: &[f64]) -> Vec<[f64; 2]> {
    let mut scratch = tape.to_vec();
    modes
        .iter()
        .enumerate()
        .map(|(i, m)| {
            scratch.copy_from_slice(tape);
            let alpha = m.omega * step;
            let (s, c) = alpha.sin_cos();
            let mut gain = m.shape[left] + m.shape[left + 1];
            let mut active = scratch.len();
            // E²−2cos(beta)E+1 removes the beta oscillator and shifts
            // the alpha oscillator by one step with gain 2(cos(alpha)−cos(beta)).
            for other in modes[..i].iter().chain(&modes[i + 1..]) {
                let off = (other.omega * step).cos();
                active -= 2;
                for at in 0..active {
                    scratch[at] += scratch[at + 2] - 2.0 * off * scratch[at + 1];
                }
                gain *= 2.0 * (c - off);
            }
            let x = scratch[0] / gain;
            let quadrature = (scratch[1] / gain - x * c) / s;
            let (shift_s, shift_c) = (alpha * (modes.len() - 1) as f64).sin_cos();
            [
                x * shift_c - quadrature * shift_s,
                m.omega * (x * shift_s + quadrature * shift_c),
            ]
        })
        .collect()
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} != {b}");
}

fn check_recovery(length: usize, g: usize, modes: &[Mode], state: &[[f64; 2]], step: f64) {
    let d = modes.len();
    let positions = (1..=d).map(|j| site(modes, state, j, 0.0)).collect();
    // A separate velocity channel measures v at the same epoch.
    let velocities = (1..=d)
        .map(|j| {
            modes
                .iter()
                .zip(state)
                .map(|(m, &[_, v])| m.shape[j] * v)
                .sum()
        })
        .collect();
    let x = spatial(g, positions);
    let v = spatial(g, velocities);
    let left = length + 1;
    let tape: Vec<_> = (0..2 * d)
        .map(|t| port(modes, state, left, t as f64 * step))
        .collect();
    let from_tape = sequential(modes, left, step, &tape);
    assert_eq!((x.len(), v.len(), from_tape.len()), (d, d, d));
    for (i, &[x0, v0]) in state.iter().enumerate() {
        close(x[i], x0);
        close(v[i], v0);
        close(from_tape[i][0], x0);
        close(from_tape[i][1], v0);
    }
}

#[test]
fn joined_spring_parallel_dark_snapshot() {
    // Even resonant, empty, odd resonant, and even with only the short-arm mode.
    for (p, length, d) in [(3, 12, 3), (3, 13, 0), (3, 15, 2), (3, 14, 1)] {
        let g = gcd(p, length);
        let mut modes: Vec<_> = (1..g)
            .map(|k| dark_mode(p, length, PI * k as f64 / g as f64, p - 1))
            .collect();
        if length % 2 == 0 {
            modes.push(dark_mode(p, length, PI / 2.0, 1));
        }
        assert_eq!(modes.len(), d);
        let neighbors = joined_neighbors(p, length);
        let step = PI / (2.0 * (BASE + 3.0).sqrt());
        for (i, m) in modes.iter().enumerate() {
            let mu = BASE - m.omega * m.omega;
            for (site, &x) in m.shape.iter().enumerate() {
                let nearby: f64 = m
                    .shape
                    .iter()
                    .enumerate()
                    .filter(|&(node, _)| neighbors[site] & (1 << node) != 0)
                    .map(|(_, v)| v)
                    .sum();
                close(nearby, mu * x);
            }
            assert_eq!([m.shape[0], m.shape[length]], [0.0; 2]);
            assert!(m.omega * step > 0.0 && m.omega * step < PI);
            for amplitudes in [[1.0, 0.0], [0.0, 1.0]] {
                let mut state = vec![[0.0; 2]; d];
                state[i] = amplitudes;
                check_recovery(length, g, &modes, &state, step);
            }
        }
        let state: Vec<_> = (0..d).map(|i| [i as f64 + 1.0, 0.5 - i as f64]).collect();
        check_recovery(length, g, &modes, &state, step);
        if d > 0 {
            let mut reversed = state.clone();
            reversed[0][1] = -state[0][1];
            for j in 0..modes[0].shape.len() {
                close(
                    site(&modes, &state, j, 0.0),
                    site(&modes, &reversed, j, 0.0),
                );
            }
            for hub in [0, length] {
                assert_eq!(
                    site(&modes, &state, hub, step),
                    site(&modes, &reversed, hub, step)
                );
            }
            assert!(
                (port(&modes, &state, length + 1, step)
                    - port(&modes, &reversed, length + 1, step))
                .abs()
                    > 0.01
            );
            check_recovery(length, g, &modes, &reversed, step);
        }
    }
}

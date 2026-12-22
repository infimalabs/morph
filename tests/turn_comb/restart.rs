//! Decode scalar emissions; use the rung's four-row junction as the forward oracle.
use super::{Matrix, Rung};
use morph::experimental::star::plastic::{filter_next, residual};
use std::collections::VecDeque;

type Core = [i64; 3];

fn emit(junction: &Matrix, core: &mut Core, w: i64) -> i64 {
    let [a, b, c] = *core;
    let input = [w, a, c, a + b + c];
    let [g, u, v, sum] = std::array::from_fn(|i| {
        junction[i]
            .iter()
            .zip(input)
            .map(|(x, y)| x * y)
            .sum::<i64>()
    });
    *core = [u, sum - u - v, v];
    g
}

fn decode(g: &[i64], w: &[i64]) -> Core {
    let a = g[0] - g[1] - w[1];
    let b = g[1] - g[2] - w[2];
    [a, b, -g[0] - w[0] - b]
}

#[test]
fn one_forecast_can_survive_a_missing_input_without_a_restart() {
    let junction = Rung::Forward(3).junction();
    let record = |mut core, inputs: [i64; 5]| inputs.map(|w| emit(&junction, &mut core, w));
    for inputs in [[0; 5], [1, -2, 3, -4, 5]] {
        for start in [[1, 0, 0], [0, 1, 0], [0, 0, 1], [0, 1, -1]] {
            let g = record(start, inputs);
            assert_eq!(decode(&g, &inputs), start);
            assert_eq!(g[3], g[0] + g[1] + inputs[0] - inputs[2] - inputs[3]);
        }
    }
    assert_eq!(record([0, 1, -1], [0; 5])[..3], [0, 0, -1]);
    assert_eq!(record([0; 3], [0; 5]), [0; 5]);
    let hidden = [0, 1, 0, 0, 0];
    let g = record([-1, 0, 0], hidden);
    assert_eq!(g, [0, 0, 0, 0, 1]);
    assert_eq!(decode(&g, &hidden), [-1, 0, 0]);
}

#[derive(Debug, PartialEq)]
struct Clock {
    core: Core,
    line: VecDeque<i64>,
}

impl Clock {
    fn tick(&mut self, junction: &Matrix) -> i64 {
        let w = self.line.pop_front().unwrap();
        let g = emit(junction, &mut self.core, w);
        self.line.push_back(g);
        g
    }

    fn total(&self) -> i64 {
        let [a, b, c] = self.core;
        2 * a + 3 * b + 2 * c + self.line.iter().sum::<i64>()
    }

    fn recover(g: &[i64]) -> Self {
        let m = g.len() - 3;
        let mut line: VecDeque<_> = g[..m].iter().copied().collect();
        let mut core = decode(&g[m..], g);
        // Undo the first m ticks, taking each emitted word off the tail.
        for _ in 0..m {
            let tail = line.pop_back().unwrap();
            let [a, b, c] = core;
            line.push_front(-tail - a - b);
            core = [c + b + tail, a, b];
        }
        Self { core, line }
    }
}

fn last_from_total(prefix: &[i64], total: i64) -> i64 {
    let m = prefix.len() - 2;
    let line = prefix[..m].iter().sum::<i64>();
    line - total - prefix[m + 1] - 2 * (prefix[0] + prefix[1]) - prefix[2]
}

#[test]
fn loaded_fifo_restarts_one_read_earlier_only_with_the_total() {
    for m in 1..=12 {
        let junction = Rung::Forward(m + 2).junction();
        let mut clock = Clock {
            core: [2, -1, 3],
            line: (1..=m as i64).collect(),
        };
        let total = clock.total();
        let g: Vec<_> = (0..m + 3).map(|_| clock.tick(&junction)).collect();
        assert_eq!(residual(&g), Some(-i128::from(total)));
        assert_eq!(last_from_total(&g[..m + 2], total), g[m + 2]);
        let mut restored = Clock::recover(&g);
        for &word in &g {
            assert_eq!(restored.tick(&junction), word);
        }
        assert_eq!(restored, clock);
        let next = clock.tick(&junction);
        assert_eq!(restored.tick(&junction), next);
        assert_eq!(filter_next(&g), Some(next));

        // Each unit tape is possible. The last matches silence for m+2 reads.
        let mut tape = vec![0; m + 3];
        for j in 0..m + 3 {
            tape.fill(0);
            tape[j] = 1;
            let mut start = Clock::recover(&tape);
            assert_eq!(residual(&tape), Some(-i128::from(start.total())));
            for &word in &tape {
                assert_eq!(start.tick(&junction), word);
            }
        }

        // At fixed total zero, the first difference can still wait until m+1.
        tape[m + 1] = 1;
        tape[m + 2] = last_from_total(&tape[..m + 2], 0);
        let mut start = Clock::recover(&tape);
        assert_eq!(start.total(), 0);
        for &word in &tape {
            assert_eq!(start.tick(&junction), word);
        }
    }
}

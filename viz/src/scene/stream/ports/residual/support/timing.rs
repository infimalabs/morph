//! Delay only the issued fraction, never the proposals or the target.
use super::{HORIZON, Loss, blend};

pub(super) struct Receipt {
    pub base: f64,
    pub other: f64,
    pub actual: f64,
    pub weight: f64,
}

pub(super) fn delayed(run: &[Receipt], base: f64, other: f64) -> [Option<f64>; 2] {
    [1, HORIZON].map(|delay| {
        let w = run.len().checked_sub(delay).map_or(0., |i| run[i].weight);
        Some(blend(base, other, w))
    })
}

#[derive(Default)]
pub(in super::super) struct Timing {
    pub delayed: [Loss; 2],
    retrospective: [f64; 3],
    scored: usize,
}

impl Timing {
    // These three comparisons need the completed run. None feeds the fit.
    pub(super) fn finish(&mut self, run: &[Receipt]) {
        let n = run.len();
        if n == 0 {
            return;
        }
        self.scored += n;
        let mean = run.iter().map(|r| r.weight).sum::<f64>() / n as f64;
        for (i, row) in run.iter().enumerate() {
            let weights = [mean, run[n - 1 - i].weight, run[(i + n / 2) % n].weight];
            for (sum, w) in self.retrospective.iter_mut().zip(weights) {
                *sum += (row.actual - blend(row.base, row.other, w)).abs();
            }
        }
    }

    pub fn report(&self, target: usize, rolling: &Loss, best: f64) {
        assert_eq!(self.scored, rolling.scored);
        let delayed = self.delayed.each_ref().map(|l| l.absolute);
        let margins = [rolling.absolute, delayed[0], delayed[1]].map(|v| best - v);
        println!(
            "timing {target}: {} scored, delayed 1/{HORIZON} {delayed:.3?}, savings vs hindsight at 0/1/{HORIZON} {margins:.3?}, retrospective mean/reverse/rotate {:.3?}",
            self.scored, self.retrospective
        );
    }
}

#[test]
fn residual_ports_reorder_weights_only_within_each_complete_run() {
    let row = |weight, actual| Receipt {
        base: 0.,
        other: 4.,
        weight,
        actual,
    };
    let mut timing = Timing::default();
    timing.finish(&[row(0., 0.), row(0.25, 1.), row(0.5, 2.)]);
    assert_eq!(timing.retrospective, [2., 4., 4.]);
    // Reversal puts the only nonzero weight on the hit, rotation misses it.
    timing.finish(&[row(0., 0.), row(1., 0.), row(0., 4.), row(0., 0.)]);
    assert_eq!(timing.retrospective, [8., 4., 12.]);
}

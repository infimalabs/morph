//! Rank the same four frozen proposals on nested suffixes of settled losses.
use super::blend::{Fit, Ladder, Windows, blend};
use super::{Frozen, Loss, REACH, freeze, receipts};
use crate::scene::stream::counts::HORIZON;
use morph::turn;
use std::collections::VecDeque;

mod timing;

// Twelve units divide equally among any nonempty set of four co-winners.
// Bits from low to high: unchanged, mean, extra own, extra port.
fn support(history: &VecDeque<[f64; 4]>, ranks: &mut Vec<(usize, u8)>) -> [f64; 3] {
    ranks.clear();
    let mut sums = [0.; 4];
    let mut units = 0;
    let (mut saved, mut lost) = (0., 0.);
    let (mut fractions, mut informative) = (0., 0.);
    let (mut x, mut y, mut z) = (1, 1, 1);
    for (i, costs) in history.iter().rev().enumerate() {
        if x > history.len() {
            break;
        }
        for (sum, cost) in sums.iter_mut().zip(costs) {
            *sum += cost;
        }
        let saving = costs[0] - costs[3];
        saved += saving.max(0.);
        lost += (-saving).max(0.);
        if i + 1 != x {
            continue;
        }
        // A suffix with only ties offers no evidence either way.
        if saved + lost > 0. {
            fractions += saved / (saved + lost);
            informative += 1.;
        }
        let best = sums.into_iter().fold(f64::INFINITY, f64::min);
        let mut mask = 0u8;
        for (j, cost) in sums.into_iter().enumerate() {
            if cost == best {
                mask |= 1 << j;
            }
        }
        ranks.push((x, mask));
        if mask & 8 != 0 {
            units += 12 / mask.count_ones();
        }
        // Distinct positive plastic lengths, including a repeated seed once.
        while x <= i + 1 {
            (x, y, z) = (y, z, x + y);
        }
    }
    if ranks.is_empty() {
        return [0.; 3];
    }
    let total = 12 * ranks.len() as u64;
    let average = f64::from(units) / total as f64;
    let (high, complement) = turn::plastic(1);
    let zone = if u64::from(units) <= turn::rank(complement.wrapping_neg(), total) {
        0.
    } else if u64::from(units) > turn::rank(high, total) {
        1.
    } else {
        average
    };
    let amount = if informative == 0. {
        0.
    } else {
        fractions / informative
    };
    [average, zone, amount]
}

#[derive(Default)]
pub(super) struct Trial {
    pub(super) models: [Loss; 4],
    pub(super) graded: [Loss; 5],
    pub(super) fixed: [Loss; 2],
    pub(super) hindsight: (f64, f64),
    pub(super) timing: timing::Timing,
    pub(super) windows: Windows,
    frozen_weight: f64,
    weight: [f64; 5],
    zones: [usize; 3],
    tiers: [usize; 3],
}

impl Trial {
    pub(super) fn report(&self, target: usize, admitted: bool) {
        let base = &self.models[0];
        for l in self
            .models
            .iter()
            .chain(&self.graded)
            .chain(&self.fixed)
            .chain(&self.timing.delayed)
        {
            assert_eq!(
                (l.scored, l.withheld, l.missing),
                (base.scored, base.withheld, base.missing)
            );
        }
        let hard = &self.models[if admitted { 3 } else { 0 }];
        let [average, zone, amount, rolling, ladder] = &self.graded;
        let losses = [base, hard, average, zone, amount, rolling, ladder].map(|l| l.absolute);
        let weights = self.weight.map(|w| w / base.scored as f64);
        println!("target {target}, later {:?}", self.models);
        println!(
            "graded {target}: {} scored, absent/hard/average/zone/amount/rolling/ladder {losses:.6?}, mean weights {weights:.4?}, off/middle/full {:?}",
            base.scored, self.zones
        );
        println!(
            "constant {target}: {} scored, half {:.6}, frozen {:.6} at {:.8}, hindsight {:.6} at {:.8}",
            base.scored,
            self.fixed[0].absolute,
            self.fixed[1].absolute,
            self.frozen_weight,
            self.hindsight.1,
            self.hindsight.0
        );
        println!(
            "ladder {target}: windows {}/{HORIZON}/{} chosen {:?}",
            HORIZON / 4,
            HORIZON * 4,
            self.tiers
        );
        println!(
            "windows {target}: fixed {:.6?}, best {:.6}, by segment {:.6}, live {:.6}, excess {:.6}",
            self.windows.fixed,
            self.windows.best_fixed(),
            self.windows.segments,
            ladder.absolute,
            self.windows.excess
        );
        self.timing.report(target, rolling, self.hindsight.1);
    }
}

pub(super) fn replay<const N: usize>(
    frozen: &Frozen,
    rows: &[Option<[f64; N]>],
    target: usize,
    mut inspect: impl FnMut(usize, [f64; 5], [f64; 5]),
) -> Trial {
    let mut trial = Trial {
        frozen_weight: frozen.weight,
        ..Trial::default()
    };
    let mut diagnostic = Fit::default();
    let mut ladder = Ladder::default();
    let mut run = Vec::new();
    let mut past = VecDeque::with_capacity(HORIZON);
    let mut ranks = Vec::new();
    for (i, (base, y)) in receipts(rows, target, frozen.base).enumerate() {
        let mut offers = [None; 4];
        let mut applied = [None; 5];
        let mut fixed = [None; 2];
        let mut delayed = [None; 2];
        let mut weights = [0.; 5];
        if let Some(p) = base {
            offers[0] = base;
            for (slot, rule) in offers[1..].iter_mut().zip(frozen.corrections) {
                *slot = rule.adjust(&rows[i - REACH..i], p);
            }
            let other = offers[3].unwrap();
            let [average, zone, amount] = support(&past, &mut ranks);
            let [rolling, chosen] = ladder.weights();
            weights = [average, zone, amount, rolling, chosen];
            delayed = timing::delayed(&run, p, other);
            let issued = weights.map(|w| blend(p, other, w));
            fixed = [0.5, frozen.weight].map(|w| Some(blend(p, other, w)));
            applied = issued.map(Some);
            inspect(i, weights, issued);
            if past.len() <= 1 || past.len() == HORIZON - 1 || i + 1 == rows.len() {
                println!("before {i}: (length, winners) {ranks:?}, weights {weights:?}");
            }
        }
        for (loss, value) in trial.models.iter_mut().zip(offers) {
            loss.settle(value, y);
        }
        for (loss, value) in trial.graded.iter_mut().zip(applied) {
            loss.settle(value, y);
        }
        for (loss, value) in trial.fixed.iter_mut().zip(fixed) {
            loss.settle(value, y);
        }
        for (loss, value) in trial.timing.delayed.iter_mut().zip(delayed) {
            loss.settle(value, y);
        }
        let (Some(p), Some(actual)) = (base, y) else {
            past.clear();
            ladder.settle(None, &mut trial.windows);
            trial.timing.finish(&run);
            run.clear();
            continue;
        };
        let other = offers[3].unwrap();
        run.push(timing::Receipt {
            base: p,
            other,
            actual,
            weight: weights[3],
        });
        ladder.settle(Some((p, other, actual)), &mut trial.windows);
        trial.tiers[ladder.chosen] += 1;
        diagnostic.record(p, other, actual);
        for (sum, w) in trial.weight.iter_mut().zip(weights) {
            *sum += w;
        }
        let zone = usize::from(weights[1] > 0.) + usize::from(weights[1] == 1.);
        trial.zones[zone] += 1;
        if past.len() == HORIZON {
            past.pop_front();
        }
        past.push_back(offers.map(|value| (actual - value.unwrap()).abs()));
    }
    ladder.finish(&mut trial.windows);
    let live = trial.graded[4].absolute;
    let tolerance = 1e-10 * live.max(1.);
    assert!((trial.windows.fixed[1] - trial.graded[3].absolute).abs() <= tolerance);
    assert!((live - trial.windows.segments - trial.windows.excess).abs() <= tolerance);
    trial.timing.finish(&run);
    trial.hindsight = diagnostic.best();
    trial
}

#[test]
fn residual_ports_ties_split_each_length_once() {
    let mut ranks = Vec::new();
    let mut history = VecDeque::new();
    assert_eq!(support(&history, &mut ranks), [0.; 3]);
    history.push_back([1.; 4]);
    assert_eq!(support(&history, &mut ranks), [0.25, 0., 0.]);
    history.push_back([0., 1., 2., 0.]);
    assert_eq!(support(&history, &mut ranks), [0.5, 0.5, 0.]);
    assert_eq!(ranks, [(1, 9), (2, 9)]);
    history.push_front([2., 1., 2., 0.]);
    assert_eq!(support(&history, &mut ranks)[2], 1.);
}

#[test]
fn residual_ports_four_small_wins_do_not_pay_for_one_large_miss() {
    let weigh = |win, miss| {
        let mut history = VecDeque::from([[win, win, win, 0.]; 4]);
        history.push_back([0., 0., 0., miss]);
        support(&history, &mut Vec::new())
    };
    let costly = weigh(1., 100.);
    let profitable = weigh(100., 1.);
    // Before the sixth receipt, suffixes have zero through four wins
    // and exactly one loss. Even the longest loses in the first case.
    assert_eq!(costly[0], 0.);
    assert_eq!(profitable[0], 0.8);
    assert!(0. < costly[2] && costly[2] < 0.02);
    assert!(0.79 < profitable[2] && profitable[2] < 0.8);
    assert_eq!(weigh(8., 800.), costly);
    assert_eq!(weigh(800., 8.), profitable);
}

#[test]
fn residual_ports_charge_the_blend_not_the_endpoints() {
    use super::{Forecast, Rule};
    let base = Forecast {
        source: 0,
        delay: 1,
        rule: Rule::Copy,
    };
    let frozen = Frozen {
        base,
        corrections: [base, base, Forecast { source: 1, ..base }],
        recommend: true,
        weight: 0.25,
    };
    let mut rows = [Some([0., 4.]); REACH + 3];
    rows[REACH..].copy_from_slice(&[Some([4., 8.]), Some([4., 8.]), Some([5., 0.])]);
    let trial = replay(&frozen, &rows, 0, |i, weights, issued| {
        if i == REACH + 2 {
            // Last receipt lost four. The last two together broke even.
            assert_eq!((weights[2], issued[2]), (0.25, 5.));
        }
    });
    // Four lost on each warmup forecast. The third error is zero,
    // not 3/4 of one plus 1/4 of three.
    assert_eq!((trial.graded[2].scored, trial.graded[2].absolute), (3, 8.));
}

#[test]
fn residual_ports_grade_a_lead_that_disappears_and_returns() {
    // Every port keeps sending. Only the link from step to target stops.
    let mut levels = [1000., -1000.];
    let rows: Vec<_> = (0..768)
        .map(|i| {
            let value = levels[i % 2];
            // Fit the base on occasional pulses as in the gap control.
            // Both correction fitting and the whole trial see signed steps.
            let step = if i < 192 {
                f64::from(i % 13 == 0)
            } else if turn::golden((i * i) as u64) >> 63 == 0 {
                1.
            } else {
                -1.
            };
            if !(511..639).contains(&i) {
                levels[(i + 1) % 2] += step;
            }
            [value, step]
        })
        .collect();
    let frozen = freeze(&rows[..384], 0);
    assert!(frozen.recommend);
    let mut later: Vec<_> = rows[384..].iter().copied().map(Some).collect();
    let mut trace = vec![None; later.len()];
    let trial = replay(&frozen, &later, 0, |i, w, p| trace[i] = Some((w, p)));
    trial.report(0, true);
    for (start, expected) in [
        (REACH + HORIZON, 1.),
        (128 + HORIZON, 0.),
        (256 + HORIZON, 1.),
    ] {
        assert_eq!(trace[start].unwrap().0[1], expected);
        assert_eq!(trace[start].unwrap().0[2], expected);
    }
    assert!(trial.zones[1] > 0);
    assert!(trial.graded[1].absolute < trial.models[3].absolute);
    assert!(trial.graded[2].absolute < trial.hindsight.1);
    for change in [128, 256] {
        let first = (change..change + HORIZON)
            .find(|&i| trace[i].unwrap().0[1] != trace[change].unwrap().0[1])
            .unwrap();
        assert!(first > change);
        println!("change {change}: first zone weight change at {first}");
    }
    later[200] = None;
    let mut resumed = None;
    replay(&frozen, &later, 0, |i, w, _| {
        if i > 200 && resumed.is_none() {
            resumed = Some((i, w));
        }
    });
    assert_eq!(resumed, Some((201 + REACH, [0.; 5])));
    later[128..].fill(Some([42., -8.]));
    let changed = replay(&frozen, &later, 0, |i, w, p| {
        if i <= 128 {
            assert_eq!(trace[i], Some((w, p)));
        }
    });
    assert_eq!(changed.frozen_weight, trial.frozen_weight);
    assert_ne!(changed.hindsight.0, trial.hindsight.0);
}

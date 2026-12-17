//! One constant fraction of a frozen proposal, fitted on complete receipts,
//! the same fit refitted before every forecast on recent receipts, and a
//! ladder of such refits that follows whichever window has cost least.
use super::{Forecast, Frozen, REACH, Rule, support::replay};
use crate::scene::stream::counts::HORIZON;
use std::collections::VecDeque;

pub(super) fn blend(base: f64, other: f64, w: f64) -> f64 {
    if w == 1. {
        other
    } else {
        base + w * (other - base)
    }
}

#[derive(Default)]
pub(super) struct Fit {
    // Breakpoint, signed correction, observed departure from base.
    points: Vec<(f64, f64, f64)>,
    constant: f64,
    mass: f64,
}

impl Fit {
    pub(super) fn record(&mut self, base: f64, other: f64, y: f64) {
        let d = other - base;
        let r = y - base;
        if d == 0. {
            self.constant += r.abs();
        } else {
            self.points.push((r / d, d, r));
            self.mass += d.abs();
        }
    }

    fn clear(&mut self) {
        self.points.clear();
        self.constant = 0.;
        self.mass = 0.;
    }

    // The lower weighted median picks the smallest minimizing fraction.
    fn fraction(&mut self) -> f64 {
        self.points.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let mut left = 0.;
        for &(k, d, _) in &self.points {
            left += d.abs();
            if left >= self.mass / 2. {
                return k.clamp(0., 1.);
            }
        }
        0.
    }

    pub(super) fn best(&mut self) -> (f64, f64) {
        let w = self.fraction();
        let cost = self
            .points
            .iter()
            .fold(self.constant, |sum, &(_, d, r)| sum + (r - w * d).abs());
        (w, cost)
    }
}

// The fraction that would have cost least on the last `length` complete
// receipts, refitted before each forecast. A gap empties the window.
struct Rolling {
    window: VecDeque<(f64, f64, f64)>,
    fit: Fit,
    length: usize,
}

impl Rolling {
    fn new(length: usize) -> Self {
        Self {
            window: VecDeque::with_capacity(length),
            fit: Fit::default(),
            length,
        }
    }

    fn weight(&mut self) -> f64 {
        self.fit.clear();
        for &(base, other, y) in &self.window {
            self.fit.record(base, other, y);
        }
        self.fit.fraction()
    }

    fn settle(&mut self, receipt: Option<(f64, f64, f64)>) {
        let Some(receipt) = receipt else {
            self.window.clear();
            return;
        };
        if self.window.len() == self.length {
            self.window.pop_front();
        }
        self.window.push_back(receipt);
    }
}

#[derive(Default)]
pub(super) struct Windows {
    pub(super) fixed: [f64; 3],
    pub(super) segments: f64,
    pub(super) excess: f64,
}

fn minimum(costs: [f64; 3]) -> f64 {
    costs[0].min(costs[1]).min(costs[2])
}

impl Windows {
    pub(super) fn best_fixed(&self) -> f64 {
        minimum(self.fixed)
    }
}

// Rolling fits over a quarter, one and four HORIZONs, all fed the same
// settled receipts. Each forecast uses the tier whose own forecasts have
// cost least since the last gap, the shortest on ties. A gap empties every
// tier and forgets every cost.
pub(super) struct Ladder {
    tiers: [Rolling; 3],
    weights: [f64; 3],
    costs: [f64; 3],
    pub(super) chosen: usize,
}

impl Default for Ladder {
    fn default() -> Self {
        Self {
            tiers: [HORIZON / 4, HORIZON, HORIZON * 4].map(Rolling::new),
            weights: [0.; 3],
            costs: [0.; 3],
            chosen: 0,
        }
    }
}

impl Ladder {
    pub(super) fn weights(&mut self) -> [f64; 2] {
        self.weights = self.tiers.each_mut().map(Rolling::weight);
        let costs = &self.costs;
        self.chosen = (0..3)
            .min_by(|&a, &b| costs[a].total_cmp(&costs[b]))
            .unwrap();
        [self.weights[1], self.weights[self.chosen]]
    }

    // Charge each tier the fraction it offered before this receipt.
    pub(super) fn settle(&mut self, receipt: Option<(f64, f64, f64)>, totals: &mut Windows) {
        match receipt {
            Some((base, other, y)) => {
                for (cost, &w) in self.costs.iter_mut().zip(&self.weights) {
                    *cost += (y - blend(base, other, w)).abs();
                }
                // Keep the pre-settlement choice, not the new leader.
                totals.excess += self.costs[self.chosen] - minimum(self.costs);
            }
            None => {
                self.finish(totals);
                self.costs = [0.; 3];
            }
        }
        for tier in &mut self.tiers {
            tier.settle(receipt);
        }
    }

    pub(super) fn finish(&self, totals: &mut Windows) {
        totals.segments += minimum(self.costs);
        for (sum, cost) in totals.fixed.iter_mut().zip(self.costs) {
            *sum += cost;
        }
    }
}

#[test]
fn residual_ports_clip_the_median_and_keep_the_smaller_tied_fraction() {
    let fit = |rows: &[(f64, f64, f64)]| {
        let mut fit = Fit::default();
        for &(base, other, y) in rows {
            fit.record(base, other, y);
        }
        fit.best()
    };
    assert_eq!(fit(&[(3., 3., 8.)]), (0., 5.));
    assert_eq!(fit(&[(3., 1., 0.)]), (1., 1.));
    assert_eq!(fit(&[(3., 1., 4.)]), (0., 1.));
    assert_eq!(fit(&[(0., 4., 3.), (5., 1., 4.)]), (0.25, 2.));
    // One negative correction outweighs two votes for the base.
    assert_eq!(
        fit(&[(4., 0., 1.), (0., 1., 0.), (0., 1., 0.), (3., 3., 8.)]),
        (0.75, 6.5)
    );
}

// The base repeats the last reading; the external port proposes adding its
// own last reading. On the earlier check tape every step was one, not four.
fn quarter() -> Frozen {
    let base = Forecast {
        source: 0,
        delay: 1,
        rule: Rule::Copy,
    };
    let external = Forecast {
        source: 1,
        delay: 1,
        rule: Rule::Change {
            slope: 1.,
            offset: 0.,
        },
    };
    let mut check = Fit::default();
    check.record(0., 4., 1.);
    Frozen {
        base,
        corrections: [base, base, external],
        recommend: false,
        weight: check.best().0,
    }
}

// Receipt REACH + j takes step j; its proposal is sent one row earlier.
fn tape(step: impl Fn(usize) -> f64, proposal: impl Fn(usize) -> f64) -> Vec<Option<[f64; 2]>> {
    let mut y = 0.;
    (0..REACH + 384)
        .map(|i| {
            if i >= REACH {
                y += step(i - REACH);
            }
            Some([y, proposal((i + 1).saturating_sub(REACH))])
        })
        .collect()
}

// Applied weights by receipt after the warmup: average, zone, amount,
// rolling, ladder.
fn weights(rows: &[Option<[f64; 2]>]) -> (super::support::Trial, Vec<Option<[f64; 5]>>) {
    let mut trace = vec![None; rows.len() - REACH];
    let trial = replay(&quarter(), rows, 0, |i, w, _| trace[i - REACH] = Some(w));
    trial.report(0, false);
    (trial, trace)
}

#[test]
fn residual_ports_distinguish_constant_shrinkage_from_changing_signs() {
    let run = |step: fn(usize) -> f64| weights(&tape(step, |_| 4.)).0;
    let steady = run(|_| 1.);
    assert_eq!(steady.hindsight, (0.25, 0.));
    assert_eq!(steady.fixed[1].absolute, 0.);
    assert!(steady.graded[2].absolute > 0.);
    let turns = run(|i| if (128..256).contains(&i) { -4. } else { 4. });
    assert_eq!(turns.hindsight, (1., 1024.));
    assert_eq!(turns.fixed[1].absolute, 256. * 3. + 128. * 5.);
    assert!(turns.graded[2].absolute < turns.hindsight.1);
    assert_eq!(turns.graded[4].absolute, 580.);
}

#[test]
fn residual_ports_refit_an_interior_fraction_that_no_endpoint_reveals() {
    // Steps stay below half the proposed four, so leaving the forecast alone
    // wins every receipt while the best fraction moves from 1/4 to 3/8.
    let step = |j| if j < 192 { 1. } else { 1.5 };
    let rows = tape(step, |_| 4.);
    let (trial, trace) = weights(&rows);
    let rolling: Vec<_> = trace.iter().map(|w| w.unwrap()[3]).collect();
    assert!(trace.iter().all(|w| w.unwrap()[2] == 0.));
    // Old and new receipts carry equal adjustments; the 31st new one
    // tips the lower median of 60.
    assert_eq!(rolling[0], 0.);
    assert!(rolling[1..192 + 31].iter().all(|&w| w == 0.25));
    assert!(rolling[192 + 31..].iter().all(|&w| w == 0.375));
    assert_eq!(trial.graded[3].absolute, 1. + 31. * 0.5);
    // The ladder keeps its 15-receipt tier, which the 8th new receipt tips.
    assert_eq!(trial.graded[4].absolute, 1. + 8. * 0.5);
    // Delaying by d costs 1+d initial misses and 31+d half-unit misses.
    let delayed = |t: &super::support::Trial| t.timing.delayed.each_ref().map(|l| l.absolute);
    assert_eq!(delayed(&trial), [18., 106.5]);
    assert_eq!(trial.fixed[1].absolute, 192. * 0.5);
    assert_eq!(trial.hindsight, (0.25, 192. * 0.5));
    // A different future or a lost reading changes nothing issued before it.
    let changed = tape(|j| if j < 200 { step(j) } else { -3. }, |_| 4.);
    assert_eq!(weights(&changed).1[..=200], trace[..=200]);
    let mut lost = rows;
    lost[REACH + 200] = None;
    let (gapped, resumed) = weights(&lost);
    assert_eq!(resumed[..=200], trace[..=200]);
    let first = (201..resumed.len())
        .find(|&j| resumed[j].is_some())
        .unwrap();
    assert_eq!((first, resumed[first].unwrap()[3]), (201 + REACH, 0.));
    // Eight half-unit misses before the gap, then restart at zero on +1.5.
    assert_eq!(delayed(&gapped), [9., 156.5]);
}

#[test]
fn residual_ports_ladder_forgets_every_tier_and_cost_at_a_gap() {
    // Before the gap only the shortest tier forgets its votes over a run of
    // zero proposals, so it alone misses once. After the gap one proposal of
    // 400 outlasts the 15-receipt tier in the longer ones. A kept cost or a
    // kept receipt would then follow a longer tier; a fresh start does not.
    let proposal = |j| match j {
        20..40 => 0.,
        100 => 400.,
        _ => 4.,
    };
    let mut rows = tape(|_| 1., proposal);
    rows[REACH + 60] = None;
    let (_, trace) = weights(&rows);
    assert_eq!(trace[61 + REACH..], weights(&rows[REACH + 61..]).1);
}

#[test]
fn residual_ports_ladder_pays_for_the_old_leader_on_a_tie() {
    // Eight zeros and eight ones cost each tier eight. The short median
    // now predicts one; the other two still predict zero. Reveal zero.
    let run = |last| {
        let mut rows = tape(
            |j| {
                if j < 8 {
                    0.
                } else if j < 16 {
                    1.
                } else {
                    last
                }
            },
            |_| 1.,
        );
        rows.truncate(REACH + 17);
        rows
    };
    let mut rows = run(0.);
    let (trial, trace) = weights(&rows);
    assert_eq!(&trace[16].unwrap()[3..], &[0., 1.]);
    assert_eq!(trial.windows.fixed, [9., 8., 8.]);
    assert_eq!((trial.graded[4].absolute, trial.windows.excess), (9., 1.));

    // Reverse only the last result in a fresh segment. The missing
    // target and the eight fresh rows must contribute no tier costs.
    rows.push(None);
    rows.extend(run(1.));
    let (both, trace) = weights(&rows);
    assert_eq!(both.graded[4].scored, 34);
    assert_eq!(&trace.last().unwrap().unwrap()[3..], &[0., 1.]);
    assert_eq!(both.windows.fixed, [17.; 3]);
    assert_eq!(both.windows.segments, 16.);
    assert_eq!(both.windows.excess, 1.);
    assert_eq!(both.graded[4].absolute, 17.);
}

#[test]
fn residual_ports_hold_one_large_proposal_for_a_window_and_skip_zeros() {
    // A proposal of 400 against a step of one outweighs the window's other
    // 59 proposals together. Sixty zero proposals leave no vote at all.
    let proposal = |j| match j {
        100 => 400.,
        200..260 => 0.,
        _ => 4.,
    };
    let (trial, trace) = weights(&tape(|_| 1., proposal));
    let rolling: Vec<_> = trace.iter().map(|w| w.unwrap()[3]).collect();
    assert!(rolling[1..=100].iter().all(|&w| w == 0.25));
    assert!(rolling[101..=160].iter().all(|&w| w == 1. / 400.));
    assert!(rolling[161..260].iter().all(|&w| w == 0.25));
    assert_eq!(rolling[260..262], [0., 0.25]);
    let [half, frozen] = &trial.fixed;
    assert_eq!(frozen.absolute, 99. + 60.);
    assert!(frozen.absolute < trial.graded[3].absolute);
    assert!(trial.graded[3].absolute < trial.graded[2].absolute);
    assert!(trial.graded[2].absolute < half.absolute);
}

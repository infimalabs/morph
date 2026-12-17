//! Causal comparison using two simulated resets of the same pinned command.
use morph::{
    cubic::{
        CubicStep,
        Orientation::{self, Forward, Reciprocal},
    },
    experimental::pump::tick_at,
};

const DEADLINE: usize = 32;
const LATENCY: usize = 2;
const E: f64 = 0.003;
const RESETS: [f64; 2] = [2.0, 3.0];
const TARIFF_READ: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Case {
    Stable,
    Alias,
    Drift,
    Change,
    NearZero,
    Late,
}

const CASES: [Case; 6] = [
    Case::Stable,
    Case::Alias,
    Case::Drift,
    Case::Change,
    Case::NearZero,
    Case::Late,
];

#[derive(Clone, Copy, Debug)]
enum Rule {
    ResetCarry,
    Shape,
    Residual,
    Window,
    Cusum,
}

const RULES: [Rule; 5] = [
    Rule::ResetCarry,
    Rule::Shape,
    Rule::Residual,
    Rule::Window,
    Rule::Cusum,
];

#[derive(Clone, Debug)]
struct Trial {
    pairs: [[f64; 2]; DEADLINE],
    change: Option<usize>,
}

fn trial(mut seed: u64, case: Case) -> Trial {
    let mut uniform = || {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 32) as f64 / 4_294_967_296.0
    };
    let start = 8 + (7.0 * uniform()) as usize;
    let base = 0.12 + 0.83 * uniform();
    let event = match case {
        Case::Change | Case::NearZero => Some(start),
        Case::Late => Some(DEADLINE - LATENCY),
        _ => None,
    };
    let pairs = std::array::from_fn(|t| {
        let forward = match case {
            Case::Alias => 0.0,
            Case::NearZero => 0.008,
            Case::Drift => base + 0.72 * t.saturating_sub(start) as f64 / DEADLINE as f64,
            _ => base,
        };
        let switched = event.is_some_and(|s| t >= s) || (case == Case::Alias && t >= start);
        let command = if switched {
            // This reciprocal command preserves the first reset exactly, so
            // first-port energy alone is not a distinguishing observation.
            CubicStep::new(-17.0 * forward / (20.0 + 4.0 * forward), Reciprocal)
        } else {
            CubicStep::new(forward, Forward)
        }
        .unwrap();
        RESETS.map(|x| tick_at(x, command).unwrap() + E * (2.0 * uniform() - 1.0))
    });
    Trial {
        pairs,
        change: event,
    }
}

fn charge(family: Orientation, x: f64, y: f64) -> f64 {
    let k = 2.0 * x * x * x + 1.0;
    match family {
        Forward => 3.0 * x * x - k / y,
        Reciprocal => (k - 3.0 * x * x * y) / (2.0 * x * y - x * x),
    }
}

fn feasible(family: Orientation, y: [f64; 2]) -> bool {
    let mut lo: f64 = -2.0;
    let mut hi: f64 = 2.0;
    for (x, y) in RESETS.into_iter().zip(y) {
        let a = charge(family, x, y - E);
        let b = charge(family, x, y + E);
        lo = lo.max(a.min(b));
        hi = hi.min(a.max(b));
    }
    lo <= hi
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Decision {
    alert: Option<usize>,
    refused: usize,
    updates: usize,
}

impl Rule {
    // Declared normalized prices per tracker evaluation, not timings.
    // Four inverse bands cost more than one residual and accumulator.
    fn cpu(self) -> usize {
        match self {
            Self::ResetCarry => 8,
            Self::Shape | Self::Window | Self::Cusum => 3,
            Self::Residual => 2,
        }
    }

    fn decide(self, trial: &Trial, threshold: f64) -> Decision {
        let mut result = Decision::default();
        let mut carry = 0;
        let mut window = [0.0; 4];
        let mut total = 0.0;
        let mut cusum: f64 = 0.0;
        for (capture, &y) in trial.pairs[..DEADLINE - LATENCY].iter().enumerate() {
            let ready = capture + LATENCY;
            result.updates += 1;
            let alarm = match self {
                Self::ResetCarry => {
                    let f = feasible(Forward, y);
                    let r = feasible(Reciprocal, y);
                    result.refused += usize::from(f == r);
                    carry = if r && !f { carry + 1 } else { 0 };
                    carry == 2
                }
                Self::Shape => {
                    let [a, b] = std::array::from_fn(|i| charge(Forward, RESETS[i], y[i]));
                    // Equality of the two inferred forward charges is a
                    // shape invariant over arbitrary same-family charge drift.
                    if (y[0] - 17.0 / 12.0).abs().max((y[1] - 55.0 / 27.0).abs()) < 4.0 * E {
                        result.refused += 1;
                        false
                    } else {
                        (a - b).abs() > threshold * (a.abs() + b.abs())
                    }
                }
                _ => {
                    // Match reset 2 in the old model, then meter the residual
                    // at reset 3. Both controls see both readings, not labels.
                    let q = charge(Forward, RESETS[0], y[0]);
                    let residual = (y[1] - 55.0 / (27.0 - q)) / E;
                    match self {
                        Self::Residual => residual.abs() > threshold,
                        Self::Window => {
                            let slot = &mut window[capture % 4];
                            total += residual - *slot;
                            *slot = residual;
                            capture >= 3 && total.abs() > 4.0 * threshold
                        }
                        Self::Cusum => {
                            cusum = (cusum + residual.abs() - 1.0).max(0.0);
                            cusum > threshold
                        }
                        _ => unreachable!(),
                    }
                }
            };
            if alarm {
                result.alert = Some(ready);
                break;
            }
        }
        result
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Score {
    hits: usize,
    false_alerts: usize,
    misses: usize,
    ineligible: usize,
    delay: usize,
    declined_pairs: usize,
    reads: usize,
    work: usize,
    decision_loss: usize,
}

impl Score {
    fn add(&mut self, rule: Rule, trial: &Trial, decision: Decision) {
        // Every capture was bought on the common schedule. A late delivery
        // is paid for but unavailable. Only detector computation may stop.
        self.reads += 2 * DEADLINE;
        self.work += decision.updates * rule.cpu();
        self.declined_pairs += decision.refused;
        if let Some(t) = trial.change {
            self.ineligible += usize::from(t + LATENCY >= DEADLINE);
            match decision.alert {
                Some(alert) if alert >= t + LATENCY => {
                    self.hits += 1;
                    self.delay += alert - t;
                    self.decision_loss += 25 * (alert - t);
                }
                early_or_none => {
                    self.misses += 1;
                    self.decision_loss += 1000;
                    if early_or_none.is_some() {
                        self.false_alerts += 1;
                        self.decision_loss += 1400;
                    }
                }
            }
        } else if decision.alert.is_some() {
            self.false_alerts += 1;
            self.decision_loss += 1400;
        }
    }

    fn total(&self) -> usize {
        self.decision_loss + self.reads * TARIFF_READ + self.work
    }
}

fn score<'a>(rule: Rule, threshold: f64, trials: impl IntoIterator<Item = &'a Trial>) -> Score {
    let mut out = Score::default();
    for t in trials {
        out.add(rule, t, rule.decide(t, threshold));
    }
    out
}

fn calibrate(rule: Rule, training: &[Trial]) -> f64 {
    let grid: &[f64] = match rule {
        Rule::ResetCarry => &[0.0],
        Rule::Shape => &[0.015, 0.025, 0.04, 0.06, 0.10, 0.20, 0.35],
        _ => &[0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0],
    };
    grid.iter()
        .copied()
        .min_by_key(|&cut| score(rule, cut, training).total())
        .unwrap()
}

#[test]
fn matched_causal_pump_detectors() {
    let training: Vec<_> = CASES
        .into_iter()
        .flat_map(|case| (0..24).map(move |seed| trial(seed, case)))
        .collect();
    let held_out = CASES.map(|case| {
        (1000..1040)
            .map(|seed| trial(seed, case))
            .collect::<Vec<_>>()
    });
    let mut totals = [0; RULES.len()];
    for ((rule, billed), cut) in RULES
        .into_iter()
        .zip(&mut totals)
        .zip(RULES.map(|r| calibrate(r, &training)))
    {
        for (case, held) in CASES.into_iter().zip(&held_out) {
            let stats = score(rule, cut, held);
            assert_eq!(stats.reads, 40 * 2 * DEADLINE);
            if case == Case::Late {
                assert_eq!((stats.ineligible, stats.hits, stats.misses), (40, 0, 40));
            }
            if matches!(rule, Rule::ResetCarry) {
                match case {
                    Case::Stable | Case::Drift | Case::Alias => assert_eq!(stats.false_alerts, 0),
                    Case::Change => assert_eq!((stats.hits, stats.false_alerts), (40, 0)),
                    Case::NearZero => assert_eq!((stats.hits, stats.misses), (0, 40)),
                    _ => {}
                }
                if case == Case::Alias || case == Case::NearZero {
                    assert!(stats.declined_pairs > 0);
                }
            }
            *billed += stats.total();
            println!(
                "{rule:?} cut={cut:.3} {case:?} {stats:?} total={}",
                stats.total()
            );
        }
        // Even an unphysical edit to a reply delivered at the deadline or
        // later cannot influence decisions, refusal or paid CPU work.
        let late = trial(1000, Case::Late);
        let mut changed = late.clone();
        changed.pairs[DEADLINE - LATENCY..].fill([0.0, 0.0]);
        assert_eq!(rule.decide(&late, cut), rule.decide(&changed, cut));
    }
    assert!(totals[2] < totals[0] && totals[2] < totals[1]);
    let comparison = totals[0].cmp(totals[2..].iter().min().unwrap());
    println!(
        "held-out billed totals {totals:?}; reset/carry vs strongest ordinary control: {comparison:?}"
    );
}

//! A rolling-origin scorer. All forecasts entering the target's ring slot
//! are immutable; arrival scores them before it can change any learner.
#[path = "horizons/ceiling.rs"]
mod ceiling;
use super::chart::{Chart, Math, Model, Point, ZERO, point, sub};
use super::exact::int;
use super::recorded;
use super::runner::{HISTORY, Issued, Mode, Runner};
use std::{array, collections::VecDeque};

const HORIZONS: [usize; 4] = [1, 2, 4, 8];
const FAR: usize = HORIZONS[HORIZONS.len() - 1];
const ARMS: [&str; 5] = [
    "split allowed",
    "unsplit",
    "frozen first plane",
    "trend",
    "persistence",
];

type Axes = [[i128; 2]; 2];
const MIX: Axes = [[2, 1], [1, 3]];
const REMIX: Axes = [[3, 1], [1, 2]];
const CAMERA_EDGE: usize = 20;
const ALIAS_EDGE: usize = 16;

fn mixture(t: usize, seed: [i128; 2], change_camera: bool) -> Point {
    // Two scalar laws, a'=a+2 and b'=-b; neither law observes the other.
    let a = seed[0] + 2 * t as i128;
    let b = if t.is_multiple_of(2) {
        seed[1]
    } else {
        -seed[1]
    };
    let [u, v] = camera(t, change_camera);
    point(array::from_fn(|i| a * u[i] + b * v[i]))
}

fn camera(t: usize, change: bool) -> Axes {
    if change && t >= CAMERA_EDGE {
        REMIX
    } else {
        MIX
    }
}

fn alias(t: usize, forks: bool) -> Point {
    let y = if forks && t >= ALIAS_EDGE {
        (t % 2 * 2) as i128 - 1
    } else {
        0
    };
    point([t as i128, y])
}

fn rollout(model: Model, mut p: Point, steps: usize, work: &mut usize) -> Math<Option<Point>> {
    for _ in 0..steps {
        *work += 1;
        let Some(next) = model.predict(p)? else {
            return Ok(None);
        };
        p = next;
    }
    Ok(Some(p))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Commitment {
    origin: usize,
    target: usize,
    support: Option<Chart>,
    split: bool,
    prediction: Option<Point>,
    fallback: Point,
}

#[derive(Default)]
struct Loss {
    scored: usize,
    issued: usize,
    exact: usize,
    issue_error: f64,
    filled_error: f64,
}

fn error(a: Point, b: Point) -> Math<f64> {
    Ok(sub(a, b)?
        .into_iter()
        .map(|q| {
            let (n, d) = q.parts();
            n.unsigned_abs() as f64 / d as f64
        })
        .sum())
}

impl Loss {
    fn settle(&mut self, c: Commitment, actual: Point) -> Math<()> {
        self.scored += 1;
        if let Some(read) = c.prediction {
            self.issued += 1;
            self.exact += usize::from(read == actual);
            let e = error(read, actual)?;
            self.issue_error += e;
            self.filled_error += e;
        } else {
            self.filled_error += error(c.fallback, actual)?;
        }
        Ok(())
    }
}

#[derive(Default)]
struct Past {
    inspected: usize,
    reconstructed: usize,
    origins: [usize; 3],
    splits: usize,
    axes_agree: usize,
}

impl Past {
    fn note(&mut self, model: Model, tape: &VecDeque<Point>, axes: Option<Axes>) -> Math<()> {
        self.origins[model.chart.rank] += 1;
        self.splits += usize::from(model.split);
        if let Some(axes) = axes.filter(|_| model.split) {
            // Axes are scorer-only; agreement permits permutation, rescaling
            // and sign. It does not identify a latent origin or label.
            let [a, b] = model.chart.basis;
            let [u, v] = axes.map(point);
            let parallel = |p: Point, q: Point| -> Math<bool> {
                Ok(p[0].try_mul(q[1])? == p[1].try_mul(q[0])?)
            };
            self.axes_agree += usize::from(
                (parallel(a, u)? && parallel(b, v)?) || (parallel(a, v)? && parallel(b, u)?),
            );
        }
        for &p in tape {
            self.inspected += 1;
            let (q, residual) = model.chart.read(p)?;
            self.reconstructed += usize::from(residual == ZERO && model.chart.lift(q)? == p);
        }
        Ok(())
    }
}

struct Arm {
    learner: Option<Runner>,
    issued: Issued,
    freeze: bool,
    trend: bool,
    frozen: Option<Model>,
    slots: [[Option<Commitment>; HORIZONS.len()]; FAR],
    losses: [[Loss; 2]; HORIZONS.len()],
    past: Past,
    rollout_steps: usize,
    rollout_exhausted: usize,
}

impl Arm {
    fn new(i: usize) -> Self {
        Self {
            learner: [
                Some(Mode::Adaptive),
                Some(Mode::Unsplit),
                Some(Mode::Unsplit),
                None,
                None,
            ][i]
                .map(Runner::new),
            issued: Issued::default(),
            freeze: i == 2,
            trend: i == 3,
            frozen: None,
            slots: [[None; HORIZONS.len()]; FAR],
            losses: array::from_fn(|_| array::from_fn(|_| Loss::default())),
            past: Past::default(),
            rollout_steps: 0,
            rollout_exhausted: 0,
        }
    }

    fn accept(&mut self, t: usize, p: Point) -> Math<Option<Model>> {
        if let Some(m) = self.frozen {
            return Ok(Some(m));
        }
        let Some(learner) = &mut self.learner else {
            return Ok(None);
        };
        learner.receive(self.issued, t as u64, p)?;
        self.issued = learner.issue()?;
        if self.freeze {
            self.frozen = learner.active.filter(|m| m.chart.rank == 2);
            Ok(self.frozen)
        } else {
            Ok(learner.active)
        }
    }

    fn commit(
        &mut self,
        t: usize,
        p: Point,
        previous: Option<Point>,
        model: Option<Model>,
    ) -> Math<()> {
        let increment = if self.trend {
            previous.map(|q| sub(p, q)).transpose()?
        } else {
            None
        };
        // The live learner already issued h=1 for its next receipt.
        // The frozen control has stopped issuing through its learner.
        let (mut stepped, mut last_h) = if self.freeze {
            (model.map(|_| p), 0)
        } else {
            (self.issued.primary.map(|f| f.read), 1)
        };
        for (i, h) in HORIZONS.into_iter().enumerate() {
            let prediction = if let Some(m) = model {
                if let Some(start) = stepped {
                    stepped = match rollout(m, start, h - last_h, &mut self.rollout_steps) {
                        Ok(read) => read,
                        Err(_) => {
                            self.rollout_exhausted += 1;
                            None
                        }
                    };
                }
                stepped
            } else if let Some(velocity) = increment {
                let ahead = |k: usize| p[k].try_add(velocity[k].try_mul(int(h as i128))?);
                Some([ahead(0)?, ahead(1)?])
            } else if self.learner.is_none() {
                Some(p)
            } else {
                None
            };
            let target = t + h;
            self.slots[target % FAR][i] = Some(Commitment {
                origin: t,
                target,
                support: model.map(|m| m.chart),
                split: model.is_some_and(|m| m.split),
                prediction,
                fallback: p,
            });
            last_h = h;
        }
        Ok(())
    }

    fn step(
        &mut self,
        t: usize,
        p: Point,
        tape: &VecDeque<Point>,
        scored: bool,
        edge: Option<usize>,
        axes: Option<Axes>,
    ) -> Math<()> {
        for (i, c) in self.slots[t % FAR].iter_mut().enumerate() {
            if let Some(c) = c.take() {
                debug_assert_eq!(c.target, t);
                if scored {
                    let transition = edge.is_some_and(|e| e <= t && t < e + FAR);
                    self.losses[i][usize::from(transition)].settle(c, p)?;
                }
            }
        }
        let model = self.accept(t, p)?;
        if scored && let Some(model) = model {
            self.past.note(model, tape, axes)?;
        }
        self.commit(t, p, tape.iter().rev().nth(1).copied(), model)
    }
}

#[derive(Default)]
struct Paired {
    common: usize,
    different: usize,
    loss: [f64; 2],
}

struct Comparison {
    tape: VecDeque<Point>,
    arms: [Arm; ARMS.len()],
    paired: [Paired; HORIZONS.len()],
}

impl Comparison {
    fn new() -> Self {
        Self {
            tape: VecDeque::with_capacity(HISTORY),
            arms: array::from_fn(Arm::new),
            paired: array::from_fn(|_| Paired::default()),
        }
    }

    fn step(
        &mut self,
        t: usize,
        p: Point,
        warm: usize,
        edge: Option<usize>,
        axes: Option<Axes>,
    ) -> Math<()> {
        if t >= warm {
            for (i, paired) in self.paired.iter_mut().enumerate() {
                let [Some(split), Some(joint)] = [0, 1].map(|a| self.arms[a].slots[t % FAR][i])
                else {
                    continue;
                };
                if let (Some(a), Some(b)) = (split.prediction, joint.prediction)
                    && split.support.map(|c| c.rank) == joint.support.map(|c| c.rank)
                {
                    paired.common += 1;
                    paired.different += usize::from(a != b);
                    paired.loss[0] += error(a, p)?;
                    paired.loss[1] += error(b, p)?;
                }
            }
        }
        if self.tape.len() == HISTORY {
            self.tape.pop_front();
        }
        self.tape.push_back(p);
        for arm in &mut self.arms {
            arm.step(t, p, &self.tape, t >= warm, edge, axes)?;
        }
        Ok(())
    }

    fn report(&self, name: &str) {
        println!("=== {name} ===");
        for (label, arm) in ARMS.into_iter().zip(&self.arms) {
            let p = &arm.past;
            println!(
                "{label}: retrospective support reconstructions {}/{}; identified origins rank [0,1,2]={:?}, split={}, matching planted axes={}",
                p.reconstructed, p.inspected, p.origins, p.splits, p.axes_agree
            );
            if let Some(learner) = &arm.learner {
                let a = &learner.account;
                println!(
                    "  work: suffix fits={}, split attempts={}, one-step transition mul-adds={}, rollout steps attempted={}, rollout arithmetic refusals={}",
                    a.suffix_fits,
                    a.split_attempts,
                    a.transition_multiply_adds,
                    arm.rollout_steps,
                    arm.rollout_exhausted
                );
            }
            let unscored_tail: usize = arm.slots.iter().flatten().filter(|c| c.is_some()).count();
            println!("  targets beyond end of tape, not scored: {unscored_tail}");
            for (h, partitions) in HORIZONS.into_iter().zip(&arm.losses) {
                for (segment, l) in ["stable", "transition"].into_iter().zip(partitions) {
                    if l.scored != 0 {
                        println!(
                            "  h={h} {segment}: issued={}/{} abstained={} exact={} issued_abs={:.3} filled_abs={:.3}",
                            l.issued,
                            l.scored,
                            l.scored - l.issued,
                            l.exact,
                            l.issue_error,
                            l.filled_error
                        );
                    }
                }
            }
        }
        for (h, p) in HORIZONS.into_iter().zip(&self.paired) {
            println!(
                "  equal-rank, both issued h={h}: paired={} different={} split/joint_abs={:.3?}",
                p.common, p.different, p.loss
            );
        }
    }
}

fn transfer() -> Math<Option<[usize; 2]>> {
    let tape: [Point; 6] = array::from_fn(|t| mixture(t, [3, 5], false));
    let Some(joint) = Model::fit(&tape, &mut 0)? else {
        return Ok(None);
    };
    let Ok(split) = joint.split()? else {
        return Ok(None);
    };
    let mut exact = [0; 2];
    for seed in [[-11, -9], [8, -4], [20, 11]] {
        let start = mixture(0, seed, false);
        let targets = HORIZONS.map(|h| {
            [
                rollout(split, start, h, &mut 0),
                rollout(joint, start, h, &mut 0),
            ]
        });
        for (h, reads) in HORIZONS.into_iter().zip(targets) {
            let actual = Some(mixture(h, seed, false));
            for (count, prediction) in exact.iter_mut().zip(reads) {
                *count += usize::from(prediction? == actual);
            }
        }
    }
    Ok(Some(exact))
}

pub(super) fn run() -> Math<()> {
    println!(
        "Targets at horizons {HORIZONS:?}; transition = first {FAR} target ticks from a planted edge. Split/unsplit have the same {HISTORY}-receipt retention bound and suffix-fit limit, at most one optional split attempt per tick. Fills use persistence frozen at issue, not at target. Absolute errors sum both observed coordinates; exact matches exclude fills. Retrospective support is not scored as a forecast."
    );
    if let Some(exact) = transfer()? {
        println!("No-refit transfer to 3 unseen seeds, 4 horizons: exact split/joint={exact:?}/12");
    } else {
        println!("No-refit transfer refused: the training prefix did not identify a split");
    }
    for (name, seed, change) in [
        ("transfer: phase +", [3, 5], false),
        ("transfer: phase -", [-11, -9], false),
        ("camera switch", [8, -4], true),
    ] {
        let mut c = Comparison::new();
        for t in 0..40 {
            c.step(
                t,
                mixture(t, seed, change),
                0,
                change.then_some(CAMERA_EDGE),
                Some(camera(t, change)),
            )?;
        }
        c.report(name);
        ceiling::Generator::Mixed {
            seed,
            switch: change,
        }
        .report(40);
    }
    for forks in [false, true] {
        let mut c = Comparison::new();
        for t in 0..32 {
            c.step(t, alias(t, forks), 0, Some(ALIAS_EDGE), None)?;
        }
        c.report(if forks {
            "common prefix: concealed direction appears"
        } else {
            "common prefix: line continues"
        });
        ceiling::Generator::Line { fork: forks }.report(32);
    }
    let mut c = [Comparison::new(), Comparison::new()];
    for (t, pair) in recorded::receipts().enumerate() {
        for (comparison, p) in c.iter_mut().zip(pair) {
            comparison.step(t, p, recorded::WARMUP, None, None)?;
        }
    }
    for (case, name) in c
        .iter()
        .zip(["Google counts: classes 0/1", "Google counts: classes 2/3"])
    {
        case.report(name);
        println!("  planted generator ceiling: unavailable on recorded observations");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacing_future_words_cannot_revise_committed_support_or_read() {
        let trace = |forks| {
            let mut c = Comparison::new();
            let mut snapshots = Vec::new();
            for t in 0..32 {
                c.step(t, alias(t, forks), 0, Some(ALIAS_EDGE), None)
                    .unwrap();
                snapshots.push(c.arms.each_ref().map(|a| a.slots));
            }
            snapshots
        };
        let a = trace(false);
        let b = trace(true);
        assert_eq!(a[..ALIAS_EDGE], b[..ALIAS_EDGE]);
        assert_ne!(a[ALIAS_EDGE..], b[ALIAS_EDGE..]);
        // At the last shared origin the fit commits to the line, on *both*
        // tapes. Only the privileged generator can anticipate the first fork.
        let origin = ALIAS_EDGE - 1;
        let fitted = a[origin][0][ALIAS_EDGE % FAR][0].unwrap().prediction;
        assert_eq!(fitted, Some(alias(ALIAS_EDGE, false)));
        for fork in [false, true] {
            let generator = ceiling::Generator::Line { fork };
            let prediction = generator.predict([origin as i128, 0], origin, 1);
            assert_eq!(prediction, alias(ALIAS_EDGE, fork));
            assert_eq!(Some(prediction) == fitted, !fork);
        }
    }

    #[test]
    fn same_exact_transition_transfers_to_unseen_seeds_in_either_basis() {
        assert_eq!(transfer().unwrap(), Some([12, 12]));
    }

    #[test]
    fn an_abstaining_forecast_fills_from_its_origin_not_its_target() {
        let mut c = Comparison::new();
        for t in 0..=4 {
            c.step(t, point([t as i128, 0]), 4, None, None).unwrap();
        }
        let loss = &c.arms[0].losses[2][0];
        assert_eq!((loss.scored, loss.issued, loss.filled_error), (1, 0, 4.));
    }
}

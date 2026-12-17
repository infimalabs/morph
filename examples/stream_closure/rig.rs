//! The marked topology is supplied. Each chart learns its own local motion.
#[path = "rig/clocks.rs"]
pub(super) mod clocks;
#[path = "rig/depth.rs"]
pub(super) mod depth;
#[path = "rig/flat.rs"]
mod flat;
#[path = "rig/human.rs"]
pub(super) mod human;
#[path = "rig/transfer.rs"]
mod transfer;

use super::chart::{Math, Point, add, point, sub};
use super::exact::{Q, int};
use super::runner::{HISTORY, Issued, Mode, Outcome, Runner, Settled};
use flat::Flat;
use std::mem::size_of_val;

const LIFT: u64 = 24;
const CONTRACT: u64 = 40;
const STALE: u64 = 64;
const OCCLUDED: u64 = 69;
const END: u64 = 82;
const AXES: [Point; 4] = [
    point_const(1, 0),
    point_const(0, 1),
    point_const(-1, 0),
    point_const(0, -1),
];
type Marks = [Point; 3];

const fn point_const(x: i128, y: i128) -> Point {
    [int(x), int(y)]
}

#[derive(Clone, Copy)]
enum Camera {
    Native,
    Sheared,
}

impl Camera {
    fn observe(self, [x, y]: Point) -> Math<Point> {
        Ok(match self {
            Self::Native => [x, y],
            Self::Sheared => [
                x.try_add(y.try_add(y)?)?.try_add(int(100))?,
                y.try_sub(int(7))?,
            ],
        })
    }

    fn calibrate(self, [x, y]: Point) -> Math<Point> {
        Ok(match self {
            Self::Native => [x, y],
            Self::Sheared => {
                let y = y.try_add(int(7))?;
                [x.try_sub(int(100))?.try_sub(y.try_add(y)?)?, y]
            }
        })
    }
}

fn perpendicular([x, y]: Point) -> Math<Point> {
    Ok([int(0).try_sub(y)?, x])
}

fn dot([x, y]: Point, [a, b]: Point) -> Math<Q> {
    x.try_mul(a)?.try_add(y.try_mul(b)?)
}

fn attach(origin: Point, axis: Point, local: Point) -> Math<Point> {
    let [x, y] = axis;
    let [u, v] = perpendicular(axis)?;
    add(origin, [dot(local, [x, u])?, dot(local, [y, v])?])
}

fn relative(p: Point, origin: Point, axis: Point) -> Math<Point> {
    let delta = sub(p, origin)?;
    Ok([dot(delta, axis)?, dot(delta, perpendicular(axis)?)?])
}

fn world(root: Point, axis: Point, local: Point) -> Math<Marks> {
    let hinge = add(root, axis)?;
    Ok([root, hinge, attach(hinge, axis, local)?])
}

fn truth(t: u64, lift: bool) -> Math<Marks> {
    let x = i128::from(t);
    let local = match t {
        0..12 => [2, 0],
        12..LIFT => [x - 10, 0],
        LIFT..CONTRACT if lift => [x - 10, 1 << (t - LIFT)],
        LIFT..CONTRACT => [x - 10, 0],
        CONTRACT..56 => [x - 10, 5],
        _ => [43 - 2 * (x - 56), 5],
    };
    world(point([x, 0]), AXES[(t % 4) as usize], point(local))
}

#[derive(Clone, Copy)]
struct Receipt {
    tick: u64,
    read: Point,
}

type Observed = [Option<Receipt>; 3];

fn observe(camera: Camera, t: u64, marks: Marks, stale_hinge: Option<Point>) -> Math<Observed> {
    let [root, hinge, joint] = marks;
    Ok([
        Some(Receipt {
            tick: t,
            read: camera.observe(root)?,
        }),
        Some(Receipt {
            tick: t - u64::from(stale_hinge.is_some()),
            read: camera.observe(stale_hinge.unwrap_or(hinge))?,
        }),
        if t == OCCLUDED {
            None
        } else {
            Some(Receipt {
                tick: t,
                read: camera.observe(joint)?,
            })
        },
    ])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Evidence {
    Complete,
    Stale,
    Occluded,
    BadPose,
}

#[derive(Default)]
struct Work {
    calibrated_marks: usize,
    local_reads: usize,
    world_predictions: usize,
}

fn localize(
    t: u64,
    camera: Camera,
    receipts: Observed,
    work: &mut Work,
) -> Math<([Option<Point>; 3], Evidence)> {
    let mut present = [None; 3];
    let mut evidence = Evidence::Complete;
    for (out, receipt) in present.iter_mut().zip(receipts) {
        match receipt {
            Some(r) if r.tick == t => {
                *out = Some(camera.calibrate(r.read)?);
                work.calibrated_marks += 1;
            }
            Some(_) => evidence = Evidence::Stale,
            None if evidence == Evidence::Complete => evidence = Evidence::Occluded,
            None => (),
        }
    }
    let [root, hinge, joint] = present;
    let (Some(r), Some(h)) = (root, hinge) else {
        return Ok(([root, None, None], evidence));
    };
    let axis = sub(h, r)?;
    if !AXES.contains(&axis) {
        return Ok(([root, None, None], Evidence::BadPose));
    }
    let local = if let Some(p) = joint {
        work.local_reads += 1;
        Some(relative(p, h, axis)?)
    } else {
        None
    };
    Ok(([root, Some(axis), local], evidence))
}

struct Stack {
    charts: [Runner; 3],
    work: Work,
}

impl Stack {
    fn new() -> Self {
        Self {
            charts: std::array::from_fn(|_| Runner::new(Mode::Unsplit)),
            work: Work::default(),
        }
    }

    fn issue(&mut self, camera: Camera, t: u64) -> Math<([Issued; 3], Option<Marks>)> {
        let [root, axis, local] = [
            self.charts[0].issue()?,
            self.charts[1].issue()?,
            self.charts[2].issue()?,
        ];
        let read = |issued: Issued| {
            issued
                .primary
                .filter(|_| issued.tick == Some(t))
                .map(|f| f.read)
        };
        let marks = match (read(root), read(axis), read(local)) {
            (Some(root), Some(axis), Some(local)) if AXES.contains(&axis) => {
                let [r, h, p] = world(root, axis, local)?;
                self.work.world_predictions += 1;
                Some([camera.observe(r)?, camera.observe(h)?, camera.observe(p)?])
            }
            _ => None,
        };
        Ok(([root, axis, local], marks))
    }

    fn receive(
        &mut self,
        t: u64,
        camera: Camera,
        issued: [Issued; 3],
        observed: Observed,
    ) -> Math<(Evidence, [Option<Settled>; 3])> {
        let (local, evidence) = localize(t, camera, observed, &mut self.work)?;
        let mut settled = [None, None, None];
        for (((runner, receipt), issue), result) in self
            .charts
            .iter_mut()
            .zip(local)
            .zip(issued)
            .zip(&mut settled)
        {
            if let Some(p) = receipt {
                *result = Some(runner.receive(issue, t, p)?);
            }
            // A chart issues only for the next tick. Its next delivered word
            // explicitly clears its evidence across any absent tick.
        }
        Ok((evidence, settled))
    }
}

fn canonical(camera: Camera, marks: Marks) -> Math<Marks> {
    let [r, h, p] = marks;
    Ok([
        camera.calibrate(r)?,
        camera.calibrate(h)?,
        camera.calibrate(p)?,
    ])
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Score {
    exact: usize,
    wrong: usize,
    abstained: usize,
    filled_error: QScore,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct QScore(Q);
impl Default for QScore {
    fn default() -> Self {
        Self(int(0))
    }
}

impl Score {
    fn record<const M: usize>(
        &mut self,
        prediction: Option<[Point; M]>,
        fallback: Option<[Point; M]>,
        target: [Point; M],
    ) -> Math<()> {
        match prediction {
            Some(m) if m == target => self.exact += 1,
            Some(_) => self.wrong += 1,
            None => self.abstained += 1,
        }
        if let Some(predicted) = prediction.or(fallback) {
            self.filled_error.0 = self.filled_error.0.try_add(distance(predicted, target)?)?;
        }
        Ok(())
    }
}

fn distance<const M: usize>(given: [Point; M], actual: [Point; M]) -> Math<Q> {
    let mut error = int(0);
    for (given, actual) in given
        .into_iter()
        .flatten()
        .zip(actual.into_iter().flatten())
    {
        let delta = given.try_sub(actual)?;
        error = if delta < int(0) {
            error.try_sub(delta)?
        } else {
            error.try_add(delta)?
        };
    }
    Ok(error)
}

#[derive(Debug, PartialEq, Eq)]
struct Step {
    forecast: [Option<Marks>; 2],
    evidence: Evidence,
    outcomes: [Option<Outcome>; 3],
    rank: [Option<usize>; 3],
    child_admission: Option<(Option<usize>, usize)>,
}

fn replay(camera: Camera, lift: bool, mut report: impl FnMut(u64, &Step)) -> Math<Replay> {
    let mut stack = Stack::new();
    let mut flat = Flat::<3, 6, 7>::new();
    let mut scores = [Score::default(); 2];
    let mut peaks = [0; 2];
    let mut fallback = None;
    for t in 0..END {
        let (issued, prediction) = stack.issue(camera, t)?;
        let joint = flat.issue()?;
        let forecast = [prediction, joint.primary]
            .map(|guess| guess.map(|p| canonical(camera, p)).transpose());
        let [a, b] = forecast;
        let forecast = [a?, b?];

        // Source and scorer first see the target here. Neither learner gets
        // the missing marks or any generator phase, rank, or switch labels.
        let target = truth(t, lift)?;
        let stale_hinge = if t == STALE {
            Some(truth(t - 1, lift)?[1])
        } else {
            None
        };
        let observed = observe(camera, t, target, stale_hinge)?;
        if t > 0 {
            for (score, prediction) in scores.iter_mut().zip(forecast) {
                score.record(prediction, fallback, target)?;
            }
        }
        let [r, h, p] = observed.map(|r| r.filter(|r| r.tick == t).map(|r| r.read));
        let all = match (r, h, p) {
            (Some(r), Some(h), Some(p)) => Some([r, h, p]),
            _ => None,
        };
        if let Some(full) = all {
            fallback = Some(canonical(camera, full)?);
        }
        flat.receive(joint, all)?;
        let (evidence, verdicts) = stack.receive(t, camera, issued, observed)?;
        let rank = stack
            .charts
            .each_ref()
            .map(|r| r.active.map(|m| m.chart.rank));
        let child_admission = verdicts[2]
            .as_ref()
            .filter(|s| s.changed)
            .map(|s| (s.from_rank, s.kept.unwrap().chart.rank));
        report(
            t,
            &Step {
                forecast,
                evidence,
                outcomes: verdicts.map(|v| v.map(|s| s.outcome)),
                rank,
                child_admission,
            },
        );
        peaks[0] = peaks[0].max(stack.charts.iter().map(Runner::live_words).sum());
        peaks[1] = peaks[1].max(flat.live_words());
    }
    Ok(Replay {
        scores,
        peaks,
        stack_fits: stack.charts.iter().map(|r| r.account.suffix_fits).sum(),
        stack_updates: stack
            .charts
            .iter()
            .map(|r| r.account.transition_multiply_adds)
            .sum(),
        stack_bytes: size_of_val(&stack)
            + stack
                .charts
                .iter()
                .map(Runner::history_bytes)
                .sum::<usize>(),
        flat_fits: flat.fits,
        flat_work: [flat.fit_work, flat.issue_work],
        flat_bytes: size_of_val(&flat) + flat.history_bytes(),
        transforms: stack.work,
    })
}

struct Replay {
    scores: [Score; 2],
    peaks: [usize; 2],
    stack_fits: usize,
    stack_updates: usize,
    stack_bytes: usize,
    flat_fits: usize,
    flat_work: [usize; 2],
    flat_bytes: usize,
    transforms: Work,
}

pub(super) fn run() -> Math<()> {
    println!(
        "Same {HISTORY} ticks and shared ceiling of {} suffix probes per tick. Local chart ranks are not a joint rank.",
        3 * (HISTORY - 1)
    );
    let native = replay(Camera::Native, true, |t, s| {
        if s.child_admission.is_some()
            || s.evidence != Evidence::Complete
            || s.outcomes[2].is_some_and(|o| {
                matches!(
                    o,
                    Outcome::OutsideSupport | Outcome::WrongDynamics | Outcome::Missing
                )
            })
        {
            println!(
                "{t:2} {:?} rank={:?} child={:?} admitted={:?}",
                s.evidence, s.rank, s.outcomes[2], s.child_admission
            );
        }
    })?;
    let recharted = replay(Camera::Sheared, true, |_, _| ())?;
    assert_eq!(native.scores, recharted.scores);
    for ((name, score), words) in ["stack", "flat"]
        .into_iter()
        .zip(native.scores)
        .zip(native.peaks)
    {
        println!(
            "{name}: exact={} wrong={} abstain={} filled L1={:?} peak persistent rational words={words}",
            score.exact, score.wrong, score.abstained, score.filled_error.0
        );
    }
    println!(
        "stack: fits={} transition multiply-adds={} persistent bytes={} calibration reads={} localizations={} whole recompositions={}",
        native.stack_fits,
        native.stack_updates,
        native.stack_bytes,
        native.transforms.calibrated_marks,
        native.transforms.local_reads,
        native.transforms.world_predictions
    );
    println!(
        "flat: fits={} fit/issue row operations={:?} persistent bytes={}",
        native.flat_fits, native.flat_work, native.flat_bytes
    );
    println!(
        "Held issuance slots: stack {} B plus joint output, flat {} B. No temporary solver workspace, runtime or CPU comparison.",
        std::mem::size_of::<[Issued; 3]>(),
        std::mem::size_of::<flat::Issued<3>>()
    );
    println!("Scores preserved in a translated, sheared world chart.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steps(camera: Camera, lift: bool) -> Math<Vec<Step>> {
        let mut steps = Vec::new();
        replay(camera, lift, |_, step| {
            steps.push(Step {
                forecast: step.forecast,
                evidence: step.evidence,
                outcomes: step.outcomes,
                rank: step.rank,
                child_admission: step.child_admission,
            })
        })?;
        Ok(steps)
    }

    #[test]
    fn child_changes_rank_under_a_continuously_predictive_parent() -> Math<()> {
        let s = steps(Camera::Native, true)?;
        assert_eq!(s[10].rank, [Some(1), Some(2), Some(0)]);
        assert_eq!(s[LIFT as usize].outcomes[2], Some(Outcome::OutsideSupport));
        assert!(
            s[LIFT as usize..CONTRACT as usize]
                .iter()
                .any(|s| s.child_admission == Some((Some(1), 2)))
        );
        assert!(
            s[CONTRACT as usize..56]
                .iter()
                .any(|s| s.child_admission == Some((Some(2), 1)))
        );
        assert_eq!(s[56].outcomes[2], Some(Outcome::WrongDynamics));
        assert!(s[24..64].iter().all(
            |s| s.outcomes[0] == Some(Outcome::Match) && s.outcomes[1] == Some(Outcome::Match)
        ));
        assert_eq!(s[58..64].last().unwrap().rank[2], Some(1));
        Ok(())
    }

    #[test]
    fn a_missing_or_stale_mark_does_not_become_new_evidence() -> Math<()> {
        let s = steps(Camera::Native, true)?;
        for (t, reason) in [(STALE, Evidence::Stale), (OCCLUDED, Evidence::Occluded)] {
            let tick = t as usize;
            assert_eq!(s[tick].evidence, reason);
            assert_eq!(s[tick].outcomes[2], None);
            assert_eq!(s[tick + 1].outcomes[2], Some(Outcome::Missing));
            assert_eq!(s[tick + 1].forecast[0], None);
            assert_eq!(s[tick + 1].outcomes[0], Some(Outcome::Match));
        }
        assert_eq!(s.last().unwrap().forecast[0], Some(truth(END - 1, true)?));
        Ok(())
    }

    #[test]
    fn world_shear_and_unseen_suffix_do_not_change_causal_records() -> Math<()> {
        let native = steps(Camera::Native, true)?;
        assert_eq!(steps(Camera::Sheared, true)?, native);
        let fork = steps(Camera::Native, false)?;
        assert_eq!(native[..LIFT as usize], fork[..LIFT as usize]);
        assert_eq!(native[LIFT as usize].forecast, fork[LIFT as usize].forecast);
        assert_ne!(
            native[LIFT as usize].outcomes[2],
            fork[LIFT as usize].outcomes[2]
        );
        Ok(())
    }
}

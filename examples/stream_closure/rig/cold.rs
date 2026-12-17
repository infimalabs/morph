//! Drop the distal chart (including its local receipt window) rather than masking its output.
#[path = "challenge.rs"]
mod challenge;
use super::*;
use crate::rig::flat::Issued as FlatIssue;
use std::collections::VecDeque;

const TICKS: u64 = 96;
const QUIET: usize = 5;
const TRIAL: u64 = 12;
type Pose = [Option<Receipt>; 4];

#[derive(Clone, Copy, Debug)]
enum Tape {
    Alternating,
    RigidDwell,
    DistalGap,
    DeepDwell,
}
impl Tape {
    fn frame(self, t: u64) -> Math<(Markers, bool)> {
        let moving = match self {
            Self::Alternating => (t / 6) % 2 == 1,
            Self::RigidDwell => (60..80).contains(&t),
            Self::DistalGap | Self::DeepDwell => (16..80).contains(&t),
        };
        let u = if moving {
            [[2, 0], [4, 0], [2, 1]][(t % 3) as usize]
        } else {
            [2, 0]
        };
        let w = if moving {
            [[3, 0], [2, 1], [1, 0], [2, -1]][(t % 4) as usize]
        } else {
            [2, 0]
        };
        let axis = AXES[(t % 4) as usize];
        let [r, h, p] = world(point([t.into(), 0]), axis, point(u))?;
        Ok((
            [r, h, p, attach(p, axis, point(w))?],
            matches!(self, Self::DistalGap) && (38..46).contains(&t),
        ))
    }
}

#[derive(Clone, Copy, Debug)]
enum Arm {
    Deep,
    Warm,
    Cold(usize),
    Challenge,
    RefusalChallenge,
}

#[derive(Default)]
struct Bill {
    score: Score,
    startup: Score,
    startup_ticks: usize,
    wrist: Score,
    cold_wrist: Score,
    entry_lags: Vec<u64>,
    flat_updates: usize,
    fits: usize,
    transitions: usize,
    flat_ops: usize,
    locals: usize,
    worlds: usize,
    markers: usize,
    rereads: usize,
    starts: usize,
    drops: usize,
    dormant: usize,
    peak: usize,
    word_ticks: usize,
}
impl Bill {
    // Illustrative tariff only. One unit per count, one per unit of all-target L1.
    fn base(&self) -> i128 {
        let (n, d) = self.score.filled_error.0.parts();
        assert_eq!(d, 1);
        n + (self.fits
            + self.transitions
            + self.flat_ops
            + self.locals
            + self.worlds
            + self.markers
            + self.rereads * 2
            + self.starts) as i128
    }
}

fn calibrate(t: u64, raw: Pose) -> Math<[Option<Point>; 4]> {
    let mut p = [None; 4];
    for (out, r) in p.iter_mut().zip(raw) {
        if let Some(r) = r.filter(|r| r.tick == t) {
            *out = Some(Camera::Native.calibrate(r.read)?);
        }
    }
    Ok(p)
}

fn issue(chart: &Runner, bill: &mut Bill) -> Math<Issued> {
    let i = chart.issue()?;
    for p in [i.primary, i.trial].into_iter().flatten() {
        if let Some(m) = p.chart {
            bill.transitions += m.multiply_adds();
        }
    }
    Ok(i)
}
fn update(chart: &mut Runner, i: Issued, t: u64, p: Point, bill: &mut Bill) -> Math<()> {
    let before = chart.account.suffix_fits;
    chart.receive(i, t, p)?;
    bill.fits += chart.account.suffix_fits - before;
    Ok(())
}

#[derive(Default)]
struct ColdWindow {
    archive: VecDeque<(u64, Pose)>,
    quiet: usize,
    trial_end: Option<u64>,
}

struct ColdStep {
    tick: u64,
    exact_shallow: bool,
    miss: bool,
    depth: usize,
    raw: Pose,
    full: bool,
}

impl ColdWindow {
    fn settle(
        &mut self,
        cap: usize,
        step: ColdStep,
        distal: &mut Option<Runner>,
        pending: &mut Issued,
        bill: &mut Bill,
    ) -> Math<()> {
        self.quiet = if step.exact_shallow {
            self.quiet + 1
        } else {
            0
        };
        if step.depth == 2 {
            self.trial_end = None;
        }
        if distal.is_some()
            && step.depth != 2
            && (self.quiet >= QUIET || self.trial_end.is_some_and(|end| step.tick >= end))
        {
            *distal = None;
            bill.drops += 1;
            self.trial_end = None;
        } else if distal.is_none() && step.full && step.miss {
            let c = self.restore(bill)?;
            *pending = issue(&c, bill)?;
            *distal = Some(c);
            bill.starts += 1;
            self.trial_end = Some(step.tick + TRIAL);
        }
        if distal.is_none() {
            bill.dormant += 1;
            if !step.full {
                self.archive.clear();
            } else if cap != 0 {
                if self.archive.len() == cap {
                    self.archive.pop_front();
                }
                self.archive.push_back((step.tick, step.raw));
            }
        }
        Ok(())
    }

    fn restore(&mut self, bill: &mut Bill) -> Math<Runner> {
        let mut c = Runner::new(Mode::Unsplit);
        for (time, receipt) in self.archive.drain(..) {
            let old = calibrate(time, receipt)?;
            bill.rereads += receipt.iter().flatten().count();
            if let [Some(r), Some(h), Some(p), Some(q)] = old {
                let v = sub(h, r)?;
                if AXES.contains(&v) {
                    let i = issue(&c, bill)?;
                    update(&mut c, i, time, relative(q, p, v)?, bill)?;
                    bill.locals += 1;
                }
            }
        }
        Ok(c)
    }
}

struct Round {
    pending: [Issued; CHARTS],
    flat: Option<FlatIssue<4>>,
    slots: [Option<Markers>; DEPTHS],
}

impl Round {
    fn issue(
        charts: &[Option<Runner>; CHARTS],
        flat: &mut Option<Flat<4, 8, 9>>,
        t: u64,
        bill: &mut Bill,
    ) -> Math<Self> {
        let mut pending = [Issued::default(); CHARTS];
        for (out, chart) in pending.iter_mut().zip(charts) {
            if let Some(chart) = chart {
                *out = issue(chart, bill)?;
            }
        }
        let flat = flat.as_mut().map(Flat::issue).transpose()?;
        let [hinge, distal] = world_issue(&pending, t, Frame::Unit)?;
        bill.worlds += usize::from(hinge.is_some()) + usize::from(distal.is_some());
        let slots = [flat.as_ref().and_then(|i| i.primary), hinge, distal];
        Ok(Self {
            pending,
            flat,
            slots,
        })
    }

    fn read(
        &self,
        t: u64,
        target: Markers,
        hidden: bool,
        fallback: Option<Markers>,
        bill: &mut Bill,
    ) -> Math<([Option<Point>; 4], challenge::Settlement)> {
        let raw = read_markers(Camera::Native, t, target, hidden)?;
        bill.markers += raw.iter().flatten().count();
        let observed = calibrate(t, raw)?;
        let full = match observed {
            [Some(r), Some(h), Some(p), Some(q)] => Some([r, h, p, q]),
            _ => None,
        };
        Ok((
            observed,
            challenge::Settlement {
                t,
                distal: self.slots[2],
                fallback,
                raw,
                full,
            },
        ))
    }

    fn receive_flat(
        &mut self,
        arm: Arm,
        challenge: &mut challenge::Challenge,
        receipt: challenge::Settlement,
        flat: &mut Option<Flat<4, 8, 9>>,
        bill: &mut Bill,
    ) -> Math<()> {
        let issued = self.flat.take();
        if arm.paid() {
            challenge.settle(
                receipt,
                matches!(arm, Arm::RefusalChallenge),
                flat,
                issued,
                bill,
            )?;
        } else if let Some((f, i)) = flat.as_mut().zip(issued) {
            bill.flat_updates += 1;
            f.receive(i, receipt.full)?;
        }
        Ok(())
    }

    fn receive_local(
        self,
        charts: &mut [Option<Runner>; CHARTS],
        observed: [Option<Point>; 4],
        t: u64,
        local_only: bool,
        bill: &mut Bill,
    ) -> Math<()> {
        let local = local_reads_for(observed, Frame::Unit, !local_only, charts[4].is_some())?;
        bill.locals += local[2..].iter().flatten().count();
        for ((c, p), i) in charts.iter_mut().zip(local).zip(self.pending) {
            if let Some((c, p)) = c.as_mut().zip(p) {
                update(c, i, t, p, bill)?;
            }
        }
        Ok(())
    }
}

impl Arm {
    fn paid(self) -> bool {
        matches!(self, Self::Challenge | Self::RefusalChallenge)
    }
}

impl Bill {
    fn record(
        &mut self,
        predicted: Option<Markers>,
        fallback: Option<Markers>,
        target: Markers,
        startup: bool,
    ) -> Math<()> {
        self.score.record(predicted, fallback, target)?;
        let wrist = |m: Markers| [m[3]];
        self.wrist
            .record(predicted.map(wrist), fallback.map(wrist), wrist(target))?;
        if startup {
            self.cold_wrist
                .record(predicted.map(wrist), fallback.map(wrist), wrist(target))?;
            self.startup_ticks += 1;
            self.startup.record(predicted, fallback, target)?;
        }
        Ok(())
    }

    fn count_words(
        &mut self,
        charts: &[Option<Runner>; CHARTS],
        flat: Option<&Flat<4, 8, 9>>,
        extra: usize,
    ) {
        let words = charts
            .iter()
            .flatten()
            .map(Runner::live_words)
            .sum::<usize>()
            + flat.map_or(0, Flat::live_words)
            + extra;
        self.word_ticks += words;
        self.peak = self.peak.max(words);
    }
}

fn simulate(
    arm: Arm,
    frames: impl Iterator<Item = Math<(Markers, bool)>>,
    mut trace: impl FnMut(u64, bool, usize, Option<Markers>),
) -> Math<Bill> {
    let paid = arm.paid();
    let local_only = paid || matches!(arm, Arm::Deep);
    let mut challenge = challenge::Challenge::default();
    let mut charts: [Option<Runner>; CHARTS] =
        std::array::from_fn(|i| (!local_only || i != 3).then(|| Runner::new(Mode::Unsplit)));
    let mut flat = (!local_only).then(Flat::<4, 8, 9>::new);
    let mut selector = Selector::default();
    let mut cold = ColdWindow::default();
    let mut fallback = None;
    let mut bill = Bill::default();
    for (tick, frame) in frames.enumerate() {
        let t = tick as u64;
        let mut round = Round::issue(&charts, &mut flat, t, &mut bill)?;
        let selected = if paid && challenge.kept && round.slots[0].is_some() {
            0
        } else if local_only {
            2
        } else {
            selector.depth
        };
        let predicted = round.slots[selected];
        let live = if paid {
            flat.is_some()
        } else {
            charts[4].is_some()
        };
        trace(t, live, selected, predicted);
        let (target, hidden) = frame?;
        if t > 0 {
            bill.record(
                predicted,
                fallback,
                target,
                cold.trial_end.is_some() || challenge.trying(),
            )?;
        }
        let (observed, receipt) = round.read(t, target, hidden, fallback, &mut bill)?;
        let full = receipt.full;
        if !local_only {
            selector.settle(&round.slots, full);
        }
        if let Arm::Cold(cap) = arm {
            cold.settle(
                cap,
                ColdStep {
                    tick: t,
                    exact_shallow: selected < 2 && full.is_some() && predicted == full,
                    miss: predicted.or(fallback) != full,
                    depth: selector.depth,
                    raw: receipt.raw,
                    full: full.is_some(),
                },
                &mut charts[4],
                &mut round.pending[4],
                &mut bill,
            )?;
        }
        round.receive_flat(arm, &mut challenge, receipt, &mut flat, &mut bill)?;
        if let Some(m) = full {
            fallback = Some(m);
        }
        round.receive_local(&mut charts, observed, t, local_only, &mut bill)?;
        bill.count_words(
            &charts,
            flat.as_ref(),
            challenge.words() + 8 * (cold.archive.len() + usize::from(fallback.is_some())),
        );
    }
    if let Some(f) = flat {
        bill.flat_ops += f.fit_work + f.issue_work;
        bill.fits += f.fits;
    }
    Ok(bill)
}

fn trade(cold: &Bill, other: &Bill, name: &str) {
    let saved = other.word_ticks as i128 - cold.word_ticks as i128;
    let extra = cold.base() - other.base();
    if saved > 0 {
        println!(
            "    vs {name}: saves {saved} word-ticks; cold no dearer at rent >= {}/{} per word-tick",
            extra.max(0),
            saved
        );
    } else {
        println!(
            "    vs {name}: no state-time saving; extra base cost={extra}, extra word-ticks={}",
            -saved
        );
    }
}

pub(crate) fn run() -> Math<()> {
    println!(
        "Dormant distal: five settled shallow exact hits retire the child; a wrong whole forecast (including persistence on refusal) opens a 12-tick trial. Missing markers grant no verdict. Cold0/3 allow zero/three additional raw poses. Each live chart retains <=16 transformed observations; the selector flat fit has <=16 calibrated tuples. All arms get the same raw ports, scorer fallback and physical targets. Word-ticks count retained rational coordinates, not allocator capacity. Illustrative tariff: 1 per world L1, suffix probe, chart transition multiply-add, flat row op, local projection, whole recomposition, calibrated marker, restart; 2 per archived marker reread+calibration. Not CPU time."
    );
    for tape in [
        Tape::Alternating,
        Tape::RigidDwell,
        Tape::DistalGap,
        Tape::DeepDwell,
    ] {
        let replay = |arm| simulate(arm, (0..TICKS).map(|t| tape.frame(t)), |_, _, _, _| {});
        let deep = replay(Arm::Deep)?;
        let warm = replay(Arm::Warm)?;
        let cold0 = replay(Arm::Cold(0))?;
        let cold3 = replay(Arm::Cold(3))?;
        for (arm, b) in [
            ("deep", &deep),
            ("warm", &warm),
            ("cold0", &cold0),
            ("cold3", &cold3),
        ] {
            println!(
                "{tape:?} {arm}: exact/wrong/refused={}/{}/{} filled L1={:?}; trial targets/L1={}/{:?}; probes/transitions/flat-ops/local/world={}/{}/{}/{}/{}; marks/re-read/restarts/drops/asleep={}/{}/{}/{}/{}; peak/live-word-ticks={}/{} base={}",
                b.score.exact,
                b.score.wrong,
                b.score.abstained,
                b.score.filled_error.0,
                b.startup_ticks,
                b.startup.filled_error.0,
                b.fits,
                b.transitions,
                b.flat_ops,
                b.locals,
                b.worlds,
                b.markers,
                b.rereads,
                b.starts,
                b.drops,
                b.dormant,
                b.peak,
                b.word_ticks,
                b.base()
            );
            if arm.starts_with("cold") {
                trade(b, &warm, "warm");
                trade(b, &deep, "deep");
            }
        }
    }
    challenge::run()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dormant_fit_restarts_from_paid_marks_and_not_from_a_hidden_sibling() -> Math<()> {
        let mut logs = [Vec::new(), Vec::new()];
        for (i, log) in logs.iter_mut().enumerate() {
            let frames = (0..TICKS).map(|t| {
                let (mut target, hidden) = Tape::DistalGap.frame(t)?;
                if hidden && i == 1 {
                    target[3] = point([123, -456]);
                }
                Ok((target, hidden))
            });
            let b = simulate(Arm::Cold(3), frames, |_, live, depth, issued| {
                log.push((live, depth, issued))
            })?;
            assert!(b.drops > 0 && b.starts > 0 && b.rereads > 0);
            assert!(b.rereads <= 12 * b.starts);
            assert_eq!(
                b.score.exact + b.score.wrong + b.score.abstained,
                TICKS as usize - 1
            );
        }
        assert_eq!(logs[0], logs[1]);
        Ok(())
    }
}

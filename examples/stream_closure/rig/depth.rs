//! Select active depth on completed whole-marker forecasts, not phase labels.
#[path = "cold.rs"]
pub(crate) mod cold;

use super::flat::Flat;
use super::{AXES, Camera, HISTORY, Issued, Math, Mode, Point, Receipt, Runner, Score};
use super::{add, attach, distance, point, relative, sub, world};

const ARTICULATE: u64 = 18;
const DISTAL: u64 = 38;
const HIDDEN: u64 = 49;
const RIGID: u64 = 62;
const END: u64 = 86;
pub(super) const CHARTS: usize = 5;
pub(super) const DEPTHS: usize = 3;
const MAX_PROBES: usize = (CHARTS + 1) * (HISTORY - 1);
// Eight coordinates + 2*(9 rows * 16 live entries) in the flat fit;
// five two-coordinate charts, plus room for the shared forecast slots.
const MAX_WORDS: usize = 800;

pub(super) type Markers = [Point; 4];
const NAMES: [&str; DEPTHS] = ["flat", "hinge", "distal"];

fn truth(t: u64, grows: bool) -> Math<Markers> {
    let u = if (ARTICULATE..RIGID).contains(&t) {
        [[2, 0], [4, 0], [2, 1]][(t % 3) as usize]
    } else {
        [2, 0]
    };
    let w = if grows && (DISTAL..RIGID).contains(&t) {
        [2 + (1 << (t - DISTAL)), 0]
    } else {
        [2, 0]
    };
    let axis = AXES[(t % 4) as usize];
    let [r, h, p] = world(point([t.into(), 0]), axis, point(u))?;
    Ok([r, h, p, attach(p, axis, point(w))?])
}

fn receipts(camera: Camera, tick: u64, target: Markers) -> Math<[Option<Receipt>; 4]> {
    read_markers(camera, tick, target, tick == HIDDEN)
}

fn read_markers(
    camera: Camera,
    tick: u64,
    target: Markers,
    hidden: bool,
) -> Math<[Option<Receipt>; 4]> {
    let [r, h, p, q] = target;
    let read = |p| {
        Ok(Some(Receipt {
            tick,
            read: camera.observe(p)?,
        }))
    };
    Ok([
        read(r)?,
        read(h)?,
        read(p)?,
        if hidden { None } else { read(q)? },
    ])
}

#[derive(Default)]
pub(super) struct Selector {
    pub(super) depth: usize,
    candidate: Option<(usize, usize)>,
}

impl Selector {
    pub(super) fn settle(&mut self, issued: &[Option<Markers>; DEPTHS], observed: Option<Markers>) {
        // A tie favors simpler exact output, not a cheaper unverified guess.
        let best = observed.and_then(|m| issued.iter().position(|p| *p == Some(m)));
        let Some(next) = best.filter(|&next| next != self.depth) else {
            self.candidate = None;
            return;
        };
        let streak = self
            .candidate
            .filter(|&(d, _)| d == next)
            .map_or(1, |(_, n)| n + 1);
        if streak == if next > self.depth { 3 } else { 5 } {
            self.depth = next;
            self.candidate = None;
        } else {
            self.candidate = Some((next, streak));
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Step {
    forecasts: [Option<Markers>; DEPTHS],
    target_matches: [bool; DEPTHS],
    selected: usize,
    next: usize,
    ranks: [Option<usize>; CHARTS],
    heading_rank: [usize; 2],
    complete: bool,
}

#[derive(Default)]
struct Report {
    scores: [Score; 4],
    probe: [usize; 3], // dynamic, fixed flat, fixed deep
    flat_ops: [usize; 2],
    transition_ops: [usize; 2], // all charts, fixed deep subset
    words: [usize; 3],
    calibrated: usize,
    local_reads: [usize; 2],
    worlds: [usize; 2],
    switches: usize,
    false_switches: usize,
    delay: [Option<u64>; 3],
}

#[derive(Clone, Copy)]
pub(super) enum Frame {
    Unit,
    // Quantize only the heading. Keep the measured anchor separation as
    // its own coordinate, without rescaling either marker's displacement.
    Measured,
}

impl Frame {
    pub(super) fn axis(self, direction: Point) -> Option<Point> {
        match self {
            Self::Unit => AXES.contains(&direction).then_some(direction),
            Self::Measured => {
                let [x, y] = direction;
                let zero = crate::exact::int(0);
                if x == zero && y == zero {
                    return None;
                }
                // Prefer the x axis on a diagonal.
                Some(if x.abs() >= y.abs() {
                    AXES[if x < zero { 2 } else { 0 }]
                } else {
                    AXES[if y < zero { 3 } else { 1 }]
                })
            }
        }
    }
}

pub(super) fn world_issue(
    issued: &[Issued; CHARTS],
    tick: u64,
    frame: Frame,
) -> Math<[Option<Markers>; 2]> {
    let read = |i: usize| {
        issued[i]
            .primary
            .filter(|_| issued[i].tick == Some(tick))
            .map(|p| p.read)
    };
    let [s, w] = [read(3), read(4)];
    if s.is_none() && w.is_none() {
        return Ok([None; 2]);
    }
    let (Some(r), Some(v), Some(u)) = (read(0), read(1), read(2)) else {
        return Ok([None; 2]);
    };
    let Some(axis) = frame.axis(v) else {
        return Ok([None; 2]);
    };
    let h = add(r, v)?;
    let p = attach(h, axis, u)?;
    Ok([
        s.map(|s| attach(h, axis, s).map(|q| [r, h, p, q]))
            .transpose()?,
        w.map(|w| attach(p, axis, w).map(|q| [r, h, p, q]))
            .transpose()?,
    ])
}

pub(super) fn local_reads(
    observed: [Option<Point>; 4],
    frame: Frame,
) -> Math<[Option<Point>; CHARTS]> {
    local_reads_for(observed, frame, true, true)
}

pub(super) fn local_reads_for(
    [r, h, p, q]: [Option<Point>; 4],
    frame: Frame,
    hinge: bool,
    distal: bool,
) -> Math<[Option<Point>; CHARTS]> {
    let v = r.zip(h).map(|(r, h)| sub(h, r)).transpose()?;
    let Some((h, v)) = h.zip(v) else {
        return Ok([r, None, None, None, None]);
    };
    let Some(axis) = frame.axis(v) else {
        return Ok([r, None, None, None, None]);
    };
    let local =
        |value: Option<Point>, origin| value.map(|value| relative(value, origin, axis)).transpose();
    Ok([
        r,
        Some(v),
        local(p, h)?,
        if hinge { local(q, h)? } else { None },
        if distal {
            p.map(|p| local(q, p)).transpose()?.flatten()
        } else {
            None
        },
    ])
}

fn heading_rank(mut points: impl Iterator<Item = Point>) -> usize {
    let mut seen = 0u8;
    for p in &mut points {
        if let Some(i) = AXES.iter().position(|&v| v == p) {
            seen |= 1 << i;
        }
    }
    // Any three distinct unit cardinal vectors are not collinear.
    (seen.count_ones() as usize).saturating_sub(1).min(2)
}

fn replay(camera: Camera, grows: bool, mut show: impl FnMut(u64, &Step)) -> Math<Report> {
    let mut flat = Flat::<4, 8, 9>::new();
    let mut charts: [Runner; CHARTS] = std::array::from_fn(|_| Runner::new(Mode::Unsplit));
    let mut selector = Selector::default();
    let mut report = Report::default();
    let mut fallback = None;
    for t in 0..END {
        let issued = [
            charts[0].issue()?,
            charts[1].issue()?,
            charts[2].issue()?,
            charts[3].issue()?,
            charts[4].issue()?,
        ];
        let flat_issue = flat.issue()?;
        let [hinge, distal] = world_issue(&issued, t, Frame::Unit)?;
        let forecasts = [flat_issue.primary, hinge, distal];
        report.worlds[0] += usize::from(hinge.is_some());
        report.worlds[1] += usize::from(distal.is_some());
        let selected = selector.depth;

        // Only the scorer sees the unoccluded target. The decision already
        // issued for t cannot change after this line.
        let target = truth(t, grows)?;
        if t != 0 {
            for (score, forecast) in
                report
                    .scores
                    .iter_mut()
                    .zip([forecasts[selected], forecasts[0], hinge, distal])
            {
                score.record(forecast, fallback, target)?;
            }
        }
        let mut observed = [None; 4];
        for (out, read) in observed.iter_mut().zip(receipts(camera, t, target)?) {
            if let Some(r) = read.filter(|r| r.tick == t) {
                *out = Some(camera.calibrate(r.read)?);
                report.calibrated += 1;
            }
        }
        let full = match observed {
            [Some(r), Some(h), Some(p), Some(q)] => Some([r, h, p, q]),
            _ => None,
        };
        selector.settle(&forecasts, full);
        if selected != selector.depth {
            report.record_switch(t, grows, selector.depth);
        }
        if let Some(m) = full {
            fallback = Some(m);
        }
        let before = fit_count(&flat, &charts);
        flat.receive(flat_issue, full)?;
        report.update_charts(&mut charts, issued, t, observed)?;
        assert!(fit_count(&flat, &charts) - before <= MAX_PROBES);
        report.count_words(&flat, &charts);
        let h = charts[1].prefix();
        let recent = h[h.len().saturating_sub(13)..].iter().rev().copied();
        show(
            t,
            &Step {
                forecasts,
                target_matches: forecasts.map(|p| p == Some(target)),
                selected,
                next: selector.depth,
                ranks: charts.each_ref().map(|m| m.active.map(|m| m.chart.rank)),
                heading_rank: [
                    heading_rank(recent.clone()),
                    heading_rank(recent.step_by(4)),
                ],
                complete: full.is_some(),
            },
        );
    }
    report.finish(&flat, &charts);
    Ok(report)
}

fn fit_count(flat: &Flat<4, 8, 9>, charts: &[Runner; CHARTS]) -> usize {
    flat.fits + charts.iter().map(|r| r.account.suffix_fits).sum::<usize>()
}

impl Report {
    fn record_switch(&mut self, t: u64, grows: bool, depth: usize) {
        self.switches += 1;
        let (want, edge, slot) = if t < ARTICULATE {
            (0, 0, None)
        } else if t < DISTAL || (!grows && t < RIGID) {
            (1, ARTICULATE, Some(0))
        } else if t < RIGID {
            (2, DISTAL, Some(1))
        } else {
            (0, RIGID, Some(2))
        };
        if depth == want {
            if let Some(slot) = slot {
                self.delay[slot].get_or_insert(t - edge);
            }
        } else {
            self.false_switches += 1;
        }
    }

    fn update_charts(
        &mut self,
        charts: &mut [Runner; CHARTS],
        issued: [Issued; CHARTS],
        tick: u64,
        observed: [Option<Point>; 4],
    ) -> Math<()> {
        let local = local_reads(observed, Frame::Unit)?;
        self.local_reads[0] += local[2..].iter().filter(|p| p.is_some()).count();
        self.local_reads[1] += usize::from(local[2].is_some()) + usize::from(local[4].is_some());
        for ((chart, p), issue) in charts.iter_mut().zip(local).zip(issued) {
            if let Some(p) = p {
                chart.receive(issue, tick, p)?;
            }
        }
        Ok(())
    }

    fn count_words(&mut self, flat: &Flat<4, 8, 9>, charts: &[Runner; CHARTS]) {
        let words = charts.each_ref().map(Runner::live_words);
        let total = words.iter().sum::<usize>();
        let flat_words = flat.live_words();
        let live = [flat_words + total, flat_words, total - words[3]];
        for (peak, current) in self.words.iter_mut().zip(live) {
            assert!(current <= MAX_WORDS);
            *peak = (*peak).max(current);
        }
    }

    fn finish(&mut self, flat: &Flat<4, 8, 9>, charts: &[Runner; CHARTS]) {
        let fit = charts.each_ref().map(|r| r.account.suffix_fits);
        let update = charts
            .each_ref()
            .map(|r| r.account.transition_multiply_adds);
        let fits = fit.iter().sum::<usize>();
        self.probe = [flat.fits + fits, flat.fits, fits - fit[3]];
        self.flat_ops = [flat.fit_work, flat.issue_work];
        let updates = update.iter().sum::<usize>();
        self.transition_ops = [updates, updates - update[3]];
    }
}

#[derive(Debug, Default)]
struct Attachment {
    pairs: usize,
    errors: [super::QScore; 3], // gap, first-to-truth, second-to-truth
    fits: usize,
}

fn attachment(mispaired: bool) -> Math<Attachment> {
    let mut readers = [Flat::<2, 4, 5>::new(), Flat::new()];
    let mut report = Attachment::default();
    let half = super::Q::try_new(1, 2)?;
    let scale = |[x, y]: Point| -> Math<Point> { Ok([x.try_mul(half)?, y.try_mul(half)?]) };
    for t in 0..END {
        let [a, b] = [readers[0].issue()?, readers[1].issue()?];
        let [r, h, ..] = truth(t, true)?;
        if let (Some([l0, l1]), Some([r0, r1])) = (a.primary, b.primary) {
            let left = scale(add(l0, l1)?)?;
            let right = sub(add(r0, r0)?, r1)?;
            for (sum, delta) in report.errors.iter_mut().zip([
                distance([left], [right])?,
                distance([left], [h])?,
                distance([right], [h])?,
            ]) {
                sum.0 = sum.0.try_add(delta)?;
            }
            report.pairs += 1;
        }
        let [rr, rh, ..] = truth(t + u64::from(mispaired), true)?;
        let v = sub(h, r)?;
        let rv = sub(rh, rr)?;
        let twice = add(rv, rv)?;
        let left = [r, add(h, v)?];
        let r0 = add(rh, twice)?;
        let right = [r0, add(r0, twice)?];
        readers[0].receive(a, Some(left))?;
        readers[1].receive(b, Some(right))?;
    }
    report.fits = readers.iter().map(|r| r.fits).sum();
    Ok(report)
}

pub(crate) fn run() -> Math<()> {
    println!(
        "One physical target tick; {HISTORY} receipts per view, common ceilings {MAX_PROBES} fit probes/tick and {MAX_WORDS} live rational words."
    );
    let report = replay(Camera::Native, true, |t, s| {
        if s.selected != s.next || !s.complete || [ARTICULATE, DISTAL, RIGID].contains(&t) {
            println!(
                "tick {t:2}: {} -> {} (after receipt); matches={:?} ranks={:?} heading rank full/stride4={:?} complete={}",
                NAMES[s.selected],
                NAMES[s.next],
                s.target_matches,
                s.ranks,
                s.heading_rank,
                s.complete
            );
        }
    })?;
    for (name, score) in ["dynamic", "fixed flat", "fixed hinge", "fixed distal"]
        .into_iter()
        .zip(report.scores)
    {
        println!(
            "{name}: exact={} wrong={} abstain={} filled world L1={:?}",
            score.exact, score.wrong, score.abstained, score.filled_error.0
        );
    }
    println!(
        "switches={} false={} delay after fixture edges={:?}",
        report.switches, report.false_switches, report.delay
    );
    println!(
        "dynamic/flat/distal fit probes={:?}, peak persistent rational words={:?}",
        report.probe, report.words
    );
    println!(
        "shared calibration={}, flat fit/issue row ops={:?}, dynamic/distal chart transition ops={:?}, local reads={:?}, whole recompositions={:?}",
        report.calibrated,
        report.flat_ops,
        report.transition_ops,
        report.local_reads,
        report.worlds
    );
    println!(
        "Selection retains all candidates; switching changes the chosen output slot only. Fixed distal uses only the four relevant charts. No equal realized work or runtime claim."
    );
    for (name, mismatched) in [("paired", false), ("mispaired", true)] {
        let a = attachment(mismatched)?;
        println!(
            "{name} independent attachment: {} paired targets, L1 [gap, upstream error, downstream error]={:?}, {} attachment-only fit probes",
            a.pairs,
            a.errors.map(|x| x.0),
            a.fits
        );
    }
    super::transfer::run()
}

#[cfg(test)]
mod tests {
    use super::super::int;
    use super::*;

    fn steps(camera: Camera, grows: bool) -> Math<Vec<Step>> {
        let mut out = Vec::new();
        replay(camera, grows, |_, s| out.push(Step { ..*s }))?;
        Ok(out)
    }

    #[test]
    fn depth_grows_and_retires_only_after_complete_prospective_hits() -> Math<()> {
        let s = steps(Camera::Native, true)?;
        let switches: Vec<_> = s
            .iter()
            .enumerate()
            .filter(|(_, s)| s.selected != s.next)
            .map(|(t, s)| (t as u64, s.next))
            .collect();
        assert!(
            switches
                .iter()
                .any(|&(t, d)| (ARTICULATE..DISTAL).contains(&t) && d == 1),
            "{switches:?}"
        );
        assert!(
            switches
                .iter()
                .any(|&(t, d)| (DISTAL..RIGID).contains(&t) && d == 2),
            "{switches:?}"
        );
        assert!(
            switches
                .iter()
                .any(|&(t, d)| (RIGID..END).contains(&t) && d == 0),
            "{switches:?}"
        );
        let occluded = &s[HIDDEN as usize];
        assert!(!occluded.complete);
        assert_eq!(occluded.selected, occluded.next);
        assert_eq!(s[ARTICULATE as usize].heading_rank, [2, 0]);
        assert!(
            s[HIDDEN as usize..=HIDDEN as usize + 1]
                .iter()
                .all(|s| s.ranks[..2] == [Some(1), Some(2)])
        );
        Ok(())
    }

    #[test]
    fn calibrated_shear_and_future_fork_do_not_change_issued_choices() -> Math<()> {
        let s = steps(Camera::Native, true)?;
        assert_eq!(s, steps(Camera::Sheared, true)?);
        let fork = steps(Camera::Native, false)?;
        let t = DISTAL as usize;
        assert_eq!(s[..t], fork[..t]);
        assert_eq!(s[t].forecasts, fork[t].forecasts);
        assert_eq!(s[t].selected, fork[t].selected);
        assert_ne!(
            s[t..].iter().filter(|x| x.selected == 2).count(),
            fork[t..].iter().filter(|x| x.selected == 2).count()
        );
        Ok(())
    }

    #[test]
    fn independently_predicted_joint_refuses_plausible_mispairing() -> Math<()> {
        let (paired, mispaired) = (attachment(false)?, attachment(true)?);
        assert!(paired.pairs > 0);
        assert_eq!(paired.pairs, mispaired.pairs);
        assert_eq!(paired.errors.map(|x| x.0), [int(0); 3]);
        assert_eq!(mispaired.errors[1].0, int(0));
        assert!(mispaired.errors[0].0 > int(0));
        assert_eq!(mispaired.errors[0], mispaired.errors[2]);
        Ok(())
    }
}

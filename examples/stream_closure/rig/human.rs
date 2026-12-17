//! A held-out optical-marker replay; the scorer alone sees undelivered targets.
use super::depth::{CHARTS, Frame, Markers, Selector, local_reads, world_issue};
use super::{Flat, HISTORY, Issued, Math, Mode, Point, Runner, add, distance, point, sub};
use std::{fs, path::Path};

#[path = "human/bounded.rs"]
mod bounded;

// Perera et al., v4 (CC BY 4.0): https://doi.org/10.26180/24515092.v4
// Marker extraction: docs/examples/README.md#check-transfer-on-measured-marker-motion
const MASK: std::ops::Range<usize> = 40..44;
const ARMS: [&str; 5] = [
    "persistence",
    "velocity",
    "flat",
    "fixed-deep",
    "learned-stack",
];
const GROUPS: [&str; 3] = ["ordinary", "speed change", "read gap"];
const PROBE_LIMIT: usize = (1 + CHARTS) * (HISTORY - 1);
const WORD_LIMIT: usize = 800;

type Packet = [Option<Point>; 4];

fn packet(row: &str, frame: usize) -> Option<Packet> {
    let mut fields = row.split_ascii_whitespace();
    if fields.next()?.parse::<usize>().ok()? != frame {
        return None;
    }
    let mut packet = [None; 4];
    for mark in &mut packet {
        let (x, z) = (fields.next()?, fields.next()?);
        if (x, z) != (".", ".") {
            *mark = Some(point([x.parse().ok()?, z.parse().ok()?]));
        }
    }
    fields.next().is_none().then_some(packet)
}

fn load(path: &Path) -> Result<Vec<Packet>, String> {
    let text = fs::read_to_string(path).map_err(|err| format!("{}: {err}", path.display()))?;
    let mut rows = text.lines();
    let frames = (13..1134).step_by(10);
    let mut tape = Vec::with_capacity(frames.len());
    for frame in frames {
        let marks = rows.next().and_then(|row| packet(row, frame));
        tape.push(marks.ok_or_else(|| {
            format!(
                "{}: expected frame {frame} followed by four integer X Z pairs or `. .`",
                path.display()
            )
        })?);
    }
    if rows.next().is_some() {
        return Err(format!(
            "{}: unexpected row after frame 1133",
            path.display()
        ));
    }
    Ok(tape)
}

fn velocity(previous: Packet, older: Packet, pairs: &mut usize) -> Math<Packet> {
    let mut next = [None; 4];
    for ((out, recent), old) in next.iter_mut().zip(previous).zip(older) {
        if let Some((recent, old)) = recent.zip(old) {
            *pairs += 1;
            *out = Some(add(recent, sub(recent, old)?)?);
        }
    }
    Ok(next)
}

#[derive(Default, Debug)]
struct Score {
    targets: usize,
    forecasts: usize,
    filled: usize,
    issued_mm: f64,
    filled_mm: f64,
}

impl Score {
    fn record(&mut self, forecast: Packet, fallback: Packet, measured: Packet) -> Math<()> {
        for ((forecast, fallback), measured) in forecast.into_iter().zip(fallback).zip(measured) {
            let Some(measured) = measured else { continue };
            self.targets += 1;
            if let Some(p) = forecast {
                self.forecasts += 1;
                self.issued_mm += distance([p], [measured])?.f64();
            }
            if let Some(p) = forecast.or(fallback) {
                self.filled += 1;
                self.filled_mm += distance([p], [measured])?.f64();
            }
        }
        Ok(())
    }
}

#[derive(Default)]
struct Bill {
    fit_probes: usize,
    flat_fit_updates: usize,
    flat_issue_updates: usize,
    chart_update_terms: usize,
    directions: usize,
    projections: usize,
    base_lifts: usize,
    final_lifts: usize,
    peak_model_words: usize,
}

#[derive(Default)]
struct Report {
    scores: [[Score; ARMS.len()]; GROUPS.len()],
    bills: [Bill; 3],
    selected: [usize; 3],
    source_missing: usize,
    masked: usize,
    velocity_pairs: usize,
}

#[derive(PartialEq, Eq, Debug)]
struct Step {
    issued: [Packet; ARMS.len()],
    fallback: Packet,
    depth: usize,
}

fn replay(
    tape: impl IntoIterator<Item = Packet>,
    mask: impl Fn(usize) -> bool,
    mut audit: impl FnMut(usize, &Step),
) -> Math<Report> {
    let mut flat = Flat::<4, 8, 9>::new();
    let mut charts: [Runner; CHARTS] = std::array::from_fn(|_| Runner::new(Mode::Unsplit));
    let mut selector = Selector::default();
    let mut report = Report::default();
    let mut older = [None; 4];
    let mut previous = [None; 4];
    let mut fallback = [None; 4];
    let mut last_root = None;
    let mut last_speed: Option<f64> = None;
    let mut probes = 0;
    for (t, measured) in tape.into_iter().enumerate() {
        let tick = t as u64;
        let mut issued = [Issued::default(); CHARTS];
        for (out, chart) in issued.iter_mut().zip(&charts) {
            *out = chart.issue()?;
        }
        let flat_issue = flat.issue()?;
        let [hinge, distal] = world_issue(&issued, tick, Frame::Measured)?;
        let forecasts = [flat_issue.primary, hinge, distal];
        let packets = |forecast: Option<_>| forecast.map_or([None; 4], |p: [Point; 4]| p.map(Some));
        let step = Step {
            issued: [
                previous,
                velocity(previous, older, &mut report.velocity_pairs)?,
                packets(flat_issue.primary),
                packets(distal),
                packets(forecasts[selector.depth]),
            ],
            fallback,
            depth: selector.depth,
        };
        audit(t, &step);

        let delivered = if mask(t) { [None; 4] } else { measured };
        report.source_missing += measured.iter().filter(|p| p.is_none()).count();
        report.masked += measured.iter().flatten().count() - delivered.iter().flatten().count();
        let speed = measured[0]
            .zip(last_root)
            .map(|(r, p)| distance([r], [p]))
            .transpose()?
            .map(crate::exact::Q::f64);
        if t != 0 {
            let group = score_group(t, delivered, previous, older, speed.zip(last_speed));
            report.record_receipt(group, &step, measured)?;
        }
        last_speed = speed;
        last_root = measured[0];

        let full = match delivered {
            [Some(r), Some(h), Some(p), Some(q)] => Some([r, h, p, q]),
            _ => None,
        };
        selector.settle(&forecasts, full);
        flat.receive(flat_issue, full)?;
        let local = local_reads(delivered, Frame::Measured)?;
        for ((chart, read), issue) in charts.iter_mut().zip(local).zip(issued) {
            if let Some(read) = read {
                chart.receive(issue, tick, read)?;
            }
        }
        let after = flat.fits + charts.iter().map(|m| m.account.suffix_fits).sum::<usize>();
        assert!(after - probes <= PROBE_LIMIT);
        probes = after;

        report.count_work(delivered, local, hinge, distal, &flat, &charts);
        for (last, observed) in fallback.iter_mut().zip(delivered) {
            *last = observed.or(*last);
        }
        older = previous;
        previous = delivered;
    }

    report.finish(&flat, &charts);
    Ok(report)
}

fn score_group(
    tick: usize,
    delivered: Packet,
    previous: Packet,
    older: Packet,
    speed: Option<(f64, f64)>,
) -> usize {
    if delivered.contains(&None) || previous.contains(&None) || (tick >= 2 && older.contains(&None))
    {
        2
    } else if speed.is_some_and(|(a, b)| (a - b).abs() >= 5.0) {
        1
    } else {
        0
    }
}

impl Report {
    fn record_receipt(&mut self, group: usize, step: &Step, measured: Packet) -> Math<()> {
        for (score, forecast) in self.scores[group].iter_mut().zip(step.issued) {
            score.record(forecast, step.fallback, measured)?;
        }
        self.selected[step.depth] += 1;
        Ok(())
    }

    fn count_work(
        &mut self,
        delivered: Packet,
        local: [Option<Point>; CHARTS],
        hinge: Option<Markers>,
        distal: Option<Markers>,
        flat: &Flat<4, 8, 9>,
        charts: &[Runner; CHARTS],
    ) {
        for bill in &mut self.bills[1..] {
            bill.directions += usize::from(delivered[0].is_some() && delivered[1].is_some());
            bill.projections += [local[2], local[4]].iter().flatten().count();
        }
        self.bills[1].base_lifts += usize::from(distal.is_some());
        self.bills[1].final_lifts += usize::from(distal.is_some());
        self.bills[2].projections += usize::from(local[3].is_some());
        self.bills[2].base_lifts += usize::from(hinge.is_some() || distal.is_some());
        self.bills[2].final_lifts += [hinge, distal].iter().flatten().count();
        let flat_words = flat.live_words();
        let all_charts = charts.iter().map(Runner::live_words).sum::<usize>();
        for (bill, words) in self.bills.iter_mut().zip([
            flat_words,
            all_charts - charts[3].live_words(),
            flat_words + all_charts,
        ]) {
            assert!(words <= WORD_LIMIT);
            bill.peak_model_words = bill.peak_model_words.max(words);
        }
    }

    fn finish(&mut self, flat: &Flat<4, 8, 9>, charts: &[Runner; CHARTS]) {
        let fit = charts.iter().map(|m| m.account.suffix_fits).sum::<usize>();
        let terms = charts
            .iter()
            .map(|m| m.account.transition_multiply_adds)
            .sum::<usize>();
        let [flat_bill, deep_bill, stack_bill] = &mut self.bills;
        flat_bill.fit_probes = flat.fits;
        flat_bill.flat_fit_updates = flat.fit_work;
        flat_bill.flat_issue_updates = flat.issue_work;
        deep_bill.fit_probes = fit - charts[3].account.suffix_fits;
        deep_bill.chart_update_terms = terms - charts[3].account.transition_multiply_adds;
        stack_bill.fit_probes = flat.fits + fit;
        stack_bill.flat_fit_updates = flat.fit_work;
        stack_bill.flat_issue_updates = flat.issue_work;
        stack_bill.chart_update_terms = terms;
    }
}

pub(crate) fn run(directory: &Path) -> Result<(), String> {
    let calibration_path = directory.join("stw1.txt");
    let calibration = load(&calibration_path)?;
    let holdout = load(&directory.join("stw2.txt"))?;
    let fresh = load(&directory.join("stw3.txt"))?;
    let tol = bounded::tolerance(&calibration)
        .map_err(|err| {
            format!(
                "{}: exact arithmetic refused: {err:?}",
                calibration_path.display()
            )
        })?
        .ok_or_else(|| {
            format!(
                "{}: no consecutive marker triple for calibration",
                calibration_path.display()
            )
        })?;
    report(&calibration, &holdout, &fresh, tol)
        .map_err(|err| format!("measured marker replay refused: {err:?}"))
}

fn report(calibration: &[Packet], holdout: &[Packet], fresh: &[Packet], tol: f64) -> Math<()> {
    println!(
        "Measured X/Z optical marker positions, sampled every 50 ms. Error is planar L1 per marker in mm. Common fill: last delivered position of that marker. No fill is scored without a measured target."
    );
    println!(
        "Independent resets, at most {PROBE_LIMIT} bounded suffix probes per arm per tick and {WORD_LIMIT} retained model/history rational words. The learned arm is charged for its shadow charts."
    );
    for (name, tape, stress) in [
        ("calibration contrast (stw1)", calibration, false),
        ("held-out (stw2)", holdout, false),
        ("held-out with delivery mask (stw2)", holdout, true),
    ] {
        let report = replay(
            tape.iter().copied(),
            |t| stress && MASK.contains(&t),
            |_, _| {},
        )?;
        println!(
            "{name}: source missing={}, withheld={}, depth selections [flat/hinge/distal]={:?}",
            report.source_missing, report.masked, report.selected
        );
        for (group, scores) in GROUPS.into_iter().zip(report.scores) {
            if scores[0].targets == 0 {
                continue;
            }
            for (arm, score) in ARMS.into_iter().zip(scores) {
                let mean = |sum, n| {
                    if n == 0 {
                        "—".to_owned()
                    } else {
                        format!("{:.2}", sum / n as f64)
                    }
                };
                println!(
                    "  {group:12} {arm:13} native={}/{} mean={} mm; filled={}/{} mean={} mm",
                    score.forecasts,
                    score.targets,
                    mean(score.issued_mm, score.forecasts),
                    score.filled,
                    score.targets,
                    mean(score.filled_mm, score.filled)
                );
            }
        }
        println!(
            "  persistence: no fit or transform; velocity: {} paired displacements",
            report.velocity_pairs
        );
        for (arm, bill) in ARMS[2..].iter().zip(report.bills) {
            println!(
                "  {arm}: probes={} flat fit/issue updates={}/{} settled chart terms={} observed directions/projections={}/{} base/final lifts={}/{} peak model/history words={}",
                bill.fit_probes,
                bill.flat_fit_updates,
                bill.flat_issue_updates,
                bill.chart_update_terms,
                bill.directions,
                bill.projections,
                bill.base_lifts,
                bill.final_lifts,
                bill.peak_model_words
            );
        }
    }
    bounded::run(holdout, fresh, tol)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exact::int;

    pub(super) fn translation() -> impl Iterator<Item = Packet> {
        (0..56).map(|t| {
            [[0, 0], [5, 1], [4, 7], [3, 12]].map(|[x, z]| Some(point([x + 2 * t, z + t])))
        })
    }

    #[test]
    fn issued_predictions_ignore_suffix_values_and_future_delivery() {
        const FORK: usize = 50;
        let mut steps = Vec::new();
        replay(
            translation(),
            |_| false,
            |_, s| steps.push((s.issued, s.fallback, s.depth)),
        )
        .unwrap();
        assert!(steps[FORK].0[1].iter().all(Option::is_some));
        let changed = translation().enumerate().map(|(t, p)| {
            if t >= FORK {
                [Some(point([3, 7])); 4]
            } else {
                p
            }
        });
        replay(
            changed,
            |t| t == FORK,
            |t, s| {
                if t <= FORK {
                    assert_eq!(steps[t], (s.issued, s.fallback, s.depth));
                }
            },
        )
        .unwrap();
    }

    #[test]
    fn withheld_target_is_scored_but_absent_source_marker_is_not() {
        let mut tape: Vec<_> = translation().collect();
        tape[41][1] = None;
        let report = replay(tape, |t| MASK.contains(&t), |_, _| {}).unwrap();
        let scores = &report.scores[2];
        // Four withheld ticks and two adjacent-history recovery ticks, with
        // one truly missing marker. Last-delivered fills all measured targets.
        for score in scores {
            assert_eq!((score.targets, score.filled), (23, 23));
        }
        assert_eq!(report.masked, 15);
        assert_eq!(scores[1].forecasts, 4);
    }

    #[test]
    fn measured_frames_round_trip_without_rescaling_the_anchor() {
        use crate::runner::Forecast;
        let marks = [
            point([10, 20]),
            point([12, 15]),
            point([20, 30]),
            point([11, 14]),
        ];
        let local = local_reads(marks.map(Some), Frame::Measured).unwrap();
        assert_eq!(local[1], Some(point([2, -5])));
        let issued = local.map(|p| Issued {
            tick: Some(8),
            primary: p.map(|read| Forecast { read, chart: None }),
            ..Issued::default()
        });
        assert_eq!(
            world_issue(&issued, 8, Frame::Measured).unwrap(),
            [Some(marks); 2]
        );
        assert_eq!(world_issue(&issued, 9, Frame::Measured).unwrap(), [None; 2]);
        assert_eq!(distance([marks[0]], [marks[1]]).unwrap(), int(7));
    }
}

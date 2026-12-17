//! Compare diagnoses on one exact predictor and one evidence tape. The
//! raw and support-only columns are alarms, not alternative fitted models.
#[cfg(feature = "experimental")]
#[path = "signals/impulse.rs"]
mod impulse;
#[path = "signals/precision.rs"]
mod precision;

use super::chart::{Chart, Math, Model, Point, ZERO, point, sub};
use super::exact::{Q, int};

const WINDOW: usize = 4;
const CONFIRM: usize = 2;
const EDGE: usize = 12;
const RETURN: usize = 27;
const TICKS: usize = 40;

#[derive(Clone, Copy)]
enum View {
    Exact(Point),
    Bounded([Point; 2]),
    NoSecondCoordinate,
}

#[derive(Clone, Copy)]
struct Receipt {
    epoch: u8,
    view: View,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cue {
    Warming,
    Match,
    SupportExit,
    InSpanMiss,
    Recalibrate,
    MissingCoordinate,
    CompatibleBounds,
    PredictionOutsideBounds,
    SupportOutsideBounds,
}

impl Cue {
    fn response(self) -> &'static str {
        match self {
            Self::Warming => "withhold until validated",
            Self::Match => "hold; consider cheaper chart",
            Self::SupportExit => "invalidate; test larger support",
            Self::InSpanMiss => "invalidate; refit law",
            Self::Recalibrate => "discard old chart; reacquire",
            Self::MissingCoordinate => "withhold; keep rank unresolved",
            Self::CompatibleBounds => "withhold; bounds do not resolve rank",
            Self::PredictionOutsideBounds => "reject the prediction, not the support",
            Self::SupportOutsideBounds => "exclude support; wait for exact confirmation",
        }
    }
}
#[derive(Debug, PartialEq, Eq)]
struct Row {
    issued: Option<Point>,
    cue: Cue,
    raw_lift_alarm: bool,
    support_lift_alarm: bool,
    proposed: Option<usize>,
    accepted: Option<usize>,
    rank_before: Option<usize>,
    exact_error: Option<Point>,
}

#[derive(Default)]
struct Work {
    fits: usize,
    fits_rows: usize,
    forecasts: usize,
    support_checks: usize,
    confirm_checks: usize,
    peak_rows: usize,
}

struct Trial {
    epoch: Option<u8>,
    history: Vec<Point>,
    active: Option<Model>,
    admitted_support: Option<Chart>,
    candidate: Option<(Model, usize)>,
    work: Work,
}

impl Trial {
    fn new() -> Self {
        Self {
            epoch: None,
            history: Vec::with_capacity(WINDOW),
            active: None,
            admitted_support: None,
            candidate: None,
            work: Work::default(),
        }
    }

    fn observe(&mut self, receipt: Receipt) -> Math<Row> {
        // These values depend only on earlier accepted deliveries. Do not
        // retry after looking at the receipt or score another epoch as a miss.
        let old = self.active;
        let last = self.history.last().copied();
        let issued = forecast(old, last)?;
        let pending = forecast(self.candidate.map(|(m, _)| m), last)?;
        self.work.forecasts += usize::from(issued.is_some()) + usize::from(pending.is_some());
        let mut row = Row {
            issued,
            cue: Cue::Warming,
            raw_lift_alarm: false,
            support_lift_alarm: false,
            proposed: None,
            accepted: None,
            rank_before: old.map(|m| m.chart.rank),
            exact_error: None,
        };
        let new_frame = self.epoch.is_some_and(|e| e != receipt.epoch);
        self.epoch = Some(receipt.epoch);
        if new_frame {
            self.admitted_support = None;
            self.active = None;
            self.cut_history();
            row.cue = Cue::Recalibrate;
        }
        let p = match receipt.view {
            View::NoSecondCoordinate => {
                self.cut_history();
                if !new_frame {
                    row.cue = Cue::MissingCoordinate;
                }
                return Ok(row);
            }
            View::Bounded([lo, hi]) => {
                if !new_frame {
                    row.cue = self.bounded_cue(old, issued, lo, hi)?;
                    if matches!(
                        row.cue,
                        Cue::SupportOutsideBounds | Cue::PredictionOutsideBounds
                    ) {
                        self.active = None;
                    }
                }
                self.cut_history();
                return Ok(row);
            }
            View::Exact(p) => p,
        };
        if !new_frame {
            self.settle_exact(old, pending, p, &mut row)?;
        }
        if self.history.len() == WINDOW {
            self.history.remove(0);
        }
        self.history.push(p);
        self.work.peak_rows = self.work.peak_rows.max(self.history.len());
        if self.candidate.is_none()
            && self.active.is_none_or(|m| m.chart.rank != 0)
            && self.history.len() == WINDOW
        {
            self.work.fits_rows += WINDOW;
            if let Some(m) = Model::fit(&self.history, &mut self.work.fits)?
                && self.active.is_none_or(|a| m.chart.rank < a.chart.rank)
            {
                row.proposed = Some(m.chart.rank);
                self.candidate = Some((m, 0));
            }
        }
        Ok(row)
    }

    fn bounded_cue(
        &mut self,
        old: Option<Model>,
        issued: Option<Point>,
        lo: Point,
        hi: Point,
    ) -> Math<Cue> {
        let Some(model) = old else {
            return Ok(Cue::CompatibleBounds);
        };
        self.work.support_checks += 2;
        let a = model.chart.read(lo)?.1;
        let b = model.chart.read(hi)?.1;
        // At fixed x, an affine chart's residual is linear on the measured
        // y segment. At most one component varies (also at rank zero).
        Ok(if !(0..2).all(|i| encloses(a[i], b[i], int(0))) {
            Cue::SupportOutsideBounds
        } else if issued.is_some_and(|p| !fits_bounds(p, lo, hi)) {
            Cue::PredictionOutsideBounds
        } else {
            Cue::CompatibleBounds
        })
    }

    fn settle_exact(
        &mut self,
        old: Option<Model>,
        pending: Option<Point>,
        p: Point,
        row: &mut Row,
    ) -> Math<()> {
        if let Some(q) = row.issued {
            row.exact_error = Some(sub(p, q)?);
        }
        if let Some(model) = old {
            self.work.support_checks += 1;
            row.raw_lift_alarm = row.issued.is_some_and(|q| q != p);
            row.support_lift_alarm = model.chart.read(p)?.1 != ZERO;
            row.cue = if row.support_lift_alarm {
                Cue::SupportExit
            } else if row.raw_lift_alarm {
                Cue::InSpanMiss
            } else if row.issued.is_some() {
                Cue::Match
            } else {
                Cue::Warming
            };
            if row.raw_lift_alarm || row.support_lift_alarm {
                self.active = None;
            }
        }
        if let Some((m, confirmations)) = self.candidate.take() {
            self.work.confirm_checks += 1;
            if pending == Some(p) && self.confirms_support(m, p)? {
                if confirmations + 1 == CONFIRM {
                    row.accepted = Some(m.chart.rank);
                    self.active = Some(m);
                    self.admitted_support = Some(m.chart);
                } else {
                    self.candidate = Some((m, confirmations + 1));
                }
            }
        }
        Ok(())
    }

    fn confirms_support(&mut self, model: Model, p: Point) -> Math<bool> {
        if let Some(old) = self.admitted_support
            && model.chart.rank > old.rank
        {
            self.work.support_checks += 1;
            // A larger chart predicting a line after one wild point
            // does not validate the extra direction.
            return Ok(old.read(p)?.1 != ZERO);
        }
        Ok(true)
    }

    fn cut_history(&mut self) {
        self.history.clear();
        self.candidate = None;
    }
}

fn forecast(model: Option<Model>, last: Option<Point>) -> Math<Option<Point>> {
    match (model, last) {
        (Some(m), Some(p)) => m.predict(p),
        _ => Ok(None),
    }
}

fn encloses(a: Q, b: Q, x: Q) -> bool {
    a.min(b) <= x && x <= a.max(b)
}

fn fits_bounds(p: Point, lo: Point, hi: Point) -> bool {
    p[0] == lo[0] && encloses(lo[1], hi[1], p[1])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Case {
    Stable,
    LiftReturn,
    Outlier,
    InSpan,
    Camera,
    Occluded,
    Resolution,
}

const CASES: [Case; 7] = [
    Case::Stable,
    Case::LiftReturn,
    Case::Outlier,
    Case::InSpan,
    Case::Camera,
    Case::Occluded,
    Case::Resolution,
];

impl Case {
    // Case names, rank truth, and the edge times are scorer-only. A receipt
    // carries only the declared camera epoch and the delivered reading.
    fn receipt(self, t: usize) -> Receipt {
        let x = t as i128;
        let y = if self == Self::Occluded
            || (self == Self::LiftReturn && (EDGE..RETURN).contains(&t))
        {
            if t.is_multiple_of(2) { 2 } else { -2 }
        } else if self == Self::Outlier && t == EDGE {
            2
        } else {
            0
        };
        let camera = self == Self::Camera && t >= EDGE;
        let view = if self == Self::Occluded && (EDGE..EDGE + 5).contains(&t) {
            View::NoSecondCoordinate
        } else if self == Self::Resolution && t == EDGE {
            View::Bounded([point([x, -1]), point([x, 1])])
        } else if self == Self::Resolution && t == EDGE + 2 {
            View::Bounded([point([x, 1]), point([x, 3])])
        } else if camera {
            View::Exact(point([-y, x]))
        } else if self == Self::InSpan && t >= EDGE {
            View::Exact(point([2 * x - EDGE as i128 + 1, y]))
        } else {
            View::Exact(point([x, y]))
        };
        Receipt {
            epoch: u8::from(camera),
            view,
        }
    }
}

pub(super) fn run() -> Math<()> {
    println!(
        "Common tape: two coordinate requests per tick; at most four exact retained rows, one fit per tick, and two later exact targets before keeping any candidate. Raw lift and support lift are alarm controls on the same forecast. Unknown coordinates or bounds do not become exact training words."
    );
    for case in CASES {
        let mut trial = Trial::new();
        let (mut raw_false, mut support_false, mut commits_false) = (0, 0, 0);
        let (mut raw_delay, mut support_delay, mut lift_delay, mut contract_delay) =
            (None, None, None, None);
        let (mut exact, mut misses, mut refused, mut unavailable, mut loss) = (0, 0, 0, 0, 0.0);
        let mut previous_rank = None;
        for t in 0..TICKS {
            let receipt = case.receipt(t);
            let row = trial.observe(receipt)?;
            if row.cue == Cue::Recalibrate {
                previous_rank = None;
            }
            let lifting = case == Case::LiftReturn && (EDGE..RETURN).contains(&t);
            if row.raw_lift_alarm {
                if lifting {
                    raw_delay.get_or_insert(t - EDGE);
                } else {
                    raw_false += 1;
                }
            }
            if row.support_lift_alarm {
                if lifting {
                    support_delay.get_or_insert(t - EDGE);
                } else {
                    support_false += 1;
                }
            }
            if let Some(rank) = row.accepted {
                if previous_rank.is_some_and(|old| rank > old) {
                    if lifting {
                        lift_delay.get_or_insert(t - EDGE);
                    } else {
                        commits_false += 1;
                    }
                }
                if case == Case::LiftReturn && t >= RETURN && previous_rank == Some(2) && rank == 1
                {
                    contract_delay.get_or_insert(t - RETURN);
                }
                previous_rank = Some(rank);
            }
            match row.exact_error {
                Some(error) => {
                    exact += usize::from(error == ZERO);
                    misses += usize::from(error != ZERO);
                    loss += error.into_iter().map(|q| q.f64().abs()).sum::<f64>();
                }
                None if matches!(receipt.view, View::Exact(_)) && row.cue != Cue::Recalibrate => {
                    refused += 1
                }
                None => unavailable += 1,
            }
            if !matches!(row.cue, Cue::Match | Cue::Warming)
                || row.proposed.is_some()
                || row.accepted.is_some()
            {
                println!(
                    "{case:?} t={t} cue={:?} action={:?} rank={:?} raw_lift={} support_lift={} trial={:?} keep={:?}",
                    row.cue,
                    row.cue.response(),
                    row.rank_before,
                    row.raw_lift_alarm,
                    row.support_lift_alarm,
                    row.proposed,
                    row.accepted
                );
            }
        }
        let w = trial.work;
        println!(
            "{case:?}: false lift alarms raw/support={raw_false}/{support_false}; false lift admissions={commits_false}; lift lag raw/support/kept={raw_delay:?}/{support_delay:?}/{lift_delay:?}; contraction lag={contract_delay:?}; exact/wrong/refused/unavailable={exact}/{misses}/{refused}/{unavailable}; issued absolute error={loss:.3}; fits/fit_rows/forecasts/support/confirmation/peak_rows={}/{}/{}/{}/{}/{}",
            w.fits, w.fits_rows, w.forecasts, w.support_checks, w.confirm_checks, w.peak_rows
        );
    }
    precision::run();
    #[cfg(feature = "experimental")]
    impulse::run();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(case: Case) -> Vec<Row> {
        let mut a = Trial::new();
        (0..TICKS)
            .map(|t| a.observe(case.receipt(t)).unwrap())
            .collect()
    }

    #[test]
    fn rank_signals_causally_distinguish_a_lift_from_one_outlier() {
        let changing = rows(Case::LiftReturn);
        let outlier = rows(Case::Outlier);
        assert_eq!(changing[..=EDGE], outlier[..=EDGE]);
        assert!(changing[EDGE].support_lift_alarm && outlier[EDGE].support_lift_alarm);
        assert!(outlier[EDGE..].iter().all(|r| r.accepted != Some(2)));
        let kept = changing.iter().position(|r| r.accepted == Some(2)).unwrap();
        let proposed = changing[..kept]
            .iter()
            .rposition(|r| r.proposed == Some(2))
            .unwrap();
        assert_eq!(kept - proposed, CONFIRM);
        assert!(changing[RETURN..].iter().any(|r| r.accepted == Some(1)));
    }

    #[test]
    fn rank_signals_separate_an_in_span_miss_camera_and_occlusion() {
        let span = rows(Case::InSpan);
        assert_eq!(span[EDGE].cue, Cue::InSpanMiss);
        assert!(span[EDGE].raw_lift_alarm && !span[EDGE].support_lift_alarm);
        let camera = rows(Case::Camera);
        assert!(camera[EDGE].issued.is_some());
        assert_eq!(camera[EDGE].cue, Cue::Recalibrate);
        assert_eq!(camera[EDGE].exact_error, None);
        let occluded = rows(Case::Occluded);
        assert!(
            occluded[EDGE..EDGE + 5]
                .iter()
                .all(|r| r.cue == Cue::MissingCoordinate)
        );
        assert!(
            occluded[EDGE..]
                .iter()
                .all(|r| !r.support_lift_alarm && r.accepted.is_none())
        );
        assert!(
            occluded[EDGE + 6..]
                .iter()
                .all(|r| r.exact_error == Some(ZERO))
        );
    }

    #[test]
    fn rank_signal_bounds_exclude_a_line_without_forging_an_exact_point() {
        let r = rows(Case::Resolution);
        assert_eq!(r[EDGE].cue, Cue::CompatibleBounds);
        assert_eq!(r[EDGE + 2].cue, Cue::SupportOutsideBounds);
        assert!(
            r[EDGE..]
                .iter()
                .all(|r| !r.support_lift_alarm && r.accepted != Some(2))
        );
        assert!(r[EDGE + 2].exact_error.is_none());
        assert!(r[EDGE + 3].rank_before.is_none());
        assert!(r[EDGE + 9..].iter().all(|r| r.exact_error == Some(ZERO)));

        let mut trial = Trial::new();
        for t in 0..EDGE {
            trial.observe(Case::Stable.receipt(t)).unwrap();
        }
        let x = EDGE as i128 + 1;
        let bounded_miss = trial
            .observe(Receipt {
                epoch: 0,
                view: View::Bounded([point([x, -1]), point([x, 1])]),
            })
            .unwrap();
        assert_eq!(bounded_miss.cue, Cue::PredictionOutsideBounds);
        assert!(bounded_miss.exact_error.is_none());
    }
}

//! Reread an arrived window in either direction. Historical tests can propose
//! a change; only the ordinary runner's *next* receipt can validate it.
use super::chart::{Math, Model, Point, ZERO, point, sub};
use super::runner::{HISTORY, Mode, Outcome, Runner};

// Three spanning affine source points, a destination, and a reserved target.
const SHORT: usize = 5;
// Identical per-delivery allowance in fit/validation input rows. Reversal
// copies are also charged. Actual spending, not just the grant, is reported.
const BUDGET: usize = 4 * HISTORY * HISTORY;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tap {
    Fixed,
    Forward,
    Backward,
    Inverse,
    Both,
}
use Tap::*;

#[derive(Default, Debug)]
struct Work {
    fits: usize,
    rows: usize,
    checks: usize,
    copies: usize,
    cap_hits: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Probe {
    rank: Option<usize>,
    residual: Option<Point>,
}

// All three reserve a target excluded from the fit. The backward fit and
// inverse-of-forward fit use *the same pairs*, in opposite orders, and are
// scored against the same earlier target. A singular map is not inverted.
fn probe(s: &[Point], tap: Tap, work: &mut Work) -> Math<Probe> {
    let last = s.len() - 1;
    let mut reversed = [ZERO; HISTORY];
    let (train, source, target) = match tap {
        Backward => {
            let r = &mut reversed[..last];
            for (out, &p) in r.iter_mut().zip(s[1..].iter().rev()) {
                *out = p;
            }
            work.copies += last;
            (&*r, s[1], s[0])
        }
        Inverse => (&s[1..], s[1], s[0]),
        _ => (&s[..last], s[last - 1], s[last]),
    };
    work.rows += s.len();
    let Some(m) = Model::fit(train, &mut work.fits)? else {
        return Ok(Probe::default());
    };
    work.checks += 1;
    let pred = if tap == Inverse {
        m.previous(source)?
    } else if tap == Backward && m.chart.rank == 0 {
        None
    } else {
        m.predict(source)?
    };
    Ok(Probe {
        rank: Some(m.chart.rank),
        residual: pred.map(|p| sub(target, p)).transpose()?,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Offer {
    start: usize,
    depth: usize,
    rank: usize,
    split: bool,
}

fn select(r: &Runner, t: usize, tap: Tap, work: &mut Work) -> Math<Option<(Offer, Model)>> {
    let hist = r.prefix();
    let max = if tap == Fixed {
        SHORT.min(hist.len())
    } else {
        hist.len()
    };
    let mut left = BUDGET;
    for width in (SHORT..=max).rev() {
        // Reserve for this candidate's worst path before touching it. Refund
        // unused rows after an early rejection. No evidence is silently skipped.
        let cost = match tap {
            Both => 4,
            Backward => 3,
            _ => 2,
        } * width;
        if cost > left {
            work.cap_hits += 1;
            break;
        }
        let before = work.rows + work.copies;
        let s = &hist[hist.len() - width..];
        let tested = probe(s, if tap == Both { Forward } else { tap }, work)?;
        let valid = tested.residual == Some(ZERO)
            && (tap != Both || probe(s, Backward, work)?.residual == Some(ZERO));
        if valid {
            work.rows += width;
            if let Some(mut m) = Model::fit(s, &mut work.fits)? {
                if m.chart.rank == 2
                    && let Ok(blocks) = m.split()?
                {
                    m = blocks;
                }
                if r.active.is_none_or(|a| {
                    (m.chart.rank, m.coefficients()) < (a.chart.rank, a.coefficients())
                }) {
                    return Ok(Some((
                        Offer {
                            start: t + 1 - width,
                            depth: width,
                            rank: m.chart.rank,
                            split: m.split,
                        },
                        m,
                    )));
                }
            }
        }
        left -= work.rows + work.copies - before;
    }
    Ok(None)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Row {
    t: usize,
    issued: Option<Point>,
    trial: Option<Point>,
    verdict: Outcome,
    offered: Option<Offer>,
    admitted: Option<Offer>,
    state: Option<(usize, bool)>,
}

fn replay(tape: &[Point], tap: Tap) -> Math<(Vec<Row>, Runner, Work)> {
    let mut runner = Runner::new(Mode::Tapped);
    let mut work = Work::default();
    let mut pending = None;
    let mut trace = Vec::with_capacity(tape.len());
    for (t, &p) in tape.iter().enumerate() {
        let f = runner.issue()?;
        let v = runner.receive(f, t as u64, p)?;
        let admitted = pending.take().filter(|_| v.changed);
        // A short forward tap watches for contraction even if the large chart
        // still predicts correctly. Its reads and fits are not free.
        let short_suggests_smaller = if tap != Fixed
            && let Some(m) = runner.active
            && m.chart.rank > 0
            && runner.prefix().len() >= SHORT
        {
            let h = runner.prefix();
            let short = probe(&h[h.len() - SHORT..], Forward, &mut work)?;
            short.residual == Some(ZERO) && short.rank.is_some_and(|k| k < m.chart.rank)
        } else {
            false
        };
        if (tap == Fixed || runner.active.is_none() || short_suggests_smaller)
            && let Some((offer, m)) = select(&runner, t, tap, &mut work)?
        {
            runner.propose(m);
            pending = Some(offer);
        }
        trace.push(Row {
            t,
            issued: f.primary.map(|p| p.read),
            trial: f.trial.map(|p| p.read),
            verdict: v.outcome,
            offered: pending,
            admitted,
            state: runner.active.map(|m| (m.chart.rank, m.split)),
        });
    }
    Ok((trace, runner, work))
}

fn diagnostics(name: &str, samples: &[[i128; 2]]) -> Math<()> {
    let s: Vec<_> = samples.iter().copied().map(point).collect();
    for tap in [Forward, Backward, Inverse] {
        let mut work = Work::default();
        let result = probe(&s, tap, &mut work)?;
        let target = if tap == Forward { s.len() - 1 } else { 0 };
        println!(
            "history {name} {tap:?}: as_of={} fit_excludes_target={target} order(observed affine dimension)={:?} held_out_residual={:?}",
            s.len() - 1,
            result.rank,
            result.residual.map(super::display)
        );
    }
    Ok(())
}

pub(super) fn run() -> Math<()> {
    let line: Vec<_> = (0..36).map(|t| point([t, 0])).collect();
    let mut outlier = line.clone();
    outlier[12] = point([12, 1]);
    let mut shift = line.clone();
    for (i, p) in shift[12..24].iter_mut().enumerate() {
        *p = point([12 + i as i128, 1 << i]);
    }
    println!(
        "Grants: {HISTORY} receipts, {BUDGET} candidate rows/tick plus one {SHORT}-row contraction probe. Reverse copies billed separately. Edge=start of supported suffix, not a known physical change. Online forecasts are issued one tick before their target."
    );
    for (name, s, edges) in [
        ("stable", &line, &[][..]),
        ("outlier", &outlier, &[][..]),
        ("shift-return", &shift, &[12usize, 24][..]),
    ] {
        for tap in [Fixed, Forward, Backward, Inverse, Both] {
            let (rows, r, w) = replay(s, tap)?;
            let mismatches: Vec<_> = rows
                .iter()
                .filter(|r| matches!(r.verdict, Outcome::OutsideSupport | Outcome::WrongDynamics))
                .map(|r| r.t)
                .collect();
            let mut admissions = 0;
            for row in &rows {
                if let Some(o) = row.admitted {
                    admissions += 1;
                    println!(
                        "{name} {tap:?}: suffix_start={} depth={} rank={} split={} proposal_issue={} checked_target={} trial={} first_active_issue={} target={} residual={:?}",
                        o.start,
                        o.depth,
                        o.rank,
                        o.split,
                        row.t - 1,
                        row.t,
                        super::display(row.trial.unwrap()),
                        row.t,
                        row.t + 1,
                        rows.get(row.t + 1)
                            .and_then(|n| n.issued.map(|p| sub(s[n.t], p)))
                            .transpose()?
                            .map(super::display)
                    );
                }
            }
            for (i, &edge) in edges.iter().enumerate() {
                let end = edges.get(i + 1).copied().unwrap_or(s.len());
                let region = &rows[edge..end];
                let alarm = mismatches
                    .iter()
                    .copied()
                    .find(|&t| (edge..end).contains(&t));
                let edge_error = region
                    .iter()
                    .find_map(|r| r.admitted.map(|o| o.start.abs_diff(edge)));
                let first_correct = region
                    .iter()
                    .find(|r| r.verdict == Outcome::Match)
                    .map(|r| r.t - edge);
                println!(
                    "{name} {tap:?} true_edge={edge} detection_delay={:?} localization_error={edge_error:?} first_checked_correct_delay={first_correct:?}",
                    alarm.map(|t| t - edge)
                );
            }
            let a = r.account;
            println!(
                "{name} {tap:?}: paid rows/fits/reverse_copies/validation_checks/cap_hits={}/{}/{}/{}/{}; admissions={admissions} mismatch_ticks={mismatches:?} correct/wrong/abstained={}/{}/{} peak_receipts={} peak_model_words={}",
                w.rows,
                w.fits,
                w.copies,
                w.checks,
                w.cap_hits,
                a.matched,
                a.missed,
                a.abstained,
                a.peak_receipts,
                a.peak_model_words
            );
        }
    }
    diagnostics(
        "invertible",
        &[[0, 1], [1, 2], [2, 4], [3, 8], [4, 16], [5, 32]],
    )?;
    diagnostics(
        "delay/zero root",
        &[[3, 4], [0, 3], [0, 0], [0, 0], [0, 0], [0, 0]],
    )?;
    diagnostics("clamped", &[[2, 0], [1, 0], [0, 0], [0, 0], [0, 0]])?;
    diagnostics(
        "drifting",
        &[[5, 0], [1, 0], [2, 0], [3, 0], [4, 0], [8, 0]],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverse_and_inverse_agree_on_an_unseen_invertible_predecessor() {
        let mut s: Vec<_> = (0..7).map(|t| point([t, 1 << t])).collect();
        // The first receipt is not in either reversed training sample.
        s[0] = point([11, 1]);
        let a = probe(&s, Backward, &mut Work::default()).unwrap();
        let b = probe(&s, Inverse, &mut Work::default()).unwrap();
        assert_eq!(a, b);
        assert_eq!((a.rank, a.residual), (Some(2), Some(point([11, 0]))));
    }

    #[test]
    fn same_later_queue_cannot_identify_a_clamped_predecessor() {
        for source in [0, 1] {
            let s = [point([source, 0]), ZERO, ZERO, ZERO, ZERO];
            for tap in [Backward, Inverse] {
                assert_eq!(probe(&s, tap, &mut Work::default()).unwrap().residual, None);
            }
        }
        let s = [[3, 4], [0, 3], [0, 0], [0, 0]].map(point);
        let m = Model::fit(&s, &mut 0).unwrap().unwrap();
        assert_eq!(m.chart.rank, 2);
        assert_eq!(m.previous(ZERO).unwrap(), None);
    }

    #[test]
    fn unread_fork_cannot_change_forecasts_or_edge_receipts() {
        let same: Vec<_> = (0..24).map(|t| point([t, 0])).collect();
        let mut changed = same.clone();
        for (i, p) in changed[12..].iter_mut().enumerate() {
            *p = point([12 + i as i128, 1 << i]);
        }
        for tap in [Fixed, Forward, Backward, Inverse, Both] {
            let (left, _, _) = replay(&same, tap).unwrap();
            let (right, r, _) = replay(&changed, tap).unwrap();
            assert_eq!(left[..12], right[..12]);
            assert_eq!(left[12].issued, right[12].issued);
            assert_eq!(right[12].verdict, Outcome::OutsideSupport);
            assert!(
                right[13..]
                    .iter()
                    .any(|v| v.admitted.is_some_and(|o| o.rank == 2)
                        && v.trial == Some(changed[v.t]))
            );
            assert!(r.account.peak_receipts <= HISTORY);
        }
    }
}

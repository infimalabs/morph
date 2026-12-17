//! Forecast the next observed vector from closed, exact transition pairs.
#[path = "stream_closure/cadences.rs"]
mod cadences;
#[path = "stream_closure/chart.rs"]
mod chart;
#[cfg(all(test, feature = "experimental"))]
#[path = "stream_closure/drive.rs"]
mod drive;
#[allow(dead_code)]
#[path = "support/exact.rs"]
mod exact;
#[cfg(feature = "experimental")]
#[path = "stream_closure/fragments.rs"]
mod fragments;
#[path = "stream_closure/horizons.rs"]
mod horizons;
#[cfg(all(test, feature = "experimental"))]
#[path = "stream_closure/plastic_identities.rs"]
mod plastic_identities;
#[cfg(all(test, feature = "experimental"))]
#[path = "stream_closure/ports.rs"]
mod ports;
#[path = "stream_closure/recorded.rs"]
mod recorded;
#[cfg(all(test, feature = "experimental"))]
#[path = "stream_closure/rejoin.rs"]
mod rejoin;
#[path = "stream_closure/rig.rs"]
mod rig;
#[path = "stream_closure/runner.rs"]
mod runner;
#[path = "stream_closure/signals.rs"]
mod signals;
#[path = "stream_closure/tail.rs"]
mod tail;
#[path = "stream_closure/taps.rs"]
mod taps;

use chart::{Math, Point, point};
use runner::{Forecast, Issued, Mode, Runner, Settled};
use std::io::{self, BufRead, Read, Write};

fn fixture() -> impl Iterator<Item = [i128; 2]> {
    // Translation on a line, two independent directions, then coupled
    // evolution in the same plane, and a return to a different line.
    (0..8)
        .map(|x| [x, 0])
        .chain((0..9).map(|i| [8 + i, (2 << i) - 1]))
        .chain((1..=8).scan([16, 511], |p, _| {
            *p = [p[0] + p[1], p[1] + 1];
            Some(*p)
        }))
        .chain((0..9).map(|i| [5_000 + 2 * i, 7]))
        .chain((1..=8).map(|i| [5_016 - 3 * i, 7]))
}

fn display(p: Point) -> String {
    let scalar = |q: exact::Q| {
        let (n, d) = q.parts();
        if d == 1 {
            n.to_string()
        } else {
            format!("{n}/{d}")
        }
    };
    format!("[{}, {}]", scalar(p[0]), scalar(p[1]))
}

fn emit(issued: Issued) {
    let read = |x: Option<Forecast>| x.map_or_else(|| "abstain".into(), |x| display(x.read));
    if let Some(tick) = issued.tick {
        println!(
            "before tick {tick}: next={} trial={}",
            read(issued.primary),
            read(issued.trial)
        );
    } else if issued.exhausted {
        println!("abstain: no representable next tick");
    } else {
        println!("before first receipt: abstain (no adjacent pair)");
    }
}

fn settle(tick: u64, p: Point, v: Settled) {
    print!("receipt {tick} {}: {:?}", display(p), v.outcome);
    for (name, value) in [
        ("coordinates", v.coordinates),
        ("support_residual", v.support_residual),
        ("forecast_residual", v.forecast_residual),
    ] {
        if let Some(value) = value {
            print!(" {name}={}", display(value));
        }
    }
    if v.split_revoked {
        print!("; split revoked");
    }
    if v.changed {
        let model = v.kept.unwrap();
        print!(
            "; validated {:?} -> rank {} {} origin={} basis=({}, {}) chart_offset={} chart_columns=({}, {})",
            v.from_rank,
            model.chart.rank,
            if model.split {
                "independent blocks"
            } else {
                "single chart"
            },
            display(model.chart.origin),
            display(model.chart.basis[0]),
            display(model.chart.basis[1]),
            display(model.intercept),
            display(model.columns[0]),
            display(model.columns[1])
        );
    }
    if let Some(reason) = v.split_refused {
        print!("; split refused: {reason}");
    }
    println!();
}

fn demo() -> Math<()> {
    let mut arms = [Mode::Adaptive, Mode::Full, Mode::Line, Mode::Persistence].map(Runner::new);
    for (tick, p) in fixture().map(point).enumerate() {
        let issued = arms[0].issue()?;
        emit(issued);
        settle(tick as u64, p, arms[0].receive(issued, tick as u64, p)?);
        for arm in &mut arms[1..] {
            arm.receive(arm.issue()?, tick as u64, p)?;
        }
    }
    println!(
        "All arms see the same receipts; trials are scored separately from commissioned forecasts. Word counts are description size, not Rust byte size. Dense and split transitions count scalar multiply-adds; fits and split attempts are separate work, not free or timed."
    );
    for (name, arm) in [
        "adaptive",
        "full (rank 2 only)",
        "line (rank 1 only)",
        "persistence",
    ]
    .into_iter()
    .zip(arms)
    {
        println!("{name}: {:?}", arm.account);
    }
    Ok(())
}

fn input(mut reader: impl BufRead) -> Result<(), String> {
    let mut runner = Runner::new(Mode::Adaptive);
    let mut line = String::new();
    let arithmetic = |e| format!("exact arithmetic refused: {e:?}; no rounded model issued");
    loop {
        let issued = runner.issue().map_err(arithmetic)?;
        emit(issued);
        io::stdout().flush().map_err(|e| e.to_string())?;
        line.clear();
        let n = reader
            .by_ref()
            .take(160)
            .read_line(&mut line)
            .map_err(|e| e.to_string())?;
        if n == 0 {
            return Ok(());
        }
        if n == 160 && !line.ends_with('\n') {
            return Err("receipt exceeds 159 bytes".into());
        }
        let mut values = line.split_ascii_whitespace();
        let invalid = || "expected a u64 tick and two exact signed integer coordinates".to_owned();
        let tick = values
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or_else(invalid)?;
        let x = values
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or_else(invalid)?;
        let y = values
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or_else(invalid)?;
        if values.next().is_some() {
            return Err(invalid());
        }
        let p = point([x, y]);
        settle(
            tick,
            p,
            runner.receive(issued, tick, p).map_err(arithmetic)?,
        );
    }
}

fn main() -> std::process::ExitCode {
    let mut args = std::env::args_os().skip(1);
    let result = match (args.next(), args.next()) {
        (None, None) => demo().map_err(|e| format!("exact arithmetic refused: {e:?}")),
        (Some(mode), None) if mode == "--cadences" => {
            cadences::run();
            Ok(())
        }
        (Some(mode), None) if mode == "--clock-count" => {
            cadences::count::run();
            Ok(())
        }
        (Some(mode), None) if mode == "--clock-consensus" => {
            cadences::consensus::run();
            Ok(())
        }
        (Some(mode), None) if mode == "--taps" => {
            taps::run().map_err(|e| format!("tap replay refused: {e:?}"))
        }
        (Some(mode), None) if mode == "--tail" => {
            tail::run().map_err(|e| format!("tail replay refused: {e:?}"))
        }
        (Some(mode), None) if mode == "--horizons" => {
            horizons::run().map_err(|e| format!("horizon replay refused: {e:?}"))
        }
        (Some(mode), None) if mode == "--signals" => {
            signals::run().map_err(|e| format!("rank signal replay refused: {e:?}"))
        }
        (Some(mode), None) if mode == "--recorded" => {
            recorded::run().map_err(|e| format!("recorded replay refused: {e:?}"))
        }
        (Some(mode), None) if mode == "--rig-clocks" => {
            rig::clocks::run().map_err(|e| format!("observation-clock replay refused: {e:?}"))
        }
        (Some(mode), None) if mode == "--rig" => {
            rig::run().map_err(|e| format!("articulated replay refused: {e:?}"))
        }
        (Some(mode), None) if mode == "--cold-depth" => {
            rig::depth::cold::run().map_err(|e| format!("dormant-frame replay refused: {e:?}"))
        }
        (Some(mode), None) if mode == "--depth" => {
            rig::depth::run().map_err(|e| format!("motion depth replay refused: {e:?}"))
        }
        (Some(mode), Some(directory)) if mode == "--human-motion" && args.next().is_none() => {
            rig::human::run(directory.as_ref())
        }
        #[cfg(feature = "experimental")]
        (Some(mode), None) if mode == "--fragments" => fragments::run(),
        #[cfg(feature = "experimental")]
        (Some(mode), None) if mode == "--confirm-rank" => fragments::confirm_rank(),
        (Some(mode), None) if mode == "--stdin" => input(io::stdin().lock()),
        _ => Err(format!(
            "usage: stream_closure [--stdin | --recorded | --taps | --horizons | --signals | --tail | --rig | --rig-clocks | --depth | --cold-depth | --human-motion DIR | --cadences | --clock-count | --clock-consensus{}]; stdin rows are TICK X Y",
            if cfg!(feature = "experimental") {
                " | --fragments | --confirm-rank"
            } else {
                ""
            }
        )),
    };
    if let Err(error) = result {
        eprintln!("{error}");
        std::process::ExitCode::FAILURE
    } else {
        std::process::ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chart::Model;
    use exact::{Arithmetic, int};
    use runner::Outcome::*;

    fn enter(r: &mut Runner, t: u64, p: Point) -> Settled {
        r.receive(r.issue().unwrap(), t, p).unwrap()
    }

    fn transformed(p: Point) -> Point {
        [
            int(2) * p[0] + p[1] + int(11),
            p[0] + int(3) * p[1] - int(9),
        ]
    }

    #[test]
    fn forecasts_lift_through_affine_changes_and_revoke_on_coupling() {
        let (mut plain, mut moved) = (Runner::new(Mode::Adaptive), Runner::new(Mode::Adaptive));
        let mut changes = Vec::new();
        let (mut outside, mut coupled, mut ambiguous) = (false, false, false);
        for (t, p) in fixture().map(point).enumerate() {
            let a = plain.issue().unwrap();
            let b = moved.issue().unwrap();
            let view = |f: Forecast| {
                (
                    transformed(f.read),
                    f.chart.map(|m| (m.chart.rank, m.split)),
                )
            };
            let observed = |f: Forecast| (f.read, f.chart.map(|m| (m.chart.rank, m.split)));
            assert_eq!(a.primary.map(view), b.primary.map(observed));
            assert_eq!(a.trial.map(view), b.trial.map(observed));
            let x = plain.receive(a, t as u64, p).unwrap();
            let y = moved.receive(b, t as u64, transformed(p)).unwrap();
            assert_eq!(x.outcome, y.outcome);
            assert_eq!(x.split_revoked, y.split_revoked);
            assert_eq!(x.split_refused, y.split_refused);
            if x.changed {
                let m = x.kept.unwrap();
                assert_eq!(m.chart.lift(m.chart.read(p).unwrap().0).unwrap(), p);
                changes.push((x.from_rank, m.chart.rank, m.split));
            }
            outside |= x.outcome == OutsideSupport;
            coupled |= x.outcome == WrongDynamics && x.split_revoked;
            ambiguous |= x.split_refused == Some("repeated/shared mode");
            if t == 34 {
                assert_eq!(x.outcome, WrongDynamics);
                assert_eq!(x.support_residual, Some(chart::ZERO));
                assert!(x.kept.is_none());
            }
        }
        assert!(changes.contains(&(None, 1, false)));
        assert!(changes.contains(&(Some(1), 2, false)));
        assert!(changes.contains(&(Some(2), 2, true)));
        assert!(changes.contains(&(Some(2), 1, false)));
        assert!(changes.contains(&(Some(1), 1, false)));
        assert!(plain.active.is_some_and(|m| m.chart.rank == 1));
        assert!(outside && coupled && ambiguous);
        assert!(plain.account.peak_receipts <= runner::HISTORY);
    }

    #[test]
    fn next_receipt_is_the_first_way_to_distinguish_two_continuations() {
        let (mut clean, mut hidden) = (Runner::new(Mode::Adaptive), Runner::new(Mode::Adaptive));
        for t in 0..8 {
            // The second source could be present but cancel in the entire observable prefix.
            let p = point([i128::from(t), 0]);
            assert_eq!(
                clean.issue().unwrap().primary.map(|x| x.read),
                hidden.issue().unwrap().primary.map(|x| x.read)
            );
            enter(&mut clean, t, p);
            enter(&mut hidden, t, p);
        }
        assert_eq!(enter(&mut clean, 8, point([8, 0])).outcome, Match);
        assert_eq!(enter(&mut hidden, 8, point([8, 1])).outcome, OutsideSupport);
        assert!(hidden.issue().unwrap().primary.is_none());
    }

    #[test]
    fn insufficient_or_discontinuous_transitions_are_not_evidence() {
        let mut fits = 0;
        assert!(
            Model::fit(&[point([0, 0]), point([1, 0]), point([1, 1])], &mut fits)
                .unwrap()
                .is_none()
        );
        let mut runner = Runner::new(Mode::Adaptive);
        for t in 0..5 {
            enter(&mut runner, t, point([i128::from(t), 0]));
        }
        assert_eq!(enter(&mut runner, 7, point([7, 0])).outcome, Missing);
        assert_eq!(enter(&mut runner, 7, point([8, 0])).outcome, OutOfOrder);
        let next = runner.issue().unwrap();
        assert_eq!(next.tick, Some(8));
        assert!(next.primary.is_none() && next.trial.is_none());
        let overflow = Model::fit(
            &[point([i128::MIN, 0]), point([i128::MAX, 0]), point([0, 0])],
            &mut fits,
        );
        assert!(matches!(overflow, Err(Arithmetic::WordExhausted)));
    }

    #[test]
    fn split_recomposes_the_dense_update_off_the_fit_tape() {
        let tape = [point([7, 0]), point([8, 1]), point([9, 3]), point([10, 7])];
        let dense = Model::fit(&tape, &mut 0).unwrap().unwrap();
        let split = dense.split().unwrap().unwrap();
        for ([x, y], expected) in [([0, 4], [1, 9]), ([-8, -11], [-7, -21])] {
            let p = point([x, y]);
            assert_eq!(split.predict(p).unwrap(), Some(point(expected)));
            assert_eq!(split.predict(p).unwrap(), dense.predict(p).unwrap());
        }
        assert_eq!(dense.chart.rank, split.chart.rank);
        assert_eq!((dense.coefficients(), dense.multiply_adds()), (6, 4));
        assert_eq!((split.coefficients(), split.multiply_adds()), (4, 2));
    }
}

//! Stream format for the returning-load trial. Each stdin count is one host tick;
//! neither a visit boundary nor its label is an input to a rule.
use super::kept::{RECOMMENDED, RMS_SPAN};
use super::live::observe_queue;
use super::live_rule::{Changes, Ladder, Measure, Menu, Span, rule, shadows};
use super::thread_host::{CROWDED, Decide, Host, INSTANT};
use super::throttle::{Reading, fixed_band};
use crate::DAY;
use std::io::{self, BufWriter, Write};

/// Fixed Share over four causal arrival forecasters. Predict first, score that
/// forecast when its count arrives, then update both means and mixture weights.
fn change() -> Decide {
    const GAIN: [f64; 4] = [1.0, 0.125, 1.0 / 64.0, 1.0 / 240.0];
    const SHARE: f64 = 1.0 / 32.0;
    let mut means = [0.0_f64; 4];
    let mut weights = [0.25; 4];
    Box::new(move |_, held, reading, _| {
        let Some(r) = reading else { return held };
        if let Some(n) = r.previous {
            let n = n as f64;
            for i in 0..4 {
                let error = n - means[i];
                weights[i] *= (-(error.abs() / 16.0).min(1.0)).exp();
                means[i] += GAIN[i] * error;
            }
            let total: f64 = weights.iter().sum();
            for weight in &mut weights {
                *weight = (1.0 - SHARE) * *weight / total + SHARE / 4.0;
            }
        }
        let forecast: f64 = weights.iter().zip(means.iter()).map(|(w, m)| w * m).sum();
        r.waiting.div_ceil(2).max(forecast.round() as u64)
    })
}

/// Same physical replay as the rest of Flux. Work is candidate updates, not CPU
/// time: one shadow-pool tick per active shadow, or one forecast update per expert.
fn replay(jobs: &[u64], host: Host, delay: usize, mut row: impl FnMut(&str, usize, [u64; 4])) {
    let mut play = |name: &str, decide: Decide, updates: u64| {
        observe_queue(
            jobs,
            delay,
            host,
            decide,
            |_| {},
            |t, tick| {
                row(
                    name,
                    t,
                    [
                        tick.cost.iter().sum(),
                        tick.cost[2],
                        tick.started + tick.stopped,
                        if tick.delivered_count { updates } else { 0 },
                    ],
                );
            },
        );
    };
    let measured = |ladder, span| Changes {
        menu: Menu::Measured(Measure::RootMeanSquare, ladder, span),
        ..RECOMMENDED
    };
    for (name, changes) in [
        ("morph", RECOMMENDED),
        ("plastic", measured(Ladder::Plastic, Span::Last(RMS_SPAN))),
        ("golden", measured(Ladder::Golden, Span::Last(RMS_SPAN))),
        ("day", measured(Ladder::Proportions, Span::Last(DAY))),
        ("ever", measured(Ladder::Proportions, Span::Ever)),
    ] {
        play(
            name,
            rule(host.ticks as u64, changes),
            shadows(changes) as u64,
        );
    }
    for (name, n) in [("fixed4", 4), ("fixed16", 16), ("fixed64", 64)] {
        play(name, Box::new(move |_, _, _, _| n), 0);
    }
    for (name, n) in [("reactive", 15), ("band0", 0), ("band7", 7), ("band24", 24)] {
        let band = fixed_band(n, delay);
        play(
            name,
            Box::new(move |t, held, r: Option<Reading>, _| band(t, held, r)),
            0,
        );
    }
    play("change", change(), 4);
}

pub(crate) fn print() {
    let (host, delay) = match std::env::args().nth(2).as_deref() {
        Some("instant0") => (INSTANT, 0),
        Some("queued4") => (CROWDED, 4),
        _ => {
            eprintln!("usage: flux --return-host instant0|queued4 < counts");
            std::process::exit(2)
        }
    };
    let text = io::read_to_string(io::stdin().lock()).expect("read arrival counts");
    let jobs: Vec<_> = text
        .split_whitespace()
        .map(|s| s.parse::<u64>().expect("unsigned arrival count"))
        .collect();
    let mut out = BufWriter::new(io::stdout().lock());
    replay(&jobs, host, delay, |name, t, [bill, queue, moves, work]| {
        writeln!(out, "{name} {t} {bill} {queue} {moves} {work}").expect("write return-host row");
    });
    out.flush().expect("flush return-host rows");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trials::live::queued_bill;

    #[test]
    fn returned_bill_includes_the_delayed_drain_not_warmup_or_future_work() {
        let mut jobs = vec![1; DAY + 2];
        jobs[DAY + 1] = 120;
        let mut bill = 0;
        let mut last = (0, 0);
        replay(&jobs, CROWDED, 4, |arm, t, [paid, queue, _, work]| {
            if arm == "morph" {
                assert_eq!(
                    work,
                    if (5..jobs.len() + 4).contains(&t) {
                        11
                    } else {
                        0
                    }
                );
                if t >= DAY {
                    bill += paid;
                }
                last = (t, queue);
            }
        });
        let (parts, _) = queued_bill(&jobs, 4, CROWDED, rule(CROWDED.ticks as u64, RECOMMENDED));
        assert_eq!(bill, parts.iter().sum::<u64>());
        assert!(last.0 >= jobs.len());
        assert_eq!(last.1, 0);
    }
}

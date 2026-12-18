use super::{Load, RESERVE, Rule, Run, WARM, WINDOW, Worker, score::Outcome};
use crate::plant::Call;
use std::{error::Error, ffi::OsString, io::Read};

#[derive(Default)]
pub(super) struct Tape {
    pub calls: Vec<Call>,
    pub rates: Vec<u64>,
}

impl Tape {
    pub fn parse(text: &str) -> Result<Self, Box<dyn Error>> {
        const MAX_TICKS: usize = 512;
        const MAX_CALLS: usize = 512;
        const MAX_REFILL: u64 = 64;
        const DURATIONS: std::ops::RangeInclusive<usize> = 1..=64;
        let mut tape = Self::default();
        for (released, line) in text.lines().enumerate() {
            let mut fields = line.split_whitespace();
            let rate = fields.next().ok_or("missing refill")?.parse()?;
            if released >= MAX_TICKS || rate > MAX_REFILL {
                return Err("at most 512 ticks and 64 refill units per tick".into());
            }
            tape.rates.push(rate);
            while let Some(duration) = fields.next() {
                let duration = duration.parse()?;
                let cost = fields.next().ok_or("missing cost")?.parse()?;
                let valid = DURATIONS.contains(&duration) && cost <= RESERVE;
                if tape.calls.len() == MAX_CALLS || !valid {
                    return Err("at most 512 calls; duration 1..64, cost 0..4".into());
                }
                tape.calls.push(Call {
                    released,
                    duration,
                    cost,
                });
            }
        }
        if tape.rates.is_empty() {
            return Err("expected refill [duration cost]... per tick".into());
        }
        Ok(tape)
    }

    pub fn load(&self) -> Load<'_> {
        Load {
            calls: &self.calls,
            rates: &self.rates,
            largest: RESERVE,
            burst: RESERVE * super::LIMIT as u64,
            warm: WARM,
            delay_windows: 1,
        }
    }
}

pub(super) fn fixture(name: &str) -> Tape {
    const PHASE: usize = 4 * WINDOW;
    const STRIDE: usize = 37;
    let mut tape = Tape::default();
    for released in 0..3 * PHASE {
        // Shuffle whole tick bundles by a permutation coprime to 3*PHASE.
        let source = if name == "shuffled" {
            released * STRIDE % (3 * PHASE)
        } else {
            released
        };
        let middle = (PHASE..2 * PHASE).contains(&source);
        let busy = match name {
            "quiet" => false,
            "rate" => true,
            "load" => source >= PHASE,
            "return" | "shuffled" => middle,
            _ => unreachable!(),
        };
        tape.rates
            .push(if name == "rate" && middle { 1 } else { 4 });
        if busy || source.is_multiple_of(4) {
            tape.calls.push(Call {
                released,
                duration: 3,
                cost: 2,
            });
        }
    }
    tape
}

pub(super) fn replay(load: &Load, rule: Rule, trace: bool) -> Outcome {
    let mut run = Run::new(rule);
    for (t, rate) in load.rates.iter().enumerate() {
        let before = run.policy.target;
        let pending = run.policy.pending;
        run.step(load);
        if trace && (2 * WINDOW - 1..3 * WINDOW + 1).contains(&t) {
            let pool = &run.pool;
            let calls = load.calls.iter().filter(|c| c.released == t).count();
            let warming = pool
                .workers
                .iter()
                .filter(|w| matches!(w, Worker::Warming(_)))
                .count();
            println!(
                "t={t} refill={rate} calls={calls} request={before} live={} warm={warming} reserved={} busy={} done={} pending={:?} next={}",
                pool.live,
                pool.reserved,
                pool.row.busy,
                pool.row.completed,
                run.policy.pending,
                run.policy.target,
            );
            if let Some(id) = pending
                && run.policy.pending.is_none()
            {
                let verdict = if before == run.policy.target {
                    "keep"
                } else {
                    "reverse"
                };
                println!("  trial {id:?} closed: {verdict}");
            }
        }
    }
    run.drain(load)
}

fn report(name: &str, tape: &Tape, trace: bool) {
    let load = tape.load();
    let h = load.rates.len();
    println!(
        "{name}: {h} ticks, {} calls; recovery from tick {} / {}",
        load.calls.len(),
        h / 3,
        2 * h / 3
    );
    for rule in [
        Rule::Hold,
        Rule::Prefix,
        Rule::AddOne,
        Rule::Fresh,
        Rule::Gated,
    ] {
        let out = replay(&load, rule, trace && rule == Rule::Gated);
        let b = &out.bill;
        let first = b.first;
        let change = b.recovery(&load, h / 3, 2 * h / 3);
        let back = b.recovery(&load, 2 * h / 3, h);
        let queued = load.calls.len() - out.horizon.completed - out.horizon.busy;
        println!(
            "  {rule:?} first vs hold {first:?} | cutoff done={} busy={} queued={queued} trial={:?} | end={} blocked={} timely={} recover={change:?}/{back:?} reads={} reviews={} starts={} needless={} stops={} warm={} busy={} idle={} waits={} spent={} loss={}",
            out.horizon.completed,
            out.horizon.busy,
            out.trial,
            out.ticks,
            out.blocked,
            b.timely,
            out.reads,
            out.reviews,
            b.starts,
            b.needless,
            b.releases,
            b.warm,
            b.busy,
            b.idle,
            out.row.waits,
            out.row.spent,
            b.loss,
        );
    }
}

pub(crate) fn run(paths: &[OsString]) -> Result<(), Box<dyn Error>> {
    match paths {
        [] => {
            for name in ["quiet", "load", "rate", "return", "shuffled"] {
                report(name, &fixture(name), name == "rate");
            }
        }
        [path] => {
            let mut text = String::new();
            if path == "-" {
                std::io::stdin().read_to_string(&mut text)?;
            } else {
                text = crate::snapshot::text(path)?;
            }
            report("input", &Tape::parse(&text)?, true);
        }
        _ => return Err("usage: pool --tune [FILE|-]".into()),
    }
    Ok(())
}

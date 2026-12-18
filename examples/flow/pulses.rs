//! Quarter-share dividers. The receiver gets one mask per tick, not the settings.
use super::{Credit, grant, rate};
use morph::{credit::serve, partition::Partition};
use std::ffi::OsString;

#[path = "pulse_meter.rs"]
mod meter;
pub(super) use meter::run as run_meter;

const LIMIT: usize = 256; // Print the whole tape, including the end gaps.
const USAGE: &str = "flow --pulses START END TICKS:OUTER:INNER ... (shares in quarters)";

#[derive(Clone, Copy)]
struct Run {
    ticks: usize,
    outer: u64,
    inner: u64,
}

impl Run {
    fn parse(text: &str) -> Result<Self, &'static str> {
        let mut parts = text.split(':');
        let mut number = || {
            parts
                .next()
                .and_then(|s| s.parse::<u64>().ok())
                .ok_or(USAGE)
        };
        let ticks = number()?;
        let outer = number()?;
        let inner = number()?;
        if !(1..=LIMIT as u64).contains(&ticks) || outer > 4 || inner > 4 || parts.next().is_some()
        {
            return Err(USAGE);
        }
        Ok(Self {
            ticks: ticks as usize,
            outer,
            inner,
        })
    }
}

#[derive(Clone)]
struct Divider {
    run: usize,
    within: usize,
    parent: Credit,
    child: Credit,
}

impl Divider {
    fn new() -> Self {
        Self {
            run: 0,
            within: 0,
            parent: Credit::EVEN,
            child: Credit::EVEN,
        }
    }

    fn paint(&mut self, run: Run, tape: &mut [u8]) {
        let (outer, inner) = (rate(64 * run.outer), rate(64 * run.inner));
        for mask in tape {
            *mask = if grant(&mut self.parent, 1, outer) == 0 {
                4
            } else if grant(&mut self.child, 1, inner) == 1 {
                1
            } else {
                2
            };
        }
    }

    fn fill(&mut self, runs: &[Run], mut tape: &mut [u8]) {
        while !tape.is_empty() {
            let r = runs[self.run];
            let n = tape.len().min(r.ticks - self.within);
            self.paint(r, &mut tape[..n]);
            tape = &mut tape[n..];
            self.within += n;
            if self.within == r.ticks {
                self.within = 0;
                self.run += 1;
            }
        }
    }
}

fn flat(runs: &[Run], mut tape: &mut [u8]) {
    let mut owed = [0; 3];
    for r in runs {
        let ends = [r.outer * r.inner, 4 * r.outer, 16];
        let shares = Partition::from_ends(&ends).unwrap();
        let (part, rest) = tape.split_at_mut(r.ticks);
        for mask in part {
            *mask = 1 << serve(&mut owed, shares).unwrap();
        }
        tape = rest;
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Reading {
    on: [usize; 3],
    dark: [usize; 3],
}

fn read(tape: &[u8]) -> Result<Reading, &'static str> {
    let mut result = Reading::default();
    let mut gap = [0; 3];
    for &mask in tape {
        if !matches!(mask, 1 | 2 | 4) {
            return Err("expected exactly one channel");
        }
        for (i, g) in gap.iter_mut().enumerate() {
            if mask == 1 << i {
                result.on[i] += 1;
                *g = 0;
            } else {
                *g += 1;
                result.dark[i] = result.dark[i].max(*g);
            }
        }
    }
    Ok(result)
}

// Channel A's issued minus earned. Reconstruct debts from delivered masks,
// not from the divider, so the same comparison works for all three policies.
fn errors(runs: &[Run], mut tape: &[u8]) -> [i64; 3] {
    let (mut debt, mut previous, mut local, mut retune) = (0, 0, 0, 0);
    for r in runs {
        let (part, rest) = tape.split_at(r.ticks);
        let [a, b, _] = read(part).unwrap().on.map(|x| x as i64);
        let q = r.inner as i64;
        retune += debt * (q - previous);
        debt += r.ticks as i64 * r.outer as i64 - 4 * (a + b);
        local += 4 * a - (a + b) * q;
        previous = q;
        tape = rest;
    }
    [local, 4 * local - debt * previous + retune, retune]
}

fn restart(runs: &[Run], mut tape: &mut [u8]) {
    for r in runs {
        let (part, tail) = tape.split_at_mut(r.ticks);
        Divider::new().fill(std::slice::from_ref(r), part);
        tape = tail;
    }
}

pub(super) fn run(mut args: impl Iterator<Item = OsString>) -> Result<(), &'static str> {
    let mut index = || {
        args.next()
            .and_then(|s| s.to_str()?.parse::<usize>().ok())
            .ok_or(USAGE)
    };
    let window = index()?..index()?;
    let mut runs = Vec::new();
    let mut ticks = 0;
    for arg in args {
        let r = Run::parse(arg.to_str().ok_or(USAGE)?)?;
        ticks += r.ticks;
        if ticks > LIMIT {
            return Err("pulse tape exceeds 256 ticks");
        }
        runs.push(r);
    }
    if ticks == 0 || window.start > window.end || window.end > ticks {
        return Err(USAGE);
    }
    let mut tape = vec![0; ticks];
    let report = |name: &str, tape: &[u8]| {
        let Reading { on, dark } = read(tape).unwrap();
        let selected = read(&tape[window.clone()]).unwrap().on;
        let [local, root, term] = errors(&runs, tape);
        println!("{name}: {tape:?} on={on:?} dark={dark:?} {window:?}={selected:?}");
        println!("  A local={local}/4 root={root}/16 retune={term}/16");
    };
    Divider::new().fill(&runs, &mut tape);
    report("carry", &tape);
    restart(&runs, &mut tape);
    report("restart", &tape);
    flat(&runs, &mut tape);
    report("flat", &tape);
    Ok(())
}

#[cfg(test)]
#[path = "pulse_tests.rs"]
mod tests;

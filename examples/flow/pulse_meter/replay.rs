use super::*;
use std::{ffi::OsString, fs, io};

const SHOT: u64 = 5 * TICKS as u64;
const DECIDE: u64 = 4 * TICKS as u64;
const LIT_FEE: i64 = 2;
const DARK_FEE: i64 = 5;
const SWITCH_FEE: i64 = 3;
const MAX_SHOTS: usize = 24;
const USAGE: &str = "usage: flow --pulse-meter [SCENES]";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fault {
    Clear,
    Late,
    Clip,
}

#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub(super) plant: Plant,
    pub(super) quantum: i64,
    pub(super) noise: i64,
    pub(super) fault: Fault,
    pub(super) dark_right: bool,
}

impl Frame {
    pub(super) fn measure(self, shot: u64, end: u64, masks: &[u8], fault: Fault) -> Receipt {
        let noisy = self.plant.integrate(masks) + self.noise;
        let count = noisy.div_euclid(self.quantum) * self.quantum;
        let raw = if fault == Fault::Clip {
            count.min(31)
        } else {
            count
        };
        Receipt {
            shot,
            end,
            arrives: if fault == Fault::Late {
                shot * SHOT + DECIDE + 1
            } else {
                end
            },
            ticks: masks.len() as i64,
            on: achieved(masks),
            lower: raw - NOISE,
            upper: raw + self.quantum - 1 + NOISE,
            raw,
            clipped: fault == Fault::Clip,
        }
    }
}

pub(super) fn fixture() -> [Frame; 7] {
    let a = Frame {
        plant: Plant {
            ambient: 1,
            gains: [6, 2, 2],
        },
        quantum: 1,
        noise: 0,
        fault: Fault::Clear,
        dark_right: true,
    };
    let c = Frame {
        plant: Plant {
            gains: [2, 2, 6],
            ..a.plant
        },
        ..a
    };
    [
        a,
        a,
        c,
        Frame {
            fault: Fault::Late,
            dark_right: false,
            ..c
        },
        Frame {
            quantum: 32,
            noise: 1,
            fault: Fault::Clip,
            dark_right: false,
            ..c
        },
        c,
        a,
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Policy {
    Hold,
    Fixed,
    Causal,
    Dark,
}

#[derive(Debug, PartialEq, Eq)]
struct Probe {
    mask: Tape,
    report: Receipt,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Outcome {
    probes: Vec<Probe>,
    pub(super) verdict: Option<Verdict>,
    pub(super) duty: usize,
    pub(super) service: Tape,
    pub(super) reading: Receipt,
    pub(super) count: i64,
    pub(super) fees: i64,
    pub(super) changed: bool,
}

pub(super) fn play(frames: &[Frame], policy: Policy) -> Vec<Outcome> {
    let mut divider = Divider::new();
    let mut current = 0;
    let mut fixed = 0;
    let mut outcomes = Vec::with_capacity(frames.len());
    for (shot, &frame) in frames.iter().enumerate() {
        let shot = shot as u64;
        let deadline = shot * SHOT + DECIDE;
        let mut probes = Vec::new();
        let mut fees = 0;
        // Every policy has the same reserved acquisition slots and rights.
        // A declined probe neither emits pulses nor moves the service deadline.
        if shot == 0 || matches!(policy, Policy::Causal | Policy::Dark) {
            for duty in 0..MENU.len() {
                let mask = pulse(&mut divider, duty);
                let end = shot * SHOT + (duty as u64 + 1) * TICKS as u64;
                let fault = if duty + 1 == MENU.len() {
                    frame.fault
                } else {
                    Fault::Clear
                };
                probes.push(Probe {
                    report: frame.measure(shot, end, &mask, fault),
                    mask,
                });
                fees += LIT_FEE;
            }
        }
        if policy == Policy::Dark && frame.dark_right {
            let mask = [0; TICKS];
            probes.push(Probe {
                report: frame.measure(shot, deadline, &mask, Fault::Clear),
                mask,
            });
            fees += DARK_FEE;
        }
        let verdict = (!probes.is_empty()).then(|| {
            let delivered: Vec<_> = probes
                .iter()
                .map(|p| p.report)
                .filter(|r| r.admits(shot, deadline))
                .collect();
            solve(&delivered, forecast(&divider))
        });
        let choice = verdict.as_ref().and_then(|v| v.choice(current));
        let duty = match policy {
            Policy::Hold => 0,
            Policy::Fixed => {
                if shot == 0 {
                    fixed = choice.unwrap_or(current);
                }
                fixed
            }
            Policy::Causal | Policy::Dark => choice.unwrap_or(current),
        };
        let changed = current != duty;
        if changed {
            fees += SWITCH_FEE;
        }
        current = duty;
        let service = pulse(&mut divider, duty);
        let reading = frame.measure(shot, shot * SHOT + SHOT, &service, Fault::Clear);
        let count = reading.predict(frame.plant);
        debug_assert_eq!(count, frame.plant.integrate(&service));
        outcomes.push(Outcome {
            probes,
            verdict,
            duty,
            service,
            reading,
            count,
            fees,
            changed,
        });
    }
    outcomes
}

fn masks(tape: Tape) -> String {
    tape.map(|mask| match mask {
        1 => 'A',
        2 => 'B',
        4 => 'C',
        _ => '.',
    })
    .into_iter()
    .collect()
}

fn render(frames: &[Frame], policy: Policy) {
    let mut delivered = 0;
    let mut fees = 0;
    for (shot, outcome) in play(frames, policy).into_iter().enumerate() {
        let deadline = shot as u64 * SHOT + DECIDE;
        for probe in outcome.probes {
            let r = probe.report;
            let status = if r.clipped {
                "clipped"
            } else if r.admits(shot as u64, deadline) {
                "delivered"
            } else {
                "late"
            };
            println!(
                "{policy:?} shot={shot} probe mask={} on={:?} ending={} arrives={} adc={} {status}",
                masks(probe.mask),
                r.on,
                r.end,
                r.arrives,
                r.raw
            );
        }
        let instruction = match (&outcome.verdict, policy) {
            (_, Policy::Hold) => "held",
            (_, Policy::Fixed) if shot > 0 => "prefix-fixed",
            (Some(v), _) if v.best != 0 => "certified",
            _ => "unresolved, retained duty",
        };
        let r = outcome.reading;
        println!(
            "{policy:?} shot={shot} deadline={deadline} duty={} {instruction} support={:?} switch={} service mask={} on={:?} adc={} arrives={} fees={}",
            outcome.duty,
            outcome.verdict,
            outcome.changed,
            masks(outcome.service),
            r.on,
            r.raw,
            r.arrives,
            outcome.fees
        );
        delivered += outcome.count;
        fees += outcome.fees;
    }
    println!(
        "{policy:?}: scorer service={delivered} fees={fees} net={} count-equivalent units",
        delivered - fees
    );
}

pub(super) fn phase_starved() -> [Counts; 3] {
    let runs = std::array::from_fn::<_, 8, _>(|i| Run {
        ticks: 1,
        outer: 2,
        inner: if i % 2 == 0 { 0 } else { 4 },
    });
    let mut tape = [0; 8];
    Divider::new().fill(&runs, &mut tape);
    let pure = |outer, inner| {
        let mut masks = [0; 8];
        Divider::new().paint(
            Run {
                ticks: 8,
                outer,
                inner,
            },
            &mut masks,
        );
        achieved(&masks)
    };
    [achieved(&tape), pure(4, 0), pure(0, 0)]
}

fn diagnostics() {
    let full = forecast(&Divider::new());
    let repeated = [full[0], full[0], full[2]];
    let nominal = [[2, 2, 4], [0, 8, 0], [0, 0, 8]];
    let dark = phase_starved();
    println!(
        "design determinant achieved={} repeat={} phase-starved={} nominal-product={} starved row={:?}",
        determinant(full),
        determinant(repeated),
        determinant(dark),
        determinant(nominal),
        dark[0]
    );
    let frame = Frame {
        plant: Plant {
            ambient: 1,
            gains: [5, 2, 0],
        },
        ..fixture()[0]
    };
    let alternative = Frame {
        plant: Plant {
            ambient: 0,
            gains: frame.plant.gains.map(|g| g + 1),
        },
        ..frame
    };
    let mask = pulse(&mut Divider::new(), 0);
    println!(
        "confounded lit pair: {} = {}; authorized dark pair: {} != {}",
        frame.plant.integrate(&mask),
        alternative.plant.integrate(&mask),
        frame.plant.integrate(&[0; TICKS]),
        alternative.plant.integrate(&[0; TICKS])
    );
}

pub(super) fn parse(text: &str) -> io::Result<Vec<Frame>> {
    let invalid = |message| io::Error::new(io::ErrorKind::InvalidInput, message);
    let mut frames = Vec::new();
    for line in text.lines().filter(|s| !s.trim().is_empty()) {
        let mut fields = line.split_whitespace();
        let mut number = || {
            fields
                .next()
                .and_then(|f| f.parse::<i64>().ok())
                .ok_or_else(|| invalid("invalid numerical scene field"))
        };
        let ambient = number()?;
        let gains = [number()?, number()?, number()?];
        let quantum = number()?;
        let noise = number()?;
        let fault = match fields.next() {
            Some("ready") => Fault::Clear,
            Some("late") => Fault::Late,
            Some("clip") => Fault::Clip,
            _ => return Err(invalid("expected ready, late, or clip")),
        };
        let dark_right = match fields.next() {
            Some("dark") => true,
            Some("lit") => false,
            _ => return Err(invalid("expected dark or lit permission")),
        };
        if !(0..=AMBIENT_MAX).contains(&ambient)
            || gains.iter().any(|g| !(0..=GAIN_MAX).contains(g))
            || !(1..=32).contains(&quantum)
            || !(-NOISE..=NOISE).contains(&noise)
            || fields.next().is_some()
            || frames.len() == MAX_SHOTS
        {
            return Err(invalid("scene outside replay bounds"));
        }
        frames.push(Frame {
            plant: Plant { ambient, gains },
            quantum,
            noise,
            fault,
            dark_right,
        });
    }
    if frames.is_empty() {
        return Err(invalid("expected at least one scene"));
    }
    Ok(frames)
}

pub(crate) fn run(mut args: impl Iterator<Item = OsString>) -> io::Result<()> {
    let generated = fixture();
    let loaded;
    let frames = if let Some(path) = args.next() {
        if args.next().is_some() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, USAGE));
        }
        loaded = parse(&fs::read_to_string(path)?)?;
        loaded.as_slice()
    } else {
        &generated
    };
    diagnostics();
    for policy in [Policy::Hold, Policy::Fixed, Policy::Causal, Policy::Dark] {
        render(frames, policy);
    }
    Ok(())
}

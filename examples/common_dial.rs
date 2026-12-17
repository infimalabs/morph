//! One multiplicative control input, two positive quantities, and a delayed observation.
//! Run `cargo run --release --example common_dial -- 2` (delay in ticks, 0..=8).
use morph::{LogScale, split};
use std::f64::consts::PI;

const STEPS: usize = 80;
const WEIGHT: f64 = 0.25;
const TARGET: [f64; 2] = [64.0, 16.0];

enum Policy {
    Feedback(f64),
    Fixed(LogScale),
}

fn sense(errors: [LogScale; 2]) -> Option<LogScale> {
    errors[0]
        .fraction(WEIGHT)?
        .compose(errors[1].fraction(1.0 - WEIGHT)?)
}

fn feedback(observed: LogScale, gain: f64) -> Option<LogScale> {
    // fraction is a partial step, not arbitrary extrapolation.
    if gain <= 1.0 {
        observed.inverse().fraction(gain)
    } else {
        LogScale::from_ln(-gain * observed.ln())
    }
}

struct Trace {
    error: [f64; STEPS + 1],
    direct_difference: f64,
    clipped: usize,
    held: usize,
    final_errors: [LogScale; 2],
}

fn run(initial: [f64; 2], delay: usize, policy: Policy, guarded: bool) -> Option<Trace> {
    let mut errors = [
        split::from_weights(initial[0], TARGET[0])?,
        split::from_weights(initial[1], TARGET[1])?,
    ];
    let mut error = [0.0; STEPS + 1];
    error[0] = sense(errors)?.ln();
    // Independent scalar plant: no LogScale and no individual state updates.
    let mut direct = [0.0; STEPS + 1];
    direct[0] =
        WEIGHT * (initial[0] / TARGET[0]).ln() + (1.0 - WEIGHT) * (initial[1] / TARGET[1]).ln();
    let (mut clipped, mut held, mut direct_difference) = (0, 0, 0.0_f64);
    for t in 0..STEPS {
        let sampled = t.saturating_sub(delay); // fixed prehistory equals initial state
        let (mut command, mut reference) = match policy {
            Policy::Feedback(g) => (
                feedback(LogScale::from_ln(error[sampled])?, g)?,
                -g * direct[sampled],
            ),
            Policy::Fixed(rate) => (rate, rate.ln()),
        };
        if guarded {
            let cap = 1.2_f64.ln();
            // Frames timestamped 2..6 are absent. They arrive `delay` ticks later.
            if (2..=6).contains(&sampled) {
                command = LogScale::IDENTITY;
                reference = 0.0;
                held += 1;
            } else {
                clipped += usize::from(command.ln().abs() > cap);
                command = LogScale::from_ln(command.ln().clamp(-cap, cap))?;
                reference = reference.clamp(-cap, cap);
            }
        }
        errors = [errors[0].compose(command)?, errors[1].compose(command)?];
        direct[t + 1] = direct[t] + reference;
        let next = sense(errors)?.ln();
        error[t + 1] = next;
        direct_difference =
            direct_difference.max((next - direct[t + 1]).abs() / (1.0 + direct[t + 1].abs()));
    }
    Some(Trace {
        error,
        direct_difference,
        clipped,
        held,
        final_errors: errors,
    })
}

fn report(label: &str, t: &Trace) {
    let peak = |window: &[f64]| window.iter().map(|v| v.abs()).fold(0.0, f64::max);
    println!(
        "{label:<18} e[0,4,8,16,40,80]={:+.5?}  peak |e| first/last 16: {:.5}/{:.5}  oracle {:.2e}",
        [0, 4, 8, 16, 40, 80].map(|k| t.error[k]),
        peak(&t.error[..16]),
        peak(&t.error[65..]),
        t.direct_difference
    );
    assert!(
        t.direct_difference < 1e-10,
        "scalar and two-component models disagree"
    );
}

fn main() -> Result<(), &'static str> {
    let mut args = std::env::args().skip(1);
    let d: usize = args
        .next()
        .as_deref()
        .unwrap_or("2")
        .parse()
        .map_err(|_| "expected an integer delay")?;
    if d > 8 || args.next().is_some() {
        return Err("expected one delay from 0 to 8 ticks");
    }
    let critical = 2.0 * (PI / (4 * d + 2) as f64).sin();
    let (initial, gain) = ([16.0, 4.0], 0.5 * critical);
    println!(
        "same actuator, targets {TARGET:?}, initial {initial:?}, sensing weights [1/4,3/4], delay {d}, critical gain {critical:.8}"
    );
    for (label, g) in [
        ("stable", gain),
        ("marginal", critical),
        ("unstable", 1.25 * critical),
    ] {
        report(
            label,
            &run(initial, d, Policy::Feedback(g), false).ok_or("invalid scale")?,
        );
    }
    let first = feedback(
        split::from_weights(initial[0], TARGET[0]).ok_or("invalid initial ratio")?,
        gain,
    )
    .ok_or("invalid fixed command")?;
    report(
        "fixed first rate",
        &run(initial, d, Policy::Fixed(first), false).ok_or("invalid scale")?,
    );
    let guarded = run(initial, d, Policy::Feedback(gain), true).ok_or("invalid protected run")?;
    report("cap + missing", &guarded);
    println!(
        "limited to growth/shrinkage of 1.2x or its reciprocal: {} clipped commands; {} missing frames held at identity",
        guarded.clipped, guarded.held
    );
    let hidden = run([2.0, 8.0], d, Policy::Feedback(gain), false).ok_or("invalid hidden state")?;
    println!(
        "blind spot: initial [2,8] yields the same e0={:.4e}, targets {TARGET:?}, actual [{:.5},{:.5}] after {STEPS} ticks",
        hidden.error[0],
        hidden.final_errors[0]
            .apply(TARGET[0])
            .ok_or("unrepresentable")?,
        hidden.final_errors[1]
            .apply(TARGET[1])
            .ok_or("unrepresentable")?
    );
    let contrast = hidden.final_errors[0]
        .compose(hidden.final_errors[1].inverse())
        .ok_or("invalid contrast")?;
    println!(
        "second sensor: log contrast {:.6} (reachable case: 0); readout distinguishes the cases but adds no actuator",
        contrast.ln()
    );
    Ok(())
}

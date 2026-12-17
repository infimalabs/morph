//! Evidence for a claim, composed until it is sure enough to act on.
//! `cargo run --release --example evidence`
//!
//! A ratio read as odds: each result composes its likelihood ratio onto the
//! running odds, and the test stops at 99 to 1 either way. A result that
//! repeats an earlier one counts for a fraction of a step. Nothing is
//! sampled: every figure is a binary64 sum over the law of the results,
//! stopped once the undecided mass is below `NEGLIGIBLE`.

use morph::{LogScale, split};

/// Failure rate of an agent in good order, and the rate worth acting on.
const FINE: f64 = 0.10;
const BAD: f64 = 0.20;
/// Mass left undecided at which the exact sum stops.
const NEGLIGIBLE: f64 = 1e-13;

/// How far one failed or passed result moves the odds of `BAD` against `FINE`.
#[derive(Clone, Copy)]
struct Steps {
    fail: LogScale,
    pass: LogScale,
}

impl Steps {
    fn full() -> Option<Self> {
        Some(Self {
            fail: split::from_weights(BAD, FINE)?,
            pass: split::from_weights(1.0 - BAD, 1.0 - FINE)?,
        })
    }

    fn discounted(self, fraction: f64) -> Option<Self> {
        Some(Self {
            fail: self.fail.fraction(fraction)?,
            pass: self.pass.fraction(fraction)?,
        })
    }
}

/// How results arrive: the true failure rate, the chance that a result
/// merely repeats the one before it, and how many times each is reported.
#[derive(Clone, Copy)]
struct Stream {
    rate: f64,
    sticky: f64,
    reports: u32,
}

struct Verdict {
    /// Chance the test ends saying the agent needs attention.
    attention: f64,
    /// Mean number of results before it ends.
    mean: f64,
    /// Results within which it ends 999 times in 1,000.
    tail: u64,
}

fn repeated(mut odds: LogScale, step: LogScale, times: u32) -> Option<LogScale> {
    for _ in 0..times {
        odds = odds.compose(step)?;
    }
    Some(odds)
}

/// The sequential test's exact behaviour on a stream. State: failures so
/// far and whether the last result failed; the odds depend on the count alone.
fn sequential(stream: Stream, steps: Steps) -> Option<Verdict> {
    let sure = split::from_weights(99.0, 1.0)?;
    let (mut odds, mut mass) = (vec![LogScale::IDENTITY], vec![[1.0, 0.0]]);
    let mut verdict = Verdict {
        attention: 0.0,
        mean: 0.0,
        tail: 0,
    };
    let (mut ended, mut results) = (0.0, 0u64);
    while 1.0 - ended > NEGLIGIBLE {
        results += 1;
        let mut next_odds = vec![LogScale::IDENTITY; odds.len() + 1];
        let mut next_mass = vec![[0.0; 2]; mass.len() + 1];
        for failures in 0..odds.len() {
            next_odds[failures] = repeated(odds[failures], steps.pass, stream.reports)?;
            next_odds[failures + 1] = repeated(odds[failures], steps.fail, stream.reports)?;
            for (last, &weight) in mass[failures].iter().enumerate() {
                let fresh = if results == 1 {
                    1.0
                } else {
                    1.0 - stream.sticky
                };
                let fail = (1.0 - fresh) * last as f64 + fresh * stream.rate;
                next_mass[failures + 1][1] += weight * fail;
                next_mass[failures][0] += weight * (1.0 - fail);
            }
        }
        for (failures, state) in next_mass.iter_mut().enumerate() {
            let decided = next_odds[failures] >= sure || next_odds[failures] <= sure.inverse();
            if decided {
                let stopping = state[0] + state[1];
                if next_odds[failures] >= sure {
                    verdict.attention += stopping;
                }
                verdict.mean += stopping * results as f64;
                ended += stopping;
                *state = [0.0; 2];
            }
        }
        if verdict.tail == 0 && ended >= 0.999 {
            verdict.tail = results;
        }
        (odds, mass) = (next_odds, next_mass);
    }
    Some(verdict)
}

/// Smallest fixed number of independent results, with its failure cutoff,
/// whose two error chances are no worse than `false_alarm` and `missed`.
fn fixed(false_alarm: f64, missed: f64) -> (usize, usize, f64, f64) {
    let grow = |law: &mut Vec<f64>, rate: f64| {
        law.push(0.0);
        for failures in (1..law.len()).rev() {
            law[failures] = law[failures] * (1.0 - rate) + law[failures - 1] * rate;
        }
        law[0] *= 1.0 - rate;
    };
    let (mut fine, mut bad) = (vec![1.0], vec![1.0]);
    loop {
        grow(&mut fine, FINE);
        grow(&mut bad, BAD);
        // Raise the cutoff until a fine agent is rarely flagged, then ask
        // whether a bad one is still rarely missed.
        let (mut alarm, mut cutoff) = (1.0, 0);
        while alarm > false_alarm {
            alarm -= fine[cutoff];
            cutoff += 1;
        }
        let miss = bad[..cutoff].iter().sum::<f64>();
        if miss <= missed {
            return (fine.len() - 1, cutoff, alarm, miss);
        }
    }
}

fn row(label: &str, stream: Stream, steps: Steps) -> Verdict {
    let verdict = sequential(stream, steps).expect("finite odds");
    println!(
        "{label:<44} {:>9.4} {:>8.1} {:>8}",
        verdict.attention, verdict.mean, verdict.tail
    );
    verdict
}

fn main() {
    let steps = Steps::full().expect("positive rates");
    println!(
        "an agent fails {FINE} of its work when fine and {BAD} when it needs attention; act at 99 to 1"
    );
    let mut odds = LogScale::IDENTITY;
    print!("chance it needs attention after F P P F F P F F:");
    for failed in [true, false, false, true, true, false, true, true] {
        let step = if failed { steps.fail } else { steps.pass };
        odds = odds.compose(step).expect("finite odds");
        print!(" {:.3}", split::shares(odds)[0]);
    }
    println!();
    println!();
    println!(
        "{:<44} {:>9} {:>8} {:>8}",
        "", "attention", "mean", "999/1000"
    );

    let independent = |rate| Stream {
        rate,
        sticky: 0.0,
        reports: 1,
    };
    let fine = row(
        "independent results, true rate 0.10",
        independent(FINE),
        steps,
    );
    row(
        "independent results, true rate 0.15",
        independent(0.15),
        steps,
    );
    let bad = row(
        "independent results, true rate 0.20",
        independent(BAD),
        steps,
    );
    let (results, cutoff, alarm, miss) = fixed(fine.attention, 1.0 - bad.attention);
    println!(
        "fixed-size test: {results} results, attention at {cutoff} failures or more; false alarm {alarm:.4}, miss {miss:.4} (neither exceeds its sequential counterpart)"
    );

    println!();
    for (name, stream, fraction) in [
        (
            "each result reported twice",
            Stream {
                rate: FINE,
                sticky: 0.0,
                reports: 2,
            },
            0.5,
        ),
        (
            "half the results repeat the one before",
            Stream {
                rate: FINE,
                sticky: 0.5,
                reports: 1,
            },
            1.0 / 3.0,
        ),
        (
            "nine in ten repeat the one before",
            Stream {
                rate: FINE,
                sticky: 0.9,
                reports: 1,
            },
            1.0 / 19.0,
        ),
    ] {
        println!("{name}; the agent is fine");
        row("  counted in full", stream, steps);
        let label = format!("  each counted as {fraction:.4} of a step");
        row(
            &label,
            stream,
            steps.discounted(fraction).expect("a fraction of a step"),
        );
    }
}

#[test]
fn eight_paid_attempts_stop_at_one_failure_or_five_passes() {
    // Probabilities of failure, pass and timeout in units of 1/25.
    const MASS: [(u64, u64); 3] = [(2, 4), (18, 16), (5, 5)];
    const N: u32 = 8;

    // Backward induction. Include all unused suffixes in the price of stopping.
    fn optimum(fine: u64, bad: u64, left: u32) -> u64 {
        let scale = 25_u64.pow(left);
        let stop = 100 * fine.min(bad) * scale;
        if left == 0 {
            return stop;
        }
        let future: u64 = MASS
            .iter()
            .map(|(a, b)| optimum(fine * a, bad * b, left - 1))
            .sum();
        stop.min((fine + bad) * scale + future)
    }

    // Forward replay of the short rule, capped odds and every fixed deadline.
    // Score complete paths but never use the unseen suffix for a decision.
    let steps = Steps::full().unwrap();
    let sure = split::from_weights(99.0, 1.0).unwrap();
    let mut fixed = [0; N as usize + 1];
    let mut short = [0; 3];
    let mut capped = [0; 3];
    for mut path in 0..3_u32.pow(N) {
        let (mut fine, mut bad) = (1, 1);
        let mut odds = LogScale::IDENTITY;
        let mut passes = 0;
        let mut first = None;
        let mut boundary = None;
        for t in 1..=N {
            let event = (path % 3) as usize;
            path /= 3;
            fine *= MASS[event].0;
            bad *= MASS[event].1;
            passes += u32::from(event == 1);
            if event == 0 || passes == 5 || t == N {
                first.get_or_insert((t, event == 0));
            }
            let step = [steps.fail, steps.pass, LogScale::IDENTITY][event];
            odds = odds.compose(step).unwrap();
            if odds >= sure || odds <= sure.inverse() || t == N {
                boundary.get_or_insert((t, odds > LogScale::IDENTITY));
            }
            // Each prefix occurs once with an all-zero suffix.
            if path == 0 {
                let paid = u64::from(t) * (fine + bad);
                fixed[t as usize] += (100 * fine.min(bad) + paid) * 25_u64.pow(N - t);
            }
        }
        let decisions = [
            (&mut short, first.unwrap()),
            (&mut capped, boundary.unwrap()),
        ];
        for (bill, (t, flag)) in decisions {
            bill[0] += if flag { fine } else { 0 };
            bill[1] += if flag { 0 } else { bad };
            bill[2] += u64::from(t) * (fine + bad);
        }
    }
    fixed[0] = 100 * 25_u64.pow(N);
    let cost = |[alarm, miss, attempts]: [u64; 3]| 100 * (alarm + miss) + attempts;
    assert_eq!(cost(short), optimum(1, 1, N));
    assert!(cost(short) < fixed[5] && fixed[5] < cost(capped));
    assert_eq!(fixed.iter().min(), Some(&fixed[5]));
    assert!(short[0] > capped[0] && short[1] < capped[1]);
}

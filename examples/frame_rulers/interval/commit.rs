//! Commit four places to the next measured count, or fall back.
//!
//! One law, cadence, retained prefix and per-reading error are fixed. The
//! streaming reader's local residual screen forecasts from measured words; a
//! replay asks whether one integer history fits every retained reading and,
//! if the law continues, which next measurements it allows. Each decision is
//! made from the prefix alone, before its held-out count is revealed. The
//! scored cases are constructed decision opportunities, not workload
//! frequencies or real-world error rates.
use std::collections::BTreeSet;

use morph::experimental::rank::{AfterMiss, Reader, Verdict};

use super::{DRIFT, Law, visit};

/// Hard error per reading, in counts; the seed search admits zero or one.
const ERROR: i64 = 1;
/// A commitment of four places covers a next measured count of at most four.
const PLACES: i64 = 4;
/// Seeds of one cubic law within the error of three words.
const SEEDS: usize = 27;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Model {
    /// `x[t+1] = x[t]`: one latent level.
    Constant,
    /// `x[t+3] = x[t]`: the unity cubic, period three.
    Period,
}

impl Model {
    /// The screen's residual stencil, oldest word first.
    fn stencil(self) -> &'static [i64] {
        match self {
            Self::Constant => &[-1, 1],
            Self::Period => &[-1, 0, 0, 1],
        }
    }

    /// Readings before both the screen and the replay can answer.
    fn enough(self) -> usize {
        let replay = match self {
            Self::Constant => 1,
            Self::Period => 3,
        };
        self.stencil().len().max(replay)
    }
}

/// What a replay of the whole retained prefix found.
#[derive(Debug, PartialEq, Eq)]
enum Replay {
    /// The search finished. `latent` holds every next latent value of a
    /// fitting history; `measured` extends each by the error. Both hold only
    /// while the law and error bound continue.
    Next {
        latent: BTreeSet<i64>,
        measured: BTreeSet<i64>,
    },
    /// The search finished and no single history fits the prefix.
    Empty,
    /// The budget ran out before the search finished: no answer either way.
    Exhausted,
}

/// Replay `words` under `model` with at most `budget` seeds; also returns the
/// candidates examined (bands intersected for the constant, seeds tried for
/// the period-three law).
fn replay(model: Model, words: &[i16], budget: usize) -> (Replay, usize) {
    let fitted = |latent: BTreeSet<i64>| {
        let measured = latent.iter().flat_map(|&v| v - ERROR..=v + ERROR).collect();
        Replay::Next { latent, measured }
    };
    match model {
        Model::Constant => {
            let low = words.iter().map(|&w| i64::from(w)).max().unwrap() - ERROR;
            let high = words.iter().map(|&w| i64::from(w)).min().unwrap() + ERROR;
            let found = if low > high {
                Replay::Empty
            } else {
                fitted((low..=high).collect())
            };
            (found, words.len())
        }
        Model::Period => {
            let mut latent = BTreeSet::new();
            let (seed, tail) = words.split_first_chunk().unwrap();
            let visited = visit(
                &[Law::new(0, false)],
                seed,
                tail,
                ERROR == 1,
                budget,
                |_, _, next| {
                    latent.insert(next);
                },
            );
            match visited {
                None => (Replay::Exhausted, budget),
                Some(n) if latent.is_empty() => (Replay::Empty, n),
                Some(n) => (fitted(latent), n),
            }
        }
    }
}

fn describe(found: &Replay) -> String {
    match found {
        Replay::Next { latent, measured } => {
            format!("next latent {latent:?}, next measured {measured:?}")
        }
        Replay::Empty => "no history fits".into(),
        Replay::Exhausted => "budget exhausted before an answer".into(),
    }
}

/// Push `words` one at a time and print both answers on every retained window
/// long enough for both; returns the final screen verdict and replay.
fn walk(model: Model, words: &[i16]) -> (Verdict, Replay) {
    let stencil = model.stencil();
    let mut reader = Reader::new(
        vec![stencil.to_vec()],
        words.len(),
        ERROR.unsigned_abs(),
        AfterMiss::Slide,
    )
    .unwrap();
    let mut last = None;
    for (n, &word) in words.iter().enumerate() {
        let verdict = reader.push(word.into());
        let retained = &words[..=n];
        if retained.len() < model.enough() {
            continue;
        }
        let (found, examined) = replay(model, retained, SEEDS);
        let screen = match verdict {
            Verdict::Forecast { value, .. } => format!("passes, forecast {value}"),
            other => format!("fails ({other:?})"),
        };
        println!(
            "  {model:?} ±{ERROR} retained {retained:?} ({} readings): screen residuals {}, {screen}; replay candidates {examined}, {}",
            retained.len(),
            retained.len() + 1 - stencil.len(),
            describe(&found),
        );
        last = Some((verdict, found));
    }
    last.unwrap()
}

/// Commit only if the screen's point forecast fits in four places.
fn trusts(verdict: Verdict) -> bool {
    matches!(verdict, Verdict::Forecast { value, .. } if value <= PLACES)
}

/// Commit only if a completed replay allows next measurements and every one fits.
fn certifies(found: &Replay) -> bool {
    matches!(found, Replay::Next { measured, .. } if measured.iter().all(|&m| m <= PLACES))
}

/// False commitments and fallbacks; a correct commitment costs nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Loss {
    misses: u32,
    fallbacks: u32,
}

impl Loss {
    fn score(&mut self, commit: bool, revealed: i64) {
        if !commit {
            self.fallbacks += 1;
        } else if revealed > PLACES {
            self.misses += 1;
        }
    }
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn fraction(n: i64, d: i64) -> String {
    let g = gcd(n, d);
    if d / g == 1 {
        (n / g).to_string()
    } else {
        format!("{}/{}", n / g, d / g)
    }
}

/// An absolute per-decision price cannot be negative.
fn clause(subject: &str, cost: &str, n: i64, d: i64) -> String {
    if n <= 0 {
        format!("{subject} never")
    } else {
        format!("{subject} while {cost} < {}", fraction(n, d))
    }
}

fn fitted<const L: usize, const M: usize>(latent: [i64; L], measured: [i64; M]) -> Replay {
    Replay::Next {
        latent: latent.into(),
        measured: measured.into(),
    }
}

pub(crate) fn run() {
    println!("Controls: the screen and a whole-prefix replay on the same retained windows.");
    let (verdict, found) = walk(Model::Constant, &[0, 2, 4]);
    assert!(matches!(verdict, Verdict::Forecast { value: 4, .. }));
    assert_eq!(found, Replay::Empty);
    let (verdict, found) = walk(Model::Constant, &[0, 2, 1]);
    assert!(matches!(verdict, Verdict::Forecast { value: 1, .. }));
    assert_eq!(found, fitted([1], [0, 1, 2]));
    let (verdict, found) = walk(Model::Period, &DRIFT);
    assert!(matches!(verdict, Verdict::Forecast { value: 0, .. }));
    assert_eq!(found, Replay::Empty);
    let steady = [0, 0, 0, 2, 0, 0, 1];
    let (verdict, found) = walk(Model::Period, &steady);
    assert!(matches!(verdict, Verdict::Forecast { value: 0, .. }));
    assert_eq!(found, fitted([-1, 0, 1], [-2, -1, 0, 1, 2]));
    let (cut, examined) = replay(Model::Period, &steady, 9);
    assert_eq!((&cut, examined), (&Replay::Exhausted, 9));
    println!(
        "  Period ±{ERROR} {steady:?} with a budget of 9 of {SEEDS} seeds: {examined} examined, {}; it does not commit.",
        describe(&cut)
    );

    println!("Decisions: commit four places, decided before each held-out count is revealed.");
    // Prefix, its only latent level, and each held-out count revealed after deciding.
    let cases: [(&[i16], i64, &[i64]); 2] = [(&[0, 2, 1], 1, &[2]), (&[3, 5, 4], 4, &[3, 5])];
    let (mut screen, mut checked, mut fallback) =
        (Loss::default(), Loss::default(), Loss::default());
    for (prefix, level, revealed) in cases {
        let (verdict, found) = walk(Model::Constant, prefix);
        assert_eq!(found, fitted([level], [level - 1, level, level + 1]));
        let (by_screen, by_replay) = (trusts(verdict), certifies(&found));
        let act = |commit| if commit { "commit" } else { "fall back" };
        println!(
            "  prefix {prefix:?}: screen {}, replay {}, fallback falls back",
            act(by_screen),
            act(by_replay)
        );
        for &count in revealed {
            screen.score(by_screen, count);
            checked.score(by_replay, count);
            fallback.score(false, count);
            println!("    revealed {count}: needs {count} places");
        }
    }
    assert_eq!(
        [screen, checked, fallback].map(|l| (l.misses, l.fallbacks)),
        [(1, 0), (0, 2), (0, 3)]
    );
    for (rule, loss) in [
        ("screen", screen),
        ("replay", checked),
        ("fallback", fallback),
    ] {
        let Loss { misses, fallbacks } = loss;
        println!(
            "  {rule}: {misses} false commitments, {fallbacks} fallbacks; loss {misses} + {fallbacks}c before work"
        );
    }

    println!(
        "Work per decision: screen and replay each retain 3 readings; the screen tests 2 residual windows, the replay intersects 3 bands; fallback retains and tests nothing."
    );
    println!(
        "Charge the screen s and the replay r per decision, in units of one false commitment: losses 1 + 3s, 2c + 3r and 3c."
    );
    for (n, d) in [(0, 1), (1, 10), (1, 3), (1, 2), (1, 1)] {
        println!(
            "  c = {}: replay beats screen while r - s < {}; {}; {}",
            fraction(n, d),
            fraction(d - 2 * n, 3 * d),
            clause("replay beats fallback", "r", n, 3 * d),
            clause("screen beats fallback", "s", 3 * n - d, 3 * d),
        );
    }
    // In tenths of a false commitment: c=1/2, s=1/10 and r=0.
    let work = [1, 0, 0];
    let totals = [screen, checked, fallback].map(|l| 10 * l.misses + 5 * l.fallbacks);
    let totals: [_; 3] = std::array::from_fn(|i| totals[i] + 3 * work[i]);
    assert_eq!(totals, [13, 10, 15]);
    println!(
        "  c=1/2, s=1/10, r=0: screen, replay and fallback cost {totals:?} tenths; replay wins."
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intersection() {
        for code in 0..6_usize.pow(3) {
            for len in 1..=3 {
                let words: Vec<i16> = (0..len)
                    .map(|i| (code / 6_usize.pow(i as u32) % 6) as i16)
                    .collect();
                let latent: BTreeSet<i64> = (-2..=8)
                    .filter(|&level: &i64| {
                        words.iter().all(|&w| (i64::from(w) - level).abs() <= ERROR)
                    })
                    .collect();
                let expected = if latent.is_empty() {
                    Replay::Empty
                } else {
                    Replay::Next {
                        measured: latent.iter().flat_map(|&l| l - ERROR..=l + ERROR).collect(),
                        latent,
                    }
                };
                assert_eq!(replay(Model::Constant, &words, SEEDS).0, expected);
            }
        }
    }

    #[test]
    fn cut() {
        assert_eq!(replay(Model::Period, &DRIFT, SEEDS), (Replay::Empty, SEEDS));
        for budget in 0..SEEDS {
            let (found, examined) = replay(Model::Period, &DRIFT, budget);
            assert_eq!((found, examined), (Replay::Exhausted, budget));
            assert!(!certifies(&Replay::Exhausted));
        }
    }
}

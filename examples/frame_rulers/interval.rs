//! Read an interval as one noisy integer history, not as independent stencil hits.
#[path = "interval/recorded.rs"]
pub(crate) mod recorded;
use morph::{cubic::Orientation, experimental::rank::Clock};
use std::collections::BTreeSet;

#[path = "interval/commit.rs"]
mod commit;
#[path = "interval/direction.rs"]
mod direction;
#[path = "interval/energy.rs"]
mod energy;
#[path = "interval/gain.rs"]
mod gain;
#[path = "interval/level.rs"]
mod level;
#[path = "interval/outside.rs"]
mod outside;
#[path = "interval/probe.rs"]
mod probe;
#[path = "interval/stride.rs"]
mod stride;
#[path = "interval/sums.rs"]
mod sums;
#[path = "interval/switch.rs"]
mod switch;
#[path = "interval/threshold.rs"]
pub(crate) mod threshold;
#[path = "interval/timing.rs"]
mod timing;
#[path = "interval/trace.rs"]
pub(crate) mod trace;
#[path = "interval/whiten.rs"]
pub(crate) mod whiten;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Law {
    q: i64,
    reciprocal: bool,
}

impl Law {
    const fn new(q: i64, reciprocal: bool) -> Self {
        Self { q, reciprocal }
    }

    fn label(self) -> (i64, &'static str) {
        (self.q, if self.reciprocal { "R" } else { "F" })
    }

    fn clock(self) -> Clock {
        let orientation = if self.reciprocal {
            Orientation::Reciprocal
        } else {
            Orientation::Forward
        };
        Clock::station(self.q, orientation).expect("declared dial station")
    }

    fn next(self, state: [i64; 3]) -> i64 {
        self.clock().step(state).expect("bounded interval words")[2]
    }
}

const LAWS: [Law; 9] = [
    Law::new(-2, false),
    Law::new(-1, false),
    Law::new(0, false),
    Law::new(1, false),
    Law::new(2, false),
    Law::new(-2, true),
    Law::new(-1, true),
    Law::new(1, true),
    Law::new(2, true),
];

#[derive(Default, Debug, PartialEq, Eq)]
struct Reading {
    laws: u16,
    next: BTreeSet<i64>,
    changes: BTreeSet<i64>,
}

impl Reading {
    fn record(&mut self, id: usize, last: i64, next: i64) {
        self.laws |= 1 << id;
        self.next.insert(next);
        self.changes.insert((next - last).signum());
    }
}

// `None`: fewer than three seed words. Empty Reading: no compatible law.
// Input tolerance is either zero or one ADC count. Each accepted latent word
// is within one of an i16, so even the first rejected prediction fits i64.
fn read(words: &[i16], one_count: bool) -> Option<Reading> {
    let (seed, tail) = words.split_first_chunk::<3>()?;
    let mut result = Reading::default();
    visit(
        &LAWS,
        seed,
        tail,
        one_count,
        usize::MAX,
        |id, last, next| {
            result.record(id, last, next);
        },
    )?;
    Some(result)
}

// Return the number of law/seed pairs inspected; `accept` receives the law's
// index in `laws`. On exhaustion the caller must discard partial evidence,
// even if every survivor so far agrees.
fn visit(
    laws: &[Law],
    &[a, b, c]: &[i16; 3],
    tail: &[i16],
    one_count: bool,
    budget: usize,
    mut accept: impl FnMut(usize, i64, i64),
) -> Option<usize> {
    let e = i64::from(one_count);
    let around = |word: i16| i64::from(word) - e..=i64::from(word) + e;
    let mut visited = 0;
    for (id, &law) in laws.iter().enumerate() {
        for x in around(a) {
            for y in around(b) {
                'seed: for z in around(c) {
                    if visited == budget {
                        return None;
                    }
                    visited += 1;
                    let mut state = [x, y, z];
                    for &observed in tail {
                        let n = law.next(state);
                        if !around(observed).contains(&n) {
                            continue 'seed;
                        }
                        state = [state[1], state[2], n];
                    }
                    accept(id, state[2], law.next(state));
                }
            }
        }
    }
    Some(visited)
}

fn show_reading(words: &[i16], one_count: bool, r: &Reading) {
    let labels: Vec<_> = LAWS
        .iter()
        .enumerate()
        .filter(|(i, _)| r.laws & (1 << i) != 0)
        .map(|(_, law)| law.label())
        .collect();
    println!(
        "history {words:?} ±{} count: laws {labels:?}, next {:?}, change signs {:?}",
        u8::from(one_count),
        r.next,
        r.changes
    );
}

pub(super) fn input(mut args: impl Iterator<Item = String>) -> Result<(), &'static str> {
    let Some(error) = args.next() else {
        run();
        return Ok(());
    };
    let one_count = match error.as_str() {
        "commit" if args.next().is_none() => {
            commit::run();
            return Ok(());
        }
        "direction" if args.next().is_none() => {
            direction::run();
            return Ok(());
        }
        "0" => false,
        "1" => true,
        _ => {
            return Err(
                "expected commit, direction, or hard error 0 or 1 followed by at least two signed 16-bit counts",
            );
        }
    };
    let words: Vec<i16> = args
        .map(|s| s.parse::<i16>())
        .collect::<Result<_, _>>()
        .map_err(|_| "invalid count: expected a signed 16-bit integer")?;
    if words.len() < 2 {
        return Err("at least two counts are required");
    }
    let change = i64::from(words[words.len() - 1]) - i64::from(words[0]);
    let slack = 2 * i64::from(one_count);
    println!(
        "{} ticks at caller-supplied uniform cadence and zero reference: endpoint change {change} counts, allowed {}..={}",
        words.len() - 1,
        change - slack,
        change + slack
    );
    gain::show(&words, one_count);
    if let Some(r) = read(&words, one_count) {
        show_reading(&words, one_count, &r);
    } else {
        println!("history: needs three seed counts; the fourth count first tests a law");
    }
    if let Ok(six) = words.as_slice().try_into() {
        let peak = level::plastic_peak_twelfths(six);
        let budget = i32::from(one_count);
        let fit = if peak <= 12 * budget {
            "compatible"
        } else {
            "incompatible"
        };
        println!(
            "forward plastic with one unknown offset (real history): {fit} at ±{budget} count; minimum peak correction {peak}/12 count"
        );
    }
    Ok(())
}

// Every stencil passes at ±1, but ticks 0, 3, and 6 cannot share a latent value.
const DRIFT: [i16; 7] = [0, 0, 0, 2, 0, 0, 4];

pub(super) fn run() {
    gain::run();
    energy::run();
    level::run();
    probe::run();
    threshold::run();
    let words = [10, 1, 1, 9];
    for one_count in [false, true] {
        let r = read(&words, one_count).unwrap();
        show_reading(&words, one_count, &r);
        if !one_count {
            assert_eq!(r.next, BTreeSet::from([-8, 0]));
            assert_eq!(r.changes, BTreeSet::from([-1]));
        } else {
            assert!(r.next.contains(&0) && r.next.contains(&-8));
        }
    }
    println!("Withheld next counts 0 and -8 both fall; repeat-last predicts 9, continue-slope 17.");
    assert!(DRIFT.windows(4).all(|w| (w[3] - w[0]).abs() <= 2));
    assert_eq!(read(&DRIFT, true).unwrap().laws & (1 << 2), 0);
    println!(
        "Unity cubic: every four-word stencil in {DRIFT:?} passes at ±1, but no single period-three history fits the whole interval."
    );
    stride::run();
    outside::run();
    sums::run();
    switch::run();
    timing::run();
    trace::run();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_short_empty_unique_and_shared_modes_separately() {
        assert_eq!(read(&[10, 11], false), None);
        assert_eq!(read(&[0, 0, 0], false).unwrap().laws.count_ones(), 9);
        assert_eq!(read(&[0, 0, 0, 1], false), Some(Reading::default()));
        assert_eq!(
            read(&[1, 2, 3, 3], false).unwrap().next,
            BTreeSet::from([5])
        );
        let alternate = read(&[1, -1, 1, -1, 1], false).unwrap();
        assert_eq!(alternate.laws, (1 << 4) | (1 << 8));
        assert_eq!(alternate.next, BTreeSet::from([-1]));
    }

    #[test]
    fn matches_complete_assignments_not_just_local_residuals() {
        for mut code in 0..3usize.pow(5) {
            let obs: [i16; 5] = std::array::from_fn(|_| {
                let x = (code % 3) as i16 - 1;
                code /= 3;
                x
            });
            for e in [0_i64, 1] {
                let mut oracle = Reading::default();
                let base = 2 * e + 1;
                for mut k in 0..base.pow(5) {
                    let x = obs.map(|v| {
                        let n = i64::from(v) + k % base - e;
                        k /= base;
                        n
                    });
                    for (i, l) in LAWS.iter().enumerate() {
                        let (a, b) = if l.reciprocal { (l.q, 0) } else { (0, -l.q) };
                        if x.windows(4).all(|s| s[3] - s[0] == -a * s[2] - b * s[1]) {
                            oracle.record(i, x[4], x[2] - a * x[4] - b * x[3]);
                        }
                    }
                }
                assert_eq!(read(&obs, e == 1).unwrap(), oracle);
            }
        }
    }
}

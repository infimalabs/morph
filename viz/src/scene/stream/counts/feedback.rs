//! One reader on the words, another on its signed misses. The hindsight
//! accounts see only settled offers, not a chance to refit the past.
use super::{Adaptive, DELAYS, HORIZON, Method, golden};
use morph::experimental::stream::{Decision, Forecast};

const METHODS: usize = 2 * DELAYS + 1;

#[derive(Default)]
struct Scores {
    fixed: [u128; METHODS],
    once: [u128; METHODS],
    silent: usize,
    fallback: u128,
    error: [u128; 2],
    switches: [usize; 2],
    previous: [Option<Method>; 2],
    scored: usize,
}

impl Scores {
    fn settle(&mut self, reader: &Adaptive, issues: [Option<Forecast>; 2], word: i64) -> i64 {
        self.scored += 1;
        let prefix = *self.fixed.iter().min().unwrap();
        for (i, offer) in reader.offers().iter().enumerate() {
            // A silent method already offers persistence. The oracle may
            // stay or pay one count to leave the best fixed prefix once.
            let cost = u128::from(word.abs_diff(offer.value));
            self.once[i] = self.once[i].min(prefix + 1) + cost;
            self.fixed[i] += cost;
            if offer.method == Method::Recurrence && offer.fallback {
                self.silent += 1;
                self.fallback += cost;
            }
        }
        for (i, issue) in issues.into_iter().enumerate() {
            if let Some(f) = issue {
                self.switches[i] += usize::from(
                    self.previous[i]
                        .replace(f.method)
                        .is_some_and(|m| m != f.method),
                );
            }
        }
        let miss = word
            .checked_sub(issues[0].unwrap().value)
            .expect("signed miss fits the replay word");
        self.error[0] += u128::from(miss.unsigned_abs());
        // No signed miss exists before the first forecast settles.
        self.error[1] += u128::from(miss.abs_diff(issues[1].map_or(0, |f| f.value)));
        miss
    }

    fn report(&self, name: &str, reader: &Adaptive) {
        let best = (0..METHODS).min_by_key(|&i| self.fixed[i]).unwrap();
        let line = self.fixed[DELAYS..2 * DELAYS].iter().min().unwrap();
        let once = self.once.iter().min().unwrap();
        let raw = self.error[0] + self.switches[0] as u128;
        let corrected = self.error[1] + self.switches.iter().sum::<usize>() as u128;
        println!(
            "{name}: {} scored; errors {:?}, changes by layer {:?}, priced {raw}/{corrected}; persistence {}, best line {line}, fixed {:?} {}, one switch {once}; exact silent {} costing {} of {}",
            self.scored,
            self.error,
            self.switches,
            self.fixed[0],
            reader.offers()[best].method,
            self.fixed[best],
            self.silent,
            self.fallback,
            self.fixed[METHODS - 1]
        );
    }
}

fn replay(
    name: &str,
    words: impl IntoIterator<Item = i64>,
    mut record: impl FnMut([Option<Forecast>; 2], Decision),
) -> Scores {
    let new = || Adaptive::new(DELAYS, 0, DELAYS, HORIZON).unwrap();
    let (mut raw, mut errors) = (new(), new());
    let mut scores = Scores::default();
    for (tick, word) in words.into_iter().enumerate() {
        let issues = [raw.forecast(), errors.forecast()];
        assert_eq!(issues.map(|f| f.is_some()), [tick > 0, tick > 1]);
        if tick > 0 {
            errors.push(scores.settle(&raw, issues, word));
        }
        let (decision, _) = raw.push(word);
        record(issues, decision);
    }
    scores.report(name, &raw);
    scores
}

fn changing(i: usize) -> i64 {
    if (180..360).contains(&i) {
        i as i64 - 270 + (golden((i * i) as u64) >> 59) as i64 - 16
    } else {
        [17, -4, -13, 9, -9][i % 5] + [5, 11, 7, 3, -5, -11, -7, -3][i % 8]
    }
}

#[test]
fn feedback_leaves_and_readmits_the_split_without_a_marker() {
    let mut trace = Vec::new();
    let score = replay("changing", (0..540).map(changing), |f, d| {
        trace.push((f, d))
    });
    assert_eq!(score.scored, 539);
    assert_eq!(trace[16].1, Decision::Admitted);
    assert!(matches!(
        trace[184].1,
        Decision::Rejoined { since: 180, .. }
    ));
    assert_eq!(trace[376].1, Decision::Admitted);
    for (i, (issues, _)) in trace.iter().enumerate().skip(23) {
        let f = issues[0].unwrap();
        if !(181..378).contains(&i) {
            assert_eq!(f.method, Method::Recurrence);
            assert_eq!(f.value == changing(i), i != 180);
        } else {
            assert_ne!(f.method, Method::Recurrence);
        }
    }
    // Change only the surprise, not the earlier receipts or the next ones.
    let mut altered = Vec::new();
    replay(
        "altered",
        (0..540).map(|i| changing(i) + i64::from(i == 180)),
        |f, _| altered.push(f),
    );
    assert_eq!(altered[180], trace[180].0);
    assert_ne!(altered[181], trace[181].0);

    // Spare order can absorb trailing damage: an exact forecast need not
    // mean that a split, rather than a joint law, came back.
    let mut last = None;
    replay(
        "shorter law",
        (0..540).map(|i| {
            if (180..360).contains(&i) {
                changing(i)
            } else {
                [17, -4, -13][i % 3] + [5, 11, -5, -11][i % 4]
            }
        }),
        |f, d| last = Some((f[0], d)),
    );
    let (f, d) = last.unwrap();
    assert_eq!(f.unwrap().method, Method::Recurrence);
    assert_eq!(d, Decision::Joint);
}

#[test]
fn feedback_at_the_same_delay_is_the_offered_line() {
    let mut reader = Adaptive::new(DELAYS, 0, DELAYS, HORIZON).unwrap();
    let mut misses = [[0; DELAYS]; DELAYS];
    for t in 0..540 {
        for k in 1..=DELAYS.min(t) {
            let copy = reader.offers()[k - 1].value;
            let old = &mut misses[k - 1][t % k];
            if t >= 2 * k {
                assert_eq!(copy + *old, reader.offers()[DELAYS + k - 1].value);
            }
            *old = changing(t) - copy;
        }
        reader.push(changing(t));
    }

    // Same last reading: moving the older one down a single count
    // turns a representable correction into a charged silence.
    let last = i64::MAX / 2 + 1;
    for (older, expected) in [(1, (i64::MAX, false)), (0, (last, true))] {
        let mut reader = Adaptive::new(DELAYS, 0, DELAYS, HORIZON).unwrap();
        reader.push(older);
        reader.push(last);
        let line = reader.offers()[DELAYS];
        assert_eq!((line.value, line.fallback), expected);
        reader.push(0);
        let warmup = u128::from(last.abs_diff(older));
        assert_eq!(
            reader.offers()[DELAYS].loss,
            warmup + u128::from(expected.0.unsigned_abs())
        );
    }
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn feedback_rennes() {
    let rows = super::super::rennes::recording();
    for (i, name) in ["V1", "V2", "V3"].into_iter().enumerate() {
        let s = replay(name, rows.iter().map(|row| row[i]), |_, _| {});
        assert_eq!(s.scored, rows.len() - 1);
        assert!(s.error[0] + (s.switches[0] as u128) < *s.once.iter().min().unwrap());
        assert!(s.error[1] > s.fixed[DELAYS]);
    }
}

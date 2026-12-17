//! A measured control for the Stream view. The reader sees only scalar words.
use super::*;
use std::f64::consts::TAU;

mod frames;

// For a periodic integer tape, a present frequency of order d brings all
// primitive d-th roots with it. Parseval on the d residue sums gives the
// energy at orders dividing d. Subtract the smaller orders to isolate d.
fn bands(period: &[i64]) -> Vec<(usize, i64, usize)> {
    let mut bands = Vec::new();
    for d in (1..=period.len()).filter(|d| period.len().is_multiple_of(*d)) {
        let mut energy = 0;
        for i in 0..d {
            energy += period[i..].iter().step_by(d).sum::<i64>().pow(2) * d as i64;
        }
        let mut degree = d;
        for &(k, power, size) in &bands {
            if d.is_multiple_of(k) {
                energy -= power;
                degree -= size;
            }
        }
        assert!(energy >= 0);
        bands.push((d, energy, degree));
    }
    bands
}

fn order(period: &[i64]) -> usize {
    degree(&bands(period))
}

fn degree(spectrum: &[(usize, i64, usize)]) -> usize {
    spectrum
        .iter()
        .copied()
        .filter_map(|(_, energy, degree)| (energy > 0).then_some(degree))
        .sum()
}

#[derive(Clone, Copy, Debug)]
enum Feed {
    A,
    Abc,
    Sum,
    Half,
}

impl Feed {
    fn append(self, [a, b, c]: [f64; 3], out: &mut Vec<i64>) {
        let sample = |v: f64| v.round() as i64;
        match self {
            Self::A => out.push(sample(a)),
            Self::Abc => out.extend([a, b, c].map(sample)),
            Self::Sum => out.push(sample(a + b + c)),
            Self::Half => out.push(sample(a / 2.0 + b + c)),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Change {
    Clean,
    Noise(i64),
    Drop,
    Zero,
}

fn wave(frames: usize, cycles: usize, amplitude: i64) -> Vec<[f64; 3]> {
    (0..frames)
        .map(|i| {
            [0, 1, 2].map(|p| {
                let angle = (3 * i * cycles + p * frames) % (3 * frames);
                // Keep the half-amplitude sum away from half-count ties.
                let phase = angle as f64 / (3 * frames) as f64 + 1.0 / 37.0;
                amplitude as f64 * (TAU * phase).sin()
            })
        })
        .collect()
}

fn segment(feed: Feed, rows: &[[f64; 3]], change: Change) -> Vec<i64> {
    let mut middle = Vec::new();
    for mut row in rows.iter().copied() {
        if matches!(change, Change::Zero) {
            row[0] = 0.0;
        }
        feed.append(row, &mut middle);
    }
    if let Change::Noise(scale) = change {
        for (i, word) in middle.iter_mut().enumerate() {
            let noise = (turn::golden(i as u64) >> 60) as i64 - 8;
            *word += (noise as f64 * scale as f64 / 8.0).round() as i64;
        }
    }
    if matches!(change, Change::Drop) {
        middle.pop();
    }
    middle
}

pub(super) fn rounded_turn() -> Vec<i64> {
    segment(Feed::A, &wave(6, 1, 100), Change::Clean)
}

// Hold the last hundred periods identical. Compare the decision recorded
// before learning with the prediction left standing after the same push.
#[test]
fn sampled_recovery() {
    let rows = wave(12, 1, 10);
    for (feed, allowance, law, clean_hits) in [
        (Feed::A, 2, &[1, 0, 0, 0, 0, 0, 1][..], 0),
        (Feed::Half, 1, &[1, 0, -1, 0, 1][..], 100),
    ] {
        let period = segment(feed, &rows, Change::Clean);
        let warm = (2 * LEARN).next_multiple_of(period.len());
        let start = warm + period.len();
        let tail = 100 * period.len();
        for (change, error) in [
            (Change::Clean, allowance),
            (Change::Noise(10), allowance),
            (Change::Zero, allowance),
            (Change::Clean, 0),
        ] {
            let middle = segment(feed, &rows, change);
            let settings = Settings {
                error,
                ..Settings::default()
            };
            let mut s = Stream::new(&settings, &[1.0], 1).unwrap();
            let clean = period.iter().copied().cycle();
            let mut hits = 0;
            let mut learned = None;
            let mut uninterrupted = 0;
            let words = clean
                .clone()
                .take(warm)
                .chain(middle)
                .chain(clean.take(tail));
            println!("{feed:?} {change:?} allowance {error}");
            for (i, word) in words.enumerate() {
                if i >= start {
                    let hit = s.pending.filter(|&(_, v)| v == word);
                    hits += usize::from(hit.is_some());
                    if hit.is_some_and(|(j, _)| j == s.given) {
                        uninterrupted += 1;
                    } else {
                        uninterrupted = 0;
                    }
                }
                let before = s.laws.len();
                s.push(word);
                let verdict = s.marks[i].verdict;
                if matches!(i, 48..=51 | 60 | 75 | 77) || s.laws.len() != before {
                    println!(
                        "{i}: {word}, {verdict:?}, next {:?}, added {:?}",
                        s.pending,
                        &s.laws[before..]
                    );
                }
                if before != s.laws.len() {
                    assert_eq!(learned.replace(i), None);
                    assert_eq!(s.laws[before], law);
                    assert_eq!(s.pending.unwrap().0, before);
                    if error == 0 {
                        assert!(matches!(verdict, Verdict::StepUp { .. }));
                    } else {
                        assert_eq!(verdict, Verdict::Abstain(Abstain::Neither));
                        let found = rank::infer(&s.words[i + 1 - LEARN..], ORDER).unwrap();
                        assert_eq!(found.law.len(), ORDER + 1);
                        assert!(found.law[..start + LEARN - i - 1].iter().all(|&x| x == 0));
                    }
                }
            }
            println!("learned {learned:?}, tail hits {hits}, final run {uninterrupted}");
            match (error, change, feed) {
                (0, _, _) => assert_eq!((learned, hits, uninterrupted), (Some(19), tail, tail)),
                (_, Change::Clean, _) | (_, Change::Zero, Feed::A) => {
                    assert_eq!((learned, hits, uninterrupted), (None, clean_hits, 0));
                }
                _ => {
                    let wait = LEARN - (ORDER + 1 - law.len());
                    assert_eq!(learned, Some(start + wait - 1));
                    assert_eq!((hits, uninterrupted), (tail - wait, tail - wait));
                }
            }
        }
    }
}

// The first word a reader misses after one law has held a full period:
// an alarm needs a law to break.
fn departure<'a>(words: impl Iterator<Item = &'a i64>, period: usize) -> Option<usize> {
    let mut stream = Stream::new(&Settings::default(), &[1.0], 1).unwrap();
    let (mut run, mut last) = (0, None);
    for (i, &word) in words.enumerate() {
        match stream.pending {
            Some((law, v)) if v == word => {
                run = if last == Some(law) { run + 1 } else { 1 };
                last = Some(law);
            }
            Some(_) if run >= period => return Some(i),
            _ => (run, last) = (0, None),
        }
        stream.push(word);
    }
    None
}

// Read the same completed tape forwards and, from its far end, backwards.
// Both readers only score words they have not yet pushed.
#[test]
fn a_backward_reading_bounds_what_a_forward_alarm_left_open() {
    let rows = wave(12, 1, 10);
    // Silence holds no law, so the balanced sum raises no alarm either way.
    for (feed, twin, reads) in [
        (Feed::A, None, true),
        (Feed::Half, Some(2), true),
        (Feed::Sum, Some(0), false),
    ] {
        let period = segment(feed, &rows, Change::Clean);
        let n = period.len();
        let warm = (2 * LEARN).next_multiple_of(n);
        assert_eq!((0..n - 1).find(|&j| period[j] == period[j + 1]), twin);
        let mut changed = period.clone();
        changed[n / 2] += 1;
        // The damaged words, or for a drop each word that could follow the
        // gap; then the later receipts the backward boundary needs, and
        // whether it starts before the forward alarm.
        let mut cases = vec![
            ("clean", period.clone(), warm..warm, None),
            (
                "one word +1",
                changed,
                warm + n / 2..warm + n / 2 + 1,
                Some((32, false)),
            ),
            (
                "missing leg",
                segment(feed, &rows, Change::Zero),
                warm..warm + n,
                Some((43, false)),
            ),
            (
                "last word dropped",
                segment(feed, &rows, Change::Drop),
                warm + n - 1..warm + n,
                Some((31, false)),
            ),
        ];
        // Dropping either of two equal words leaves the same tape.
        if let Some(j) = twin {
            let mut dropped = period.clone();
            dropped.remove(j);
            cases.push((
                "one of two equal words dropped",
                dropped,
                warm + j..warm + j + 2,
                Some((30, true)),
            ));
        }
        for (name, middle, damage, expected) in cases {
            let clean = period.iter().copied().cycle();
            let tape: Vec<i64> = clean
                .clone()
                .take(warm)
                .chain(middle)
                .chain(clean.skip(n).take(warm + n))
                .collect();
            let forward = departure(tape.iter(), n);
            let backward = departure(tape.iter().rev(), n).map(|i| tape.len() - 1 - i);
            println!(
                "{feed:?}, {name}: damage {damage:?}, alarms {forward:?} forwards, {backward:?} backwards"
            );
            let (Some(f), Some(b), true) = (forward, backward, reads) else {
                assert_eq!(
                    (forward, backward, reads && !damage.is_empty()),
                    (None, None, false)
                );
                continue;
            };
            // Receipts after the forward alarm until every longer tape read
            // backwards draws the same boundary.
            let later = (f + 1..=tape.len())
                .rev()
                .take_while(|&end| departure(tape[..end].iter().rev(), n) == Some(end - 1 - b))
                .last()
                .unwrap()
                - f
                - 1;
            // Words neither reader explains, or the seam between two lawful runs.
            assert_eq!(f.min(b + 1)..f.max(b) + 1, damage, "{feed:?}, {name}");
            assert_eq!(Some((later, b < f - 1)), expected, "{feed:?}, {name}");
        }
    }
}

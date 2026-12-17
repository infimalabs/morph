//! Replay the answers, not the words, through a second blind Stream.
use super::super::{ordered, rennes};
use super::{Score, score, shuffle};

mod warnings;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Receipt {
    // A law index is local to the uninterrupted run. Only the scorer sees it.
    law: Option<usize>,
    outcome: i64,
}

fn receipts(words: impl Iterator<Item = Option<i64>>) -> Vec<Option<Receipt>> {
    let mut lower = ordered::fresh();
    words
        .map(|word| {
            let Some(word) = word else {
                lower = ordered::fresh();
                return None;
            };
            let issue = lower.pending;
            let outcome = match issue {
                None => 0,
                Some((_, value)) => 1 + i64::from(word == value),
            };
            lower.push(word);
            Some(Receipt {
                law: issue.map(|(law, _)| law),
                outcome,
            })
        })
        .collect()
}

// Decisions for the present tick from earlier outcomes only: Stream,
// persistence and the most frequent receipt (lower code wins a tie).
fn predictions(events: &[Option<Receipt>]) -> impl Iterator<Item = [Option<i64>; 3]> + '_ {
    let mut upper = ordered::fresh();
    let mut counts = [0usize; 3];
    events.iter().map(move |event| {
        let Some(event) = event else {
            upper = ordered::fresh();
            counts.fill(0);
            return [None; 3];
        };
        let last = upper.words().last().copied();
        let majority = last.map(|_| (0..3).rev().max_by_key(|&i| counts[i]).unwrap() as i64);
        let issued = [upper.pending.map(|(_, value)| value), last, majority];
        upper.push(event.outcome);
        counts[event.outcome as usize] += 1;
        issued
    })
}

#[derive(Default)]
struct Report {
    outcomes: [usize; 3],
    law_changes: usize,
    all: [Score; 3],
    changes: [Score; 3],
}

fn report(name: &str, events: &[Option<Receipt>], start: usize) -> Report {
    let mut r = Report::default();
    // Warm both levels without giving either the scoring boundary.
    for (i, issued) in predictions(events).enumerate().skip(start) {
        let Some(event) = events[i] else { continue };
        let last = events[i - 1];
        r.outcomes[event.outcome as usize] += 1;
        r.law_changes += usize::from(last.is_some_and(|prev| prev.law != event.law));
        for (j, forecast) in issued.into_iter().enumerate() {
            let result = score(forecast, event.outcome);
            r.all[j].add(result);
            if last.is_some_and(|prev| prev.outcome != event.outcome) {
                r.changes[j].add(result);
            }
        }
    }
    println!(
        "{name}: withheld/miss/hit {:?}, {} law changes; Stream, last, majority: all {:?}, transitions {:?}",
        r.outcomes, r.law_changes, r.all, r.changes
    );
    r
}

// Failure on schedule does not require predicting the next level.
fn draws() -> impl Iterator<Item = i64> {
    let mut seed = 1;
    std::iter::repeat_with(move || i64::from(super::draw(&mut seed)))
}

fn levels() -> Vec<i64> {
    draws().take(112).flat_map(|level| [level; 7]).collect()
}

#[test]
fn receipts_repeat_without_repeating_levels() {
    let words = levels();
    let mut events = receipts(words.iter().copied().map(Some));
    let start = words.len() / 2;
    let ordered = report("levels", &events, start);
    assert!(ordered.outcomes.iter().all(|&n| n > 0));
    assert!(ordered.changes[0].right > ordered.changes[2].right);
    assert_eq!(ordered.all[0].right, words.len() - start);
    // Control on the receipt stream only, not a new input for the lower
    // reader. Keep the entire prefix and every suffix law/outcome pair.
    shuffle(&mut events[start..], &mut 1);
    let mixed = report("permuted", &events, start);
    assert_eq!(ordered.outcomes, mixed.outcomes);
    assert!(mixed.changes[0].right < ordered.changes[0].right);
}

#[test]
fn receipts_do_not_see_the_next_word_or_cross_a_gap() {
    let mut words = levels();
    let before = receipts(words.iter().copied().map(Some));
    // Change a word the lower reader actually predicted, not one of
    // the withheld ticks while it was recovering from the level change.
    let k = (words.len() / 2..words.len())
        .find(|&i| before[i].unwrap().outcome == 2)
        .unwrap();
    words[k..].fill(-1);
    let after = receipts(words.iter().copied().map(Some));
    assert_eq!(before[..k], after[..k]);
    assert_eq!(after[k].unwrap().outcome, 1);
    assert_eq!(before[k].unwrap().law, after[k].unwrap().law);
    assert_eq!(predictions(&before).nth(k).unwrap()[0], Some(2));
    assert!(
        predictions(&before)
            .take(k + 1)
            .eq(predictions(&after).take(k + 1))
    );
    let gapped = receipts(
        words
            .iter()
            .enumerate()
            .map(|(i, &word)| (i != k).then_some(word)),
    );
    let fresh = receipts(words[k + 1..].iter().copied().map(Some));
    assert_eq!(gapped[k], None);
    assert_eq!(gapped[k + 1..], fresh);
    assert!(predictions(&gapped).skip(k + 1).eq(predictions(&fresh)));
}

#[test]
fn receipts_through_turns_noise_and_silence() {
    let n = 12 * 96;
    let mut seed = 1;
    let alternating = receipts((0..n).map(|i| {
        Some(if i % 96 < 48 {
            ordered::sample(i)[0]
        } else {
            i64::from(super::draw(&mut seed))
        })
    }));
    let r = report("alternating", &alternating, n / 2);
    assert!(r.law_changes > 0 && r.outcomes.iter().all(|&n| n > 0));
    warnings::alternating(&alternating);
    let mut seed = 1;
    let silent = receipts((0..n).map(|_| Some(i64::from(super::draw(&mut seed)))));
    let r = report("refusals", &silent, n / 2);
    assert_eq!(r.outcomes, [n / 2, 0, 0]);
    assert_eq!(r.changes, [Score::default(); 3]);
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn receipts_rennes() {
    let rows = rennes::recording();
    let events = receipts(rows.iter().map(|row| Some(row[0])));
    let r = report("Rennes V1", &events, rows.len() / 2);
    assert_eq!(r.outcomes, [2500, 0, 0]);
    assert_eq!(r.law_changes, 0);
    assert_eq!(r.all[0].withheld, 2500);
    assert_eq!(r.all[1].right, 2500);
    assert_eq!(r.all[2], r.all[1]);
}

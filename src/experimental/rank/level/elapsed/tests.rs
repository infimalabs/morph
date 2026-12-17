use crate::experimental::rank::{
    Agreement::*, LevelClock, LevelError, LevelError::*, LostTimestamp, infer, next_word,
};
use std::vec::Vec;

/// Differences from delay one onward of the tape continuing `words`.
fn readings(law: &[i64], words: &[i64], n: usize) -> Vec<i128> {
    let mut tape = words.to_vec();
    while tape.len() < words.len() + n {
        tape.push(next_word(law, &tape).unwrap());
    }
    tape[words.len() - 1..]
        .windows(2)
        .map(|w| i128::from(w[0]) - i128::from(w[1]))
        .collect()
}

fn alive(replay: &LostTimestamp) -> Vec<(usize, Option<i64>)> {
    replay.hypotheses().map(|h| (h.delay, h.level)).collect()
}

fn current(clock: &LevelClock<'_>, level: i64) -> Result<[i64; 3], LevelError> {
    let mut words = [0; 3];
    let rows = clock.window();
    assert_eq!(rows.len(), words.len());
    for (word, row) in words.iter_mut().zip(rows) {
        *word = i64::try_from(row.at(level)?).map_err(|_| Overflow)?;
    }
    Ok(words)
}

// Exhaust the small fixture windows, not arbitrary horizons. A subset
// preserves the partition iff it separates every pair of distinct rows.
// None means no certificate; Some(0) proves that no check is needed.
fn minimum(replay: &LostTimestamp, order: usize) -> Result<Option<usize>, LevelError> {
    if replay.candidates().is_empty() || replay.hypotheses().any(|h| h.level.is_none()) {
        return Ok(None);
    }
    let rows = replay
        .candidates()
        .iter()
        .map(|(h, clock)| {
            let mut fork = clock.clone();
            (0..order)
                .map(|_| fork.step()?.at(h.level.unwrap()))
                .collect::<Result<Vec<_>, _>>()
        })
        .collect::<Result<Vec<_>, _>>()?;
    assert!(order < usize::BITS as usize);
    let separates = |&mask: &usize| {
        rows.iter().enumerate().all(|(i, a)| {
            rows[..i]
                .iter()
                .all(|b| a == b || (0..order).any(|j| mask & (1 << j) != 0 && a[j] != b[j]))
        })
    };
    Ok((0..1_usize << order)
        .filter(separates)
        .min_by_key(|mask| mask.count_ones()))
}

#[test]
fn a_later_difference_can_replace_two_consecutive_checks() {
    let law = infer(&[1, 2, 3, 3, 5, 6], 3).unwrap().law;
    let mut replay = LostTimestamp::new(&law, &[0, 0], &[1, 4, 6]).unwrap();
    assert_eq!(replay.receive(2), Ok(Neither));
    assert_eq!(minimum(&replay, 3), Ok(Some(0b010)));
    let starts = [(1, Some(-2)), (4, Some(-2)), (6, Some(-1))];
    assert_eq!(alive(&replay), starts);

    let mut early = replay.clone();
    assert_eq!(early.receive(2), Ok(Neither));
    assert_eq!(alive(&early), starts[1..]);
    assert_eq!(replay.skip(), Ok(Neither));
    assert_eq!(alive(&replay), starts);

    // Generate withheld receipts from each original tape, not the planner.
    let cases = [(1, -2, [0, 2, 2]), (4, -2, [2, 4, 4]), (6, -1, [2, 3, 4])];
    for ((mark, clock), (delay, level, future)) in replay.candidates().iter().zip(cases) {
        let tape = readings(&law, &[level; 3], delay + 12);
        assert_eq!(tape[delay - 1], 2);
        assert_eq!(tape[delay..delay + 3], future);
        assert_eq!((mark.delay, mark.level), (delay, Some(level)));
        let mut fork = clock.clone();
        assert_eq!(fork.step().unwrap().at(level), Ok(tape[delay + 1]));
        let mut branch = replay.clone();
        for &next in &tape[delay + 1..] {
            assert_eq!(branch.receive(next), Ok(Both { delay, level }));
        }
    }

    // Four distinct futures; every singleton still merges two of them.
    let mut four = LostTimestamp::new(&law, &[0, 0], &[1, 3, 4, 5]).unwrap();
    assert_eq!(four.receive(1), Ok(Level(-1)));
    assert_eq!(minimum(&four, 3), Ok(Some(0b011)));
}

#[test]
fn the_second_plastic_difference_separates_two_elapsed_counts() {
    let law = infer(&[1, 2, 3, 3, 5, 6], 3).unwrap().law;
    let mut replay = LostTimestamp::new(&law, &[-6, -3], &[3, 1, 3]).unwrap();
    assert_eq!(replay.receive(-8), Ok(Neither));
    assert_eq!(alive(&replay), [(1, Some(17)), (3, Some(14))]);
    assert_eq!(replay.inseparable(), Ok(false));
    assert_eq!(minimum(&replay, 3), Ok(Some(1)));
    // Each hypothesis is an actual tape: its own next difference follows.
    for (words, delay, level) in [([11, 14, 17], 1, 17), ([8, 11, 14], 3, 14)] {
        let mut branch = replay.clone();
        let tape = readings(&law, &words, delay + 20);
        assert_eq!(tape[delay - 1], -8);
        for &next in &tape[delay..] {
            assert_eq!(branch.receive(next), Ok(Both { delay, level }));
        }
    }
    assert_eq!(readings(&law, &[11, 14, 17], 2)[1], -6);
    assert_eq!(readings(&law, &[8, 11, 14], 4)[3], -11);
    // A suffix neither tape produces leaves no delay at all.
    assert_eq!(replay.receive(-7), Ok(Contradiction));
    assert_eq!(replay.hypotheses().count(), 0);
    assert_eq!(minimum(&replay, 3), Ok(None));
    assert_eq!(replay.skip(), Ok(Contradiction));
    assert_eq!(replay.receive(-6), Ok(Contradiction));
    assert_eq!(replay.inseparable(), Ok(false));
}

#[test]
fn a_blind_delay_survives_until_a_later_difference_names_its_level() {
    let law = infer(&[1, 2, 3, 3, 5, 6], 3).unwrap().law;
    let mut replay = LostTimestamp::new(&law, &[-6, -3], &[2]).unwrap();
    assert_eq!(replay.receive(-6), Ok(Delay(2)));
    assert_eq!(replay.inseparable(), Ok(false));
    assert_eq!(
        replay.receive(-8),
        Ok(Both {
            delay: 2,
            level: 14
        })
    );

    // Delay two is blind and stays a live hypothesis. The second receipt
    // names its level and removes delay one. Delays two and three then
    // follow one arithmetic run 6, 9, 12, 15, shifted by one tick, so no
    // later difference separates their levels.
    let mut replay = LostTimestamp::new(&law, &[-6, -3], &[1, 2, 3]).unwrap();
    assert_eq!(replay.receive(-6), Ok(Neither));
    assert_eq!(alive(&replay), [(1, Some(15)), (2, None), (3, Some(12))]);
    assert_eq!(minimum(&replay, 3), Ok(None));
    assert_eq!(replay.receive(-9), Ok(Neither));
    assert_eq!(alive(&replay), [(2, Some(15)), (3, Some(12))]);
    assert_eq!(replay.inseparable(), Ok(true));
    let tape = readings(&law, &[6, 9, 12], 40);
    assert_eq!(tape[2..4], [-6, -9]);
    // The original levels differ, but the current words coincide. Evolve
    // the absolute counts directly through repeated wraps of both clocks.
    let mut words = [21, 27, 36];
    for &difference in &tape[4..] {
        let [a, b, c] = words;
        let next = a + b;
        for (h, clock) in replay.candidates() {
            let live = current(clock, h.level.unwrap()).unwrap();
            assert_eq!(live, words);
            assert_eq!(next_word(&law, &live), Some(next));
        }
        assert_eq!(difference, i128::from(c - next));
        assert_eq!(replay.receive(difference), Ok(Neither));
        assert_eq!(replay.hypotheses().count(), 2);
        words = [b, c, next];
    }
}

#[test]
fn the_same_future_can_hide_different_windows_at_a_switch() {
    // The old law reads only the newest count. Plastic reads the older two.
    let law = [0, 0, 1, 1];
    let mut replay = LostTimestamp::new(&law, &[0, 0], &[1, 3]).unwrap();
    assert_eq!(replay.receive(2), Ok(Level(1)));
    assert_eq!(replay.inseparable(), Ok(true));
    let expected = [(1, [1, 1, -1], 2), (3, [-1, 1, -1], 0)];
    assert_eq!(replay.candidates().len(), expected.len());
    for ((h, clock), (delay, words, switched)) in replay.candidates().iter().zip(expected) {
        let live = current(clock, h.level.unwrap()).unwrap();
        assert_eq!((h.delay, live), (delay, words));
        assert_eq!(next_word(&law, &live), Some(1));
        assert_eq!(next_word(&[-1, -1, 0, 1], &live), Some(switched));
    }
    assert_eq!(replay.skip(), Ok(Level(1)));
    for (_, clock) in replay.candidates() {
        assert_eq!(current(clock, 1), Ok([1, -1, 1]));
    }
}

#[test]
fn a_refused_window_read_neither_advances_nor_prunes_a_clock() {
    // At delay one the oldest row reads delta + 1. At delay three it
    // has fallen out. The old law never uses it to predict a difference.
    for delta in [i128::from(i64::MAX), i128::MAX] {
        let mut replay = LostTimestamp::new(&[0, 0, 1, 1], &[0, delta], &[1, 3]).unwrap();
        assert_eq!(replay.receive(2), Ok(Level(1)));
        let first = &replay.candidates()[0].1;
        let wide = first.window().next().unwrap().at(1);
        assert_eq!(wide, delta.checked_add(1).ok_or(Overflow));
        assert_eq!(current(first, 1), Err(Overflow));
        assert_eq!(current(&replay.candidates()[1].1, 1), Ok([-1, 1, -1]));
        assert_eq!(replay.receive(-2), Ok(Level(1)));
        assert_eq!(alive(&replay), [(1, Some(1)), (3, Some(1))]);
        for (_, clock) in replay.candidates() {
            assert_eq!(current(clock, 1), Ok([1, -1, 1]));
        }
    }
}

#[test]
fn a_quarter_turn_hides_either_the_level_or_only_the_clock() {
    // X² + 1 sends x to -x every two ticks. With equal initial words the
    // level -5 run is the level 5 run at opposite phase.
    let law = [1, 0, 1];
    let tape = readings(&law, &[5, 5], 41);
    assert_eq!(tape[..4], [10, 0, -10, 0]);
    assert_eq!(readings(&law, &[-5, -5], 43)[2..], tape);
    let mut opposite = LostTimestamp::new(&law, &[0], &[1, 3]).unwrap();
    assert_eq!(opposite.receive(10), Ok(Neither));
    assert_eq!(minimum(&opposite, 2), Ok(Some(0)));
    assert_eq!(alive(&opposite), [(1, Some(5)), (3, Some(-5))]);
    // A full period apart, one level runs on two clocks.
    let mut period = LostTimestamp::new(&law, &[0], &[1, 5]).unwrap();
    assert_eq!(period.receive(10), Ok(Level(5)));
    assert_eq!(alive(&period), [(1, Some(5)), (5, Some(5))]);
    for &next in &tape[1..] {
        assert_eq!(opposite.inseparable(), Ok(true));
        assert_eq!(period.inseparable(), Ok(true));
        assert_eq!(opposite.receive(next), Ok(Neither));
        assert_eq!(period.receive(next), Ok(Level(5)));
    }
    assert_eq!(opposite.hypotheses().count(), 2);
}

#[test]
fn skipping_an_informative_tick_keeps_a_blind_level_open() {
    let mut replay = LostTimestamp::new(&[1, 0, 1], &[0], &[2, 1]).unwrap();
    // The zero names level zero at delay one, but is blind at delay two.
    assert_eq!(replay.receive(0), Ok(Neither));
    let starts = [(1, Some(0)), (2, None)];
    assert_eq!(alive(&replay), starts);
    // The second clock would now read −2L. Missing it is not a vote for zero.
    assert_eq!(replay.skip(), Ok(Neither));
    assert_eq!(alive(&replay), starts);
    assert_eq!(replay.receive(0), Ok(Neither));
    assert_eq!(alive(&replay), starts);
    assert_eq!(replay.receive(10), Ok(Both { delay: 2, level: 5 }));
}

#[test]
fn exhausted_arithmetic_refuses_rather_than_eliminates() {
    let law = [1, 0, 1];
    assert!(matches!(
        LostTimestamp::new(&law, &[0], &[]),
        Err(InvalidInput)
    ));
    assert!(matches!(
        LostTimestamp::new(&law, &[0], &[0, 1]),
        Err(InvalidInput)
    ));
    assert!(matches!(
        LostTimestamp::new(&law, &[], &[1]),
        Err(InvalidInput)
    ));
    let huge = [i64::MIN, 0, -1];
    assert!(matches!(
        LostTimestamp::new(&huge, &[i128::MAX], &[1, 2]),
        Err(Overflow)
    ));
    let mut replay = LostTimestamp::new(&huge, &[i128::MAX], &[1]).unwrap();
    assert_eq!(replay.receive(0), Err(Overflow));

    // The first observation fixes level zero, but the symbolic sensitivity
    // overflows inside the proposed two-tick window. Keep the survivor.
    let mut growth = LostTimestamp::new(&[0, i64::MIN, 1], &[0], &[1]).unwrap();
    assert_eq!(growth.receive(0), Ok(Both { delay: 1, level: 0 }));
    assert_eq!(growth.inseparable(), Err(Overflow));
    assert_eq!(minimum(&growth, 2), Err(Overflow));
    assert_eq!(alive(&growth), [(1, Some(0))]);

    // For x[n+2] = x[n] + q*x[n+1], these two tapes disagree at
    // the next tick, but the second clock overflows one tick later.
    let q = 1_i64 << 32;
    let growth = [-1, -q, 1];
    let mut pair = LostTimestamp::new(&growth, &[q.into()], &[2, 1]).unwrap();
    assert_eq!(pair.receive(q.into()), Ok(Neither));
    assert_eq!(alive(&pair), [(1, Some(-2)), (2, Some(-1))]);
    assert_eq!(pair.inseparable(), Err(Overflow));
    assert_eq!(pair.skip(), Ok(Neither));
    assert_eq!(pair.skip(), Err(Overflow));
    assert!(pair.candidates().is_empty());
}

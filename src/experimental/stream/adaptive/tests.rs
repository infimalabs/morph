use super::{Adaptive, Method, Spans};
use std::vec::Vec;

#[test]
fn a_constant_ties_until_the_surprise_is_received() {
    let mut reader = Adaptive::new(2, 0, 3, 6).unwrap();
    assert_eq!(reader.forecast(), None);
    for _ in 0..16 {
        reader.push(10);
    }
    let old = reader.forecast().unwrap();
    assert_eq!(
        (old.tied, old.value, old.method),
        (7, 10, Method::Repeat(1))
    );
    assert_eq!(reader.push(-7).1, Some(17));
    assert_eq!(reader.forecast().unwrap().value, -7);
    assert_eq!(reader.push(10).1, Some(17));
    let chosen = reader.forecast().unwrap();
    // Delays two and three just tied. The shorter one echoes the pulse
    // now; the reader cannot use the next receipt to avoid that echo.
    assert_eq!((chosen.method, chosen.value), (Method::Repeat(2), -7));
    let exact = reader.offers().last().unwrap();
    assert!(exact.fallback);
    assert_eq!((exact.silent, exact.loss), (1, 34));
}

#[test]
fn a_short_puzzle_can_beat_every_copy_and_line() {
    for scale in [1_i64, 1000, -37] {
        let mut reader = Adaptive::new(2, 0, 4, 6).unwrap();
        for x in [1, 1, 2, 3, 5, 8, 13, 21, 34, 55] {
            reader.push(scale * x);
        }
        let choice = reader.forecast().unwrap();
        assert_eq!(choice.method, Method::Recurrence);
        assert_eq!(choice.tied, 1);
        assert_eq!(choice.value, 89 * scale);
        assert_eq!(reader.push(89 * scale).1, Some(0));
    }
}

#[test]
fn silence_and_overflow_pay_the_full_cost_of_repeating() {
    assert!(Adaptive::new(1, 0, usize::MAX, 1).is_none());
    assert!(Adaptive::new(1, 0, 1, usize::MAX).is_none());
    let mut r = Adaptive::new(2, 0, 1, 2).unwrap();
    r.push(i64::MIN);
    assert_eq!(r.push(i64::MAX).1, Some(u64::MAX));
    assert!(r.offers()[1].fallback);
    assert_eq!(r.forecast().unwrap().tied, 1);
    assert_eq!(r.push(i64::MIN).1, Some(u64::MAX));
    for method in r.offers() {
        assert_eq!(method.loss, 2 * u128::from(u64::MAX));
    }
    assert_eq!(r.offers()[1].silent, 2);
}

#[test]
fn same_receipts_for_the_choice_fixed_methods_and_segment_oracle() {
    const HORIZON: usize = 12;
    let mut reader = Adaptive::new(4, 0, 5, HORIZON).unwrap();
    let mut fixed = [0_u128; 11];
    let mut past: Vec<[(u64, bool); 11]> = Vec::new();
    let mut chosen = 0_u128;
    let mut oracle = 0_u128;
    let mut last = None;
    let mut state = 1_u32;
    let mut switches = 0;
    for segment in 0..4 {
        let mut losses = [0_u128; 11];
        for t in 0..64 {
            let word = match segment {
                0 | 2 => [41, -21, 3, 22, -9][t % 5],
                1 => 4 * t as i64 - 80,
                _ => {
                    state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                    i64::from(state >> 24) - 128
                }
            };
            let Some(f) = reader.forecast() else {
                assert_eq!((segment, t), (0, 0));
                assert_eq!(reader.push(word).1, None);
                continue;
            };
            if last != Some(f.method) {
                switches += usize::from(last.is_some());
                last = Some(f.method);
            }
            if t >= 32 && segment != 3 {
                assert_eq!(f.value, word);
                assert_eq!(
                    f.method,
                    if segment == 1 {
                        Method::Line(1)
                    } else {
                        Method::Repeat(5)
                    }
                );
            }
            // Independent rescan of the actual prior offers, including silence.
            let row = std::array::from_fn(|i| {
                let offer = reader.offers()[i];
                let recent = past.iter().rev().take(HORIZON);
                let sum: u128 = recent.clone().map(|r| u128::from(r[i].0)).sum();
                assert_eq!(offer.loss, sum);
                assert_eq!(offer.silent, recent.filter(|r| r[i].1).count());
                let error = word.abs_diff(offer.value);
                losses[i] += u128::from(error);
                (error, offer.fallback)
            });
            past.push(row);
            let paid = reader.push(word).1.unwrap();
            assert_eq!(paid, f.value.abs_diff(word));
            chosen += u128::from(paid);
        }
        oracle += losses.iter().min().unwrap();
        for (total, loss) in fixed.iter_mut().zip(losses) {
            *total += loss;
        }
    }
    assert_eq!(past.len(), 255);
    let best = *fixed.iter().min().unwrap();
    assert!(oracle < chosen);
    assert!(oracle < best);
    assert!(switches >= 2);
}

#[test]
fn price_of_switching() {
    let new = || Adaptive::new(5, 0, 5, 12).unwrap();
    let mut live = new();
    let mut labels = new();
    let a = [11, -7, 3];
    let b = [20, -4, 23, 6, -12];
    let word = |t: usize| {
        if (48..108).contains(&t) {
            b[t % 5]
        } else {
            a[t % 3]
        }
    };
    live.push(word(0));
    let mut previous = live.forecast().unwrap().method;
    let (mut kept, mut restarted) = (0, 0);
    for (start, end, period) in [(1, 48, 3), (48, 108, 5), (108, 168, 3)] {
        let mut fresh = new();
        let (mut hits, mut fresh_hits, mut frozen) = (0, 0, 0);
        let before = kept;
        for t in start..end {
            let f = live.forecast().unwrap();
            // Give the same causal choice for free, but on a switch
            // supply only the last word. Silence pays persistence.
            if previous != f.method {
                previous = f.method;
                labels = new();
            }
            labels.push(word(t - 1));
            let offer = labels
                .offers()
                .iter()
                .find(|o| o.method == f.method)
                .unwrap();
            let actual = word(t);
            restarted += offer.value.abs_diff(actual);
            kept += live.push(actual).1.unwrap();
            hits = if f.value == actual { hits + 1 } else { 0 };
            // Only Fresh knows the change date. Its first silence is not a hit.
            fresh_hits = if fresh.push(actual).1 == Some(0) {
                fresh_hits + 1
            } else {
                0
            };
            if start == 48 {
                frozen += word(t - 3).abs_diff(actual);
            }
        }
        assert!(hits >= period && fresh_hits >= period);
        assert_eq!(live.forecast().unwrap().method, Method::Repeat(period));
        if start == 48 {
            assert!(kept - before < frozen);
        }
    }
    assert!(kept < restarted);
}

#[test]
fn every_span_matches_a_separate_reader_before_the_next_word() {
    assert!(Spans::new(2, 0, 2, 0).is_none());
    assert!(Spans::new(2, 0, 2, usize::MAX).is_none());
    let mut reader = Spans::new(2, 0, 4, 11).unwrap();
    let mut fixed = [11, 5, 2, 1].map(|h| (h, Adaptive::new(2, 0, 4, h).unwrap(), Vec::new()));
    let tape = [
        1,
        1,
        2,
        3,
        5,
        8,
        13,
        21,
        34,
        55,
        i64::MIN,
        i64::MAX,
        7,
        7,
        7,
    ];
    for (tick, word) in tape.into_iter().cycle().take(90).enumerate() {
        let issued = reader.selected();
        let mut spans = reader.spans();
        let mut best = None;
        for (h, policy, past) in &mut fixed {
            if let Some(prediction) = policy.forecast() {
                let span = spans.next().unwrap();
                let n = (tick - 1).min(11);
                assert_eq!((span.horizon, span.used, span.scored), (*h, n.min(*h), n));
                assert_eq!(span.forecast, prediction);
                let loss = past.iter().rev().take(11).copied().sum::<u128>();
                assert_eq!(span.loss, loss);
                if best.is_none_or(|(least, _)| loss < least) {
                    best = Some((loss, span));
                }
                past.push(u128::from(word.abs_diff(prediction.value)));
            }
            policy.push(word);
        }
        assert_eq!(spans.count(), 0);
        assert_eq!(issued, best.map(|(_, s)| s));
        assert_eq!(
            reader.push(word).1,
            issued.map(|s| word.abs_diff(s.forecast.value))
        );
    }
}

#[test]
fn shorter_memory_recovers_after_a_change_but_can_lose_on_steady_noise() {
    for change in [false, true] {
        let mut reader = Spans::new(2, 0, 12, 64).unwrap();
        let mut state = 1_u32;
        let (mut selected, mut fixed) = (0, 0);
        for t in 0..384 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let clean = if change && t >= 192 {
                [37, 22, 95][t % 3]
            } else {
                [35, 91, 27, 81, 18][t % 5]
            };
            let word = clean + i64::from(state >> 29) - 4;
            if t < 192 {
                reader.push(word);
                continue;
            }
            let long = reader.spans().next().unwrap();
            if t == 192 {
                assert_eq!(reader.selected(), Some(long));
            }
            fixed += long.forecast.value.abs_diff(word);
            selected += reader.push(word).1.unwrap();
        }
        if change {
            assert!(selected < fixed);
        } else {
            assert!(selected > fixed);
        }
    }
}

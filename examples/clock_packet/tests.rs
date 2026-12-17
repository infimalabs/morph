use super::*;
use morph::{
    cubic::{CubicStep, Orientation},
    split::{Weights, shares},
};

// A direct ordered walk, independent of the recurrence and Partition search.
fn walk(costs: &[usize], left: usize, path: &mut Vec<u8>, visit: &mut impl FnMut(&[u8])) {
    if left == 0 {
        visit(path);
        return;
    }
    for (i, &d) in costs.iter().enumerate() {
        if d <= left {
            path.push(b'A' + i as u8);
            walk(costs, left - d, path, visit);
            path.pop();
        }
    }
}

#[test]
fn exhaustive_words_include_reserved_and_empty_frames() {
    for clock in CLOCKS {
        for bits in 0..=8 {
            let frame = Frame::new(clock, bits).unwrap();
            let (mut i, mut encoded) = (0u64, Vec::new());
            walk(clock.costs, frame.ticks(), &mut Vec::new(), &mut |actual| {
                if i < 1 << bits {
                    frame.encode(i, &mut encoded).unwrap();
                    assert_eq!(encoded, actual);
                    assert_eq!(frame.decode(actual), Some(i));
                } else {
                    assert_eq!(frame.decode(actual), None);
                }
                i += 1;
            });
            assert_eq!(u128::from(i), frame.count[frame.ticks()]);
            assert!(frame.encode(1 << bits, &mut encoded).is_err());
            assert_eq!(frame.decode(b"?"), None);
        }
    }
}

#[test]
fn maximum_rank_does_not_need_a_representable_exclusive_end() {
    let mut word = Vec::new();
    for clock in CLOCKS {
        let frame = Frame::new(clock, 64).unwrap();
        for value in [0, 1 << 63, u64::MAX - 1, u64::MAX] {
            frame.encode(value, &mut word).unwrap();
            assert_eq!(frame.decode(&word), Some(value));
            assert_eq!(
                word.iter()
                    .map(|c| clock.costs[usize::from(c - b'A')])
                    .sum::<usize>(),
                frame.ticks()
            );
            word.pop();
            assert_eq!(frame.decode(&word), None);
        }
        // The lexicographically last possible word has a rank above u64::MAX.
        word.clear();
        let mut t = frame.ticks();
        while t > 0 {
            let (i, &d) = clock
                .costs
                .iter()
                .enumerate()
                .rev()
                .find(|&(_, &d)| d <= t && frame.count[t - d] > 0)
                .unwrap();
            word.push(b'A' + i as u8);
            t -= d;
        }
        assert_eq!(frame.decode(&word), None);
    }
}

#[test]
fn crossing_the_word_boundary_does_not_saturate_a_cut() {
    let clock = Clock {
        name: "ternary",
        costs: &[1, 1, 1],
        bit_ticks: 1,
    };
    let frame = Frame::new(clock, 64).unwrap();
    let mut word = Vec::new();
    frame.encode(u64::MAX, &mut word).unwrap();
    // 3^40 <= MAX < 2 * 3^40: the last payload starts in B, never C.
    assert_eq!(word[0], b'B');
    assert_eq!(frame.decode(&word), Some(u64::MAX));
    word[0] = b'C';
    assert_eq!(frame.decode(&word), None);
}

#[test]
fn stationary_plastic_split_is_not_the_finite_deadline_law() {
    // At three ticks only B (cost 3) can finish. A leaves one unreachable tick.
    let frame = Frame::new(CLOCKS[1], 1).unwrap();
    let weights = shares(CubicStep::new(1.0, Orientation::Forward).unwrap().scale());
    assert_eq!(Weights::of(&weights).unwrap().ends(1).next(), Some(1));
    assert_eq!(frame.cuts(3, &mut [0; 2]).prefix_len(0), 1);
}

#[test]
fn interrupted_symbol_depends_on_what_the_clock_samples() {
    let clock = CLOCKS[1];
    let frame = Frame::new(clock, 4).unwrap();
    for t in 2..=12 {
        let mut launches = [0u128; 2];
        let mut remaining = [[0u128; 2]; 3];
        walk(clock.costs, t, &mut Vec::new(), &mut |word| {
            for &letter in word {
                let i = usize::from(letter - b'A');
                launches[i] += 1;
                for row in &mut remaining[..clock.costs[i]] {
                    row[i] += 1;
                }
            }
        });
        for (i, &d) in clock.costs.iter().enumerate() {
            let marked: u128 = (d..=t)
                .map(|j| frame.count[j - d] * frame.count[t - j])
                .sum();
            assert_eq!(launches[i], marked);
        }
        let ticks = [0, 1].map(|i| remaining.iter().map(|row| row[i]).sum::<u128>());
        assert_eq!(ticks[0] + ticks[1], t as u128 * frame.count[t]);
        match t {
            6 => assert_eq!(ticks, [6, 6]),
            8 => {
                assert_eq!(launches, [7, 6]);
                assert_eq!(ticks, [14, 18]);
                let bit = remaining[0][0] + remaining[1][0] + remaining[2][1];
                let full: u128 = remaining.iter().map(|row| row[0].max(row[1])).sum();
                assert_eq!((bit, full), (20, 20));
            }
            _ => {}
        }
    }

    // Save the timer, then choose whether to stretch the current symbol.
    let waits = |ends: &[u64], t| {
        let (i, spent) = Partition::from_ends(ends).unwrap().locate(t).unwrap();
        let left = ends[i] - t;
        let short = spent + left == 2;
        (left, left + u64::from(short))
    };
    // Walk one short and one long symbol, including the launch at tick two.
    assert_eq!(
        [0, 1, 2, 3, 4].map(|t| waits(&[2, 5], t)),
        [(2, 3), (1, 2), (3, 3), (2, 2), (1, 1)]
    );

    let pair = |t| [[2, 5, 8], [3, 5, 8]].map(|ends| waits(&ends, t)); // SLL, LSL
    assert_eq!(pair(1), [(1, 2), (2, 2)]); // Same guess, different next launches.
    assert_eq!(pair(4), [(1, 1), (1, 2)]); // Same future until the timing changes.
}

#[test]
fn plastic_ancestry_at_equal_cost() {
    let [large, small] = shares(CubicStep::new(1.0, Orientation::Forward).unwrap().scale());
    for t in 5..=20 {
        let mut last = None;
        let mut gap = f64::INFINITY;
        let mut parities = [false; 2];
        let mut width = 0.0;
        walk(CLOCKS[1].costs, t, &mut Vec::new(), &mut |word| {
            let mut start = 0.0;
            width = 1.0;
            for &letter in word {
                if letter == b'A' {
                    width *= large;
                } else {
                    start += width * large;
                    width *= small;
                }
            }
            let mark = start + width / 2.0;
            if let Some(previous) = last.replace(mark) {
                gap = gap.min(mark - previous);
            }
            parities[word.len() % 2] = true;
        });
        let expected = if t == 6 { 1.0 - width } else { width };
        assert!((gap - expected).abs() < 1e-14, "cost {t}");
        assert_eq!(parities == [true; 2], t == 6 || t >= 8);
    }
}

#[test]
fn split_skew_price_selects_successive_capacity_clocks() {
    let rates: [f64; 8] = std::array::from_fn(|i| {
        let n = (i + 2) as f64;
        let (mut lo, mut hi) = (0.0, std::f64::consts::LN_2);
        for _ in 0..55 {
            let h = (lo + hi) / 2.0;
            if (-(n - 1.0) * h).exp() + (-n * h).exp() > 1.0 {
                lo = h;
            } else {
                hi = h;
            }
        }
        (lo + hi) / 2.0
    });
    let score = |i: usize, price: f64| {
        let [p, q] = shares(morph::LogScale::from_ln(rates[i]).unwrap());
        let mean_ticks = i as f64 + 1.0 + q;
        let capacity = -(p * p.ln() + q * q.ln()) / mean_ticks;
        assert!((capacity - rates[i]).abs() < 1e-15);
        capacity - price * (p / q).ln().powi(2)
    };
    for (price, winner) in [(0.0, 2), (1.5, 3), (2.5, 4), (3.0, 5)] {
        for j in (0..rates.len()).filter(|&j| j != winner - 2) {
            assert!(score(winner - 2, price) > score(j, price));
        }
    }
    for (i, pair) in rates.windows(2).enumerate() {
        let price = 1.0 / (pair[0] + pair[1]);
        let tied = score(i, price);
        assert!((score(i + 1, price) - tied).abs() < 1e-14);
        for j in (0..rates.len()).filter(|&j| j != i && j != i + 1) {
            assert!(score(j, price) < tied);
        }
    }
}

fn complete_words(clock: Clock, deadline: usize) -> Vec<Vec<u8>> {
    let mut all = Vec::new();
    walk(clock.costs, deadline, &mut Vec::new(), &mut |word| {
        all.push(word.to_vec())
    });
    all
}

fn lose(word: &[u8], at: usize) -> Vec<u8> {
    [&word[..at], &word[at + 1..]].concat()
}

#[test]
fn one_lost_label_is_restored_and_no_smaller_tag_would_do() {
    use std::collections::{HashMap, HashSet};
    for clock in &CLOCKS[..2] {
        for deadline in 1..=16 {
            let all = complete_words(*clock, deadline);
            // Which complete words each shortened word could have come from.
            let mut sources: HashMap<Vec<u8>, HashSet<&[u8]>> = HashMap::new();
            for word in &all {
                for at in 0..word.len() {
                    sources.entry(lose(word, at)).or_default().insert(word);
                }
            }
            let mut widest: HashMap<usize, usize> = HashMap::new();
            for word in &all {
                let b = word.iter().filter(|&&label| label == b'B').count();
                let values = repair::tag_values(word.len() - b, b);
                let tag = repair::position_sum(word) % values;
                for at in 0..word.len() {
                    let seen = lose(word, at);
                    let back = repair::restore(*clock, deadline, &seen, tag, values);
                    assert_eq!(back.as_ref(), Some(word));
                    let tags: HashSet<usize> = sources[&seen]
                        .iter()
                        .map(|other| repair::position_sum(other) % values)
                        .collect();
                    assert_eq!(tags.len(), sources[&seen].len());
                    let most = widest.entry(b).or_default();
                    *most = (*most).max(tags.len());
                }
            }
            // Some shortened word of every type needs every one of its tag values.
            for word in &all {
                let b = word.iter().filter(|&&label| label == b'B').count();
                assert_eq!(widest[&b], repair::tag_values(word.len() - b, b));
            }
        }
    }
}

#[test]
fn timing_names_the_label_but_not_the_place() {
    let golden = CLOCKS[0];
    let seen = b"AAAAAAAAAAA";
    assert_eq!(repair::missing(golden, 13, seen), Some(1));
    let fit = complete_words(golden, 13)
        .into_iter()
        .filter(|word| (0..word.len()).any(|at| lose(word, at) == seen));
    assert_eq!(fit.count(), 12);
    let mut restored: Vec<_> = (0..12)
        .map(|tag| repair::restore(golden, 13, seen, tag, 12).unwrap())
        .collect();
    restored.sort();
    restored.dedup();
    assert_eq!(restored.len(), 12);
}

#[test]
fn losses_outside_the_contract_are_refused_or_misread() {
    // Labels of equal cost: the unfilled ticks do not name the label.
    assert_eq!(repair::missing(CLOCKS[2], 14, b"ABABAA"), None);
    // Plastic `AABABABBB` without one of each is five ticks short of 23.
    assert_eq!(repair::missing(CLOCKS[1], 23, b"AABABBB"), None);
    // Golden `AAABAABABA` without two A's reads exactly as one lost B.
    assert_eq!(repair::missing(CLOCKS[0], 13, b"ABAABABA"), Some(1));
}

#[test]
fn a_separate_tag_can_outlast_its_payload() {
    let golden = CLOCKS[0];
    let payload = Frame::new(golden, 1).unwrap();
    let tag = Frame::for_values(golden, 3);
    assert_eq!((payload.ticks(), tag.ticks()), (2, 3));
    let mut word = Vec::new();
    tag.encode(2, &mut word).unwrap();
    assert_eq!(tag.decode(&word), Some(2));
    assert!(payload.decode(&word).is_none());
    assert!(repair::report(golden, 0, 0).is_err());
}

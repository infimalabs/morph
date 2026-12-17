//! Add a six-tick rotation to the quadratic-golden plus plastic sum.
use super::{Parts, erasure::CHECK, split_wide};

// Fourteen times the two rotating seeds. Applying the pair's check leaves
// y0 = 4a + 2b and y1 = -2a + 6b on the six phases a,b,b-a,-a,-b,a-b.
fn numerators(words: &[i64; 7]) -> [i128; 2] {
    let residual = |start: usize| -> i128 {
        words[start..]
            .iter()
            .zip(CHECK)
            .map(|(&x, c)| i128::from(x) * i128::from(c))
            .sum()
    };
    let (u, v) = (residual(0), residual(1));
    [3 * u - v, u + 2 * v]
}

fn separate(words: [i64; 7]) -> Option<(Parts, [i128; 2])> {
    let [p, q] = numerators(&words);
    if p % 14 != 0 || q % 14 != 0 {
        return None;
    }
    let (a, b) = (p / 14, q / 14);
    let phases = [a, b, b - a, -a, -b];
    let pair = split_wide(core::array::from_fn(|t| i128::from(words[t]) - phases[t]));
    Some((pair, [a, b]))
}

pub(super) fn run() {
    let words = [3, 1, -3, 1, 4, 7, 10];
    let (pair, clock) = separate(words).unwrap();
    println!(
        "seven readings {words:?}: golden {:?}, plastic {:?}, six-beat {clock:?}; \
         only one of 28 integer residue classes splits",
        pair.golden, pair.plastic
    );
}

#[cfg(test)]
mod tests {
    use super::super::predict_sum;
    use super::*;
    use morph::experimental::joining::{long_next, park};

    fn golden_next([u, v, a, b, c]: [i64; 5]) -> Option<[i64; 5]> {
        let next = predict_sum(u.into(), v.into(), b.into(), c.into());
        Some([v, a, b, c, i64::try_from(next).ok()?])
    }

    fn play(mut w: [i64; 5], word: &[u8]) -> [i64; 5] {
        for letter in word {
            w = match letter {
                b'H' => long_next(w).unwrap(),
                b'G' => golden_next(w).unwrap(),
                _ => unreachable!(),
            };
        }
        w
    }

    #[test]
    fn golden_feedback_only_needs_the_new_word_to_fit() {
        let (lo, hi) = (i64::MIN, i64::MAX);
        let w = [hi, hi, lo, hi, hi];
        assert_eq!(long_next(w), None);
        assert_eq!(park(w), None);
        assert_eq!(golden_next(w), Some([hi, lo, hi, hi, 0]));
        assert_eq!(golden_next([lo, 0, 0, 0, 0]), None);
        assert_eq!(golden_next([hi, 1, 0, 0, 0]), None);
    }

    #[test]
    fn forward_feedback_swaps_a_chosen_pair_but_does_not_reset_the_window() {
        let pair = |w| park(w).unwrap().1;
        // Exercise the generating operations through the raw five words.
        for h in -3..=3 {
            for k in -3..=3 {
                let w = [0, 0, 0, h, k];
                assert_eq!(pair(play(w, b"GHHHHH")), [-h, k]);
                assert_eq!(pair(play(w, b"HHH")), [-h, -k]);
                assert_eq!(pair(play(w, b"GHG")), [h, k + 2 * h]);
                assert_eq!(pair(play(w, b"HGHGHHHHH")), [h - 2 * k, k]);
            }
        }
        let reduce = |w| play(w, b"HGHG");
        let swap = |w| play(reduce(w), b"GGGHG");
        let start = [0, 0, 0, 9, 3];
        assert_eq!(pair(reduce(start)), [3, 0]);
        assert_eq!(pair(swap(start)), [3, 9]);
        // Nine letters act as the identity modulo two, not a swap.
        assert_eq!(pair(swap([0, 0, 0, 1, 0])), [-1, -4]);
        let plastic = [1, 0, 0, 1, 0];
        let later = play(plastic, b"HHHHHH");
        assert_eq!(pair(later), [0, 0]);
        assert_eq!(later, [1, 1, 2, 2, 3]);
    }

    #[test]
    fn whole_turns_make_a_signed_plan_safe_without_changing_its_discrepancies() {
        let plan = b"GGGGGH";
        let start = [1, 0, 0, 0, 0];
        assert_eq!(play(start, &plan[..1])[4], -1);
        let once = play(start, b"HHHHHH");
        assert_eq!(play(once, &plan[..5]), [1, 2, 1, 0, -2]);

        // Check every prefix on the five unit windows and the zero window.
        // For this plan, linearity then covers every nonnegative start.
        for i in 0..=5 {
            let initial = core::array::from_fn(|j| i64::from(i == j));
            let mut delayed = initial;
            for _ in 0..12 {
                delayed = long_next(delayed).unwrap();
                assert!(delayed.iter().all(|&x| x >= 0));
            }
            let mut pair = park(initial).unwrap().1;
            assert_eq!(park(delayed).unwrap().1, pair);
            for (&step, expected) in plan.iter().zip([13, 18, 22, 28, 35, 48]) {
                delayed = play(delayed, &[step]);
                assert!(delayed[4] >= 0);
                let [h, k] = pair;
                pair = if step == b'H' {
                    rotate(pair)
                } else {
                    [k, k + h]
                };
                assert_eq!(park(delayed).unwrap().1, pair);
                if initial == start {
                    assert_eq!(delayed[4], expected);
                }
            }
            if initial == start {
                assert_eq!(pair, [-5, -2]);
            } else if initial == [0; 5] {
                assert_eq!(delayed, initial);
            }
        }
    }

    #[test]
    fn wrapped_feedback_orbits_and_a_single_swap_word() {
        // Every even modulus projects here. Both letters have the same
        // action, and none of the three possible axis images is the swap.
        let axes = [[1, 0], [0, 1]];
        let mut images = axes;
        for _ in 0..3 {
            assert_ne!(images, [axes[1], axes[0]]);
            let apply = |word: &[u8]| {
                images.map(|[h, k]| {
                    let w = play([0, 0, 0, h, k], word);
                    park(w).unwrap().1.map(|v| v.rem_euclid(2))
                })
            };
            let next = apply(b"H");
            assert_eq!(next, apply(b"G"));
            images = next;
        }
        assert_eq!(images, axes);

        for m in 1_i64..=12 {
            let wrap = |v: i64| v.rem_euclid(m);
            let pair = |w| park(w).unwrap().1.map(wrap);
            let index = |[h, k]: [i64; 2]| (m * h + k) as usize;
            // Flood each forward orbit from a divisor, without choosing
            // Euclidean reduction words or assuming the orbits are disjoint.
            let mut owner = vec![0; (m * m) as usize];
            let mut pending = Vec::new();
            for d in (1..=m).filter(|d| m % d == 0) {
                pending.push([wrap(d), 0]);
                while let Some(p @ [h, k]) = pending.pop() {
                    let entry = &mut owner[index(p)];
                    if *entry == d {
                        continue;
                    }
                    assert_eq!(*entry, 0);
                    *entry = d;
                    for step in [b"H", b"G"] {
                        pending.push(pair(play([0, 0, 0, h, k], step)));
                    }
                }
            }
            let mut swaps_all = true;
            for h in 0..m {
                for k in 0..m {
                    let gcd = (1..=m)
                        .rfind(|d| m % d == 0 && h % d == 0 && k % d == 0)
                        .unwrap();
                    assert_eq!(owner[index([h, k])], gcd);
                    let mut w = play([0, 0, 0, h, k], b"G");
                    for _ in 0..(m - 1) / 2 {
                        w = play(w, b"GHG").map(wrap);
                    }
                    swaps_all &= pair(w) == [k, h];
                }
            }
            assert_eq!(swaps_all, m % 2 == 1);
        }
    }

    #[test]
    fn nonnegative_feedback_and_integral_separation_choose_different_partners() {
        for (m, sign, row, index) in [
            (0, -1, [1, 1, 1, 0, 0], 5),
            (1, -1, [1, 0, 0, 0, 1], 7),
            (1, 1, [-1, -2, 0, 2, 1], 1),
        ] {
            for (i, expected) in row.into_iter().enumerate() {
                let w = core::array::from_fn(|j| i64::from(i == j));
                let ([a, b, _], [h, k]) = park(w).unwrap();
                assert_eq!(a + b + m * k + sign * h, expected);
            }
            // Measure the index from the two actual quadratic seed histories.
            let [[a, b], [c, d]] = [[1, 0], [0, 1]].map(|[mut x, mut y]| {
                let w = core::array::from_fn(|_| {
                    let sample = x;
                    (x, y) = (y, m * y + sign * x);
                    sample
                });
                park(w).unwrap().1
            });
            assert_eq!((a * d - b * c).abs(), index);
        }
    }

    fn class([h, k]: [i64; 2]) -> i64 {
        (k - 3 * h).rem_euclid(7)
    }

    fn square([h, k]: [i64; 2]) -> i64 {
        h * h - h * k + k * k
    }

    fn rotate([h, k]: [i64; 2]) -> [i64; 2] {
        [k, k - h]
    }

    fn recover([r, s]: [i64; 2], [x, y]: [i64; 2]) -> [i64; 2] {
        [-2 * r - s + x, r - 3 * s + y]
    }

    fn turn_seeds(pair @ [h, k]: [i64; 2]) -> Option<[i64; 2]> {
        (class(pair) == 0).then(|| [(k - 3 * h) / 7, (-h - 2 * k) / 7])
    }

    #[test]
    fn shortest_correction_preserves_the_pair_but_does_not_locate_a_fault() {
        // 4N >= 3h² and 4N >= 3k², so this box includes every N <= 1.
        let mut shortest = [None; 7];
        for h in -1..=1 {
            for k in -1..=1 {
                let p = [h, k];
                if square(p) <= 1 {
                    assert!(shortest[class(p) as usize].replace(p).is_none());
                }
            }
        }
        let shortest = shortest.map(Option::unwrap);
        for h in -3..=3 {
            for k in -3..=3 {
                let w = [0, 0, 0, h, k];
                let gap = park(w).unwrap().1;
                let correction @ [x, y] = shortest[class(gap) as usize];
                let (a, b) = (h - x, k - y);
                let seeds = turn_seeds([a, b]).unwrap();
                assert_eq!(recover(seeds, correction), gap);
                assert_eq!(square([a, b]), 7 * square(seeds));
                let next = park(long_next(w).unwrap()).unwrap().1;
                assert_eq!(rotate(correction), shortest[class(next) as usize]);
                assert_eq!(recover(rotate(seeds), rotate(correction)), next);
            }
        }

        let turn = park([1, 0, -1, -1, 0]).unwrap().1;
        assert_eq!(turn, [-2, 1]);
        assert_eq!(class(turn), 0);
        let faults = [[1, 0, 0, 0, 0], [0, 0, 0, -1, 0]];
        assert_eq!(faults.map(|w| park(w).unwrap().1), [[-1, 0]; 2]);
        assert_eq!(faults.map(|w| long_next(w).unwrap()[4]), [1, 0]);
    }

    #[test]
    fn a_wrapped_window_can_miss_the_common_return_of_the_sources() {
        let unit = |i| core::array::from_fn(|j| i64::from(i == j));
        let basis: [[i64; 5]; 5] = core::array::from_fn(unit);
        let plastic = [[1, 0, 0, 1, 0], [0, 1, 0, 1, 1], [0, 0, 1, 0, 1]];
        for m in [7, 49] {
            let tick = |w| {
                let mut next = long_next(w).unwrap();
                next[4] %= m;
                next
            };
            let deadline = 48 * (m / 7);
            let (mut raw, mut split) = (basis, plastic);
            for t in 1..=7 * deadline {
                raw = raw.map(tick);
                split = split.map(tick);
                assert_eq!(split == plastic, t % deadline == 0);
                assert_eq!(raw == basis, t == 7 * deadline);
                if t == deadline {
                    // Equality on the five generators checks the whole linear map.
                    for (w, after) in basis.into_iter().zip(raw) {
                        let scale = 4 * (m / 7) * class(park(w).unwrap().1);
                        let gap = core::array::from_fn(|i| (after[i] - w[i]).rem_euclid(m));
                        let expected = [1, -2, 4, -8, 16].map(|x| (scale * x).rem_euclid(m));
                        assert_eq!(gap, expected);
                    }
                }
            }
        }
    }

    #[test]
    fn one_extra_digit_identifies_the_wrapped_turn_and_moves_with_it() {
        for m in [1_i64, 2, 7, 14, 49] {
            let wrap = |v: i64| v.rem_euclid(m);
            let mut counts = vec![0; (m * m) as usize];
            for r in 0..m {
                for s in 0..m {
                    // Cancel the first three samples so the next two are h,k.
                    let pair = Parts {
                        golden: [0; 2],
                        plastic: [-r, -s, r - s].map(i128::from),
                    };
                    let raw = mix(pair, [r, s].map(i128::from)).map(|x| i64::try_from(x).unwrap());
                    if 7 * r == m && s == wrap(-2 * r) {
                        assert_eq!(raw.map(wrap), [0; 7]);
                    }
                    let w = core::array::from_fn(|i| raw[i]);
                    let [a, b] = park(w).unwrap().1;
                    let [h, k] = [a, b].map(wrap);
                    counts[(h * m + k) as usize] += 1;
                    let mut tape = [0, 0, 0, h, k];
                    for next in &raw[5..] {
                        tape = long_next(tape).unwrap().map(wrap);
                        assert_eq!(tape[4], wrap(*next));
                    }

                    let z = (b - 3 * a).rem_euclid(7 * m);
                    assert_eq!(wrap(z), wrap(k - 3 * h));
                    assert_eq!(z, 7 * r);
                    assert_eq!(wrap(-h - 2 * r), s);
                    assert_eq!((-2 * z - 7 * h).rem_euclid(7 * m), 7 * s);
                }
            }
            for h in 0..m {
                for k in 0..m {
                    let expected = match (m % 7, class([h, k])) {
                        (0, 0) => 7,
                        (0, _) => 0,
                        _ => 1,
                    };
                    assert_eq!(counts[(h * m + k) as usize], expected);
                }
            }
        }
        let denied = [0, 0, 0, 0, 2];
        assert_ne!(class(park(denied).unwrap().1), 0);
        assert_eq!(denied.map(|x| x % 2), [0; 5]);
    }

    #[test]
    fn golden_waits_at_most_seven_ticks_for_an_integral_turn() {
        // Extend the actual window by two long ticks and ask the three-source
        // decoder whether it admits a pure plastic-plus-turn interpretation.
        let admits_turn = |w: [i64; 5]| {
            let first = long_next(w).unwrap();
            let second = long_next(first).unwrap();
            let [u, v, a, b, c] = w;
            separate([u, v, a, b, c, first[4], second[4]])
                .is_some_and(|(parts, _)| parts.golden == [0, 0])
        };
        for h in -3_i64..=3 {
            for k in -3_i64..=3 {
                // Predict from the pair alone, then run both raw laws.
                let wait = std::iter::successors(Some([h, k]), |&[a, b]| Some([b, a + b]))
                    .take(8)
                    .position(|gap| class(gap) == 0)
                    .unwrap();
                let mut long = [0, 0, 0, h, k];
                // Try every shorter feedback word on the raw window.
                // In order of golden wait the slopes are 3,4,5,2,1,∞,0,6.
                let mixed = (0..=5).find(|&n| {
                    (0..1 << n).any(|bits| {
                        let mut w = long;
                        for i in 0..n {
                            w = play(w, if bits & (1 << i) == 0 { b"H" } else { b"G" });
                        }
                        admits_turn(w)
                    })
                });
                assert_eq!(mixed, Some([0, 1, 2, 2, 3, 4, 5, 3][wait]));

                let mut pair = super::super::eliminate(long);
                let samples: [i64; 20] = core::array::from_fn(|_| {
                    let word = i64::try_from(pair.sample().unwrap()).unwrap();
                    pair = pair.step().unwrap();
                    word
                });
                for (t, &w) in samples.array_windows::<5>().enumerate() {
                    let legal = (h, k) == (0, 0) || t % 8 == wait;
                    assert_eq!(admits_turn(w), legal, "gap ({h},{k}) at {t}");
                    assert_eq!(admits_turn(long), wait == 0);
                    if t == 8 {
                        let [a, b] = park(w).unwrap().1;
                        assert_eq!([(a + h) % 7, (b + k) % 7], [0, 0]);
                    }
                    long = long_next(long).unwrap();
                }
            }
        }
    }

    // (0,x,y,z-x,0) realizes the displacement. Every other preimage
    // differs by a turn, fixed by the remaining two discrepancies.
    fn reconstruct([x, y, z]: [i64; 3], [h, k]: [i64; 2]) -> Option<[i64; 5]> {
        let [r, s] = turn_seeds([h - z + 2 * x, k + x + y])?;
        Some([r, x + s, y + s - r, z - x - r, -s])
    }

    #[test]
    fn displacement_checks_consistency_not_authenticity() {
        let zero = [0; 3];
        for residue in 1..7 {
            assert_eq!(reconstruct(zero, [0, residue]), None);
        }
        let original = reconstruct(zero, [0, 0]).unwrap();
        let substitute = reconstruct(zero, [-2, 1]).unwrap();
        assert_eq!(original, [0; 5]);
        assert_eq!(substitute, [1, 0, -1, -1, 0]);
        let next = [original, substitute].map(|w| long_next(w).unwrap()[4]);
        assert_eq!(next, [0, 1]);
    }

    #[test]
    fn five_words_choose_feedback_but_only_one_class_splits_the_turn() {
        let mut counts = [0; 7];
        for mut code in 0..7_i64.pow(5) {
            let w @ [u, v, a, b, c] = core::array::from_fn(|_| {
                let x = code % 7 - 3;
                code /= 7;
                x
            });
            let (_, gap @ [h, k]) = park(w).unwrap();
            let sigma = class(gap);
            counts[sigma as usize] += 1;
            let first = long_next(w).unwrap();
            let second = long_next(first).unwrap();
            let shifted = park(first).unwrap().1;
            assert_eq!(shifted, [k, k - h]);
            assert_eq!(class(shifted), (-2 * sigma).rem_euclid(7));

            // Independently run the two sources. Compare the next two raw
            // readings, not just the five samples fitted by construction.
            let pair = super::super::eliminate(w);
            assert_eq!(pair.golden, [k - h, h].map(i128::from));
            let golden = mix(pair, [0, 0]);
            let long = [u, v, a, b, c, first[4], second[4]];
            let delta = [
                golden[5] - i128::from(first[4]),
                golden[6] - i128::from(second[4]),
            ];
            assert_eq!(delta, [2 * h, 2 * (h + k)].map(i128::from));
            assert_eq!(delta.iter().all(|x| x % 4 == 0), h % 2 == 0 && k % 2 == 0);

            // The seven-word decoder admits the long continuation precisely
            // when no fractional turn is needed; its golden part must vanish.
            let fit = separate(long);
            assert_eq!(fit.is_some(), sigma == 0);
            if let Some((parts, turn)) = fit {
                assert_eq!(parts.golden, [0, 0]);
                assert_eq!(turn, [(k - 3 * h) / 7, (-h - 2 * k) / 7].map(i128::from));
                assert_eq!(mix(parts, turn), long.map(i128::from));
            }

            let mut after = second;
            for _ in 2..6 {
                after = long_next(after).unwrap();
            }
            let [x, y, z] = [c + v, a + u + c, b + v + u + c];
            let increment: [i64; 5] = core::array::from_fn(|i| after[i] - w[i]);
            assert_eq!(increment, [x, y, z, x + y, y + z]);
            assert_eq!((x + 4 * y + 5 * z - 3 * sigma).rem_euclid(7), 0);
            assert_eq!(reconstruct([x, y, z], gap), Some(w));
            assert_eq!(reconstruct([y, z, x + y], rotate(gap)), Some(first));
        }
        assert_eq!(counts, [7_i32.pow(4); 7]);
    }

    // Independent forward recurrence for each component, including the clock.
    fn mix(mut pair: Parts, mut clock: [i128; 2]) -> [i128; 7] {
        core::array::from_fn(|_| {
            let value = pair.sample().unwrap() + clock[0];
            pair = pair.step().unwrap();
            clock = [clock[1], clock[1] - clock[0]];
            value
        })
    }

    #[test]
    fn seven_signed_seed_coordinates_round_trip() {
        for mut code in 0..3usize.pow(7) {
            let [g, h, i, j, k, a, b] = core::array::from_fn(|_| {
                let x = (code % 3) as i128 - 1;
                code /= 3;
                x
            });
            let pair = Parts {
                golden: [g, h],
                plastic: [i, j, k],
            };
            let words = mix(pair, [a, b]).map(|x| i64::try_from(x).unwrap());
            assert_eq!(separate(words), Some((pair, [a, b])));
        }
    }

    #[test]
    fn both_parities_and_the_seventh_residue_are_required() {
        // With only the two endpoints nonzero the residuals are u,v themselves.
        let mut admitted = 0;
        for u in 0..14 {
            for v in 0..14 {
                let words = [u, 0, 0, 0, 0, 0, v];
                let parts = separate(words);
                let fits = u % 2 == 0 && v % 2 == 0 && (v / 2 - 3 * (u / 2)) % 7 == 0;
                assert_eq!(parts.is_some(), fits, "residuals {u}, {v}");
                if let Some((pair, clock)) = parts {
                    assert_eq!(mix(pair, clock), words.map(i128::from));
                    admitted += 1;
                }
            }
        }
        assert_eq!(admitted * 28, 14 * 14);
    }

    #[test]
    fn raw_sample_errors_attain_both_distinct_seed_bounds() {
        let mut peak = [0; 2];
        for signs in 0..128 {
            let errors = core::array::from_fn(|t| if signs & (1 << t) == 0 { -1 } else { 1 });
            for (max, n) in peak.iter_mut().zip(numerators(&errors)) {
                *max = (*max).max(n.abs());
            }
        }
        assert_eq!(peak, [22, 19]); // divide by 14, before any integer refusal
    }

    #[test]
    fn bounded_input_can_hide_a_seed_wider_than_a_word() {
        let k = i64::MAX / 14 * 14;
        let words = [k, k, -k, -k, -k, k, -k];
        let (pair, clock) = separate(words).unwrap();
        assert!(clock[0] > i128::from(i64::MAX));
        assert_eq!(mix(pair, clock), words.map(i128::from));
    }
}

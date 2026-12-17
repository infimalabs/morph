//! Two marked E₈ ends share the integral middle U ⊕ A₂. One round acts on
//! the left end and middle, then on the right end and the updated middle.
//! The preserved form has signature (19, 1); its square is not a power meter.

use super::reflections::word;

/// Coordinates in the orthogonal decomposition E₈ ⊕ (U ⊕ A₂) ⊕ E₈.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Relay {
    /// Simple-root coefficients on chain nodes 0 through 6, then the branch.
    pub left: [i64; 8],
    /// Coefficients of δ, −(δ + α₈), α₉ − δ, α₁₀, not pairings with them.
    pub middle: [i64; 4],
    /// Same marked basis as the left end.
    pub right: [i64; 8],
}

const DESCENDING: [usize; 12] = [11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0];
const ASCENDING: [usize; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
const END: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 11];
// The remaining nonzero coefficient of the affine null root is 1 at node 7.
const DELTA_END: [i128; 8] = [2, 4, 6, 5, 4, 3, 2, 3];

fn pass(end: &[i64; 8], middle: [i64; 4], order: &[usize; 12]) -> Option<([i64; 8], [i64; 4])> {
    let t = i128::from(middle[0]) - i128::from(middle[1]) - i128::from(middle[2]);
    let mut v = [0; 12];
    for i in 0..8 {
        v[END[i]] = i64::try_from(i128::from(end[i]) + t * DELTA_END[i]).ok()?;
    }
    v[7] = i64::try_from(t).ok()?;
    v[8] = middle[1].checked_neg()?;
    v[9] = middle[2];
    v[10] = middle[3];
    word(&mut v, order)?;

    let mut end = [0; 8];
    for i in 0..8 {
        end[i] = i64::try_from(i128::from(v[END[i]]) - i128::from(v[7]) * DELTA_END[i]).ok()?;
    }
    let d = i128::from(v[7]) - i128::from(v[8]) + i128::from(v[9]);
    Some((
        end,
        [i64::try_from(d).ok()?, v[8].checked_neg()?, v[9], v[10]],
    ))
}

impl Relay {
    /// Apply descending simple-root labels on each end, left first. Returns
    /// `None` if a native root coordinate, a reflection result or either
    /// half-round's labelled output does not fit `i64`. No partial update.
    pub fn round(&self) -> Option<Self> {
        let (left, middle) = pass(&self.left, self.middle, &DESCENDING)?;
        let (right, middle) = pass(&self.right, middle, &DESCENDING)?;
        Some(Self {
            left,
            middle,
            right,
        })
    }

    /// Undo one complete round: ascending labels, right first. This uses all
    /// twenty coordinates, not merely the receiver. Same bounds as [`Self::round`].
    pub fn undo(&self) -> Option<Self> {
        let (right, middle) = pass(&self.right, self.middle, &ASCENDING)?;
        let (left, middle) = pass(&self.left, middle, &ASCENDING)?;
        Some(Self {
            left,
            middle,
            right,
        })
    }
}

/// Recover the initial **left** end from eight signed `right[0]` samples,
/// one after each [`Relay::round`], starting with quiet middle and right end.
/// Every integer tape has one algebraic preimage. `None` means that preimage
/// does not fit `i64`, not that the tape was noisy or the calibration wrong.
/// This does not check the intermediate word limits of a forward replay.
pub fn decode_tap(samples: [i64; 8]) -> Option<[i64; 8]> {
    let [a, b, c, d, e, f, g, h] = samples.map(i128::from);
    // Rows of the integer inverse of the quiet-start observation matrix.
    // Its columns are obtained by advancing each marked sender root eight rounds.
    let wide = [
        2 * b - 2 * c + 3 * d - 3 * e + 3 * f - g,
        -a + d - e + 2 * f - 3 * g + h,
        2 * b - c + 2 * d - e,
        2 * a - b + 2 * c - d,
        -a + 2 * b - c,
        2 * a - b,
        -a,
        -3 * a + 2 * b - 3 * c + 4 * d - 4 * e + 3 * f - 3 * g + h,
    ];
    let mut sender = [0; 8];
    for (slot, x) in sender.iter_mut().zip(wide) {
        *slot = i64::try_from(x).ok()?;
    }
    Some(sender)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NULL_SPILL: [i64; 8] = [-1, -3, -5, -4, -3, -2, -1, -3];

    #[test]
    fn null_boundary_leaks_only_the_marked_linear_functional() {
        for (i, multiplier) in [1, -1, -1, -1].into_iter().enumerate() {
            let middle = std::array::from_fn(|j| i64::from(j == i));
            let (end, _) = pass(&[0; 8], middle, &DESCENDING).unwrap();
            assert_eq!(end, NULL_SPILL.map(|x| multiplier * x));
        }
    }

    fn reflect_null_handoff([a, b, c, d]: [i64; 4]) -> [i64; 4] {
        // The marked pairing with r=(0,-1,1,1) in U ⊕ A₂.
        let pairing = -a + c + d;
        [a, b + pairing, c - pairing, d - pairing]
    }

    #[test]
    fn null_packet_hands_off_with_a_reflection_but_not_without_it() {
        let quiet = [0; 8];
        for k in [1, -7, 0] {
            let incoming = [k, -k, k, k];
            let outgoing = [k, 0, 0, 0];
            let (first, middle) = pass(&quiet, incoming, &DESCENDING).unwrap();
            assert_eq!((first, middle), (quiet, outgoing));

            let (leak, _) = pass(&quiet, middle, &DESCENDING).unwrap();
            assert_eq!(leak, NULL_SPILL.map(|x| k * x));

            let (second, middle) = pass(&quiet, reflect_null_handoff(middle), &DESCENDING).unwrap();
            assert_eq!((second, middle), (quiet, outgoing));
            let (third, middle) = pass(&quiet, reflect_null_handoff(middle), &DESCENDING).unwrap();
            assert_eq!((third, middle), (quiet, outgoing));

            let (third, middle) = pass(&third, middle, &ASCENDING).unwrap();
            assert_eq!((third, middle), (quiet, incoming));
            let (second, middle) = pass(&second, reflect_null_handoff(middle), &ASCENDING).unwrap();
            assert_eq!((second, middle), (quiet, incoming));
            let (first, middle) = pass(&first, reflect_null_handoff(middle), &ASCENDING).unwrap();
            assert_eq!((first, middle), (quiet, incoming));
        }
    }

    #[test]
    fn null_repeater_has_nilpotence_index_three() {
        let period = |state: [i64; 12]| -> [i64; 12] {
            let mut end: [i64; 8] = state[..8].try_into().unwrap();
            let mut middle = state[8..].try_into().unwrap();
            for _ in 0..30 {
                (end, middle) = pass(&end, reflect_null_handoff(middle), &DESCENDING).unwrap();
            }
            std::array::from_fn(|i| if i < 8 { end[i] } else { middle[i - 8] })
        };
        for i in 0..12 {
            let z = std::array::from_fn(|j| i64::from(i == j));
            let a = period(z);
            let b = period(a);
            let c = period(b);
            let second: [i64; 12] = std::array::from_fn(|j| b[j] - 2 * a[j] + z[j]);
            assert_eq!(c, std::array::from_fn(|j| 3 * b[j] - 3 * a[j] + z[j]));
            if i == 9 {
                // The marked null partner is the one basis vector outside δ⊥.
                assert_ne!(second[8], 0);
                assert_eq!(
                    second,
                    std::array::from_fn(|j| if j == 8 { second[8] } else { 0 })
                );
            } else {
                assert_eq!(second, [0; 12]);
            }
        }
    }

    fn lift_null_chart(h: i64, p: i64, q: i64) -> [i64; 4] {
        let base = h * h;
        let offset = p * p - p * q + q * q;
        [
            base + h * (p + q) + offset,
            -base,
            base + h * p,
            base + h * q,
        ]
    }

    #[test]
    fn null_chart_spill_is_the_transverse_norm() {
        for (h, p, q, expected) in [
            (1, 0, 0, 0),
            (4, 1, 0, 1),
            (16, 1, 0, 1),
            (4, 1, 1, 1),
            (4, 1, -1, 3),
            (16, 4, 1, 13),
            (4, 1, 3, 7),
        ] {
            let (end, _) = pass(&[0; 8], lift_null_chart(h, p, q), &DESCENDING).unwrap();
            assert_eq!(end, NULL_SPILL.map(|x| expected * x));
        }
    }

    #[test]
    fn null_mixture_reports_disagreement_but_cannot_count_senders() {
        // Clear h²=16 and match total integer weight six in both mixtures.
        let merge = |tilts: &[(i64, i64)], weight| {
            let mut middle = [0; 4];
            for &(p, q) in tilts {
                for (slot, value) in middle.iter_mut().zip(lift_null_chart(4, p, q)) {
                    *slot += weight * value;
                }
            }
            middle
        };
        let triple = merge(&[(1, 0), (0, 1), (-1, -1)], 2);
        let pair = merge(&[(1, 0), (-1, 0)], 3);
        assert_eq!(triple, [102, -96, 96, 96]);
        assert_eq!(triple, pair);

        let read = |middle| pass(&[0; 8], middle, &DESCENDING).unwrap().0;
        assert_eq!(read(triple), NULL_SPILL.map(|x| 6 * x));
        assert_eq!(read(merge(&[(0, 0); 3], 2)), [0; 8]);

        // Agreeing away from v gives the same end read, but not the same mean tilt.
        let agreeing = merge(&[(1, 0); 3], 2);
        assert_eq!(agreeing, [126, -96, 120, 96]);
        assert_eq!(read(agreeing), read(triple));
    }

    fn observe(mut state: Relay) -> [i64; 8] {
        std::array::from_fn(|_| {
            state = state.round().unwrap();
            state.right[0]
        })
    }

    #[test]
    fn quiet_tap_and_decoder_are_two_sided_integer_inverses() {
        let send = |left| {
            observe(Relay {
                left,
                ..Relay::default()
            })
        };
        for i in 0..8 {
            let basis = std::array::from_fn(|j| i64::from(j == i));
            assert_eq!(decode_tap(send(basis)), Some(basis));
            assert_eq!(send(decode_tap(basis).unwrap()), basis);
        }
        let mixed = [3, -1, 0, 2, -5, 8, -13, 1];
        assert_eq!(decode_tap(send(mixed)), Some(mixed));
        assert_eq!(send([0, 1, 0, 0, 0, 0, 0, 1]), [0, 0, 0, 0, 0, 0, 0, 1]);
        assert_eq!(send([0; 8]), [0; 8]);
    }

    #[test]
    fn tap_refuses_word_overflow_but_cannot_detect_an_unknown_middle() {
        assert_eq!(decode_tap([i64::MIN, 0, 0, 0, 0, 0, 0, 0]), None);
        let tape = observe(Relay {
            middle: [1, 0, 0, 0],
            ..Relay::default()
        });
        let other = decode_tap(tape).unwrap();
        assert_ne!(other, [0; 8]);
        assert_eq!(
            observe(Relay {
                left: other,
                ..Relay::default()
            }),
            tape
        );
    }

    // Receiver vectors after rounds 1 through N (no round-zero sample).
    fn receivers<const N: usize>(mut state: Relay) -> [[i64; 8]; N] {
        std::array::from_fn(|_| {
            state = state.round().unwrap();
            state.right
        })
    }

    #[test]
    fn taps() {
        use crate::experimental::cartan::determinant;
        use std::vec::Vec;

        let senders: [_; 8] = std::array::from_fn(|i| {
            let mut state = Relay::default();
            state.left[i] = 1;
            receivers::<8>(state)
        });
        let gains = senders[6][0];
        assert_eq!(gains, [-1, -3, -5, -4, -3, -2, -1, -3]);
        let indices = [1, 6561, 390625, 65536, 6561, 256, 1, 6561];
        for (tap, gain) in gains.into_iter().enumerate() {
            let matrix: Vec<Vec<_>> = (0..8)
                .map(|r| senders.iter().map(|s| s[r][tap]).collect())
                .collect();
            assert_eq!(determinant(&matrix), Some(gain.pow(8)));
            assert_eq!(gain.pow(8), indices[tap]);
        }

        // In unit tap-0 tape coordinates, no tap reacts before the pulse.
        // A pulse in slot 8 thus changes only one sample at every tap.
        for i in 0..8 {
            let tape = std::array::from_fn(|j| i64::from(j == i));
            let rows = receivers::<8>(Relay {
                left: decode_tap(tape).unwrap(),
                ..Relay::default()
            });
            assert!(rows[..i].iter().all(|row| *row == [0; 8]));
            assert_eq!(rows[i], gains.map(|g| -g));
        }
    }

    // Columns of [-P | I] in recording order: (9, 2), (9, 0), (10, 0).
    fn checks() -> [[i64; 3]; 11] {
        std::array::from_fn(|i| {
            if i >= 8 {
                return std::array::from_fn(|j| i64::from(i == 8 + j));
            }
            // Use unit tapes, not unit senders.
            let tape = std::array::from_fn(|j| i64::from(j == i));
            let rows = receivers::<10>(Relay {
                left: decode_tap(tape).unwrap(),
                ..Relay::default()
            });
            [-rows[8][2], -rows[8][0], -rows[9][0]]
        })
    }

    #[test]
    fn parity() {
        let columns = checks();
        let prediction = |j: usize| std::array::from_fn::<_, 8, _>(|i| -columns[i][j]);
        assert_eq!(prediction(1), [-3, 3, 0, 1, -1, 1, 0, 2]);
        assert_eq!(prediction(2), [0, 3, 3, 2, -1, 1, 1, 4]);
        let weights = prediction(0);
        assert_eq!(weights, [-5, 11, 2, 7, -7, 9, -1, 9]);
        let residual =
            |words: [i64; 9]| words[8] - weights.iter().zip(words).map(|(w, y)| w * y).sum::<i64>();
        for bad in 0..9 {
            let single = std::array::from_fn(|j| i64::from(j == bad));
            assert_ne!(residual(single), 0);
        }
        assert_eq!(columns[6][0], columns[8][0]);
        let original = [8, 3, -4, 5, 7, 0, 1, 2];
        let mut words = [0; 9];
        words[..8].copy_from_slice(&original);
        words[8] = -residual(words);
        for (i, column) in columns[..9].iter().enumerate() {
            let mut erased = words;
            erased[i] = 0;
            assert_eq!(-residual(erased) / column[0], words[i]);
        }
        for i in 0..4 {
            let mut state = Relay::default();
            state.middle[i] = 1;
            let rows = receivers::<9>(state);
            let mut words = rows.map(|r| r[0]);
            words[8] = rows[8][2];
            assert_eq!(residual(words) == 0, i == 1);
        }
    }

    fn syndrome<const N: usize, const D: usize>(
        columns: &[[i64; D]; N],
        words: [i64; N],
    ) -> [i128; D] {
        std::array::from_fn(|j| {
            columns
                .iter()
                .zip(words)
                .map(|(c, w)| i128::from(c[j]) * i128::from(w))
                .sum()
        })
    }

    fn locate_error<const D: usize>(columns: &[[i64; D]], s: [i128; D]) -> Option<(usize, i128)> {
        columns.iter().enumerate().find_map(|(i, c)| {
            let j = c.iter().position(|&x| x != 0)?;
            let size = s[j] / i128::from(c[j]);
            (size != 0 && c.map(|x| size * i128::from(x)) == s).then_some((i, size))
        })
    }

    #[test]
    fn one_recorded_substitution_including_a_check() {
        let columns = checks();
        let residual = |words| syndrome(&columns, words);
        let locate = |s| locate_error(&columns, s);
        let left = [3, -1, 0, 2, -5, 8, -13, 1];
        let r = receivers::<10>(Relay {
            left,
            ..Relay::default()
        });
        let mut words = [0; 11];
        for (w, row) in words.iter_mut().zip(&r[..8]) {
            *w = row[0];
        }
        words[8..].copy_from_slice(&[r[8][2], r[8][0], r[9][0]]);
        assert_eq!(residual(words), [0; 3]);
        assert_eq!(locate([1, 1, 1]), None);
        assert_eq!(locate([5, 3, 1]), None);
        for i in 0..11 {
            for error in [-7, 1, 13] {
                let mut received = words;
                received[i] += error;
                let (at, size) = locate(residual(received)).unwrap();
                assert_eq!((at, size), (i, i128::from(error)));
                received[at] -= i64::try_from(size).unwrap();
                assert_eq!(received, words);
                assert_eq!(decode_tap(received[..8].try_into().unwrap()), Some(left));
            }
        }

        // Not a decoder without the promise. Two damaged checks imitate word 1.
        words[8] += 5;
        words[9] += 3;
        assert_eq!(locate(residual(words)), Some((0, 1)));
        // A state edit after round 9 can imitate damage to the final reading.
        let mut state = Relay::default();
        state.right[6] = 1;
        assert_eq!(state.round().unwrap().right[0], -2);
        assert_eq!(locate([0, 0, -2]), Some((10, -2)));
    }

    #[test]
    fn two_extra_checks() {
        let relay = |left| {
            receivers::<10>(Relay {
                left,
                ..Relay::default()
            })
        };
        let basis: [_; 8] = std::array::from_fn(|i| {
            relay(decode_tap(std::array::from_fn(|j| i64::from(i == j))).unwrap())
        });
        let (round, tap) = (|k: usize| 8 + k / 8, |k: usize| k % 8);
        let at = |k| (round(k) + 1, tap(k));
        let rows: [[i64; 8]; 16] =
            std::array::from_fn(|k| basis.map(|readings| readings[round(k)][tap(k)]));
        assert_eq!(rows[2], [-5, 11, 2, 7, -7, 9, -1, 9]);
        assert_eq!(rows[3], [-4, 9, 2, 6, -5, 7, -1, 8]);
        assert_eq!(rows[10], [1, 22, 11, 11, -2, 2, 9, 17]);

        let columns = |rows: [[i64; 8]; 2]| -> [[i64; 2]; 10] {
            std::array::from_fn(|i| match i {
                8 => [1, 0],
                9 => [0, 1],
                _ => [-rows[0][i], -rows[1][i]],
            })
        };
        let tape = [8, 3, -4, 5, 7, 0, 1, 2];
        let words = |y: [i64; 8], checks: [i64; 2]| -> [i64; 10] {
            std::array::from_fn(|i| if i < 8 { y[i] } else { checks[i - 8] })
        };
        let repair_both_signs = |h: &[[i64; 2]; 10], clean: [i64; 10]| {
            assert_eq!(syndrome(h, clean), [0; 2]);
            for i in 0..10 {
                for error in [-7, 13] {
                    let mut received = clean;
                    received[i] += error;
                    let (slot, size) = locate_error(h, syndrome(h, received)).unwrap();
                    assert_eq!((slot, size), (i, i128::from(error)));
                    received[slot] -= i64::try_from(size).unwrap();
                    assert_eq!(received, clean);
                }
            }
        };

        let mut winners = [None; 2];
        let (mut found, mut invisible) = (0, 0);
        for lo in 0..16 {
            for hi in lo + 1..16 {
                let h = columns([rows[lo], rows[hi]]);
                let physical = |y| {
                    let r = relay(decode_tap(y).unwrap());
                    words(y, [r[round(lo)][tap(lo)], r[round(hi)][tap(hi)]])
                };
                let pair = (at(lo), at(hi));
                let error_pair = if let Some(i) = h.iter().position(|&c| c == [0, 0]) {
                    invisible += 1;
                    Some(((i, 1), (i, 0)))
                } else {
                    (0..10).find_map(|i| {
                        (i + 1..10).find_map(|j| {
                            let ([a, b], [c, d]) = (h[i], h[j]);
                            if a * d != b * c {
                                return None;
                            }
                            let (p, q) = if a != 0 { (c, a) } else { (d, b) };
                            Some(((i, p), (j, q)))
                        })
                    })
                };
                if let Some(((i, p), (j, q))) = error_pair {
                    let mut received = [0; 10];
                    received[i] += p;
                    let mut other = received;
                    other[j] -= q;
                    let mut replay = physical(other[..8].try_into().unwrap());
                    assert_ne!(replay, [0; 10]);
                    replay[j] += q;
                    assert_eq!(received, replay, "{pair:?}");
                    std::println!(
                        "{pair:?}: changes ({}, {p}) and ({}, {q}) collide",
                        i + 1,
                        j + 1
                    );
                } else {
                    winners[found] = Some(pair);
                    found += 1;
                    repair_both_signs(&h, physical(tape));
                }
            }
        }
        assert_eq!(winners, [Some(((9, 2), (10, 2))), Some(((9, 3), (10, 2)))]);
        assert_eq!(invisible, 26);

        let sums = |y: [i64; 8]| {
            [
                y.iter().sum(),
                (1..=8).zip(y).map(|(i, word)| i * word).sum(),
            ]
        };
        let h = columns([[1; 8], std::array::from_fn(|i| i as i64 + 1)]);
        repair_both_signs(&h, words(tape, sums(tape)));
        let mut damaged = tape;
        damaged[3] -= 7;
        assert_eq!(syndrome(&h, words(damaged, sums(damaged))), [0; 2]);
        assert_eq!(
            locate_error(&h, syndrome(&h, words(damaged, sums(tape)))),
            Some((3, -7))
        );
    }

    #[test]
    fn substitution_directions_can_merge_after_reduction() {
        let columns = checks();
        let mut bad = [false; 3];
        for (i, a) in columns.iter().enumerate() {
            assert_ne!(*a, [0; 3]);
            for b in &columns[..i] {
                let mut gcd = 0;
                for (j, k) in [(0, 1), (1, 2), (2, 0)] {
                    let mut minor = (a[j] * b[k] - a[k] * b[j]).abs();
                    while minor != 0 {
                        (gcd, minor) = (minor, gcd % minor);
                    }
                }
                assert_ne!(gcd, 0, "proportional columns {a:?}, {b:?}");
                for (flag, prime) in bad.iter_mut().zip([2, 3, 5]) {
                    while gcd % prime == 0 {
                        *flag = true;
                        gcd /= prime;
                    }
                }
                assert_eq!(gcd, 1, "another bad prime for {a:?}, {b:?}");
            }
        }
        assert_eq!(bad, [true; 3]);
    }

    #[test]
    fn round_preserves_the_signed_form_and_undo_recovers_both_ends() {
        let end_norm = |e: [i64; 8]| {
            let v = e.map(i128::from);
            2 * (v.iter().map(|x| x * x).sum::<i128>()
                - v[..7].windows(2).map(|w| w[0] * w[1]).sum::<i128>()
                - v[2] * v[7])
        };
        let norm = |state: Relay| {
            let [d, p, r, s] = state.middle.map(i128::from);
            end_norm(state.left) + end_norm(state.right) + 2 * (d * p + r * r - r * s + s * s)
        };
        let state = Relay {
            left: [1, -2, 3, -4, 5, 0, -1, 2],
            middle: [21, -32, -2, 4],
            right: [-5, 1, 2, 0, -3, 4, -1, 0],
        };
        let next = state.round().unwrap();
        assert!(norm(state) < 0);
        assert_eq!(norm(next), norm(state));
        assert_eq!(next.undo(), Some(state));
        assert_eq!(state.undo().unwrap().round(), Some(state));
    }

    #[test]
    fn matched_returns_can_need_a_wider_difference_than_either_trip() {
        let scale = 1_i64 << 60;
        let turnaround = |pulse| {
            let mut state = Relay::default();
            state.right[0] = pulse;
            state
        };
        let start = turnaround(-scale).undo().unwrap();
        let mut away = start.round().unwrap();
        assert_eq!(away, turnaround(-scale));
        away.right[0] += 2 * scale;
        let back = away.undo().unwrap();

        // The left response to a unit pulse is the marked part of δ.
        let change: [i128; 8] =
            std::array::from_fn(|i| i128::from(back.left[i]) - i128::from(start.left[i]));
        assert_eq!(change, DELTA_END.map(|v| v * i128::from(2 * scale)));
        assert_eq!(back.left[2].checked_sub(start.left[2]), None);
        assert_eq!(turnaround(2 * scale).undo(), None);
    }

    #[test]
    fn the_second_end_can_refuse_a_pulse_that_the_first_end_sent() {
        let mut state = Relay::default();
        state.left[6] = 1;
        assert_eq!(
            pass(&state.left, state.middle, &DESCENDING).unwrap().1,
            [1, 0, 0, 0]
        );
        state.right[7] = i64::MAX; // The arriving δ adds three on the native branch.
        assert_eq!(state.round(), None);
        state.right[7] = 0;
        assert_eq!(
            state.round().unwrap().right,
            [-1, -3, -5, -4, -3, -2, -1, -3]
        );
    }
}

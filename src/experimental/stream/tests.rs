use super::{Decision::*, Error, Reader, Reason::*};

fn find(reader: &Reader, power: &[i128]) -> usize {
    reader
        .split()
        .unwrap()
        .blocks()
        .iter()
        .position(|b| b.power() == power)
        .unwrap()
}

fn component(reader: &Reader, block: usize) -> i128 {
    let p = reader.parts().nth(block).unwrap();
    assert_eq!(p.value % p.scale, 0);
    p.value / p.scale
}

const SIX: [i64; 6] = [3, 1, -2, -3, -1, 2];
const FOUR: [i64; 4] = [5, 2, -5, -2];

fn original(t: usize) -> i64 {
    7 + SIX[t % 6] + FOUR[t % 4]
}

#[test]
fn one_feed_two_local_changes_a_joint_break_and_an_impulse() {
    let mut r = Reader::new(5, 0).unwrap();
    for t in 0..9 {
        assert!(matches!(r.push(original(t)), Learning(_)));
    }
    assert_eq!(r.push(original(9)), Proposed);
    let level = find(&r, &[-1, 1]);
    let six = find(&r, &[1, -1, 1]);
    let four = find(&r, &[1, 0, 1]);
    for t in 10..48 {
        let offset = match t {
            0..12 => 7,
            12..24 => 15,
            _ => 25,
        };
        let wave = SIX[(t + usize::from(t >= 18)) % 6];
        let other = FOUR[t % 4] + if t >= 24 { [4, 2, -4, -2][t % 4] } else { 0 };
        let y = offset + wave + other + if t == 36 { 101 } else { 0 };
        if matches!(t, 10..=11 | 15..=17 | 21..=23 | 34..=35) {
            assert_eq!(component(&r, level), i128::from(offset));
            assert_eq!(component(&r, six), i128::from(wave));
            assert_eq!(component(&r, four), i128::from(other));
            assert_eq!(r.forecast(), Some(y));
        }
        if matches!(t, 12 | 18 | 24 | 36) {
            assert_ne!(r.forecast().unwrap(), y);
        }
        let decision = r.push(y);
        let expected = match t {
            10 | 34 | 47 => Admitted,
            12 | 18 | 24 | 36 => Testing { since: t as u64 },
            13 => Provisional {
                since: 12,
                block: level,
            },
            14 => Reseated {
                since: 12,
                block: level,
            },
            19 => Testing { since: 18 },
            20 => Reseated {
                since: 18,
                block: six,
            },
            25 => Testing { since: 24 },
            26 => Rejoined {
                since: 24,
                reason: NoFit,
            },
            37 => Testing { since: 36 },
            38 => Rejoined {
                since: 36,
                reason: NoFit,
            },
            27..=32 | 39..=45 => {
                assert!(matches!(decision, Learning(_)), "{t}: {decision:?}");
                continue;
            }
            33 | 46 => Proposed,
            _ => Tracking,
        };
        assert_eq!(decision, expected, "at {t}");
    }
}

#[test]
fn two_quadratics_agree_on_three_receipts_but_not_four() {
    for (fourth, power) in [(0, [1, 0, 1]), (-5, [1, -1, 1])] {
        let mut r = Reader::new(5, 0).unwrap();
        for t in 0..12 {
            r.push(original(t));
        }
        let block = find(&r, &power);
        assert_eq!(r.push(original(12) + 5), Testing { since: 12 });
        assert_eq!(r.push(original(13)), Testing { since: 12 });
        assert_eq!(r.push(original(14) - 5), Tie { since: 12 });
        assert_eq!(r.forecast(), None);
        assert_eq!(r.push(original(15) + fourth), Reseated { since: 12, block });
        assert_eq!(r.forecast(), Some(original(16) + 5 + fourth));
    }
}

#[test]
fn a_fifth_receipt_can_refute_the_only_single_change_fit() {
    use super::Assembly;

    fn replay(tape: &[i64; 19]) -> [[i128; 3]; 2] {
        let mut reader = Reader::new(5, 0).unwrap();
        for &y in &tape[..10] {
            reader.push(y);
        }
        assert_eq!(reader.push(tape[10]), Admitted);
        let trend = find(&reader, &[1, -2, 1]);
        let block = find(&reader, &[1, 1]);
        let turn = find(&reader, &[1, 0, 1]);
        let split = reader.split().unwrap().clone();

        // Only the counts reach the reader. Date the audit from its first miss.
        assert_eq!(reader.push(tape[11]), Tracking);
        let Testing { since } = reader.push(tape[12]) else {
            panic!("expected a visible miss");
        };
        assert_eq!(since, 12);
        assert_eq!(reader.push(tape[13]), Provisional { since, block });
        assert_eq!(reader.forecast(), None);
        assert_eq!(reader.push(tape[14]), Reseated { since, block });
        assert_eq!(reader.forecast(), Some(tape[15]));
        assert_eq!(reader.push(tape[15]), Tracking);
        let issued = reader.forecast().unwrap();
        let decision = reader.push(tape[16]);

        // Replay the old law, not the one-part replacement. Use the same
        // cofactor projections as the live reader, without changing its state.
        let start = since as usize;
        let mut old = Assembly::new(split.clone(), &tape[..start], 0).unwrap();
        let difference = |old: &mut Assembly, t: usize| {
            let y = old.forecast().unwrap();
            old.receive(t as u64, y).unwrap();
            tape[t] - y
        };
        let delta: [i64; 5] = core::array::from_fn(|i| difference(&mut old, start + i));
        assert_eq!(delta[..4], [-8, 8, -8, 8]);
        assert_eq!(issued - tape[16], -8 - delta[4]);
        if delta[4] == -8 {
            assert_eq!(decision, Tracking);
        } else {
            assert_eq!(delta[4], 0);
            assert_eq!(decision, Testing { since: 16 });
        }

        // Two consecutive coordinates determine even the quadratic blocks.
        let mut audit = Assembly::new(split, &delta, 0).unwrap();
        core::array::from_fn(|i| {
            let state = [trend, block, turn].map(|k| {
                let part = audit.parts().nth(k).unwrap();
                assert_eq!(part.value % part.scale, 0);
                part.value / part.scale
            });
            let actual = difference(&mut old, 17 + i);
            assert_eq!(audit.forecast(), Some(actual));
            audit.receive((17 + i) as u64, actual).unwrap();
            state
        })
    }

    let base = |t: usize| t as i64 + [3, -3][t % 2] + FOUR[t % 4];
    let single = core::array::from_fn(|t| base(t) + if t < 12 { 0 } else { [-8, 8][t % 2] });
    let joint = |start| {
        core::array::from_fn(|t| {
            let trend = -3 + 2 * (t as i64 - 12);
            let change = trend + [-7, 7][t % 2] + [2, 2, -2, -2][t % 4];
            base(t) + if t < start { 0 } else { change }
        })
    };
    let coordinated = joint(12);
    assert_eq!(coordinated, joint(11));
    assert_eq!(single[..16], coordinated[..16]);
    assert_eq!(coordinated[16] - single[16], 8);
    assert_eq!(replay(&single), [[0, 8, 0], [0, -8, 0]]);
    assert_eq!(replay(&coordinated), [[7, 7, 2], [9, -7, -2]]);
}

#[test]
fn a_three_tick_return_has_fractional_parts_and_an_integer_sum() {
    let mut r = Reader::new(3, 1).unwrap();
    for y in [0, 1, 0, 0, 1, 0] {
        r.push(y);
    }
    let level = find(&r, &[-1, 1]);
    for y in [0, 1, 0].into_iter().cycle().take(300) {
        let p = r.parts().nth(level).unwrap();
        assert_eq!((p.value, p.scale, p.radius), (1, 3, 3));
        assert_eq!(r.parts().map(|p| p.value).sum::<i128>(), 3 * i128::from(y));
        assert_eq!(r.forecast(), Some(y));
        r.push(y);
    }
}

#[test]
fn admission_and_error_bars_never_round_a_miss_to_a_hit() {
    let propose = || {
        let mut r = Reader::new(2, 1).unwrap();
        for y in [5, 3, 5, 3] {
            r.push(y);
        }
        assert_eq!(r.forecast(), Some(5));
        r
    };
    assert_eq!(
        propose().push(6),
        Rejoined {
            since: 4,
            reason: FailedProposal
        }
    );
    for change in [3, 4, 5] {
        let mut r = propose();
        let level = find(&r, &[-1, 1]);
        assert_eq!(r.push(5), Admitted);
        // One count of uncertainty on each projected part and the new sample.
        let first = r.push(3 + change);
        if change == 3 {
            assert_eq!(
                first,
                Rejoined {
                    since: 5,
                    reason: Uncertain
                }
            );
        } else {
            assert_eq!(first, Testing { since: 5 });
            let second = r.push(if change == 4 { 9 } else { 11 });
            if change == 4 {
                assert_eq!(
                    second,
                    Reseated {
                        since: 5,
                        block: level
                    }
                );
                assert_eq!(r.forecast(), Some(7));
            } else {
                assert_eq!(
                    second,
                    Rejoined {
                        since: 5,
                        reason: Uncertain
                    }
                );
            }
        }
    }
}

#[test]
fn repeated_factors_stay_together_and_exhaustion_is_not_a_miss() {
    let mut r = Reader::new(3, 0).unwrap();
    for t in 0..7 {
        r.push(t + if t % 2 == 0 { 2 } else { -2 });
    }
    let slope = find(&r, &[1, -2, 1]);
    assert_eq!(component(&r, slope), 7);
    assert_eq!(r.forecast(), Some(5));
    let mut doubling = Reader::new(1, 0).unwrap();
    for t in 0..62 {
        doubling.push(1 << t);
    }
    assert_eq!(doubling.forecast(), Some(1 << 62));
    assert_eq!(doubling.push(1 << 62), Refused(Error::ArithmeticLimit));
    assert_eq!(doubling.forecast(), None);
}

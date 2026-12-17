use super::{Chain, Decision, Event};

const WAVE: [i64; 6] = [3, 1, -2, -3, -1, 2];

#[test]
fn local_levels_wait_for_another_miss_on_the_same_clock() {
    let mut chain = Chain::with_local_order(2, 0).unwrap();
    for i in 0..10 {
        let event = chain.push([7, 3][i % 2]);
        if i == 7 {
            assert_eq!(event, Event::Proposed);
        } else if i == 9 {
            assert_eq!(event, Event::Admitted);
        }
    }
    for (actual, expected) in [(9, 7), (7, 7), (9, 7), (9, 7), (9, 9)] {
        assert_eq!(chain.forecast(), Some(expected));
        chain.push(actual);
        assert_eq!(chain.forecast(), Some(3));
        chain.push(3);
    }
}

#[test]
fn three_positions_keep_two_forecasts_and_read_the_third_positions_breaks() {
    let mut chain = Chain::new(9, 1).unwrap();
    let mut previous = [0; 2];
    for t in 0..240 {
        let mut b = WAVE[(t + 2) % 6];
        if (24..36).contains(&t) || (t >= 60 && t % 12 == 0) {
            b = 0;
        } else if (42..48).contains(&t) {
            b += [1, -1, 0][t % 3];
        }
        let abc = [10 + WAVE[t % 6], b, WAVE[(t + 4) % 6]];
        for (position, word) in abc.into_iter().enumerate() {
            if t < 6 {
                assert_eq!(chain.forecast(), None);
                let event = chain.push(word);
                if t == 5 && position == 2 {
                    assert_eq!(event, Event::Proposed);
                } else {
                    assert!(matches!(event, Event::Scalar(Decision::Learning(_))));
                }
                continue;
            }
            assert_eq!(chain.due(), Some(position));
            let strands = chain.children();
            assert_eq!(strands.len(), 3);
            assert!(strands[1].children().is_empty() && strands[2].children().is_empty());
            let expected = if position == 1 {
                previous[1] - previous[0]
            } else {
                word
            };
            assert_eq!(
                chain.forecast(),
                Some(expected),
                "frame {t}, strand {position}"
            );
            if position == 0 {
                let a = &strands[0];
                assert_eq!(a.children().len(), 2);
                let mut sum = 0;
                for (part, node) in a.scalar().unwrap().parts().zip(a.children()) {
                    assert_eq!(part.value % part.scale, 0);
                    let value = part.value / part.scale;
                    assert!(value == 10 || value == i128::from(word - 10));
                    if t >= 10 {
                        assert_eq!(node.forecast().map(i128::from), Some(part.value));
                    }
                    sum += value;
                }
                assert_eq!(sum, i128::from(word));
            }
            let missed = expected != word;
            let event = chain.push(word);
            if t == 6 && position == 2 {
                assert_eq!(event, Event::Admitted);
            } else {
                assert_eq!(event, Event::Strand { position, missed });
            }
            if missed {
                assert_eq!(chain.children()[position].event(), Event::Reset);
            }
        }
        previous = [previous[1], b];
        if t == 37 || t == 49 {
            assert_eq!(chain.children()[1].forecast(), Some(WAVE[(t + 3) % 6]));
        }
        if t >= 192 {
            let strand = &chain.children()[1];
            assert_eq!(strand.breaks().unwrap().forecast(), Some(12));
            assert_eq!(strand.returns().unwrap().forecast(), Some(12));
            assert!(chain.children()[0].breaks().is_none());
        }
    }
}

#[test]
fn strands_can_agree_beyond_the_joint_ceiling_and_fail_together() {
    let mut chain = Chain::new(3, 0).unwrap();
    for i in 0..36 {
        let y = WAVE[(i / 3 + 2 * (i % 3)) % 6];
        if i >= 18 {
            assert_eq!(chain.forecast(), Some(y));
        }
        let event = chain.push(y);
        if i == 20 {
            assert_eq!(event, Event::Admitted);
        }
    }
    assert_eq!(chain.children().len(), 3);
    for position in 0..3 {
        assert_eq!(chain.due(), Some(position));
        chain.push(100);
    }
    assert_eq!(chain.event(), Event::Rejoined);
    assert!(chain.children().is_empty());
    assert_eq!(chain.forecast(), None);
}

#[test]
fn a_projected_four_tick_wave_has_alternating_strands() {
    let mut chain = Chain::new(3, 0).unwrap();
    for i in 0..32 {
        let word = [10, 8, 4, 6][i % 4];
        if i >= 12 {
            let wave = chain.children().iter().find(|c| c.due().is_some()).unwrap();
            assert_eq!(wave.children().len(), 2);
            let scale = chain.scalar().unwrap().parts().next().unwrap().scale;
            assert_eq!(
                wave.forecast().map(i128::from),
                Some(i128::from(word - 7) * scale)
            );
            assert_eq!(chain.forecast(), Some(word));
        }
        chain.push(word);
    }
}

#[test]
fn losing_a_subdivision_keeps_the_admitted_strands_law() {
    // The even strand has law T² + 1 and proposes two alternating
    // subsequences. Its second trial word is due *after* outer admission.
    for damage in [&[14][..], &[18], &[18, 20], &[14, 24]] {
        let mut chain = Chain::new(6, 0).unwrap();
        let mut even = [0, 0];
        for i in 0..40 {
            let clean = if i % 2 == 0 {
                [1, 2, -1, -2][i / 2 % 4]
            } else {
                7
            };
            let word = if damage.contains(&i) { 100 } else { clean };
            if i >= 12 {
                assert_eq!(chain.due(), Some(i % 2));
                let expected = if i % 2 == 0 { -even[0] } else { 7 };
                assert_eq!(chain.forecast(), Some(expected), "{damage:?} at {i}");
            }
            let event = chain.push(word);
            if i % 2 == 0 {
                even = [even[1], word];
            }
            if i == 13 {
                assert_eq!(event, Event::Admitted);
                assert_eq!(chain.children()[0].due(), Some(1));
            }
            if i == 14 && !damage.contains(&i) {
                assert_eq!(chain.children()[0].event(), Event::Admitted);
            }
            if i == 20 {
                // Only a single late miss leaves the subdivision intact.
                assert_eq!(chain.children()[0].due().is_some(), damage == [18]);
            }
            if i % 2 == 0 && i >= 14 && damage != [18] {
                let strand = &chain.children()[0];
                let last = *damage.last().unwrap();
                if i == 22 && damage[0] == 14 || i == last + 8 {
                    assert_eq!(strand.event(), Event::Proposed);
                }
                if i == last + 10 {
                    assert_eq!(strand.due(), Some(1));
                    assert_ne!(strand.event(), Event::Admitted);
                }
                if i == last + 12 {
                    assert_eq!(strand.event(), Event::Admitted);
                }
            }
        }
    }
}

#[test]
fn a_return_and_a_new_rhythm_price_local_recovery_differently() {
    for changed in [false, true] {
        let mut chain = Chain::new(6, 0).unwrap();
        let mut cold = Chain::new(3, 0).unwrap();
        let mut costs = [(0, 0); 2]; // withheld, wrong
        for i in 0..40 {
            if i % 2 != 0 {
                if i >= 13 {
                    assert_eq!(chain.forecast(), Some(7));
                }
                chain.push(7);
                continue;
            }
            let word = match i {
                14 => 100,
                16.. if changed => i as i64,
                _ => [1, 2, -1, -2][i / 2 % 4],
            };
            if i >= 16 {
                for (cost, value) in costs.iter_mut().zip([chain.forecast(), cold.forecast()]) {
                    match value {
                        None => cost.0 += 1,
                        Some(v) if v != word => cost.1 += 1,
                        _ => {}
                    }
                }
                cold.push(word);
            }
            chain.push(word);
            if changed && i >= 14 {
                assert!(chain.children()[0].children().is_empty());
            }
        }
        assert_eq!(costs[1], (6, 0));
        assert_eq!(costs[0], if changed { (0, 12) } else { (0, 1) });
    }
}

fn counter(width: usize, i: usize) -> i64 {
    let position = i % width;
    [100, 900, 300, 600, 1500][position] + (i / width) as i64 * [1, 3, 2, 5, 4][position]
}

#[test]
fn only_a_fresh_round_confirms_a_spacing() {
    for changed in [false, true] {
        let mut chain = Chain::with_spacing(2, 0, 20, 5).unwrap();
        for i in 0..19 {
            chain.push(counter(5, i));
        }
        assert_eq!(chain.spacing().unwrap().missing(5), Some(1));
        assert_eq!(chain.forecast(), None);
        assert_eq!(chain.push(counter(5, 19)), Event::Proposed);
        let search = chain.spacing().unwrap();
        assert_eq!(search.leaders, [5]);
        assert_eq!((search.fits, search.comparisons), (5, 15));
        for i in 20..25 {
            let next = counter(5, i);
            assert_eq!(chain.forecast(), Some(next));
            let event = chain.push(next + i64::from(changed && i == 24));
            if i < 24 {
                assert!(matches!(event, Event::Strand { missed: false, .. }));
            } else if changed {
                assert_eq!(event, Event::Rejoined);
                assert!(chain.due().is_none());
            } else {
                assert_eq!(event, Event::Admitted);
            }
        }
    }
}

#[test]
fn repeated_words_leave_spacing_ties_even_when_the_joint_model_predicts() {
    for (pattern, leaders) in [
        (&[7][..], &[1, 2, 3, 4, 5, 6][..]),
        (&[7, -4][..], &[2, 4, 6][..]),
    ] {
        let mut chain = Chain::with_spacing(2, 0, 24, 6).unwrap();
        for &word in pattern.iter().cycle().take(60) {
            chain.push(word);
        }
        let search = chain.spacing().unwrap();
        assert_eq!(search.leaders, leaders);
        assert_eq!(search.missing(7), Some(4));
        assert_eq!(search.missing(usize::MAX), None);
        assert_eq!(chain.forecast(), Some(7));
    }
}

#[test]
fn recovering_a_spacing_requires_both_history_and_fits() {
    for (history, budget) in [(16, 5), (20, 4), (20, 5)] {
        let mut chain = Chain::with_spacing(2, 0, history, budget).unwrap();
        for width in [3, 5, 3] {
            for i in 0..90 {
                chain.push(counter(width, i));
                let search = chain.spacing().unwrap();
                assert!(search.fits <= budget && search.comparisons < history);
            }
            if width == 5 && (history < 20 || budget < 5) {
                assert_eq!(chain.forecast(), None);
                let search = chain.spacing().unwrap();
                if history < 20 {
                    assert_eq!(search.missing(width), Some(4));
                } else {
                    assert_eq!(search.deferred, Some((5, 1)));
                }
            } else {
                assert_eq!(chain.children().len(), width);
                assert_eq!(chain.forecast(), Some(counter(width, 90)));
            }
        }
    }
}

#[test]
fn a_refuted_shorter_lag_leaves_room_for_an_untested_width() {
    // Monotone, so copying two always beats copying three. But only the
    // three positions have a common order-two law. With three fits there
    // is no room to test them on any receipt that also tried width two.
    let word = |i: usize| 4 * (i / 3) as i64 + [0, 1, 3][i % 3];
    let mut chain = Chain::with_spacing(2, 0, 12, 3).unwrap();
    for i in 0..11 {
        chain.push(word(i));
    }
    assert!(chain.spacing().unwrap().fits > 0);
    assert_eq!(chain.push(word(11)), Event::Proposed);
    assert_eq!(chain.spacing().unwrap().fits, 3);
    for i in 12..15 {
        assert_eq!(chain.forecast(), Some(word(i)));
        chain.push(word(i));
    }
    assert_eq!(chain.event(), Event::Admitted);
}

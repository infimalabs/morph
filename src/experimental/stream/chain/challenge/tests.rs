use std::vec::Vec;

use super::{Chain, Challenge, Event};

fn wave(t: usize) -> i64 {
    [1, 2, -1, -2][t % 4]
}

// The even position is itself interleaved. Its trial subdivision breaks at
// 14. The joint law survives; a new law has to beat that, not silence.
fn broken() -> Chain {
    let mut root = Chain::new(6, 0).unwrap().with_challenges();
    for i in 0..=14 {
        root.push(match i {
            14 => 100,
            _ if i % 2 == 0 => wave(i / 2),
            _ => 7,
        });
    }
    assert_eq!(
        root.children()[0].challenge(),
        Some(Challenge::Collecting(0))
    );
    root
}

fn advance(root: &mut Chain, word: i64) -> Option<i64> {
    let before = root.children()[0].challenge();
    assert_eq!(root.forecast(), Some(7));
    root.push(7);
    assert_eq!(root.children()[0].challenge(), before);
    let prediction = root.forecast();
    let event = root.push(word);
    assert_eq!(
        event,
        Event::Strand {
            position: 0,
            missed: prediction != Some(word)
        }
    );
    let sibling = &root.children()[1];
    assert_eq!(sibling.forecast(), Some(7));
    assert_eq!(sibling.challenge(), None);
    assert!(sibling.breaks().is_none());
    prediction
}

#[test]
fn a_line_can_win_and_the_old_wave_can_win_back_its_position() {
    for changed in [false, true] {
        let mut competing = broken();
        let mut retained = broken();
        retained.challenges = false;
        let mut cold = Chain::new(3, 0).unwrap();
        let mut costs = [(0, 0, 0u128); 3];
        for t in 8..20 {
            let actual = if changed { (2 * t) as i64 } else { wave(t) };
            let predictions = [
                advance(&mut competing, actual),
                advance(&mut retained, actual),
                cold.forecast(),
            ];
            cold.push(actual);
            for ((silent, wrong, loss), offered) in costs.iter_mut().zip(predictions) {
                if let Some(word) = offered {
                    *wrong += i32::from(word != actual);
                    *loss += u128::from(word.abs_diff(actual));
                } else {
                    *silent += 1;
                }
            }
            if changed && t < 17 {
                assert_eq!(predictions[0], predictions[1]);
            }
            if changed && t == 16 {
                let winner = &competing.children()[0];
                assert_eq!(winner.challenge(), Some(Challenge::Replaced));
                assert!(winner.children().is_empty());
                assert_eq!(winner.forecast(), Some(34));
            }
        }
        std::println!(
            "trend {changed}, withheld/wrong/absolute loss, competing, retained, cold: {costs:?}"
        );
        assert_eq!(costs[2], (6, 0, 0));
        if !changed {
            assert_eq!(costs[0], costs[1]);
            assert_eq!(costs[0].1, 1);
            continue;
        }
        assert_eq!((costs[0].1, costs[1].1), (9, 12));
        assert!(costs[0].2 < costs[1].2);
        for t in 20..40 {
            let issued = advance(&mut competing, wave(t));
            let strand = &competing.children()[0];
            if t == 29 {
                assert_eq!(strand.challenge(), Some(Challenge::Replaced));
                assert_eq!(strand.event(), Event::Proposed);
            }
            if t >= 30 {
                assert_eq!(issued, Some(wave(t)));
            }
            if t == 31 {
                assert_eq!(strand.event(), Event::Admitted);
            }
        }
    }
}

#[test]
fn an_interrupted_challenge_never_uses_its_old_credit() {
    let mut root = broken();
    for base in [10, 40, 90] {
        for i in 0..8 {
            advance(&mut root, base + i);
        }
        let strand = &root.children()[0];
        assert_eq!(
            strand.challenge(),
            Some(Challenge::Testing {
                next: base + 8,
                checked: 2,
                ahead: true
            })
        );
        assert_eq!(advance(&mut root, 300), Some(-(base + 6)));
        assert_eq!(root.children()[0].challenge(), Some(Challenge::Rejected));
    }
    // Nonrepeating positive counts keep contradicting the sign-alternating
    // law. Only one rolling fit can run per local receipt, none on siblings.
    for i in 1..=128 {
        let word = (crate::turn::golden(i) >> 40) as i64 + 1;
        assert!(advance(&mut root, word).unwrap() < 0);
        let strand = &root.children()[0];
        assert!(strand.children().is_empty());
        let trial = strand.trial.as_ref().unwrap();
        assert!(trial.words.len() <= 6 && trial.law.len() <= 4);
    }
}

#[test]
fn unrepresentable_trend_does_not_evict_a_working_seat() {
    let mut root = broken();
    for word in i64::MAX - 5..=i64::MAX {
        advance(&mut root, word);
    }
    let strand = &root.children()[0];
    assert!(matches!(strand.challenge(), Some(Challenge::Refused(_))));
    assert_eq!(strand.forecast(), Some(-(i64::MAX - 1)));

    // Here inference succeeds, but doubling the last word would leave i64.
    let mut root = broken();
    for shift in 57..=62 {
        advance(&mut root, 1_i64 << shift);
    }
    let strand = &root.children()[0];
    assert!(matches!(strand.challenge(), Some(Challenge::Refused(_))));
    assert_eq!(strand.forecast(), Some(-(1_i64 << 61)));
}

#[test]
fn incumbent_keeps_an_exact_tie_on_the_fresh_words() {
    // A returning level can be predicted by both seats. Do not count
    // incumbent losses on the fitting window as challenger wins.
    let mut trial = super::Trial {
        words: Vec::new(),
        law: Vec::new(),
        hits: 0,
        status: Challenge::Collecting(0),
    };
    for i in 0..9 {
        trial.status = trial.score(7, i < 6, 3);
        if i == 7 {
            assert_eq!(
                trial.status,
                Challenge::Testing {
                    next: 7,
                    checked: 2,
                    ahead: false
                }
            );
        }
    }
    assert_eq!(trial.status, Challenge::Retained);
}

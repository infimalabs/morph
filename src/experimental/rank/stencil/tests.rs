use super::super::{Abstain, AfterMiss, Reader, Verdict, fits, next_word, step_up};
use std::vec;

#[test]
fn skipping_the_rank_proof_still_checks_the_entire_window() {
    let mut reader = Reader::new(vec![vec![-1, 1]], 5, 0, AfterMiss::Slide)
        .unwrap()
        .without_step_up();
    for word in [0, 0, 6, 0] {
        reader.push(word);
    }
    assert_eq!(reader.push(0), Verdict::Abstain(Abstain::Neither));
    reader.restart();
    assert_eq!(reader.push(1), Verdict::Abstain(Abstain::TooFew));
    assert_eq!(reader.push(1), Verdict::Forecast { law: 0, value: 1 });
}

#[test]
fn sliding_and_restarting_match_complete_window_rescans() {
    let words = [
        0,
        1,
        -1,
        0,
        1,
        -1,
        1,
        0,
        i64::MIN,
        i64::MIN,
        0,
        0,
        0,
        0,
        0,
        2,
    ];
    for law in [
        &[-1, 0, 0, 1][..],
        &[1, -1, -1],
        &[0, 0, 1],
        &[i64::MIN, i64::MIN, 1],
        &[i64::MAX, i64::MIN, i64::MIN, -1],
    ] {
        for error in [0, 1, u64::MAX] {
            for policy in [AfterMiss::Slide, AfterMiss::Restart] {
                let cap = law.len() + 2;
                let mut reader = Reader::new(vec![law.to_vec()], cap, error, policy).unwrap();
                reader.tick = usize::MAX - 10;
                let mut history = vec![];
                let mut expected = Verdict::Abstain(Abstain::TooFew);
                for word in words.into_iter().cycle().take(80) {
                    if policy == AfterMiss::Restart
                        && matches!(expected, Verdict::Forecast { value, .. } if word != value)
                    {
                        history.clear();
                    }
                    if history.len() == cap {
                        history.remove(0);
                    }
                    history.push(word);
                    expected = if history.len() < law.len() {
                        Verdict::Abstain(Abstain::TooFew)
                    } else {
                        match fits(law, &history, error) {
                            None => Verdict::Overflow,
                            Some(false) => step_up(&history, law.len(), error),
                            Some(true) => {
                                next_word(law, &history).map_or(Verdict::Overflow, |value| {
                                    Verdict::Forecast { law: 0, value }
                                })
                            }
                        }
                    };
                    assert_eq!(
                        reader.push(word),
                        expected,
                        "{law:?} {history:?} {policy:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn an_older_rejection_masks_overflow_only_until_it_leaves() {
    let mut reader =
        Reader::new(vec![vec![i64::MIN, i64::MIN, 1]], 4, 0, AfterMiss::Slide).unwrap();
    reader.push(0);
    reader.push(i64::MIN);
    assert_eq!(reader.push(i64::MIN), Verdict::Abstain(Abstain::Neither));
    assert_eq!(reader.push(0), Verdict::Abstain(Abstain::Neither));
    assert_eq!(reader.push(0), Verdict::Overflow);
    assert_eq!(reader.push(0), Verdict::Abstain(Abstain::Neither));
    assert_eq!(reader.push(0), Verdict::Forecast { law: 0, value: 0 });
}

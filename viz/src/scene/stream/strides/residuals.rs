//! Two levels only. The lower reader slides over misses, so the upper
//! reader can see a contiguous run of *signed* errors rather than outcomes.
use super::super::{AfterMiss, Reader, Verdict, ordered, sampled};
use super::{LEARN, ORDER, Score, rank, score, shuffle};

const START: usize = 60;
const END: usize = 120;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Issue {
    base: Option<i64>,
    correction: Option<i64>,
}

fn replay(name: &str, tape: &[Option<i64>]) -> [Issue; END] {
    let calibration = tape[..LEARN].iter().map(|x| x.unwrap()).collect::<Vec<_>>();
    let law = rank::infer(&calibration, ORDER).unwrap().law;
    assert_eq!(law, [1, -1, 1]);
    let fresh = || Reader::new(vec![law.clone()], LEARN, 2, AfterMiss::Slide).unwrap();
    let mut parent = fresh();
    let mut child = ordered::fresh();
    let mut base: Option<i64> = None;
    let mut issues = [Issue::default(); END];
    let mut scores = [Score::default(); 3];
    let mut loss = [0; 2];
    for t in LEARN..END {
        let correction = base.and(child.pending).map(|(_, value)| value);
        let corrected = base.map(|p| p + correction.unwrap_or(0));
        issues[t] = Issue { base, correction };
        let Some(word) = tape[t] else {
            parent = fresh();
            child = ordered::fresh();
            base = None;
            continue;
        };
        let residual = base.map(|value| word - value);
        if t >= START {
            for (i, prediction) in [base, corrected].into_iter().enumerate() {
                scores[i].add(score(prediction, word));
                if let Some(value) = prediction {
                    loss[i] += value.abs_diff(word);
                }
            }
            if let Some(error) = residual {
                scores[2].add(score(correction, error));
            }
        }
        if let Some(error) = residual {
            child.push(error);
        } else if !child.words().is_empty() {
            child = ordered::fresh();
        }
        base = match parent.push(word) {
            Verdict::Forecast { value, .. } | Verdict::StepDown { value, .. } => Some(value),
            _ => None,
        };
    }
    println!(
        "{name}: parent, combined, child on issued ticks {scores:?}; absolute errors {loss:?}; child laws {:?}",
        &child.laws[child.given..]
    );
    issues
}

#[test]
fn signed_errors_recover_a_second_rhythm() {
    let period = sampled::rounded_turn();
    let clean: Vec<_> = period.iter().copied().cycle().take(END).map(Some).collect();
    let mut offsets: Vec<i64> = [2, 1, 0, -1, -2].repeat((END - LEARN) / 5);
    let add = |offsets: &[i64]| {
        let mut tape = clean.clone();
        for (word, &offset) in tape[LEARN..].iter_mut().zip(offsets) {
            *word.as_mut().unwrap() += offset;
        }
        tape
    };
    let mut dirty = add(&offsets);
    let issued = replay("periodic", &dirty);
    for t in START..END {
        let issue = &issued[t];
        let expected = dirty[t - 1].unwrap() - dirty[t - 2].unwrap();
        assert_eq!(issue.base, Some(expected));
        assert_eq!(issue.correction, Some([3, -3, 1, 0, -1][(t - LEARN) % 5]));
        assert_eq!(expected + issue.correction.unwrap(), dirty[t].unwrap());
    }
    let plain = replay("clean", &clean);
    for t in START..END {
        assert_eq!(plain[t].base, clean[t]);
        assert_eq!(plain[t].correction, None);
    }
    // The first stale correction makes a one-count miss two counts.
    let mut cleared = dirty.clone();
    cleared[START..].copy_from_slice(&clean[START..]);
    let stale = replay("removed", &cleared);
    assert_eq!(stale[..=START], issued[..=START]);
    assert_eq!(clean[START].unwrap() - stale[START].base.unwrap(), 1);
    shuffle(&mut offsets[START - LEARN..], &mut 1);
    let mixed = add(&offsets);
    let predictions = replay("permuted", &mixed);
    let changed = mixed.iter().zip(&dirty).position(|(a, b)| a != b).unwrap();
    assert_eq!(predictions[..=changed], issued[..=changed]);
    assert!(predictions[changed].correction.is_some());

    // Keep the fitted parent law, not either reader's observations. The
    // next three receipts cannot supply errors; the next twenty must teach
    // the correction again. Compare at original ticks, not compacted ones.
    let gap = 90;
    dirty[gap] = None;
    let broken = replay("gap", &dirty);
    assert_eq!(broken[..=gap], issued[..=gap]);
    let restart = gap + 4;
    assert!(broken[gap + 1..restart].iter().all(|p| p.base.is_none()));
    let ready = restart + LEARN;
    assert!(
        broken[gap + 1..ready]
            .iter()
            .all(|p| p.correction.is_none())
    );
    assert_eq!(broken[ready..], issued[ready..]);
}

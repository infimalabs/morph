//! A second forecast, scored against the same receipts as the unaltered chain.
use super::{Chain, ORDER, month_lengths};
use morph::experimental::stream::Growing;

#[derive(Debug, PartialEq)]
struct Call {
    made: usize,
    due: usize,
    delta: i64,
}

#[derive(Default, Debug)]
struct Score {
    scored: usize,
    wrong: usize,
    corrected_wrong: usize,
    spurious: usize,
    settled: Vec<Call>,
}

fn replay(words: &[i64]) -> Score {
    let mut base = Chain::with_local_order(ORDER, 0).unwrap();
    let mut gaps = Growing::with_bounds(2 * ORDER + 1, 0, 0).unwrap();
    let mut changes = Growing::with_bounds(2 * ORDER + 1, 0, 0).unwrap();
    let mut score = Score::default();
    let mut previous = None;
    let mut pending: Option<Call> = None;
    for (tick, &word) in words.iter().enumerate() {
        let forecast = base.forecast();
        let due = pending.as_ref().is_some_and(|call| call.due == tick);
        let delta = if due {
            let call = pending.take().unwrap();
            assert!(call.made < tick && forecast.is_some());
            let delta = call.delta;
            score.settled.push(call);
            delta
        } else {
            0
        };
        base.push(word);
        let Some(expected) = forecast else { continue };
        score.scored += 1;
        score.wrong += usize::from(expected != word);
        score.corrected_wrong += usize::from(expected + delta != word);
        score.spurious += usize::from(due && expected == word);

        // A successful correction is still a miss for the original reader.
        // Even an early miss cannot cancel an already announced correction.
        if expected != word {
            changes.push(word - expected);
            if let Some(last) = previous.replace(tick) {
                gaps.push((tick - last) as i64);
            }
            if pending.is_none()
                && let Some(gap) = gaps.forecast().filter(|&gap| gap > 0)
                && let Some(delta) = changes.forecast().filter(|&delta| delta != 0)
            {
                pending = Some(Call {
                    made: tick,
                    due: tick + gap as usize,
                    delta,
                });
            }
        }
    }
    score
}

#[test]
fn century_exceptions_are_forecast_before_the_month_arrives() {
    let score = replay(&month_lengths(1600..4800));
    println!("civil: {score:?}");
    assert_eq!(
        (score.wrong, score.corrected_wrong, score.spurious),
        (24, 8, 0)
    );
    let mut last = 2600;
    for (call, year) in score
        .settled
        .iter()
        .zip((2700..4800).step_by(100).filter(|y| y % 400 != 0))
    {
        assert_eq!(
            *call,
            Call {
                made: (last - 1600) * 12 + 1,
                due: (year - 1600) * 12 + 1,
                delta: -1
            }
        );
        last = year;
    }
    assert_eq!(last, 4700);
}

#[test]
fn an_early_or_absent_exception_still_costs_the_announced_correction() {
    let mut tape: Vec<_> = [11, 23, 7, 17, 31].into_iter().cycle().take(621).collect();
    for (tick, amount) in (200..600).step_by(40).zip([7, -3].into_iter().cycle()) {
        tape[tick] += amount;
    }
    let missing = replay(&tape);
    println!("omitted: {missing:?}");
    assert_eq!(
        missing.settled.last(),
        Some(&Call {
            made: 560,
            due: 600,
            delta: 7
        })
    );
    // End the tape here: no later miss can prompt a delayed charge.
    let through_due = replay(&tape[..=600]);
    assert_eq!(through_due.spurious, 1);
    assert_eq!(replay(&tape[..600]).spurious, 0);
    assert_eq!(missing.settled, through_due.settled);
    for (name, start, end, amount, counts) in [
        ("clean", 600, 600, 7, (11, 5, 0)),
        ("missing", 600, 600, 0, (10, 6, 1)),
        ("early", 595, 595, 7, (11, 7, 1)),
        ("late", 605, 605, 7, (11, 7, 1)),
        ("wrong sign", 600, 600, -7, (11, 6, 0)),
        ("level change", 575, 620, 7, (12, 8, 1)),
    ] {
        let mut control = tape.clone();
        for i in (start..=end).step_by(5) {
            control[i] += amount;
        }
        let score = replay(&control);
        println!(
            "{name}: {} scored, {} vs {} wrong, {} spurious",
            score.scored, score.wrong, score.corrected_wrong, score.spurious
        );
        assert_eq!(score.settled, missing.settled, "{name}");
        assert_eq!(score.scored, missing.scored);
        assert_eq!(
            (score.wrong, score.corrected_wrong, score.spurious),
            counts,
            "{name}"
        );
    }
}

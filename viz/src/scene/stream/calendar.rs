//! Exact month lengths and first weekdays from the civil calendar.
use morph::experimental::stream::{Chain, Decision, Event, Reader};

mod exceptions;

/// The largest order the library's readers accept.
const ORDER: usize = 12;

fn leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn month_lengths(years: std::ops::Range<i64>) -> Vec<i64> {
    years
        .flat_map(|year| {
            (0..12).map(move |month| match month {
                1 => 28 + i64::from(leap(year)),
                3 | 5 | 8 | 10 => 30,
                _ => 31,
            })
        })
        .collect()
}

/// Every positional miss as (tick, position).
fn misses(chain: &mut Chain, feed: &[i64]) -> Vec<(usize, usize)> {
    let mut misses = Vec::new();
    for (tick, &word) in feed.iter().enumerate() {
        if let Event::Strand {
            position,
            missed: true,
        } = chain.push(word)
        {
            misses.push((tick, position));
        }
    }
    misses
}

fn spacings(misses: &[(usize, usize)]) -> Vec<i64> {
    misses
        .windows(2)
        .map(|p| (p[1].0 - p[0].0) as i64)
        .collect()
}

fn forecasts(chain: &Chain) -> Vec<i64> {
    let mut forecasts: Vec<i64> = chain
        .children()
        .iter()
        .map(|child| child.forecast().unwrap())
        .collect();
    forecasts.sort_unstable();
    forecasts
}

#[test]
fn month_lengths_read_as_months_then_leap_years_then_centuries() {
    // From 1600, a leap century, for 3200 years.
    let feed = month_lengths(1600..4800);
    let mut local = Chain::with_local_order(ORDER, 0).unwrap();
    let breaks = misses(&mut local, &feed);
    assert_eq!(local.children().len(), 12);
    let february = (local.due().unwrap() + 1) % 12;
    let strand = &local.children()[february];
    assert_eq!(strand.strand_law(), Some([-1, 0, 0, 0, 1].as_slice()));
    assert_eq!(forecasts(strand), [28, 28, 28, 29]);
    let skipped: Vec<_> = (1700..4800)
        .step_by(100)
        .filter(|y| y % 400 != 0)
        .map(|y| ((y - 1600) * 12 + 1, february))
        .collect();
    assert_eq!(breaks.len(), 24);
    assert_eq!(breaks, skipped);
    let gaps = spacings(&breaks);
    assert_eq!(gaps[..3], [1200, 1200, 2400]);
    let law = morph::experimental::rank::infer(&gaps, gaps.len() / 2).unwrap();
    assert_eq!(law.law, [-1, 0, 0, 1]);

    // Control: the lower-latency reader still shares one order budget.
    let mut months = Chain::new(ORDER, 0).unwrap();
    let missed = misses(&mut months, &feed);
    // Twelve strands, one per month; only February's ever misses.
    assert_eq!(
        forecasts(&months),
        [28, 30, 30, 30, 30, 31, 31, 31, 31, 31, 31, 31]
    );
    assert!(missed.iter().all(|&(tick, _)| tick % 12 == 1));
    // February's strand has order one, so it reseats on each leap day and
    // again on the next year's 28: a break 12 months after another, then 36.
    let leap_years = spacings(&missed);
    assert_eq!(leap_years[..4], [12, 36, 12, 36]);
    // The same reader, fed those spacings, reads the four-year cycle as two
    // strands; a common century year shows as one 84 among the 36s.
    let mut years = Chain::new(ORDER, 0).unwrap();
    let broken = misses(&mut years, &leap_years);
    assert_eq!(forecasts(&years), [12, 36]);
    assert_eq!(broken.len(), 2 * 24, "two breaks per common century year");
    // Its own breaks follow 1700, 1800 and 1900 without 2000: 46 + 2
    // spacings a century, 96 + 2 across a leap century, law x^6 - 1.
    assert_eq!(spacings(&broken)[..6], [2, 46, 2, 46, 2, 96]);
    let centuries = years.breaks().and_then(Reader::split).unwrap();
    assert_eq!(centuries.law(), [-1, 0, 0, 0, 0, 0, 1]);

    // Replay every residue of the discovered split as a fresh root. Only
    // the checks below use the calendar labels, not the routing or fitting.
    let width = months.children().len();
    let mut split = Vec::new();
    for offset in 0..width {
        let mut strand = Chain::new(ORDER, 0).unwrap();
        let mut errors = Vec::new();
        for (i, &word) in feed[offset..].iter().step_by(width).enumerate() {
            if let Some(prediction) = strand.forecast().filter(|&v| v != word) {
                errors.push((1600 + i, prediction, word));
            }
            strand.push(word);
        }
        if let Some(reader) = strand.scalar() {
            assert_eq!(strand.event(), Event::Scalar(Decision::Joint));
            assert_eq!(reader.forecast(), Some(feed[offset]));
            assert!(errors.is_empty());
        } else {
            split.push(offset);
            assert_eq!(forecasts(&strand), [28, 28, 28, 29]);
            // The omitted leap day resets just its phase. Four years
            // later that phase misses once more, restoring the 29.
            let expected: Vec<_> = (1700..4800)
                .step_by(100)
                .filter(|year| year % 400 != 0)
                .flat_map(|year| [(year, 29, 28), (year + 4, 28, 29)])
                .collect();
            assert_eq!(errors, expected);
            assert_eq!(
                strand.breaks().unwrap().split().unwrap().law(),
                centuries.law()
            );
        }
    }
    assert_eq!(split, [1]);
}

#[test]
fn the_weekday_a_month_starts_on_fits_no_law_within_the_order_ceiling() {
    // 1600-01-01 was a Saturday, 6 counting from Sunday.
    let mut starts = month_lengths(1600..2000);
    let mut weekday = 6;
    let mut chain = Chain::new(ORDER, 0).unwrap();
    for word in &mut starts {
        let len = *word;
        *word = weekday;
        let event = chain.push(weekday);
        assert!(matches!(event, Event::Scalar(Decision::Learning(_))));
        weekday = (weekday + len) % 7;
    }
    assert_eq!(weekday, 6);

    // Equal 866-word states have unequal successors at March 1672 and
    // March 1700. No fixed recurrence of order <= 866 can produce both.
    let later = &starts[28 * 12..];
    let march = 72 * 12 + 2;
    assert_eq!(starts[..march], later[..march]);
    assert_ne!(starts[march], later[march]);
}

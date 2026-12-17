//! Opt-in fixed-window counts only. No trace parser or scheduler connection.
use super::{Desk, HORIZONS, RULES, served};
use morph::turn::golden;
use std::io::BufRead;

const SLOTS: u64 = 8;
type Row = [u64; 3];

fn parse(input: impl BufRead) -> Result<Vec<Option<Row>>, String> {
    let mut bins = Vec::new();
    for line in input.lines() {
        let tick = bins.len();
        let line = line.map_err(|_| format!("unreadable window {tick}"))?;
        let mut fields = line.split_ascii_whitespace();
        if fields.next().and_then(|s| s.parse().ok()) != Some(tick) {
            return Err(format!(
                "expected window {tick}, mark gaps explicitly with -"
            ));
        }
        let bad = || format!("window {tick}: expected three nonnegative i64 counts or -");
        let first = fields.next().ok_or_else(bad)?;
        let row = if first == "-" {
            None
        } else {
            let mut row = [0; 3];
            let mut cells = std::iter::once(first).chain(&mut fields);
            for n in &mut row {
                *n = cells
                    .next()
                    .and_then(|s| s.parse().ok())
                    .filter(|&x| x <= i64::MAX as u64)
                    .ok_or_else(bad)?;
            }
            Some(row)
        };
        if fields.next().is_some() {
            return Err(bad());
        }
        bins.push(row);
    }
    if bins.is_empty() {
        return Err("expected a window table".into());
    }
    Ok(bins)
}

#[derive(Default, Debug, PartialEq)]
struct Totals {
    observed: usize,
    quiet: usize,
    bursts: usize,
    calls: u128,
    useful: [u128; 4],
    in_bursts: [u128; 4],
}

fn score<'a>(bins: impl Iterator<Item = Option<&'a Row>>) -> Totals {
    let mut totals = Totals::default();
    let mut run = None;
    for bin in bins {
        let Some(row) = bin else {
            run = None;
            continue;
        };
        let desks = run.get_or_insert_with(|| RULES.map(|rule| Desk::new(rule, 3, HORIZONS[0])));
        let units = desks.each_ref().map(|desk| desk.issue(SLOTS));
        let calls = row.iter().copied().map(u128::from).sum::<u128>();
        let best = calls.min(SLOTS.into());
        let [equal, last, forecast] = units.each_ref().map(|u| u128::from(served(u, row)));
        let burst = calls > SLOTS.into();
        totals.observed += 1;
        totals.calls += calls;
        totals.quiet += usize::from(calls == 0);
        totals.bursts += usize::from(burst);
        for (i, n) in [equal, last, forecast, best].into_iter().enumerate() {
            totals.useful[i] += n;
            if burst {
                totals.in_bursts[i] += n;
            }
        }
        for desk in desks {
            desk.receive(row);
        }
    }
    totals
}

fn shuffled(bins: &[Option<Row>]) -> impl Iterator<Item = Option<&Row>> {
    let mut keyed: Vec<_> = (0..)
        .zip(bins)
        .filter_map(|(i, b)| Some((golden(i), b.as_ref()?)))
        .collect();
    keyed.sort_unstable();
    let mut rows = keyed.into_iter().map(|(_, row)| row);
    bins.iter()
        .map(move |b| b.as_ref().and_then(|_| rows.next()))
}

pub(super) fn run(input: impl BufRead) -> Result<(), String> {
    let bins = parse(input)?;
    println!("{SLOTS} slots per observed window; useful slots [Equal, Last, Forecast, oracle]");
    for (label, t) in [
        ("As read", score(bins.iter().map(Option::as_ref))),
        ("Shuffled", score(shuffled(&bins))),
    ] {
        println!(
            "{label}: {} observed, {} missing, {} quiet, {} calls: {:?}; {} bursts: {:?}",
            t.observed,
            bins.len() - t.observed,
            t.quiet,
            t.calls,
            t.useful,
            t.bursts,
            t.in_bursts
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gap_restarts_instead_of_training_on_zero() {
        let bins = parse(&b"0 9 0 0\n1 9 0 0\n2 -\n3 9 0 0\n4 0 0 0\n"[..]).unwrap();
        let t = score(bins.iter().map(Option::as_ref));
        assert_eq!((t.observed, t.quiet, t.bursts, t.calls), (4, 1, 3, 27));
        assert_eq!(t.useful, [9, 14, 14, 24]);
        assert_eq!(t.in_bursts, t.useful);
        assert_eq!(shuffled(&bins).nth(2), Some(None));
        assert_eq!(score(shuffled(&bins)).calls, t.calls);
    }

    #[test]
    fn the_clock_and_all_counts_are_required() {
        for text in [
            "",
            "1 1 2 3",
            "0 -\n0 -",
            "0 -\n2 -",
            "0 - 0",
            "0 1 2",
            "0 0 0 0 1",
            "0 1 -1 1",
            "0 9223372036854775808 0 0",
            "0 1 2 name",
        ] {
            assert!(parse(text.as_bytes()).is_err());
        }
        let wide =
            parse(&b"0 9223372036854775807 9223372036854775807 9223372036854775807"[..]).unwrap();
        assert_eq!(
            score(wide.iter().map(Option::as_ref)).calls,
            3 * i64::MAX as u128
        );
    }

    #[test]
    fn a_break_in_alternation_favours_last_over_the_learned_copy() {
        let a = [10, 0, 0];
        let b = [0, 10, 0];
        let broken = score([&a, &b, &a, &a].into_iter().map(Some));
        let kept = score([&a, &b, &a, &b].into_iter().map(Some));
        assert_eq!(broken.useful, [11, 11, 3, 32]);
        assert_eq!(kept.useful, [10, 3, 11, 32]);
    }
}

//! The sign of each consecutive sweep read as a feed of its own, scored
//! against persistence on the same receipts.
use super::super::{Settings, Stream, parse_laws, rennes::recording};
use super::{sample, sweep};

/// One unbroken run of sweeps: a reader as on each channel but without the
/// constant law, the previous sign, and the reader's scores in this run.
struct Run {
    stream: Stream,
    last: Option<i64>,
    reader: [usize; 3],
}

#[derive(Debug, Default, PartialEq)]
struct Scores {
    /// Right, wrong and withheld, each scored before its sign.
    reader: [usize; 3],
    persistence: [usize; 3],
    /// The reader's scores on zero signs alone.
    zeros: [usize; 3],
    /// Signs the reader and persistence both got right.
    shared: usize,
    /// Negative, zero and positive sweeps.
    signs: [usize; 3],
    /// Per run: laws the reader learned, and its scores.
    learned: Vec<Vec<Vec<i64>>>,
    runs: Vec<[usize; 3]>,
}

impl Scores {
    fn end(&mut self, run: Option<Run>) {
        if let Some(run) = run {
            let stream = run.stream;
            self.learned.push(stream.laws[stream.given..].to_vec());
            self.runs.push(run.reader);
        }
    }
}

fn score(rows: impl IntoIterator<Item = Option<[i64; 3]>>) -> Scores {
    let mut scores = Scores::default();
    let mut previous = None;
    let mut run = None;
    for row in rows {
        let Some(new) = row else {
            // Both levels break here: no sweep spans the missing row, and
            // neither forecaster carries a sign or a law past it.
            previous = None;
            scores.end(run.take());
            continue;
        };
        let Some(old) = previous.replace(new) else {
            continue;
        };
        let sign = sweep(old, new).signum() as i64;
        let run = run.get_or_insert_with(|| Run {
            stream: Stream::new(
                &Settings {
                    laws: parse_laws("1 0 1"),
                    ..Settings::default()
                },
                &[1.0],
                1,
            )
            .unwrap(),
            last: None,
            reader: [0; 3],
        });
        let judge = |issued: Option<i64>| match issued {
            Some(value) if value == sign => 0,
            Some(_) => 1,
            None => 2,
        };
        let said = judge(run.stream.pending.map(|(_, value)| value));
        let held = judge(run.last);
        run.reader[said] += 1;
        scores.reader[said] += 1;
        scores.persistence[held] += 1;
        scores.shared += usize::from(said == 0 && held == 0);
        scores.signs[(sign + 1) as usize] += 1;
        if sign == 0 {
            scores.zeros[said] += 1;
        }
        run.stream.push(sign);
        run.last = Some(sign);
    }
    scores.end(run);
    scores
}

/// Where row `t`'s channels go.
type Order = fn(usize, [i64; 3]) -> [i64; 3];

/// B and C exchanged on the last two rows in every four.
fn two_in_four(t: usize, [a, b, c]: [i64; 3]) -> [i64; 3] {
    if t % 4 < 2 { [a, b, c] } else { [a, c, b] }
}

#[test]
fn a_changing_order_recurs_where_persistence_misses_and_a_gap_restarts_it() {
    // On the six-tick wave the signs then repeat every twelve rows, zeros
    // included. Row 71 is missing, so the rows after it repeat those before.
    let rows = (0..143).map(|t| (t != 71).then(|| two_in_four(t, sample(t))));
    let scores = score(rows);
    println!("{scores:?}");
    assert_eq!(scores.signs, [56, 24, 60]);
    // The quarter turn, given, misses once a run; x^6 + 1 is learned.
    assert_eq!(scores.reader, [100, 2, 38]);
    assert_eq!(scores.persistence, [44, 94, 2]);
    assert_eq!(scores.shared, 32);
    // Each run learns the same law and scores the same, so neither crossed
    // the gap; zero signs are forecast like the others.
    assert_eq!(scores.learned, [[[1, 0, 0, 0, 0, 0, 1]]; 2]);
    assert_eq!(scores.runs, [[50, 1, 19]; 2]);
    assert_eq!(scores.zeros, [16, 0, 8]);
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn rennes_sweep_signs() {
    let rows = recording();
    let controls: [(&str, Order); 4] = [
        ("in order", |_, row| row),
        ("B and C exchanged", |_, [a, b, c]| [a, c, b]),
        ("B and C exchanged two rows in four", two_in_four),
        ("ports cycled every row", |t, [a, b, c]| {
            [[a, b, c], [b, c, a], [c, a, b]][t % 3]
        }),
    ];
    let [in_order, exchanged, changing, cycled] = controls.map(|(name, order)| {
        let ordered = rows.iter().enumerate().map(|(t, &row)| {
            let moved = order(t, row);
            // Every control keeps each row's values, so any reader of a
            // row's sum sees the same feed.
            assert_eq!(moved.iter().sum::<i64>(), row.iter().sum::<i64>());
            Some(moved)
        });
        let scores = score(ordered);
        println!("{name}: {scores:?}");
        scores
    });
    // The reader learns the constant after 20 signs; persistence already
    // gets every sign it gets right.
    assert_eq!(in_order.signs, [0, 0, 4999]);
    assert_eq!(in_order.learned, [[[-1, 1]]]);
    assert_eq!(in_order.reader, [4979, 0, 20]);
    assert_eq!(in_order.persistence, [4998, 0, 1]);
    assert_eq!(in_order.shared, 4979);
    // An exchange reverses every sign and changes no score. Cycling the
    // ports every row reads exactly as the exchange.
    assert_eq!(exchanged.signs, [4999, 0, 0]);
    assert_eq!(
        (exchanged.reader, exchanged.persistence, exchanged.shared),
        (in_order.reader, in_order.persistence, in_order.shared)
    );
    assert_eq!(cycled, exchanged);
    // Two rows in four: the given quarter turn forecasts what persistence
    // misses half the time, and nothing is learned.
    assert_eq!(changing.signs, [2500, 0, 2499]);
    assert_eq!(changing.learned, [Vec::<Vec<i64>>::new()]);
    assert_eq!(changing.reader, [4966, 10, 23]);
    assert_eq!(changing.persistence, [2499, 2499, 1]);
    assert_eq!(changing.shared, 2483);
}

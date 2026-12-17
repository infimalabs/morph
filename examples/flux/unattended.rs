//! The throttle left unattended: one screen for one stream of job counts.

use super::ranking::{case, least, tally};
use super::throttle::{LOOKS, START, STATIONS, look};
use crate::{DAY, HORIZON, MOVES, WARM, Week, percent};

/// The alternatives billed beside the throttle, in column order.
const OTHERS: [&str; 3] = ["start held", "best station", "shortest lookback"];

/// One warm-up and price: the throttle's bill, then each alternative's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Row {
    warm: u64,
    moving: u64,
    /// Spare workers of the station that cost least, known only afterwards.
    best: u64,
    bills: [u128; 4],
    /// Pool updates shared by all prices at this warm-up, then additional updates at this price.
    updates: [usize; 2],
}

impl Row {
    /// The least of the alternatives' bills.
    fn rival(&self) -> u128 {
        self.bills[1..].iter().copied().min().unwrap_or(0)
    }

    /// The throttle's bill less that.
    fn over(&self) -> i128 {
        self.bills[0] as i128 - self.rival() as i128
    }
}

/// What the stream left the throttle to decide.
#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    /// The stream ends before day two begins.
    Short,
    /// Every alternative bills the same in every combination.
    Alike,
    /// The row in which the throttle stood worst against the least
    /// alternative, as a share of that alternative; the first on a tie.
    Worst(usize),
}

/// Every combination of warm-up and price, replayed.
fn rows(jobs: &[u64]) -> Vec<Row> {
    let replay = |warm: u64| {
        let week = Week::new(warm, jobs, &[]);
        let shared = week.bands.iter().map(|band| band.line.len()).sum();
        MOVES.map(|moving| {
            let case = case(&week, moving);
            let (best, least) = least(case.stations);
            Row {
                warm,
                moving,
                best: STATIONS[best],
                bills: [case.chosen, case.stations[START], least, case.rules[0]],
                updates: [shared, case.updates],
            }
        })
    };
    std::thread::scope(|scope| {
        let runs = WARM.map(|warm| scope.spawn(move || replay(warm)));
        let done = runs
            .into_iter()
            .flat_map(|run| run.join().expect("a week replayed"));
        done.collect()
    })
}

fn verdict(minutes: usize, rows: &[Row]) -> Verdict {
    if minutes <= DAY {
        return Verdict::Short;
    }
    if rows.iter().all(|row| row.bills == [row.bills[0]; 4]) {
        return Verdict::Alike;
    }
    // a/b > c/d on whole numbers, with nothing over nothing the least.
    let worse = |a: &Row, b: &Row| {
        let (left, right) = (a.over() * b.rival() as i128, b.over() * a.rival() as i128);
        left > right
    };
    let worst = (1..rows.len()).fold(0, |worst, at| {
        if worse(&rows[at], &rows[worst]) {
            at
        } else {
            worst
        }
    });
    Verdict::Worst(worst)
}

/// One whole number of jobs a line, one line a minute. Lines that begin
/// with `#` are skipped.
pub(crate) fn parse(text: &str) -> Result<Vec<u64>, String> {
    let lines = text.lines().enumerate();
    let counts = lines.filter(|(_, line)| !line.starts_with('#'));
    let count = |(at, line): (usize, &str)| {
        let jobs = line.trim().parse::<u64>();
        jobs.map_err(|_| format!("line {}: {line:?} is not a whole number of jobs", at + 1))
    };
    counts.map(count).collect()
}

fn listed<T: std::fmt::Display>(values: impl IntoIterator<Item = T>) -> String {
    let words: Vec<String> = values.into_iter().map(|value| value.to_string()).collect();
    words.join(" ")
}

pub(crate) fn print(name: &str, jobs: &[u64]) {
    let total: u128 = jobs.iter().map(|&jobs| u128::from(jobs)).sum();
    println!(
        "The throttle left unattended

Input: {name}, {total} jobs in {} minutes, one pool.
A worker finishes one job a minute. The pool keeps enough workers to clear the jobs
waiting in {HORIZON} minutes, and a band of spare workers above that. The throttle moves
the band among {} stations. It holds {} spare through day one. From then on, each
day, it follows the every-minute rule whose shadow pool cost least on the days
before.

A bill is workers paid plus jobs left waiting plus workers started or stopped at the
price, from day 2 until no job is left. Beside the throttle:
  start held         the starting station, never moved
  best station       the one station that cost least, known only afterwards
  shortest lookback  the rule that re-decides every minute on the last minute alone",
        jobs.len(),
        STATIONS.len(),
        STATIONS[START]
    );
    let rows = if jobs.len() > DAY {
        rows(jobs)
    } else {
        Vec::new()
    };
    match verdict(jobs.len(), &rows) {
        Verdict::Short => println!(
            "
Nothing to decide: the stream ends before day 2 begins, and the throttle holds its
starting station through day one."
        ),
        Verdict::Alike => {
            print_rows(&rows);
            println!("Nothing to decide: every alternative bills the same in every combination.");
        }
        Verdict::Worst(at) => {
            print_rows(&rows);
            let row = &rows[at];
            println!(
                "Worst for the throttle: ready in {}, price {}: {:+} ({:+.2}%) against the least alternative.",
                row.warm,
                row.moving,
                row.over(),
                percent(row.over(), row.rival())
            );
        }
    }
    if !rows.is_empty() {
        println!(
            "Nominal online bookkeeping: {} station pools and {LOOKS} shadow pools beside the acting pool;
{} shadow pool-minutes over the input per combination, excluded from the bills.
Actual replay updates including drain (not CPU time); shared column counted once per warm-up:
ready | shared | additional at each move price {}",
            STATIONS.len(),
            (STATIONS.len() + LOOKS) * jobs.len(),
            listed(MOVES)
        );
        for group in rows.chunks_exact(MOVES.len()) {
            print!("{:5} | {:6} |", group[0].warm, group[0].updates[0]);
            for row in group {
                print!(" {:6}", row.updates[1]);
            }
            println!();
        }
        println!(
            "Each bill ends when the input and queue are empty; final worker retirement is not charged."
        );
    }
    println!(
        "
Policy numbers the caller sets: 0. Host facts are not inferred from counts.
Fixed by hand inside: stations of {} spare workers; start at {}; lookbacks of
{} minutes; one pick a day; horizon {HORIZON} minutes.
Facts about the caller's system, shown as a grid and not asked for: a new worker is
ready in {} minutes; one worker started or stopped is priced at {} worker-minutes.",
        listed(STATIONS),
        STATIONS[START],
        listed((0..LOOKS).map(look)),
        listed(WARM),
        listed(MOVES)
    );
}

fn print_rows(rows: &[Row]) {
    println!(
        "
ready price | throttle | start held   best station   shortest lookback | against the least"
    );
    for row in rows {
        println!(
            "{:5} {:5} | {:8} | {:10}   {:2} {:9}   {:17} | {:+8} {:+6.2}%",
            row.warm,
            row.moving,
            row.bills[0],
            row.bills[1],
            row.best,
            row.bills[2],
            row.bills[3],
            row.over(),
            percent(row.over(), row.rival())
        );
    }
    let sums: [u128; 4] = std::array::from_fn(|at| rows.iter().map(|row| row.bills[at]).sum());
    println!(
        "     summed | {:8} | {:10}      {:9}   {:17} |",
        sums[0], sums[1], sums[2], sums[3]
    );
    for (name, at) in OTHERS.iter().zip(1..) {
        let pairs = rows.iter().map(|row| (row.bills[0], row.bills[at]));
        let [less, same, more] = tally(pairs);
        let apart = sums[0] as i128 - sums[at] as i128;
        println!(
            "throttle against {name}: less in {less}, the same in {same}, more in {more} of {}; summed {apart:+} ({:+.2}%)",
            rows.len(),
            percent(apart, sums[at])
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_stream_and_one_shorter_than_a_day_leave_nothing_to_decide() {
        assert_eq!(verdict(0, &[]), Verdict::Short);
        assert_eq!(verdict(DAY, &[]), Verdict::Short);
        // Printing either replays nothing and does not fail.
        print("nothing", &[]);
        print("an hour", &[3; 60]);
    }

    #[test]
    fn rows_that_bill_alike_leave_nothing_to_decide() {
        let row = Row {
            warm: 0,
            moving: 0,
            best: 7,
            bills: [5; 4],
            updates: [0; 2],
        };
        assert_eq!(verdict(DAY + 1, &[row, row]), Verdict::Alike);
    }

    #[test]
    fn the_worst_row_is_the_largest_share_over_its_least_alternative() {
        let row = |bills| Row {
            warm: 0,
            moving: 0,
            best: 7,
            bills,
            updates: [0; 2],
        };
        // 2 over 100, 3 over 100 and 3 over 200: the second is the largest share.
        let rows = [
            row([102, 100, 300, 300]),
            row([103, 300, 100, 300]),
            row([203, 300, 300, 200]),
        ];
        assert_eq!(verdict(DAY + 1, &rows), Verdict::Worst(1));
        // A throttle under every alternative everywhere: the least saving is the worst.
        let under = [row([90, 100, 100, 100]), row([99, 100, 100, 100])];
        assert_eq!(verdict(DAY + 1, &under), Verdict::Worst(1));
    }

    #[test]
    fn last_job_charges_the_drain_once_per_simulated_pool() {
        // No worker exists before the last arrival. Exactly one job then waits for warm-up.
        let mut jobs = vec![0; DAY + 1];
        jobs[DAY] = 1;
        for row in rows(&jobs) {
            let ticks = jobs.len() + row.warm as usize;
            // 18 station histories per warm-up. Per price: 6 shadows, 2 choosers,
            // 6 fixed lookbacks, and 5 fixed stations.
            assert_eq!(row.updates, [18 * ticks, 19 * ticks]);
        }
    }

    #[test]
    fn on_a_constant_stream_the_throttle_bills_what_the_shortest_lookback_does() {
        let rows = rows(&[20; 3 * DAY]);
        assert_eq!(rows.len(), WARM.len() * MOVES.len());
        // Nothing tells the rules apart, so following any of them is the same.
        assert!(rows.iter().all(|row| row.bills[0] == row.bills[3]));
        // It is not free: where a worker is ready at once the starting
        // station held costs less, and summed the throttle costs less.
        let more = rows.iter().filter(|row| row.bills[0] > row.bills[1]);
        assert!(more.clone().count() > 0 && more.clone().all(|row| row.warm == 0));
        let sum = |at: usize| rows.iter().map(|row| row.bills[at]).sum::<u128>();
        assert!(sum(0) < sum(1));
        assert!(matches!(verdict(3 * DAY, &rows), Verdict::Worst(_)));
    }

    #[test]
    fn a_line_that_is_not_a_whole_number_is_named() {
        assert_eq!(parse("3\n# note\n 4 \n0\n"), Ok(vec![3, 4, 0]));
        assert_eq!(parse(""), Ok(vec![]));
        let wrong = parse("3\n2.5\n");
        assert_eq!(
            wrong,
            Err("line 2: \"2.5\" is not a whole number of jobs".to_string())
        );
        assert!(parse("7\n-1\n").is_err());
    }
}

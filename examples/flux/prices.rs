//! The recommended governor told what its caller pays, beside the same
//! governor told nothing, both billed at those prices.
use super::kept::{RECOMMENDED, RMS_SPAN as SPAN, arm};
use super::live::queued_starts;
use super::live_facts::{gap, sized_on};
use super::live_rule::{Changes, Law, Prices, backlog, due};
use super::sizes::{AGES, HOSTS, WIDEST};
use super::thread_host::{Decide, GRANT, Host, once};
use super::throttle::{DWELLS, STATIONS};
use super::{generated, shifts, sizes};
use crate::{Did, HORIZON};
use std::thread;

#[path = "price_reserve.rs"]
pub(crate) mod reserve;

/// Counts of non-even comparisons, using exact bills rather than displayed percentages.
#[derive(Default)]
struct Verdict {
    cheaper: usize,
    saved_one_percent: usize,
    cost_over_one_percent: usize,
}

impl Verdict {
    fn record(&mut self, untold: u64, told: u64) {
        let cheaper = told < untold;
        self.cheaper += usize::from(cheaper);
        let base = u128::from(untold);
        let scaled = 100 * u128::from(told);
        self.saved_one_percent += usize::from(cheaper && scaled <= 99 * base);
        self.cost_over_one_percent += usize::from(scaled > 101 * base);
    }
}

/// Savings the test asks for among the pairs of prices and set away from
/// even prices.
const SAVINGS: usize = 8;

/// What a caller might pay. The first is the bill of every other trial.
const PRICES: [(&str, Prices); 6] = [
    ("even", Prices::EVEN),
    (
        "waiting four times dearer",
        Prices {
            waited: 4,
            ..Prices::EVEN
        },
    ),
    (
        "holding four times dearer",
        Prices {
            held: 4,
            ..Prices::EVEN
        },
    ),
    (
        "a start costs four worker-ticks",
        Prices {
            started: 4,
            ..Prices::EVEN
        },
    ),
    (
        "a start costs sixteen worker-ticks",
        Prices {
            started: 16,
            ..Prices::EVEN
        },
    ),
    (
        "holding cheap",
        Prices {
            held: 1,
            waited: 16,
            started: 16,
        },
    ),
];

/// The kinds of alternative known afterwards, in the order a run holds them.
const KINDS: usize = 3;

fn charge(sum: &mut Did, [ready, starting, waiting]: [u64; 3], begun: u64) {
    sum.paid += u128::from(ready + starting);
    sum.waited += u128::from(waiting);
    sum.started += u128::from(begun);
}

/// What one week-long run did over its billed days: worker-ticks held,
/// ready or starting, job-ticks waited and starts begun.
pub(super) fn did(jobs: &[u64], delay: usize, host: Host, decide: Decide) -> Did {
    let mut did = Did::default();
    let billed = |_, cost, begun| charge(&mut did, cost, begun);
    queued_starts(jobs, delay, host, decide, |_| {}, billed);
    did
}

/// One run: what each alternative known afterwards did, by kind, and what
/// the governor did told each of [`PRICES`]. Told even prices it is the
/// governor told nothing.
struct Run {
    others: [Vec<Did>; KINDS],
    told: [Did; PRICES.len()],
}

impl Run {
    /// The cheapest alternative at `prices` and its kind, the earlier kind
    /// on a tie.
    fn best(&self, prices: Prices) -> (u64, usize) {
        let kinds = self.others.iter().enumerate();
        let bills =
            kinds.flat_map(|(kind, all)| all.iter().map(move |&did| (paid(prices, did), kind)));
        bills.min_by_key(|&(bill, _)| bill).unwrap()
    }
}

fn paid(prices: Prices, did: Did) -> u64 {
    u64::try_from(prices.bill(did)).expect("a bill that fits")
}

/// All three families of hindsight controls, fixed before the billed days.
pub(super) fn alternatives(delay: usize) -> impl Iterator<Item = (usize, Decide)> {
    let fixed = [backlog as Law, due]
        .into_iter()
        .flat_map(move |law| STATIONS.map(|spare| sized_on(law, spare, delay)));
    let sized = (1..=GRANT).map(|size| (once(size, "").1)());
    let any = (0..=WIDEST).map(move |spare| sized_on(backlog, spare, delay));
    fixed
        .map(|arm| (0, arm))
        .chain(sized.map(|arm| (1, arm)))
        .chain(any.map(|arm| (2, arm)))
}

fn run(jobs: &[u64], host: Host, delay: usize) -> Run {
    let play = |decide| did(jobs, delay, host, decide);
    let mut others =
        [2 * STATIONS.len(), GRANT as usize, WIDEST as usize + 1].map(Vec::with_capacity);
    for (kind, arm) in alternatives(delay) {
        others[kind].push(play(arm));
    }
    let governed = |prices| {
        let changes = Changes {
            prices,
            ..RECOMMENDED
        };
        play(arm(host.ticks as u64, Some(changes))())
    };
    Run {
        others,
        told: PRICES.map(|(_, prices)| governed(prices)),
    }
}

/// The week on each host at each age of reading: twelve runs. They share
/// nothing, so each takes a thread; no bill depends on which finishes first.
fn on_hosts<T: Send>(play: impl Fn(Host, usize) -> T + Sync) -> Vec<T> {
    let play = &play;
    thread::scope(|scope| {
        let each = HOSTS
            .iter()
            .flat_map(|&(_, host)| AGES.map(|delay| scope.spawn(move || play(host, delay))));
        let started: Vec<_> = each.collect();
        started
            .into_iter()
            .map(|run| run.join().expect("a run that finishes"))
            .collect()
    })
}

/// A set of streams at one of [`PRICES`]: the bills added of the governor
/// told nothing and told, the cheapest alternatives known afterwards
/// added, the largest gap of each governor to them on a stream, and the
/// runs each kind of alternative was cheapest in.
struct Score {
    bills: [u64; 2],
    best: u64,
    gaps: [f64; 2],
    kinds: [usize; KINDS],
}

fn score(set: &[Vec<Run>], at: usize) -> Score {
    let prices = PRICES[at].1;
    let mut score = Score {
        bills: [0; 2],
        best: 0,
        gaps: [f64::MIN; 2],
        kinds: [0; KINDS],
    };
    for stream in set {
        let mut bills = [0; 2];
        let mut best = 0;
        for run in stream {
            let (bill, kind) = run.best(prices);
            best += bill;
            score.kinds[kind] += 1;
            for (sum, did) in bills.iter_mut().zip([run.told[0], run.told[at]]) {
                *sum += paid(prices, did);
            }
        }
        score.best += best;
        let sums = score.bills.iter_mut().zip(&mut score.gaps);
        for ((sum, widest), bill) in sums.zip(bills) {
            *sum += bill;
            *widest = widest.max(gap(bill, best));
        }
    }
    score
}

/// Materialize one set at a time; the two pricing trials use identical streams.
fn stream_sets(
    classes: &[Vec<u64>],
) -> impl Iterator<Item = (&'static str, Vec<(String, Vec<u64>)>)> {
    let shifts = std::iter::once_with(|| {
        let total: Vec<u64> = classes.iter().map(|row| row.iter().sum()).collect();
        ("streams that change size", shifts::streams(&total))
    });
    shifts
        .chain(std::iter::once_with(|| {
            ("generated streams", generated::streams())
        }))
        .chain(std::iter::once_with(|| {
            ("steady streams", sizes::streams(classes))
        }))
}

pub(crate) fn print(classes: &[Vec<u64>]) {
    let counts = STATIONS.map(|spare| spare.to_string()).join(", ");
    println!(
        "The governor told what its caller pays. The recommended governor ranks its five bands and its six lookbacks by what shadow pools would have paid. Told nothing, it bills them at even prices: a worker held one tick costs one, a job left waiting one tick costs one, and a start costs only the rent of its warm-up. Here its caller states three whole-number prices, for a worker held one tick, a job waiting one tick and a start begun, and the governor bills its shadow pools at those. Nothing else about it changes: the same five bands, the same counts, the same lookbacks. Told and untold are both billed at the stated prices. No price is put on a stop."
    );
    println!("  prices | a worker held a tick | a job waiting a tick | a start begun");
    for (name, prices) in PRICES {
        println!(
            "  {name} | {} | {} | {}",
            prices.held, prices.waited, prices.started
        );
    }
    println!(
        "Numbers a caller set: none untold, three told; only their ratios matter, so two are free. Built-in numbers and their work, the same told or untold: the five multiples of the measure are the built-in counts, {counts}, over the middle one; the governor measures the root mean square of the arrivals of the last {SPAN} ticks, one of its six lookbacks, {DWELLS:?}; it sizes its pool to clear its backlog in {HORIZON} ticks."
    );
    println!(
        "The test, fixed before the run: there are fifteen pairs of a set of streams and prices other than even. Telling the governor its caller's prices counts as worth an input if no pair costs more than 1% extra and at least {SAVINGS} pairs save at least 1%, relative to the untold bill. The thresholds are this trial's own choice."
    );
    println!(
        "The three sets are the ones the recommended governor was judged on. Every stream runs over the whole week on three hosts with readings 0, 1, 4 and 16 ticks old: twelve runs, days two to seven billed. Each run is judged against the cheapest of three kinds of alternative known afterwards, each run in full and billed at the same prices: the ten fixed bands; a pool sized once, at every size up to {GRANT}; a backlog band at every spare count up to {WIDEST}. A stream's gap is its twelve bills added against its twelve cheapest alternatives added."
    );

    let sets: Vec<_> = stream_sets(classes)
        .map(|(name, streams)| {
            let results: Vec<_> = streams
                .iter()
                .map(|(_, jobs)| on_hosts(|h, d| run(jobs, h, d)))
                .collect();
            (name, results)
        })
        .collect();

    println!(
        "\nset | prices | untold: bills added, their gap to the cheapest alternatives added, largest stream gap | told: the same three | told against untold | runs whose cheapest alternative was a fixed band, a pool sized once, a band at another spare count"
    );
    let mut verdict = Verdict::default();
    for (set, streams) in &sets {
        for (at, (name, _)) in PRICES.iter().enumerate() {
            let Score {
                bills,
                best,
                gaps,
                kinds,
            } = score(streams, at);
            let moved = gap(bills[1], bills[0]);
            if at > 0 {
                verdict.record(bills[0], bills[1]);
            }
            println!(
                "  {set} | {name} | {}, {:+.2}%, {:+.2}% | {}, {:+.2}%, {:+.2}% | {moved:+.2}% | {} {} {}",
                bills[0],
                gap(bills[0], best),
                gaps[0],
                bills[1],
                gap(bills[1], best),
                gaps[1],
                kinds[0],
                kinds[1],
                kinds[2]
            );
        }
    }

    println!(
        "\nWhat telling changed, the three sets together: the told governor's worker-ticks held, job-ticks waited and starts begun, each against the untold governor's.\n  prices | worker-ticks held | job-ticks waited | starts begun"
    );
    for (at, (name, _)) in PRICES.iter().enumerate().skip(1) {
        let mut sums = [Did::default(); 2];
        for run in sets
            .iter()
            .flat_map(|(_, streams)| streams.iter().flatten())
        {
            for (sum, did) in sums.iter_mut().zip([run.told[0], run.told[at]]) {
                sum.paid += did.paid;
                sum.waited += did.waited;
                sum.started += did.started;
            }
        }
        let [untold, told] = sums;
        let against = |told: u128, untold: u128| gap(told as u64, untold as u64);
        println!(
            "  {name} | {:+.2}% | {:+.2}% | {:+.2}%",
            against(told.paid, untold.paid),
            against(told.waited, untold.waited),
            against(told.started, untold.started)
        );
    }

    println!(
        "\nOf 15 pairs away from even prices, {} had lower bills. The test: {} saved at least 1%; {} cost more than 1% extra. By this test, the caller's prices are {} an input.",
        verdict.cheaper,
        verdict.saved_one_percent,
        verdict.cost_over_one_percent,
        if verdict.cost_over_one_percent == 0 && verdict.saved_one_percent >= SAVINGS {
            "worth"
        } else {
            "not worth"
        }
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DAY;
    use crate::trials::live_rule::{Ladder, Measure, Sizing};
    use crate::trials::thread_host::SESSION;
    use crate::trials::throttle::station;

    #[test]
    fn telling_the_prices_can_cost_more_on_the_even_step_up() {
        let mut jobs = vec![2; 7 * DAY];
        let step = 3 * DAY;
        jobs[step..].fill(32);
        let tariff = PRICES[5].1;
        let play = |prices, sizing| {
            let changes = Changes {
                prices,
                sizing,
                ..RECOMMENDED
            };
            let mut decide = arm(SESSION.ticks as u64, Some(changes))();
            let mut edge = [None; 2];
            let mut high = 0;
            let mut total = Did::default();
            let mut tail = 0;
            let billed = |t: usize, cost: [u64; 3], starts: u64| {
                charge(&mut total, cost, starts);
                // Charge the drain, but count the steady tail only while jobs arrive.
                if t < jobs.len() {
                    tail = if cost == [32, 0, 14] { tail + 1 } else { 0 };
                }
            };
            queued_starts(
                &jobs,
                1,
                SESSION,
                |t, held, reading, starts| {
                    if reading.is_some_and(|r| r.previous == Some(32)) {
                        high += 1;
                    }
                    if (step + 78..=step + 79).contains(&t) {
                        edge[t - step - 78] = Some((held, reading.unwrap(), high));
                    }
                    decide(t, held, reading, starts)
                },
                |_| {},
                billed,
            );
            (paid(tariff, total), tail, edge)
        };
        assert_eq!(play(Prices::EVEN, Sizing::Backlog).0, 609_790);
        let (bill, tail, edge) = play(tariff, Sizing::Backlog);
        assert_eq!((bill, tail), (1_498_664, 5_734));
        assert_eq!(play(tariff, Sizing::Due).0, 222_718);

        // Compare the requests on the told path without intervening.
        for (i, (held, reading, high)) in edge.map(Option::unwrap).into_iter().enumerate() {
            assert_eq!((held, backlog(reading)), (32, 46));
            assert_eq!(reading.previous, Some(32));
            // A one-tick-old reading reports arrivals through t-2.
            assert_eq!(high, 77 + i);
            let squares = (SPAN - high) * 2 * 2 + high * 32 * 32;
            let spare = Ladder::Proportions.multiples().map(|ratio| {
                Measure::checked_rms_workers(squares as u128, SPAN as u128, ratio).unwrap()
            });
            assert_eq!(spare[0], [8, 9][i]);
            let requests = spare.map(|s| station(s, held, backlog(reading)));
            assert_eq!(requests, [[31, 32, 32, 32, 32], [32; 5]][i]);
            assert_eq!(spare.map(|s| station(s, held, due(reading))), [39; 5]);
        }
    }

    #[test]
    fn one_percent_boundaries_use_whole_bills() {
        // At these magnitudes a one-unit difference disappears in f64.
        let unit: u64 = 1 << 52;
        for (told, expected) in [
            (99 * unit, (1, 1, 0)),
            (99 * unit + 1, (1, 0, 0)),
            (100 * unit, (0, 0, 0)),
            (101 * unit, (0, 0, 0)),
            (101 * unit + 1, (0, 0, 1)),
        ] {
            let mut v = Verdict::default();
            v.record(100 * unit, told);
            assert_eq!(
                (v.cheaper, v.saved_one_percent, v.cost_over_one_percent),
                expected
            );
        }
    }
}

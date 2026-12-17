//! Three facts the live run showed the rule lacks, each given alone and
//! then all together: how long its own starts take, the jobs due while a
//! band clears its backlog, and how old its readings are. A caller sets
//! none of them: the host measures the first, the reading already carries
//! the second, and the rule counts the third.
use super::live::{LATE, queued_bill, side_by_side};
use super::live_rule::{Changes, LANDED, Law, Sizing, backlog, due, rule};
use super::thread_host::{Arm, CROWDED, Decide, Fresh, Host, INSTANT, Run, SESSION, checksum};
use super::throttle::{Reading, SHADOWS, STATIONS, fixed_band};
use crate::DAY;

/// The rule given each set of facts. Given the arrivals due, every band
/// is sized with them.
const GIVEN: [(&str, Changes); 6] = [
    ("as landed", LANDED),
    (
        "measured starts",
        Changes {
            starts: true,
            ..LANDED
        },
    ),
    (
        "arrivals due",
        Changes {
            sizing: Sizing::Due,
            ..LANDED
        },
    ),
    (
        "aged shadows",
        Changes {
            age: true,
            ..LANDED
        },
    ),
    (
        "measured starts and aged shadows",
        Changes {
            starts: true,
            age: true,
            ..LANDED
        },
    ),
    (
        "all three",
        Changes {
            starts: true,
            age: true,
            sizing: Sizing::Due,
            ..LANDED
        },
    ),
];

/// The band of `spare` asked to clear what `law` reads, the starting band
/// through day one.
pub(super) fn sized_on(law: Law, spare: u64, delay: usize) -> Decide {
    let band = fixed_band(spare, delay);
    Box::new(move |t, held, reading: Option<Reading>, _| {
        let asked = reading.map(|r| Reading {
            waiting: law(r),
            ..r
        });
        band(t, held, asked)
    })
}

/// The rule told `told` ticks a start, with `changes`, made afresh for each run.
pub(super) fn fresh(told: u64, changes: Changes) -> Fresh {
    Box::new(move || rule(told, changes))
}

/// `arm`, but with `first` workers asked for as the billed day opens.
pub(super) fn opening(first: Option<u64>, arm: Fresh) -> Fresh {
    Box::new(move || opened(first, arm()))
}

pub(super) fn opened(first: Option<u64>, mut arm: Decide) -> Decide {
    let Some(first) = first else { return arm };
    Box::new(move |t, held, reading, starts| {
        let next = arm(t, held, reading, starts);
        if t == DAY { first } else { next }
    })
}

/// The rule's bill against `other`, in percent.
pub(super) fn gap(bill: u64, other: u64) -> f64 {
    (bill as f64 / other as f64 - 1.0) * 100.0
}

pub(super) fn add_bands(arms: &mut Vec<Arm>, first: Option<u64>, delay: usize) {
    for law in [backlog as Law, due] {
        arms.extend(STATIONS.map(|spare| {
            let band = Box::new(move || sized_on(law, spare, delay));
            (format!("band of {spare} spare"), opening(first, band))
        }));
    }
}

pub(super) fn checked(
    series: &[u64],
    delay: usize,
    host: Host,
    arms: &[Arm],
    mut replay: impl FnMut(usize, &Fresh) -> Decide,
) -> Vec<Run> {
    let runs = side_by_side(series, delay, host, arms);
    let done = (series.iter().sum(), checksum(series));
    for (i, ((name, arm), run)) in arms.iter().zip(&runs).enumerate() {
        assert_eq!((run.served, run.digest), done, "{name}: the work");
        let (bill, sizes) = queued_bill(series, delay, host, replay(i, arm));
        assert_eq!(
            ([run.holding, run.growing, run.waiting], &run.sizes),
            (bill, &sizes),
            "{name}: the replay"
        );
    }
    runs
}

/// One case: the rule with each set of facts, then the five bands under
/// each way of sizing, every arm checked to have done the same work and
/// to match its thread-free replay size for size. Returns the runs,
/// rules first, and the bill of the best of the ten bands.
fn case(
    name: &str,
    series: &[u64],
    delay: usize,
    host: Host,
    told: u64,
    first: Option<u64>,
) -> (Vec<Run>, u64) {
    let mut arms: Vec<Arm> = GIVEN
        .iter()
        .map(|&(name, changes)| (name.into(), opening(first, fresh(told, changes))))
        .collect();
    add_bands(&mut arms, first, delay);
    let both = Changes {
        sizing: Sizing::Both,
        ..LANDED
    };
    arms.push(("choosing both".into(), opening(first, fresh(told, both))));
    let runs = checked(series, delay, host, &arms, |_, arm| arm());
    let (rules, rest) = runs.split_at(GIVEN.len());
    let (_, bands) = rest.split_last().unwrap();
    let bills = |bands: &[Run]| bands.iter().map(Run::bill).collect::<Vec<_>>();
    let (base, with_due) = bands.split_at(STATIONS.len());
    let ways = [bills(base), bills(with_due)];
    let best = ways.each_ref().map(|bills| *bills.iter().min().unwrap());
    let overall = best[0].min(best[1]);
    println!("{name}");
    println!("  bands sized on the backlog | {:?}", ways[0]);
    println!(
        "  bands sized on the backlog and the arrivals due | {:?}",
        ways[1]
    );
    println!(
        "  rule given | bill | holding growing waiting | starts stops | ticks its starts took, mean | against the best band sized its way | against the best of the ten"
    );
    for (&(name, changes), run) in GIVEN.iter().zip(rules) {
        let same = run.sizes == rules[0].sizes && !std::ptr::eq(run, &rules[0]);
        println!(
            "  {name} | {} | {} {} {} | {} {} | {:.2} | {:+.2}% | {:+.2}%{}",
            run.bill(),
            run.holding,
            run.growing,
            run.waiting,
            run.starts,
            run.stops,
            run.started.ticks as f64 / run.started.count.max(1) as f64,
            gap(run.bill(), best[usize::from(changes.sizing == Sizing::Due)]),
            gap(run.bill(), overall),
            if same { " | every size as landed" } else { "" }
        );
    }
    (runs, overall)
}

pub(crate) fn print(jobs: &[u64]) {
    let days = &jobs[..2 * DAY];
    println!(
        "The live run again, on the work clock, with the rule given three facts it lacked. Measured starts: the host reports how many ticks the rule's own starts have taken, and the shadow pools use their mean in place of the figure told once. Arrivals due: a band clears the backlog and the arrivals due in the rest of its horizon, taken to be the last tick's again. Aged shadows: the rule counts the ticks before its first reading came and gives its shadow pools readings that old. Numbers a caller set: 0."
    );
    println!(
        "Each rule runs beside the five bands sized each way, on the same arrivals, work and grant; every arm is checked to have done the same work and to match a thread-free replay size for size at every tick. Two recorded days: {} jobs. Work checksum {:016x}.",
        days.iter().sum::<u64>(),
        checksum(days)
    );
    with_cases(days, facts_report);
}

pub(super) type Case<'a> = (String, &'a [u64], usize, Host, u64, Option<u64>);

pub(super) fn with_cases(jobs: &[u64], report: impl FnOnce(&[Case<'_>], u64, [u64; 3])) {
    let days = &jobs[..2 * DAY];
    let told = SESSION.ticks as u64;
    let level = days.iter().sum::<u64>().div_ceil(2 * DAY as u64);
    let still = vec![level; 2 * DAY];
    let fast: Vec<_> = (0..2 * DAY as u64).map(|t| (t % 2) * 2 * level).collect();
    let pools = [0, level, 4 * level];
    let mut cases = vec![
        (
            format!("\nOn time: the recorded days, starts that take {told} ticks"),
            days,
            0,
            SESSION,
            told,
            None,
        ),
        (
            "\nInstant starts, the rule told so".into(),
            days,
            0,
            INSTANT,
            0,
            None,
        ),
        (
            format!("\nInstant starts, the rule told {told}"),
            days,
            0,
            INSTANT,
            told,
            None,
        ),
        (
            format!(
                "\nCrowded starts: the host begins only {} a tick; the rule is told {}",
                CROWDED.at_once, CROWDED.ticks
            ),
            days,
            0,
            CROWDED,
            told,
            None,
        ),
        (
            format!("\nToo fast: 0 and {} jobs on alternate ticks", 2 * level),
            &fast,
            0,
            SESSION,
            told,
            None,
        ),
    ];
    for delay in [1, 4, LATE] {
        cases.push((
            format!("\nLate: the recorded days, every reading {delay} ticks old"),
            days,
            delay,
            SESSION,
            told,
            None,
        ));
    }
    for first in pools {
        cases.push((
            format!(
                "\nStill: {level} jobs every tick, the billed day opening with {first} workers"
            ),
            &still,
            0,
            SESSION,
            told,
            Some(first),
        ));
    }
    report(&cases, level, pools);
}

fn facts_report(cases: &[Case<'_>], level: u64, pools: [u64; 3]) {
    let mut worst = [(f64::MIN, ""); GIVEN.len()];
    let mut wide_worst = (f64::MIN, "");
    let mut on_time = [0; GIVEN.len()];
    // Cases in which each rule was cheaper than, the same as, dearer than as landed.
    let mut against = [[0; 3]; GIVEN.len()];
    let mut rests = Vec::new();
    for (i, (name, series, delay, host, told, first)) in cases.iter().enumerate() {
        let (runs, best) = case(name, series, *delay, *host, *told, *first);
        let bills: [u64; GIVEN.len()] = std::array::from_fn(|i| runs[i].bill());
        let wide = runs.last().unwrap();
        let bill = wide.bill();
        let wide_gap = gap(bill, best);
        if wide_gap > wide_worst.0 {
            wide_worst = (wide_gap, name.trim());
        }
        // Only delivered readings with a previous input tick advance the cursor.
        // Include learning on day one; exclude late frames not delivered before drain ends.
        let observed = |r: &Run| (r.sizes.len().saturating_sub(delay + 1)).min(series.len() - 1);
        println!(
            "  landed / forced due / choosing / best fixed: {} / {} / {bill} / {best}; shadow pool-ticks landed / choosing: {} / {}",
            bills[0],
            bills[2],
            observed(&runs[0]) * SHADOWS,
            observed(wide) * (SHADOWS + STATIONS.len())
        );
        if bill > bills[0] {
            println!(
                "  choosing is dearer on {}: +{} ({:+.2}%)",
                name.trim(),
                bill - bills[0],
                gap(bill, bills[0])
            );
        }
        for (against, bill) in against.iter_mut().zip(bills) {
            let bucket = match bill.cmp(&bills[0]) {
                std::cmp::Ordering::Less => 0,
                std::cmp::Ordering::Equal => 1,
                std::cmp::Ordering::Greater => 2,
            };
            against[bucket] += 1;
        }
        if i == 0 {
            on_time = bills;
        }
        if first.is_some() {
            rests.push(runs);
        }
        for (worst, bill) in worst.iter_mut().zip(bills) {
            let gap = gap(bill, best);
            if gap > worst.0 {
                *worst = (gap, name.trim());
            }
        }
    }
    println!(
        "\nWorst gap to the best of the ten bands known afterwards, over the {} cases:",
        cases.len()
    );
    for ((name, _), worst) in GIVEN.iter().zip(&worst) {
        println!("  {name} | {:+.2}% | {}", worst.0, worst.1);
    }
    println!("  choosing both | {:+.2}% | {}", wide_worst.0, wide_worst.1);
    println!("Against the rule as landed, cases cheaper, the same, dearer:");
    for ((name, _), [cheaper, same, dearer]) in GIVEN.iter().zip(against).skip(1) {
        println!("  {name} | {cheaper} {same} {dearer}");
    }
    println!("On the recorded days on time, against the rule as landed:");
    for ((name, _), bill) in GIVEN.iter().zip(on_time).skip(1) {
        let change = gap(bill, on_time[0]);
        let said = match bill.cmp(&on_time[0]) {
            std::cmp::Ordering::Less => "cheaper",
            std::cmp::Ordering::Equal => "the same",
            std::cmp::Ordering::Greater => "dearer",
        };
        println!("  {name} | {bill} | {change:+.2}% | {said}");
    }
    print_openings(&rests, level, pools);
}

fn print_openings(rests: &[Vec<Run>], level: u64, pools: [u64; 3]) {
    println!(
        "On the still input, from each opening pool ({pools:?} workers): the second day's bill, the job-ticks waited in it, and the workers asked for at its last tick. No arm can pay less than {}, one worker-tick a job:",
        level * DAY as u64
    );
    let n = GIVEN.len();
    for (way, law, rule) in [
        ("the backlog", n..n + 5, 0),
        ("the backlog and the arrivals due", n + 5..n + 10, 2),
    ] {
        println!("  sized on {way}");
        let arms: Vec<_> = std::iter::once((GIVEN[rule].0.to_string(), rule))
            .chain(
                law.zip(STATIONS)
                    .map(|(i, spare)| (format!("band of {spare} spare"), i)),
            )
            .collect();
        for (name, i) in &arms {
            let bills: Vec<_> = rests.iter().map(|runs| runs[*i].bill()).collect();
            let waited: Vec<_> = rests.iter().map(|runs| runs[*i].waiting).collect();
            let last: Vec<_> = rests
                .iter()
                .map(|runs| runs[*i].sizes[2 * DAY - 1])
                .collect();
            let same = bills.iter().all(|&bill| bill == bills[0]);
            println!(
                "    {name} | {bills:?} | waited {waited:?} | resting at {last:?} | {}",
                if same {
                    "the same from every opening"
                } else {
                    "depends on the opening"
                }
            );
        }
        let alike = rests.iter().map(|runs| {
            let same = arms
                .iter()
                .all(|(_, i)| runs[*i].bill() == runs[arms[0].1].bill());
            if same { "yes" } else { "no" }
        });
        println!(
            "    every arm at the same bill, by opening | {:?}",
            alike.collect::<Vec<_>>()
        );
    }
}
/// Same decisions and host as the live late-reading controls, on every
/// adjacent pair. Each pair starts cold; only day two and the drain are billed.
pub(crate) fn delays(jobs: &[u64]) {
    let warm = SESSION.ticks as u64;
    let mut counts = [[0; 3]; LATE + 1];
    let mut worst = [(f64::NEG_INFINITY, 0, 0); 2];
    println!(
        "Recorded week, consecutive days. Caller-set policy numbers: 0. Each bill is ready + warming + waiting; gap to the best of ten fixed policies on that pair at that delay."
    );
    println!(
        "learning/scored day | delay | landed, aged (bill and gap) | best fixed | fixed (bill and gap), backlog then arrivals due; spares {STATIONS:?}"
    );
    for (pair, days) in jobs.windows(2 * DAY).step_by(DAY).enumerate() {
        let mut first = None;
        for (delay, count) in counts.iter_mut().enumerate() {
            let bill = |arm| {
                super::live::queued_cost(days, delay, SESSION, arm, |_| {})
                    .iter()
                    .sum::<u64>()
            };
            let fixed =
                [backlog as Law, due].map(|law| STATIONS.map(|s| bill(sized_on(law, s, delay))));
            let best = *fixed.iter().flatten().min().unwrap();
            let landed = bill(super::thread_host::rule(warm));
            let aged = Changes {
                age: true,
                ..LANDED
            };
            let aged = bill(rule(warm, aged));
            if pair == 0 {
                // Recorded live, including the cheapest of both sizing laws.
                let live = match delay {
                    1 => Some((39_696, 39_991, 39_610)),
                    4 => Some((41_994, 41_031, 40_956)),
                    LATE => Some((49_851, 47_447, 44_964)),
                    _ => None,
                };
                if let Some(expected) = live {
                    assert_eq!((landed, aged, best), expected, "live-facts, delay {delay}");
                }
            }
            let bucket = match aged.cmp(&landed) {
                std::cmp::Ordering::Less => {
                    first.get_or_insert(delay);
                    0
                }
                std::cmp::Ordering::Equal => 1,
                std::cmp::Ordering::Greater => 2,
            };
            count[bucket] += 1;
            print!("{}/{} | {delay} |", pair + 1, pair + 2);
            for (record, b) in worst.iter_mut().zip([landed, aged]) {
                let g = gap(b, best);
                if g > record.0 {
                    *record = (g, pair + 2, delay);
                }
                print!(" {b} ({g:+.2}%)");
            }
            print!(" | {best} |");
            for b in fixed.into_iter().flatten() {
                print!(" {b} ({:+.2}%)", gap(b, best));
            }
            println!();
        }
        println!(
            "Scored day {}: first strictly cheaper delay {first:?} (not a cutoff).",
            pair + 2
        );
    }
    println!("delay | aged cheaper same dearer");
    for (d, [less, equal, more]) in counts.into_iter().enumerate() {
        println!("{d} | {less} {equal} {more}");
    }
    for (arm, (g, day, delay)) in ["landed", "aged"].into_iter().zip(worst) {
        println!("Worst {arm}: {g:+.2}% on scored day {day}, delay {delay}.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trials::live::queued_cost;

    #[test]
    #[ignore = "requires the prepared Google recording"]
    fn worker_facts_one_at_a_time() {
        with_cases(&crate::google_minutes().unwrap(), |cases, _, _| {
            let mut outcomes = [[0; 3]; 3];
            for &(_, series, delay, host, told, first) in cases {
                let bill = |changes| {
                    let decide = opened(first, rule(told, changes));
                    queued_cost(series, delay, host, decide, |_| {})
                        .into_iter()
                        .sum::<u64>()
                };
                let base = bill(LANDED);
                for (row, &(_, changes)) in outcomes.iter_mut().zip(&GIVEN[1..]) {
                    let alternative = bill(changes);
                    let bucket = match alternative.cmp(&base) {
                        std::cmp::Ordering::Less => 0,
                        std::cmp::Ordering::Equal => 1,
                        std::cmp::Ordering::Greater => 2,
                    };
                    row[bucket] += 1;
                }
            }
            // Measured start time, repeated arrivals, aged observations.
            assert_eq!(outcomes, [[2, 9, 0], [3, 0, 8], [2, 8, 1]]);
        });
    }

    #[test]
    fn worker_facts_without_a_start_cannot_price_one() {
        // One seat is already ready when four one-tick jobs arrive.
        // Only new starts from then on can distinguish the hosts.
        let mut jobs = [0; DAY + 1];
        jobs[DAY] = 4;
        let fast = Host {
            ticks: 1,
            ..SESSION
        };
        let slow = Host {
            schedule: Some(|t| if t < DAY { 1 } else { 2 }),
            ..fast
        };
        let replay = |host, age, hire: bool, keep: Option<bool>| {
            let mut log = Vec::new();
            let bill = queued_cost(
                &jobs,
                age,
                host,
                |t, held, reading, starts| {
                    let extra =
                        hire && (t == DAY || (t == DAY + 1 && keep.unwrap_or(starts.count == 2)));
                    let size = 1 + u64::from(extra);
                    if t >= DAY {
                        log.push((
                            held,
                            reading.map(|r| (r.waiting, r.previous)),
                            [starts.count, starts.ticks, starts.last],
                            size,
                        ));
                    }
                    size
                },
                |_| {},
            );
            (bill, log)
        };
        let passive = replay(fast, 0, false, None);
        assert_eq!(passive, replay(slow, 0, false, None));
        assert_eq!(passive.0, [4, 0, 6]);
        assert_eq!(replay(fast, 0, true, Some(true)).0, [4, 1, 4]);
        assert_eq!(replay(slow, 0, true, Some(true)).0, [4, 2, 6]);

        let probe = |host, age| replay(host, age, true, None);
        let (quick, late) = (probe(fast, 0), probe(slow, 0));
        assert_eq!(quick.1[0], late.1[0]);
        assert_eq!((quick.1[1].2[0], late.1[1].2[0]), (2, 1));
        assert_eq!((quick.0, late.0), ([4, 1, 4], [4, 1, 6]));
        let delayed = probe(fast, 1);
        assert_eq!(delayed.1[..2], probe(slow, 1).1[..2]);
        assert_eq!(delayed.0, late.0);
    }

    #[test]
    fn on_time_on_an_honest_host_only_the_arrivals_fact_changes_a_size() {
        let series: Vec<u64> = (0..2 * DAY as u64).map(|t| t * 7919 % 37).collect();
        let told = SESSION.ticks as u64;
        let sizes = |arm: Decide| queued_bill(&series, 0, SESSION, arm).1;
        let landed = sizes(super::super::thread_host::rule(told));
        for (name, changes) in GIVEN {
            let same = sizes(rule(told, changes)) == landed;
            assert_eq!(same, changes.sizing != Sizing::Due, "{name}");
        }
    }
}

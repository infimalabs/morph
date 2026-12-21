use super::*;
use crate::retry::{Evidence, Outcome, Target};
use morph::partition::Partition;
use std::cmp::Reverse;
use std::io::Write;
use std::ops::Range;

const EMPTY: Run = Run::ByLength(&[]);
const A: Run = Run::ByLength(&[0, 8, 9]);
const B: Run = Run::ByLength(&[0, 6]);
const FREE: usize = 4;
const LOW: u64 = 2;
const HIGH: u64 = 4;
const HELD: (u64, usize) = (8, 2);
const MAX_FEE: u64 = 32;

fn fee(points: u64) -> Price {
    Price {
        points,
        units: 1.try_into().unwrap(),
    }
}

fn groups(ends: &[usize]) -> impl Iterator<Item = Range<usize>> {
    let mut start = 0;
    ends.iter()
        .map(move |&end| std::mem::replace(&mut start, end)..end)
}

// Price every boundary mask. The retry control walks backwards, the archive
// control charges actual bytes of every other record decoded on each lookup.
fn covers(run: Run) -> Vec<(Vec<usize>, u128)> {
    let n = run.len();
    (0..1 << n.saturating_sub(1))
        .filter_map(|mask: usize| {
            let ends: Vec<_> = (1..=n)
                .filter(|&end| end == n || mask & (1 << (end - 1)) != 0)
                .collect();
            let cost = match run {
                Run::Proof(items, deadline) => {
                    let ranges: Vec<_> = groups(&ends).collect();
                    crate::bill(items, &ranges, 0, deadline)?
                }
                Run::ByLength(prices) => groups(&ends).map(|r| prices[r.len() - 1]).sum(),
                Run::Archive(records, limit) => {
                    let mut cost = 0;
                    for r in groups(&ends) {
                        if records[r.clone()].concat().len() > limit {
                            return None;
                        }
                        for requested in r.clone() {
                            for i in r.clone().filter(|&i| i != requested) {
                                cost += records[i].len() as u128;
                            }
                        }
                    }
                    cost
                }
            };
            Some((ends, cost))
        })
        .collect()
}

fn oracle(input: Input, ceiling: usize, price: Price) -> Option<Decision> {
    let [left, middle, right] = input.runs.map(covers);
    let mut best = None;
    for (a, x) in &left {
        for (b, y) in &middle {
            for (c, z) in &right {
                let ids = [a, b, c];
                let counts = ids.map(Vec::len);
                let total = counts.iter().sum::<usize>();
                if total + usize::from(input.held.is_some()) > ceiling {
                    continue;
                }
                let bill = (x + y + z) * u128::from(price.units.get())
                    + total as u128 * u128::from(price.points);
                let key = (bill, total, counts, Reverse(ids));
                if best.is_none_or(|old| key < old) {
                    best = Some(key);
                }
            }
        }
    }
    best.map(|(numerator, _, _, Reverse(ids))| Decision {
        input,
        ceiling,
        fee: price,
        ends: ids.map(Clone::clone),
        numerator,
    })
}

fn fresh(input: Input, ceiling: usize, price: Price, work: &mut Work) -> Result<Decision, Error> {
    let mut scratch = [[Cut::default(); LIMIT * LIMIT]; RUNS];
    Prepared::build(input, &mut scratch, work)?
        .market(ceiling)?
        .pick(price, work)
}

#[test]
fn a_cap_can_select_a_count_that_no_fee_supports() {
    let input = Input::new([Run::ByLength(&[0, 6, 10]), EMPTY, EMPTY]);
    let mut work = Work::default();
    let result = fresh(input, 2, fee(0), &mut work).unwrap();
    assert_eq!(result.ends[0], [2, 3]);
    assert_eq!(result.numerator, 6);
    // To tie or beat both neighbours needs 6+2p <= 10+p and 6+2p <= 3p.
    for p in 0..=MAX_FEE {
        let uncapped = fresh(input, 3, fee(p), &mut work).unwrap();
        assert_ne!(uncapped.ends[0].len(), 2);
        assert_eq!(Some(uncapped), oracle(input, 3, fee(p)));
    }
}

#[test]
fn local_winners_hide_a_joint_reversal() {
    let input = Input::new([A, B, EMPTY]);
    let mut slots = [[Cut::default(); LIMIT * LIMIT]; RUNS];
    let mut work = Work::default();
    let tree = Prepared::build(input, &mut slots, &mut work).unwrap();
    let mut capped = tree.market(FREE).unwrap();
    let mut open = tree.market(ROWS).unwrap();
    for (p, expected) in [(LOW, [3, 1, 0]), (HIGH, [1, 2, 0]), (LOW, [3, 1, 0])] {
        let picked = capped.pick(fee(p), &mut work).unwrap();
        assert_eq!(picked.ends.each_ref().map(Vec::len), expected);
        assert_eq!(Some(picked), oracle(input, FREE, fee(p)));
        let local = open.pick(fee(p), &mut work).unwrap();
        assert_eq!(local.ends.each_ref().map(Vec::len), [3, 2, 0]);
    }
    let tie = capped.pick(fee(3), &mut work).unwrap();
    assert_eq!(tie.ends.each_ref().map(Vec::len), [1, 2, 0]);
    let rankings = work.rankings;
    assert_eq!(capped.pick(fee(HIGH), &mut work).unwrap().ends, tie.ends);
    assert_eq!(work.rankings, rankings);
    let fractional = Price {
        points: 5,
        units: 2.try_into().unwrap(),
    };
    assert_eq!(
        capped.pick(fractional, &mut work).ok(),
        oracle(input, FREE, fractional)
    );
}

#[test]
fn refusals_do_not_issue_a_partial_choice() {
    let mut input = Input::new([A, A, B]);
    let mut work = Work::default();
    input.held = Some(HELD);
    let over = Error::Menu(menu::Error::Overcommitted(1));
    assert_eq!(fresh(input, 0, fee(0), &mut work), Err(over));
    input.held = Some((1, 1));
    let overlap = Error::Menu(menu::Error::Overlap);
    assert_eq!(fresh(input, ROWS, fee(0), &mut work).unwrap_err(), overlap);
    input.held = None;
    input.domains[0] = input.domains[1];
    assert_eq!(fresh(input, ROWS, fee(0), &mut work).unwrap_err(), overlap);
    let large = Run::ByLength(&[u64::MAX as u128]);
    let joined = Input::new([large, large, EMPTY]);
    assert_eq!(
        fresh(joined, ROWS, fee(0), &mut work),
        Err(Error::Menu(menu::Error::Overflow))
    );
    let wide = Input::new([Run::ByLength(&[u128::MAX]), EMPTY, EMPTY]);
    assert_eq!(fresh(wide, ROWS, fee(0), &mut work), Err(Error::Arithmetic));
    let scaled = Price {
        points: 1,
        units: u64::MAX.try_into().unwrap(),
    };
    assert!(matches!(
        fresh(Input::new([A, B, EMPTY]), ROWS, scaled, &mut work),
        Err(Error::Price(price::Refusal::Overflow(_)))
    ));
}

// A fixed input can be retried after an output sink fills. Reopen the exact
// failed group, not a newly cheaper range, and actually emit its records.
fn retry(ends: &[usize]) {
    let targets = [11, 12, 13].map(|id| Target { id, input: 1 });
    let mut evidence = Evidence::new(targets, 0).unwrap();
    let failed = targets.len() - 1;
    let group: Vec<_> = groups(ends)
        .find(|r| r.contains(&failed))
        .unwrap()
        .collect();
    let expected = group.len() * size_of::<u64>();
    for (attempt, capacity) in [(1, expected - 1), (2, expected)] {
        let mut bytes = vec![0; capacity];
        let mut output = bytes.as_mut_slice();
        evidence
            .open(attempt, &targets, &group, (attempt == 2).then_some(1))
            .unwrap();
        for &i in &group {
            let start = i as u64;
            evidence.start(attempt, i, start).unwrap();
            let written = output.write_all(&targets[i].id.to_le_bytes());
            let outcome = if written.is_ok() {
                Outcome::Passed
            } else {
                Outcome::Failed
            };
            evidence.finish(attempt, i, start + 1, outcome).unwrap();
        }
        if attempt == 2 {
            let ids: Vec<_> = group
                .iter()
                .flat_map(|&i| targets[i].id.to_le_bytes())
                .collect();
            assert_eq!(bytes, ids);
        }
    }
    assert_eq!(evidence.estimates(&targets).unwrap()[failed].retries, 1);
}

fn lookup(ends: &[usize], records: &[&[u8]]) {
    let blocks: Vec<_> = groups(ends).map(|r| records[r].concat()).collect();
    let boundaries: Vec<_> = ends.iter().map(|&end| end as u64).collect();
    let index = Partition::from_ends(&boundaries).unwrap();
    for (i, record) in records.iter().enumerate() {
        let (block, offset) = index.locate(i as u64).unwrap();
        let start = i - offset as usize;
        let byte = records[start..i].iter().map(|r| r.len()).sum::<usize>();
        assert_eq!(&blocks[block][byte..byte + record.len()], *record);
    }
}

const fn item(ticks: u32, retries: u32) -> Estimate {
    Estimate {
        ticks: Some(ticks),
        retries,
    }
}

const TARGETS: &[Estimate] = &[item(2, 0), item(1, 1), item(1, 1)];
const RECORDS: &[&[u8]] = &[b"ab", b"c", b"def"];
const PROOF: [Run; RUNS] = [
    Run::Proof(TARGETS, 4),
    Run::Proof(&[item(1, 0), item(1, 2)], 2),
    Run::Proof(&[item(1, 0), item(2, 1)], 2),
];
const ARCHIVE: [Run; RUNS] = [
    Run::Archive(RECORDS, 6),
    Run::Archive(&[b"x", b"y"], 2),
    Run::Archive(&[b"old", b"id"], 4),
];

// Without a binding ceiling a single scalar solve per run is sufficient.
fn scalar(input: Input, p: u64) -> (u128, usize) {
    let visits = Cell::new(0);
    let mut scratch = [Cut::default(); LIMIT];
    let mut total = 0;
    for run in input.runs {
        let plan = ordered::minimize(run.len(), &mut scratch, |start| {
            let mut read = run.reader(start);
            let visits = &visits;
            move |end| {
                visits.set(visits.get() + 1);
                match read(end) {
                    Span::Cost(cost) => Span::Cost(cost + u128::from(p)),
                    other => other,
                }
            }
        })
        .unwrap();
        total += plan.cost();
    }
    (total, visits.get())
}

fn restart(input: Input, prepared: &Prepared<'_>) {
    let mut work = Work::default();
    let mut market = prepared.market(ROWS).unwrap();
    let mut saved = None;
    for p in [0, MAX_FEE, 0] {
        let choice = market.pick(fee(p), &mut work).unwrap();
        // The restart has the named inputs and chosen ends, not the table.
        // Rebuild from the original runs for the next price change.
        let mut recovery = Work::default();
        let rebuilt = fresh(input, ROWS, fee(p), &mut recovery).unwrap();
        assert_eq!(choice, rebuilt);
        let (bill, visits) = scalar(input, p);
        assert_eq!(choice.numerator, bill);
        assert_eq!(visits, recovery.spans.get());
        if p == 0 {
            assert_eq!(
                saved.get_or_insert_with(|| choice.ends.clone()),
                &choice.ends
            );
        } else {
            assert_ne!(saved.as_ref().unwrap(), &choice.ends);
            let ends = choice.ends.iter().map(Vec::len).sum::<usize>();
            println!(
                "rebuild {recovery:?}; saved ends {ends}; scalar visits {visits}, scratch {} bytes",
                size_of::<[Cut; LIMIT]>()
            );
        }
        assert_eq!(choice.input.held, Some(HELD));
        let mut changed = input;
        changed.epoch += 1;
        for stale in [
            changed,
            Input {
                held: None,
                ..input
            },
        ] {
            assert_eq!(choice.resume(stale, ROWS, fee(p)), Err(Error::Stale));
        }
        assert_eq!(choice.resume(input, 0, fee(p)), Err(Error::Stale));
        assert_eq!(choice.resume(input, ROWS, fee(p + 1)), Err(Error::Stale));
        let ends = &choice.resume(input, ROWS, fee(p)).unwrap()[0];
        match input.runs[0] {
            Run::Proof(..) => retry(ends),
            Run::Archive(records, _) => lookup(ends, records),
            Run::ByLength(_) => unreachable!(),
        }
    }
    assert_eq!((work.spans.get(), work.joins), (0, 0));
}

#[test]
fn replan_only_the_changed_branch_and_recover_selected_identities() {
    for (runs, replacement) in [
        (PROOF, Run::Proof(TARGETS, 3)),
        (ARCHIVE, Run::Archive(RECORDS, 3)),
    ] {
        let mut input = Input::new(runs);
        input.held = Some(HELD);
        let mut slots = [[Cut::default(); LIMIT * LIMIT]; RUNS];
        let mut work = Work::default();
        let mut prepared = Prepared::build(input, &mut slots, &mut work).unwrap();
        let setup = work.spans.get();
        let mut cold = Work::default();
        for ceiling in 1..=ROWS {
            let mut market = prepared.market(ceiling).unwrap();
            for p in 0..=MAX_FEE {
                let actual = market.pick(fee(p), &mut work);
                assert_eq!(actual, fresh(input, ceiling, fee(p), &mut cold));
                assert_eq!(actual.ok(), oracle(input, ceiling, fee(p)));
            }
        }
        assert_eq!((work.spans.get(), work.joins), (setup, 2));
        println!(
            "{runs:?}: retained {work:?}, fresh {cold:?}, bytes {}",
            size_of_val(&prepared) + size_of::<[Scratch; RUNS]>()
        );
        restart(input, &prepared);
        let mut update = Work::default();
        let mut spare = [Cut::default(); LIMIT * LIMIT];
        prepared
            .replace_first(replacement, &mut spare, &mut update)
            .unwrap();
        input.runs[0] = replacement;
        let revised = prepared
            .market(ROWS)
            .unwrap()
            .pick(fee(MAX_FEE), &mut update);
        assert_eq!(revised, fresh(input, ROWS, fee(MAX_FEE), &mut cold));
        assert_eq!(revised.ok(), oracle(input, ROWS, fee(MAX_FEE)));
        assert_eq!(update.joins, 1);
        assert_eq!(
            update.spans.get(),
            replacement.len() * (replacement.len() + 1) / 2
        );
        assert!(update.spans.get() < setup);
        println!("one leaf: {update:?}");
    }
}

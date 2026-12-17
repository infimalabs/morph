//! Two hard limits; equal entitlement to what was actually spent in each.
#[path = "support/snapshot.rs"]
pub mod snapshot;
#[path = "two_limits/witness.rs"]
mod witness;

use std::array::from_fn;

type Pair = [u64; 2];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Rule {
    FirstAxis,
    SecondAxis,
    Sum,
    Dominant,
    Private,
    WaitFirst,
    WaitSecond,
    TwoOfFive,
}
const RULES: [Rule; 7] = [
    Rule::FirstAxis,
    Rule::SecondAxis,
    Rule::Sum,
    Rule::Dominant,
    Rule::Private,
    Rule::WaitFirst,
    Rule::WaitSecond,
];

#[derive(Default)]
struct Task {
    turns: usize,
    debt: [i128; 2], // earned while offering a head, less the amount served
    peak: Pair,
    purse: Pair, // private credits in the same fractional units
}

// A common denominator for equal shares among 1..=n live files.
fn denominator(n: usize) -> u64 {
    (1..=n as u64).fold(1, |d, k| {
        let (mut a, mut b) = (d, k);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        d / a * k
    })
}

fn replay<const N: usize>(
    rule: Rule,
    cap: Pair,
    checkpoints: &[u64],
    cost: impl Fn(usize, usize) -> Option<Pair>,
    mut report: impl FnMut(u64, Pair, &[Task; N], usize),
) {
    let n = N as u64;
    let scale = denominator(N);
    let wait = matches!(rule, Rule::WaitFirst | Rule::WaitSecond | Rule::TwoOfFive);
    let mut tasks: [Task; N] = from_fn(|_| Task::default());
    let mut head: [_; N] = from_fn(|i| cost(i, 0));
    let mut total = [0; 2];
    let mut cursor = 0;
    for tick in 1..=*checkpoints.last().unwrap() {
        let mut left = cap;
        if rule == Rule::Private {
            for t in &mut tasks {
                for (p, c) in t.purse.iter_mut().zip(cap) {
                    *p = (*p + c).min(n * c);
                }
            }
        }
        loop {
            let mut best = None;
            let ready = head.iter().filter(|h| h.is_some()).count() as u64;
            for (i, task) in tasks.iter().enumerate() {
                let Some(c) = head[i] else { continue };
                if !wait
                    && (0..2).any(|r| {
                        c[r] > left[r] || (rule == Rule::Private && n * c[r] > task.purse[r])
                    })
                {
                    continue;
                }
                let debt = |r: usize| task.debt[r] * i128::from(cap[1 - r]);
                let score = match rule {
                    Rule::FirstAxis | Rule::WaitFirst => debt(0),
                    Rule::SecondAxis | Rule::WaitSecond => debt(1),
                    Rule::Sum => debt(0) + debt(1),
                    Rule::Dominant => debt(usize::from(c[1] * cap[0] > c[0] * cap[1])),
                    Rule::Private => -(((i + N - cursor) % N) as i128),
                    Rule::TwoOfFive => {
                        let b_next = witness::count_b(total[0] + 1) > witness::count_b(total[0]);
                        i128::from(i == usize::from(b_next))
                    }
                };
                if best.is_none_or(|(before, _)| score > before) {
                    best = Some((score, i));
                }
            }
            let Some((_, i)) = best else { break };
            let c = head[i].unwrap();
            if wait && (0..2).any(|r| c[r] > left[r]) {
                break; // preserve the chosen service sequence across the tick boundary
            }
            debug_assert_ne!(c, [0, 0]);
            for r in 0..2 {
                left[r] -= c[r];
                total[r] += c[r];
                if rule == Rule::Private {
                    tasks[i].purse[r] -= n * c[r];
                }
                let earn = i128::from((scale / ready) * c[r]);
                tasks[i].debt[r] -= i128::from(scale * c[r]);
                for (j, task) in tasks.iter_mut().enumerate() {
                    if head[j].is_some() {
                        task.debt[r] += earn;
                    }
                    let distance = u64::try_from(task.debt[r].abs()).unwrap();
                    task.peak[r] = task.peak[r].max(distance);
                }
            }
            tasks[i].turns += 1;
            head[i] = cost(i, tasks[i].turns);
            if rule == Rule::Private {
                cursor = (i + 1) % N;
            }
        }
        let remaining = head.iter().filter(|h| h.is_some()).count();
        if remaining == 0 || checkpoints.contains(&tick) {
            report(tick, total, &tasks, remaining);
        }
        if remaining == 0 {
            break;
        }
    }
}

fn table<const N: usize>(
    rules: &[Rule],
    cap: Pair,
    ticks: &[u64],
    cost: impl Fn(usize, usize) -> Option<Pair>,
) {
    let scale = denominator(N);
    println!(
        "cap/tick={cap:?}; peak[i][r] = largest |earned while ready - spent| after any call, in units of 1/{scale}; each live head earns an equal share of each charge; unused[r] = ticks * cap[r] - spent[r]."
    );
    for &rule in rules {
        replay(
            rule,
            cap,
            ticks,
            &cost,
            |t, total, tasks: &[Task; N], remaining| {
                let unused: Pair = from_fn(|r| cap[r] * t - total[r]);
                let calls: [_; N] = from_fn(|i| tasks[i].turns);
                let peak: [_; N] = from_fn(|i| tasks[i].peak);
                let status = if remaining == 0 { "drained" } else { "open" };
                println!(
                    "{rule:?} t={t} {status} calls={calls:?} spent={total:?} unused={unused:?} peak={peak:?}/{scale} live={remaining}"
                );
            },
        );
    }
}

fn main() {
    witness::show();
    println!("Two persistent tasks, calls A=[1,1], B=[1,2].");
    let ticks = [10, 100, 1000];
    table::<2>(&RULES, [4, 6], &ticks, |i, _| Some([1, 1 + i as u64]));
    table::<2>(&[Rule::TwoOfFive], [4, 6], &ticks, |i, _| {
        Some([1, 1 + i as u64])
    });
    println!(
        "Packing obstruction: A=[1,1], B=[1,4]; a fitting cheap call can bypass a blocked expensive head."
    );
    table::<2>(&RULES, [10, 6], &ticks, |i, _| Some([1, 1 + 3 * i as u64]));
    println!("Private-credit obstruction: A=[1,1], B=[1,3].");
    table::<2>(&[Rule::Private], [4, 8], &ticks, |i, _| {
        Some([1, 1 + 2 * i as u64])
    });

    let sources: [&[u8]; 3] = [
        ::std::include_bytes!("support/snapshot/calibration.txt"),
        ::std::include_bytes!("support/snapshot/transfer.txt"),
        snapshot::FIELD_RECORDS,
    ];
    let lines = sources.map(|s| {
        s.split_inclusive(|&b| b == b'\n')
            .map(|line| line.len() as u64)
            .collect::<Vec<_>>()
    });
    println!("One generated line costs its bytes and one slot.");
    let cap = [3072, 32];
    let bytes = sources.iter().map(|s| s.len() as u64).sum::<u64>();
    let slots = lines.iter().map(|v| v.len() as u64).sum::<u64>();
    println!(
        "Finish cannot precede tick {} by bytes or {} by slots. Compare tick 1 before any file drains.",
        bytes.div_ceil(cap[0]),
        slots.div_ceil(cap[1])
    );
    table::<3>(&RULES, cap, &[1, 16, 512], |i, k| {
        lines[i].get(k).map(|&bytes| [bytes, 1])
    });
}

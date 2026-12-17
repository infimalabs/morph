//! When a number must be picked blind, is the self-similar pick the safest?
//!
//! Every default is replayed on the same cases. Its miss in a case is its
//! cost over the least any pick could have cost there, where that is known
//! exactly, and otherwise over the least cost any listed default had. Both
//! are known only afterwards. The safest default has the smallest worst miss.

#[path = "blind/clock.rs"]
mod clock;
#[path = "blind/exact.rs"]
mod exact;
#[path = "blind/fickle.rs"]
mod fickle;
#[path = "blind/recommend.rs"]
mod recommend;
#[path = "blind/recorded.rs"]
mod recorded;
#[path = "blind/report.rs"]
mod report;
#[cfg(test)]
#[path = "blind/tests.rs"]
mod tests;
#[allow(dead_code)]
#[path = "day_ahead/week.rs"]
mod week;

/// A default one might pick knowing nothing: how each size follows the last.
#[derive(Clone, Copy)]
struct Ladder {
    name: &'static str,
    grow: fn(&[u64]) -> u64,
    /// The ratio where it is a plain fraction.
    plain: Option<(u64, u64)>,
}

/// The last size times a fraction, rounded up, and always at least one more.
fn scaled(rungs: &[u64], times: u64, per: u64) -> u64 {
    let last = rungs[rungs.len() - 1];
    (last * times).div_ceil(per).max(last + 1)
}

/// Golden and plastic among four plain ratios and a third self-similar one,
/// by rising ratio.
const LADDERS: [Ladder; 7] = [
    Ladder {
        name: "5:4",
        grow: |rungs| scaled(rungs, 5, 4),
        plain: Some((5, 4)),
    },
    // 1, 2, 3, 4, 5, 7, 9, 12: the sum of the second and third before.
    Ladder {
        name: "plastic",
        grow: |rungs| match rungs {
            [_, _, .., a, b, _] => a + b,
            _ => rungs.len() as u64 + 1,
        },
        plain: None,
    },
    Ladder {
        name: "3:2",
        grow: |rungs| scaled(rungs, 3, 2),
        plain: Some((3, 2)),
    },
    // 1, 2, 3, 5, 8: the sum of the last two.
    Ladder {
        name: "golden",
        grow: |rungs| match rungs {
            [.., a, b] => a + b,
            _ => 2,
        },
        plain: None,
    },
    Ladder {
        name: "doubling",
        grow: |rungs| scaled(rungs, 2, 1),
        plain: Some((2, 1)),
    },
    // 1, 2, 5, 12, 29: twice the last and the one before. Self-similar, and
    // neither golden nor plastic: the control for whether those two matter.
    Ladder {
        name: "silver",
        grow: |rungs| match rungs {
            [.., a, b] => a + 2 * b,
            _ => 2,
        },
        plain: None,
    },
    Ladder {
        name: "tripling",
        grow: |rungs| scaled(rungs, 3, 1),
        plain: Some((3, 1)),
    },
];
const PLASTIC: usize = 1;
const GOLDEN: usize = 3;
/// The golden split of one, as two late sizes of its ladder over their sum.
const ODDS: [u128; 2] = [610, 377];

impl Ladder {
    /// 1 and every later size up to `limit`.
    fn rungs(self, limit: u64) -> Vec<u64> {
        let mut rungs = vec![1];
        loop {
            let next = (self.grow)(&rungs);
            if next > limit {
                return rungs;
            }
            rungs.push(next);
        }
    }

    /// Its ratio: the plain fraction, or two late sizes of the ladder.
    fn ratio(self) -> (u64, u64) {
        self.plain.unwrap_or_else(|| {
            let rungs = self.rungs(1 << 60);
            (rungs[rungs.len() - 1], rungs[rungs.len() - 2])
        })
    }
}

/// The cost of every default in every case of one blind pick.
struct Pick {
    title: &'static str,
    counts: String,
    /// The ladders in order, then this pick's plain controls.
    names: Vec<String>,
    cases: Vec<String>,
    /// `cost[case][default]`, in units of `1 / unit`.
    cost: Vec<Vec<u128>>,
    /// What the least any pick at all could cost is, and that cost in each
    /// case, where it is known exactly.
    ideal: Option<(&'static str, Vec<u128>)>,
    unit: u128,
    /// What a default has to keep or do, and how much of it each listed
    /// default does, where that differs between them.
    work: Option<(&'static str, Vec<usize>)>,
    /// Whether the cases are few enough to print one by one.
    list: bool,
}

/// What one pick showed about the columns every pick shares.
struct Verdict {
    title: &'static str,
    safest: String,
    /// Worst miss in percent: the ladders, then mixed, then by lot.
    worst: Vec<f64>,
    /// Cases in which golden, and in which plastic, cost the most.
    most: [usize; 2],
    cases: usize,
}

/// How many of the picks came from the recorded week; the rest are constructed.
const RECORDED: usize = 5;

fn main() {
    let full = match std::env::args().nth(1).as_deref() {
        None => false,
        Some("--cases") => true,
        Some("--fickle") => return fickle::print(),
        Some("--recommend") => return recommend::print(),
        Some("--batch") => return recommend::batch::print(),
        _ => panic!("usage: blind [--cases | --fickle | --recommend | --batch]"),
    };
    println!("When a number must be picked blind, is the self-similar pick the safest one?");
    println!();
    println!("Each default is replayed on the same cases. Its miss in a case is its cost over the");
    println!("least any pick could have cost there, where that is known exactly, and otherwise");
    println!("over the least cost any listed default had. Both are known only afterwards. `mixed`");
    println!("uses the two fixed options named in each section, with odds 610:377; `by lot` picks");
    println!("a fixed option with equal odds. Both show expected cost. The safest listed default");
    println!("minimizes the worst miss among these cases. Each option is used as it stands.");
    println!();
    let rows = week::submits();
    let jobs: Vec<u64> = rows.iter().map(|row| row.iter().sum()).collect();
    let picks = [
        recorded::sizes(&jobs),
        recorded::windows(&jobs),
        recorded::limits(&jobs),
        recorded::split(&rows, false),
        recorded::split(&rows, true),
        exact::wait(),
        exact::reach(),
        exact::spread(),
    ];
    let verdicts: Vec<Verdict> = picks
        .iter()
        .map(|pick| pick.report(full, [GOLDEN, PLASTIC]))
        .collect();
    for pick in clock::picks(&jobs) {
        pick.report(full, [2, 3]);
    }
    println!(
        "Picks 9 and 10 use native settings, not ratios. Across-pick minimax ranks the seven fixed ratios applicable to picks 1–8; lotteries are shown alongside."
    );
    report_picks(&verdicts);
}

fn report_picks(verdicts: &[Verdict]) {
    let names: Vec<&str> = LADDERS.iter().map(|ladder| ladder.name).collect();
    let line = |title: &str, safest: &str, worst: &[f64]| {
        let shown: Vec<String> = worst.iter().map(|w| format!("{w:>9.2}")).collect();
        let (ladders, others) = shown.split_at(names.len());
        println!(
            "{title:45} | {safest:18} |{} |{}",
            ladders.concat(),
            others.concat()
        );
    };
    println!("== Across the picks: each default's worst miss, percent ==");
    let head: Vec<String> = names.iter().map(|name| format!("{name:>9}")).collect();
    println!(
        "{:45} | {:18} |{} |    mixed   by lot",
        "pick",
        "safest listed",
        head.concat()
    );
    for verdict in verdicts {
        line(verdict.title, &verdict.safest, &verdict.worst);
    }
    // The placing pick alone punishes every plain fraction; show the rest apart.
    let placing = verdicts.len() - 1;
    let over = |picks: &[Verdict]| -> Vec<f64> {
        let worst = |column: usize| picks.iter().map(|v| v.worst[column]).fold(0.0, f64::max);
        (0..names.len() + 2).map(worst).collect()
    };
    let safest = |worst: &[f64]| {
        let at = (0..names.len()).min_by(|&a, &b| worst[a].total_cmp(&worst[b]));
        at.expect("a ladder")
    };
    let (recorded, all) = (over(&verdicts[..RECORDED]), over(verdicts));
    let rest = over(&verdicts[..placing]);
    let [r, s, a] = [&recorded, &rest, &all].map(|worst| safest(worst));
    line(
        "worst on the recorded week, picks 1 to 5",
        names[r],
        &recorded,
    );
    line(
        "worst without the placing pick, picks 1 to 7",
        names[s],
        &rest,
    );
    line("worst anywhere, picks 1 to 8", names[a], &all);
    report_totals(verdicts, &names, [(&recorded, r), (&rest, s), (&all, a)]);
}

fn report_totals(
    verdicts: &[Verdict],
    names: &[&str],
    [(recorded, r), (rest, s), (all, a)]: [(&[f64], usize); 3],
) {
    let wins = |name: &str| verdicts.iter().filter(|v| v.safest == name).count();
    let most = |which: usize| verdicts.iter().map(|v| v.most[which]).sum::<usize>();
    let cases: usize = verdicts.iter().map(|v| v.cases).sum();
    println!();
    println!(
        "Golden is the safest listed default in {} of {} picks and plastic in {}.",
        wins("golden"),
        verdicts.len(),
        wins("plastic")
    );
    println!(
        "Smallest worst miss on the recorded week: {} at {:.2}%; golden {:.2}%, plastic {:.2}%.",
        names[r], recorded[r], recorded[GOLDEN], recorded[PLASTIC]
    );
    println!(
        "Smallest worst miss without the placing pick: {} at {:.2}%; golden {:.2}%, plastic {:.2}%.",
        names[s], rest[s], rest[GOLDEN], rest[PLASTIC]
    );
    println!(
        "Smallest worst miss anywhere: {} at {:.2}%; golden {:.2}%, plastic {:.2}%.",
        names[a], all[a], all[GOLDEN], all[PLASTIC]
    );
    println!(
        "Golden costs the most of the listed defaults in {} of {cases} cases and plastic in {}.",
        most(0),
        most(1)
    );
    println!(
        "Set by hand to run this trial: the seven ratios, change prices 0, 4, 16, 64, worker prices 0 and 16, a price of 720 for acting, sizes to 4096, counts to 1000, windows to one day. Set by a caller of any default: 0."
    );
}

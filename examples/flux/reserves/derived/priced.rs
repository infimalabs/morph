//! The derived menu moved only at midnight, when the completed-day ledger on
//! its acting ladder pays the discovery a move costs. Frozen before the
//! confirmation week is reduced.
use super::*;
use crate::trials::reserves::fixed_run;

/// The confirmation week, fixed before it is reduced or scored: local
/// midnight to local midnight, UTC−04.
pub(crate) const CONFIRMATION: (&str, &str) =
    ("1995-08-19T00:00:00-04:00", "1995-08-26T00:00:00-04:00");

/// Arms compared case by case, in print order.
const ARMS: [&str; 6] = [
    "priced",
    "edge",
    "strict window",
    "five stations",
    "fixed July",
    "wide lookback",
];

/// The promotion rule, zero margin, charged at 0.01 per shadow step. A
/// training tape on which priced charges more than edge vetoes promotion
/// before the confirmation week is opened; otherwise priced replaces edge only
/// if it charges strictly less than edge on the confirmation week.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Verdict<'a> {
    Vetoed(Vec<&'a str>),
    Open,
    Promote,
    Keep,
}

pub(crate) fn verdict<'a>(
    training: &[(&'a str, u128, u128)],
    confirmation: Option<(u128, u128)>,
) -> Verdict<'a> {
    let vetoes: Vec<&str> = training
        .iter()
        .filter(|&&(_, priced, edge)| priced > edge)
        .map(|&(trace, ..)| trace)
        .collect();
    match confirmation {
        _ if !vetoes.is_empty() => Verdict::Vetoed(vetoes),
        None => Verdict::Open,
        Some((priced, edge)) if priced < edge => Verdict::Promote,
        Some(_) => Verdict::Keep,
    }
}

/// Midnights at which the rule in force pointed at an end that priced did not
/// buy: that end's days cost no less than staying; they cost less, but not by
/// the fee on every day; the gain paid but `price_read` did not buy; or no
/// adjacent ladder exists.
#[derive(Clone, Copy, Default)]
struct Vetoes {
    loss: usize,
    fee: usize,
    read: usize,
    other: usize,
    floor: usize,
    bought: usize,
}

impl Vetoes {
    fn of(receipts: &[Receipt]) -> Self {
        let mut v = Self::default();
        for r in receipts {
            v.bought += usize::from(r.bought.is_some());
            let Some(d) = r.pointed.filter(|&d| r.bought != Some(d)) else {
                continue;
            };
            match r.quotes[d] {
                None => v.floor += 1,
                Some(q) if q.stay <= q.moved => v.loss += 1,
                Some(q) if q.advantage() <= 0 => v.fee += 1,
                Some(q) if !q.read.buy => v.read += 1,
                Some(_) => v.other += 1,
            }
        }
        v
    }

    fn add(&mut self, other: Self) {
        self.loss += other.loss;
        self.fee += other.fee;
        self.read += other.read;
        self.floor += other.floor;
        self.other += other.other;
        self.bought += other.bought;
    }
}

#[derive(Clone, Copy, Default)]
struct Row {
    arm: Arm,
    moves: usize,
    rungs: usize,
}

/// The work price, in bill units per shadow step, at which `a` and `b`
/// charge alike: (bill b − bill a) / (steps a − steps b). Signed; `a` is
/// cheaper below it when it takes more steps.
fn threshold(a: Arm, b: Arm) -> String {
    let steps = |arm: Arm| (arm.discovery + arm.score.shadow_steps) as i128;
    let db = b.score.bill as i128 - a.score.bill as i128;
    let dw = steps(a) - steps(b);
    match (dw.cmp(&0), db.cmp(&0)) {
        (std::cmp::Ordering::Equal, std::cmp::Ordering::Equal) => "tie at every price".into(),
        (std::cmp::Ordering::Equal, _) => {
            format!(
                "no crossing; {} always cheaper",
                if db > 0 { "priced" } else { "rival" }
            )
        }
        _ => {
            let (n, den, side) = if dw > 0 {
                (db, dw, "below")
            } else {
                (-db, -dw, "above")
            };
            format!("tie {n}/{den}; priced cheaper {side} (prices >= 0)")
        }
    }
}

fn print_thresholds(prefix: std::fmt::Arguments<'_>, rows: &[Row; 6]) {
    for (name, rival) in ARMS[1..].iter().zip(&rows[1..]) {
        println!(
            "{prefix} | priced vs {name} | {}",
            threshold(rows[0].arm, rival.arm)
        );
    }
}

fn rows(jobs: &[u64], warm: u64, price: u64, reserve: u64) -> ([Row; 6], Vec<Receipt>) {
    let derived = |moves| {
        let (score, rule) = run(jobs, warm, price, Placement::Cubic, moves);
        let row = Row {
            arm: Arm {
                score,
                discovery: rule.discovery,
            },
            moves: rule.recentred,
            rungs: rule.rungs(),
        };
        (row, rule)
    };
    let (priced, rule) = derived(Moves::Priced);
    let plain = |score: Score, rungs| Row {
        arm: Arm::from(score),
        moves: 0,
        rungs,
    };
    let held = Score::new(fixed_run(jobs, warm, reserve), price, 0);
    (
        [
            priced,
            derived(Moves::Edge).0,
            derived(Moves::Window).0,
            plain(lookback(jobs, warm, price, &study::FIVE), study::FIVE.len()),
            plain(held, 1),
            plain(lookback(jobs, warm, price, &study::WIDE), study::WIDE.len()),
        ],
        rule.receipts,
    )
}

fn print_vetoes(prefix: &str, v: Vetoes) {
    println!(
        "{prefix} | purchases {} | pointed end not bought: no gain {}, gain within fee {}, read {}, other direction preferred {}, floor {}",
        v.bought, v.loss, v.fee, v.read, v.other, v.floor
    );
}

/// Print every case and the totals for this tape.
fn compare(trace: &str, jobs: &[u64], reserve: u64) -> [Row; 6] {
    println!(
        "{trace} | warm-up | move price | arm | bill | waiting | moves | rungs | online steps | discovery steps | charged | regret"
    );
    let mut totals = [Row::default(); 6];
    let mut vetoes = Vetoes::default();
    for warm in WARM {
        for price in MOVES {
            let (case, receipts) = rows(jobs, warm, price, reserve);
            let best = case.iter().map(|row| row.arm.charged()).min().unwrap();
            for ((name, row), total) in ARMS.iter().zip(&case).zip(&mut totals) {
                let Row { arm, moves, rungs } = *row;
                println!(
                    "{trace} | {warm} | {price} | {name} | {} | {} | {moves} | {rungs} | {} | {} | {} | {}",
                    arm.score.bill,
                    arm.score.service.waited,
                    arm.score.shadow_steps,
                    arm.discovery,
                    hundredths(arm.charged()),
                    hundredths(arm.charged() - best)
                );
                total.arm.add(arm);
                total.moves += moves;
            }
            for r in receipts.iter().filter(|r| r.bought.is_some()) {
                let d = r.bought.unwrap();
                let q = r.quotes[d].unwrap();
                println!(
                    "{trace} | {warm} | {price} | receipt | day {} | {} | stay {} | moved {} | fee {} x {} days | gain {} | price_read stop {} informed {}",
                    r.minute / DAY,
                    ["down", "up"][d],
                    q.stay,
                    q.moved,
                    q.fee,
                    q.days,
                    q.advantage(),
                    q.read.stop,
                    q.read.informed
                );
            }
            let v = Vetoes::of(&receipts);
            vetoes.add(v);
            print_vetoes(&format!("{trace} | {warm} | {price} | priced"), v);
            print_thresholds(format_args!("{trace} | {warm} | {price}"), &case);
        }
    }
    println!(
        "{trace} totals | arm | bill | waiting | moves | online steps | discovery steps | charged"
    );
    for (name, row) in ARMS.iter().zip(&totals) {
        let arm = row.arm;
        println!(
            "{trace} totals | {name} | {} | {} | {} | {} | {} | {}",
            arm.score.bill,
            arm.score.service.waited,
            row.moves,
            arm.score.shadow_steps,
            arm.discovery,
            hundredths(arm.charged())
        );
    }
    print_vetoes(&format!("{trace} totals | priced"), vetoes);
    print_thresholds(format_args!("{trace} totals"), &totals);
    totals
}

pub(crate) fn print() -> Result<(), String> {
    training().map(|_| ())
}

type Totals = Vec<(&'static str, u128, u128)>;

fn training() -> Result<(u64, Totals), String> {
    let training = recording::counts(study::TRAIN)?;
    let holdout = recording::counts(study::HOLDOUT)?;
    let tapes = [
        ("Google", crate::google_minutes()?),
        ("Helios", super::super::helios()?),
        ("NASA July 1–7", training),
        ("NASA July 8–14", holdout),
    ];
    let (reserve, _) = nasa::select(&tapes[2].1);
    let (from, to) = CONFIRMATION;
    println!(
        "Priced midnight menus on training only. Rows are equally weighted completed days on the acting ladder. Stay sums the fixed-rung shadow increments for the issued choices, not the carried live bill. Down/up use the bottom/top shadows. A direction must beat stay on average by more than its missing candidate-minutes at 0.01 each; price_read over all three columns must also buy. The day label is perfect information about these past rows, not a signal discovery delivers. Strict window pays to maintain both adjacent ladders; at midnight their cheapest rungs must strictly beat the current minimum over the newly selected lookback. Lower bill wins, down on a tie between improvements. Charged includes discovery and online work; regret is relative to the cheapest charged case."
    );
    let mut pooled = [Row::default(); 6];
    let totals: Vec<(&str, u128, u128)> = tapes
        .iter()
        .map(|(trace, jobs)| {
            let rows = compare(trace, jobs, reserve);
            for (all, row) in pooled.iter_mut().zip(&rows) {
                all.arm.add(row.arm);
            }
            (*trace, rows[0].arm.charged(), rows[1].arm.charged())
        })
        .collect();
    print_thresholds(format_args!("All training"), &pooled);
    let rule = match verdict(&totals, None) {
        Verdict::Vetoed(on) => format!(
            "vetoed by training: priced charged above edge on {}",
            on.join(", ")
        ),
        Verdict::Open => "open: no training veto".into(),
        _ => unreachable!("no confirmation input"),
    };
    println!(
        "Frozen protocol: fixed July {reserve}; work 0.01 per step; zero margin; confirmation week {from} to {to}, scored once by the dependent task, no retuning. Training: {rule}."
    );
    Ok((reserve, totals))
}

pub(crate) fn confirmation() -> Result<(), String> {
    let week = recording::counts(recording::AUGUST[2])?;
    let (reserve, training) = training()?;
    let rows = compare("NASA August 19–25", &week, reserve);
    let result = (rows[0].arm.charged(), rows[1].arm.charged());
    println!(
        "Confirmation: priced {}, edge {}; frozen decision: {:?}",
        hundredths(result.0),
        hundredths(result.1),
        verdict(&training, Some(result))
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quote(rows: &[[u64; 3]], column: usize, fee: u64) -> Option<Quote> {
        Quote::new(rows, column, fee)
    }

    #[test]
    fn a_gain_equal_to_its_fee_buys_nothing_and_one_hundredth_more_buys() {
        // Up totals 800 against stay 1000 over two days; the days disagree,
        // so naming the day is worth 600 and price_read buys at either fee.
        let rows = [[900, 2000, 100], [100, 2000, 700]];
        let tie = quote(&rows, 2, 100).unwrap();
        assert_eq!((tie.advantage(), tie.read.buy), (0, true));
        assert_eq!(purchase([None, Some(tie)], Gate::Read), None);
        let paid = quote(&rows, 2, 99).unwrap();
        assert_eq!((paid.advantage(), paid.read.buy), (2, true));
        assert_eq!(purchase([None, Some(paid)], Gate::Read), Some(1));
    }

    #[test]
    fn a_read_that_buys_cannot_move_a_fixed_direction_that_misses_its_fee() {
        // Up wins one day and loses the other by the same amount.
        let rows = [[0, 1000, 1000], [1000, 1000, 0]];
        let q = quote(&rows, 2, 1).unwrap();
        assert!(q.read.buy);
        assert_eq!(q.advantage(), -2);
        assert_eq!(purchase([quote(&rows, 1, 1), Some(q)], Gate::Read), None);
    }

    #[test]
    fn zero_information_rows_never_buy() {
        // Identical days: the read is worth nothing, even when up wins each.
        let same = [[500, 900, 300]; 3];
        let q = quote(&same, 2, 0).unwrap();
        assert_eq!((q.advantage(), q.read.buy), (600, false));
        assert_eq!(purchase([quote(&same, 1, 0), Some(q)], Gate::Read), None);
        // One completed day is always zero information.
        assert!(!quote(&[[900, 0, 0]], 1, 0).unwrap().read.buy);
        assert!(quote(&[], 1, 0).is_none());
    }

    #[test]
    fn equal_paying_directions_buy_down() {
        let rows = [[900, 100, 100], [100, 700, 700]];
        let [down, up] = [1, 2].map(|c| quote(&rows, c, 0));
        assert_eq!(down.unwrap().advantage(), up.unwrap().advantage());
        assert_eq!(purchase([down, up], Gate::Read), Some(0));
    }

    #[test]
    fn a_returning_rung_is_charged_only_its_gap() {
        let mut rule = Derived::new(Placement::Cubic, Moves::Priced, 1, 4);
        rule.arrivals = (0..3 * DAY as u64).map(|t| 20 + t % 41).collect();
        rule.place_start(40 * DAY as u64);
        for _ in 0..DAY {
            rule.advance();
        }
        let home = rule.middle;
        let old: Vec<u64> = rule.acting(home);
        let up = rule.shifted(home, true);
        let fresh = rule.missing(up);
        let before = rule.discovery;
        rule.place(up);
        assert_eq!(rule.discovery - before, fresh);
        let kept: Vec<u64> = rule.ladder.iter().map(|&i| rule.rungs[i].reserve).collect();
        for _ in 0..90 {
            rule.advance();
        }
        // Each old reserve the up ladder dropped missed exactly 90 minutes.
        let dropped = old.iter().filter(|r| !kept.contains(r)).count();
        assert!(dropped > 0);
        assert_eq!(rule.missing(home), 90 * dropped);
        let before = rule.discovery;
        rule.place(home);
        assert_eq!(rule.discovery - before, 90 * dropped);
    }

    #[test]
    fn training_vetoes_before_the_confirmation_week_is_opened() {
        let clean = [("a", 10, 10), ("b", 9, 10)];
        assert_eq!(verdict(&clean, None), Verdict::Open);
        assert_eq!(verdict(&clean, Some((9, 10))), Verdict::Promote);
        assert_eq!(verdict(&clean, Some((10, 10))), Verdict::Keep);
        let lost = [("a", 11, 10), ("b", 9, 10)];
        assert_eq!(verdict(&lost, Some((1, 10))), Verdict::Vetoed(vec!["a"]));
    }

    /// Bursts every `every` minutes, doubling on odd days, after a flat warm-up.
    fn bursts(every: usize, burst: u64) -> Vec<u64> {
        let mut jobs = vec![10; DAY];
        for d in 0..6 {
            jobs.extend((0..DAY).map(|t| {
                if t % every == 0 {
                    burst * (1 + d % 2)
                } else {
                    10
                }
            }));
        }
        jobs
    }

    #[test]
    fn a_replay_buys_only_a_paying_direction_and_charges_its_fee_as_discovery() {
        let (_, rule) = run(&bursts(11, 60), 10, 16, Placement::Cubic, Moves::Priced);
        let bought: Vec<&Receipt> = rule
            .receipts
            .iter()
            .filter(|r| r.bought.is_some())
            .collect();
        assert_eq!(bought.len(), 1);
        let r = bought[0];
        let q = r.quotes[r.bought.unwrap()].unwrap();
        assert!(q.advantage() > 0 && q.read.buy && q.days >= 2);
        // midnight() asserts the move's discovery equals the quoted fee.
        assert_eq!(rule.recentred, 1);
    }

    #[test]
    fn the_read_vetoes_an_up_ladder_that_wins_every_day() {
        // Up beats staying by far more than its fee, but every day agrees, so
        // naming the day is worth too little and nothing is bought.
        let (_, rule) = run(&bursts(7, 100), 10, 16, Placement::Cubic, Moves::Priced);
        assert!(rule.receipts.iter().all(|r| r.bought.is_none()));
        let v = Vetoes::of(&rule.receipts);
        assert_eq!((v.loss, v.fee, v.read), (0, 0, 5));
        let best = rule
            .receipts
            .iter()
            .filter_map(|r| r.quotes[1])
            .map(|q| q.advantage())
            .max();
        assert!(best.unwrap() > 1_000_000);
    }

    #[test]
    fn a_midnight_pointer_without_a_paying_day_buys_nothing() {
        let jobs = bursts(3, 60);
        let (_, priced) = run(&jobs, 10, 4, Placement::Cubic, Moves::Priced);
        let v = Vetoes::of(&priced.receipts);
        assert_eq!((v.bought, v.loss, v.fee, v.read), (0, 3, 2, 0));
    }

    #[test]
    fn a_third_column_can_pay_for_information_when_up_always_beats_stay() {
        let rows = [[100, 0, 80], [100, 100, 0]];
        let quotes = [quote(&rows, 1, 0), quote(&rows, 2, 0)];
        assert!(quotes.into_iter().flatten().all(|q| q.passes(Gate::Read)));
        let bought = purchase(quotes, Gate::Read);
        assert_eq!(bought, Some(1));
        let v = Vetoes::of(&[Receipt {
            minute: 2 * DAY,
            middle: Center::Scale(0.0),
            pointed: Some(0),
            row: rows[1],
            ends: [rows[1][1], rows[1][2]],
            beside_online: 0,
            beside_discovery: 0,
            quotes,
            bought,
        }]);
        assert_eq!((v.other, v.read), (1, 0));
    }

    #[test]
    fn marginal_prices_separate_identical_parallel_and_crossing_bills() {
        let arm = |bill, work| Arm {
            score: Score {
                bill,
                shadow_steps: work,
                ..Score::default()
            },
            discovery: 0,
        };
        let a = arm(10, 10);
        assert_eq!(threshold(a, a), "tie at every price");
        assert_eq!(
            threshold(a, arm(9, 10)),
            "no crossing; rival always cheaper"
        );
        assert_eq!(
            threshold(a, arm(11, 10)),
            "no crossing; priced always cheaper"
        );
        assert_eq!(
            threshold(a, arm(12, 9)),
            "tie 2/1; priced cheaper below (prices >= 0)"
        );
        assert_eq!(
            threshold(a, arm(8, 11)),
            "tie 2/1; priced cheaper above (prices >= 0)"
        );
        assert_eq!(
            threshold(a, arm(8, 9)),
            "tie -2/1; priced cheaper below (prices >= 0)"
        );
    }

    #[test]
    fn a_strict_move_compares_all_three_minima_on_the_renewed_window() {
        let mut rule = Derived::new(Placement::Cubic, Moves::Window, 1, 4);
        for _ in 0..DAY {
            rule.choose(Some(20));
        }
        assert_eq!(rule.discovery, DAY * (LOOKS + rule.live.len()));
        let inside = rule.ladder[2];
        // The inner ends can overlap after rounding. Use the exclusive outer
        // rungs to give the two directions different five-minute costs.
        let outside = [rule.neighbors[0][0], *rule.neighbors[1].last().unwrap()];
        // Same observations over a positive elapsed interval. A tie picks an
        // acting edge but cannot authorize a move.
        for rung in &mut rule.rungs {
            rung.prefix[DAY - 5] = 0;
            rung.prefix[DAY - 1] = 20;
            rung.prefix[DAY] = 30;
        }
        rule.selector.rule = 0; // one minute
        assert_eq!(rule.choices([0]), [0]);
        assert_eq!(rule.cheaper_neighbor(), None);
        // Interior costs 8 in the last minute; both foreign rungs cost 5.
        // Over five minutes the up rung costs 10 against down's 25.
        rule.rungs[inside].prefix[DAY] = 28;
        rule.rungs[outside[0]].prefix[DAY] = 25;
        rule.rungs[outside[1]].prefix[DAY - 1] = 5;
        rule.rungs[outside[1]].prefix[DAY] = 10;
        assert_eq!(rule.choices([0]), [2]);
        assert_eq!(rule.cheaper_neighbor(), Some(0));
        rule.selector
            .observe(|i, _| if i == 1 { 0 } else { u64::MAX.into() });
        rule.selector.renew();
        assert_eq!(look(rule.selector.rule), 5);
        assert_eq!(rule.cheaper_neighbor(), Some(1));
    }

    #[test]
    fn strict_window_pays_for_live_neighbors_and_only_moves_at_midnight() {
        let mut rule = Derived::new(Placement::Cubic, Moves::Window, 10, 4);
        let mut online = 0;
        let mut discovery = 0;
        // Independent per-reserve count of delivered candidate-minutes.
        let mut seen = std::collections::BTreeMap::new();
        for jobs in bursts(11, 60) {
            let now = rule.now;
            let moves = rule.recentred;
            if now >= DAY {
                online += LOOKS + rule.live.len();
                for &i in &rule.live {
                    *seen.get_mut(&rule.rungs[i].reserve).unwrap() += 1;
                }
            }
            rule.choose(Some(jobs));
            if now == 0 && rule.now == DAY {
                discovery += DAY * LOOKS;
            }
            if (now == 0 && rule.now == DAY) || moves != rule.recentred {
                assert!(rule.now.is_multiple_of(DAY));
                for &i in &rule.live {
                    let previous = seen.insert(rule.rungs[i].reserve, rule.now).unwrap_or(0);
                    discovery += rule.now - previous;
                }
            }
        }
        assert!(rule.recentred > 0);
        assert_eq!((rule.online, rule.discovery), (online, discovery));
    }
}

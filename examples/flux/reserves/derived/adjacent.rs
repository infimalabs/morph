//! The derived menu moved only at midnight, priced on the bill each adjacent
//! ladder's own selector would have issued that day. Both neighbours stay
//! live beside the acting ladder, and their shadow steps are the price of the
//! column.
use super::*;

const GATES: [(&str, Gate); 3] = [
    ("gain", Gate::Gain),
    ("read", Gate::Read),
    ("backward", Gate::Backward),
];

/// Arms compared case by case, in print order: the three gates, then the
/// frozen fixed-end priced arm, edge and strict window.
const ARMS: [&str; 6] = [
    "adjacent gain",
    "adjacent read",
    "adjacent backward",
    "frozen priced",
    "edge",
    "strict window",
];

const ADJACENT: usize = GATES.len();

#[derive(Clone, Copy, Default)]
struct Row {
    arm: Arm,
    moves: usize,
    /// Neighbour work on policy paths and non-acting rungs, including the last partial day.
    obtained: usize,
}

/// On one arm's receipts, how often another gate would decide otherwise:
/// it buys where this arm bought nothing or bought elsewhere (`adds`), or it
/// declines what this arm bought (`removes`).
#[derive(Clone, Copy, Default)]
struct Changes {
    adds: usize,
    removes: usize,
}

fn changes(receipts: &[Receipt], gate: Gate) -> Changes {
    let mut c = Changes::default();
    for r in receipts {
        let other = purchase(r.quotes, gate);
        if other != r.bought {
            c.adds += usize::from(other.is_some());
            c.removes += usize::from(r.bought.is_some());
        }
    }
    c
}

/// The work price, in bill units per shadow step, at which `a` and `b`
/// charge alike: (bill b − bill a) / (steps a − steps b). Signed; `a` is
/// cheaper below it when it takes more steps.
fn tie(a: Arm, b: Arm) -> String {
    let steps = |arm: Arm| (arm.discovery + arm.score.shadow_steps) as i128;
    let db = b.score.bill as i128 - a.score.bill as i128;
    let dw = steps(a) - steps(b);
    match (db, dw) {
        (0, 0) => "tie at every price".into(),
        (_, 0) => format!("never: bills differ by {}", -db),
        _ => format!("{db}/{dw}"),
    }
}

fn rows(jobs: &[u64], warm: u64, price: u64) -> ([Row; 6], [Vec<Receipt>; ADJACENT]) {
    let derived = |moves| {
        let (score, rule) = run(jobs, warm, price, Placement::Cubic, moves);
        let row = Row {
            arm: Arm {
                score,
                discovery: rule.discovery,
            },
            moves: rule.recentred,
            obtained: rule.beside_online
                + rule.beside_discovery
                + rule
                    .receipts
                    .iter()
                    .map(|r| r.beside_online + r.beside_discovery)
                    .sum::<usize>(),
        };
        (row, rule.receipts)
    };
    let adjacent = GATES.map(|(_, gate)| derived(Moves::Adjacent(gate)));
    let [a, b, c] = adjacent.each_ref().map(|(row, _)| *row);
    (
        [
            a,
            b,
            c,
            derived(Moves::Priced).0,
            derived(Moves::Edge).0,
            derived(Moves::Window).0,
        ],
        adjacent.map(|(_, receipts)| receipts),
    )
}

fn print_receipt(prefix: &str, r: &Receipt) {
    println!(
        "{prefix} | midnight {} | issued {} | neighbour work counted once: online {} discovery {}",
        r.minute / DAY,
        r.row[0],
        r.beside_online,
        r.beside_discovery,
    );
    for (d, direction) in ["down", "up"].into_iter().enumerate() {
        let Some(q) = r.quotes[d] else {
            println!("{prefix} | {direction} | absent | fixed end {}", r.ends[d]);
            continue;
        };
        let decision = if r.bought == Some(d) { "buy" } else { "refuse" };
        println!(
            "{prefix} | {direction} | {decision} | adjacent issued {} | fixed end {} | stay sum {} | moved sum {} | fee {} | days {} | gain sum {} | read buys {} | backward {}",
            r.row[1 + d],
            r.ends[d],
            q.stay,
            q.moved,
            q.fee,
            q.days,
            q.advantage(),
            q.read.buy,
            q.backward,
        );
    }
}

fn print_changes(prefix: &str, changes: &[[Changes; ADJACENT]; ADJACENT]) {
    for ((name, _), row) in GATES.iter().zip(changes) {
        let mut line = format!("{prefix} | on {name} receipts");
        for ((other, _), c) in GATES.iter().zip(row) {
            write!(line, " | {other} adds {} removes {}", c.adds, c.removes).unwrap();
        }
        println!("{line}");
    }
}

fn print_ties(prefix: &str, rows: &[Row; 6]) {
    for (name, row) in ARMS.iter().zip(rows).take(ADJACENT) {
        let mut line = format!("{prefix} | {name} ties");
        for (other, against) in ARMS.iter().zip(rows).skip(ADJACENT) {
            write!(line, " | {other} {}", tie(row.arm, against.arm)).unwrap();
        }
        println!("{line}");
    }
}

fn compare(trace: &str, jobs: &[u64]) {
    println!(
        "{trace} | warm-up | move price | arm | bill | waiting | moves | online steps | discovery steps | neighbour steps | charged | regret"
    );
    let mut totals = [Row::default(); 6];
    let mut moved = [[Changes::default(); ADJACENT]; ADJACENT];
    for warm in WARM {
        for price in MOVES {
            let prefix = format!("{trace} | {warm} | {price}");
            let (case, receipts) = rows(jobs, warm, price);
            let best = case.iter().map(|row| row.arm.charged()).min().unwrap();
            for ((name, row), total) in ARMS.iter().zip(&case).zip(&mut totals) {
                let Row {
                    arm,
                    moves,
                    obtained,
                } = *row;
                println!(
                    "{prefix} | {name} | {} | {} | {moves} | {} | {} | {obtained} | {} | {}",
                    arm.score.bill,
                    arm.score.service.waited,
                    arm.score.shadow_steps,
                    arm.discovery,
                    hundredths(arm.charged()),
                    hundredths(arm.charged() - best)
                );
                total.arm.add(arm);
                total.moves += moves;
                total.obtained += obtained;
            }
            let mut case_moved = [[Changes::default(); ADJACENT]; ADJACENT];
            for (g, own) in receipts.iter().enumerate() {
                for r in own {
                    print_receipt(&format!("{prefix} | {}", ARMS[g]), r);
                }
                for (h, (_, gate)) in GATES.iter().enumerate() {
                    let c = changes(own, *gate);
                    case_moved[g][h] = c;
                    moved[g][h].adds += c.adds;
                    moved[g][h].removes += c.removes;
                }
            }
            print_changes(&prefix, &case_moved);
            print_ties(&prefix, &case);
        }
    }
    println!(
        "{trace} totals | arm | bill | waiting | moves | online steps | discovery steps | neighbour steps | charged"
    );
    for (name, row) in ARMS.iter().zip(&totals) {
        let arm = row.arm;
        println!(
            "{trace} totals | {name} | {} | {} | {} | {} | {} | {} | {}",
            arm.score.bill,
            arm.score.service.waited,
            row.moves,
            arm.score.shadow_steps,
            arm.discovery,
            row.obtained,
            hundredths(arm.charged())
        );
    }
    print_changes(&format!("{trace} totals"), &moved);
    print_ties(&format!("{trace} totals"), &totals);
}

pub(crate) fn print() -> Result<(), String> {
    let tapes = [
        ("Google", crate::google_minutes()?),
        ("Helios", super::super::helios()?),
        ("NASA July 1–7", recording::counts(study::TRAIN)?),
        ("NASA July 8–14", recording::counts(study::HOLDOUT)?),
    ];
    println!(
        "Adjacent midnight menus on training only. Each live ladder renews its lookback on its own six policy paths. Gain requires mean stay minus mean adjacent issued bill to strictly exceed the discovery fee; read also requires price_read to buy, backward also requires positive fee-adjusted gain on every newest-first prefix. Receipts use hundredths. The fee is the move's missing fixed-reserve candidate-minutes at 0.01 each, including dormant gaps. Neighbour work includes policy paths and non-acting fixed reserves, and is already inside online and discovery. Charged adds 0.01 per step; regret is charged minus the case's best."
    );
    for (trace, jobs) in &tapes {
        compare(trace, jobs);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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

    /// Independent full-history prefixes and six literal policy paths. The
    /// fixed reserves have existed since launch; this menu's policy paths
    /// began at `start`. Return the last day bill and its pre-day rule.
    fn apart(rule: &Derived, reserves: &[u64], start: usize, minute: usize) -> (u128, usize) {
        let costs: Vec<Vec<u128>> = reserves
            .iter()
            .map(|&reserve| {
                let mut pool = Pool::with_warmup(rule.warm as usize);
                let mut sums = vec![0];
                for (t, &jobs) in rule.arrivals[..minute].iter().enumerate() {
                    let cost = step(&mut pool, reserve, rule.warm, t, jobs).cost(rule.price);
                    sums.push(sums[t] + cost);
                }
                sums
            })
            .collect();
        let mut pools =
            std::array::from_fn::<_, LOOKS, _>(|_| Pool::with_warmup(rule.warm as usize));
        let mut totals = [0u128; LOOKS];
        let mut active = 0;
        let mut last = 0;
        let mut issued = 0;
        for t in start..minute {
            if t == minute - DAY {
                last = active;
            }
            for (i, pool) in pools.iter_mut().enumerate() {
                let from = t.saturating_sub(look(i));
                let k = (0..costs.len())
                    .min_by_key(|&k| {
                        if t == 0 {
                            u128::from(reserves[k].abs_diff(FIRST))
                        } else {
                            costs[k][t] - costs[k][from]
                        }
                    })
                    .unwrap();
                if i == active && t >= minute - DAY {
                    issued += costs[k][t + 1] - costs[k][t];
                }
                totals[i] +=
                    step(pool, reserves[k], rule.warm, t, rule.arrivals[t]).cost(rule.price);
            }
            if (t + 1).is_multiple_of(DAY) {
                active = (0..LOOKS).min_by_key(|&i| totals[i]).unwrap();
            }
        }
        (issued, last)
    }

    #[test]
    fn each_adjacent_column_is_its_ladders_own_selector_replayed_apart() {
        let (_, mut rule) = run(
            &bursts(3, 100),
            10,
            16,
            Placement::Cubic,
            Moves::Adjacent(Gate::Gain),
        );
        let receipts = rule.receipts.clone();
        let mut checked = 0;
        let (mut acting_start, mut neighbor_start) = (0, 0);
        let mut diverged = false;
        for r in &receipts {
            let acting = rule.acting(r.middle);
            let (bill, active) = apart(&rule, &acting, acting_start, r.minute);
            assert_eq!(u128::from(r.row[0]), 100 * bill);
            for (d, next) in rule.beyond(r.middle).into_iter().enumerate() {
                let Some(next) = next else {
                    assert_eq!(r.row[1 + d], 0);
                    continue;
                };
                let reserves = rule.acting(next);
                let (bill, other) = apart(&rule, &reserves, neighbor_start, r.minute);
                assert_eq!(u128::from(r.row[1 + d]), 100 * bill);
                diverged |= other != active;
                checked += 1;
            }
            if r.bought.is_some() {
                acting_start = neighbor_start;
                neighbor_start = r.minute;
            }
        }
        assert!(checked >= 2 * receipts.len() - 1 && receipts.iter().any(|r| r.bought.is_some()));
        assert!(
            diverged,
            "the neighbour must actually learn a different rule"
        );
        // The neighbours' shadows were paid for, and differ from the fixed ends.
        assert!(receipts.iter().all(|r| r.beside_online > 0));
        assert!(receipts.iter().any(|r| r.row[1..] != r.ends));
    }

    #[test]
    fn gates_compared_on_one_arms_receipts_count_what_each_changes() {
        let (_, rule) = run(
            &bursts(3, 100),
            10,
            16,
            Placement::Cubic,
            Moves::Adjacent(Gate::Read),
        );
        let bought = rule.receipts.iter().filter(|r| r.bought.is_some()).count();
        assert!(bought < rule.receipts.len());
        let own = changes(&rule.receipts, Gate::Read);
        assert_eq!((own.adds, own.removes), (0, 0));
        // Gain alone buys on midnights the read declined; it never declines
        // what the read bought, since the read adds a condition.
        let gain = changes(&rule.receipts, Gate::Gain);
        assert!(gain.adds > 0);
        assert_eq!(gain.removes, 0);
    }

    #[test]
    fn the_backward_read_refuses_a_gain_carried_by_old_days() {
        // Up wins big on the oldest day and loses on the newest two: the
        // total pays its fee, the newest suffix does not.
        let rows = [[3000, 0, 0], [100, 0, 300], [100, 0, 300]];
        let q = Quote::new(&rows, 2, 10).unwrap();
        assert!(q.passes(Gate::Gain));
        assert!(!q.passes(Gate::Backward));
        // Identical winning days: backward buys where the read cannot.
        let steady = [[400, 0, 100]; 3];
        let q = Quote::new(&steady, 2, 10).unwrap();
        assert!(q.passes(Gate::Backward) && !q.passes(Gate::Read));
    }
}

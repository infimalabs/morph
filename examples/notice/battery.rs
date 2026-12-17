//! Follow one class swap from a sender, across four desks, to eight service slots.
use super::{
    FRACTION, Host, Jobs, LEVELS, Level, Rule, Split, doubling, host, replay, trial, whole,
};
use crate::probe::{Probe, gain};
use crate::week;
#[path = "../branch_capacity/fill.rs"]
mod fill;

const HOUR: usize = 60;
const TURN: usize = HOUR / 2;
const SLOTS: u64 = 8;

fn print_levels(name: &str, levels: [Level; LEVELS], price: u64) {
    print!("   {name}: {:?} |", levels.map(|level| level.notices));
    for level in levels {
        match level.first {
            Some(t) => print!(" {}", t - TURN),
            None => print!(" –"),
        }
    }
    let bill = levels
        .iter()
        .map(|l| trial::bill(l.job_bits, l.notices, u128::from(price) << FRACTION))
        .sum();
    println!(" | {} bits (rounded)", whole(bill));
}

pub(crate) fn print(price: u64) {
    let mut rows = week::minutes();
    let recorded: [Jobs; HOUR] = std::array::from_fn(|_| rows.next().expect("one recorded hour"));
    let mut changed = recorded;
    for jobs in &mut changed[TURN..] {
        jobs.swap(1, 3);
    }
    fn total(row: Jobs) -> u64 {
        row.into_iter().sum()
    }
    let offered: u64 = recorded.iter().copied().map(total).sum();
    let rungs = doubling(HOUR);
    let original = host(&recorded, &rungs);
    let sender = host(&changed, &rungs);
    let prices = [price; LEVELS];
    let seats = |model: Split| fill::fill(SLOTS, model.parts());
    let service = |t: usize, grant: Jobs| {
        grant
            .into_iter()
            .zip(changed[t])
            .map(|(slots, jobs)| slots.min(jobs))
            .sum::<u64>()
    };

    print_swap(&recorded, &changed, &original, &sender);
    print_chain(price);

    // What the last desk would assign with the same rule and no swap. Compare decisions,
    // not the payload's tag: unequal forecasts can round to the very same eight slots.
    let mut unchanged = [[0; 4]; HOUR];
    replay(
        &recorded,
        &original,
        Rule::Loop,
        prices,
        None,
        |t, split| {
            unchanged[t] = seats(split);
        },
    );
    let mut first_move = None;
    let mut served = [0u64; 3];
    for (arm, (name, rule)) in [
        ("priced", Rule::Loop),
        ("always", Rule::Always),
        ("hold", Rule::Never),
    ]
    .into_iter()
    .enumerate()
    {
        let levels = replay(
            &changed,
            &sender,
            rule,
            prices,
            Some((TURN, &original)),
            |t, split| {
                let grant = seats(split);
                if matches!(rule, Rule::Loop) && first_move.is_none() && grant != unchanged[t] {
                    first_move = Some((t, unchanged[t], grant));
                }
                served[arm] += service(t, grant);
            },
        );
        print_levels(name, levels, price);
    }

    let (local_move, local_served) = report_local(&original, &sender, price, service);
    print_assignments(
        first_move,
        local_move,
        offered,
        served,
        local_served,
        rungs.len(),
    );
    print_probe();
}

type Assignment = (usize, Jobs, Jobs);

fn report_local(
    original: &Host,
    sender: &Host,
    price: u64,
    service: impl Fn(usize, Jobs) -> u64,
) -> (Option<Assignment>, u64) {
    // Identical histories and tie breaks give each local desk the source's forecast.
    let local = Level {
        notices: 0,
        job_bits: sender.bills.iter().sum(),
        first: (TURN..HOUR).find(|&t| !sender.models[t].same_shares(original.models[t])),
    };
    print_levels("local", [local; LEVELS], price);
    local_assignments(original, sender, service)
}

fn local_assignments(
    original: &Host,
    sender: &Host,
    service: impl Fn(usize, Jobs) -> u64,
) -> (Option<Assignment>, u64) {
    let mut local_move = None;
    let mut local_served = 0;
    for (t, &split) in sender.models.iter().enumerate() {
        let grant = fill::fill(SLOTS, split.parts());
        local_served += service(t, grant);
        if t >= TURN && local_move.is_none() {
            let baseline = fill::fill(SLOTS, original.models[t].parts());
            if grant != baseline {
                local_move = Some((t, baseline, grant));
            }
        }
    }
    (local_move, local_served)
}

fn print_assignments(
    first_move: Option<Assignment>,
    local_move: Option<Assignment>,
    offered: u64,
    served: [u64; 3],
    local_served: u64,
    scores: usize,
) {
    println!(
        "\n3. Did the swap change a decision? Before jobs arrive, the last desk divides eight service slots by forecast weight."
    );
    for (name, change) in [("Priced", first_move), ("Local", local_move)] {
        if let Some((t, baseline, grant)) = change {
            println!(
                "   {name}: first different assignment at minute {}: {baseline:?} without the swap, {grant:?} with it.",
                t + 1
            );
        } else {
            println!("   {name}: no different assignment by the end of the hour.");
        }
    }
    println!(
        "   A slot serves one job of its kind this minute; unmatched jobs expire. Same {offered} jobs offered: priced serves {}, always {}, hold {}, local {local_served}.",
        served[0], served[1], served[2]
    );
    println!(
        "   Bits pay for guesses and notices, not the history and {} candidate scores per minute each local desk needs. A bill or capped completions alone need not reveal the offers.",
        scores
    );
}

fn print_probe() {
    println!("\n4. What could a desk learn from one intake bit?");
    let slots = [2; 4];
    let completed = [2, 1, 2, 2];
    let probe = Probe {
        minute: 0,
        class: 3,
        slots: 2,
    };
    for offered in [[2, 1, 2, 20], [20, 1, 2, 2]] {
        let bit = probe.sample(offered[3]);
        let delta = gain(0, &slots, &completed, 1, 3, Some((0, bit))).unwrap();
        println!(
            "   Witness {offered:?}: same 25 offers and {completed:?} completions. Did D exceed two? {}. Moving one B slot to D would have served {delta} extra.",
            offered[3] > 2
        );
    }
    println!("   This settles that transfer in the measured minute, not demand next minute.");
    println!(
        "\nTry --battery 4096 to make a notice expensive. This is a replay with a constructed swap, not a live staffing result."
    );
}

fn print_swap(recorded: &[Jobs; HOUR], changed: &[Jobs; HOUR], original: &Host, sender: &Host) {
    println!("Does news of a change reach the people who can use it?\n");
    println!(
        "1. What changed? Take the first recorded hour. From minute 31 on, swap job kinds B and D in a second copy."
    );
    println!(
        "   Minute 31 (A, B, C, D): {:?} becomes {:?}. Count everything: {} either way.",
        recorded[TURN],
        changed[TURN],
        changed[TURN].iter().sum::<u64>()
    );
    println!(
        "   Every minute's total is unchanged. Read the four counts separately and the swap is visible."
    );
    println!(
        "   The forecast for minute 31 still uses earlier jobs. Before minute 32 its weights are {:?} without the swap, {:?} with it.\n",
        original.models[TURN + 1].parts(),
        sender.models[TURN + 1].parts()
    );
}

fn print_chain(price: u64) {
    println!("2. Who hears? Four desks in a row. Each holds a forecast of the same jobs.");
    println!(
        "   After each minute a desk compares the cost of its guesses with its sender's: unlikely jobs cost more bits."
    );
    println!(
        "   Before the next minute, if the accumulated extra cost covers a {price}-bit notice, it takes the sender's forecast and resets the balance."
    );
    println!(
        "   In the chain only a notice can replace a forecast. It travels at most one desk per minute."
    );
    println!(
        "   Hold keeps equal shares; always sends every minute after the first. Local desks instead learn from all past offers with the sender's rule."
    );
    println!(
        "   On the swapped hour: notices received | minutes after swap until first changed forecast (– = none) | four desks' total bits"
    );
}

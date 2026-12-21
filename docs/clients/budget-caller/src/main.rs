use budget_caller::{menu, ranges};
use morph::menu::Table;
use std::{env, fs, io::Write};

const FRESH: [[bool; 2]; 2] = [[true; 2]; 2];
const STALE: [[bool; 2]; 2] = [[false; 2]; 2];

fn main() {
    match env::args().nth(1).as_deref() {
        Some("start") => start(),
        Some("resume") => resume("proof-v1"),
        Some("reordered") => resume("proof-v2"),
        _ => panic!("pass start, resume, or reordered"),
    }
}

fn start() {
    let ranges = ranges();
    let table = menu(ranges, None, FRESH, 1).unwrap();
    let plan = table.select(2, 0, |_| true).unwrap().plan;
    let pick = plan.selected;
    let i = pick.iter().position(|&id| id != Some(0)).unwrap();
    let (a, b) = ranges[i];
    let mut receipt = fs::File::create_new("commitment").unwrap();
    writeln!(
        receipt,
        "proof-v1 seats-v1 {a} {b} {} {}",
        pick[i].unwrap(),
        plan.offer.spend
    )
    .unwrap();
    println!("start {pick:?}: {a}..{b}");
}

fn quote(label: &str, table: &Table<2, 4>, ceiling: usize, held: Option<usize>) {
    match held {
        None => println!("{label} unverified exposure; no new launch"),
        Some(spend) => {
            let pick = table
                .select(ceiling, spend, |_| true)
                .map(|pick| pick.plan.selected);
            println!("{label} {pick:?}");
        }
    }
}

fn resume(current_input: &str) {
    let receipt = fs::read_to_string("commitment").unwrap();
    let mut fields = receipt.split_whitespace();
    // The generated input names model different target orders of the same length.
    if fields.next() != Some(current_input) {
        println!("different proof input; no new launch");
        return;
    }
    let issued_basis = fields.next().unwrap();
    let mut saved = fields.map(|n| n.parse::<usize>().unwrap());
    let live = (saved.next().unwrap(), saved.next().unwrap());
    let option = saved.next().unwrap();
    let issued_spend = saved.next().unwrap();
    let ranges = ranges();
    let i = ranges.iter().position(|&range| range == live).unwrap();
    println!("reopened {a}..{b} option {option}", a = live.0, b = live.1);

    let fresh = menu(ranges, Some(i), FRESH, 1).unwrap();
    // The host attests the current basis and supplies any verified conversion.
    for (label, current_basis, mapped) in [
        ("compatible", "seats-v1", None),
        ("unmapped", "seats-v2", None),
        ("mapped", "seats-v2", Some(3)),
    ] {
        let held = if current_basis == issued_basis {
            Some(issued_spend)
        } else {
            mapped
        };
        quote(label, &fresh, 3, held);
    }

    let stale = menu(ranges, Some(i), STALE, 1).unwrap();
    quote("drain", &stale, 1, Some(issued_spend));
    quote("stale", &stale, 3, Some(issued_spend));

    // Separate case: the host verifies one live seat for the same receipt.
    let one_seat = Some(1);
    quote("before withdrawal", &fresh, 3, one_seat);
    quote("ceiling only", &fresh, 2, one_seat);
    println!(
        "fallback in old rows: {}",
        fresh.plans().iter().any(|row| row.selected[1] == Some(2))
    );
    let mut eligible = FRESH;
    eligible[1][0] = false;
    let revised = menu(ranges, Some(i), eligible, 1).unwrap();
    quote("after withdrawal", &revised, 2, one_seat);
    quote("below live spend", &stale, 0, one_seat);
    // Separate quote on an idle account at a new tariff, not a release.
    quote(
        "repriced",
        &menu(ranges, None, FRESH, 4).unwrap(),
        2,
        Some(0),
    );
}

//! Price changing the order, not changing the verdicts. No scheduler or CI changes.
use super::traces::{CASES, Revision, prefer};
use super::{Artifacts, CHECKS, Item, balance::Balance, capture, compare, missing};
use std::error::Error;

// Replace one expected number in memory. Never change the menu, code or output.
const FIXTURES: [(&str, &str, &str); 3] = [
    ("demo sample", "119040", "119041"),
    ("demo pool", "2944", "2945"),
    ("demo rates", "5", "6"),
];
type Order = [usize; FIXTURES.len()];

#[derive(Clone, Copy, Debug)]
enum Policy {
    Menu,
    File,
    Every,
    Changed,
    Priced,
}

fn replay(trace: &[Revision], menu: Order, policy: Policy, faults: &[bool; 3]) {
    let mut order = menu;
    let (mut last_failed, mut promoted, mut debt) = (-1, -1, Balance::default());
    let (mut reads, mut builds, mut moves) = (0, 0, 0);
    let (mut work, mut feedback, mut on_red, mut failures) = (0, 0, 0, 0);
    let (mut variation, mut curvature) = (0, 0);
    let (mut previous, mut previous_delta): (Option<i32>, Option<i32>) = (None, None);
    print!("  {policy:?} first:");
    for &(file, bad) in trace {
        // Only a file hint and the state left by completed revisions are visible here.
        let hint = if matches!(policy, Policy::File) {
            file
        } else {
            last_failed
        };
        let target = if hint == menu[0] as i8 { -1 } else { hint };
        let rebuild = match policy {
            Policy::Menu => false,
            Policy::Every => true,
            Policy::File | Policy::Changed => target != promoted,
            Policy::Priced => target != promoted && debt.due(2),
        };
        reads += usize::from(!matches!(policy, Policy::Menu));
        if rebuild {
            promoted = target;
            let next = prefer(menu, promoted);
            moves += usize::from(order != next);
            builds += 1;
            order = next;
            debt.committed();
        }
        let mut first = None;
        let mut mask = 0u8;
        let mut done = 0u8;
        for (i, &check) in order.iter().enumerate() {
            done |= 1 << check;
            work += 1;
            if check as i8 == bad && faults[check] {
                mask |= 1 << check;
                first.get_or_insert(i as i32 + 1);
            }
        }
        assert_eq!(done, 0b111, "a recipe was skipped");
        assert_eq!(mask, if bad < 0 { 0 } else { 1 << bad }, "verdict changed");
        let latency = first.unwrap_or(order.len() as i32);
        feedback += latency;
        if first.is_some() {
            print!(" {latency}");
            failures += 1;
            on_red += latency;
            last_failed = bad;
            debt.observe(i128::from(latency - 1));
        } else {
            print!(" green");
        }
        if let Some(prev) = previous {
            let delta = latency - prev;
            variation += delta.abs();
            if let Some(old_delta) = previous_delta {
                curvature = curvature.max((delta - old_delta).abs());
            }
            previous_delta = Some(delta);
        }
        previous = Some(latency);
    }
    // Prices are explicit scenarios, not measurements of scheduler runtime or human time.
    let overhead = reads as f64 * 0.25 + builds as f64 * 2.0;
    let billed = f64::from(feedback) + overhead;
    println!(
        " | red {failures}, first-red sum {on_red}, green-or-first sum {feedback}, full {work}; lookups {reads}, rebuilds {builds}, order changes {moves}; delay variation {variation}, peak second difference {curvature}; priced feedback {billed:.2} (lookup 0.25, rebuild 2)"
    );
}

/// Run the real recipes once. Check the original figures and each deliberately
/// stale expectation; only these observed verdicts may enter a frozen replay.
fn observe(items: &[Item], verbose: bool) -> Result<(Order, [bool; 3]), Box<dyn Error>> {
    let artifacts = Artifacts::new()?;
    let mut menu = [0; 3];
    let mut faults = [false; 3];
    let mut n = 0;
    for item in items {
        let Some(id) = FIXTURES.iter().position(|&(key, _, _)| key == item.key) else {
            continue;
        };
        let check = CHECKS
            .iter()
            .find(|c| c.command == item.key)
            .ok_or("missing fixture check")?;
        let bytes = capture(&artifacts, item, check.with)?;
        let output = std::str::from_utf8(&bytes)?;
        let (errors, details) = compare(item, check, output);
        if errors != 0 {
            return Err(format!("{}: {details}", item.key).into());
        }
        let original = check.figures[0].1[0];
        let (_, from, to) = FIXTURES[id];
        if original.matches(from).count() != 1 {
            return Err("fixture expectation changed".into());
        }
        let wrong = original.replacen(from, to, 1);
        faults[id] = missing(output, &[&wrong]).is_some();
        if !faults[id] {
            return Err("perturbed expectation also matched the captured output".into());
        }
        menu[n] = id;
        n += 1;
        if verbose {
            println!(
                "{}: actual {} figures passed; deliberately stale expected {to} instead of {from}: mismatch",
                item.key,
                check.figures.len()
            );
        }
    }
    if n != menu.len() {
        return Err("frozen suite requires all three recipes".into());
    }
    Ok((menu, faults))
}

/// Machine-readable outcomes in fixture order, for the Flux allowance replay.
pub(super) fn fixture_verdicts(items: &[Item]) -> Result<(), Box<dyn Error>> {
    let (_, faults) = observe(items, false)?;
    for caught in faults {
        println!("{}", u8::from(caught));
    }
    Ok(())
}

pub(super) fn report(items: &[Item]) -> Result<(), Box<dyn Error>> {
    let (menu, faults) = observe(items, true)?;
    println!(
        "Frozen replays, one ready worker; time is completed recipe verdicts, not seconds. Every arm finishes all three. Green feedback arrives at verdict three."
    );
    for (name, trace) in CASES {
        println!("{name}");
        for policy in [
            Policy::Menu,
            Policy::File,
            Policy::Every,
            Policy::Changed,
            Policy::Priced,
        ] {
            replay(trace, menu, policy, &faults);
        }
    }
    Ok(())
}

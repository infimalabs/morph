//! Hold the ends of consecutive ranges on a line while the weights and the
//! length change, and count what moves.

#[path = "ends/rules.rs"]
mod rules;
#[cfg(test)]
#[path = "ends/tests.rs"]
mod tests;

use rules::{Rule, Run, Tick};

const WEIGHTS: [u64; 5] = [1000, 2000, 3000, 5000, 8000];
/// The slacks every table tries, in slots.
const SLACKS: [u64; 5] = [1, 2, 4, 8, 16];
/// The line the jitter and the walk use.
const LINE: u64 = 1_024;
/// How far a factor moves each baseline weight, in parts per thousand.
const JITTERS: [u64; 3] = [5, 20, 80];
/// Ticks of jitter.
const JITTER_TICKS: u64 = 200;
/// Small made-up cases compared with every schedule.
const CASES: u64 = 1_000;

/// Whole numbers below a bound from a fixed made-up sequence.
fn sequence(seed: u64) -> impl FnMut(u64) -> u64 {
    let mut state = 0x9E37_79B9_7F4A_7C15u64.wrapping_add(seed);
    move |below| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (state >> 33) % below
    }
}

/// `base` with every weight scaled at every tick by a made-up factor
/// within `parts` in a thousand either way.
fn jitter(base: &[u64], parts: u64) -> Vec<Tick> {
    let mut next = sequence(parts);
    let mut scaled = |&weight: &u64| {
        let factor = 1_000 - parts + next(2 * parts + 1);
        (u128::from(weight) * u128::from(factor) / 1_000) as u64
    };
    let tick = |_| Tick {
        weights: base.iter().map(&mut scaled).collect(),
        length: LINE,
    };
    (0..JITTER_TICKS).map(tick).collect()
}

/// The line grows from one slot to `peak` and shrinks to none, a slot a
/// tick, under weights that stay as they are.
fn walk(weights: &[u64], peak: u64) -> Vec<Tick> {
    let lengths = (1..=peak).chain((0..peak).rev());
    lengths
        .map(|length| Tick {
            weights: weights.to_vec(),
            length,
        })
        .collect()
}

/// A small case: 2 to 4 ranges on a line of 6 to 14 slots for 4, 6 or 8
/// ticks; every weight starts from 1 to 9 and wanders by up to two a tick,
/// the length by up to one.
fn made_up(case: u64) -> Vec<Tick> {
    let mut next = sequence(case);
    let (ranges, ticks) = (2 + next(3), 4 + 2 * next(3));
    let mut weights: Vec<u64> = (0..ranges).map(|_| 1 + next(9)).collect();
    let mut length = 6 + next(9);
    let mut tick = |_| {
        for weight in &mut weights {
            *weight = (*weight + next(5)).saturating_sub(2);
        }
        if weights.iter().all(|&weight| weight == 0) {
            weights[0] = 1;
        }
        length = (length + [0, 1, 1, 2][next(4) as usize] - 1).clamp(6, 14);
        Tick {
            weights: weights.clone(),
            length,
        }
    };
    (0..ticks).map(&mut tick).collect()
}

/// Where every rule starts: the first tick's ends placed afresh.
fn opening(ticks: &[Tick]) -> Vec<u64> {
    let first = ticks.first().expect("a tick");
    let nowhere = vec![0; first.weights.len()];
    rules::place(Rule::Afresh, &nowhere, first).expect("weights that sum above zero")
}

fn replay(rule: Rule, start: &[u64], ticks: &[Tick]) -> Run {
    rules::replay(rule, start, ticks).expect("weights that sum above zero")
}

/// One row for placing afresh, then two for every slack.
fn table(label: &str, start: &[u64], ticks: &[Tick]) {
    let row = |slack: &str, name: &str, run: Run| {
        println!(
            "  {label:>6}  {slack:>5}  {name:<8}  {:>5}  {:>7}  {:>8}  {:>6}  {:>7}",
            run.shift, run.changed, run.furthest, run.adrift, run.crossed,
        );
        if run.omitted != 0 {
            let ticks = ticks.len();
            println!(
                "    partial: changed covers {} of {ticks} transitions; furthest and adrift \
                 cover {} of {ticks} ticks",
                ticks - run.omitted,
                ticks as u64 - run.crossed,
            );
        }
    };
    row("-", "afresh", replay(Rule::Afresh, start, ticks));
    for slack in SLACKS {
        let text = slack.to_string();
        row(&text, "hold", replay(Rule::Hold { slack }, start, ticks));
        let recentre = Rule::Recentre { slack };
        row(&text, "recentre", replay(recentre, start, ticks));
    }
}

const HEADER: &str = "  shift  changed  furthest  adrift  crossed";

fn jittered(base: &[u64]) {
    println!(
        "\njitter: weights {base:?}, each scaled by a generated factor within the stated parts per \
         thousand either way; {JITTER_TICKS} ticks on {LINE} slots"
    );
    println!("   parts  slack  rule    {HEADER}");
    for parts in JITTERS {
        let ticks = jitter(base, parts);
        table(&parts.to_string(), &opening(&ticks), &ticks);
    }
}

fn walked(base: &[u64]) {
    let ticks = walk(base, LINE);
    println!(
        "\nwalk: fixed weights {base:?}, from 1 slot to {LINE} and back to 0, a slot per tick; \
         the last end alone moves {}",
        2 * LINE,
    );
    println!("    peak  slack  rule    {HEADER}");
    table(&LINE.to_string(), &vec![0; base.len()], &ticks);
}

/// The small cases against every schedule of ordered ends within the slack.
fn small() {
    let (mut afresh, mut held, mut fewest) = (0, 0, 0);
    let (mut owners, mut least_owners, mut over, mut most_over) = (0, 0, 0u64, 0);
    let (mut at_least, mut crossed) = (0u64, 0u64);
    for case in 0..CASES {
        let ticks = made_up(case);
        let start = opening(&ticks);
        let slack = 1 + case % 2;
        let hold = replay(Rule::Hold { slack }, &start, &ticks);
        let shift = rules::least(&start, &ticks, slack, rules::shift).expect("a schedule");
        let count = |from: &[u64], to: &[u64]| u128::from(rules::changed(from, to));
        let change = rules::least(&start, &ticks, slack, count).expect("a schedule");
        afresh += replay(Rule::Afresh, &start, &ticks).shift;
        held += hold.shift;
        fewest += shift;
        at_least += u64::from(hold.shift == shift);
        owners += hold.changed;
        least_owners += change;
        over += u64::from(hold.changed > change);
        most_over = most_over.max(hold.changed - change);
        crossed += u64::from(replay(Rule::Recentre { slack }, &start, &ticks).crossed > 0);
    }
    println!(
        "\nsmall cases: {CASES} made-up cases of 2 to 4 ranges on 6 to 14 slots for 4, 6 or 8 \
         ticks, slack 1 on\neven cases and 2 on odd, against every schedule of ordered ends \
         within the slack"
    );
    println!(
        "  shift: afresh {afresh}, hold {held}, least of any schedule {fewest}; hold at the \
         least in {at_least} of {CASES} cases"
    );
    println!(
        "  changed: hold {owners}, least of any schedule {least_owners}; hold over the least in \
         {over} cases, by at most {most_over}"
    );
    println!("  recentre put an end before the end ahead of it in {crossed} cases");
}

fn main() {
    println!(
        "Consecutive ranges on a line of whole slots, cut by weight. An end's exact place is the \
         length\ntimes the weights up to it over the total; the last end is the length.\n\
         \x20 afresh    every end at the whole place nearest its exact place, a half going up\n\
         \x20 hold      an end stays while it is within the slack of its exact place; outside, \
         it goes to\n\
         \x20           the nearest place within\n\
         \x20 recentre  an end stays while it is within the slack; outside, it goes to the whole \
         place\n\
         \x20           nearest its exact place\n\
         shift: slots the labeled ends moved across, including crossings. changed: common \
         slots whose\nowner changed between two ordered partitions. furthest: the most whole \
         slots any range was from\nits exact share. adrift: those whole-slot distances summed \
         over ranges and ticks. Neither share\nmeasure counts a crossed tick. crossed: ticks \
         on which the ends did not form a partition.\n"
    );
    jittered(&WEIGHTS);
    walked(&WEIGHTS);
    small();
}

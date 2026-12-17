//! Serial receivers. Decisions use prior minutes; a payload travels at most one link per minute.
use super::{
    Bits, FRACTION, Host, Jobs, PRICES, Split, balance::Balance, doubling, host, near, trial, whole,
};
use std::cmp::Ordering;

#[path = "battery.rs"]
pub(super) mod battery;

const LEVELS: usize = 4;
type Prices = [u64; LEVELS];
const CHEAP_SECOND: Prices = [256, 1, 256, 256];

#[derive(Clone, Copy, Debug)]
enum Rule {
    Loop,
    Always,
    Never,
}

#[derive(Default, Clone, Copy)]
struct Level {
    notices: usize,
    job_bits: Bits,
    // First receipt of a source split that disagrees with the matched no-turn stream.
    first: Option<usize>,
}

fn replay(
    stream: &[Jobs],
    source: &Host,
    rule: Rule,
    prices: Prices,
    control: Option<(usize, &Host)>,
    mut read_last: impl FnMut(usize, Split),
) -> [Level; LEVELS] {
    let mut levels = [Level::default(); LEVELS];
    let mut held = [(Split::even(), false); LEVELS];
    let mut debt: [Balance; LEVELS] = std::array::from_fn(|_| Balance::default());
    let thresholds = prices.map(|p| u128::from(p) << FRACTION);
    for (t, jobs) in stream.iter().enumerate() {
        // Read from downstream to upstream, so no receiver forwards a just-arrived model.
        for i in (0..LEVELS).rev() {
            let send = match rule {
                Rule::Loop => trial::Schedule::Priced.due(t, &debt[i], thresholds[i]),
                Rule::Always => t > 0,
                Rule::Never => false,
            };
            if send {
                held[i] = if i == 0 {
                    let split = source.models[t];
                    let changed = control.is_some_and(|(turn, steady)| {
                        t > turn && !split.same_shares(steady.models[t])
                    });
                    (split, changed)
                } else {
                    held[i - 1]
                };
                levels[i].notices += 1;
                if held[i].1 && levels[i].first.is_none() {
                    levels[i].first = Some(t);
                }
                debt[i].committed();
            }
        }
        read_last(t, held[LEVELS - 1].0);
        let mut parent = source.bills[t];
        for i in 0..LEVELS {
            let billed = held[i].0.bill(jobs);
            levels[i].job_bits += billed;
            if matches!(rule, Rule::Loop) {
                debt[i].observe(billed as i128 - parent as i128);
            }
            parent = billed;
        }
    }
    levels
}

fn trend<T: Ord>(values: &[T; LEVELS]) -> [char; LEVELS - 1] {
    std::array::from_fn(|i| match values[i + 1].cmp(&values[i]) {
        Ordering::Less => '<',
        Ordering::Equal => '=',
        Ordering::Greater => '>',
    })
}

fn compare(name: &str, stream: &[Jobs], source: &Host, control: Option<(usize, &Host)>) {
    let informed: Bits = source.bills.iter().sum();
    println!(
        "\n{name}: one informed receiver {} bits, four {} bits",
        whole(informed),
        whole(LEVELS as Bits * informed)
    );
    for prices in PRICES
        .map(|p| [p; LEVELS])
        .into_iter()
        .chain([CHEAP_SECOND])
    {
        println!("  notice prices {prices:?} bits");
        for rule in [Rule::Loop, Rule::Always, Rule::Never] {
            let levels = replay(stream, source, rule, prices, control, |_, _| {});
            let notices = levels.map(|l| l.notices);
            let stale = levels.map(|l| l.job_bits as i128 - informed as i128);
            let totals: [Bits; LEVELS] = std::array::from_fn(|i| {
                trial::bill(
                    levels[i].job_bits,
                    notices[i],
                    u128::from(prices[i]) << FRACTION,
                )
            });
            let sum: Bits = totals.iter().sum();
            println!(
                "    {rule:?}: notices {notices:?} {:?}; stale {:?} {:?}; bills {:?}; sum {}, excess over four informed {:+}",
                trend(&notices),
                stale.map(near),
                trend(&stale),
                totals.map(whole),
                whole(sum),
                near(sum as i128 - LEVELS as i128 * informed as i128)
            );
            if let Some((turn, _)) = control {
                let delays = levels.map(|l| l.first.map(|t| t - turn));
                print!("      first changed payload (minutes after reversal):");
                for delay in delays {
                    match delay {
                        Some(d) => print!(" {d}"),
                        None => print!(" -"),
                    }
                }
                match delays.iter().position(Option::is_none) {
                    Some(i) => println!("; first unreached level {} by end", i + 1),
                    None => println!("; reached level {LEVELS}"),
                }
            }
        }
    }
}

pub(super) fn report(week: &[Jobs], steady: &[Jobs], change: &[Jobs], turn: usize) {
    println!(
        "Four serial receivers serve the same jobs. Stale = job bits above the current source; bill = job bits + incoming notices. Trends downstream: < falls, = holds, > rises."
    );
    let rungs = doubling(week.len());
    compare("Recorded week", week, &host(week, &rungs), None);
    let matched = host(steady, &rungs);
    compare("Steady draws", steady, &matched, None);
    compare(
        "One class reversal",
        change,
        &host(change, &rungs),
        Some((turn, &matched)),
    );
    println!(
        "Caller sets 0 numbers. Four links, one hop/minute, four uniform prices and the cheap second link are trial settings, not measured host costs."
    );
}

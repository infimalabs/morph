//! Compare measured spare counts on generated arrivals and recorded-week controls.
use super::kept::{Rules, THREE, Tally, replayed};
use super::live_rule::{Changes, Ladder, Measure, Menu, Span};
use super::plans::Rng;
use super::shifts;
use super::sizes::{AGES, HOSTS};
use crate::DAY;

const DAYS: usize = 7;
const TURN: usize = 3 * DAY;
const SEED: u64 = 1;
const PROFILES: [(&str, u64, u64); 3] =
    [("steady", 8, 8), ("step up", 2, 32), ("step down", 32, 2)];

type Law = fn(usize, u64, &mut Rng) -> u64;
const LAWS: [(&str, &str, Law); 4] = [
    ("even", "exactly r jobs each tick", |_, r, _| r),
    (
        "independent draws",
        "number of ones in the top 2r bits of a fresh word (binomial model, mean r)",
        |_, r, rng| u64::from((rng.next() >> (64 - 2 * r)).count_ones()),
    ),
    (
        "rare bursts",
        "16r jobs if a fresh draw in 0..16 is zero, otherwise none (mean r)",
        |_, r, rng| if rng.below(16) == 0 { 16 * r } else { 0 },
    ),
    (
        "daily rhythm",
        "r/2 jobs each tick in the first half of the day; 3r/2 in the second",
        |t, r, _| if t % DAY < DAY / 2 { r / 2 } else { 3 * r / 2 },
    ),
];

const MENUS: usize = 4;
type Bills = [u64; MENUS];

/// Compare all pairs so a tie is not silently resolved by the order of the menus.
fn same_order(a: &Bills, b: &Bills) -> bool {
    (0..MENUS).all(|i| (0..i).all(|j| a[i].cmp(&a[j]) == b[i].cmp(&b[j])))
}

/// Each generated fixture in table order: its name, what defines it, its
/// rate before and after the turn, and its week, in one reused buffer.
fn each(mut see: impl FnMut(String, &str, u64, u64, &[u64])) {
    let mut jobs = vec![0; DAYS * DAY];
    for (shape, definition, law) in LAWS {
        for (profile, before, after) in PROFILES {
            let mut rng = Rng(SEED);
            for (t, n) in jobs.iter_mut().enumerate() {
                *n = law(t, if t < TURN { before } else { after }, &mut rng);
            }
            see(
                format!("{shape}, {profile}"),
                definition,
                before,
                after,
                &jobs,
            );
        }
    }
}

/// Run each generated fixture in table order.
pub(super) fn fixtures(rules: &Rules) -> Vec<(String, Tally)> {
    let mut table = Vec::with_capacity(LAWS.len() * PROFILES.len());
    each(|name, definition, before, after, jobs| {
        println!(
            "\nGenerated {name}: {definition}; r = {before} for the first {} days, then {after}.",
            TURN / DAY
        );
        let tally = shifts::stream(&name, jobs, rules);
        table.push((name, tally));
    });
    table
}

/// Each generated fixture's name and week.
pub(super) fn streams() -> Vec<(String, Vec<u64>)> {
    let mut all = Vec::with_capacity(LAWS.len() * PROFILES.len());
    each(|name, _, _, _, jobs| all.push((name, jobs.to_vec())));
    all
}

pub(crate) fn print(recorded: &[u64]) {
    let measured = |span| Changes {
        menu: Menu::Measured(Measure::RootMeanSquare, Ladder::Proportions, span),
        ..THREE
    };
    let rules = [
        ("built-in counts".into(), Some(THREE)),
        ("RMS all history".into(), Some(measured(Span::Ever))),
        ("RMS last 1440".into(), Some(measured(Span::Last(DAY)))),
        ("RMS last 240".into(), Some(measured(Span::Last(240)))),
    ];
    println!(
        "Generated arrivals, not observations. Each fixture lasts {DAYS} days. Day one trains the governor; days two through seven and drain are billed. One tick is a minute. Every stochastic fixture starts SplitMix64 at seed {SEED}; the three rate profiles of a law share its draws. Numbers a caller set: 0."
    );
    println!(
        "Menus in column order: built-in counts, then today's proportions of RMS over all delivered arrivals, the last {DAY} ticks, or the last 240 ticks. Same three hosts and four reading ages as --live-shifts. The first three hindsight alternatives hold a band or pool size fixed; the fourth sums each day's cheapest spare count from separate whole-week runs. No policy ran that spliced schedule."
    );
    let table = fixtures(&rules);
    let mut generated = Bills::default();
    for (_, tally) in &table {
        for (total, bill) in generated.iter_mut().zip(&tally.total) {
            *total += bill;
        }
    }
    shifts::summary(&table, &rules);

    // Recompute the observed control and its scaled variants; the service bills
    // alone determine this ranking, so there is no need to search hindsight arms again.
    let mut shifted = Bills::default();
    println!(
        "\nRank check by total bill, lower is better; ties must match. Bill columns: built-in / all history / last 1440 / last 240.\n  generated suite: {generated:?}"
    );
    for (name, counts) in shifts::streams(recorded) {
        let mut paid = Bills::default();
        for (_, host) in HOSTS {
            for delay in AGES {
                for (n, (_, changes)) in rules.iter().enumerate() {
                    paid[n] += replayed(&counts, delay, host, &|arm| arm, *changes).0;
                }
            }
        }
        println!(
            "  {name}: {paid:?}; same menu order as generated: {}",
            same_order(&generated, &paid)
        );
        for (total, bill) in shifted.iter_mut().zip(paid) {
            *total += bill;
        }
    }
    println!(
        "  recorded week and its five --live-shifts variants: {shifted:?}; same menu order as generated: {}",
        same_order(&generated, &shifted)
    );
}

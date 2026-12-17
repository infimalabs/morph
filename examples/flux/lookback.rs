//! The lookback chosen by the replay itself: after each day, the rule whose
//! shadow pool has cost least over the days completed.

use super::ranking::{Case, case, least, pick, shadows, tally};
#[cfg(test)]
use super::ranking::{Shadow, at, following, scored, shadowed};
use super::throttle::{LOOKS, STATIONS, look};
use crate::{DAY, MOVES, Week, percent};

/// Prints how `chosen` stands against another bill over the cases and
/// returns its summed bill less the other's.
fn print_tally(
    name: impl std::fmt::Display,
    cases: &[Case],
    other: impl Fn(&Case) -> u128,
) -> i128 {
    let [less, same, more] = tally(cases.iter().map(|case| (case.chosen, other(case))));
    let (mine, theirs): (u128, u128) = cases.iter().fold((0, 0), |sum, case| {
        (sum.0 + case.chosen, sum.1 + other(case))
    });
    let apart = mine as i128 - theirs as i128;
    println!(
        "chosen against {name}: less in {less}, the same in {same}, more in {more}; summed {mine} against {theirs}, {apart:+} ({:+.2}%)",
        percent(apart, theirs)
    );
    apart
}

pub(super) fn print(weeks: &[Week]) {
    println!(
        "
The lookback chosen from completed days. Six rules decide every minute; each
ranks the stations on the last 1, 5, 15, 60, 240 or 1440 minutes. Each rule
has a shadow pool that follows it from the first minute. Every pool below
holds 15 spare through day one and is billed from day 2 until no job is
left. `chosen` follows on each day the rule whose shadow cost least over
all the days completed, the shortest lookback on a tie; its one pool is
carried and only the rule it follows changes. `shadow` is what the shadows
of the rules picked cost on those days. `recent` picks on the last
completed day alone. `frozen` keeps the rule picked after day one and
`station` holds the station that cost least through day one. `best rule`
and `best station` are the least of the six rules and of the five
stations, known only afterwards. `rank` counts from one the six rules that
cost less than `chosen`.

warm move | lookback followed on days 2 to 7   |  chosen   shadow   recent | frozen         station    | best rule      best station | rank"
    );
    let (cases, checked, changed) = checked_cases(weeks);
    println!("\nEach rule kept from day 2, by lookback:");
    print!("warm move |");
    (0..LOOKS).for_each(|rule| print!(" {:>8}", look(rule)));
    println!();
    let mut at = cases.iter();
    for week in weeks {
        for moving in MOVES {
            let Some(case) = at.next() else { break };
            print!("{:4} {moving:4} |", week.warm);
            case.rules.iter().for_each(|bill| print!(" {bill:>8}"));
            println!();
        }
    }
    println!();
    let gain = compare(&cases);
    let days = weeks
        .first()
        .map_or(0, |week| week.jobs.len().div_ceil(DAY));
    let kept = LOOKS * days.saturating_sub(2) * DAY;
    println!(
        "Each of the {checked} picks was made again from the stream cut at its boundary and matched.
The pick differs from the day before at {changed} of {} later boundaries. Choosing after day
one keeps {LOOKS} shadow pools for {} more days: {kept} pool-minutes a case that `frozen` does
not need, {} over the cases.",
        cases.len() * days.saturating_sub(2),
        days.saturating_sub(2),
        kept * cases.len()
    );
    if gain > 0 {
        println!(
            "Summed, `chosen` is {gain} under `frozen`: a charge above {gain}/{} of a worker-minute for
each of those pool-minutes, or above {gain}/{changed} for each changed pick, leaves no gain.",
            kept * cases.len()
        );
    } else {
        println!("Summed, `chosen` is not under `frozen`: there is no gain for a charge to erase.");
    }
}

fn checked_cases(weeks: &[Week]) -> (Vec<Case>, usize, usize) {
    let mut cases = Vec::with_capacity(weeks.len() * MOVES.len());
    let (mut checked, mut changed) = (0, 0);
    for week in weeks {
        let days = week.jobs.len().div_ceil(DAY);
        let cuts: Vec<Week> = (1..days)
            .map(|day| Week::new(week.warm, &week.jobs[..day * DAY], &[]))
            .collect();
        for moving in MOVES {
            let case = case(week, moving);
            for (cut, (&rule, day)) in cuts.iter().zip(case.picks.iter().zip(1..)) {
                let again = pick(&shadows(cut, moving, &mut 0), day, false);
                assert_eq!(again, rule, "a pick used a minute after its boundary");
                checked += 1;
            }
            let frozen = case.picks.first().copied().unwrap_or(0);
            if case.picks.iter().all(|&rule| rule == frozen) {
                // The carried pool under one rule throughout is that rule's
                // pool, not its shadow's.
                assert_eq!(case.chosen, case.rules[frozen]);
            }
            changed += case
                .picks
                .windows(2)
                .filter(|pair| pair[0] != pair[1])
                .count();
            let (rule, station) = (least(case.rules), least(case.stations));
            let below = case.rules.iter().filter(|&&bill| bill < case.chosen);
            print!("{:4} {moving:4} |", week.warm);
            case.picks
                .iter()
                .for_each(|&rule| print!(" {:>5}", look(rule)));
            println!(
                " | {:>7}  {:>7}  {:>7} | {:>4} {:>7}  {:>2} {:>7} | {:>4} {:>7}  {:>2} {:>7} | {:>4}",
                case.chosen,
                case.shadow,
                case.recent,
                look(frozen),
                case.rules[frozen],
                STATIONS[case.first],
                case.stations[case.first],
                look(rule.0),
                rule.1,
                STATIONS[station.0],
                station.1,
                below.count() + 1
            );
            cases.push(case);
        }
    }
    (cases, checked, changed)
}

fn compare(cases: &[Case]) -> i128 {
    let frozen = |case: &Case| case.rules[case.picks.first().copied().unwrap_or(0)];
    let gain = -print_tally("frozen", cases, frozen);
    print_tally("station", cases, |case| case.stations[case.first]);
    print_tally("best rule", cases, |case| least(case.rules).1);
    print_tally("best station", cases, |case| least(case.stations).1);
    print_tally("recent", cases, |case| case.recent);
    print_tally("its shadows", cases, |case| case.shadow);
    for rule in 0..LOOKS {
        let name = format_args!("lookback {}", look(rule));
        print_tally(name, cases, |case| case.rules[rule]);
    }
    let below = |case: &Case| {
        case.rules
            .iter()
            .filter(|&&bill| bill < case.chosen)
            .count()
    };
    print!("Rules of the {LOOKS} that cost less than `chosen`:");
    for rules in 0..=LOOKS {
        let count = cases.iter().filter(|case| below(case) == rules).count();
        print!(
            " {rules} in {count} cases{}",
            if rules < LOOKS { ',' } else { '.' }
        );
    }
    println!();
    for (what, first) in [("Days followed", false), ("First picks", true)] {
        print!("{what}, by lookback:");
        for rule in 0..LOOKS {
            let picks = |case: &Case| {
                let taken = if first { 1 } else { case.picks.len() };
                let same = case.picks.iter().take(taken).filter(|&&pick| pick == rule);
                same.count()
            };
            let count: usize = cases.iter().map(picks).sum();
            print!(
                " {} on {count}{}",
                look(rule),
                if rule + 1 < LOOKS { ',' } else { '.' }
            );
        }
        println!();
    }
    gain
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two days and a part of a third: a steady stream with one burst.
    fn stream(burst: usize) -> Vec<u64> {
        let mut jobs: Vec<u64> = (0..2 * DAY + 60).map(|now| 3 + (now % 7) as u64).collect();
        jobs[burst] += 400;
        jobs
    }

    #[test]
    fn the_first_pick_is_the_same_whatever_arrives_after_day_one() {
        let (calm, burst) = (stream(DAY + 5), stream(2 * DAY + 5));
        for moving in [0, 16] {
            let picks = [&calm, &burst].map(|jobs| {
                let week = Week::new(1, jobs, &[]);
                pick(&shadows(&week, moving, &mut 0), 1, false)
            });
            assert_eq!(picks[0], picks[1]);
        }
    }

    #[test]
    fn a_pick_is_the_rule_whose_shadow_cost_least_before_it() {
        let shadow = |bills: [u128; 3]| (vec![0], bills.to_vec());
        let mut shadows: [Shadow; LOOKS] = std::array::from_fn(|_| shadow([9, 9, 9]));
        shadows[2] = shadow([5, 9, 0]);
        shadows[4] = shadow([8, 1, 0]);
        // After day one rule 2 has cost least; over both days rule 4 has.
        assert_eq!(pick(&shadows, 1, false), 2);
        assert_eq!(pick(&shadows, 2, false), 4);
        assert_eq!(pick(&shadows, 2, true), 4);
        shadows[4] = shadow([8, 6, 0]);
        // 14 against 14: the shorter lookback; on the last day alone, rule 4.
        assert_eq!(pick(&shadows, 2, false), 2);
        assert_eq!(pick(&shadows, 2, true), 4);
    }

    #[test]
    fn the_chosen_pool_enters_day_two_as_the_common_pool_not_as_a_shadow() {
        let jobs = stream(DAY - 3);
        let week = Week::new(3, &jobs, &[]);
        let shadows = shadows(&week, 4, &mut 0);
        let picks = [0, 0];
        let chosen = following(&week, 4, &shadows, &picks, &mut 0);
        // One rule throughout is that rule's own arm from the common pool.
        assert_eq!(
            chosen,
            scored(&week, 4, &mut 0, |now| at(&shadows[0].0, now))
        );
        // The shadow followed the rule through the burst that ends day one,
        // so it enters day two in another state and pays another bill.
        assert_ne!(chosen, shadowed(&shadows, &picks));
    }

    #[test]
    fn no_jobs_bill_nothing() {
        let week = Week::new(1, &[], &[]);
        let case = case(&week, 4);
        assert!(case.picks.is_empty());
        assert_eq!((case.chosen, case.shadow, case.recent), (0, 0, 0));
    }
}

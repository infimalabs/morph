//! Does using the capacity held since a late reading help on the shakedown cases?
use super::kept::{THREE, afterwards, replays};
use super::live::{LATE, queued_bill, queued_cost};
use super::live_facts::{add_bands, checked, fresh, gap, opened, with_cases};
use super::live_rule::{Changes, rule};
use super::thread_host::{Host, Run, once};
use std::collections::BTreeMap;

const RULES: [Changes; 2] = [
    THREE,
    Changes {
        project: true,
        ..THREE
    },
];

#[derive(Default)]
struct Summary {
    totals: [u64; 2],
    best: u64,
    worst: [Option<(f64, String)>; 2],
    cheaper_equal_dearer: [usize; 3],
}

impl Summary {
    fn add(&mut self, place: &str, bills: [u64; 2], best: u64) {
        self.best += best;
        self.cheaper_equal_dearer[match bills[1].cmp(&bills[0]) {
            std::cmp::Ordering::Less => 0,
            std::cmp::Ordering::Equal => 1,
            std::cmp::Ordering::Greater => 2,
        }] += 1;
        for (i, cost) in bills.into_iter().enumerate() {
            self.totals[i] += cost;
            let pct = gap(cost, best);
            if self.worst[i]
                .as_ref()
                .is_none_or(|(previous, _)| pct > *previous)
            {
                self.worst[i] = Some((pct, place.to_owned()));
            }
        }
    }

    fn show(&self, group: &str) {
        let [w, t, l] = self.cheaper_equal_dearer;
        println!(
            "{group} ({} cases): three {} | corrected {} | best alternative {} | corrected cheaper/tied/dearer {w}/{t}/{l}",
            w + t + l,
            self.totals[0],
            self.totals[1],
            self.best
        );
        for (label, result) in ["three", "corrected"].into_iter().zip(&self.worst) {
            let (pct, place) = result.as_ref().unwrap();
            println!("  {label} worst {pct:+.2}% in {place}");
        }
    }
}

fn threads(days: &[u64], delay: usize, host: Host, told: u64, sized: u64, expected: [u64; 4]) {
    let mut arms = Vec::from([
        ("three".into(), fresh(told, THREE)),
        ("corrected".into(), fresh(told, RULES[1])),
        once(sized, "best size after the fact"),
    ]);
    add_bands(&mut arms, None, delay);
    let runs = checked(days, delay, host, &arms, |_, arm| arm());
    assert_eq!(
        [
            runs[0].bill(),
            runs[1].bill(),
            runs[2].bill(),
            runs[3..].iter().map(Run::bill).min().unwrap()
        ],
        expected
    );
    println!(
        "Work clock, scored day 2: {} ticks to start, readings {delay} ticks old. Each arm finished {} jobs with checksum {:016x} and matched its thread-free replay at every tick.",
        host.ticks, runs[0].served, runs[0].digest
    );
    for ((label, _), run) in arms.iter().zip(&runs).take(3) {
        println!(
            "  {label}: {} = {} ready + {} warming + {} waiting; {} starts, {} stops",
            run.bill(),
            run.holding,
            run.growing,
            run.waiting,
            run.starts,
            run.stops
        );
    }
}

pub(crate) fn print(jobs: &[u64]) {
    println!(
        "Numbers a caller set: 0. The three-change governor, with or without one backlog estimate. Same grant, jobs, scored day and drain."
    );
    println!(
        "Age: count the empty ticks before the first reading. The delay stays constant on a run; a current reading passes through unchanged."
    );
    println!(
        "Arrivals: repeat the last delivered arrival count for each unseen tick; use zero when no count is supplied."
    );
    println!(
        "Service: count one job of possible service per applied worker per intervening tick, including the tick of the reading, excluding this decision. This counts idle and starting workers too; it is not a completion count."
    );
    println!(
        "Backlog: add expected arrivals to the sampled backlog, subtract that capacity once, and floor the result at zero. Each imagined pool uses its own headcounts. An outside reset uses the unmodified reading."
    );
    println!(
        "Comparator: cheaper of ten fixed bands and all fixed sizes from 1 through {} picked afterwards; not a bound for changing schedules.\ncase | three | corrected | best band | best pool (workers)",
        super::thread_host::GRANT
    );
    let mut all = Summary::default();
    let mut by_age = BTreeMap::<usize, Summary>::new();
    let mut row = |place: &str, days: &[u64], delay, host: Host, told, first, live| {
        let arms = RULES.map(|changes| opened(first, rule(told, changes)));
        let bills = if delay == 0 {
            let [(left, a), (right, b)] = arms.map(|arm| queued_bill(days, delay, host, arm));
            assert_eq!(a, b, "{place}: current readings must preserve every size");
            [left, right].map(|parts| parts.iter().sum())
        } else {
            arms.map(|arm| queued_cost(days, delay, host, arm, |_| {}).iter().sum())
        };
        let (band, (fixed, size)) = afterwards(days, delay, host, first);
        println!(
            "{place} | {} | {} | {band} | {fixed} ({size})",
            bills[0], bills[1]
        );
        all.add(place, bills, band.min(fixed));
        by_age
            .entry(delay)
            .or_default()
            .add(place, bills, band.min(fixed));
        if live {
            threads(
                days,
                delay,
                host,
                told,
                size,
                [bills[0], bills[1], fixed, band],
            );
        }
    };
    with_cases(jobs, |cases, _, _| {
        for (place, days, delay, host, told, first) in cases {
            row(
                place.trim(),
                days,
                *delay,
                *host,
                *told,
                *first,
                *delay == LATE,
            );
        }
    });
    for (_, group) in replays(jobs) {
        for r in group.iter().filter(|r| r.unique) {
            row(
                &r.place,
                &r.days,
                r.delay,
                r.host,
                r.host.ticks as u64,
                r.first,
                false,
            );
        }
    }
    for (age, sum) in by_age {
        sum.show(&format!("Age {age}"));
    }
    all.show("All distinct");
}

#[cfg(test)]
mod tests {
    use super::super::{live_rule::LANDED, throttle::Reading};
    use super::*;

    #[test]
    fn two_tick_projection_uses_applied_seats_not_an_overridden_request() {
        let mut decide = rule(
            3,
            Changes {
                project: true,
                ..LANDED
            },
        );
        let old = Some(Reading {
            waiting: 50,
            previous: Some(4),
        });
        let mut next = |t, held, reading| decide(t, held, reading, Default::default());
        next(0, 3, None);
        next(1, 4, None);
        // (50 + 2*4 - 4 - 6) jobs, to be cleared over two ticks.
        assert_eq!(next(2, 6, old), 24);
        // Only two workers were actually held, not the 24 asked for.
        assert_eq!(next(3, 2, old), 25);
    }
}

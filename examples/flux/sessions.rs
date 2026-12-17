//! What one backlog reading conceals when a job occupies its worker for several ticks.
use super::kept::RECOMMENDED;
use super::live::queued_bill;
use super::live_facts::{fresh, gap};
use super::live_rule::Changes;
use super::oracle::{Least, sessions};
use super::thread_host::{
    Arm, Clock, GRANT, Host, Run, SESSION, Span, checksum, day_one_sizes, live, menu,
};
use crate::DAY;
use std::ops::Range;

/// The recommended measured governor, then the same rule without its reset.
fn measured(told: u64) -> [Arm; 2] {
    let bare = Changes {
        reset: false,
        ..RECOMMENDED
    };
    [
        ("measured governor".into(), fresh(told, RECOMMENDED)),
        (
            "measured governor without the reset".into(),
            fresh(told, bare),
        ),
    ]
}

/// Billed worker-ticks beyond the size asked: a shrink waits for running sessions.
fn kept(run: &Run) -> u64 {
    run.holding + run.growing - run.sizes[DAY..].iter().sum::<u64>()
}

/// Every arm on `days`, each checked to finish every job with the same
/// checksum and occupancy and to pay what a separate thread-free replay
/// of the sizes it asked pays. With one-tick jobs a closed-loop replay
/// must also ask the same size at every tick and bill the same three parts.
fn played(days: &[u64], host: Host, digest: u64, arms: &[Arm]) -> Vec<Run> {
    let end = days.iter().sum::<u64>();
    let occupied = (0..end).map(|id| host.span.ticks(id) as u64).sum::<u64>();
    let tape = sessions::Tape {
        arrivals: days,
        day: DAY,
        span: host.span,
    };
    arms.iter()
        .map(|(label, make)| {
            let run = live(days, 0, host, Clock::Work, make());
            assert_eq!(
                (run.served, run.digest, run.occupied),
                (end, digest, occupied),
                "{label}: the work"
            );
            assert_eq!(
                sessions::replay(tape, &run.sizes).map(|(bill, _)| bill),
                Some(run.bill()),
                "{label}: the replay of its sizes"
            );
            if matches!(host.span, Span::Fixed(1)) {
                let (bill, sizes) = queued_bill(days, 0, host, make());
                assert_eq!(
                    ([run.holding, run.growing, run.waiting], &run.sizes),
                    (bill, &sizes),
                    "{label}: the one-tick replay"
                );
            }
            run
        })
        .collect()
}

/// Job-ticks queued at tick ends, not counting jobs already in service.
fn queued(run: &Run) -> u64 {
    run.waiting - run.in_service
}

/// One arm against a simpler one. A tie or a loss keeps the simpler arm;
/// a lower bill with more queued job-ticks is a trade, not dominance.
fn against(name: &str, (label, run): (&str, &Run), (simpler, base): (&str, &Run)) {
    let verdict = if run.bill() >= base.bill() {
        format!("keep {simpler}")
    } else if queued(run) > queued(base) {
        "cheaper, but more jobs queued: a trade, not dominance".into()
    } else {
        "cheaper with no more jobs queued".into()
    };
    println!(
        "{name}: {label} {} against {simpler} {} ({:+.2}%), queued job-ticks {} against {}; {verdict}",
        run.bill(),
        base.bill(),
        gap(run.bill(), base.bill()),
        queued(run),
        queued(base)
    );
}

pub(crate) fn print(series: &[u64]) {
    let days = &series[..2 * DAY];
    let day = &days[..DAY];
    let split = day.iter().sum();
    let end = days.iter().sum::<u64>();
    let digest = checksum(days);
    println!(
        "Two recorded days, {end} jobs, work checksum {digest:016x}. Three-tick parallel starts. A worker finishes its session before it can leave. Day two plus drain billed; no wall-clock figures. Numbers set by a caller for the rule: 0."
    );
    println!(
        "Readings: unfinished jobs including those already running, and last tick's arrivals. The host knows occupied workers and their release ticks; the governors do not. Once-sized pools use day-one arrival rates times the declared mean length. Every arm asks within the same {GRANT}-worker cap and serves every job; a thread-free replay of the sizes each asked pays its bill."
    );
    println!(
        "Oracle: the least any schedule pays with every arrival known in advance. One-tick jobs are searched exactly over queued jobs (up to 64), ticks since the last dismissal (up to 3) and ready workers (up to 256): at most 66,820 states a tick. Longer jobs also need each occupied worker's release tick; for them a priced lower bound and the cheapest schedule found bracket the least. It is a hindsight bound, not a policy."
    );
    let mut worst = (f64::NEG_INFINITY, "");
    for (name, span, mean) in [
        ("one tick", Span::Fixed(1), 1),
        ("fixed four", Span::Fixed(4), 4),
        ("uneven four", Span::Mixed { split, end }, 4),
    ] {
        let host = Host { span, ..SESSION };
        let told = host.ticks as u64;
        let mut arms = menu(told, 0);
        let bands = 1..arms.len();
        // Day one's busiest minute, its busiest hour, then its mean.
        let once = arms.len()..arms.len() + 3;
        let hour = once.start + 1;
        arms.extend(day_one_sizes(day, mean).0);
        let governor = arms.len();
        arms.extend(measured(told));
        let runs = played(days, host, digest, &arms);
        print_arms(name, &arms, &runs);
        let least = |arms: Range<usize>| runs[arms].iter().map(Run::bill).min().unwrap();
        let (rule, best_band, best_pool) = (runs[0].bill(), least(bands), least(once));
        let over = gap(rule, best_band);
        println!(
            "{name}: rule {rule}, best fixed band {best_band}, best sized once {best_pool}; gap to band {over:+.2}%"
        );
        if over > worst.0 {
            worst = (over, name);
        }
        let (with, without) = (&runs[governor], &runs[governor + 1]);
        against(
            name,
            ("measured governor", with),
            ("the pool sized for day one's busiest hour", &runs[hour]),
        );
        against(
            name,
            ("measured governor", with),
            ("the same without the reset", without),
        );
        let changed = with
            .sizes
            .iter()
            .zip(&without.sizes)
            .filter(|(a, b)| a != b)
            .count()
            + with.sizes.len().abs_diff(without.sizes.len());
        println!(
            "{name}: the reset changed {changed} of the measured governor's {} requests",
            with.sizes.len()
        );
        print_oracle(name, days, host, (end, digest), rule, with.bill());
    }
    println!(
        "Worst gap to the best fixed band known afterwards: {:+.2}% ({}).",
        worst.0, worst.1
    );
}

fn print_arms(name: &str, arms: &[Arm], runs: &[Run]) {
    println!(
        "{name}: {} occupied worker-ticks across both days",
        runs[0].occupied
    );
    println!(
        "arm | bill | ready warming | queued in-service (unfinished at tick end) | starts stops"
    );
    for ((label, _), run) in arms.iter().zip(runs) {
        println!(
            "  {label} | {} | {} {} | {} {} | {} {}",
            run.bill(),
            run.holding,
            run.growing,
            queued(run),
            run.in_service,
            run.starts,
            run.stops
        );
    }
    let beyond: Vec<String> = arms
        .iter()
        .zip(runs)
        .filter(|(_, run)| kept(run) != 0)
        .map(|((label, _), run)| format!("{label} {}", kept(run)))
        .collect();
    println!(
        "{name}: worker-ticks held beyond the size asked while sessions ran: {}",
        if beyond.is_empty() {
            "none; every arm got the size it asked".into()
        } else {
            beyond.join(", ")
        }
    );
}

fn print_oracle(name: &str, days: &[u64], host: Host, work: (u64, u64), rule: u64, governor: u64) {
    let tape = sessions::Tape {
        arrivals: days,
        day: DAY,
        span: host.span,
    };
    let (reached, sizes) = sessions::least(tape);
    let found = live(days, 0, host, Clock::Work, |t, _, _, _| {
        sizes.get(t).copied().unwrap_or(0)
    });
    assert_eq!((found.served, found.digest), work);
    assert_eq!(found.bill(), reached.bounds().1);
    let more = |bill: u64| match reached {
        Least::Exact(least) => format!("{:+.2}%", gap(bill, least)),
        Least::Between(lower, upper) => {
            format!("{:+.2}% to {:+.2}%", gap(bill, upper), gap(bill, lower))
        }
    };
    println!(
        "{name}: oracle {reached}; the rule pays {} more, the measured governor {} more",
        more(rule),
        more(governor)
    );
}

#[cfg(test)]
mod tests {
    use super::super::thread_host::INSTANT;
    use super::*;

    #[test]
    fn shrinking_cannot_interrupt_an_occupied_worker() {
        let mut arrivals = vec![0; DAY + 5];
        arrivals[DAY] = 2;
        let host = Host {
            span: Span::Fixed(4),
            ..INSTANT
        };
        let out = live(&arrivals, 0, host, Clock::Work, |t, _, _, _| {
            if t == DAY { 2 } else { 0 }
        });
        assert_eq!((out.occupied, out.holding, out.growing), (8, 8, 0));
        assert_eq!((out.waiting, out.in_service), (6, 6));
        assert_eq!((out.served, out.stops), (2, 2));
    }

    #[test]
    fn every_arm_finishes_each_session_length_as_its_replay_bills() {
        // A light first day, then a burst as the billed day opens.
        let mut arrivals = vec![0; DAY + 120];
        for t in (0..DAY).step_by(10) {
            arrivals[t] = 1;
        }
        arrivals[DAY..DAY + 8].fill(6);
        let digest = checksum(&arrivals);
        let day = &arrivals[..DAY];
        let split = day.iter().sum();
        let end = arrivals.iter().sum();
        for (span, mean) in [
            (Span::Fixed(1), 1),
            (Span::Fixed(4), 4),
            (Span::Mixed { split, end }, 4),
        ] {
            let host = Host { span, ..SESSION };
            let mut arms = Vec::from(measured(host.ticks as u64));
            arms.extend(day_one_sizes(day, mean).0);
            played(&arrivals, host, digest, &arms);
        }
    }
}

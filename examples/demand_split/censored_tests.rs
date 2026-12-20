use super::*;

#[test]
fn saturated_history_does_not_pick_a_unique_next_split() {
    let first = [1, 1];
    let worlds = [[3, 1], [1, 3]];
    let receipts = worlds.map(|truth| service(first, truth));
    assert_eq!(receipts, [[1, 1]; 2]);
    for (truth, incorrect) in worlds.into_iter().zip(worlds.into_iter().rev()) {
        assert_eq!(sum(service(truth, truth)), HIGH);
        assert_eq!(sum(service(incorrect, truth)), 2);
    }
    // A different equally ambiguous receipt can settle what to do: once
    // the issued split spends the whole budget productively, holding works
    // throughout its compatible box, including both hidden worlds.
    for hidden in [[2, 2], [4, 3]] {
        let issued = [2, 2];
        let observed = service(issued, hidden);
        assert_eq!(observed, issued);
        let hold = quote(Bounds::from_service(issued, observed), HIGH, None, issued);
        assert_eq!((hold.units, hold.missed), (issued, 0));
    }
    assert_eq!(Bounds::from_service([2, 0], [1, 0]).high, [1, CAP]);
}

#[test]
fn censored_quote_matches_a_literal_referee() {
    // Directly filter all possible initial demands by their actual receipts,
    // rather than relying on the receiver's interval construction.
    let mut worst_gap = 0;
    let mut comparisons = 0;
    let mut direct = 0;
    let mut visits = 0;
    let changes = [(LOW, HIGH), (HIGH, LOW), (LOW, LOW), (HIGH, HIGH)];
    for (units, budget) in changes
        .into_iter()
        .flat_map(|(previous, next)| (0..=previous).map(move |old| ([old, previous - old], next)))
    {
        for a in 0..=units[0] {
            for b in 0..=units[1] {
                let delivered = [a, b];
                let worlds: Vec<_> = (0..=CAP)
                    .flat_map(|i| (0..=CAP).map(move |j| [i, j]))
                    .filter(|&d| service(units, d) == delivered)
                    .collect();
                let bounds = Bounds::from_service(units, delivered);
                let hints = (0..=CAP).flat_map(|i| (0..=CAP).map(move |j| Some([i, j])));
                for hint in std::iter::once(None).chain(hints) {
                    let keep = split(budget, units)[0];
                    let score = |cut| {
                        worlds
                            .iter()
                            .map(|&d| {
                                let w = 1 + if Some(d) == hint {
                                    worlds.len() as u64
                                } else {
                                    0
                                };
                                w * ((d[0] + d[1]).min(budget)
                                    - d[0].min(cut)
                                    - d[1].min(budget - cut))
                            })
                            .sum::<u64>()
                    };
                    let want = (0..=budget)
                        .map(|cut| (score(cut), cut.abs_diff(keep), cut))
                        .min()
                        .unwrap();
                    let got = quote(bounds, budget, hint, units);
                    let extra = hint.is_some_and(|point| worlds.contains(&point));
                    assert_eq!(got.weight, worlds.len() as u64 * (1 + u64::from(extra)));
                    assert_eq!(got.units, [want.2, budget - want.2]);
                    worst_gap = worst_gap.max(got.missed.abs_diff(want.0));
                    direct += worlds.len() as u64 * (budget + 1);
                    visits += got.visits;
                    comparisons += 1;
                }
            }
        }
    }
    assert_eq!(worst_gap, 0);
    println!(
        "{comparisons} quotes; worst gap={worst_gap}; direct split/world={direct}; joint visits={visits}; table={} bytes",
        size_of::<Queues>()
    );
}

#[test]
fn paid_counter_is_causal_and_settles_once_across_restart() {
    let mut desk = Dispatcher::new(RuleSet::Explore, EVEN, [3, 1]);
    let (issue, _) = desk.issue();
    assert_eq!(issue.units, [1, 1]);
    assert!(desk.settle(issue.epoch, [1, 1]));
    assert!(!desk.settle(issue.epoch, [0, 0]));
    assert_eq!(desk.exact(), [3, 1]); // Do not train on the saturated pair.
    assert!(!desk.request(false, 0).0);
    assert!(!desk.request(true, 2).0); // Exact fee tie at 1/4 job.
    assert!(desk.request(true, 1).0);
    assert!(!desk.request(true, 1).0);

    let counter = Counter {
        epoch: issue.epoch,
        arrives: 1,
        rejected: [0, 2],
    };
    let saved = desk.checkpoint();
    let mut restored = Dispatcher::resume(RuleSet::Explore, EVEN, saved);
    assert!(!restored.deliver(Counter {
        arrives: 2,
        ..counter
    }));
    assert!(!restored.deliver(Counter {
        epoch: issue.epoch + 1,
        ..counter
    }));
    assert!(restored.deliver(counter));
    assert!(!restored.deliver(Counter {
        rejected: [2, 0],
        ..counter
    }));
    assert!(desk.deliver(counter));
    assert_eq!(restored.issue(), desk.issue());
    assert_eq!(restored.pending.unwrap().units, [1, 3]);

    // Same service and spending rights, but a late reply cannot silently
    // replace the last exact forecast before the next physical issue.
    let mut missing = Dispatcher::resume(RuleSet::Explore, EVEN, saved);
    assert!(!missing.deliver(Counter {
        arrives: 2,
        ..counter
    }));
    assert_eq!(missing.issue().0.units, [3, 1]);
    assert!(!missing.deliver(Counter {
        arrives: 2,
        ..counter
    }));
    let mut forgotten = Dispatcher::new(RuleSet::NoMemory, EVEN, [3, 1]);
    let (issue, _) = forgotten.issue();
    assert!(forgotten.settle(issue.epoch, [1, 1]));
    assert!(forgotten.request(true, 0).0);
    assert_eq!(forgotten.issue().0.units, [2, 2]);
}

#[test]
fn replay_keeps_the_quiet_loss_and_reprices_before_issuing() {
    let held = replay(RuleSet::Hold, 0, false, true);
    let cheap = replay(RuleSet::Explore, 0, false, true);
    let dear = replay(RuleSet::Explore, UNITS_PER_JOB, false, true);
    let denied = replay(RuleSet::Explore, 0, false, false);
    let no_counter = replay(RuleSet::NoCounter, 0, false, true);
    assert!(cheap[0].reads > held[0].reads);
    assert_eq!(cheap[0].served, held[0].served);
    assert!(cheap[1].served > held[1].served);
    assert_ne!(cheap[1].served, dear[1].served);
    assert!(dear.iter().all(|leg| leg.reads == 0));
    assert_eq!(denied, no_counter);
    let scrambled = replay(RuleSet::Explore, 0, true, true);
    assert_ne!(cheap[1], scrambled[1]);
    for scores in [held, cheap, dear, denied, scrambled] {
        for leg in scores {
            assert_eq!(leg.served + leg.stranded, (LOW + HIGH) * LEG as u64 / 2);
        }
    }
}

use super::*;

#[path = "../support/checkout.rs"]
mod checkout;

fn golden() -> Vec<f64> {
    (0..TASKS)
        .map(|task| 0.618_033_988_749_894_9_f64.powi(task as i32))
        .collect()
}

/// The four-task row is left to the tour, which compares its printed
/// figures with the limit printed beside them.
#[test]
fn searches_of_two_and_three_tasks_attain_both_proved_limits_exactly() {
    for (tasks, cap, look) in SEARCHES.into_iter().filter(|search| search.0 <= 3) {
        let (behind, ahead, _) = worst(tasks, 12, cap, look).unwrap();
        let found = (i128::from(behind) * 70, i128::from(ahead) * 70);
        assert_eq!(
            found,
            limits(tasks, cap, look).unwrap(),
            "{tasks} tasks, cap {cap}, look {look}"
        );
    }
}

#[test]
fn limits_are_the_stated_formulas() {
    // Two tasks: behind look/2 + (cap - look), ahead cap - look/2.
    assert_eq!(limits(2, 4, 1), Some((840 * 7 / 2, 840 * 7 / 2)));
    assert_eq!(limits(2, 4, 4), Some((840 * 2, 840 * 2)));
    // At one unit a turn both are the kernel's H_n - 1 and 1 - 1/n.
    assert_eq!(limits(4, 1, 1), Some((840 * 13 / 12, 840 * 3 / 4)));
    assert_eq!(limits(8, 64, 0), None);
    assert_eq!(limits(8, 64, 65), None);
    assert_eq!(limits(9, 64, 1), None);
}

#[test]
fn limits_hold_when_shares_and_costs_change_every_turn() {
    for tasks in [2, 3, 5, 7, 8] {
        for cap in [1, 3, 64] {
            for look in [1, cap] {
                let mut seed = (tasks as u64) << 32 | cap << 8 | look;
                let mut draw = move || {
                    seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
                    mix(seed)
                };
                let (mut sharing, mut meter) =
                    (Sharing::new(Rule::Owed(look), tasks, 0), Meter::new(tasks));
                for _ in 0..20_000 {
                    // A third of the weights are zero; costs run from 0 to the cap.
                    let weights: Vec<f64> = (0..tasks)
                        .map(|_| match draw() % 3 {
                            0 => 0.0,
                            _ => (1 + draw() % 1_000) as f64,
                        })
                        .collect();
                    let Some(ends) = ends(&weights, WHOLE) else {
                        continue;
                    };
                    let task = sharing.pick(&ends).unwrap();
                    let spent = draw() % (cap + 1);
                    sharing.charge(&ends, task, spent).unwrap();
                    meter.count(&ends, task, spent);
                }
                let limit = limits(tasks, cap, look).unwrap();
                assert!(
                    within(&meter, WHOLE, limit),
                    "{tasks} tasks, cap {cap}, look {look}"
                );
            }
        }
    }
}

#[test]
fn every_table_run_of_the_two_owed_rules_is_within_its_limit() {
    for weights in [vec![1.0; TASKS], golden()] {
        for (costs, _) in COSTS {
            for look in [1, CAP] {
                let pattern = |task, turn| cost(costs, task, turn);
                let ends = ends(&weights, WHOLE).unwrap();
                let (meter, _) = run(Rule::Owed(look), ends, 200_000, pattern, |_| None).unwrap();
                assert!(within(&meter, WHOLE, limits(TASKS, CAP, look).unwrap()));
            }
        }
    }
}

#[test]
fn at_one_unit_a_turn_charged_after_is_the_kernel_rule() {
    let ends = ends(&golden(), WHOLE).unwrap();
    let (mut after, mut kernel) = (
        Sharing::new(Rule::Owed(1), TASKS, 0),
        Sharing::new(Rule::Turns, TASKS, 0),
    );
    for _ in 0..5_000 {
        let task = after.pick(&ends).unwrap();
        after.charge(&ends, task, 1).unwrap();
        assert_eq!(kernel.pick(&ends), Some(task));
        assert_eq!(after.owed(), kernel.owed());
    }
}

#[test]
fn owed_keeps_the_original_bill_when_eligibility_changes() {
    let mut ranked = Sharing::with(Rule::Owed(1), 2, 0, Zero::Ranked);
    let mut kept = Sharing::with(Rule::Owed(1), 2, 0, Zero::Kept);
    for book in [&mut ranked, &mut kept] {
        book.set(&[3, -3]);
    }
    assert_eq!(ranked.pick(&[0, 4]), Some(0));
    assert_eq!(kept.pick(&[0, 4]), Some(1));
    // The offer has since changed, but neither bill uses the new widths.
    ranked.charge(&[3, 4], 0, 2).unwrap();
    kept.charge(&[3, 4], 1, 2).unwrap();
    assert_eq!(ranked.owed(), &[-5, 5]);
    assert_eq!(kept.owed(), &[3, -3]);
}

#[test]
fn with_even_shares_reserving_changes_no_turn() {
    let ends = ends(&[1.0; TASKS], WHOLE).unwrap();
    let (mut after, mut reserve) = (
        Sharing::new(Rule::Owed(1), TASKS, 0),
        Sharing::new(Rule::Owed(CAP), TASKS, 0),
    );
    let mut taken = [0u64; TASKS];
    for _ in 0..20_000 {
        let task = after.pick(&ends).unwrap();
        assert_eq!(reserve.pick(&ends), Some(task));
        let spent = cost(Costs::Mixed, task, taken[task]);
        taken[task] += 1;
        after.charge(&ends, task, spent).unwrap();
        reserve.charge(&ends, task, spent).unwrap();
        assert_eq!(after.owed(), reserve.owed());
    }
}

#[test]
fn ignoring_cost_hands_the_always_largest_task_most_of_the_budget() {
    let even = [1.0; TASKS];
    assert_eq!(heavy_part(Rule::Owed(1), &even), Some(1250));
    assert_eq!(heavy_part(Rule::Owed(CAP), &even), Some(1250));
    assert_eq!(heavy_part(Rule::Turns, &even), Some(9014));
    assert_eq!(heavy_part(Rule::Rotation, &even), Some(9014));
}

#[test]
fn one_turn_over_the_stated_largest_passes_the_proved_limit() {
    let pattern = |task, turn| cost(Costs::Over, task, turn);
    let ends = ends(&[1.0; TASKS], WHOLE).unwrap();
    let (meter, _) = run(Rule::Owed(CAP), ends, 200_000, pattern, |_| None).unwrap();
    assert!(!within(&meter, WHOLE, limits(TASKS, CAP, CAP).unwrap()));
    // The task that took it is 640 less its own eighth ahead.
    assert_eq!(meter.ahead[0], i128::from(WHOLE) * 560);
}

#[test]
fn a_stopped_task_ranked_with_the_rest_spins_and_keeping_or_handing_on_prevents_it() {
    use departure::{Trigger, replay};
    for look in [1, CAP] {
        let rule = Rule::Owed(look);
        let run = |zero| replay(rule, Trigger::MostOwedAfterHalf, zero, BUDGET).unwrap();
        let ranked = run(Zero::Ranked);
        assert_eq!(ranked.idle, 1_000);
        assert!(ranked.meter.total < BUDGET);
        for zero in [Zero::Kept, Zero::HandedOn] {
            let other = run(zero);
            assert_eq!(ranked.spent_at_departure, other.spent_at_departure);
            assert_eq!((other.idle, other.meter.total), (0, BUDGET));
        }
    }
}

#[test]
fn with_the_balance_kept_every_task_stays_inside_the_limit_proved_for_pauses() {
    use departure::{Trigger, replay};
    for look in [1, CAP] {
        // Half of (twice the largest turn less the look-ahead) for each
        // other task, in the meter's units.
        let limit = i128::from((2 * CAP - look) * (TASKS as u64 - 1) * WHOLE) / 2;
        for trigger in [Trigger::AfterTurns(15_000), Trigger::MostOwedAfterHalf] {
            let meter = replay(Rule::Owed(look), trigger, Zero::Kept, BUDGET)
                .unwrap()
                .meter;
            assert!(
                meter
                    .behind
                    .iter()
                    .chain(&meter.ahead)
                    .all(|&lag| lag <= limit)
            );
        }
    }
}

#[test]
fn only_one_pick_in_a_price_tie_keeps_the_service_limit() {
    use morph::credit::{reserve, settle};
    use morph::paid_read::price_read;
    use morph::partition::Partition;

    // Only A and C compete, so changing the sleepers cannot change these outcomes.
    let opening = [3, -2];
    let shares = Partition::from_ends(&[0, 4]).unwrap();
    let [short, long] = [1, 2].map(|cost| {
        [(1, 0), (2, 1)].map(|(look, winner)| {
            let mut ready = opening; // A is ready even at zero width.
            let pick = reserve(&mut ready, shares, look).unwrap();
            assert_eq!(pick, winner);
            settle(&mut ready, shares, pick, look, cost).unwrap();
            ready
        })
    });
    assert_eq!(short, [[-1, 2], opening]);
    assert_eq!(long, [[-5, 6], opening]);

    let loss = |[a, c]: [i64; 2]| a.unsigned_abs().max(c.unsigned_abs());
    let rows = [short.map(|b| 3 * loss(b)), long.map(loss)];
    assert_eq!(rows, [[6, 9], [6, 3]]);
    let quote = price_read(&rows, 4, 0).unwrap();
    assert_eq!((quote.stop, quote.informed, quote.buy), (12, 9, true));
    assert!(!price_read(&rows, 4, 1).unwrap().buy);

    // At 7:1, quote in half ticks so the fee is one. The quote alone stops.
    let halves = [short.map(|b| 14 * loss(b)), long.map(|b| 2 * loss(b))];
    let quote = price_read(&halves, 8, 1).unwrap();
    assert_eq!((quote.stop, quote.informed, quote.buy), (40, 34, false));
    let read = quote.informed + 8;
    assert_eq!(read, 2 * 21);

    for (b, d, pair, blind, buy) in [(-11, 10, 16, 24, true), (-10, 9, 15, 20, false)] {
        let safe = |[a, c]: [i64; 2]| {
            let mut ledger = [a, b, c, d];
            ledger.sort_unstable();
            assert!(ledger[0] >= -11 && ledger[3] <= 11);
            // The two extreme pair sums are opposites on a zero-sum ledger.
            ledger[2] + ledger[3] <= 15
        };
        let c = long[0][1];
        assert_eq!(c + d, pair);
        if pair > 15 {
            // After an expensive A pick, the loser of the next CD contest keeps 12.
            assert_eq!([c + 2 * 3, d + 2], [12, 12]);
        }
        let allowed = [short.map(safe), long.map(safe)];
        assert_eq!(allowed, [[true, true], [pair <= 15, true]]);
        // A on short and C on long are safe. A blind pick must pass both.
        let stop = (0..2)
            .filter(|&i| allowed[0][i] && allowed[1][i])
            .map(|i| halves[0][i] + halves[1][i])
            .min()
            .unwrap();
        assert_eq!((stop, read < stop), (2 * blind, buy));
    }
}

#[test]
fn all_policies_see_the_same_departure_not_a_balance_selected_event() {
    let both = [Zero::Kept, Zero::HandedOn];
    for ((rule, _), zero) in rules(CAP, TASKS)
        .into_iter()
        .flat_map(|rule| both.map(|z| (rule, z)))
    {
        let r = departure::replay(rule, departure::Trigger::AfterTurns(40), zero, 4000).unwrap();
        assert_eq!(r.departed, 40);
        assert!((40..=40 * CAP).contains(&r.spent_at_departure));
        assert_eq!((r.idle, r.meter.spent.iter().sum::<u64>()), (0, 4000));
        assert!(r.meter.excess < CAP);
    }
}

#[test]
fn crossing_turn_is_charged_in_full_but_compared_at_exact_budget() {
    // Two 7-unit turns, one per task. At cutoff 10 the second has spent only 3.
    let (m, ends) = run(Rule::Rotation, vec![1, 2], 10, |_, _| 7, |_| None).unwrap();
    assert_eq!((m.total, m.excess), (10, 4));
    assert_eq!(m.spent, [7, 3]);
    assert_eq!((m.lag(&ends, 0), m.lag(&ends, 1)), (-4, 4));
}

#[test]
fn chain_stays_within_the_list_limit_and_the_fork_by_fork_recurrence() {
    for look in [1, CAP] {
        let (whole, [one, forks]) = chain(6, Rule::Owed(look), Costs::Mixed).unwrap();
        assert!(within(&one, whole, limits(7, CAP, look).unwrap()));
        // A child's lag is its share of its fork's lag plus its own balance
        // at that fork, which the two-task limits bound. `node` bounds the
        // lag of the part of the chain below each fork, times 840 * whole.
        let fork = limits(2, CAP, look).unwrap();
        let whole = i128::from(whole);
        let mut node = (0, 0);
        for leaf in 0..7 {
            let (behind, ahead) = match leaf {
                6 => node,
                _ => (node.0 / 16 + fork.0 * whole, node.1 / 16 + fork.1 * whole),
            };
            assert!(forks.behind[leaf] * 840 <= behind && forks.ahead[leaf] * 840 <= ahead);
            node = (
                node.0 / 16 * 15 + fork.0 * whole,
                node.1 / 16 * 15 + fork.1 * whole,
            );
        }
    }
}

#[test]
fn line_costs_add_up_to_each_file_on_disk_and_every_rule_reads_them_all() {
    let folder = checkout::root().join("examples/support/snapshot");
    let files = load(&[folder.into_os_string().into_string().unwrap()]).unwrap();
    let (names, lines): (Vec<String>, Vec<Vec<u64>>) = files.into_iter().unzip();
    let sizes: Vec<u64> = lines.iter().map(|file| file.iter().sum()).collect();
    for (name, &size) in names.iter().zip(&sizes) {
        let mut input = crate::snapshot::open(name).unwrap();
        let on_disk = std::io::copy(&mut input, &mut std::io::sink()).unwrap();
        assert_eq!(on_disk, size, "{name}");
    }
    let cap = lines.iter().flatten().copied().max().unwrap();
    let by_size: Vec<f64> = sizes.iter().map(|&size| size as f64).collect();
    for weights in [by_size, vec![1.0; names.len()]] {
        for (rule, label) in rules(cap, names.len()) {
            let (_, meter) = read(rule, &lines, weights.clone(), Zero::Kept).unwrap();
            assert_eq!(meter.spent, sizes, "{label}");
        }
    }
}

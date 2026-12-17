use super::*;

#[path = "../support/checkout.rs"]
mod checkout;

const OWED: [Rule; 2] = [Rule::Owed(1), Rule::Owed(CAP)];
const LOADS: [Work; 4] = [Work::Busy, Work::OneIdle, Work::Bursts, Work::Halves];

/// As every printed table runs: a task with nothing to do keeps its balance.
fn simulate(admit: Admit, rule: Rule, load: &Load) -> Option<Report> {
    simulate_with(admit, rule, load, Zero::Kept)
}

fn widths(weights: &[f64]) -> Vec<u64> {
    let ends = ends(weights, |_| true).unwrap();
    (0..ends.len())
        .map(|task| ends[task] - task.checked_sub(1).map_or(0, |before| ends[before]))
        .collect()
}

/// One task that gets work at tick 5, after the allowance has filled to
/// its cap, and then makes exactly these calls.
fn after_filling(admit: Admit, calls: &[u64]) -> Report {
    let load = Load {
        weights: &[1.0],
        groups: &[0],
        calls: &|_, turn| calls.get(turn as usize).copied(),
        open: &|_, tick| tick >= 5,
        rate: &|_| RATE,
        cap: CAP,
        burst: BURST,
        ticks: 20,
    };
    simulate(admit, Rule::Owed(1), &load).unwrap()
}

#[test]
fn reserve_stays_inside_the_burst_cap_and_debt_within_one_call_of_it() {
    for work in LOADS {
        for rule in [Rule::Owed(1), Rule::Owed(CAP), Rule::Turns, Rule::Lottery] {
            let reserve = made_up(work, Admit::Reserve, false, rule, BURST, false).unwrap();
            assert!(reserve.excess <= 0 && reserve.held < CAP && reserve.discarded == 0);
            let debt = made_up(work, Admit::Debt, false, rule, BURST, false).unwrap();
            assert!(debt.excess < CAP as i64 && debt.held == 0 && debt.discarded == 0);
        }
    }
}

#[test]
fn both_limits_on_spending_are_reached_exactly() {
    // 163 in hand: 64 and 35 leave 64, and a last 64 leaves nothing.
    assert_eq!(after_filling(Admit::Reserve, &[64, 35, 64]).excess, 0);
    // 163 in hand: three calls of 54 leave 1, and a call of 64 overdraws by 63.
    assert_eq!(
        after_filling(Admit::Debt, &[54, 54, 54, 64]).excess,
        CAP as i64 - 1
    );
    // Reserve holds back 63 when 127 are in hand and the call costs 64.
    assert_eq!(
        made_up(
            Work::Busy,
            Admit::Reserve,
            false,
            Rule::Owed(1),
            BURST,
            false
        )
        .unwrap()
        .held,
        CAP - 1
    );
}

#[test]
fn one_unit_less_burst_cap_discards_allowance_while_work_waits() {
    let at = |burst| {
        made_up(
            Work::Busy,
            Admit::Reserve,
            false,
            Rule::Owed(1),
            burst,
            false,
        )
        .unwrap()
    };
    assert_eq!(at(BURST).discarded, 0);
    assert!(at(BURST - 1).discarded > 0);
    // Below one largest call nothing is ever admitted.
    assert_eq!(at(CAP - 1).spent, 0);
    assert_eq!(at(CAP - 1).waits, vec![TICKS; TASKS]);
}

#[test]
fn every_wait_is_inside_the_proved_limit() {
    let even = vec![1.0; TASKS];
    let steep: Vec<f64> = (0..TASKS).map(|task| 0.4f64.powi(task as i32)).collect();
    for weights in [golden(), even, steep] {
        let widths = widths(&weights);
        for (halves, slowest) in [(false, RATE), (true, RATE / 2)] {
            for rule in OWED {
                let Rule::Owed(look) = rule else {
                    unreachable!()
                };
                for admit in [Admit::Reserve, Admit::Debt] {
                    let load = Load {
                        weights: &weights,
                        groups: &[0; TASKS],
                        calls: &call,
                        open: &|_, _| true,
                        rate: &|tick| {
                            if halves && tick >= 5_000 {
                                RATE / 2
                            } else {
                                RATE
                            }
                        },
                        cap: CAP,
                        burst: BURST,
                        ticks: TICKS,
                    };
                    let report = simulate(admit, rule, &load).unwrap();
                    for (task, &width) in widths.iter().enumerate() {
                        let limit = wait_limit(limits(TASKS, CAP, look), width, CAP, slowest);
                        assert!(
                            report.waits[task] <= limit,
                            "{task}: {} > {limit}",
                            report.waits[task]
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn the_wait_limit_is_the_stated_formula() {
    // Two even tasks, cap 64, rate 100, charged afterwards: behind 64 - 1/2,
    // ahead 64 - 1/2, so 1 + (127 / (1/2) + 63) / 100 = 1 + 3.17, rounded down.
    assert_eq!(limits(2, 64, 1), (840 * 64 - 420, 840 * 64 - 420));
    assert_eq!(wait_limit(limits(2, 64, 1), WHOLE / 2, 64, 100), 4);
    // Reserving: behind 32, ahead 32, so 1 + (64 / (1/2) + 63) / 100 = 2.91.
    assert_eq!(limits(2, 64, 64), (840 * 32, 840 * 32));
    assert_eq!(wait_limit(limits(2, 64, 64), WHOLE / 2, 64, 100), 2);
}

#[test]
fn a_small_share_can_wait_a_whole_denominator_at_unit_cost_and_rate() {
    for den in [8, 64, 1024] {
        let load = Load {
            weights: &[(den - 1) as f64, 1.0],
            groups: &[0, 0],
            calls: &|_, _| Some(1),
            open: &|_, _| true,
            rate: &|_| 1,
            cap: 1,
            burst: 1,
            ticks: 4 * den,
        };
        let report = simulate(Admit::Reserve, Rule::Owed(1), &load).unwrap();
        assert_eq!(report.calls[1], 4);
        assert_eq!(report.waits[1], den);
        let window = simulate(Admit::Window(2), Rule::Owed(1), &load).unwrap();
        // Here beta + alpha = 1, so two partial windows add at most two ticks.
        assert!(window.waits[1] <= den + 3);
        let apart = Load {
            groups: &[0, 1],
            ..load
        };
        let separate = simulate(Admit::Reserve, Rule::Owed(1), &apart).unwrap();
        assert_eq!(separate.waits[1], den);
    }
}

#[test]
fn resetting_one_unit_of_debt_per_window_gives_linear_excess() {
    for windows in [1, 8, 64] {
        let load = Load {
            weights: &[1.0],
            groups: &[0],
            calls: &|_, _| Some(3),
            open: &|_, _| true,
            rate: &|_| 1,
            cap: 3,
            burst: 3,
            ticks: 2 * windows,
        };
        let report = simulate(Admit::Window(2), Rule::Owed(1), &load).unwrap();
        assert_eq!((report.spent, report.allowed), (3 * windows, 2 * windows));
        assert_eq!(report.excess, windows as i64 - 1);
    }
}

#[test]
fn separate_bursts_add_but_an_idle_shares_discard_keeps_growing() {
    for h in [3, 20, 200] {
        let load = Load {
            weights: &[1.0, 1.0],
            groups: &[0, 1],
            calls: &|_, _| Some(1),
            open: &|task, _| task == 1,
            rate: &|_| 2,
            cap: 1,
            burst: 2,
            ticks: h,
        };
        let idle = simulate(Admit::Reserve, Rule::Owed(1), &load).unwrap();
        assert_eq!((idle.spent, idle.discarded, idle.held), (h, h - 2, 2));
        let both = Load {
            open: &|_, tick| tick == h - 1,
            ..load
        };
        let full = simulate(Admit::Reserve, Rule::Owed(1), &both).unwrap();
        assert_eq!((full.tick_most, full.excess), (4, 2));
    }
}

#[test]
fn a_fixed_window_passes_any_limit_given_time_and_doubles_at_a_boundary() {
    let run = |ticks| {
        let load = Load {
            weights: &golden(),
            groups: &[0; TASKS],
            calls: &call,
            open: &|_, _| true,
            rate: &|_| RATE,
            cap: CAP,
            burst: BURST,
            ticks,
        };
        simulate(Admit::Window(WINDOW), Rule::Owed(1), &load)
            .unwrap()
            .excess
    };
    // Past the first window the excess grows by more than a unit a tick.
    assert!(run(1_000) > CAP as i64);
    assert!(run(2_000) - run(1_000) > 1_000 && run(4_000) - run(2_000) > 2_000);
    // Work in the last tick of one window and the first of the next.
    let window = made_up(
        Work::Bursts,
        Admit::Window(WINDOW),
        false,
        Rule::Owed(1),
        BURST,
        false,
    )
    .unwrap();
    assert!(window.stretch_most >= 2 * RATE * WINDOW);
    for admit in [Admit::Reserve, Admit::Debt] {
        let bucket = made_up(Work::Bursts, admit, false, Rule::Owed(1), BURST, false).unwrap();
        assert!(bucket.stretch_most < BURST + RATE * (WINDOW - 1) + CAP);
    }
}

#[test]
fn separate_allowances_throw_away_an_idle_share() {
    let together = made_up(
        Work::OneIdle,
        Admit::Reserve,
        false,
        Rule::Owed(1),
        BURST,
        false,
    )
    .unwrap();
    let apart = made_up(
        Work::OneIdle,
        Admit::Reserve,
        true,
        Rule::Owed(1),
        BURST,
        false,
    )
    .unwrap();
    // The idle task's share of 2,500 ticks of allowance, less what its cap holds.
    let share = widths(&golden())[0] * RATE * 2_500 / WHOLE;
    assert_eq!(together.discarded, 0);
    assert!(apart.discarded + CAP + RATE >= share && apart.discarded <= share + TASKS as u64);
    assert!(apart.spent + apart.discarded <= together.spent + CAP * TASKS as u64);
}

#[test]
fn every_arrangement_meets_the_oversize_call() {
    for (name, admit, separate) in ARRANGEMENTS {
        let report = made_up(Work::Busy, admit, separate, Rule::Owed(1), BURST, true).unwrap();
        assert!(report.calls[HUGE.0] > HUGE.1, "{name}");
        match (admit, separate) {
            (Admit::Reserve, false) => assert!(report.excess <= (HUGE.2 - CAP) as i64),
            (Admit::Debt, false) => assert!(report.excess < HUGE.2 as i64),
            _ => {}
        }
    }
}

#[test]
fn finite_lists_are_read_whole_and_no_sooner_than_the_allowance_permits() {
    let lists: [Vec<u64>; 3] = [vec![7; 40], vec![64, 1, 64, 1, 30], vec![13; 3]];
    let total: u64 = lists.iter().flatten().sum();
    for (name, admit, separate) in ARRANGEMENTS {
        let load = Load {
            weights: &[280.0, 160.0, 39.0],
            groups: if separate { &[0, 1, 2] } else { &[0, 0, 0] },
            calls: &|task, turn| lists[task].get(turn as usize).copied(),
            open: &|_, _| true,
            rate: &|_| 10,
            cap: CAP,
            burst: CAP + 9,
            ticks: 10_000,
        };
        let report = simulate(admit, Rule::Owed(1), &load).unwrap();
        assert_eq!(report.spent, total, "{name}");
        assert_eq!(report.stretches.iter().sum::<u64>(), total);
        assert_eq!(report.calls, [40, 5, 3]);
        let finished = report.finished.unwrap();
        if matches!(admit, Admit::Reserve) {
            assert!(finished >= total.div_ceil(10), "{name}: {finished}");
        }
    }
}

#[test]
fn the_lines_of_a_file_cost_exactly_its_bytes_on_disk() {
    let folder = checkout::root().join("examples/support/snapshot");
    let files = load(&[folder.into_os_string().into_string().unwrap()]).unwrap();
    assert!(files.len() >= 2);
    for (path, lines) in files {
        let mut input = crate::snapshot::open(&path).unwrap();
        let on_disk = std::io::copy(&mut input, &mut std::io::sink()).unwrap();
        assert_eq!(lines.iter().sum::<u64>(), on_disk, "{path}");
    }
}

#[test]
fn every_team_arrangement_stays_inside_its_proved_excess_against_the_common_limit() {
    let mut caps = Vec::new();
    for (name, admit, groups) in TEAMS {
        let report = team(admit, &groups).unwrap();
        let buckets = *groups.iter().max().unwrap() as u64 + 1;
        if let Some(limit) = excess_limit(admit, report.cap, buckets) {
            assert!(report.excess <= limit, "{name}: {}", report.excess);
        }
        // One allowance wastes nothing in the idle spell; any split of it
        // throws away most of the small team's quarter of 2,500 ticks.
        match buckets {
            1 => assert_eq!(report.discarded, 0, "{name}"),
            _ => assert!((62_000..=62_500).contains(&report.discarded), "{name}"),
        }
        caps.push(report.cap);
    }
    // 163; 64 + 75 and 64 + 25; four of 64 + 19 and four of 64 + 7.
    assert_eq!(caps, [163, 163, 1_000, 228, 228, 1_000, 616]);
    // Two allowances do pass the common limit that one allowance keeps.
    assert!(team(Admit::Reserve, &TEAMS[3].2).unwrap().excess > 0);
}

#[test]
fn a_run_cut_off_is_told_apart_from_one_that_cannot_finish() {
    let lists: [Vec<u64>; 2] = [vec![7; 40], vec![64, 1, 64]];
    let run = |admit, groups: &[usize], weights: &[f64], burst, ticks| {
        let load = Load {
            weights,
            groups,
            calls: &|task, turn| lists[task].get(turn as usize).copied(),
            open: &|_, _| true,
            rate: &|_| 10,
            cap: CAP,
            burst,
            ticks,
        };
        simulate(admit, Rule::Owed(1), &load).unwrap()
    };
    let even = [1.0, 1.0];
    let whole = run(Admit::Reserve, &[0, 0], &even, CAP + 9, 10_000);
    let End::Finished(tick) = end(&whole) else {
        panic!("the uncut run finishes");
    };
    assert_eq!(whole.ticks, tick);
    // The same run stopped early is cut off, and nothing more is claimed.
    let cut = run(Admit::Reserve, &[0, 0], &even, CAP + 9, tick - 1);
    assert_eq!(end(&cut), End::CutOff(tick - 1));
    assert!(!cut.stuck && cut.spent < whole.spent);
    // A cap below the largest call never lets reserve start a call.
    let short = run(Admit::Reserve, &[0, 0], &even, CAP - 1, 500);
    assert_eq!((end(&short), short.spent), (End::Cannot, 0));
    // Debt with the same cap is not stuck: it finishes.
    let debt = run(Admit::Debt, &[0, 0], &even, CAP - 1, 10_000);
    assert!(matches!(end(&debt), End::Finished(_)));
    // An allowance of its own that rounds to no share never receives anything.
    for admit in [Admit::Reserve, Admit::Debt, Admit::Window(WINDOW)] {
        let none = run(admit, &[0, 1], &[1.0, 1e-9], CAP + 9, 500);
        assert_eq!((end(&none), none.calls[1]), (End::Cannot, 0));
    }
}

#[test]
fn a_shorter_last_stretch_is_kept_apart_from_the_complete_ones() {
    let one = |calls: &'static [u64], ticks| {
        let load = Load {
            weights: &[1.0],
            groups: &[0],
            calls: &|_, turn| calls.get(turn as usize).copied(),
            open: &|_, _| true,
            rate: &|_| 10,
            cap: 10,
            burst: 19,
            ticks,
        };
        simulate(Admit::Reserve, Rule::Owed(1), &load).unwrap()
    };
    // Ten units a tick and calls of ten: one call a tick.
    let report = one(&[10; 23], 1_000);
    assert_eq!(report.finished, Some(23));
    assert_eq!(stretches(&report), (&[100, 100][..], Some((30, 3))));
    // Ending on a boundary leaves no shorter stretch.
    assert_eq!(stretches(&one(&[10; 20], 1_000)), (&[100, 100][..], None));
    // A run shorter than one stretch has only the shorter one.
    let brief = one(&[10; 4], 1_000);
    assert_eq!(stretches(&brief), (&[][..], Some((40, 4))));
    assert!(brief.ticks < WINDOW && brief.stretch_most == 40);
    // A cut-off run is divided the same way.
    assert_eq!(stretches(&one(&[10; 23], 15)), (&[100][..], Some((50, 5))));
}

#[test]
fn handing_on_lets_a_task_that_keeps_pausing_fall_behind_without_limit() {
    for ticks in [20, 200, 2_000] {
        for admit in [Admit::Reserve, Admit::Debt] {
            let kept = pauses::pausing(admit, Zero::Kept, ticks).unwrap();
            let handed = pauses::pausing(admit, Zero::HandedOn, ticks).unwrap();
            // Half the ticks are contested and the pausing task's share of
            // those is half: it is owed a quarter of the calls.
            assert_eq!(kept.calls, [3 * ticks / 4, ticks / 4]);
            assert_eq!(handed.calls, [ticks, 0]);
            // Kept, the first task is half a unit ahead after each contested
            // call it wins and level again after the next.
            let half = i128::from(WHOLE) / 2;
            assert_eq!((kept.meter.behind[1], kept.meter.ahead[0]), (half, half));
            assert_eq!((kept.meter.behind[0], kept.meter.ahead[1]), (0, 0));
            assert_eq!(handed.meter.behind[1], i128::from(ticks / 2) * half);
        }
    }
}

#[test]
fn with_the_balance_kept_one_allowance_stays_inside_the_limit_proved_for_pauses() {
    let inside = |report: Report, tasks, cap| {
        let limit = i128::from(pauses::limit(tasks, cap, 1) * WHOLE) / 2;
        let meter = report.meter;
        meter
            .behind
            .iter()
            .chain(&meter.ahead)
            .all(|&lag| lag <= limit)
    };
    for (_, admit, _) in ARRANGEMENTS.into_iter().filter(|row| !row.2) {
        for work in LOADS {
            let report = made_up(work, admit, false, Rule::Owed(1), BURST, false).unwrap();
            assert!(inside(report, TASKS, CAP));
        }
        assert!(inside(team(admit, &[0; 8]).unwrap(), 8, CAP));
        assert!(inside(
            pauses::pausing(admit, Zero::Kept, 2_000).unwrap(),
            2,
            1
        ));
    }
}

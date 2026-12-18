use super::*;

// Literal sensor: walk the actual half-window and compare the observation
// with each world's remaining fault budget. No oriented charts or masks.
fn observed(n: u32, site: u32, world: World) -> bool {
    (0..n / 2).any(|offset| (site + offset) % n == world.rank)
}

fn child(n: u32, worlds: &[World], site: u32, yes: bool) -> Vec<World> {
    let mut kept = Vec::new();
    for &world in worlds {
        if observed(n, site, world) == yes {
            kept.push(world);
        } else if world.clean {
            kept.push(World {
                clean: false,
                ..world
            });
        }
    }
    kept
}

fn unanimous(worlds: &[World]) -> bool {
    worlds.iter().all(|w| w.b) || worlds.iter().all(|w| !w.b)
}

fn literal_walk(n: u32, from: u32, to: u32) -> u32 {
    let clockwise = (to + n - from) % n;
    clockwise.min(n - clockwise)
}

fn literal_finish(desk: &Desk, site: u32) -> u32 {
    desk.dock.map_or(0, |dock| literal_walk(desk.n, site, dock))
}

fn oracle<F: Fn(u32, bool) -> u128>(
    desk: &Desk,
    rights: &Rights<F>,
    worlds: &[World],
) -> Option<u32> {
    let mut best = unanimous(worlds).then(|| literal_finish(desk, desk.head));
    if worlds.is_empty() {
        return None;
    }
    for g in 0..desk.n {
        if rights.first & (1 << g) == 0 {
            continue;
        }
        let branch = |r| {
            let after = child(desk.n, worlds, g, r);
            if unanimous(&after) {
                return Some(literal_finish(desk, g));
            }
            (0..desk.n)
                .filter(|&s| (rights.second)(g, r) & (1 << s) != 0)
                .filter(|&s| {
                    [false, true]
                        .into_iter()
                        .all(|v| unanimous(&child(desk.n, &after, s, v)))
                })
                .map(|s| literal_walk(desk.n, g, s) + desk.toll + literal_finish(desk, s))
                .min()
        };
        if let (Some(no), Some(yes)) = (branch(false), branch(true)) {
            let cost = literal_walk(desk.n, desk.head, g) + desk.toll + no.max(yes);
            best = Some(best.map_or(cost, |prev| prev.min(cost)));
        }
    }
    best.filter(|&cost| cost <= desk.cutoff)
}

fn replay<F: Fn(u32, bool) -> u128>(
    desk: &Desk,
    rights: &Rights<F>,
    worlds: &[World],
    plan: Plan,
) -> u32 {
    let mut worst = 0;
    for &world in worlds {
        match plan {
            Plan::Act(b) => {
                assert_eq!(b, world.b);
                worst = literal_finish(desk, desk.head);
            }
            Plan::Scan(first, after) => {
                assert_ne!(rights.first & (1 << first), 0);
                let initial = literal_walk(desk.n, desk.head, first) + desk.toll;
                for reply in [false, true] {
                    let damage = reply != observed(desk.n, first, world);
                    if damage && !world.clean {
                        continue;
                    }
                    match after[usize::from(reply)] {
                        Next::Act(b) => {
                            assert_eq!(b, world.b);
                            worst = worst.max(initial + literal_finish(desk, first));
                        }
                        Next::Scan(second, answers) => {
                            assert_ne!((rights.second)(first, reply) & (1 << second), 0);
                            let truth = observed(desk.n, second, world);
                            assert_eq!(answers[usize::from(truth)], world.b);
                            if world.clean && !damage {
                                assert_eq!(answers[usize::from(!truth)], world.b);
                            }
                            let cost = initial
                                + literal_walk(desk.n, first, second)
                                + desk.toll
                                + literal_finish(desk, second);
                            worst = worst.max(cost);
                        }
                    }
                }
            }
        }
    }
    assert!(worst <= desk.cutoff);
    worst
}

fn check<F: Fn(u32, bool) -> u128>(
    desk: &Desk,
    rights: &Rights<F>,
    worlds: &[World],
    free_lifts: bool,
) -> Option<u32> {
    let actual = solve(desk, rights, worlds, free_lifts);
    let expected = oracle(desk, rights, worlds);
    assert_eq!(actual.map(|(cost, _)| cost), expected);
    if let Some((cost, plan)) = actual {
        assert_eq!(replay(desk, rights, worlds, plan), cost);
    }
    expected
}

#[test]
fn two_scan_five_histories_are_necessary_under_motion_or_fixed_rights() {
    const SHORT: u32 = 5; // Three motion edges, two scan tolls.
    const EXACT: u32 = 6;
    let mut desk = Desk {
        n: SITES,
        head: HEAD,
        toll: 1,
        cutoff: SHORT,
        dock: None,
    };
    let free = all(desk.n);
    let unrestricted = Rights {
        first: free,
        second: |_, _| free,
    };
    assert_eq!(check(&desk, &unrestricted, &FIXTURE, true), None);
    for omit in 0..FIXTURE.len() {
        let smaller: Vec<_> = FIXTURE
            .iter()
            .copied()
            .enumerate()
            .filter_map(|(i, w)| (i != omit).then_some(w))
            .collect();
        assert!(check(&desk, &unrestricted, &smaller, true).is_some());
    }

    desk.cutoff = EXACT;
    assert_eq!(check(&desk, &unrestricted, &FIXTURE, true), Some(EXACT));
    let pinned = (1 << 0) | (1 << 9);
    let one_polarity = Rights {
        first: pinned,
        second: |_, _| pinned,
    };
    assert_eq!(check(&desk, &one_polarity, &FIXTURE, false), None);
    desk.dock = Some(HEAD);
    assert_eq!(check(&desk, &unrestricted, &FIXTURE, false), None);
    desk.cutoff = 8;
    assert_eq!(check(&desk, &unrestricted, &FIXTURE, false), Some(8));

    // Forbid just the ordered pair of physical lift classes forced by the
    // full support. With a slack deadline each deletion again suffices.
    let chart_n = desk.n / 2;
    let restricted = Rights {
        first: free,
        second: |first, _| match first % chart_n {
            0 => free & !((1 << 3) | (1 << 9)),
            3 => free & !((1 << 0) | (1 << 6)),
            _ => free,
        },
    };
    desk.dock = None;
    desk.cutoff = desk.n + 2;
    assert_eq!(check(&desk, &restricted, &FIXTURE, false), None);
    for omit in 0..FIXTURE.len() {
        let smaller: Vec<_> = FIXTURE
            .iter()
            .copied()
            .enumerate()
            .filter_map(|(i, w)| (i != omit).then_some(w))
            .collect();
        assert!(check(&desk, &restricted, &smaller, false).is_some());
    }
}

#[test]
fn two_scan_wrap_path_lifts_to_adjacent_physical_sites() {
    // Here the required chart endpoints are five chart steps apart on
    // the line and one on the quotient ring. Neither endpoint can repeat.
    let worlds = [
        FIXTURE[0],
        World {
            rank: SITES / 2,
            ..FIXTURE[2]
        },
        World {
            rank: 1,
            ..FIXTURE[3]
        },
        FIXTURE[4],
    ];
    let desk = Desk {
        n: SITES,
        head: 0,
        toll: 1,
        cutoff: 3,
        dock: None,
    };
    let menu = all(desk.n);
    let rights = Rights {
        first: menu,
        second: |_, _| menu,
    };
    assert_eq!(check(&desk, &rights, &worlds, true), Some(3));
    assert_eq!(
        solve(&desk, &rights, &worlds, true),
        Some((
            3,
            Plan::Scan(0, [Next::Act(false), Next::Scan(1, [true, false])])
        )),
    );
}

#[test]
fn two_scan_structural_solver_matches_literal_histories() {
    // One of absent, spent A/B, fresh A/B at each physical rank.
    for n in [4_u32, 6] {
        for mut code in 1..5_u32.pow(n) {
            let head = code % n;
            let mut worlds = Vec::new();
            for rank in 0..n {
                let tag = code % 5;
                if tag != 0 {
                    worlds.push(World {
                        rank,
                        b: tag % 2 == 0,
                        clean: tag >= 3,
                    });
                }
                code /= 5;
            }
            let mut desk = Desk {
                n,
                head,
                toll: 1,
                cutoff: n + 2,
                dock: None,
            };
            let menu = all(n);
            let free = Rights {
                first: menu,
                second: |_, _| menu,
            };
            check(&desk, &free, &worlds, true);
            check(&desk, &free, &worlds, false);
            let restricted = Rights {
                first: menu & !(1 << head),
                second: |first: u32, yes| {
                    if yes { menu & !(1 << first) } else { 0 }
                },
            };
            desk.cutoff = n / 2 + 2;
            check(&desk, &restricted, &worlds, false);
        }
    }
}

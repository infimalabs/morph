use super::*;

// Enumerate the source chosen for replacement *before* the policy issues a
// read. Then enumerate the payload of each receipt from that source. Values
// other than the two truthful pulse values have the same compatibility class.
const ALPHABET: [u8; 3] = [0, 2, 255];

#[derive(Clone, Copy)]
struct World {
    action: Decision,
    word: [u8; DIRECT + 1],
    fault: Option<Fault>,
}

fn assignments() -> Vec<World> {
    let mut worlds = Vec::new();
    for cells in WORLDS {
        let total = (cells[1] + cells[2] + cells[3] + cells[4]) as u8;
        let pulse = cells[2] as u8;
        let action = if total >= LIMIT {
            Decision::Charge
        } else {
            Decision::Waive
        };
        let clean = World {
            action,
            word: [pulse, pulse, pulse, pulse, total],
            fault: None,
        };
        worlds.push(clean);
        for (source, primary) in [(0, A), (1, B), (2, C)] {
            for value in ALPHABET {
                let copy = if primary == A {
                    ALPHABET.as_slice()
                } else {
                    &[pulse]
                };
                for &again in copy {
                    let mut w = clean;
                    w.word[primary] = value;
                    w.word[COPY] = again;
                    w.fault = Some(Fault {
                        source,
                        values: w.word[..DIRECT].try_into().unwrap(),
                    });
                    worlds.push(w);
                }
            }
        }
    }
    worlds
}

#[derive(Clone, Copy)]
struct Order {
    id: usize,
    delay: u8,
    spends_crew: bool,
    bill: u32,
}

fn oracle_orders(route: Route, bought: &[usize], direct: bool) -> [Option<Order>; 2] {
    let report = |id, delay, spends_crew| {
        Some(Order {
            id,
            delay,
            spends_crew,
            bill: 9,
        })
    };
    match bought {
        [] => [
            report(A, 1, false),
            direct.then_some(Order {
                id: DIRECT,
                delay: 1,
                spends_crew: false,
                bill: 22,
            }),
        ],
        [A] => [report(B, 1, false), None],
        [A, B] => [
            match route {
                Route::Remote => report(C, 1, false),
                Route::Late => report(C, 2, false),
                Route::Shared => report(COPY, 1, false),
                Route::Field => report(C, 1, true),
            },
            None,
        ],
        _ => [None; 2],
    }
}

// Evaluate every legal terminal action and every next order, branching on
// literal replies. A timeout never chooses a branch using the drained value.
fn best_exact(
    route: Route,
    direct: bool,
    live: &[World],
    bought: &mut Vec<usize>,
    tick: u8,
    crew: bool,
) -> Option<u32> {
    if crew && tick <= 3 && live.iter().all(|w| w.action == live[0].action) {
        return Some(0);
    }
    if tick >= 3 || !crew {
        return None;
    }
    oracle_orders(route, bought, direct)
        .into_iter()
        .flatten()
        .filter_map(|order| {
            let arrival = tick + order.delay;
            if arrival > 3 {
                return None;
            }
            bought.push(order.id);
            let mut worst = Some(0);
            for value in ALPHABET.into_iter().chain([7, 9]) {
                let branch: Vec<_> = live
                    .iter()
                    .copied()
                    .filter(|w| w.word[order.id] == value)
                    .collect();
                if branch.is_empty() {
                    continue;
                }
                match best_exact(
                    route,
                    direct,
                    &branch,
                    bought,
                    arrival,
                    crew && !order.spends_crew,
                ) {
                    Some(cost) => worst = worst.map(|n| n.max(cost)),
                    None => {
                        worst = None;
                        break;
                    }
                }
            }
            bought.pop();
            worst.map(|n| n + order.bill)
        })
        .min()
}

fn literal_band(worlds: &[World], trace: &[(usize, u8)]) -> Decision {
    let mut actions = worlds
        .iter()
        .filter(|w| trace.iter().all(|&(id, v)| w.word[id] == v))
        .map(|w| w.action);
    let Some(first) = actions.next() else {
        return Decision::Inconsistent;
    };
    if actions.all(|other| other == first) {
        first
    } else {
        Decision::Hold
    }
}

fn packets(trace: &[(usize, u8)]) -> impl Iterator<Item = Packet> + Clone + '_ {
    trace.iter().map(|&(id, value)| Packet {
        id,
        epoch: EPOCH,
        arrival: CLOSE,
        total: value.into(),
    })
}

#[test]
fn source_action_domain_disagreement_equals_fixed_assignments() {
    let mut meter = desk();
    let worlds = assignments();
    for first in ALPHABET {
        for second in ALPHABET {
            let prefix = [(A, first), (B, second)];
            assert_eq!(
                band(&meter, packets(&prefix)),
                literal_band(&worlds, &prefix)
            );
            for follow in [C, COPY] {
                for third in ALPHABET {
                    let trace = [prefix[0], prefix[1], (follow, third)];
                    assert_eq!(band(&meter, packets(&trace)), literal_band(&worlds, &trace));
                }
            }
        }
    }

    for value in [7, 9, u8::MAX] {
        let trace = [(DIRECT, value)];
        assert_eq!(band(&meter, packets(&trace)), literal_band(&worlds, &trace));
    }

    // Coherent adversary: A always speaks for the low world, B for high.
    // Neither truth incurs more than one damaged domain even if A is reread.
    let split = [(A, 0), (B, 2), (COPY, 0)];
    assert_eq!(literal_band(&worlds, &split), Decision::Hold);
    assert_eq!(
        literal_band(&worlds, &[(A, 0), (B, 2), (C, 2)]),
        Decision::Charge
    );
    // A is allowed to change its payload on the second receipt. Here its
    // changed report excludes the low world, despite only two domains.
    let changed = [(A, 0), (B, 2), (COPY, 2)];
    assert_eq!(literal_band(&worlds, &changed), Decision::Charge);

    // If replacements are charged independently per receipt, the duplicate
    // counts as a third position. On the same split transcript it favours low.
    meter.source[COPY] = COPY as u8;
    assert_eq!(band(&meter, packets(&split)), Decision::Waive);
    // A new epoch with its own budget is not a third domain under the OLD
    // budget. Each candidate can spend one replacement in each separate epoch.
    let old = &split[..2];
    let new = &split[2..];
    for truth in [0, 2] {
        assert!(old.iter().filter(|&&(_, v)| v != truth).count() <= 1);
        assert!(new.iter().filter(|&&(_, v)| v != truth).count() <= 1);
    }
}

#[test]
fn source_action_adaptive_policy_uses_available_reports_and_terminal_rights() {
    let meter = desk();
    let worlds = assignments();
    for route in [Route::Remote, Route::Late, Route::Shared, Route::Field] {
        let mut worst = Some(0);
        for world in &worlds {
            let high = usize::from(world.action == Decision::Charge);
            let (ledger, action) = run(&meter, &WORLDS[high], world.fault, route, Policy::Adaptive);
            let paid: Vec<_> = ledger.paid.iter().flatten().collect();
            let opening = [(A, world.word[A]), (B, world.word[B])];
            let needs_third = literal_band(&worlds, &opening) == Decision::Hold;
            assert_eq!(
                paid.len(),
                if !needs_third || route != Route::Remote {
                    2
                } else {
                    3
                }
            );
            let drained: Vec<_> = paid
                .iter()
                .map(|p| (usize::from(p.frame[2]), p.frame[6]))
                .collect();
            assert_eq!(ledger.verdict(&meter), literal_band(&worlds, &drained));
            for (turn, p) in paid.iter().enumerate() {
                assert_eq!(
                    (p.issue, p.arrival, p.frame.len(), p.fee),
                    (ISSUE + turn as u8, ISSUE + turn as u8 + 1, 7, 2)
                );
            }
            if action == Decision::Hold {
                worst = None;
            } else {
                assert_eq!(action, world.action);
                worst = worst.map(|n: u32| n.max(cost(&ledger, action)));
            }
        }
        assert_eq!(
            worst,
            best_exact(route, false, &worlds, &mut Vec::new(), 0, true)
        );
        assert_eq!(worst, (route == Route::Remote).then_some(27));
        assert_eq!(
            best_exact(route, true, &worlds, &mut Vec::new(), 0, true),
            Some(22)
        );
    }
}

#[test]
fn source_action_drained_evidence_does_not_restore_issue_slot() {
    let meter = desk();
    let fault = Fault {
        source: 0,
        values: [0; DIRECT],
    };
    for (route, evidence, issued, arrival) in [
        (Route::Remote, Decision::Charge, Decision::Charge, CLOSE),
        (Route::Late, Decision::Hold, Decision::Hold, CLOSE + 1),
        (Route::Field, Decision::Charge, Decision::Hold, CLOSE),
        (Route::Shared, Decision::Hold, Decision::Hold, CLOSE),
    ] {
        let (ledger, action) = run(&meter, &WORLDS[1], Some(fault), route, Policy::BuyOnDispute);
        assert_eq!(
            (ledger.verdict(&meter), action, ledger.drain()),
            (evidence, issued, arrival)
        );
        assert_eq!(
            (
                ledger.paid.iter().flatten().count(),
                ledger.fee(),
                ledger.bytes()
            ),
            (3, 6, 21)
        );
        let third = ledger.paid[2].unwrap();
        assert_eq!(third.packet.is_some(), route != Route::Late);
        assert_eq!(ledger.issue_slot, route != Route::Field);
        assert_eq!(
            cost(&ledger, action),
            if action == Decision::Hold { 59 } else { 27 }
        );
    }
    for (plan, expected) in [
        (Policy::Direct, (Decision::Charge, 22)),
        (Policy::Hold, (Decision::Hold, 32)),
    ] {
        let (ledger, action) = run(&meter, &WORLDS[1], Some(fault), Route::Field, plan);
        assert_eq!((action, cost(&ledger, action)), expected);
    }
    let (ledger, action) = run(&meter, &WORLDS[1], None, Route::Remote, Policy::Adaptive);
    assert_eq!(
        (action, cost(&ledger, action), ledger.drain()),
        (Decision::Charge, 18, CLOSE - 1)
    );
}

use super::*;

fn switch_bank(mut live: u16, dial: u32) -> (u16, u64) {
    let mut mask = 1;
    for on in 1..=TOP {
        for off in 0..on {
            if dial >= on {
                live |= mask;
            } else if dial <= off {
                live &= !mask;
            }
            mask <<= 1;
        }
    }
    (live, BASE + u64::from(live.count_ones()))
}

fn worlds(request: Request) -> BTreeMap<u16, u16> {
    let mut lookup = BTreeMap::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut pending = vec![(0, 0u16, 0)];
    while let Some((dial, literal, saved)) = pending.pop() {
        if !seen.insert((dial, literal)) {
            continue;
        }
        if dial == request.dial && BASE + u64::from(literal.count_ones()) == request.active {
            assert!(lookup.insert(saved, literal).is_none());
        }
        for next in 0..=TOP {
            let (actual, count) = switch_bank(literal, next);
            let (saved, slots) = relays(saved, next);
            assert_eq!(count, slots);
            pending.push((next, actual, saved));
        }
    }
    lookup
}

#[derive(Clone)]
struct History {
    tape: Vec<(u32, u64)>,
    bill: u64,
}

fn histories(r: Request, opening: u16) -> Vec<History> {
    let mut frontier = vec![(
        opening,
        r.dial,
        History {
            tape: Vec::new(),
            bill: 0,
        },
    )];
    let mut complete = Vec::new();
    while let Some((live, dial, path)) = frontier.pop() {
        if live == opening && dial == r.dial {
            complete.push(path.clone());
        }
        if (path.tape.len() as u32 + 1) * PROBE_WAIT > r.deadline {
            continue;
        }
        for cmd in (r.floor..=TOP).filter(|&cmd| cmd != dial) {
            let (next, slots) = switch_bank(live, cmd);
            if slots >= r.service {
                let mut branch = path.clone();
                branch.tape.push((cmd, slots));
                branch.bill += 1 + u64::from(PROBE_WAIT) * (1 + r.active.saturating_sub(slots));
                frontier.push((next, cmd, branch));
            }
        }
    }
    complete
}

// Legal history pairs must use the same next command on equal transcripts.
// Once receipts diverge, each branch may use a different suffix.
fn jointly_causal(a: &History, b: &History, same_decision: bool) -> bool {
    for ((cmd_a, heard_a), (cmd_b, heard_b)) in a.tape.iter().zip(&b.tape) {
        if cmd_a != cmd_b {
            return false;
        }
        if heard_a != heard_b {
            return true;
        }
    }
    same_decision && a.tape.len() == b.tape.len()
}

fn cheapest(r: Request, [a, b]: [u16; 2]) -> Option<u64> {
    let allowed = |live| switch_bank(live, r.next_dial).1 >= r.target.max(r.service);
    let a_paths = histories(r, a);
    let b_paths = histories(r, b);
    let same = allowed(a) == allowed(b);
    a_paths
        .iter()
        .flat_map(|left| {
            b_paths
                .iter()
                .filter(move |right| jointly_causal(left, right, same))
                .map(move |right| left.bill.max(right.bill))
        })
        .min()
}

#[test]
fn relay_decision_matches_the_independent_returning_history_search() {
    let base = Request::default();
    let literal = worlds(base);
    let starts = bank(base);
    assert_eq!(
        starts.iter().map(|p| p.opening).collect::<Vec<_>>(),
        literal.keys().copied().collect::<Vec<_>>()
    );
    let inputs: [u16; 2] = literal
        .values()
        .copied()
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    for floor in 0..=OPEN_DIAL {
        for deadline in 0..=DEADLINE {
            for service in BASE..=ACTIVE {
                for target in (BASE + 6)..=(BASE + 8) {
                    let r = Request {
                        floor,
                        deadline,
                        service,
                        target,
                        ..base
                    };
                    let answer = quote(r, &starts, r.dial, r.deadline);
                    assert_eq!(
                        answer.as_ref().map(|q| q.worst),
                        cheapest(r, inputs),
                        "floor={floor} deadline={deadline} service={service} target={target}"
                    );
                    for (&saved, &real) in &literal {
                        let got = replay(r, saved, answer.as_ref());
                        let mut live = real;
                        for &(dial, reported) in &got.commands {
                            let (next, expected) = switch_bank(live, dial);
                            assert_eq!(reported, expected);
                            live = next;
                        }
                        assert_eq!(live, real, "restore literal switches, not just total");
                        assert_eq!(got.restored, saved);
                        if let Some(yes) = got.result {
                            let (_, slots) = switch_bank(real, r.next_dial);
                            assert_eq!(yes, slots >= r.target.max(r.service));
                            assert_eq!(got.final_slots, if yes { slots } else { r.active });
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn relay_decision_keeps_full_recovery_and_abstention_as_controls() {
    let r = Request::default();
    let starts = bank(r);
    for start in &starts {
        let mut live = start.opening;
        let found = read_back(TOP, r.dial, r.active, r.floor, |d| {
            let (next, count) = relays(live, d);
            live = next;
            count
        });
        assert_eq!(found, Some(start.opening));
        assert_eq!(live, start.opening);
    }
    let direct = Request {
        floor: OPEN_DIAL,
        target: BASE + 6,
        ..r
    };
    assert_eq!(
        read_back(TOP, r.dial, r.active, direct.floor, |_| panic!(
            "unsafe probe"
        )),
        None
    );
    let answer = choose(direct, &starts).unwrap();
    assert!(matches!(answer.plan, Plan::Decide(true)));
    let priced = choose(r, &starts).unwrap();
    assert_eq!(priced.worst, TIGHT_BILL);
    let got: Vec<_> = starts
        .iter()
        .map(|p| replay(r, p.opening, Some(&priced)))
        .collect();
    assert_eq!(
        got.iter().map(|result| result.bill.total()).max(),
        Some(priced.worst)
    );
    assert!(got.iter().any(|result| result.result == Some(true)));
    assert!(got.iter().any(|result| result.result == Some(false)));
    for r in [
        Request {
            floor: OPEN_DIAL,
            ..r
        },
        Request {
            service: ACTIVE,
            ..r
        },
        Request {
            deadline: DEADLINE - PROBE_WAIT,
            ..r
        },
        Request {
            refusal: TIGHT_BILL,
            ..r
        },
    ] {
        let chosen = choose(r, &starts);
        assert!(chosen.is_none());
        for pair in &starts {
            let abstained = replay(r, pair.opening, chosen.as_ref());
            assert!(abstained.commands.is_empty());
            assert_eq!(abstained.result, None);
            assert_eq!(abstained.bill.total(), r.refusal);
        }
    }
}

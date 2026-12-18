use super::*;

// Enumerate a joint action at each possible world, then reject any table
// that uses information a recipient cannot see. No masks or policy encoding.
fn literal_risk(desk: &Desk, worlds: &[World; WORLDS], buy: Purchase) -> u64 {
    let mut states = Vec::new();
    for &world in worlds {
        let ages = std::array::from_fn::<_, PORTS, _>(|s| truth(s, world[s]));
        if let Some([_, _, old]) = desk.cached
            && ages[0] != (old == 1)
        {
            continue;
        }
        let received = std::array::from_fn::<_, PORTS, _>(|i| {
            let a = desk.asks[i];
            let routed = match buy {
                Purchase::Stop => false,
                Purchase::Shared => a.source == 0,
                Purchase::Separate(mask) => mask & (1 << i) != 0,
            };
            (routed && a.allows && desk.arrival[i] <= a.deadline).then_some(ages[a.source])
        });
        states.push((ages, received));
    }
    (0..4_usize.pow(states.len() as u32))
        .filter_map(|mut word| {
            let mut actions = Vec::new();
            let mut loss = 0;
            for (ages, evidence) in &states {
                let choice = word % 4;
                word /= 4;
                if choice.count_ones() as usize > desk.capacity {
                    return None;
                }
                for (i, &seen) in evidence.iter().enumerate() {
                    let yes = choice & (1 << i) != 0;
                    for (earlier, &old_choice) in actions.iter().enumerate() {
                        if states[earlier].1[i] == seen && (old_choice ^ choice) & (1 << i) != 0 {
                            return None;
                        }
                    }
                    let a = desk.asks[i];
                    if yes != ages[a.source] {
                        loss += a.mistake;
                    }
                }
                actions.push(choice);
            }
            Some(loss)
        })
        .min()
        .unwrap()
}

#[test]
fn shared_queue_quote_matches_literal_feasible_action_tables() {
    let worlds = worlds();
    for (name, desk) in cases() {
        let masks = Masks::new(&desk, &worlds);
        let stop = quote(&desk, masks, Purchase::Stop);
        let shared = quote(&desk, masks, Purchase::Shared);
        for buy in [
            Purchase::Stop,
            Purchase::Shared,
            Purchase::Separate(1),
            Purchase::Separate(2),
            Purchase::Separate(3),
        ] {
            let q = quote(&desk, masks, buy);
            assert_eq!(q.risk, literal_risk(&desk, &worlds, buy), "{name} {buy:?}");
            let bills: u64 = worlds
                .iter()
                .enumerate()
                .filter(|(i, _)| masks.prior & (1 << i) != 0)
                .map(|(_, world)| execute(&desk, q, *world).bill(desk.fee))
                .sum();
            assert_eq!(q.total, bills, "{name} {buy:?}");
        }
        let additive: u64 = individual_gains(&desk, masks).iter().sum();
        if desk.capacity == PORTS {
            assert_eq!(stop.risk - shared.risk, additive);
        } else {
            assert_eq!(additive, 9 * masks.mass());
            assert_eq!(stop.risk - shared.risk, 5 * masks.mass());
        }
    }
}

#[test]
fn shared_queue_spends_once_without_sharing_an_action_slot() {
    let worlds = worlds();
    for (name, desk) in cases() {
        let masks = Masks::new(&desk, &worlds);
        let stop = quote(&desk, masks, Purchase::Stop);
        let shared = quote(&desk, masks, Purchase::Shared);
        let both = quote(&desk, masks, Purchase::Separate(3));
        let best_separate = [
            stop.total,
            both.total,
            quote(&desk, masks, Purchase::Separate(1)).total,
            quote(&desk, masks, Purchase::Separate(2)).total,
        ]
        .into_iter()
        .min()
        .unwrap();
        let expected = match name {
            "additive" => (9, 8, 9, [Evidence::Age(true); PORTS]),
            "capacity-one" => (9, 12, 9, [Evidence::Age(true); PORTS]),
            "fee-tie" => (9, 9, 9, [Evidence::Age(true); PORTS]),
            "late" => (9, 13, 9, [Evidence::Age(true), Evidence::Late]),
            "restricted" => (9, 12, 9, [Evidence::Age(true), Evidence::Denied]),
            "distinct-snapshots" => (9, 8, 6, [Evidence::Age(true), Evidence::OtherSnapshot]),
            "copied" => (0, 2, 0, [Evidence::Age(true); PORTS]),
            _ => unreachable!(),
        };
        let got = execute(&desk, shared, worlds[1]);
        let mass = masks.mass();
        assert_eq!(
            (stop.total, shared.total, best_separate, got.evidence),
            (
                expected.0 * mass,
                expected.1 * mass,
                expected.2 * mass,
                expected.3
            )
        );
        assert_eq!(got.reads, u64::from(name != "copied"));
        match name {
            "additive" => {
                assert_eq!(execute(&desk, stop, worlds[1]).review, [false; PORTS]);
                assert_eq!(got.review, [true; PORTS]);
                assert_eq!(got.frames, [Some([7, 10, 1]); PORTS]);
                assert_eq!(got.loss, 0);
            }
            "capacity-one" => assert_eq!(got.review, [false, true]),
            "late" => assert_eq!(got.frames[1], got.frames[0]),
            "restricted" | "distinct-snapshots" => assert_eq!(got.frames[1], None),
            _ => {}
        }
    }
}

#[test]
fn shared_queue_reply_cannot_change_scope_or_snapshot() {
    let [allowed, mut denied] = Desk::default().asks;
    denied.allows = false;
    assert_eq!(denied.admit([7, 10, 1], 12), Evidence::Denied);
    for frame in [[6, 10, 1], [7, 9, 1], [8, 11, 1]] {
        assert_eq!(allowed.admit(frame, 12), Evidence::OtherSnapshot);
    }
    assert_eq!(allowed.admit([7, 10, 0], 13), Evidence::Age(false));
    assert_eq!(allowed.admit([7, 10, 0], 14), Evidence::Late);
}

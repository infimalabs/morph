//! Can the plant provide the same settled excess as the notice receiver?
use super::{Bill, Load, Plant, Rule, TICKS, balance::Balance, counted_run};

// Permission and the final identity check belong to the actuator, not the price test.
fn apply(balance: &mut Balance, held: &mut i32, proposed: i32, price: u128, enabled: bool) -> bool {
    if !enabled || proposed == *held || !balance.due(price) {
        return false;
    }
    *held = proposed;
    balance.committed();
    true
}

// Only for a host with the exact response model and an undelayed service reading.
// Compare the previously declined proposal with what its held command just delivered.
fn modeled(p: Plant, price: i64) -> (Bill, usize, usize) {
    assert_eq!(p.delay, 0);
    let mut balance = Balance::default();
    let (mut active, mut service, mut sensor) = (p.goal, p.goal, [p.goal; 13]);
    let (mut bill, mut changes, mut shadows) = (Bill::default(), 0, 0);
    let mut declined = None;
    for t in 0..TICKS {
        let previous = service;
        let reading = p.observe(active, t, &mut service, &mut sensor);
        let loss = (p.goal - reading).abs();
        bill.error += i64::from(loss);
        if let Some(other) = declined.take() {
            let alternative = p.service_after(other, t, previous);
            balance.observe(i128::from(loss - (p.goal - alternative).abs()));
            shadows += 1;
        }
        if t + 1 == TICKS {
            break;
        }
        bill.decisions += 1;
        let proposed = (active + (p.goal - reading).signum()).clamp(0, 2 * p.goal);
        if proposed != active {
            if apply(&mut balance, &mut active, proposed, price as u128, true) {
                bill.movement += 1;
                changes += 1;
            } else {
                declined = Some(proposed);
            }
        }
    }
    bill.movement += i64::from(active.abs_diff(p.goal));
    (bill, changes, shadows)
}

pub(super) fn report() {
    println!(
        "Plants: goal 20, speed 20, delay zero, 96 ticks. Tracking error + decisions + retunes + price × movement including teardown; add one unit per exact shadow evaluation (assumed, not measured CPU)."
    );
    println!(
        "load | price | policy | changes | error | moves | checks | retunes | shadows | total"
    );
    for load in [Load::Steady, Load::Alternate(8), Load::Reversed] {
        let p = Plant {
            goal: 20,
            speed: 20,
            delay: 0,
            load,
        };
        for price in [1, 8] {
            let row = |name, b: Bill, changes, shadows: usize| {
                println!(
                    "{load:?} | {price} | {name} | {changes} | {} | {} | {} | {} | {shadows} | {}",
                    b.error,
                    b.movement,
                    b.decisions,
                    b.retunes,
                    b.cost(price) + shadows as i64
                );
            };
            // Without an alternate response sensor, abstain before paying for a controller.
            let (b, n) = counted_run(p, Rule::Hold, price);
            row("hold / no model", b, n, 0);
            let (b, n) = counted_run(p, Rule::Local, price);
            row("original local", b, n, 0);
            let (b, n, s) = modeled(p, price);
            row("revision + model", b, n, s);
        }
    }
    let steady = Plant {
        goal: 20,
        speed: 20,
        delay: 1,
        load: Load::Steady,
    };
    let reversed = Plant {
        load: Load::Reversed,
        ..steady
    };
    let (mut a, mut b, mut sa, mut sb) = (20, 20, [20; 13], [20; 13]);
    for t in 0..=TICKS / 2 {
        assert_eq!(
            steady.observe(20, t, &mut a, &mut sa),
            reversed.observe(20, t, &mut b, &mut sb)
        );
    }
    for p in [steady, reversed] {
        let loss = |command| (20 - p.service_after(command, TICKS / 2, 20)).abs();
        println!(
            "{:?}: identical delivered prefix through tick 48 (reading 20); settled physical losses at 48 for commands 20 / 18: {} / {}; excess {}.",
            p.load,
            loss(20),
            loss(18),
            loss(20) - loss(18)
        );
    }
    let mut balance = Balance::default();
    let mut held = 20;
    balance.observe(3);
    assert!(balance.due(3));
    assert!(!apply(&mut balance, &mut held, 19, 3, false));
    assert_eq!(held, 20);
    assert!(!apply(&mut balance, &mut held, 20, 3, true));
    assert!(apply(&mut balance, &mut held, 19, 3, true));
    assert!(!balance.due(3));
    println!(
        "Settled excess 3, price 3: switch off leaves command 20; unchanged proposal leaves debt due; re-enable and admit 19, only then reset. Shared balance {} bytes.",
        size_of::<Balance>()
    );
}

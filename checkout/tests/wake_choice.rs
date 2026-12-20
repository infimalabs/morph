#[allow(dead_code)]
#[path = "support/wake.rs"]
mod wake;

use crate::wake::{Action, BreakEven, Decision, Evidence, Request, Service, decide};

const CASE: Request = Request {
    now: 10,
    ready: 8,
    deadline: 28,
    startup: 2,
    launch_price: 8,
    wait_price: 1,
    service: Service::Unknown,
};

fn known(earliest: i64, latest: i64) -> Service {
    Service::Bounded { earliest, latest }
}

fn as_case(service: Service) -> Decision {
    decide(Request { service, ..CASE })
}

#[test]
fn startup_is_a_reservation_not_a_race_the_incumbent_can_win() {
    for service in [CASE.now, CASE.now + 1, CASE.now + 2] {
        let result = as_case(known(service, service));
        assert_eq!(result.action, Action::Wait);
        assert_eq!(result.break_even, Some(BreakEven { least: 0, most: 0 }));
    }
    assert_eq!(as_case(known(20, 20)).action, Action::Wait);
    assert_eq!(as_case(known(21, 21)).action, Action::Launch);
    let uncertain = as_case(known(20, 21));
    assert_eq!(uncertain.action, Action::Ambiguous);
    assert_eq!(uncertain.reconsider_at, 20);
    assert_eq!(uncertain.break_even, Some(BreakEven { least: 8, most: 9 }));
}

#[test]
fn unsupported_readings_and_rescans_do_not_move_the_hard_bound() {
    for (service, reason) in [
        (Service::Unknown, Evidence::Unknown),
        (Service::Stale, Evidence::Stale),
        (known(7, 9), Evidence::Stale),
        (known(22, 21), Evidence::Contradictory),
    ] {
        let result = as_case(service);
        assert_eq!(
            (result.action, result.evidence, result.reconsider_at),
            (Action::Ambiguous, reason, 28)
        );
        assert_eq!(result.break_even, Some(BreakEven { least: 0, most: 18 }));
    }
    for now in [10, 11, 22, 27] {
        let result = decide(Request { now, ..CASE });
        assert_eq!(result.reconsider_at, CASE.deadline);
        assert_ne!(result.action, Action::Launch);
    }
    for now in [28, 29, i64::MAX] {
        assert_eq!(
            decide(Request {
                now,
                service: known(22, 21),
                ..CASE
            }),
            Decision {
                action: Action::Due,
                reconsider_at: now,
                evidence: Evidence::Deadline,
                break_even: None,
            }
        );
    }
    let rollback = decide(Request {
        now: 7,
        service: known(28, 30),
        ..CASE
    });
    assert_eq!(
        (rollback.action, rollback.evidence, rollback.reconsider_at),
        (Action::Ambiguous, Evidence::BeforeReady, CASE.ready)
    );
}

#[test]
fn extreme_prices_and_clocks_stay_exact() {
    let request = Request {
        now: i64::MIN,
        ready: i64::MIN,
        deadline: i64::MAX - 1,
        startup: u64::MAX,
        launch_price: u64::MAX,
        wait_price: u64::MAX,
        service: known(i64::MAX, i64::MAX),
    };
    let maximum = u128::from(u64::MAX);
    assert_eq!(
        decide(request).break_even.unwrap().least,
        maximum * (maximum - 1)
    );
    assert_eq!(decide(request).action, Action::Launch);
    assert_eq!(
        decide(Request {
            service: known(request.deadline, request.deadline),
            ..request
        })
        .action,
        Action::Wait
    );
    assert_eq!(
        decide(Request {
            launch_price: 0,
            wait_price: 0,
            ..request
        })
        .action,
        Action::Wait
    );
}

#[test]
fn interval_endpoints_match_enumerated_timing_bills() {
    // Iterate all small admissible futures and classify them by their signed
    // bills. The reference neither uses the monotonic endpoint reduction nor
    // compares a clamped formula for the action.
    for deadline in 1..=5 {
        for earliest in 0..=deadline + 1 {
            for latest in earliest..=deadline + 1 {
                for startup in 0..=3 {
                    for launch_price in 0..=5 {
                        for wait_price in 0..=2 {
                            let arguments = Request {
                                now: 0,
                                ready: 0,
                                deadline,
                                startup,
                                launch_price,
                                wait_price,
                                service: known(earliest, latest),
                            };
                            let result = decide(arguments);
                            let launch_bill = i128::from(startup) * i128::from(wait_price)
                                + i128::from(launch_price);
                            let bills = (earliest..=latest).map(|service| {
                                // Waiting leaves the row claimable through
                                // the deadline, including an exact tie.
                                let time = if service <= deadline {
                                    i128::from(service)
                                } else {
                                    i128::from(deadline) + i128::from(startup)
                                };
                                time * i128::from(wait_price)
                            });
                            let pays = bills.clone().filter(|&bill| bill > launch_bill).count();
                            let choice = if pays == 0 {
                                Action::Wait
                            } else if pays == bills.clone().count() {
                                Action::Launch
                            } else {
                                Action::Ambiguous
                            };
                            assert_eq!(result.action, choice, "{arguments:?}");
                            let delay_bill = launch_bill - i128::from(launch_price);
                            let credit = |bill: i128| (bill - delay_bill).max(0) as u128;
                            assert_eq!(
                                result.break_even,
                                Some(BreakEven {
                                    least: credit(bills.clone().min().unwrap()),
                                    most: credit(bills.max().unwrap()),
                                }),
                                "{arguments:?}",
                            );
                            assert!(result.reconsider_at > 0 && result.reconsider_at <= deadline);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn identical_missing_readings_admit_opposite_continuations() {
    let missing = as_case(Service::Unknown);
    assert_eq!(missing.action, Action::Ambiguous);
    assert_eq!(missing.reconsider_at, CASE.deadline);
    assert_eq!(as_case(known(11, 11)).action, Action::Wait);
    assert_eq!(as_case(known(120, 120)).action, Action::Launch);
}

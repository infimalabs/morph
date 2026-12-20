//! The §8 advisory is a generated counterfactual, not a Gate outcome.

mod advice;
mod comparison;
mod model;
mod restart;

use advice::{Bill, Decision, Offer, Policy, Queue, Search};
use model::{COUNT, Hold, Host, Size, historical_sizes};

#[test]
fn withdrawal_parks_with_a_deficit_until_the_measured_base_or_limit_changes() {
    let (file, patches, cap) = historical_sizes();
    let mut host = Host::new(file, cap);
    host.commit(0, &patches[0]).unwrap();
    let mut queue = Queue::new(&[1, 2]);
    let mut bill = Bill::default();
    queue.prepare(&patches, host.size.0, cap.0, false, &mut bill);
    queue.withdraw(1);
    let run = |queue: &mut Queue, host: &Host, trim, bill: &mut Bill| {
        queue.decide(
            Offer {
                host,
                patches: &patches,
                tick: 1,
                observation: 0,
                trim,
                policy: Policy::TrimFirst,
                search: Search::Morph,
            },
            COUNT,
            bill,
        )
    };
    assert_eq!(run(&mut queue, &host, true, &mut bill), Decision::Park);
    assert_eq!(queue.holds(), [(2, Hold::Headroom(Size(7, 0)))]);
    assert_eq!(
        queue.holds()[0].1.wake(),
        "committed reduction or authoritative limit change"
    );
    assert_eq!(queue.ready, [2]);
    let before = bill.probes;
    assert_eq!(run(&mut queue, &host, true, &mut bill), Decision::Park);
    assert_eq!(bill.probes, before);
    assert_eq!(run(&mut queue, &host, false, &mut bill), Decision::Park);
    host.stamp.rules.clear.0 += 7;
    host.stamp.rules.epoch += 1;
    assert_eq!(run(&mut queue, &host, true, &mut bill), Decision::Try(2));
    host.commit(2, &patches[2]).unwrap();
    assert_eq!(host.size.0, 1507);
}

#[test]
fn unknown_conflict_permission_and_deadline_have_different_wake_conditions() {
    let (file, mut patches, cap) = historical_sizes();
    let mut host = Host::new(file, cap);
    host.stamp.rules.allowed &= !1;
    patches[1].known = false;
    patches[2].before.push('!');
    let mut queue = Queue::new(&[0, 1, 2]);
    let mut bill = Bill::default();
    let run = |queue: &mut Queue,
               host: &Host,
               patches: &[_; COUNT],
               tick,
               observation,
               bill: &mut Bill| {
        queue.decide(
            Offer {
                host,
                patches,
                tick,
                observation,
                trim: false,
                policy: Policy::FirstFit,
                search: Search::Morph,
            },
            COUNT,
            bill,
        )
    };
    assert_eq!(
        run(&mut queue, &host, &patches, 0, 0, &mut bill),
        Decision::WaitForPreparation
    );
    queue.prepare(&patches, host.size.0, cap.0, false, &mut bill);
    assert_eq!(
        run(&mut queue, &host, &patches, 1, 0, &mut bill),
        Decision::Park
    );
    assert_eq!(
        queue.holds(),
        [
            (0, Hold::Permission),
            (1, Hold::Observation),
            (2, Hold::Rebase)
        ]
    );
    assert_eq!(
        queue
            .holds()
            .iter()
            .map(|(_, why)| why.wake())
            .collect::<Vec<_>>(),
        [
            "current permission",
            "fresh postimage observation",
            "matching rebased preimage"
        ]
    );
    assert_eq!(queue.ready, [0, 1, 2]);
    patches[1].known = true;
    assert_eq!(
        run(&mut queue, &host, &patches, 2, 1, &mut bill),
        Decision::Try(1)
    );
    host.commit(1, &patches[1]).unwrap();
    queue.finish(1, true);
    host.stamp.rules.allowed |= 1;
    host.stamp.rules.epoch += 1;
    queue.deadline = Some(3);
    let prior = bill.probes;
    assert_eq!(
        run(&mut queue, &host, &patches, 3, 1, &mut bill),
        Decision::WaitForNewDeadline
    );
    assert_eq!(bill.probes, prior);
    queue.deadline = Some(4);
    assert_eq!(
        run(&mut queue, &host, &patches, 3, 1, &mut bill),
        Decision::Try(0)
    );
    // A forecast is not a permit: deny the selected owner before publishing.
    host.stamp.rules.allowed &= !1;
    host.stamp.rules.epoch += 1;
    assert_eq!(host.commit(0, &patches[0]), Err(Hold::Permission));
    assert_eq!(host.size.0, 1474);
}

#[test]
fn dependency_cycle_never_counts_its_prepared_reduction_as_headroom() {
    let (file, mut patches, cap) = historical_sizes();
    let mut host = Host::new(file, cap);
    patches[0].needs = 1 << 1;
    patches[1].needs = 1;
    let mut queue = Queue::new(&[0, 1]);
    let mut bill = Bill::default();
    queue.prepare(&patches, host.size.0, cap.0, false, &mut bill);
    let run = |queue: &mut Queue, host: &Host, patches: &[_; COUNT], budget, bill: &mut Bill| {
        queue.decide(
            Offer {
                host,
                patches,
                tick: 1,
                observation: 0,
                trim: true,
                policy: Policy::TrimFirst,
                search: Search::Morph,
            },
            budget,
            bill,
        )
    };
    assert_eq!(
        run(&mut queue, &host, &patches, 1, &mut bill),
        Decision::InspectMore
    );
    assert_eq!(
        run(&mut queue, &host, &patches, 1, &mut bill),
        Decision::Park
    );
    assert_eq!(
        queue.holds(),
        [(1, Hold::Prerequisite(1)), (0, Hold::Prerequisite(2))]
    );
    // Both possible first commits are prohibited. This proves the cycle can't
    // finish without a changed prerequisite, unlike a spent probe allowance.
    assert_eq!(host.commit(0, &patches[0]), Err(Hold::Prerequisite(2)));
    assert_eq!(host.commit(1, &patches[1]), Err(Hold::Prerequisite(1)));
    queue.withdraw(1);
    assert_eq!(
        run(&mut queue, &host, &patches, COUNT, &mut bill),
        Decision::Park
    );
    assert_eq!(queue.holds(), [(0, Hold::Prerequisite(2))]);
    assert_eq!(host.size.0, 1486);
}

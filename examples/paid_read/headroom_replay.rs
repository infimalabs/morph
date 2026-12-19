use super::*;
use crate::queue::Job;

pub(super) const PHASE: usize = 8;
const HORIZON: usize = 3 * PHASE;
const DELAY: usize = 3;
const NOW: u64 = 5;
const PROBE_REVOKED: usize = 5;
const LOST_LABEL: usize = 3;
const LATE_PROBE: usize = 6;
const EPOCH: u16 = 1;

fn snapshot(id: usize, changed: bool) -> [Job; 2] {
    // The tap sees only the new front ticket. Its urgency is not a label for
    // the old ticket or for the whole queue. The independent audit scans both.
    [
        Job {
            submitted: NOW,
            urgent: true,
        },
        Job {
            submitted: 0,
            urgent: changed && !(PHASE..2 * PHASE).contains(&id),
        },
    ]
}

fn stamp(id: usize) -> Stamp {
    Stamp {
        id,
        epoch: EPOCH,
        incident: id,
    }
}

fn needs_review(jobs: [Job; 2]) -> bool {
    jobs.iter().any(|j| j.urgent && j.old_at(NOW))
}

pub(super) fn roundtrip(saved: Ledger) -> Ledger {
    // Persist receipts and pending aggregates, not the derived total.
    let Ledger {
        settled,
        latest,
        pending,
        groups,
        ..
    } = saved;
    Ledger {
        settled,
        pending_upper: groups.values().copied().map(Incident::upper).sum(),
        latest,
        pending,
        groups,
    }
}

#[derive(Debug, Default, Eq, PartialEq)]
struct Bill {
    baseline: i64,
    deployed: i64,
    probes: usize,
    switches: usize,
    reviews: usize,
    refused: usize,
    unavailable: usize,
    missed_gains: usize,
    max_certificate: i64,
    max_excess: i64,
}

fn compare(changed: bool, policy: Policy, verbose: bool) {
    let mut ledger = Ledger::default();
    let mut bills: [Bill; 3] = std::array::from_fn(|_| Bill::default());
    let mut cumulative = 0;
    for now in 0..HORIZON + DELAY {
        if let Some(target) = now
            .checked_sub(DELAY)
            .filter(|&target| target < HORIZON && target % PHASE != LOST_LABEL)
        {
            ledger.settle(stamp(target), needs_review(snapshot(target, changed)));
        }
        if now >= HORIZON {
            continue;
        }
        let jobs = snapshot(now, changed);
        let truth = needs_review(jobs);
        let permit = now % PHASE != PROBE_REVOKED;
        let on_time = now % PHASE != LATE_PROBE;
        let choice = ledger.issue(stamp(now), false, policy, LIMIT, permit, || {
            on_time.then_some(jobs[0].urgent)
        });
        let bought = matches!(choice, Choice::Bought(_));
        let action = choice == Choice::Bought(true);
        let baseline = loss(false, truth);
        let deployed = loss(action, truth) + i64::from(bought) * READ + i64::from(action) * CHANGE;
        cumulative += deployed - baseline;
        assert!(cumulative <= ledger.upper());
        assert!(policy != Policy::Bounded || ledger.upper() <= LIMIT);
        let bill = &mut bills[now / PHASE];
        bill.baseline += baseline;
        bill.deployed += deployed;
        bill.probes += usize::from(bought);
        bill.reviews += usize::from(action);
        bill.switches += usize::from(action);
        bill.unavailable += usize::from(choice == Choice::NoCapacity);
        bill.refused += usize::from(choice == Choice::NoHeadroom);
        bill.missed_gains += usize::from(!bought && permit && on_time && truth);
        if now.is_multiple_of(PHASE) {
            bill.max_certificate = ledger.upper();
            bill.max_excess = cumulative;
        } else {
            bill.max_certificate = bill.max_certificate.max(ledger.upper());
            bill.max_excess = bill.max_excess.max(cumulative);
        }
        if verbose {
            println!(
                "  id={now} {choice:?} pending={} settled={} upper={}",
                ledger.pending.len(),
                ledger.settled,
                ledger.upper()
            );
        }
        if now == PHASE {
            ledger = roundtrip(ledger);
        }
    }
    for (phase, bill) in bills.iter().enumerate() {
        println!(
            "{policy:?} phase={phase} {bill:?} minimum_headroom={}",
            LIMIT - bill.max_certificate
        );
    }
    println!(
        "{policy:?} drain: unsettled={} settled={} upper={} realized={cumulative}",
        ledger.pending.len(),
        ledger.settled,
        ledger.upper()
    );
}

// An expedited probe can also dispatch the old job before the next arrival.
// This is deliberately outside the common-snapshot model.
pub(super) fn dispatch_waiting(early: bool) -> &'static [u8] {
    // Job 0 is the opening work; an early dispatch consumes it at tick zero.
    &[0][usize::from(early)..]
}

pub(super) fn deadline_miss(queue: &[u8]) -> usize {
    // Job 1 arrives for the one regular slot; FIFO serves old work first.
    let served = queue.iter().copied().chain([1]).next().unwrap();
    usize::from(served != 1)
}

pub(super) fn demo() {
    println!(
        "Excess cap {LIMIT}; read {READ}, changed decision {CHANGE}, review {REVIEW}, wrong {WRONG}. Loss is versus deployed no-probe service on identical snapshots."
    );
    for changed in [false, true] {
        println!("change={changed}");
        for policy in [Policy::Never, Policy::Unbounded, Policy::Bounded] {
            compare(changed, policy, changed && policy == Policy::Bounded);
        }
    }
    let borrowed = deadline_miss(dispatch_waiting(true));
    let actual = deadline_miss(dispatch_waiting(false));
    println!(
        "Dispatch: applying baseline to the treated continuation predicts {borrowed} misses; replaying its own queue yields {actual}. Paired snapshot certificate refused."
    );
}

//! Generated observations and callback outcomes; no resident or supervisor.

use backoff::Backoff;
use morph_control::wake::{self, Action, Request, Service};
use std::collections::BTreeMap;

mod trial;

// The pinned comparisons only need an ordered clock and lane ID. The fixtures
// use exact whole seconds; timestamp parsing and range limits are not replayed.
type Instant = i64;
type CanonicalUuid = u64;
type CommandResult<T> = Result<T, &'static str>;

#[derive(Debug)]
struct WakeDeadline {
    lane: CanonicalUuid,
    at: Instant,
    kind: WakeKind,
}

#[derive(Debug)]
enum WakeKind {
    Task,
}

include!("pinned.rs");

const STARTUP: i64 = 2;
const LAUNCH_PRICE: u64 = 8;
const WAIT_PRICE: u64 = 1;
const FIXED_WAIT: i64 = 60;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Policy {
    Original,
    Immediate,
    FixedWait,
    Direct,
    Imported,
}

const fn exact(at: Instant) -> Service {
    Service::Bounded {
        earliest: at,
        latest: at,
    }
}

#[derive(Clone, Copy)]
struct Facts {
    now: Instant,
    service: Service,
    latest_start: Option<Instant>,
}

fn after(at: Instant, seconds: i64) -> CommandResult<Instant> {
    at.checked_add(seconds).ok_or("fixture deadline range")
}

fn request(selected: SelectedReady, facts: Facts) -> CommandResult<Request> {
    let deadline =
        after(selected.at, STARVATION_SECONDS)?.min(facts.latest_start.unwrap_or(Instant::MAX));
    Ok(Request {
        now: facts.now,
        ready: selected.at,
        deadline,
        startup: STARTUP as u64,
        launch_price: LAUNCH_PRICE,
        wait_price: WAIT_PRICE,
        service: facts.service,
    })
}

// Cheapest rival: compare the guaranteed delay bill directly. This shares
// the declared facts, prices and wake-on-ambiguity convention, not the code.
fn direct(args: Request) -> Available {
    if args.now >= args.deadline {
        return Available::Ready;
    }
    if args.now < args.ready {
        return Available::At(args.ready.min(args.deadline));
    }
    if let Service::Bounded { earliest, latest } = args.service
        && earliest <= latest
        && latest >= args.now
    {
        let before = i128::from(if earliest <= args.deadline {
            earliest.max(args.now)
        } else {
            args.deadline
        }) - i128::from(args.now);
        let ticks = if earliest > args.deadline {
            before
        } else {
            before - i128::from(args.startup)
        };
        if ticks > 0 && ticks as u128 * u128::from(args.wait_price) > u128::from(args.launch_price)
        {
            return Available::Ready;
        }
        let next = if earliest > args.now {
            earliest
        } else if latest > args.now {
            latest
        } else {
            args.deadline
        };
        return Available::At(next.min(args.deadline));
    }
    Available::At(args.deadline)
}

fn imported(args: Request) -> Available {
    let advice = wake::decide(args);
    match advice.action {
        // Due comes from the durable host obligation, not a price or a grant.
        Action::Launch | Action::Due => Available::Ready,
        Action::Wait | Action::Ambiguous => Available::At(advice.reconsider_at),
    }
}

fn price_ordinary(
    selected: SelectedReady,
    first: bool,
    policy: Policy,
    facts: Facts,
) -> CommandResult<Available> {
    if first {
        return after(selected.at, SETTLE_SECONDS).map(Available::At);
    }
    let limit = facts.latest_start.unwrap_or(i64::MAX);
    match policy {
        Policy::Original => unreachable!(),
        Policy::Immediate => Ok(Available::Ready),
        Policy::FixedWait => Ok(Available::At(after(selected.at, FIXED_WAIT)?.min(limit))),
        Policy::Direct => request(selected, facts).map(direct),
        Policy::Imported => request(selected, facts).map(imported),
    }
}

fn decide(policy: Policy, selected: Option<SelectedReady>, first: bool, facts: Facts) -> Available {
    if policy == Policy::Original {
        drain_from_selected(selected, first).unwrap()
    } else {
        trial_drain(selected, first, policy, facts).unwrap()
    }
}

fn target(drain_queue: Available) -> Target {
    Target {
        lane: 1,
        last_claim: None,
        pending_inbox: false,
        held_claim: Available::None,
        loose_worktree: false,
        drain_queue,
        last_resort: false,
        matched: None,
    }
}

fn boundaries() {
    let row = SelectedReady {
        at: 10,
        eligible: 1,
        immediate: false,
        handoff_wait: false,
        last_resort: false,
    };
    let mut facts = Facts {
        now: 11,
        service: Service::Unknown,
        latest_start: None,
    };
    let bound = row.at + STARVATION_SECONDS;
    let at = |row, facts| imported(request(row, facts).unwrap());
    assert_eq!(at(row, facts), Available::At(bound));
    let other = SelectedReady { at: 40, ..row };
    facts.now += 40; // Reconstruct with the same READY and a different row seen first.
    facts.service = Service::Stale;
    assert_eq!(
        at(other, facts),
        Available::At(other.at + STARVATION_SECONDS)
    );
    assert_eq!(at(row, facts), Available::At(bound));
    facts.latest_start = Some(facts.now + 1);
    assert_eq!(at(row, facts), Available::At(facts.now + 1));
    facts.now += 1;
    assert_eq!(at(row, facts), Available::Ready);
    facts.latest_start = None;
    facts.now = bound;
    assert_eq!(at(row, facts), Available::Ready);
    facts.now = 11;
    facts.service = exact(facts.now + STARTUP + LAUNCH_PRICE as i64);
    assert_ne!(at(row, facts), Available::Ready);
    facts.service = exact(facts.now + STARTUP + LAUNCH_PRICE as i64 + 1);
    assert_eq!(at(row, facts), Available::Ready);

    for policy in [
        Policy::Original,
        Policy::Immediate,
        Policy::FixedWait,
        Policy::Direct,
        Policy::Imported,
    ] {
        let wake = |row, first| decide(policy, row, first, facts);
        assert_eq!(wake(None, true), Available::None);
        assert_eq!(
            wake(Some(row), true),
            Available::At(row.at + SETTLE_SECONDS)
        );
        let handoff = SelectedReady {
            immediate: true,
            ..row
        };
        assert_eq!(wake(Some(handoff), true), Available::Ready);
        assert_eq!(
            wake(
                Some(SelectedReady {
                    handoff_wait: true,
                    ..handoff
                }),
                true
            ),
            Available::At(row.at)
        );
    }
    assert_eq!(
        decide(Policy::Original, Some(row), false, facts),
        Available::At(bound)
    );
    let burst = SelectedReady { eligible: 2, ..row };
    assert_eq!(
        decide(Policy::Original, Some(burst), false, facts),
        Available::At(row.at + SETTLE_SECONDS)
    );
    trigger_boundaries(row.at + SETTLE_SECONDS);
}

fn trigger_boundaries(now: Instant) {
    let mut lane = target(Available::Ready);
    let mut backoff = Backoff::default();
    let attempt = |trigger| Resolution::Attempt { lane: 1, trigger };
    // A parked work arm doesn't spend or even make a reserve attempt. The
    // fixture projects held recovery separately, as does lifecycle/targets.rs.
    assert!(
        backoff
            .refused(
                Trigger::DrainQueue,
                lane.lane,
                "terminal",
                now,
                &mut Vec::new()
            )
            .unwrap()
            .is_none()
    );
    assert_eq!(resolve(&[lane], &backoff, now), Resolution::Idle);
    lane.held_claim = Available::At(now + SETTLE_SECONDS);
    assert_eq!(
        resolve(&[lane], &backoff, now),
        Resolution::Wait {
            trigger: Trigger::HeldClaim,
            lane: lane.lane,
            deadline: now + SETTLE_SECONDS,
        }
    );
    lane.held_claim = Available::At(now);
    lane.loose_worktree = true;
    assert_eq!(resolve(&[lane], &backoff, now), attempt(Trigger::HeldClaim));
    lane.pending_inbox = true;
    assert_eq!(
        resolve(&[lane], &backoff, now),
        attempt(Trigger::PendingInbox)
    );
    lane.pending_inbox = false;
    lane.held_claim = Available::None;
    assert_eq!(
        resolve(&[lane], &backoff, now),
        attempt(Trigger::LooseWorktree)
    );
    lane.loose_worktree = false;
    backoff.release(lane.lane);
    assert_eq!(
        resolve(&[lane], &backoff, now),
        attempt(Trigger::DrainQueue)
    );
}

fn main() {
    boundaries();
    trial::compare();
}

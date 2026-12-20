//! Generated observations and callback outcomes; no resident or supervisor.

use backoff::Backoff;
use morph_control::{Constraint, Offer, Room, Window, choose};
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
const FIXED_WAIT: i64 = 60;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Policy {
    Original,
    Immediate,
    FixedWait,
    Priced,
}

/// `Fresh` is a lower bound on when existing service can take this selected
/// job, not an estimate of when a busy worker will finish its claim.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Service {
    Fresh(Instant),
    Stale,
    Missing,
}

#[derive(Clone, Copy)]
struct Facts {
    now: Instant,
    service: Service,
    latest_start: Option<Instant>,
}

#[derive(Debug, Eq, PartialEq)]
enum Reason {
    FirstMember,
    Bound,
    NoReading,
    StaleReading,
    NoSaving,
    Pays,
}

fn after(at: Instant, seconds: i64) -> CommandResult<Instant> {
    at.checked_add(seconds).ok_or("fixture deadline range")
}

fn priced(
    selected: SelectedReady,
    first: bool,
    facts: Facts,
) -> CommandResult<(Available, Reason)> {
    if first {
        return Ok((
            Available::At(after(selected.at, SETTLE_SECONDS)?),
            Reason::FirstMember,
        ));
    }
    let mut limit = after(selected.at, STARVATION_SECONDS)?;
    if let Some(latest) = facts.latest_start {
        limit = limit.min(latest);
    }
    if facts.now >= limit {
        return Ok((Available::Ready, Reason::Bound));
    }
    let (room, until, saving) = match facts.service {
        Service::Fresh(not_before) => {
            let useful_now = after(facts.now, STARTUP)?;
            let useful_if_wait = not_before.min(after(limit, STARTUP)?);
            let saving = useful_if_wait.saturating_sub(useful_now).max(0) as u64;
            let next = if not_before > facts.now {
                not_before
            } else {
                limit
            };
            (Room::Fresh(1), limit.min(next), saving)
        }
        // Don't manufacture a saving from an unobserved busy interval.
        Service::Stale => return Ok((Available::At(limit), Reason::StaleReading)),
        Service::Missing => return Ok((Available::At(limit), Reason::NoReading)),
    };
    // The resident has already selected a legal row for a vacant lane. This
    // one-slot window neither owns nor reassigns any of the team's live seats.
    let choice = choose(
        Window {
            ceiling: 1,
            active: 0,
            room,
            progress: false,
        },
        &[Offer {
            starts: 1,
            demand: 1,
            saving,
            transition: LAUNCH_PRICE,
        }],
    );
    Ok(if choice.selected.is_some() {
        (Available::Ready, Reason::Pays)
    } else {
        assert_eq!(choice.first, Some(Constraint::NoGain));
        (Available::At(until), Reason::NoSaving)
    })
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
        Policy::Priced => Ok(priced(selected, first, facts)?.0),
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
        service: Service::Missing,
        latest_start: None,
    };
    let bound = row.at + STARVATION_SECONDS;
    assert_eq!(
        priced(row, false, facts).unwrap(),
        (Available::At(bound), Reason::NoReading)
    );
    facts.now += 40; // Scan again or reconstruct a process from the same READY origin.
    facts.service = Service::Stale;
    assert_eq!(
        priced(row, false, facts).unwrap(),
        (Available::At(bound), Reason::StaleReading)
    );
    facts.latest_start = Some(facts.now + 1);
    assert_eq!(
        priced(row, false, facts).unwrap().0,
        Available::At(facts.now + 1)
    );
    facts.now += 1;
    assert_eq!(
        priced(row, false, facts).unwrap(),
        (Available::Ready, Reason::Bound)
    );
    facts.latest_start = None;
    facts.now = bound;
    assert_eq!(
        priced(row, false, facts).unwrap(),
        (Available::Ready, Reason::Bound)
    );
    facts.now = 11;
    facts.service = Service::Fresh(facts.now + STARTUP + LAUNCH_PRICE as i64);
    assert_eq!(priced(row, false, facts).unwrap().1, Reason::NoSaving);
    facts.service = Service::Fresh(facts.now + STARTUP + LAUNCH_PRICE as i64 + 1);
    assert_eq!(priced(row, false, facts).unwrap().1, Reason::Pays);

    for policy in [
        Policy::Original,
        Policy::Immediate,
        Policy::FixedWait,
        Policy::Priced,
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

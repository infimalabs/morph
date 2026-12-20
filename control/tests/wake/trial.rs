use super::*;

const END: Instant = 240;
const JOB: i64 = 20;
const FIRST_SCAN_AFTER_OUTAGE: Instant = 12;
const RESTART_AFTER_OUTAGE: Instant = FIRST_SCAN_AFTER_OUTAGE + 1;

#[derive(Clone, Copy)]
enum Interruption {
    None,
    ReserveRefused,
    StartupFailed,
    SelectedRemoved,
}

struct Case {
    name: &'static str,
    arrivals: &'static [Instant],
    incumbent_free: Instant,
    observation: Service,
    latest_start: Option<Instant>,
    interruption: Interruption,
}

const CASES: &[Case] = &[
    Case {
        name: "busy",
        arrivals: &[0],
        incumbent_free: 120,
        observation: exact(120),
        latest_start: None,
        interruption: Interruption::None,
    },
    Case {
        name: "gap",
        arrivals: &[0],
        incumbent_free: 1,
        observation: exact(1),
        latest_start: None,
        interruption: Interruption::None,
    },
    Case {
        name: "burst",
        arrivals: &[0, 1, 2, 17],
        incumbent_free: 42,
        observation: exact(42),
        latest_start: None,
        interruption: Interruption::None,
    },
    Case {
        name: "missing-short",
        arrivals: &[0],
        incumbent_free: 1,
        observation: Service::Unknown,
        latest_start: None,
        interruption: Interruption::None,
    },
    Case {
        name: "missing-long",
        arrivals: &[0],
        incumbent_free: END,
        observation: Service::Unknown,
        latest_start: None,
        interruption: Interruption::None,
    },
    Case {
        name: "late-scan",
        arrivals: &[7],
        incumbent_free: END,
        observation: Service::Stale,
        latest_start: Some(19),
        interruption: Interruption::None,
    },
    Case {
        name: "refusal",
        arrivals: &[0],
        incumbent_free: END,
        observation: exact(END),
        latest_start: None,
        interruption: Interruption::ReserveRefused,
    },
    Case {
        name: "unstarted",
        arrivals: &[0],
        incumbent_free: END,
        observation: exact(END),
        latest_start: None,
        interruption: Interruption::StartupFailed,
    },
    Case {
        name: "moved",
        arrivals: &[0, 1],
        incumbent_free: END,
        observation: exact(END),
        latest_start: None,
        interruption: Interruption::SelectedRemoved,
    },
    // At decision time both the generated bound and job list are identical.
    // Only the unseen order of useful incumbent service changes.
    Case {
        name: "reversal-short",
        arrivals: &[0, 1, 2, 17],
        incumbent_free: 1,
        observation: Service::Bounded {
            earliest: 1,
            latest: 42,
        },
        latest_start: None,
        interruption: Interruption::None,
    },
    Case {
        name: "reversal-long",
        arrivals: &[0, 1, 2, 17],
        incumbent_free: 42,
        observation: Service::Bounded {
            earliest: 1,
            latest: 42,
        },
        latest_start: None,
        interruption: Interruption::None,
    },
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum State {
    Waiting,
    Reserved,
    Served,
    Removed,
}

#[derive(Debug, Default, Eq, PartialEq)]
struct Bill {
    launches: u64,
    idle: u64,
    overlap: u64,
    total_delay: u64,
    max_delay: u64,
    refusal: u64,
    moved: u64,
    useful: u64,
    duplicates: u64,
    rescans: u64,
    no_delay_gain: u64,
}

impl Bill {
    fn cost(&self) -> u64 {
        LAUNCH_PRICE * self.launches
            + self.idle
            + self.overlap
            + self.total_delay
            + self.refusal
            + self.moved
            + self.rescans
    }

    fn start(&mut self, ready: Instant, now: Instant, state: &mut State) {
        if *state == State::Served {
            self.duplicates += 1;
            return;
        }
        assert!(matches!(*state, State::Waiting | State::Reserved));
        *state = State::Served;
        let delay = u64::try_from(now - ready).unwrap();
        self.total_delay += delay;
        self.max_delay = self.max_delay.max(delay);
        self.useful += 1;
    }
}

struct Seat {
    job: usize,
    ready: Instant,
    end: Instant,
}

fn refuse(backoff: &mut Backoff, lane: Target, now: Instant) {
    let until = backoff
        .refused(
            Trigger::DrainQueue,
            lane.lane,
            "lifecycle::wake-capacity-moved",
            now,
            &mut Vec::new(),
        )
        .unwrap()
        .unwrap();
    assert_eq!(until.lane, lane.lane);
    assert!(matches!(until.kind, WakeKind::Task));
    assert_eq!(until.at, now + RETRY_SECONDS);
    assert_eq!(
        resolve(&[lane], backoff, now),
        Resolution::Wait {
            trigger: Trigger::DrainQueue,
            lane: lane.lane,
            deadline: until.at,
        }
    );
}

fn scan(
    case: &Case,
    policy: Policy,
    state: &[State],
    job: usize,
    facts: Facts,
    backoff: &Backoff,
) -> (Target, Option<Instant>) {
    let row = SelectedReady {
        at: case.arrivals[job],
        eligible: case
            .arrivals
            .iter()
            .zip(state)
            .filter(|(t, s)| **t <= facts.now && **s == State::Waiting)
            .count(),
        immediate: false,
        handoff_wait: false,
        last_resort: false,
    };
    let lane = target(decide(policy, Some(row), false, facts));
    let wait = match resolve(std::slice::from_ref(&lane), backoff, facts.now) {
        Resolution::Wait { deadline, .. } => Some(deadline),
        Resolution::Attempt {
            trigger: Trigger::DrainQueue,
            ..
        } => None,
        other => panic!("no ordinary resolution for {}: {other:?}", case.name),
    };
    (lane, wait)
}

fn replay(case: &Case, policy: Policy) -> Bill {
    let mut bill = Bill::default();
    let mut state = vec![State::Waiting; case.arrivals.len()];
    let mut incumbent = case.incumbent_free;
    let mut seat: Option<Seat> = None;
    let mut backoff = Backoff::default();
    let mut interrupt = case.interruption;
    let mut observation = case.observation;
    let mut scheduled = None;
    for now in 0..=END + JOB {
        // An occupied seat excludes fresh launches until it leaves, including
        // its startup. Count one idle second after the modeled job finishes.
        if seat.as_ref().is_some_and(|s| s.end <= now) {
            seat = None;
        }
        if let Some(s) = &seat {
            if s.ready == now {
                bill.start(case.arrivals[s.job], now, &mut state[s.job]);
            }
            bill.idle += u64::from(now == s.end - 1);
        }
        let waiting = |state: &[State]| {
            state
                .iter()
                .zip(case.arrivals)
                .position(|(s, ready)| *s == State::Waiting && *ready <= now)
        };
        if incumbent <= now {
            if let Some(job) = waiting(&state) {
                bill.start(case.arrivals[job], now, &mut state[job]);
                // A bound on the previous availability is not a new bound on
                // the worker after it takes more work.
                observation = Service::Stale;
                incumbent = now + JOB;
            }
        }
        bill.overlap += u64::from(
            seat.as_ref()
                .is_some_and(|s| now < s.end - 1 && now < incumbent),
        );
        // Reader outage: the READY timestamp remains 7, not the first scan
        // at 12. Rebuilding process-local retry state must not reset that age.
        if case.name == "late-scan" && now < FIRST_SCAN_AFTER_OUTAGE {
            continue;
        }
        if now == RESTART_AFTER_OUTAGE && case.name == "late-scan" {
            backoff = Backoff::default();
            scheduled = None;
        }
        let Some(job) = waiting(&state).filter(|_| seat.is_none()) else {
            continue;
        };
        if let Some((previous, at)) = scheduled
            && previous == job
            && now < at
            && !case.arrivals.contains(&now)
        {
            continue;
        }
        bill.rescans += 1;
        let facts = Facts {
            now,
            service: observation,
            latest_start: case.latest_start,
        };
        let (lane, wait) = scan(case, policy, &state, job, facts, &backoff);
        scheduled = wait.map(|at| (job, at));
        if wait.is_some() {
            continue;
        }
        // Model callbacks, not the transaction: an attempt first confirms the
        // same row and wins its reservation. A refusal cannot start a seat.
        let event = std::mem::replace(&mut interrupt, Interruption::None);
        match event {
            Interruption::SelectedRemoved => {
                state[job] = State::Removed;
                assert_ne!(waiting(&state), Some(job));
                bill.moved += 1;
                refuse(&mut backoff, lane, now);
            }
            Interruption::ReserveRefused => {
                bill.refusal += 1;
                scheduled = Some((job, now + RETRY_SECONDS));
                refuse(&mut backoff, lane, now);
            }
            Interruption::StartupFailed => {
                state[job] = State::Reserved;
                bill.launches += 1;
                // An unstarted new-work reservation is released by the host,
                // never by Morph. No useful work was performed.
                state[job] = State::Waiting;
                bill.refusal += 1;
                scheduled = Some((job, now + RETRY_SECONDS));
                refuse(&mut backoff, lane, now);
            }
            Interruption::None => {
                assert_eq!(waiting(&state), Some(job));
                state[job] = State::Reserved;
                bill.launches += 1;
                let ready = now + STARTUP;
                bill.no_delay_gain += u64::from(incumbent <= ready);
                seat = Some(Seat {
                    job,
                    ready,
                    end: ready + JOB + 1,
                });
                bill.overlap += u64::from(now < incumbent);
                backoff.release(lane.lane);
            }
        }
    }
    assert!(
        state
            .iter()
            .all(|s| matches!(s, State::Served | State::Removed))
    );
    assert_eq!(bill.duplicates, 0);
    bill
}

pub(super) fn compare() {
    println!(
        "case policy launches idle overlap delay max refusal moved useful dup scans no-gain cost"
    );
    for case in CASES {
        let [old, early, fixed, direct, priced] = [
            Policy::Original,
            Policy::Immediate,
            Policy::FixedWait,
            Policy::Direct,
            Policy::Imported,
        ]
        .map(|policy| {
            let bill = replay(case, policy);
            println!(
                "{} {policy:?} {} {} {} {} {} {} {} {} {} {} {} {}",
                case.name,
                bill.launches,
                bill.idle,
                bill.overlap,
                bill.total_delay,
                bill.max_delay,
                bill.refusal,
                bill.moved,
                bill.useful,
                bill.duplicates,
                bill.rescans,
                bill.no_delay_gain,
                bill.cost()
            );
            bill
        });
        assert_eq!(direct, priced, "{}", case.name);
        match case.name {
            "busy" => {
                assert_eq!(priced, early);
                assert_eq!((early.max_delay, old.max_delay), (2, 120));
                assert!(early.cost() < fixed.cost() && early.cost() < old.cost());
            }
            "gap" | "missing-short" => {
                assert_eq!(priced, old);
                assert_eq!(priced.launches, 0);
                assert_eq!((priced.max_delay, early.max_delay), (1, 2));
                assert_eq!(early.no_delay_gain, 1);
                assert!(early.cost() > priced.cost());
            }
            "burst" => {
                assert_eq!((priced.max_delay, old.max_delay), (45, 45));
                assert_eq!((priced.total_delay, old.total_delay), (111, 117));
                assert_eq!(priced.launches, old.launches);
                assert_eq!((priced.rescans, old.rescans), (3, 6));
                assert!(priced.cost() < early.cost());
            }
            "missing-long" => {
                assert_eq!(priced.max_delay, (STARVATION_SECONDS + STARTUP) as u64);
                assert_eq!(priced, old);
                assert_eq!(fixed.max_delay, 62);
                assert!(fixed.cost() < priced.cost());
            }
            "late-scan" => assert_eq!(priced.max_delay, 14),
            "refusal" => assert_eq!(
                (priced.refusal, priced.launches, priced.max_delay),
                (1, 1, 7)
            ),
            "unstarted" => assert_eq!(
                (priced.refusal, priced.launches, priced.max_delay),
                (1, 2, 7)
            ),
            "moved" => assert_eq!(
                (
                    priced.moved,
                    priced.launches,
                    priced.useful,
                    priced.max_delay
                ),
                (1, 1, 1, 6)
            ),
            "reversal-short" => {
                assert_eq!((priced.useful, priced.cost(), old.cost()), (4, 110, 85));
            }
            "reversal-long" => {
                assert_eq!((priced.useful, priced.cost(), old.cost()), (4, 275, 185));
            }
            _ => unreachable!(),
        }
    }
}

//! Shadow-only fixture for an owner recorder; it opens no files or connections.
use super::{Tick, prices, replay_by};
use morph::experimental::readiness::Work;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Scope {
    parent_generation: u64,
    queue: u64,
    clock_epoch: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Child {
    pid: u32,
    generation: u64,
}

#[derive(Clone, Copy)]
struct Boundary {
    scope: Scope,
    child: Child,
    ready_up: Option<Child>,
    selected: bool,
    idle: bool,
    closing: bool,
    at: u64,
    next: u64,
}

impl Boundary {
    fn eligible(self) -> bool {
        self.selected && self.ready_up == Some(self.child) && self.idle && !self.closing
    }
}

#[derive(Clone, Copy)]
struct Receipt {
    scope: Scope,
    visible_at: u64,    // recorder intake, on the boundary's serialized clock
    received: [u64; 2], // closed uncertainty interval in that clock
    eta: [u64; 2],
    expiry: [u64; 2],
    revoked: bool, // as of the boundary, not a future outcome
}

#[derive(Clone, Copy)]
enum Journal {
    Gap,
    Silent,
    Record(Receipt),
}

#[derive(Debug, PartialEq, Eq)]
enum Evidence {
    Ineligible,
    Unknown,
    NoReceipt,
    NotDue,
    Cancelled,
    Expired,
    PreBoundaryDue,
}

fn qualify(b: Boundary, journal: Journal) -> Evidence {
    if !b.eligible() {
        return Evidence::Ineligible;
    }
    let r = match journal {
        Journal::Gap => return Evidence::Unknown,
        Journal::Silent => return Evidence::NoReceipt,
        Journal::Record(r) => r,
    };
    if r.visible_at >= b.at {
        return Evidence::NoReceipt; // repeat with this record removed gives the same read
    }
    if r.scope != b.scope || r.received[1] >= b.at {
        return Evidence::Unknown;
    }
    if r.revoked {
        return Evidence::Cancelled;
    }
    if r.expiry[1] <= b.at {
        return Evidence::Expired;
    }
    if r.eta[1] <= b.at || r.eta[0] > b.next {
        return Evidence::NotDue;
    }
    if r.eta[0] <= b.at || r.eta[1] > b.next || r.expiry[0] <= r.eta[1] {
        return Evidence::Unknown;
    }
    Evidence::PreBoundaryDue
}

const SCOPE: Scope = Scope {
    parent_generation: 1,
    queue: 14,
    clock_epoch: 8,
};
const CHILD: Child = Child {
    pid: 63,
    generation: 4,
};
const BOUNDARY: Boundary = Boundary {
    scope: SCOPE,
    child: CHILD,
    ready_up: Some(CHILD),
    selected: true,
    idle: true,
    closing: false,
    at: 20,
    next: 30,
};
const DUE: Receipt = Receipt {
    scope: SCOPE,
    visible_at: 19,
    received: [18, 19],
    eta: [29, 30],
    expiry: [31, 31],
    revoked: false,
};

#[test]
fn due_receipt_requires_same_scope_and_a_ready_idle_selected_child() {
    for b in [
        Boundary {
            ready_up: None,
            ..BOUNDARY
        },
        Boundary {
            ready_up: Some(Child {
                generation: 3,
                ..CHILD
            }),
            ..BOUNDARY
        },
        Boundary {
            idle: false,
            ..BOUNDARY
        },
        Boundary {
            selected: false,
            ..BOUNDARY
        },
        Boundary {
            closing: true,
            ..BOUNDARY
        },
    ] {
        assert_eq!(qualify(b, Journal::Record(DUE)), Evidence::Ineligible);
    }
    for scope in [
        Scope {
            parent_generation: 2,
            ..SCOPE
        },
        Scope { queue: 22, ..SCOPE },
        Scope {
            clock_epoch: 9,
            ..SCOPE
        },
    ] {
        assert_eq!(
            qualify(BOUNDARY, Journal::Record(Receipt { scope, ..DUE })),
            Evidence::Unknown
        );
    }
    for (r, expected) in [
        (
            Receipt {
                visible_at: 20,
                ..DUE
            },
            Evidence::NoReceipt,
        ),
        (
            Receipt {
                visible_at: 21,
                ..DUE
            },
            Evidence::NoReceipt,
        ),
        (
            Receipt {
                received: [19, 20],
                ..DUE
            },
            Evidence::Unknown,
        ),
        (
            Receipt {
                eta: [30, 31],
                ..DUE
            },
            Evidence::Unknown,
        ),
        (
            Receipt {
                eta: [31, 32],
                ..DUE
            },
            Evidence::NotDue,
        ),
        (
            Receipt {
                eta: [19, 20],
                ..DUE
            },
            Evidence::NotDue,
        ),
        (
            Receipt {
                expiry: [30, 31],
                ..DUE
            },
            Evidence::Unknown,
        ),
        (
            Receipt {
                expiry: [19, 22],
                ..DUE
            },
            Evidence::Unknown,
        ),
        (DUE, Evidence::PreBoundaryDue),
    ] {
        assert_eq!(qualify(BOUNDARY, Journal::Record(r)), expected);
    }
}

#[test]
fn due_receipt_shadow_prices_same_worker_choices_through_shutdown() {
    let cases = [
        (Journal::Record(DUE), Evidence::PreBoundaryDue, Some(3)),
        (Journal::Record(DUE), Evidence::PreBoundaryDue, Some(4)), // ETA was not dispatch
        (
            Journal::Record(Receipt {
                visible_at: 21,
                received: [21, 21],
                ..DUE
            }),
            Evidence::NoReceipt,
            Some(3),
        ),
        (Journal::Silent, Evidence::NoReceipt, None),
        (
            Journal::Record(Receipt {
                expiry: [20, 20],
                ..DUE
            }),
            Evidence::Expired,
            None,
        ),
        (
            Journal::Record(Receipt {
                revoked: true,
                ..DUE
            }),
            Evidence::Cancelled,
            None,
        ),
        (Journal::Gap, Evidence::Unknown, None),
        (
            Journal::Record(Receipt {
                received: [19, 20],
                ..DUE
            }),
            Evidence::Unknown,
            None,
        ),
        (
            Journal::Record(Receipt {
                scope: Scope { queue: 22, ..SCOPE },
                ..DUE
            }),
            Evidence::Unknown,
            None,
        ),
    ];
    let tariffs = prices(1); // Sixteenths of a worker-tick, common tariff.
    let mut work = [Work::default(); 3];
    let mut holds = [0; 3];
    let mut same_tick = [0; 3];
    for (journal, evidence, dispatch) in cases {
        assert_eq!(qualify(BOUNDARY, journal), evidence);
        let tape: [Tick; 6] = std::array::from_fn(|t| Tick {
            offers: usize::from(t == 0 || Some(t) == dispatch),
            ..Tick::default()
        });
        for arm in 0..3 {
            let run = replay_by(&tape, |t, ready| {
                if t != 2 || !ready || !BOUNDARY.eligible() {
                    return (false, 0, 0);
                }
                match arm {
                    0 => (false, 0, 0), // release
                    1 => (true, 0, 0),  // blind hold, same eligible child/boundary
                    _ => (qualify(BOUNDARY, journal) == Evidence::PreBoundaryDue, 1, 1),
                }
            });
            assert_eq!(run.waits.len(), 1 + usize::from(dispatch.is_some()));
            assert!(run.waits.iter().all(|&wait| wait <= 1)); // identical service floor
            same_tick[arm] += run.waits.iter().filter(|&&wait| wait == 0).count();
            holds[arm] += run.bets.len();
            assert_eq!(run.work.moves % 2, 0); // cold start and final empty release
            work[arm] = work[arm].join(run.work).unwrap();
        }
    }
    assert_eq!(holds, [0, 9, 2]);
    assert_eq!(same_tick, [0, 2, 1]);
    // The dispatch at t=4 needs one more common opening for final release.
    assert_eq!(work.map(|w| w.reads), [55, 55, 64]);
    assert_eq!(work.map(|w| w.predicates), [55, 55, 64]);
    assert_eq!(work.map(|w| w.bill(&tariffs).unwrap()), [1070, 1086, 1056]);
    println!("release / blind / due: {work:?}; holds {holds:?}; same-tick {same_tick:?}");
}

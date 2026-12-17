//! Single-stream, in-memory preparation adviser. Only output is a printed receipt.
use morph::experimental::advisory::{Estimate, Preparation};
use std::mem::size_of;

const RESOURCE: &str = "single-ready-worker";
const UNIT: &str = "worker; price in sixteenths of a worker-minute";
const BASELINE: &str = "HOST-1 timeout";

// A new epoch fences old receipts whenever policy, start state, budget or
// eligibility changes. The caller supplies a fresh complete view at publication.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct View {
    epoch: u64,
    revision: u64,
    budget: u8,
    eligible: bool,
    warm: bool,
    enabled: bool,
}

#[derive(Copy, Clone, Debug)]
struct Input {
    id: u64,
    observed: u64,
    until: u64,
    view: View,
    score: Estimate,
}

#[derive(Copy, Clone, Debug)]
struct Advisory {
    id: u64,
    observed: u64,
    until: u64,
    view: View,
    fields: Preparation,
}

#[derive(Default)]
struct Adapter {
    // Single resource; revisions strictly increase within a monotonic epoch.
    last: Option<(u64, u64)>,
    pending: Option<Advisory>,
    reads: usize,
}

impl Adapter {
    fn observe(&mut self, now: u64, joined: Option<(View, Input)>) -> &'static str {
        self.reads += 1; // every delivered record costs a read, even a duplicate
        let Some((live, input)) = joined else {
            self.pending = None;
            return "missing joined reading";
        };
        if self
            .pending
            .is_some_and(|p| p.view != live || now >= p.until)
        {
            self.pending = None;
        }
        if input.view != live {
            return "superseded";
        }
        let key = (live.epoch, live.revision);
        if self.last.is_some_and(|last| key <= last) {
            return "duplicate/old";
        }
        self.last = Some(key);
        self.pending = None;
        if !live.enabled {
            return "disabled";
        }
        if now < input.observed || now >= input.until {
            return "outside validity";
        }
        if !live.eligible {
            return "no eligible consumer";
        }
        if live.warm {
            return "already warm";
        }
        let fields = input.score.projected();
        if !fields.worth_previewing(live.budget) {
            return "budget or saving floor";
        }
        self.pending = Some(Advisory {
            id: input.id,
            observed: input.observed,
            until: input.until,
            view: live,
            fields,
        });
        "staged"
    }

    // The only sink is the caller's display. Consume even if revalidation fails.
    fn display(&mut self, now: u64, live: View) -> Option<Advisory> {
        self.pending.take().filter(|p| {
            p.view == live
                && live.enabled
                && live.eligible
                && !live.warm
                && p.observed <= now
                && now < p.until
                && p.fields.worth_previewing(live.budget)
        })
    }
}

fn fixture(revision: u64) -> Input {
    Input {
        id: 100 + revision,
        observed: 10 * revision,
        until: 10 * revision + 3,
        view: View {
            epoch: 1,
            revision,
            budget: 1,
            eligible: true,
            warm: false,
            enabled: true,
        },
        score: Estimate {
            additional_workers: 1,
            saving: 8,
            error: 2,
            reads_paid: 1,
        },
    }
}

#[test]
fn missing_join_clears_advice_without_reopening_the_revision() {
    let mut adapter = Adapter::default();
    let first = fixture(1);
    assert_eq!(adapter.observe(10, Some((first.view, first))), "staged");
    assert_eq!(adapter.observe(11, None), "missing joined reading");
    assert!(adapter.display(11, first.view).is_none());
    assert_eq!(
        adapter.observe(11, Some((first.view, first))),
        "duplicate/old"
    );
    let next = fixture(2);
    assert_eq!(adapter.observe(20, Some((next.view, next))), "staged");
    assert_eq!(adapter.display(20, next.view).unwrap().id, next.id);
}

fn main() {
    let mut a = Adapter::default();
    let first = fixture(1);
    assert_eq!(a.observe(10, Some((first.view, first))), "staged");
    assert_eq!(a.observe(11, Some((first.view, first))), "duplicate/old");
    let receipt = a.display(12, first.view).unwrap();
    println!(
        "DRY-RUN v1 id={} epoch={} revision={} resource={RESOURCE} units={UNIT} observed_tick={} deadline_exclusive={} budget={} baseline={BASELINE} workers={} saving={} error={} latency_ticks={}",
        receipt.id,
        receipt.view.epoch,
        receipt.view.revision,
        receipt.observed,
        receipt.until,
        receipt.view.budget,
        receipt.fields.additional_workers,
        receipt.fields.saving,
        receipt.fields.error,
        12 - receipt.observed
    );
    assert!(a.display(12, first.view).is_none());
    assert_eq!(a.observe(12, Some((first.view, first))), "duplicate/old");
    // Drop revision two; complete snapshots, not deltas. A newer revision
    // invalidates an undisplayed older one even if its update was not delivered.
    let third = fixture(3);
    assert_eq!(a.observe(30, Some((third.view, third))), "staged");
    assert_eq!(a.observe(30, Some((third.view, fixture(2)))), "superseded");
    let fourth = fixture(4);
    assert!(a.display(31, fourth.view).is_none());
    assert_eq!(a.observe(40, Some((fourth.view, fourth))), "staged");
    assert!(a.display(fourth.until, fourth.view).is_none());
    println!(
        "dropped revision: next complete snapshot usable in 1 delivery; reordered input suppressed; undisplayed revision superseded; exclusive deadline enforced"
    );

    // Each fault invalidates an already staged preview before publication.
    for (name, change) in [
        (
            "no eligible consumer",
            View {
                eligible: false,
                ..fourth.view
            },
        ),
        (
            "warm-start change",
            View {
                warm: true,
                ..fourth.view
            },
        ),
        (
            "budget reduction",
            View {
                budget: 0,
                ..fourth.view
            },
        ),
        (
            "disable",
            View {
                enabled: false,
                ..fourth.view
            },
        ),
    ] {
        let mut b = Adapter::default();
        assert_eq!(b.observe(40, Some((fourth.view, fourth))), "staged");
        let changed = View { epoch: 2, ..change };
        assert!(b.display(41, changed).is_none());
        let replaced = Input {
            view: changed,
            ..fourth
        };
        let reason = b.observe(41, Some((changed, replaced)));
        assert_ne!(reason, "staged");
        assert!(b.display(41, changed).is_none());
        let recovered = Input {
            view: View {
                epoch: 3,
                ..fourth.view
            },
            id: 105,
            observed: 42,
            until: 45,
            ..fourth
        };
        assert!(b.display(42, recovered.view).is_none()); // enabling never resurrects a discarded suggestion
        assert_eq!(b.observe(42, Some((recovered.view, recovered))), "staged");
        assert!(b.display(42, recovered.view).is_some());
        println!(
            "{name}: {reason}; recovery=1 fresh snapshot; reads charged={} external work undone=0",
            b.reads
        );
    }
    let second = Input {
        id: 999,
        view: View {
            epoch: 2,
            ..first.view
        },
        ..first
    };
    assert_eq!(first.score.projected(), second.score.projected());
    assert_ne!((first.id, first.view.epoch), (second.id, second.view.epoch));
    println!(
        "retained={} bytes per active resource (this target), at most one pending; work O(1) per delivery; baseline no-action: 0 suggestions, latency/recovery not applicable; no action sink",
        size_of::<Adapter>()
    );
}

#[test]
fn replay_receipt_boundaries() {
    main();
}

#[test]
fn re_enabling_keeps_the_last_pair_but_a_restart_loses_it() {
    let mut stream = Adapter::default();
    let first = fixture(1);
    assert_eq!(stream.observe(10, Some((first.view, first))), "staged");

    let mut disabled = first;
    disabled.view.revision += 1;
    disabled.view.enabled = false;
    assert_eq!(
        stream.observe(11, Some((disabled.view, disabled))),
        "disabled"
    );
    let mut enabled = disabled;
    enabled.view.enabled = true;
    assert_eq!(
        stream.observe(11, Some((enabled.view, enabled))),
        "duplicate/old"
    );
    assert!(stream.display(11, enabled.view).is_none());

    enabled.view.revision += 1;
    assert_eq!(stream.observe(12, Some((enabled.view, enabled))), "staged");
    assert_eq!(stream.display(12, enabled.view).unwrap().view, enabled.view);
    assert_eq!(
        stream.observe(12, Some((enabled.view, enabled))),
        "duplicate/old"
    );
    assert!(stream.display(12, enabled.view).is_none());

    let mut restarted = Adapter::default();
    assert_eq!(
        restarted.observe(12, Some((enabled.view, enabled))),
        "staged"
    );
    assert_eq!(
        restarted.display(12, enabled.view).unwrap().view,
        enabled.view
    );
}

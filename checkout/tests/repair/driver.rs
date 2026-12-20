// Compiled with the pinned held(), draft(), median, preview guards, target
// selectors and report arguments. Preserve typed rows instead of rendering
// wire titles, dates or digests. Only the explicit split probe can run Cargo.
use menu::*;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::process::Command;

const SLOW: &str = "cargo:test:trial::test:checks";
const PENDING: Set = 64;
type TaskHandle = u32;
type Instant = u64;
type LatchOrigin = (u32, u32, Instant, &'static str, &'static str);
type Row = (LatchEntry, Option<LatchOrigin>);
type Files<'a> = BTreeMap<&'a str, Vec<(&'a LatchEntry, Option<&'a LatchOrigin>)>>;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct LatchEntry(&'static str, &'static str, Set);
impl LatchEntry {
    fn key(&self) -> &Self {
        self
    }
    fn repo_path(&self) -> &str {
        self.0
    }
}

struct StateLedger(Vec<Row>);
impl StateLedger {
    fn catalogue(&self) -> impl Iterator<Item = (&LatchEntry, Option<&LatchOrigin>)> {
        self.0.iter().map(|(key, origin)| (key, origin.as_ref()))
    }
}

struct Cover {
    task: TaskHandle,
    latches: Vec<LatchEntry>,
    arms: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
enum Child {
    Rows(Vec<Row>),
    Timing(String, u64, usize),
}

#[derive(Debug, PartialEq, Eq)]
struct SweepPreview {
    topic: &'static str,
    until: Option<Instant>,
    plan: (usize, usize, Option<Schedule>),
    children: Vec<Child>,
}

fn sweep_topic() -> &'static str {
    "gate"
}
fn plan_text(files: &Files, slow: &[&ArmTiming]) -> (usize, usize, Option<Schedule>) {
    (files.len(), slow.len(), None)
}
fn arm_text(timing: &ArmTiming) -> Child {
    Child::Timing(timing.arm.clone(), timing.seconds(), timing.runs())
}
fn child_text(path: &str, rows: &[(&LatchEntry, Option<&LatchOrigin>)]) -> Child {
    assert!(rows.iter().all(|(key, _)| key.repo_path() == path));
    Child::Rows(
        rows.iter()
            .map(|(key, origin)| ((*key).clone(), origin.copied()))
            .collect(),
    )
}

fn regroup(
    files: &Files,
    slow: &[&ArmTiming],
    mut state: Snapshot,
) -> ((usize, usize, Option<Schedule>), Vec<Child>, Vec<Subjects>) {
    // One arm in the generated comparison. Keep its dedicated split index;
    // no speculative layout is ever passed back in the list of covers.
    assert!(slow.len() <= 1);
    state.debt = files
        .values()
        .flatten()
        .fold(0, |bits, (key, _)| bits | key.2);
    if !slow.is_empty() {
        state.debt |= ARM;
    }
    let proposal = propose(state);
    let mut children = vec![];
    let mut covers = vec![];
    for &group in &proposal.children {
        if group == ARM {
            continue;
        }
        let rows = files
            .values()
            .flatten()
            .filter(|(key, _)| group & key.2 != 0)
            .map(|(key, origin)| ((*key).clone(), origin.copied()))
            .collect::<Vec<Row>>();
        covers.push(Subjects {
            latches: rows.iter().map(|(key, _)| key.clone()).collect(),
            arms: vec![],
        });
        children.push(Child::Rows(rows));
    }
    ((files.len(), slow.len(), Some(proposal)), children, covers)
}

fn rows(draft: &SweepDraft) -> Vec<Row> {
    assert_eq!(draft.content.children.len(), draft.covers.len());
    let mut all = vec![];
    for (child, subjects) in draft.content.children.iter().zip(&draft.covers) {
        match child {
            Child::Rows(entries) => {
                assert!(subjects.arms.is_empty());
                assert!(entries.iter().map(|(key, _)| key).eq(&subjects.latches));
                all.extend_from_slice(entries);
            }
            Child::Timing(arm, median, runs) => {
                assert_eq!(subjects.arms, [arm.clone()]);
                assert!(subjects.latches.is_empty());
                assert_eq!((arm.as_str(), *median, *runs), (SLOW, 61, 8));
            }
        }
    }
    all.sort();
    all
}

// Compare complete values in the fixture. No generated string is an actual
// digest or a birth, and this process cannot authorize a live apply.
type Digest = String;
type CommandAnswer = ();
type Outcome<T> = (&'static str, Option<String>, String, T);
fn refusal(code: &'static str, detail: Option<String>, reason: impl Into<String>) -> Outcome<()> {
    (code, detail, reason.into(), ())
}

fn split_probe(
    preview: &SweepDraft,
    arms: &[&String],
    accepted: &Digest,
    current: &Digest,
    launches: &mut usize,
) -> Result<(), Outcome<()>> {
    require_current_preview(accepted, current)?;
    require_unique_splits(arms)?;
    for arm in arms {
        assert!(preview.arm_child(arm).is_some());
        let (package, targets) = targets(arm).unwrap();
        for target in targets {
            *launches += 1;
            let result = Command::new(env!("CARGO"))
                .args(arguments(&package, &target))
                .output()
                .unwrap();
            let stderr = String::from_utf8_lossy(&result.stderr);
            if !result.status.success() {
                let error = harness_error(&stderr).unwrap();
                assert!(
                    error.contains("nightly") || error.contains("unstable"),
                    "{stderr}"
                );
                return Err(refusal(
                    "sweep::split-report-refused",
                    Some(stderr.into_owned()),
                    format!("{}: {error}", target.identity),
                ));
            }
        }
    }
    Ok(())
}

fn catalogue() -> (StateLedger, Held, LatchEntry) {
    let origin = Some((121, 80, 57, "base", "owner"));
    let pending = LatchEntry("b.rs", "held", PENDING);
    let ledger = StateLedger(vec![
        (LatchEntry("a.rs", "length:one", A), origin),
        (LatchEntry("a.rs", "ccn:two", C), None),
        (
            LatchEntry("b.rs", "length:three", B),
            Some((92, 80, 89, "next", "peer")),
        ),
        (pending.clone(), None),
    ]);
    let covers = [
        Cover {
            task: 1,
            latches: vec![pending.clone()],
            arms: vec!["held".into()],
        },
        Cover {
            task: 2,
            latches: vec![ledger.0[0].0.clone()],
            arms: vec![],
        },
    ];
    let pending_now = |id: &u32| *id == 1;
    let outstanding = held(&covers, pending_now, None);
    assert_eq!(outstanding.latches[&pending], 1);
    assert!(held(&covers, pending_now, Some(&1)).latches.is_empty());
    (ledger, outstanding, pending)
}

fn timings() -> [ArmTiming; 3] {
    [
        ArmTiming {
            arm: SLOW.into(),
            millis: vec![60000, 60001, 61000, 60000, 61000, 61000, 60000, 1],
        },
        ArmTiming {
            arm: "held".into(),
            millis: vec![70000],
        },
        ArmTiming {
            arm: "exact".into(),
            millis: vec![60000],
        },
    ]
}

fn main() {
    prices::compare();
    let (ledger, outstanding, pending) = catalogue();
    let arms = timings();
    let state = Snapshot {
        committed: 1,
        debt: DEBT,
        avoided: Some([3, 0]),
    };
    let old = draft(&ledger, &arms, &outstanding, Some(90));
    let fresh = proposed(state, &ledger, &arms, &outstanding, Some(90));
    let groups = |d: &SweepDraft| {
        d.covers
            .iter()
            .map(|s| {
                s.latches
                    .iter()
                    .fold(if s.arms.is_empty() { 0 } else { ARM }, |bits, key| {
                        bits | key.2
                    })
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(groups(&old), files(DEBT));
    assert_eq!(groups(&fresh), [A | B, C, ARM]);
    assert_eq!((old.held, fresh.held), (2, 2));
    assert_eq!(rows(&old), rows(&fresh));
    assert_eq!(
        rows(&fresh),
        [
            ledger.0[1].clone(),
            ledger.0[0].clone(),
            ledger.0[2].clone()
        ]
    );
    assert_eq!(fresh.arm_child(SLOW), Some(2));
    let filed = [Cover {
        task: 3,
        latches: vec![ledger.0[0].0.clone(), ledger.0[2].0.clone(), pending],
        arms: vec!["held".into(), SLOW.into()],
    }];
    let repeated = proposed(
        state,
        &ledger,
        &arms,
        &held(&filed, |id| *id == 3, None),
        Some(90),
    );
    assert_eq!(groups(&repeated), [C]);
    assert_eq!(rows(&repeated), [ledger.0[1].clone()]);
    check_requests(ledger, outstanding, arms, state, fresh);
}

fn check_requests(
    ledger: StateLedger,
    outstanding: Held,
    mut arms: [ArmTiming; 3],
    state: Snapshot,
    fresh: SweepDraft,
) {
    let mut launches = 0;
    let token = |d: &SweepDraft, a: &[ArmTiming], s: Snapshot| {
        format!(
            "{:?} {:?} {s:?}",
            d.content,
            a.iter().map(|t| &t.millis).collect::<Vec<_>>()
        )
    };
    let accepted = token(&fresh, &arms, state);
    let repeat = proposed(state, &ledger, &arms, &outstanding, Some(90));
    assert_eq!(repeat.covers, fresh.covers);
    assert_eq!(repeat.content, fresh.content);
    let tighter = Snapshot {
        committed: 4,
        ..state
    };
    let moved = proposed(tighter, &ledger, &arms, &outstanding, Some(90));
    assert_eq!(rows(&moved), rows(&fresh));
    assert_eq!(moved.content.plan.2.as_ref().unwrap().now, 0);
    let one = [&arms[0].arm];
    let err = split_probe(
        &moved,
        &one,
        &accepted,
        &token(&moved, &arms, tighter),
        &mut launches,
    )
    .unwrap_err();
    assert_eq!(err.0, "sweep::preview-moved");
    let err = split_probe(
        &fresh,
        &[one[0], one[0]],
        &accepted,
        &accepted,
        &mut launches,
    )
    .unwrap_err();
    assert_eq!(err.0, "sweep::split-repeated");
    assert_eq!(launches, 0);
    let err = split_probe(&fresh, &one, &accepted, &accepted, &mut launches).unwrap_err();
    assert_eq!(err.0, "sweep::split-report-refused");
    assert_eq!(launches, 1);
    println!("{} {}", err.0, err.2);
    // An observation can move even when the displayed median has not.
    arms[0].millis[7] = 2;
    let stale = proposed(state, &ledger, &arms, &outstanding, Some(90));
    assert_eq!(stale.content, fresh.content);
    assert_eq!(
        require_current_preview(&accepted, &token(&stale, &arms, state))
            .unwrap_err()
            .0,
        "sweep::preview-moved"
    );
}

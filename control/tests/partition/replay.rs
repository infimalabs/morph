use morph::partition::ordered::Cut;
use morph_control::partition::{Estimate, partition};
use morph_control::retry::{Evidence, Outcome as Observation, Target};
use std::collections::BTreeSet;

pub(super) const N: usize = 12;
const DISPATCH: u32 = 3;
const PREBUILD: u32 = 7;
const DEADLINE: u32 = 180;
// Targets 0..N are in one package. N is a separately featured package,
// after a serial fence. No other feature, platform, prerequisite, profile,
// tool, command, environment, manifest or producer changes on this trace.
pub(super) type Plan = Vec<Vec<usize>>;

pub(super) fn verify(groups: &Plan) {
    assert!(groups.is_sorted());
    assert_eq!(groups.last().unwrap(), &[N]);
    let mut reached = [false; N + 1];
    for group in groups {
        assert!(!group.is_empty() && group.is_sorted());
        for &id in group {
            assert!(!std::mem::replace(&mut reached[id], true));
        }
    }
    assert!(reached.into_iter().all(|ran| ran));
}

struct Work {
    ticks: [u32; N + 1],
    failure: usize,
}

fn workload(reverse: bool) -> Work {
    let mut ticks = [2; N + 1];
    ticks[if reverse { 9 } else { 0 }] = 70;
    if reverse {
        ticks[..2].fill(1);
    }
    Work {
        ticks,
        failure: if reverse { 10 } else { 2 },
    }
}

fn subjects(revision: usize) -> [Target; N] {
    std::array::from_fn(|id| Target {
        id: id as u64,
        input: revision as u64,
    })
}

struct Recorder {
    history: Evidence<N>,
    subjects: [Target; N],
    failed: Option<(u64, usize)>,
    last_retry: Option<usize>,
}

impl Recorder {
    fn new(revision: usize, watermark: u64) -> Self {
        let subjects = subjects(revision);
        Self {
            history: Evidence::new(subjects, watermark).unwrap(),
            subjects,
            failed: None,
            last_retry: None,
        }
    }

    fn open(&mut self, group: &[usize]) -> (u64, Option<usize>) {
        let id = self.history.watermark() + 1;
        let retry = self.failed.take();
        self.history
            .open(id, &self.subjects, group, retry.map(|f| f.0))
            .unwrap();
        (id, retry.map(|f| f.1))
    }
}

fn propose(items: &[Estimate; N]) -> Option<Plan> {
    let mut scratch = [Cut::default(); N];
    let mut plan = partition(items, u64::from(DISPATCH), DEADLINE, &mut scratch)
        .ok()?
        .map(Iterator::collect)
        .collect::<Plan>();
    plan.push(vec![N]);
    Some(plan)
}

fn direct(items: &[Estimate; N], last: Option<usize>) -> Option<Plan> {
    let last = last.unwrap_or(0);
    let prefix = items[..last]
        .iter()
        .try_fold(0, |sum, item| Some(sum + u64::from(item.ticks?)))?;
    let groups = if prefix > u64::from(DISPATCH) {
        [Some(0..last), Some(last..N)]
    } else {
        [Some(0..N), None]
    };
    let mut plan = Plan::new();
    for group in groups.into_iter().flatten() {
        let mut clock = DEADLINE;
        for item in &items[group.clone()] {
            let ticks = item.ticks?;
            if clock == 0 || ticks > clock {
                return None;
            }
            clock -= ticks;
        }
        plan.push(group.collect());
    }
    plan.push(vec![N]);
    Some(plan)
}

// Exact injective keys for this finite fixture only, not runner receipts. The
// sole variable in either package closure is the content of a/shared.rs.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Key {
    targets: Vec<usize>,
    shared: Option<usize>,
}

type Receipts = BTreeSet<Key>;

#[derive(Debug, PartialEq)]
enum Outcome {
    Passed,
    Failed(usize),
    Timeout(usize),
}

#[derive(Default, Debug)]
struct Costs {
    dirty: usize,
    reused: usize,
    dispatches: usize,
    prebuilds: usize,
    churn: usize,
    peak_key_bytes: usize,
    failure_ticks: u32,
    retry_ticks: u32,
    observed_starts: usize,
    executed_ticks: u32,
    repeated_prefix: u32,
}

fn attempt(
    plan: &Plan,
    revision: usize,
    cache: &mut Receipts,
    ticks: &[u32; N + 1],
    stop: Option<usize>,
    cost: &mut Costs,
    mut evidence: Option<&mut Recorder>,
) -> (Outcome, u32) {
    verify(plan);
    let mut dirty = vec![];
    for ids in plan {
        let key = Key {
            targets: ids.clone(),
            shared: (ids[0] != N).then_some(revision),
        };
        if cache.contains(&key) {
            cost.reused += 1;
        } else {
            dirty.push(key);
        }
    }
    cost.dirty += dirty.len();
    if dirty.is_empty() {
        return (Outcome::Passed, 0);
    }
    // One shared workspace prebuild, outside all group execution clocks.
    cost.prebuilds += 1;
    let mut elapsed = PREBUILD;
    for key in dirty {
        cost.dispatches += 1;
        elapsed += DISPATCH;
        let observed = evidence.as_deref_mut().filter(|_| key.targets[0] < N);
        let attempt = observed.map(|r| r.open(&key.targets));
        let mut prefix = 0;
        let mut remaining = DEADLINE;
        for &id in &key.targets {
            let record = evidence.as_deref_mut().zip(attempt);
            if remaining == 0 {
                if let Some((rec, (serial, _))) = record {
                    rec.history.interrupt(serial).unwrap();
                }
                return (Outcome::Timeout(id), elapsed);
            }
            cost.observed_starts += 1;
            if let Some((rec, (serial, repeats))) = record {
                rec.history.start(serial, id, u64::from(elapsed)).unwrap();
                if repeats == Some(id) {
                    rec.last_retry = repeats;
                    cost.repeated_prefix += prefix;
                }
            }
            let ticks = ticks[id];
            cost.executed_ticks += ticks.min(remaining);
            if ticks > remaining {
                if let Some((rec, (serial, _))) = evidence.as_deref_mut().zip(attempt) {
                    rec.history.interrupt(serial).unwrap();
                }
                return (Outcome::Timeout(id), elapsed + remaining);
            }
            elapsed += ticks;
            remaining -= ticks;
            let failed = Some(id) == stop;
            if let Some((rec, (serial, _))) = evidence.as_deref_mut().zip(attempt) {
                let outcome = if failed {
                    Observation::Failed
                } else {
                    Observation::Passed
                };
                rec.history
                    .finish(serial, id, u64::from(elapsed), outcome)
                    .unwrap();
                if failed {
                    rec.failed = Some((serial, id));
                }
            }
            if failed {
                return (Outcome::Failed(id), elapsed);
            }
            prefix += ticks;
        }
        cache.insert(key);
    }
    (Outcome::Passed, elapsed)
}

fn freeze(baseline: &Plan) -> (Recorder, Costs) {
    let mut recorder = Recorder::new(0, 0);
    let mut cost = Costs::default();
    pair(
        baseline,
        &mut Receipts::new(),
        &workload(false),
        &mut cost,
        &mut recorder,
    );
    (recorder, cost)
}

fn pair(plan: &Plan, cache: &mut Receipts, work: &Work, cost: &mut Costs, record: &mut Recorder) {
    let revision = record.subjects[0].input as usize;
    let begin = cost.prebuilds;
    let (result, time) = attempt(
        plan,
        revision,
        cache,
        &work.ticks,
        Some(work.failure),
        cost,
        Some(record),
    );
    assert_eq!(result, Outcome::Failed(work.failure));
    cost.failure_ticks += time;
    let (result, time) = attempt(plan, revision, cache, &work.ticks, None, cost, Some(record));
    assert_eq!(result, Outcome::Passed);
    cost.retry_ticks += time;
    let bytes = cache
        .iter()
        .map(|key| size_of::<Key>() + size_of_val(key.targets.as_slice()))
        .sum();
    cost.peak_key_bytes = cost.peak_key_bytes.max(bytes);
    let before = record.history.watermark();
    assert_eq!(
        attempt(plan, revision, cache, &work.ticks, None, cost, Some(record)),
        (Outcome::Passed, 0)
    );
    assert_eq!(record.history.watermark(), before);
    assert_eq!(cost.prebuilds - begin, 2);
}

fn trace(plan: &Plan, original: &Plan, held_out: [bool; 4]) -> Costs {
    let mut cost = Costs::default();
    for reverse in held_out {
        // Each requests dirty results under an independent disposable proof
        // cache. Warm observations don't imply a receipt is available.
        let mut record = Recorder::new(0, 0);
        pair(
            plan,
            &mut Receipts::new(),
            &workload(reverse),
            &mut cost,
            &mut record,
        );
    }
    cost.churn = plan
        .iter()
        .filter(|group| !original.contains(group))
        .map(Vec::len)
        .sum();
    cost
}

fn select(record: &Recorder, asked: &[Target], original: &Plan) -> Plan {
    record
        .history
        .estimates(asked)
        .ok()
        .and_then(propose)
        .unwrap_or_else(|| original.clone())
}

fn changed_inputs(record: &Recorder, base: &Plan) {
    let mut cache = Receipts::new();
    let mut cost = Costs::default();
    let work = workload(false);
    let candidate = select(record, &record.subjects, base);
    assert_eq!(
        attempt(
            &candidate,
            0,
            &mut cache,
            &work.ticks,
            None,
            &mut cost,
            None
        )
        .0,
        Outcome::Passed
    );
    let mut revised = Recorder::new(1, record.history.watermark());
    assert_eq!(select(record, &revised.subjects, base), *base);
    let before = cost.reused;
    let dirty_before = cost.dirty;
    assert_eq!(
        attempt(
            base,
            1,
            &mut cache,
            &work.ticks,
            None,
            &mut cost,
            Some(&mut revised)
        )
        .0,
        Outcome::Passed
    );
    assert_eq!(cost.dirty - dirty_before, base.len() - 1);
    assert_eq!(cost.reused - before, 1);
    let mut missing = Recorder::new(1, revised.history.watermark());
    assert_eq!(
        attempt(
            base,
            1,
            &mut Receipts::new(),
            &work.ticks,
            Some(work.failure),
            &mut cost,
            Some(&mut missing)
        )
        .0,
        Outcome::Failed(work.failure)
    );
    assert!(
        missing
            .history
            .estimates(&missing.subjects)
            .unwrap()
            .iter()
            .any(|sample| sample.ticks.is_none())
    );
    assert_eq!(select(&missing, &missing.subjects, base), *base);
}

#[test]
fn exact_fit_must_end_the_group_even_before_a_zero_tick_target() {
    let mut ticks = [0; N + 1];
    ticks[0] = DEADLINE;
    let whole = vec![(0..N).collect(), vec![N]];
    let mut cache = Receipts::new();
    let mut cost = Costs::default();
    let mut record = Recorder::new(0, 0);
    assert_eq!(
        attempt(
            &whole,
            0,
            &mut cache,
            &ticks,
            None,
            &mut cost,
            Some(&mut record)
        )
        .0,
        Outcome::Timeout(1)
    );
    assert!(cache.is_empty());
    assert_eq!(cost.observed_starts, 1);
    let single = (0..=N).map(|id| vec![id]).collect::<Plan>();
    assert_eq!(
        attempt(
            &single,
            0,
            &mut cache,
            &ticks,
            None,
            &mut cost,
            Some(&mut record)
        )
        .0,
        Outcome::Passed
    );
    let split = select(&record, &record.subjects, &whole);
    assert_eq!(split, [vec![0], (1..N).collect(), vec![N]]);
    assert_eq!(
        attempt(
            &split,
            0,
            &mut Receipts::new(),
            &ticks,
            None,
            &mut cost,
            None
        ),
        (Outcome::Passed, PREBUILD + 3 * DISPATCH + DEADLINE)
    );
}

pub(super) fn compare(original: Option<Plan>) {
    let whole = vec![(0..N).collect(), vec![N]];
    let single = (0..=N).map(|id| vec![id]).collect::<Plan>();
    let baseline = original.as_ref().unwrap_or(&whole);
    let (record, measurement) = freeze(baseline);
    let samples = record.history.estimates(&record.subjects).unwrap();
    let candidate = select(&record, &record.subjects, baseline);
    let observed = direct(samples, record.last_retry).unwrap();
    assert_eq!(candidate, observed);
    println!(
        "calibration {measurement:?}; evidence {} bytes, partition scratch {} bytes",
        size_of_val(&record.history),
        N * size_of::<Cut>()
    );
    for plan in [baseline, &whole, &single, &candidate, &observed] {
        timeout(plan);
    }
    for (case, held_out) in [
        ("stable early", [false; 4]),
        ("alternating", [false, true, false, true]),
        ("stable late", [true; 4]),
    ] {
        let all = trace(&whole, baseline, held_out);
        let each = trace(&single, baseline, held_out);
        let next = trace(&candidate, baseline, held_out);
        let last = trace(&observed, baseline, held_out);
        let source = trace(baseline, baseline, held_out);
        println!(
            "{case}: source {source:?}\nwhole {all:?}\nsingle {each:?}\nlast {last:?}\ncandidate {next:?}"
        );
        let total = |cost: &Costs| cost.failure_ticks + cost.retry_ticks;
        assert_eq!(total(&next), total(&last));
        match case {
            "stable early" => {
                assert_eq!(next.repeated_prefix, 0);
                assert!(total(&next) < total(&all));
                assert!(total(&next) < total(&each));
            }
            "alternating" => {
                assert!(next.repeated_prefix < all.repeated_prefix);
                assert!(total(&each) < total(&next));
                assert!(total(&next) < total(&all));
            }
            _ => assert!(total(&all) < total(&next)),
        }
    }
    changed_inputs(&record, baseline);
}

fn timeout(plan: &Plan) {
    let mut ticks = workload(false).ticks;
    ticks[0] = DEADLINE + 1;
    let mut cache = Receipts::new();
    let mut cost = Costs::default();
    let (outcome, elapsed) = attempt(plan, 0, &mut cache, &ticks, None, &mut cost, None);
    assert_eq!(outcome, Outcome::Timeout(0));
    assert_eq!(elapsed, PREBUILD + DISPATCH + DEADLINE);
    assert!(cache.is_empty());
    // Two individually fast-enough tests still share one clock.
    if plan[0].len() > 1 {
        ticks[0] = DEADLINE - 1;
        let (outcome, _) = attempt(plan, 0, &mut cache, &ticks, None, &mut cost, None);
        assert_eq!(outcome, Outcome::Timeout(plan[0][1]));
        assert!(cache.is_empty());
    }
}

#[test]
fn frozen_and_reversing_load() {
    compare(None);
}

#[test]
fn regrouping_cannot_splice_two_successes() {
    let mut receipts = Receipts::new();
    let mut costs = Costs::default();
    let work = workload(false);
    let merged = vec![(0..N).collect(), vec![N]];
    let (record, _) = freeze(&merged);
    let split = select(&record, &record.subjects, &merged);
    assert_eq!(
        attempt(
            &split,
            0,
            &mut receipts,
            &work.ticks,
            None,
            &mut costs,
            None
        )
        .0,
        Outcome::Passed
    );
    assert_eq!(
        attempt(
            &merged,
            0,
            &mut receipts,
            &work.ticks,
            Some(1),
            &mut costs,
            None
        )
        .0,
        Outcome::Failed(1)
    );
    assert_eq!(costs.reused, 1); // Only the fenced package.
}

use morph_control::partition::{Cut, Estimate, partition};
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

#[derive(Clone, Copy)]
struct Load {
    ticks: [u32; N + 1],
    failure: usize,
}

fn load(reverse: bool) -> Load {
    let mut ticks = [2; N + 1];
    ticks[if reverse { 9 } else { 0 }] = 70;
    Load {
        ticks,
        failure: if reverse { 10 } else { 2 },
    }
}

fn propose(prior: Load) -> Plan {
    let items: [_; N] = std::array::from_fn(|i| Estimate {
        ticks: Some(prior.ticks[i]),
        retries: u32::from(prior.failure == i),
    });
    let mut scratch = [Cut::default(); N];
    let mut plan = partition(&items, u64::from(DISPATCH), DEADLINE, &mut scratch)
        .unwrap()
        .map(Iterator::collect)
        .collect::<Plan>();
    plan.push(vec![N]);
    plan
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
}

fn attempt(
    plan: &Plan,
    revision: usize,
    cache: &mut Receipts,
    ticks: &[u32; N + 1],
    stop: Option<usize>,
    cost: &mut Costs,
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
        let mut remaining = DEADLINE;
        for &id in &key.targets {
            if remaining == 0 || ticks[id] > remaining {
                return (Outcome::Timeout(id), elapsed + remaining);
            }
            elapsed += ticks[id];
            remaining -= ticks[id];
            if Some(id) == stop {
                return (Outcome::Failed(id), elapsed);
            }
        }
        cache.insert(key);
    }
    (Outcome::Passed, elapsed)
}

fn trace(fixed: Option<&Plan>, reversing: bool) -> Costs {
    let mut cache = Receipts::new();
    let mut cost = Costs::default();
    let mut previous: Plan = vec![];
    let mut prior = load(false);
    for revision in 0..3 {
        // Publish boundaries once. Restart takes these same groups even if
        // workers saw different telemetry; no timing enters a proof key.
        let plan = fixed.cloned().unwrap_or_else(|| propose(prior));
        if revision != 0 {
            cost.churn += plan
                .iter()
                .filter(|g| !previous.contains(g))
                .map(Vec::len)
                .sum::<usize>();
        }
        let actual = load(reversing && revision != 1);
        let begin = cost.dirty;
        let (result, time) = attempt(
            &plan,
            revision,
            &mut cache,
            &actual.ticks,
            Some(actual.failure),
            &mut cost,
        );
        assert_eq!(result, Outcome::Failed(actual.failure));
        assert_eq!(cost.dirty - begin, plan.len() - usize::from(revision != 0));
        cost.failure_ticks += time;
        let (result, time) = attempt(&plan, revision, &mut cache, &actual.ticks, None, &mut cost);
        assert_eq!(result, Outcome::Passed);
        cost.retry_ticks += time;
        // After an unrelated edit the only retained planning inputs are the
        // published estimates, not the newly observed times. No executor state.
        if fixed.is_none() {
            assert_eq!(propose(prior), plan);
        }
        // Key payload, not allocator metadata or RSS.
        let bytes = cache
            .iter()
            .map(|key| size_of::<Key>() + size_of_val(key.targets.as_slice()))
            .sum();
        cost.peak_key_bytes = cost.peak_key_bytes.max(bytes);
        assert_eq!(
            attempt(&plan, revision, &mut cache, &actual.ticks, None, &mut cost),
            (Outcome::Passed, 0)
        );
        assert_eq!(cost.prebuilds, 2 * (revision + 1));
        previous = plan;
        prior = actual;
    }
    cost
}

#[test]
fn exact_fit_must_end_the_group_even_before_a_zero_tick_target() {
    let mut load = load(false);
    load.ticks = [0; N + 1];
    load.ticks[0] = DEADLINE;
    let whole = vec![(0..N).collect(), vec![N]];
    let mut cache = Receipts::new();
    let mut cost = Costs::default();
    assert_eq!(
        attempt(&whole, 0, &mut cache, &load.ticks, None, &mut cost).0,
        Outcome::Timeout(1)
    );
    assert!(cache.is_empty());
    let split = propose(load);
    assert_eq!(split, [vec![0], (1..N).collect(), vec![N]]);
    assert_eq!(
        attempt(&split, 0, &mut cache, &load.ticks, None, &mut cost),
        (Outcome::Passed, PREBUILD + 3 * DISPATCH + DEADLINE)
    );
}

fn timeout(plan: &Plan) {
    let mut ticks = load(false).ticks;
    ticks[0] = DEADLINE + 1;
    let mut cache = Receipts::new();
    let mut cost = Costs::default();
    let (outcome, elapsed) = attempt(plan, 0, &mut cache, &ticks, None, &mut cost);
    assert_eq!(outcome, Outcome::Timeout(0));
    assert_eq!(elapsed, PREBUILD + DISPATCH + DEADLINE);
    assert!(cache.is_empty());
    // Two individually fast-enough tests still share one clock.
    if plan[0].len() > 1 {
        ticks[0] = DEADLINE - 1;
        let (outcome, _) = attempt(plan, 0, &mut cache, &ticks, None, &mut cost);
        assert_eq!(outcome, Outcome::Timeout(plan[0][1]));
        assert!(cache.is_empty());
    }
}

pub(super) fn compare(original: Option<Plan>) {
    let whole = vec![(0..N).collect(), vec![N]];
    let single = (0..=N).map(|id| vec![id]).collect::<Plan>();
    let candidate = propose(load(false));
    println!("partition scratch: {} bytes", N * size_of::<Cut>());
    for plan in original.iter().chain([&whole, &single, &candidate]) {
        timeout(plan);
    }
    for reverse in [false, true] {
        let all = trace(Some(&whole), reverse);
        let each = trace(Some(&single), reverse);
        let next = trace(None, reverse);
        println!("reversing={reverse} whole {all:?}\nsingle {each:?}\ncandidate {next:?}");
        if let Some(groups) = &original {
            let current = trace(Some(groups), reverse);
            println!("source {groups:?} {current:?}");
            if !reverse {
                assert!(next.failure_ticks < current.failure_ticks);
            }
        }
        let total = |cost: &Costs| cost.failure_ticks + cost.retry_ticks;
        if reverse {
            assert!(next.churn > 0);
            assert!(total(&next) > total(&all));
        } else {
            assert_eq!(next.churn, 0);
            assert!(total(&next) < total(&all));
            assert!(total(&next) < total(&each));
        }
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
    let load = load(false);
    let split = propose(load);
    let merged = vec![(0..N).collect(), vec![N]];
    assert_eq!(
        attempt(&split, 0, &mut receipts, &load.ticks, None, &mut costs).0,
        Outcome::Passed
    );
    assert_eq!(
        attempt(&merged, 0, &mut receipts, &load.ticks, Some(1), &mut costs).0,
        Outcome::Failed(1)
    );
    assert_eq!(costs.reused, 1); // Only the fenced package.
}

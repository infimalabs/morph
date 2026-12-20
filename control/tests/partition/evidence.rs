use morph_control::partition::Estimate;
use morph_control::retry::{Error, Evidence, Outcome, Target};

const TARGETS: [Target; 3] = [
    Target { id: 7, input: 1 },
    Target { id: 4, input: 1 },
    Target { id: 6, input: 2 },
];

const MISSING: Estimate = Estimate {
    ticks: None,
    retries: 0,
};

#[derive(Clone, Copy)]
struct Child {
    target: usize,
    start: u64,
    end: Option<(u64, Outcome)>,
}

// Directly bill the last completed success and count executions of the
// stopped target in a declared retry. The log is not the bounded record.
fn oracle(first: &[Child], retry: &[Child], target: usize) -> Estimate {
    let successful = first
        .iter()
        .chain(retry)
        .rev()
        .find_map(|child| match child.end {
            Some((end, Outcome::Passed)) if child.target == target => {
                Some(u32::try_from(end - child.start).unwrap())
            }
            _ => None,
        });
    let retried = first.last().is_some_and(|child| {
        child.target == target && matches!(child.end, Some((_, Outcome::Failed)))
    }) && retry.iter().any(|child| child.target == target);
    Estimate {
        ticks: successful,
        retries: u32::from(retried),
    }
}

fn children(group: &[usize], clock: u64, bias: u64) -> impl Iterator<Item = Child> + '_ {
    group
        .iter()
        .copied()
        .enumerate()
        .map(move |(step, target)| {
            let start = clock + step as u64 * 16;
            Child {
                target,
                start,
                end: Some((start + bias + target as u64, Outcome::Passed)),
            }
        })
}

fn first_failure(group: &[usize], stop: usize) -> Vec<Child> {
    let mut trace = children(&group[..=stop], 0, 0).collect::<Vec<_>>();
    let last = trace.last_mut().unwrap();
    last.end = Some((last.start + 1, Outcome::Failed));
    trace
}

fn emit(record: &mut Evidence<3>, id: u64, trace: &[Child]) {
    for child in trace {
        record.start(id, child.target, child.start).unwrap();
        // A restart during execution must retain the actual start, not count
        // an extra start or accept the end as group elapsed time.
        *record = record.clone();
        if let Some((end, outcome)) = child.end {
            record.finish(id, child.target, end, outcome).unwrap();
        }
    }
}

#[test]
fn sparse_groups_match_event_oracle_after_every_retry_prefix() {
    for mask in 1..8 {
        let group = (0..3)
            .filter(|&slot| mask & (1 << slot) != 0)
            .collect::<Vec<_>>();
        for stop in 0..group.len() {
            let mut first = Evidence::new(TARGETS, 0).unwrap();
            let trace = first_failure(&group, stop);
            first.open(1, &TARGETS, &group, None).unwrap();
            emit(&mut first, 1, &trace);
            assert_eq!(
                first.estimates(&TARGETS).unwrap(),
                &std::array::from_fn(|id| oracle(&trace, &[], id))
            );
            for length in 0..=group.len() {
                let mut resumed = first.clone();
                resumed.open(2, &TARGETS, &group, Some(1)).unwrap();
                let mut replay = children(&group[..length], 200, 3).collect::<Vec<_>>();
                if let Some(pending) = replay.last_mut().filter(|_| length < group.len()) {
                    pending.end = None;
                }
                emit(&mut resumed, 2, &replay);
                if length < group.len() {
                    resumed.interrupt(2).unwrap();
                    assert_eq!(
                        resumed.open(3, &TARGETS, &group, Some(1)),
                        Err(Error::Retry)
                    );
                }
                let expected = std::array::from_fn(|id| oracle(&trace, &replay, id));
                assert_eq!(resumed.estimates(&TARGETS).unwrap(), &expected);
            }
        }
    }
}

#[test]
fn refused_input_group_and_child_events_leave_the_next_retry_usable() {
    let mut record = Evidence::new(TARGETS, 0).unwrap();
    assert_eq!(
        Evidence::new([TARGETS[0]; 3], 0).err(),
        Some(Error::DuplicateTarget)
    );
    for invalid in [&[][..], &[3], &[2, 0], &[0, 0]] {
        assert_eq!(record.open(1, &TARGETS, invalid, None), Err(Error::Group));
    }
    record.open(1, &TARGETS, &[0, 2], None).unwrap();
    assert_eq!(record.open(2, &TARGETS, &[0, 2], None), Err(Error::Busy));
    assert_eq!(record.finish(1, 0, 8, Outcome::Passed), Err(Error::Order));
    record.start(1, 0, 10).unwrap();
    assert_eq!(record.start(1, 0, 15), Err(Error::Order));
    assert_eq!(record.finish(1, 0, 9, Outcome::Passed), Err(Error::Clock));
    assert_eq!(
        record.finish(1, 0, u64::MAX, Outcome::Passed),
        Err(Error::Clock)
    );
    record.finish(1, 0, 10, Outcome::Passed).unwrap();
    assert_eq!(record.start(1, 2, 9), Err(Error::Clock));
    record.start(1, 2, 11).unwrap();
    record.finish(1, 2, 11, Outcome::Failed).unwrap();
    assert_eq!(record.open(1, &TARGETS, &[0, 2], None), Err(Error::Attempt));
    let mut different = TARGETS;
    different[2].input += 1;
    assert_eq!(
        record.open(2, &different, &[0, 2], Some(1)),
        Err(Error::Scope)
    );
    different = TARGETS;
    different.swap(0, 1);
    assert_eq!(record.estimates(&different), Err(Error::Scope));
    assert_eq!(
        record.open(2, &TARGETS, &[1, 2], Some(1)),
        Err(Error::Retry)
    );
    assert_eq!(
        record.open(2, &TARGETS, &[0, 2], Some(0)),
        Err(Error::Retry)
    );
    record.open(2, &TARGETS, &[0, 2], Some(1)).unwrap();
    assert_eq!(record.estimates(&TARGETS).unwrap()[2], MISSING);
    assert_eq!(record.start(1, 0, 30), Err(Error::Attempt));
    record.start(2, 0, 100).unwrap();
    record.finish(2, 0, 102, Outcome::Passed).unwrap();
    record.start(2, 2, 150).unwrap();
    record.finish(2, 2, 157, Outcome::Passed).unwrap();
    assert_eq!(
        record.estimates(&TARGETS).unwrap(),
        &[
            Estimate {
                ticks: Some(2),
                retries: 0
            },
            MISSING,
            Estimate {
                ticks: Some(7),
                retries: 1
            },
        ]
    );
}

#[test]
fn attempt_exhaustion_and_changed_scope_do_not_revive_old_events() {
    let mut record = Evidence::new(TARGETS, u64::MAX - 1).unwrap();
    record.open(u64::MAX, &TARGETS, &[0], None).unwrap();
    record.start(u64::MAX, 0, 0).unwrap();
    record
        .finish(u64::MAX, 0, u64::from(u32::MAX), Outcome::Passed)
        .unwrap();
    let mut different = TARGETS;
    different[1].input += 1;
    let mut reset = Evidence::new(different, record.watermark()).unwrap();
    assert_eq!(
        reset.open(u64::MAX, &different, &[0], None),
        Err(Error::Attempt)
    );
    assert_eq!(reset.start(u64::MAX, 0, 0), Err(Error::Attempt));
    assert_eq!(reset.estimates(&different).unwrap(), &[MISSING; 3]);
}

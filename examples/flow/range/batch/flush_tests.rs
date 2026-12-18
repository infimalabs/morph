use super::*;
use std::io::Cursor;

fn literal(arrivals: &[u64], horizon: u64, issue_on_zero: Option<bool>) -> u64 {
    (0..1_u64 << (horizon + 1))
        .filter(|mask| issue_on_zero.is_none_or(|issue| (mask & 1 != 0) == issue))
        .map(|mask| {
            let mut occupied = 0;
            let mut delay = 0;
            for &at in arrivals {
                let Some(sent) = (at..=horizon).find(|&t| mask & (1 << t) != 0) else {
                    return u64::MAX;
                };
                occupied |= 1u64 << sent;
                delay += sent - at;
            }
            5 * u64::from(occupied.count_ones()) + delay
        })
        .min()
        .unwrap()
}

#[test]
fn flush_offline_matches_all_legal_small_timer_patterns() {
    for counts in 0..3_u32.pow(5) {
        let arrivals: Vec<_> = (0..5)
            .flat_map(|t| std::iter::repeat_n(u64::from(t), (counts / 3u32.pow(t) % 3) as usize))
            .collect();
        assert_eq!(
            score::offline(&arrivals),
            literal(&arrivals, 6, None),
            "{arrivals:?}"
        );
    }
    assert_eq!(
        (literal(&[0], 5, Some(true)), literal(&[0], 5, Some(false))),
        (5, 6)
    );
    assert_eq!(
        (
            literal(&[0, 1], 5, Some(true)),
            literal(&[0, 1], 5, Some(false))
        ),
        (10, 6)
    );
}

fn job(id: &str, at: u64, version: u64, span: Span, due: u64) -> Request {
    Request {
        id: id.into(),
        at,
        version,
        span,
        due,
    }
}

fn sources() -> Sources {
    [1, 2]
        .into_iter()
        .map(|v| {
            (
                v,
                Source {
                    ends: [16],
                    permits: vec![0..6, 7..16],
                },
            )
        })
        .collect()
}

fn read_fixture(
    sources: &Sources,
    version: u64,
    view: Partition<'_>,
    reads: &[Span],
    spans: &[Span],
) -> io::Result<Payloads> {
    for read in reads {
        assert!(
            sources[&version]
                .permits
                .iter()
                .any(|p| p.start <= read.start && read.end <= p.end)
        );
    }
    demo::read_bytes(view, reads, spans, |_| {
        Ok(Cursor::new(
            (0..16)
                .map(|b| (b + version * 100) as u8)
                .collect::<Vec<_>>(),
        ))
    })
}

fn simulate(clock: &mut Clock, jobs: &[Request], sources: &Sources) -> Trace {
    let mut trace = Vec::new();
    demo::drive(
        clock,
        jobs,
        sources,
        &mut |v, view, r, s| read_fixture(sources, v, view, r, s),
        &mut trace,
    )
    .unwrap();
    trace
}

fn totals(trace: &Trace) -> Bill {
    let mut result = Bill::default();
    for (_, bill, _) in trace {
        result.add(*bill);
    }
    result
}

#[test]
fn flush_silence_is_priced_and_an_in_flight_read_cannot_accept_a_later_job() {
    let sources = sources();
    let single = job("a", 0, 1, 0..1, 99);
    let mut clock = Clock::new(Policy::BreakEven);
    clock.active_at = 0;
    let slow = simulate(&mut clock, std::slice::from_ref(&single), &sources);
    let first = slow
        .iter()
        .find(|(_, _, m)| matches!(m, Mark::Flush { .. }))
        .unwrap();
    assert!(matches!(
        first,
        (
            4,
            _,
            Mark::Flush {
                reason: Reason::BreakEven,
                ..
            }
        )
    ));
    let slow_bill = totals(&slow);
    assert_eq!(
        slow_bill.ops * 4 + slow_bill.read + slow_bill.wait - LATENCY,
        9
    );
    assert_eq!(score::offline(&[0]), 5);
    let immediate = simulate(
        &mut Clock::new(Policy::Now),
        &[single, job("b", 1, 1, 0..1, 99)],
        &sources,
    );
    assert_eq!(totals(&immediate).ops, 2);
    let receipts: Vec<_> = immediate
        .iter()
        .filter_map(|(at, _, m)| match m {
            Mark::Receipt { id, bytes, .. } => Some((*at, id.as_str(), bytes.as_slice())),
            _ => None,
        })
        .collect();
    assert_eq!(receipts, [(2, "a", &[100][..]), (3, "b", &[100][..])]);
}

#[test]
fn flush_resumes_pending_and_in_flight_batches_without_reissuing_reads() {
    let sources = sources();
    let jobs = [
        job("due-now", 5, 1, 0..2, 7),
        job("old", 6, 1, 0..2, 14),
        job("near", 7, 1, 3..4, 14),
        job("new", 8, 2, 0..2, 10),
        job("late-empty", 9, 2, 16..16, 10),
    ];
    let uninterrupted = simulate(&mut Clock::new(Policy::BreakEven), &jobs, &sources);
    let mut before = Clock::new(Policy::BreakEven);
    let mut prefix = Vec::new();
    while before.next <= jobs[1].at {
        let at = before.next;
        let head = jobs
            .iter()
            .position(|j| j.at == at)
            .map_or(&[][..], |i| &jobs[i..i + 1]);
        before
            .tick(
                head,
                &sources,
                &mut |v, view, r, s| read_fixture(&sources, v, view, r, s),
                &mut prefix,
            )
            .unwrap();
    }
    assert_eq!(
        (before.pending.len(), before.flight.len(), before.next),
        (1, 1, 7)
    );
    let mut resumed = before.clone();
    drop(before);
    prefix.extend(simulate(&mut resumed, &jobs[2..], &sources));
    assert_eq!(prefix, uninterrupted);
    let flushes: Vec<_> = prefix
        .iter()
        .filter_map(|(at, _, m)| match m {
            Mark::Flush {
                version,
                reason,
                reads,
                ..
            } => Some((*at, *version, *reason, reads.as_slice())),
            _ => None,
        })
        .collect();
    assert_eq!(
        flushes,
        [
            (5, 1, Reason::Deadline, std::slice::from_ref(&(0..2))),
            (8, 1, Reason::Version, std::slice::from_ref(&(0..4))),
            (8, 2, Reason::Deadline, std::slice::from_ref(&(0..2))),
            (9, 2, Reason::Deadline, &[][..]),
        ]
    );
    let returned: Vec<_> = prefix
        .iter()
        .filter_map(|(at, _, m)| match m {
            Mark::Receipt { id, bytes, late } => Some((*at, id.as_str(), bytes.as_slice(), *late)),
            _ => None,
        })
        .collect();
    assert_eq!(
        returned,
        [
            (7, "due-now", &[100, 101][..], false),
            (10, "old", &[100, 101][..], false),
            (10, "near", &[103][..], false),
            (10, "new", &[200, 201][..], false),
            (11, "late-empty", &[][..], true),
        ]
    );
    let bill = totals(&prefix);
    assert_eq!(
        (bill.ops, bill.read, bill.extra, bill.wait, bill.misses),
        (3, 8, 1, 13, 1)
    );
}

#[test]
fn flush_learning_uses_settlement_and_loses_on_isolated_reads() {
    let sources = sources();
    let joined = [
        job("a", 5, 1, 0..3, 20),
        job("b", 6, 1, 0..3, 20),
        job("c", 9, 1, 0..3, 20),
    ];
    let trace = simulate(&mut Clock::new(Policy::Learn), &joined, &sources);
    let tunes: Vec<_> = trace
        .iter()
        .filter_map(|(at, _, m)| match m {
            Mark::Tune(w) => Some((*at, *w)),
            _ => None,
        })
        .collect();
    assert_eq!(tunes, [(8, 2), (13, 3)]);
    let quiet = [job("alone", 10, 1, 0..1, 99)];
    let now = totals(&simulate(&mut Clock::new(Policy::Now), &quiet, &sources));
    let learned = totals(&simulate(&mut Clock::new(Policy::Learn), &quiet, &sources));
    assert_eq!((now.ops, learned.ops), (1, 1));
    assert!(now.bill() < learned.bill());
}

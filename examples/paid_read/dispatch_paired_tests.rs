use super::super::B;
use super::*;

const SINGLE: Tape = Tape {
    single: true,
    ..EARLY_A
};

// Use a flat list of released payloads and a literal alternating tie-break,
// not the dispatcher's lanes, credit word, receiver ring or receipt queue.
fn pick(waiting: &[Job], favored: &mut usize, priority: Option<bool>) -> Option<usize> {
    let first = waiting.iter().position(|j| j.lane == A);
    let second = waiting.iter().position(|j| j.lane == B);
    match (first, second) {
        (Some(a), Some(b)) => {
            if let Some(urgent_b) = priority {
                Some(if urgent_b { b } else { a })
            } else if waiting[a].express {
                Some(a)
            } else {
                let i = if *favored == A { a } else { b };
                *favored = 1 - *favored;
                Some(i)
            }
        }
        _ => first.or(second),
    }
}

fn wire_receipts(tape: Tape, trial: Trial, wire: &[(usize, Job)], now: usize) -> Vec<Receipt> {
    let mut literal = Vec::new();
    if trial != Trial::Never && tape.probe_at == Some(now) {
        literal.push(Receipt::Probe((!tape.single).then_some(tape.urgent_b)));
    }
    for &(sent, job) in wire {
        let arrival = sent + ACK;
        let expected = if job.id == 0 {
            tape.first_ack_lag
        } else {
            Some(0)
        };
        if let Some(lag) = expected {
            let due = arrival + lag;
            if now == due || (job.id == 0 && tape.repeat_ack && now == due + 1) {
                literal.push(Receipt::Ack {
                    id: job.id,
                    delivered: arrival,
                    late: arrival > job.due,
                });
            }
        }
    }
    literal.sort_unstable_by_key(|r| match *r {
        Receipt::Probe(_) => 0,
        Receipt::Ack { id, .. } => id + 1,
    });
    let order = tape.order[now % 2];
    match *literal.as_slice() {
        [_, _] if [false, true, true, false, false, true][order] => literal.swap(0, 1),
        [a, b, c] => {
            assert_eq!(now, 3);
            literal.copy_from_slice(
                &[
                    [a, b, c],
                    [b, c, a],
                    [c, a, b],
                    [c, b, a],
                    [a, c, b],
                    [b, a, c],
                ][order],
            );
        }
        _ => {}
    }
    literal
}

fn reference(tape: Tape, trial: Trial) -> [Tick; END] {
    reference_from(tape, trial, A).0
}

pub(super) fn reference_from(tape: Tape, trial: Trial, favored: usize) -> ([Tick; END], usize) {
    let opening = burst(0, tape.urgent_b);
    ledger(
        tape,
        trial,
        favored,
        |t| tape.releases(t, &opening),
        |_, r| r,
    )
}

pub(super) fn ledger<'a, const N: usize>(
    tape: Tape,
    trial: Trial,
    mut favored: usize,
    release: impl Fn(usize) -> &'a [Job],
    priority_at: impl Fn(usize, Option<bool>) -> Option<bool>,
) -> ([Tick; N], usize) {
    let mut waiting = Vec::new();
    let mut wire: Vec<(usize, Job)> = Vec::new();
    let ticks = std::array::from_fn(|now| {
        let arrivals = release(now);
        waiting.extend_from_slice(arrivals);
        let delivered = wire
            .iter()
            .find(|(sent, _)| sent + ACK == now)
            .map(|&(_, job)| job);
        let receipts = wire_receipts(tape, trial, &wire, now);
        let priority = (trial != Trial::Never
            && !tape.single
            && tape.probe_at == Some(REPLY_TICK)
            && now == REPLY_TICK)
            .then_some(tape.urgent_b);
        let sent = if now == 0 && trial == Trial::Shared {
            None
        } else {
            pick(&waiting, &mut favored, priority_at(now, priority)).map(|i| waiting.remove(i))
        };
        if let Some(job) = sent {
            wire.push((now, job));
        }
        let bill = Bill {
            attempts: usize::from(trial != Trial::Never),
            slots_taken: usize::from(trial == Trial::Shared),
            sends: wire.len(),
            bytes: wire.iter().map(|(_, j)| j.payload.len()).sum(),
            wait: wire.iter().map(|(at, j)| at - j.submitted).sum(),
            misses: wire
                .iter()
                .filter(|(at, j)| at + ACK <= now && at + ACK > j.due)
                .count(),
        };
        Tick {
            observed: Observation {
                released: arrivals.len(),
                receipts,
                sent: sent.map(Packet::from),
            },
            delivered,
            bill,
            credit: if favored == A {
                Credit::EVEN
            } else {
                Credit::from_bits(0)
            },
        }
    });
    assert!(waiting.is_empty());
    assert_eq!(
        wire.len(),
        ticks.iter().filter(|t| t.delivered.is_some()).count()
    );
    (ticks, favored)
}

fn tapes(single: bool, urgent_b: bool, tail: bool) -> impl Iterator<Item = Tape> {
    [None, Some(REPLY_TICK), Some(3)]
        .into_iter()
        .flat_map(move |probe_at| {
            [None, Some(0), Some(1)]
                .into_iter()
                .flat_map(move |first_ack_lag| {
                    [false, true].into_iter().flat_map(move |repeat_ack| {
                        (0..2).flat_map(move |even| {
                            (0..6).map(move |odd| Tape {
                                single,
                                urgent_b,
                                tail,
                                probe_at,
                                first_ack_lag,
                                repeat_ack,
                                order: [even, odd],
                            })
                        })
                    })
                })
        })
}

type Trace = [[Tick; 2]; END];

fn model(tape: Tape, trial: Trial) -> Trace {
    rejoin::Pair::new(Credit::EVEN).phase(tape, trial)
}

fn relative([live, base]: &[Tick; 2]) -> i64 {
    live.bill.cost() - base.bill.cost()
}

fn compatible(world: &Trace, seen: &[Observation]) -> bool {
    world
        .iter()
        .zip(seen)
        .all(|([live, _], obs)| live.observed == *obs)
}

fn reserve(worlds: &[Trace], seen: &[Observation]) -> Option<i64> {
    let first = seen.len().saturating_sub(1);
    worlds
        .iter()
        .filter(|world| compatible(world, seen))
        .map(|world| {
            let peak = world[first..].iter().map(relative).max().unwrap();
            if seen.is_empty() { peak.max(0) } else { peak }
        })
        .max()
}

fn direct_bounds(tapes: &[Tape], trial: Trial) {
    let worlds: Vec<_> = tapes.iter().map(|&tape| model(tape, trial)).collect();
    let rows: Vec<_> = tapes
        .iter()
        .map(|&tape| (reference(tape, trial), reference(tape, Trial::Never)))
        .collect();
    for (&actual, (treatment, baseline)) in tapes.iter().zip(&rows) {
        let (mut t, mut b) = (Run::new(), Run::new());
        let mut evidence = Vec::with_capacity(END);
        for seen in 0..=END {
            let expected = rows
                .iter()
                .filter(|(world, _)| (0..seen).all(|i| world[i].observed == treatment[i].observed))
                .flat_map(|(world, control)| {
                    (seen.saturating_sub(1)..END)
                        .map(|i| world[i].bill.cost() - control[i].bill.cost())
                })
                .max()
                .unwrap();
            let expected = if seen == 0 { expected.max(0) } else { expected };
            assert_eq!(
                reserve(&worlds, &evidence),
                Some(expected),
                "{actual:?} {trial:?} at {seen}"
            );
            if seen < END {
                let event = t.step(actual, trial, seen);
                assert_eq!(event, treatment[seen], "{actual:?} {trial:?} at {seen}");
                assert_eq!(b.step(actual, Trial::Never, seen), baseline[seen]);
                evidence.push(event.observed);
            }
        }
        assert!(t.drained() && b.drained());
    }
}

#[test]
fn paired_dispatch_every_receipt_order_matches_literal_replay() {
    let single: Vec<_> = tapes(true, false, false).collect();
    let burst: Vec<_> = [false, true]
        .into_iter()
        .flat_map(|urgent| {
            [false, true]
                .into_iter()
                .flat_map(move |tail| tapes(false, urgent, tail))
        })
        .collect();
    for trial in [Trial::Side, Trial::Shared] {
        direct_bounds(&single, trial);
        direct_bounds(&burst, trial);
    }
}

#[test]
fn paired_dispatch_same_queue_quote_accepts_a_cap_violation() {
    let worlds = [model(SINGLE, Trial::Shared)];
    let mut treatment = Run::new();
    let first = treatment.step(SINGLE, Trial::Shared, 0);
    assert_eq!(first.observed.sent, None);
    let mut borrowed = treatment.clone();
    borrowed.pending.clear();
    borrowed.bill = Bill::default();
    for now in 1..END {
        treatment.step(SINGLE, Trial::Shared, now);
        borrowed.step(SINGLE, Trial::Never, now);
    }
    let wrong = treatment.bill.cost() - borrowed.bill.cost();
    let risk = (FEE + 1 + MISS) as i64;
    assert_eq!(wrong, FEE as i64);
    assert_eq!(reserve(&worlds, &[]), Some(risk));
    let control = reference(SINGLE, Trial::Never);
    let treated = reference(SINGLE, Trial::Shared);
    let job = burst(0, false)[0];
    assert_eq!(control[0].observed.sent, Some(job.into()));
    assert_eq!(treated[1].observed.sent, Some(job.into()));
    assert_eq!(
        (control[ACK].delivered, treated[ACK + 1].delivered),
        (Some(job), Some(job))
    );
    assert_eq!(
        (control[ACK].bill.misses, treated[ACK + 1].bill.misses),
        (0, 1)
    );
    assert_eq!(treatment.bill.bytes, job.payload.len());
}

#[test]
fn paired_dispatch_cap_prices_before_waiting_for_savings() {
    let changed = Tape {
        single: false,
        urgent_b: true,
        ..SINGLE
    };
    let worlds = [SINGLE, changed].map(|tape| model(tape, Trial::Side));
    let cap = FEE as i64;
    assert_eq!(reserve(&worlds, &[]), Some(cap));
    assert_eq!(relative(&worlds[0][END - 1]), cap);
    assert_eq!(relative(&worlds[1][END - 1]), cap - MISS as i64);
    // Every cut of this ledger includes the review paid before issue.
    let trace = worlds[1].each_ref().map(relative);
    let segment = |start, end, offset, fee| {
        let mut exposure = Exposure::fee(fee);
        for &balance in &trace[start..end] {
            exposure.record(fee + balance - offset);
        }
        exposure
    };
    for split in 0..=END {
        let before = segment(0, split, 0, 1);
        let after = segment(split, END, before.excess - 1, 0);
        let expected = Exposure {
            excess: 1 + cap - MISS as i64,
            peak: 1 + cap,
        };
        assert_eq!(before.then(after), expected);
    }
    let short = model(
        Tape {
            probe_at: None,
            ..changed
        },
        Trial::Side,
    );
    assert_eq!(relative(&short[END - 1]), cap);
}

#[test]
fn paired_dispatch_restart_retains_credit_flights_and_receipts() {
    let tape = Tape {
        single: false,
        tail: true,
        probe_at: Some(3),
        first_ack_lag: Some(1),
        repeat_ack: true,
        ..SINGLE
    };
    let worlds = [
        tape,
        Tape {
            probe_at: None,
            ..tape
        },
    ]
    .map(|w| model(w, Trial::Shared));
    let mut live = Run::new();
    let mut live_evidence: Vec<_> = (0..3)
        .map(|now| live.step(tape, Trial::Shared, now).observed)
        .collect();
    let saved = live.clone().checkpoint();
    assert!(saved.flights.iter().all(Option::is_some));
    assert_eq!(saved.receipts, [(3, Receipt::Probe(Some(false)))]);
    let mut restarted = Run::restore(saved);
    let mut restored_evidence = live_evidence.clone();
    let mut erased = restarted.clone();
    erased.desk.credit = Credit::EVEN;
    assert_ne!(
        erased.step(tape, Trial::Shared, 3).observed.sent,
        worlds[0][3][0].observed.sent
    );
    for now in 3..END {
        let direct = live.step(tape, Trial::Shared, now);
        let resumed = restarted.step(tape, Trial::Shared, now);
        assert_eq!(resumed, direct);
        restored_evidence.push(resumed.observed);
        live_evidence.push(direct.observed);
        assert_eq!(
            reserve(&worlds, &restored_evidence),
            reserve(&worlds, &live_evidence)
        );
    }
    assert!(compatible(&worlds[0], &restored_evidence));
    assert!(!compatible(&worlds[1], &restored_evidence));
    assert!(restarted.drained());
    let impossible = Observation {
        released: 0,
        receipts: Vec::new(),
        sent: None,
    };
    assert_eq!(reserve(&worlds, &[impossible]), None);
}

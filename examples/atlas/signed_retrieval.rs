//! Compare retrievals on one frozen acquisition, not a new sampler.
use super::interval_cover::{DYADIC, pieces};

const STOP: usize = 8;
const QUERY: (usize, usize) = (1, STOP - 1);
const UNIT_FEE: u64 = 1;
type Cost = (u64, usize); // additive fee, then number of reads

#[derive(Clone, Copy, Debug)]
struct Report {
    from: usize,
    to: usize,
    sealed: usize,
    total: i64,
    fee: u64,
}

fn acquire(tape: &[i64], wide_fee: u64) -> Vec<Report> {
    let mut open = [0; DYADIC.len()];
    let mut reports = Vec::new();
    for (t, &x) in tape.iter().enumerate() {
        let to = t + 1;
        for (&width, partial) in DYADIC.iter().zip(&mut open) {
            *partial += x;
            if to.is_multiple_of(width) {
                reports.push(Report {
                    from: to - width,
                    to,
                    sealed: to,
                    total: std::mem::take(partial),
                    fee: if width == STOP { wide_fee } else { UNIT_FEE },
                });
            }
        }
    }
    reports
}

#[derive(Clone, Copy)]
enum Mode {
    Forward,
    SignedInside,
    SignedOutside,
}

#[derive(Debug, PartialEq, Eq)]
struct Answer {
    cost: Cost,
    total: i64,
}

fn retrieve(
    bank: &[Report],
    (a, b): (usize, usize),
    deadline: usize,
    mode: Mode,
) -> Option<Answer> {
    let mut labels = [None; STOP + 1];
    let mut predecessor = [None; STOP + 1];
    let mut settled = [false; STOP + 1];
    labels[a] = Some((0, 0));
    loop {
        // Positive lexicographic edge cost even when a report is free.
        let (at, cost) = labels
            .iter()
            .enumerate()
            .filter_map(|(p, &c)| if settled[p] { None } else { c.map(|c| (p, c)) })
            .min_by_key(|&(_, c)| c)?;
        if at == b {
            break;
        }
        settled[at] = true;
        for (id, r) in bank.iter().enumerate() {
            if r.sealed > deadline
                || (!matches!(mode, Mode::SignedOutside) && (r.from < a || r.to > b))
            {
                continue;
            }
            let next = if r.from == at {
                r.to
            } else if r.to == at && !matches!(mode, Mode::Forward) {
                r.from
            } else {
                continue;
            };
            let offer = (cost.0 + r.fee, cost.1 + 1);
            if labels[next].is_none_or(|old| offer < old) {
                labels[next] = Some(offer);
                predecessor[next] = Some((at, id));
            }
        }
    }
    // Values are retrieved only along the selected path. The solver saw
    // report identities, boundaries, seal times and prices, not raw cells.
    let mut total = 0;
    let mut at = b;
    while let Some((prior, id)) = predecessor[at] {
        let r = bank[id];
        total += if prior < at { r.total } else { -r.total };
        at = prior;
    }
    Some(Answer {
        cost: labels[b]?,
        total,
    })
}

fn samples() -> [i64; STOP] {
    std::array::from_fn(|i| (i as i64).pow(2) % STOP as i64 - i as i64)
}

// Enumerate every simple walk using a visited bitset, with no distance
// labels, greedy order, or shortest-path pruning.
fn enumerate(edges: &[(usize, usize, u64)], at: usize, goal: usize, visited: u16) -> Option<Cost> {
    if at == goal {
        return Some((0, 0));
    }
    edges
        .iter()
        .filter(|&&(from, _, _)| from == at)
        .filter_map(|&(_, next, fee)| {
            let bit = 1 << next;
            if visited & bit != 0 {
                return None;
            }
            let (tail, length) = enumerate(edges, next, goal, visited | bit)?;
            Some((fee + tail, 1 + length))
        })
        .min()
}

#[test]
fn signed_retrieval_matches_every_query_and_permission() {
    let tape = samples();
    for stop in 1..=STOP {
        for wide_fee in [0, 1, 2, 3] {
            let bank = acquire(&tape[..stop], wide_fee);
            for deadline in 0..=stop {
                for a in 0..stop {
                    for b in a + 1..=stop {
                        let expected: i64 = tape[a..b].iter().sum();
                        for mode in [Mode::Forward, Mode::SignedInside, Mode::SignedOutside] {
                            let mut arcs = Vec::new();
                            for r in &bank {
                                let authorized = match mode {
                                    Mode::SignedOutside => true,
                                    _ => (a..=b).contains(&r.from) && (a..=b).contains(&r.to),
                                };
                                if authorized && r.sealed <= deadline {
                                    arcs.push((r.from, r.to, r.fee));
                                    if !matches!(mode, Mode::Forward) {
                                        arcs.push((r.to, r.from, r.fee));
                                    }
                                }
                            }
                            assert_eq!(
                                retrieve(&bank, (a, b), deadline, mode),
                                enumerate(&arcs, a, b, 1 << a).map(|cost| Answer {
                                    cost,
                                    total: expected
                                })
                            );
                        }
                        if b <= deadline && !(a == 0 && b == STOP) {
                            let direct = retrieve(&bank, (a, b), deadline, Mode::Forward).unwrap();
                            assert_eq!(direct.cost.1, pieces(&DYADIC, a, b)[b - a]);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn signed_retrieval_charges_only_selected_sealed_reports() {
    let tape = samples();
    let expected = tape[QUERY.0..QUERY.1].iter().sum();
    for c in [0, 1, 2, 3] {
        let bank = acquire(&tape, c);
        let forward = retrieve(&bank, QUERY, STOP, Mode::Forward).unwrap();
        let signed = retrieve(&bank, QUERY, STOP, Mode::SignedOutside).unwrap();
        assert_eq!(
            forward,
            Answer {
                cost: (4, 4),
                total: expected
            }
        );
        assert_eq!(
            signed,
            Answer {
                cost: ((c + 2).min(4), if c <= 2 { 3 } else { 4 }),
                total: expected
            }
        );
        assert_eq!(
            retrieve(&bank, QUERY, STOP, Mode::SignedInside),
            Some(Answer {
                cost: forward.cost,
                total: expected
            })
        );
        let early = acquire(&tape[..STOP - 1], c);
        let early = retrieve(&early, QUERY, STOP - 1, Mode::SignedOutside);
        assert_eq!(
            early,
            Some(Answer {
                cost: forward.cost,
                total: expected
            })
        );
        assert_eq!(retrieve(&bank, QUERY, STOP - 1, Mode::SignedOutside), early);
        println!(
            "stop {STOP} c={c}: acquired={} forward={forward:?} signed={signed:?}; stop {} or no outside = 4 reads / fee 4",
            bank.len(),
            STOP - 1
        );
    }
}

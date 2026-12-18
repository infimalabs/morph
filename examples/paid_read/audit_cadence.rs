//! One audit per tick, with independent read authority and delivery deadlines.
use morph::{credit::serve, partition::Partition};
use std::collections::HashMap;

const DOMAINS: usize = 3;
type Limits = [usize; DOMAINS];
type Schedule<const N: usize> = [usize; N];

const LAG: Limits = [2, 1, 3];
const DEADLINE: Limits = [4, 5, 7];
const PERIODIC: Schedule<4> = [0, 1, 0, 2];
const IMPOSSIBLE: Limits = [2, 3, 12];
const SPARE_PERIOD: usize = 12;
const FEASIBLE_SHARES: [u64; DOMAINS] = [2, 3, 4];
const SPARE_SHARES: [u64; DOMAINS + 1] = [6, 10, 11, 12];

fn gaps(deadline: Limits, lag: Limits) -> Limits {
    std::array::from_fn(|i| deadline[i].saturating_sub(lag[i]))
}

fn entitlement<const N: usize, const K: usize>(ends: [u64; K]) -> Schedule<N> {
    let mut balances = [0; K];
    let shares = Partition::from_ends(&ends).unwrap();
    // Whole-unit credit arbitration: an optional last recipient leaves a slot idle.
    let schedule = std::array::from_fn(|_| serve(&mut balances, shares).unwrap());
    assert_eq!(balances, [0; K]); // repeat only a complete credit period
    schedule
}

// The independently known-clean opening is at tick 0. After each tick,
// age d means d last opportunities elapsed without another audit.
fn sustainable(limit: Limits) -> bool {
    fn visit(limit: Limits, age: Limits, seen: &mut HashMap<Limits, bool>) -> bool {
        if let Some(&on_path) = seen.get(&age) {
            return on_path;
        }
        seen.insert(age, true);
        for audited in 0..DOMAINS {
            let next = std::array::from_fn(|i| if i == audited { 0 } else { age[i] + 1 });
            if (0..DOMAINS).all(|i| next[i] < limit[i]) && visit(limit, next, seen) {
                return true;
            }
        }
        seen.insert(age, false);
        false
    }
    visit(limit, [0; DOMAINS], &mut HashMap::new())
}

#[derive(Clone, Copy)]
enum Fault {
    Persistent,
    HiddenOnAudit,
    DropReceipts,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Score {
    attempts: usize,
    delivered: usize,
    first_mismatch: Option<(usize, usize)>,
}

impl Score {
    fn on_time(&self, end: usize) -> bool {
        self.first_mismatch
            .is_some_and(|(_, arrival)| arrival <= end)
    }
}

fn observe(
    tape: &[usize],
    domain: usize,
    onset: usize,
    deadline: usize,
    lag: usize,
    fault: Fault,
) -> Score {
    let end = onset + deadline - 1;
    let mut score = Score::default();
    for tick in 1..=end {
        let port = tape[(tick - 1) % tape.len()];
        // The independently metered lamp is off. The suspect stream can
        // assert it is on, or suppress that lie exactly while inspected.
        let claimed_on =
            tick >= onset && (!matches!(fault, Fault::HiddenOnAudit) || port != domain);
        if tick < onset || port != domain {
            continue;
        }
        score.attempts += 1;
        if matches!(fault, Fault::DropReceipts) {
            continue;
        }
        let arrival = tick + lag;
        score.delivered += usize::from(arrival <= end);
        if claimed_on && score.first_mismatch.is_none() {
            score.first_mismatch = Some((tick, arrival));
        }
    }
    score
}

fn misses(tape: &[usize], deadline: Limits, lag: Limits) -> usize {
    (1..=tape.len())
        .flat_map(|onset| (0..DOMAINS).map(move |i| (onset, i)))
        .filter(|&(onset, i)| {
            !observe(tape, i, onset, deadline[i], lag[i], Fault::Persistent)
                .on_time(onset + deadline[i] - 1)
        })
        .count()
}

pub(super) fn run() {
    let max_gap = gaps(DEADLINE, LAG);
    let credit = entitlement::<4, _>(FEASIBLE_SHARES);
    let loose = entitlement::<SPARE_PERIOD, _>(SPARE_SHARES);
    println!("known-clean opening tick 0; one authorized audit per tick");
    println!("deadlines={DEADLINE:?} lags={LAG:?} max gaps={max_gap:?}");
    println!(
        "periodic {PERIODIC:?}: {} missed onset deadlines; feasible={}",
        misses(&PERIODIC, DEADLINE, LAG),
        sustainable(max_gap)
    );
    println!(
        "credit {credit:?}: {} missed onset deadlines",
        misses(&credit, DEADLINE, LAG)
    );
    let short = std::array::from_fn(|i| IMPOSSIBLE[i] + LAG[i]);
    println!(
        "credit {loose:?}: rates 11/12, {} missed onset deadlines; feasible for {IMPOSSIBLE:?}={}",
        misses(&loose, short, LAG),
        sustainable(IMPOSSIBLE)
    );
    let i = 2;
    let onset = 1;
    for (name, lag, fault) in [
        ("tight", LAG[i], Fault::Persistent),
        ("one tick late", LAG[i] + 1, Fault::Persistent),
        ("missing receipt", LAG[i], Fault::DropReceipts),
        ("silent when audited", LAG[i], Fault::HiddenOnAudit),
    ] {
        let score = observe(&PERIODIC, i, onset, DEADLINE[i], lag, fault);
        println!(
            "{name}: {score:?}; detected by deadline={}",
            score.on_time(DEADLINE[i])
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audit_cadence_checks_every_onset_and_inclusive_deadline() {
        assert_eq!(gaps(DEADLINE, LAG), [2, 4, 4]);
        for onset in 1..=PERIODIC.len() {
            for (i, &deadline) in DEADLINE.iter().enumerate() {
                // Direct arithmetic on the two explicitly listed periods.
                let audit = PERIODIC
                    .repeat(2)
                    .into_iter()
                    .zip(1..)
                    .find_map(|(port, at)| (at >= onset && port == i).then_some(at))
                    .unwrap();
                let end = onset + deadline - 1;
                for lag in [LAG[i], LAG[i] + 1] {
                    let score = observe(&PERIODIC, i, onset, deadline, lag, Fault::Persistent);
                    assert_eq!(score.first_mismatch, Some((audit, audit + lag)));
                    assert_eq!(score.on_time(end), audit + lag <= end);
                    if lag == LAG[i] {
                        assert!(score.on_time(end));
                    }
                }
            }
        }
        let tight = observe(&PERIODIC, 2, 1, DEADLINE[2], LAG[2], Fault::Persistent);
        let late = observe(&PERIODIC, 2, 1, DEADLINE[2], LAG[2] + 1, Fault::Persistent);
        assert_eq!(
            tight,
            Score {
                attempts: 1,
                delivered: 1,
                first_mismatch: Some((4, 7))
            }
        );
        assert_eq!(
            late,
            Score {
                attempts: 1,
                delivered: 0,
                first_mismatch: Some((4, 8))
            }
        );
    }

    #[test]
    fn audit_cadence_distinguishes_entitlement_from_reachability() {
        let max_gap = gaps(DEADLINE, LAG);
        assert!(sustainable(max_gap));
        assert!(!sustainable(IMPOSSIBLE));
        assert!(!sustainable([2, 4, 0]));
        let credit = entitlement::<4, _>(FEASIBLE_SHARES);
        assert_eq!(credit.iter().filter(|&&domain| domain == 0).count(), 2);
        assert_eq!(misses(&PERIODIC, DEADLINE, LAG), 0);
        assert!(misses(&credit, DEADLINE, LAG) > 0);
        let loose = entitlement::<SPARE_PERIOD, _>(SPARE_SHARES);
        for (i, gap) in IMPOSSIBLE.into_iter().enumerate() {
            assert_eq!(
                loose.iter().filter(|&&domain| domain == i).count(),
                loose.len() / gap
            );
        }
        assert!(misses(&loose, std::array::from_fn(|i| IMPOSSIBLE[i] + LAG[i]), LAG) > 0);
    }

    #[test]
    fn audit_cadence_requires_visible_faults_and_settled_receipts() {
        let quiet = observe(&PERIODIC, 2, 1, DEADLINE[2], LAG[2], Fault::HiddenOnAudit);
        let missing = observe(&PERIODIC, 2, 1, DEADLINE[2], LAG[2], Fault::DropReceipts);
        assert_eq!(
            quiet,
            Score {
                attempts: 1,
                delivered: 1,
                first_mismatch: None
            }
        );
        assert_eq!(
            missing,
            Score {
                attempts: 1,
                delivered: 0,
                first_mismatch: None
            }
        );
    }
}

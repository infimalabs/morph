//! Compare exact sharing with the ordinary independent shadow updates.
use super::{Cursor, LOOKS, SHADOWS, START, STATIONS, station};
use crate::{DAY, Did, Pool, Size, carried::cost};
use std::{hint::black_box, mem::size_of};

const WARM: u64 = 3;
const PRICE: u64 = 4;
const RELEASE: usize = DAY + 60;
const BANDS: usize = STATIONS.len();
type Receipts = [(u64, Did); SHADOWS];

fn command(pool: &Pool, spare: u64, jobs: u64, grant: u64) -> u64 {
    station(spare, pool.held, pool.waiting + jobs).min(grant)
}

fn settle(pool: &mut Pool, next: u64, now: usize, jobs: u64) -> Did {
    let mut did = Did::default();
    pool.minute(Size::Fixed(next), WARM, now as u64, jobs, &mut did);
    did
}

fn independent(
    cursor: &mut Cursor,
    jobs: u64,
    grant: u64,
    mut receipt: impl FnMut(usize, u64, Did),
) -> usize {
    let now = cursor.now;
    cursor.settle(|i, pool, candidate| {
        let next = command(pool, STATIONS[candidate], jobs, grant);
        let did = settle(pool, next, now, jobs);
        receipt(i, next, did);
        cost(did, PRICE.into())
    });
    SHADOWS
}

fn leaders(pools: &[&mut Pool; SHADOWS], commands: &[u64; SHADOWS]) -> [usize; SHADOWS] {
    std::array::from_fn(|i| {
        (0..i)
            .find(|&j| commands[i] == commands[j] && pools[i] == pools[j])
            .unwrap_or(i)
    })
}

fn shared(
    cursor: &mut Cursor,
    jobs: u64,
    grant: u64,
    mut receipt: impl FnMut(usize, u64, Did),
) -> usize {
    let now = cursor.now;
    let choices: [usize; LOOKS] = std::array::from_fn(|r| cursor.station(r, START));
    let mut parents = cursor.stations.iter_mut().chain(&mut cursor.selector.pools);
    let mut pools = std::array::from_fn(|_| parents.next().unwrap());
    let commands = std::array::from_fn(|i| {
        let station = if i < BANDS { i } else { choices[i - BANDS] };
        command(pools[i], STATIONS[station], jobs, grant)
    });
    // Compare only pre-transition states. An equal post-state does not imply
    // equal bills, even if the commands were also equal.
    let leaders = leaders(&pools, &commands);
    let mut charges = [Did::default(); SHADOWS];
    let mut evaluated = 0;
    for (i, (&leader, &next)) in leaders.iter().zip(&commands).enumerate() {
        let (earlier, here) = pools.split_at_mut(i);
        let pool = &mut *here[0];
        charges[i] = if leader == i {
            evaluated += 1;
            settle(pool, next, now, jobs)
        } else {
            // Warm-up is constant and the destination is already provisioned
            // for all possible cohorts; clone_from reuses its storage.
            pool.clone_from(earlier[leader]);
            charges[leader]
        };
        receipt(i, next, charges[i]);
    }
    for (total, &charge) in cursor.selector.totals.iter_mut().zip(&charges[BANDS..]) {
        *total += cost(charge, PRICE.into());
    }
    cursor.close::<true>(|i, _| cost(charges[i], PRICE.into()));
    evaluated
}

struct Workload<'a> {
    jobs: &'a [u64],
    grant: fn(usize) -> u64,
}

struct Proof {
    service: Did,
    minutes: usize,
    drain: usize,
    transitions: [usize; 2],
    split: bool,
}

impl Workload<'_> {
    fn prove(&self) -> Proof {
        let [mut base, mut duplicate] = std::array::from_fn(|_| Cursor::new(WARM));
        let [mut left, mut right] = std::array::from_fn(|_| Pool::with_warmup(WARM as usize));
        let mut transitions = [0; 2];
        let mut spares = [STATIONS[START]; 2];
        let mut service = Did::default();
        let mut drain = 0;
        let mut split = false;
        for now in 0.. {
            if now >= self.jobs.len() && left.waiting == 0 {
                break;
            }
            if (1..self.jobs.len()).contains(&now) {
                let t = now - 1;
                let jobs = self.jobs[t];
                let grant = (self.grant)(t);
                let mut expected = Receipts::default();
                transitions[0] += independent(&mut base, jobs, grant, |i, cmd, bill| {
                    expected[i] = (cmd, bill);
                });
                let actual = shared(&mut duplicate, jobs, grant, |i, cmd, bill| {
                    assert_eq!((cmd, bill), expected[i], "shadow {i}, minute {t}");
                });
                transitions[1] += actual;
                if t == RELEASE - 1 && grant == 3 {
                    assert_eq!(actual, 1, "the binding grant should align all shadows");
                }
                if t >= RELEASE && base.stations.windows(2).any(|p| p[0] != p[1]) {
                    split = true;
                }
                assert_eq!(base.stations, duplicate.stations, "station state at {t}");
                assert_eq!(
                    base.selector.pools, duplicate.selector.pools,
                    "rule state at {t}"
                );
                assert_eq!(
                    base.selector.totals, duplicate.selector.totals,
                    "rule totals at {t}"
                );
                let tick = base.now;
                assert_eq!(
                    base.prefix_at(tick),
                    duplicate.prefix_at(tick),
                    "station totals at {t}"
                );
                assert_eq!(
                    base.selector.rule, duplicate.selector.rule,
                    "lookback at {t}"
                );
                assert_eq!(
                    base.favoured_index(),
                    duplicate.favoured_index(),
                    "reserve at {t}"
                );
                if now >= DAY {
                    spares =
                        [base.favoured_index(), duplicate.favoured_index()].map(|i| STATIONS[i]);
                }
            }
            let jobs = self.jobs.get(now).copied().unwrap_or(0);
            let grant = (self.grant)(now);
            let a = command(&left, spares[0], jobs, grant);
            let b = command(&right, spares[1], jobs, grant);
            assert_eq!(a, b, "issued command at {now}");
            let bill = settle(&mut left, a, now, jobs);
            assert_eq!(
                bill,
                settle(&mut right, b, now, jobs),
                "service bill at {now}"
            );
            assert_eq!(left, right, "service state at {now}");
            if now >= DAY {
                service = service.then(bill);
            }
            drain += usize::from(now >= self.jobs.len());
        }
        Proof {
            service,
            minutes: self.jobs.len(),
            drain,
            transitions,
            split,
        }
    }

    fn timed(&self, grouped: bool) -> Option<u64> {
        let mut cursor = Cursor::new(WARM);
        let start = super::super::cpu_us()?;
        for (t, &jobs) in self.jobs[..self.jobs.len() - 1].iter().enumerate() {
            let grant = (self.grant)(t);
            if grouped {
                shared(&mut cursor, jobs, grant, |_, _, _| {});
            } else {
                independent(&mut cursor, jobs, grant, |_, _, _| {});
            }
            // The caller obtains a reserve as in the checked run; time no
            // service replays, receipt assertions, or terminal bookkeeping.
            if cursor.now >= DAY {
                black_box(cursor.favoured_index());
            }
        }
        black_box(&cursor);
        super::super::cpu_us()?.checked_sub(start)
    }
}

fn binding(t: usize) -> u64 {
    if t < RELEASE { 3 } else { u64::MAX }
}

fn fixture() -> Vec<u64> {
    (0..2 * DAY + 60)
        .map(|t| {
            if t < RELEASE {
                6 + (t % 5) as u64
            } else if t == 2 * DAY + 59 {
                900
            } else {
                [0, 20, 0, 0, 12][t % 5]
            }
        })
        .collect()
}

fn report(name: &str, workload: Workload<'_>, proof: Proof) {
    let Did {
        paid,
        waited,
        started,
        stopped,
        ..
    } = proof.service;
    println!(
        "{name}: {} offered minutes, {} drain; held worker-minutes {paid}, waiting job-minutes {waited}, starts {started}, stops {stopped}, bill {}",
        proof.minutes,
        proof.drain,
        cost(proof.service, PRICE.into()),
    );
    println!("  independent/shared transitions: {:?}", proof.transitions);
    let mut times = [[0; 2]; 8];
    for (i, result) in times.iter_mut().enumerate() {
        for arm in [i % 2, 1 - i % 2] {
            let Some(us) = workload.timed(arm == 1) else {
                println!("  process CPU unavailable");
                return;
            };
            result[arm] = us;
        }
    }
    let mut delta = times.map(|[base, grouped]| grouped as i128 - base as i128);
    delta.sort_unstable();
    println!("  paired CPU µs [independent, shared]: {times:?}");
    let median_twice = delta[3] + delta[4];
    let verdict = if median_twice < 0 {
        "shared used less CPU here"
    } else {
        "keep independent"
    };
    println!(
        "  paired shared-minus-independent median {:.1} µs ({} to {}); {verdict}",
        median_twice as f64 / 2.0,
        delta[0],
        delta[7]
    );
}

pub(crate) fn print(jobs: &[u64]) {
    let synthetic = fixture();
    let binding_case = Workload {
        jobs: &synthetic,
        grant: binding,
    };
    let proof = binding_case.prove();
    assert!(proof.split && proof.drain > 0);
    println!(
        "Exact reserve transition sharing; warm-up {WARM} minutes, move price {PRICE}, both arms drain."
    );
    let scratch = size_of::<(
        [usize; LOOKS],
        [&mut Pool; SHADOWS],
        [u64; SHADOWS],
        [usize; SHADOWS],
        [Did; SHADOWS],
    )>();
    println!(
        "Peak extra grouping buffers: {scratch} bytes of fixed scratch; no extra stored pool or history."
    );
    report("binding then released", binding_case, proof);
    let recording = Workload {
        jobs,
        grant: |_| u64::MAX,
    };
    let proof = recording.prove();
    report("Google recording", recording, proof);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sharing_checks_queue_and_warming_even_when_commands_and_headcounts_match() {
        let mut states: [Pool; SHADOWS] = std::array::from_fn(|_| Pool::with_warmup(WARM as usize));
        for pool in &mut states {
            pool.reseat(4, 6);
        }
        states[1].waiting = 5;
        states[2] = Pool::with_warmup(WARM as usize);
        settle(&mut states[2], 4, 0, 6);
        let mut iter = states.iter_mut();
        let pools = std::array::from_fn(|_| iter.next().unwrap());
        let leaders = leaders(&pools, &[4; SHADOWS]);
        assert_eq!(leaders[..4], [0, 1, 2, 0]);
    }

    #[test]
    fn sharing_keeps_first_station_and_shortest_lookback_on_ties() {
        let mut cursor = Cursor::new(WARM);
        for _ in 0..DAY + 1 {
            assert_eq!(shared(&mut cursor, 0, 3, |_, _, _| {}), 1);
        }
        assert_eq!(cursor.favoured_index(), 0);
        assert_eq!(cursor.lookback_index(), 0);
    }

    #[test]
    fn sharing_matches_service_through_grant_release_and_drain() {
        let proof = Workload {
            jobs: &fixture(),
            grant: binding,
        }
        .prove();
        assert!(proof.split && proof.drain > 0);
        assert!(proof.transitions[1] < proof.transitions[0]);
    }
}

//! Does timing a completed hash improve a decision made before the next burst?
#[path = "hash_cap/pool.rs"]
mod pool;

use super::plans::Rng;
use pool::{DEADLINE, Load, Meter, N, Observation, PILOT, burst, oracle};
use std::time::Duration;

const CAPS: [usize; 3] = [1, 2, 4];
const METERS: [Meter; 4] = [Meter::Off, Meter::Count, Meter::Sample, Meter::Full];
const TRAIN: usize = 3;
const TEST: usize = 5;

fn shuffle<T>(xs: &mut [T], rng: &mut Rng) {
    for i in (1..xs.len()).rev() {
        xs.swap(i, rng.below(i + 1));
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Decision {
    Cap(usize),
    NoneFits,
    Unknown,
}

#[derive(Clone, Copy)]
struct Example {
    elapsed_ms: u64,
    hash_ms: u64,
    label: Decision,
}

fn features(m: Meter, o: Observation) -> (u64, u64) {
    assert_eq!(o.completed, PILOT);
    let hashing = match m {
        Meter::Sample => o.hashing * 8,
        Meter::Full => o.hashing,
        _ => Duration::ZERO,
    };
    (o.elapsed.as_millis() as u64, hashing.as_millis() as u64)
}

fn predict(m: Meter, pilot: Observation, training: &[Example]) -> Decision {
    if m == Meter::Off {
        let choices = [
            Decision::Cap(1),
            Decision::Cap(2),
            Decision::Cap(4),
            Decision::NoneFits,
        ];
        return choices
            .into_iter()
            .rev()
            .max_by_key(|&c| training.iter().filter(|e| e.label == c).count())
            .unwrap();
    }
    let (e, h) = features(m, pilot);
    let mut best = u64::MAX;
    let mut choice = Decision::Unknown;
    for row in training {
        let d = e.abs_diff(row.elapsed_ms) + h.abs_diff(row.hash_ms);
        if d < best {
            best = d;
            choice = row.label;
        } else if d == best && row.label != choice {
            choice = Decision::Unknown;
        }
    }
    choice
}

#[derive(Default, Clone, Copy)]
struct Bill {
    correct: usize,
    attempted_late: usize,
    unserved: usize,
    refused_feasible: usize,
    unknown: usize,
    workers: Duration,
}

impl Bill {
    fn record(
        &mut self,
        choice: Decision,
        label: Decision,
        pilot: Observation,
        measured: &[Observation; 3],
    ) {
        self.correct += usize::from(choice == label);
        self.workers += pilot.elapsed + pilot.drain;
        if let Decision::Cap(cap) = choice {
            let o = measured[CAPS.iter().position(|&c| c == cap).unwrap()];
            self.workers += (o.elapsed + o.drain) * cap as u32;
            self.attempted_late += N - o.on_time;
        } else {
            self.refused_feasible += usize::from(matches!(label, Decision::Cap(_)));
            self.unknown += usize::from(choice == Decision::Unknown);
            self.unserved += N;
        }
    }
    fn add(&mut self, b: Self) {
        self.correct += b.correct;
        self.attempted_late += b.attempted_late;
        self.unserved += b.unserved;
        self.refused_feasible += b.refused_feasible;
        self.unknown += b.unknown;
        self.workers += b.workers;
    }
    fn wins(self, b: Self) -> bool {
        self.correct > b.correct
            && self.attempted_late <= b.attempted_late
            && self.refused_feasible <= b.refused_feasible
            && self.workers <= b.workers
    }
}

fn row(phase: &str, block: usize, load: Load, m: Meter, cap: usize, o: Observation) {
    println!(
        "{phase},{block},{load:?},{m:?},{cap},{},{},{},{},{},{},{},{:016x},{:?}",
        o.completed,
        o.elapsed.as_nanos(),
        o.on_time,
        o.completed - o.on_time,
        o.sampled,
        o.hashing.as_nanos(),
        o.drain.as_nanos(),
        o.digest,
        o.cpu_us
    );
}

pub(crate) fn print() {
    let table = warm_up();
    let mut training = METERS.map(|_| Vec::with_capacity(TRAIN * Load::ALL.len()));
    let mut totals = [Bill::default(); 4];
    let mut reversals = [0; 4];
    // A paired difference excludes macro variation in load or job count; it
    // does not eliminate jitter between sequential, randomly ordered arms.
    let mut deltas = METERS.map(|_| Vec::with_capacity(TEST * Load::ALL.len()));
    for block in 0..TRAIN + TEST {
        let mut rng = Rng(3701 + block as u64);
        let mut loads = Load::ALL;
        shuffle(&mut loads, &mut rng);
        let mut bills = [Bill::default(); 4];
        for load in loads {
            let rounds = load.rounds(rng.below(2));
            let expected = oracle(&table, rounds);
            let mut arms = [0, 1, 2, 3];
            shuffle(&mut arms, &mut rng);
            let mut pilots = [0i64; 4];
            for k in arms {
                let m = METERS[k];
                let pilot = burst(load, rounds, m, 1, &expected[..PILOT], false);
                row("pilot", block, load, m, 1, pilot);
                pilots[k] = pilot.elapsed.as_nanos() as i64;
                let choice = if block >= TRAIN {
                    predict(m, pilot, &training[k])
                } else {
                    Decision::Unknown
                };
                let mut order = [0, 1, 2];
                shuffle(&mut order, &mut rng);
                let mut measured = [Observation::default(); 3];
                for i in order {
                    measured[i] = burst(load, rounds, m, CAPS[i], &expected, false);
                    row("burst", block, load, m, CAPS[i], measured[i]);
                }
                let label = CAPS
                    .into_iter()
                    .zip(measured)
                    .find(|(_, o)| o.on_time == N)
                    .map_or(Decision::NoneFits, |(cap, _)| Decision::Cap(cap));
                if block < TRAIN {
                    let (elapsed_ms, hash_ms) = features(m, pilot);
                    training[k].push(Example {
                        elapsed_ms,
                        hash_ms,
                        label,
                    });
                } else {
                    bills[k].record(choice, label, pilot, &measured);
                    println!(
                        "decision,{block},{load:?},{m:?},rounds={rounds},requested={choice:?},least-feasible-in-matched-replays={label:?}"
                    );
                }
            }
            if block >= TRAIN {
                for k in 0..4 {
                    deltas[k].push(pilots[k] - pilots[0]);
                }
            }
        }
        if block >= TRAIN {
            for k in 0..4 {
                totals[k].add(bills[k]);
                reversals[k] += usize::from(bills[k].correct < bills[1].correct);
            }
        }
    }
    print_totals(totals, reversals, &mut deltas);
}

fn warm_up() -> Vec<u8> {
    println!(
        "Hash-cap: 3 calibration blocks, 5 held out, 6 planted loads, caps 1/2/4. Before results: least cap returning all {N} IDs within {} ms, else none. All jobs released together; no tick pacing. Fresh cap-1 pilot of {PILOT} jobs before each decision.",
        DEADLINE.as_millis()
    );
    println!(
        "Off uses the most frequent calibration choice (ties smallest cap, then none); Count uses elapsed at fixed completions. Sample/Full also use sum of completed job-hash wall durations (every eighth ID x8 / every ID). Nearest calibration rows by L1 distance in whole ms, disagreement among ties = abstain. No cause, future cap timing or OS CPU in features."
    );
    println!(
        "Keep extra timing only for more correct held-out choices than Count with no more attempted-late jobs, feasible refusals or reserved worker-ns including pilot, and no block with fewer correct choices. Otherwise report only. Unmeasured jobs are not zero-duration hashes."
    );
    println!(
        "Elapsed: submission before any queue/start hold through receipt of final result, includes spawn, 64 KiB table builds, lock waits and client delivery. Drain: final receipt through joins. Hash timer surrounds one job's repeated 4 KiB hashes after admission to lock; excludes queue/build, result send and joins; includes descheduling. Process CPU us across burst+drain if available, independent diagnostic only."
    );
    println!(
        "Hash and Contended have identical cap-1 mechanism: same private-vs-shared lock when alone, different scalability. Start and Queue both hold 3ms outside hash; TooLate holds 10ms. Labels are scorer-only. All rows checked by ID/count/hash against serial. Run alone: elapsed values are host measurements, not repeatable assertions."
    );
    let table = pool::table();
    let warm = burst(
        Load::Light,
        2,
        Meter::Full,
        2,
        &oracle(&table, 2)[..PILOT],
        true,
    );
    println!(
        "Unscored warm-up/retirement: {} IDs, {:016x}, timed {} including one from retired worker",
        warm.completed, warm.digest, warm.sampled
    );
    println!(
        "phase,block,load,meter,cap,completed,submit_to_last_ns,on_time,late_or_pending_at_deadline,timed_calls,sum_hash_ns,drain_ns,xor_digest,process_cpu_us"
    );
    table
}

fn print_totals(totals: [Bill; 4], reversals: [usize; 4], deltas: &mut [Vec<i64>; 4]) {
    for k in 0..4 {
        let b = totals[k];
        let d = &mut deltas[k];
        d.sort_unstable();
        println!(
            "{:?}: exact {}/{}, attempted-late jobs {}, unserved jobs {}, feasible refusals {}, abstained batches {}, reserved worker-us {}, blocks with fewer correct than Count {}; paired pilot elapsed delta vs Off ns min/upper-median/max {}/{}/{}",
            METERS[k],
            b.correct,
            TEST * Load::ALL.len(),
            b.attempted_late,
            b.unserved,
            b.refused_feasible,
            b.unknown,
            b.workers.as_micros(),
            reversals[k],
            d[0],
            d[d.len() / 2],
            d[d.len() - 1]
        );
        if k >= 2 {
            println!(
                "{:?} vs Count: {}",
                METERS[k],
                if b.wins(totals[1]) && reversals[k] == 0 {
                    "earns a cap decision on this run only"
                } else {
                    "report only; no net decision gain established"
                }
            );
        }
    }
}

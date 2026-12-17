use super::{N, Offset, rattle, shuffle, splitmix};

const WINDOW: usize = 24;
const STEP: usize = 4;
const LENGTH: usize = 64;
const ARMS: [&str; 3] = [
    "pair energy",
    "three-tick correlation",
    "correlation + reversals",
];

// Scorer-only. Same prefix, suffix, and multiset of paired observations.
fn episode(seed: u64) -> (usize, [Offset; N], [Offset; N]) {
    let onset = 48 + (splitmix(seed ^ 3) % 96) as usize;
    let mut null = rattle(seed);
    shuffle(&mut null, seed);
    let mut ordered = null;
    let burst = &mut ordered[onset..onset + LENGTH];
    burst.copy_from_slice(&rattle(seed ^ 1)[..LENGTH]);
    null[onset..onset + LENGTH].copy_from_slice(burst);
    shuffle(&mut null[onset..onset + LENGTH], seed ^ 2);
    (onset, ordered, null)
}

// The action at `end` can affect only the next epoch; no onset or label here.
fn windows(tape: &[Offset; N]) -> impl Iterator<Item = (usize, [i32; 3])> + '_ {
    tape.windows(WINDOW)
        .step_by(STEP)
        .enumerate()
        .map(|(k, w)| {
            let energy = w.iter().map(|&(a, b)| i32::from(a * a + b * b)).sum();
            let lag = w
                .iter()
                .zip(&w[3..])
                .map(|(&(a, _), &(_, b))| i32::from(-a * b))
                .sum();
            let flips = w.windows(2).filter(|p| p[0].0 != p[1].0).count() as i32;
            (k * STEP + WINDOW, [energy, lag, lag + flips])
        })
}

fn alarms(tape: &[Offset; N], thresholds: [i32; 3]) -> [Option<usize>; 3] {
    let mut first = [None; 3];
    for (end, scores) in windows(tape) {
        for i in 0..3 {
            if first[i].is_none() && scores[i] > thresholds[i] {
                first[i] = Some(end);
            }
        }
    }
    first
}

#[test]
fn blinded_rattle_twin_at_equal_capture_cost() {
    // Budget: zero first crossings on 128 separate training nulls. Fixed strict
    // comparison handles ties without randomizing or revisiting test thresholds.
    let mut threshold = [i32::MIN; 3];
    for trial in 0..128 {
        let (_, _, null) = episode(4 * trial);
        for (_, score) in windows(&null) {
            for i in 0..3 {
                threshold[i] = threshold[i].max(score[i]);
            }
        }
    }
    for block in [256usize..384, 384..512] {
        let mut stats = [[0usize; 6]; 3]; // hit, delay, early, late, silent, null alarm
        for trial in block.clone() {
            let (onset, ordered, null) = episode(4 * trial as u64);
            assert_eq!(&ordered[..onset], &null[..onset]);
            let mut a = ordered[onset..onset + LENGTH].to_vec();
            let mut b = null[onset..onset + LENGTH].to_vec();
            a.sort_unstable();
            b.sort_unstable();
            assert_eq!(a, b);
            let first = alarms(&ordered, threshold);
            let twin = alarms(&null, threshold);
            for i in 0..3 {
                if let Some(t) = first[i].filter(|&t| t <= onset) {
                    assert_eq!(twin[i], Some(t));
                }
                let s = &mut stats[i];
                match first[i] {
                    Some(t) if t <= onset => s[2] += 1,
                    Some(t) if t < onset + LENGTH => {
                        s[0] += 1;
                        s[1] += t - onset;
                    }
                    Some(_) => s[3] += 1,
                    None => s[4] += 1,
                }
                s[5] += usize::from(twin[i].is_some());
            }
        }
        for (name, [hit, delay, early, late, silent, false_alarm]) in ARMS.into_iter().zip(stats) {
            assert_eq!(hit + early + late + silent, block.len());
            let regret = delay + LENGTH * (early + late + silent + false_alarm);
            println!(
                "{block:?} {name}: timely={hit} delay-sum={delay} early={early} late={late} silent={silent} null={false_alarm} paired regret={regret}; thresholds={threshold:?}, {N} pair reads/episode, {} windows",
                (N - WINDOW) / STEP + 1
            );
        }
        assert_eq!(stats[0], [0, 0, 0, 0, block.len(), 0]); // both tapes have constant energy
        assert!(stats[1][0] > block.len() / 2); // paid lag actually exposes order
    }
}

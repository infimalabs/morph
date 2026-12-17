use super::{DURATION, Local, Null, P, Panel, Rise, SPAN, START, Stagger, T, rate_baseline};

const METHODS: [&str; 3] = ["aligned sum", "any local", "shuffled epochs"];
const FIRST: usize = START + SPAN;
const SHUFFLE: [usize; P] = [0, 12, 3, 18, 6, 21, 9, 15];
const COMPLETE: [Option<usize>; P] = [Some(0); P];
const DEGRADED: [Option<usize>; P] = [
    None,
    Some(0),
    Some(2),
    Some(4),
    Some(0),
    Some(2),
    Some(4),
    None,
];
const CALIBRATION: usize = 32;
const FALSE_BUDGET: usize = 2;

type Tape = [[i32; T]; P];

pub(super) fn residuals(panel: &Panel) -> Tape {
    std::array::from_fn(|p| {
        std::array::from_fn(|t| panel.samples[p][t].rate - 8 * rate_baseline(t, p))
    })
}

fn scores(tape: &Tape, delay: [Option<usize>; P]) -> [[f64; 3]; T] {
    std::array::from_fn(|now| {
        let (mut sum, mut width, mut local, mut shuffled, mut shuffled_width) =
            (0, 0, 0.0_f64, 0, 0);
        for (p, site) in tape.iter().enumerate() {
            let Some(wait) = delay[p] else { continue };
            // One dispatch tick plus transport time. Missing is not zero;
            // some source epochs in this span simply have no report yet.
            let end = now.saturating_sub(wait);
            let start = now.saturating_sub(SPAN);
            let measured = &site[start.min(end)..end];
            let value = measured.iter().sum::<i32>();
            if !measured.is_empty() {
                local = local.max(f64::from(value.abs()) / (measured.len() as f64).sqrt());
            }
            sum += value;
            width += measured.len();
            // Destroy same-epoch alignment without looking ahead. This is a
            // negative control, not a detector given fresh replacement reads.
            let old_now = now.saturating_sub(SHUFFLE[p]);
            let old_end = old_now.saturating_sub(wait);
            let old_start = old_now.saturating_sub(SPAN).min(old_end);
            shuffled += site[old_start..old_end].iter().sum::<i32>();
            shuffled_width += old_end - old_start;
        }
        [
            f64::from(sum.abs()) / (width.max(1) as f64).sqrt(),
            local,
            f64::from(shuffled.abs()) / (shuffled_width.max(1) as f64).sqrt(),
        ]
    })
}

fn alarm(scores: &[[f64; 3]; T], threshold: [f64; 3]) -> [Option<usize>; 3] {
    std::array::from_fn(|i| (FIRST..T).find(|&t| scores[t][i] > threshold[i]))
}

fn calibrate(delay: [Option<usize>; P]) -> [f64; 3] {
    let mut maxima = [[0.0_f64; CALIBRATION]; 3];
    let [aligned, local, shuffled] = &mut maxima;
    let trials = aligned.iter_mut().zip(local).zip(shuffled);
    for (seed, ((aligned, local), shuffled)) in trials.enumerate() {
        let mut trial = [aligned, local, shuffled];
        let tape = residuals(&Panel::new(seed, Null));
        for row in &scores(&tape, delay)[FIRST..] {
            for (maximum, &value) in trial.iter_mut().zip(row) {
                **maximum = maximum.max(value);
            }
        }
    }
    maxima.map(|mut max_by_trial| {
        max_by_trial.sort_unstable_by(f64::total_cmp);
        max_by_trial[CALIBRATION - FALSE_BUDGET - 1]
    })
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
struct Counts {
    alerts: usize,
    timely: usize,
    early: usize,
    delay: usize,
}

impl Counts {
    fn record(&mut self, found: Option<usize>, onset: usize) {
        if let Some(t) = found {
            self.alerts += 1;
            if t < onset {
                self.early += 1;
            } else if t < onset + DURATION {
                self.timely += 1;
                self.delay += t - onset;
            }
        }
    }
}

#[test]
fn matched_shared_change_alarms() {
    for (link, delay) in [("complete", COMPLETE), ("degraded", DEGRADED)] {
        let threshold = calibrate(delay);
        let mut training_alerts = [0; 3];
        for seed in 0..CALIBRATION {
            let quiet = residuals(&Panel::new(seed, Null));
            let first = alarm(&scores(&quiet, delay), threshold);
            for (count, at) in training_alerts.iter_mut().zip(first) {
                *count += usize::from(at.is_some());
            }
        }
        assert!(training_alerts.iter().all(|&n| n <= FALSE_BUDGET));
        println!("{link} thresholds={threshold:?}, quiet calibration alerts={training_alerts:?}");
        for block in [256..384, 384..512] {
            let mut all = [[[Counts::default(); 3]; 5]; 2];
            for seed in block.clone() {
                let quiet = Panel::new(seed, Null);
                let onset = quiet.onset;
                let half = usize::from(onset >= 64);
                let quiet = residuals(&quiet);
                let rise = residuals(&Panel::new(seed, Rise));
                let mut biased = quiet;
                for site in &mut biased {
                    for x in &mut site[onset..onset + DURATION] {
                        *x += 1; // The collector adds 1/8 job; no pool changed.
                    }
                }
                assert_eq!(rise, biased);
                for (counts, tape) in all[half].iter_mut().zip([
                    quiet,
                    residuals(&Panel::new(seed, Local)),
                    residuals(&Panel::new(seed, Stagger)),
                    rise,
                    biased,
                ]) {
                    for (count, at) in counts
                        .iter_mut()
                        .zip(alarm(&scores(&tape, delay), threshold))
                    {
                        count.record(at, onset);
                    }
                }
            }
            for (half, worlds) in all.into_iter().enumerate() {
                assert_eq!(worlds[3], worlds[4]);
                println!("{link}, noise block {block:?}, onset half {half}: 64 panels per case");
                println!(
                    "Each comparator pays {} captures/case; delivered {} per trial before cutoff.",
                    P * T * 64,
                    delay
                        .into_iter()
                        .flatten()
                        .map(|d| T - 1 - d)
                        .sum::<usize>()
                );
                for (label, counts) in [
                    "quiet",
                    "local",
                    "stagger",
                    "shared rise",
                    "biased collector",
                ]
                .into_iter()
                .zip(worlds)
                {
                    for (name, count) in METHODS.into_iter().zip(counts) {
                        let Counts {
                            alerts,
                            timely,
                            early,
                            delay,
                        } = count;
                        let mean_delay = (timely > 0).then(|| delay as f64 / timely as f64);
                        println!(
                            "{label:16} {name:15} alerts={alerts:2} timely={timely:2} early={early:2} mean delay={mean_delay:.2?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn matched_shared_change_alarms_wait_for_reports() {
    let mut tape = [[0; T]; P];
    let t = 41;
    tape[0][t] = 99; // Lost.
    tape[2][t] = 9; // Two extra ticks in transit (first seen at t+3).
    tape[3][t + 1] = 7; // Cannot leak into the earlier decision.
    let values = scores(&tape, DEGRADED);
    assert!(values[..t + 3].iter().flatten().all(|&x| x == 0.0));
    assert!(values[t + 3][0] > 0.0 && values[t + 3][1] > 0.0);
    assert_eq!(values[t + 3][2], 0.0);
    assert!(values[t + 6][2] > 0.0);
    assert!(values[t + SPAN + 2][..2].iter().all(|&x| x == 0.0));
}

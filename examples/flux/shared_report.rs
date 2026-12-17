//! Calibrate on quiet panels; score later panels without access to event labels.
use super::*;

const SEEDS: usize = 32;
const TRIALS: usize = SEEDS * P;
const ALLOWED: usize = 2;

fn thresholds() -> [i32; N] {
    let mut maxima = [[0; SEEDS]; N];
    for trial in 0..SEEDS {
        let panel = Panel::new(trial * P, Null);
        for scores in &panel.score[START..] {
            for (m, peaks) in maxima.iter_mut().enumerate() {
                peaks[trial] = peaks[trial].max(scores[m]);
            }
        }
    }
    maxima.map(|mut peaks| {
        peaks.sort_unstable();
        peaks[SEEDS - ALLOWED - 1]
    })
}

#[derive(Default, Copy, Clone)]
struct Row {
    hit: usize,
    delay: usize,
    early: usize,
    late: usize,
    notices: usize,
    changed: u64,
    effective: usize,
    first_response: usize,
    bill: Bill,
    first_example: Option<(usize, usize, usize)>, // trial, notice tick, first changed head tick
}

fn first_difference(a: &Panel, b: &Panel, m: usize) -> Option<usize> {
    a.score.iter().zip(&b.score).position(|(x, y)| x[m] != y[m])
}

fn witness() {
    let rise = Panel::new(TRIALS, Rise);
    let stagger = Panel::new(TRIALS, Stagger);
    let pulse = Panel::new(TRIALS, Pulse);
    let quiet = Panel::new(TRIALS, Null);
    let identical = rise.samples[0] == stagger.samples[0];
    println!(
        "Matched first panel: identical focal rate, jobs, start delay, reserve and workers rise/stagger: {identical}; pooled rate first differs at {:?}. Pulse/quiet: pooled rate {:?}, whole-arrival window {:?}, fifth-setting window {:?}; cut bills {} vs {}.",
        first_difference(&rise, &stagger, 1),
        first_difference(&pulse, &quiet, 1),
        first_difference(&pulse, &quiet, 3),
        first_difference(&pulse, &quiet, 9),
        pulse.cut.total(),
        quiet.cut.total()
    );
    // Exact one-tick contrast, separate from the noise calibration. Every site
    // starts with zero carry and a healthy steady pool; ±1/8 causes no whole job.
    let mut independent = 0;
    let mut aligned = 0;
    let outcomes = 1usize << P;
    for signs in 0..outcomes {
        let sum = 2 * signs.count_ones() as i32 - P as i32;
        independent += usize::from(sum.unsigned_abs() as usize == P);
        let common = if signs & 1 == 0 {
            P as i32
        } else {
            -(P as i32)
        };
        aligned += usize::from(common.unsigned_abs() as usize == P);
    }
    println!(
        "One passive tick, ±1/8 job at each of {P} sites, equally likely signs at each site in both worlds: local whole-job changes 0. All signs agree: {independent}/{outcomes} independent vs {aligned}/{outcomes} aligned. Cut: 0 reads, no observation; meter: {P} checked holds, signed sum retained, no notice and no change to service."
    );
}

pub(crate) fn print() {
    let limits = thresholds();
    print_setup(limits);
    let mut worst = [0; N];
    for world in WORLDS {
        let mut rows = [Row::default(); N];
        let mut cut = Bill::default();
        let mut hold = Bill::default();
        let mut local = Bill::default();
        let mut offered = 0;
        for trial in 0..TRIALS {
            let panel = Panel::new(TRIALS + trial, world);
            cut.add(panel.cut);
            offered += panel.offered;
            hold.add(panel.replay(Policy::Hold).bill);
            local.add(panel.replay(Policy::Carry).bill);
            // Several meters can ring on the same tick. The host receives the
            // same request then; simulate that intervention once, not per meter.
            let mut cache = [None; T];
            for (m, row) in rows.iter_mut().enumerate() {
                let alarm = (START..T).find(|&t| panel.score[t][m] > limits[m]);
                let Some(t) = alarm else {
                    row.bill.add(panel.cut);
                    continue;
                };
                row.notices += 1;
                if world.shared() {
                    if t < panel.onset {
                        row.early += 1;
                    } else if t >= panel.onset + DURATION {
                        row.late += 1;
                    } else {
                        row.hit += 1;
                        row.delay += t - panel.onset;
                    }
                }
                let effect = cache[t].get_or_insert_with(|| panel.replay(Policy::Alarm(t)));
                row.bill.add(effect.bill);
                row.changed += effect.changed;
                if let Some(first) = effect.first {
                    row.effective += 1;
                    row.first_response += first - t;
                    row.first_example.get_or_insert((trial, t, first));
                }
            }
        }
        if world.shared() || world == StaggerSlow {
            let r = rows[READY_GAP];
            println!(
                "{world:?} readiness: {} timely, {} notices, first effective intervention (trial, notice, head tick) {:?}.",
                r.hit, r.notices, r.first_example
            );
        }
        println!(
            "{world:?}: offered {offered}; paid/wait/moves/unserved: cut {}/{}/{}/{}, hold16 {}/{}/{}/{}, local-carry {}/{}/{}/{} ({} local reads; no remote reports).",
            cut.paid,
            cut.wait,
            cut.moves,
            cut.left,
            hold.paid,
            hold.wait,
            hold.moves,
            hold.left,
            local.paid,
            local.wait,
            local.moves,
            local.left,
            TRIALS * T * P
        );
        print_meter_rows(world, cut, &rows, &mut worst);
    }
    println!(
        "Worst excess missed shared trials or false null trials vs best listed meter in each case (out of {TRIALS}): {worst:?}. A negative attention numerator means acting loses even with free reads. Detection is scored apart from service; information has no assigned intrinsic value in the service bill."
    );
    super::transport::print(limits[READY_GAP], TRIALS);
}

fn print_setup(limits: [i32; N]) {
    println!(
        "Eight 32-worker grants, 128 ticks; measured rate in eighths, integer jobs and workers. {TRIALS} held-out panels ({SEEDS} noise backgrounds x {P} onset rotations); {SEEDS} separate quiet panels for calibration, at most {ALLOWED} alarming trials per meter. Caller settings 0. No live clock."
    );
    println!(
        "First alarm only, after tick 24 or later; hit = during the 16-tick common window. Rises too early or too late are not hits. No onset supplied to the detector. False trials = any alarm on a non-shared world."
    );
    println!(
        "Meters {:?}, strict thresholds {:?}. Rate innovations vs the known seasonal mean; ready vs nominal 3-tick start; L1..5 vs last command at each level of the SAME stack. All pool signed innovations before taking absolute value over eight ticks.",
        METERS, limits
    );
    println!(
        "Cut: no extra reads, telemetry, notice or intervention. Meter: site reads and reports every tick; plant identical to cut. Notify: same plant plus one dispatch message per alarm. Act: next 16 ticks raise each pool's minimum by one within grant. One setup per episode that changes headcount vs cut, not per worker. No final drain; unserved work is reported."
    );
    witness();
}

fn print_meter_rows(world: World, cut: Bill, rows: &[Row; N], worst: &mut [usize; N]) {
    println!(
        "meter | hit miss early late false / delay-sum | reads telemetry notices setups / changed-site-ticks first-action-lag-sum | act paid wait moves unserved | cut-minus-act | max attention numerator/reads after one unit per notice and setup (telemetry free)"
    );
    let errors = rows.map(|r| {
        if world.shared() {
            TRIALS - r.hit
        } else {
            r.notices
        }
    });
    let best = *errors.iter().min().unwrap();
    for (m, r) in rows.iter().enumerate() {
        let reads = TRIALS * T * if m == 0 { 1 } else { P };
        let saved = cut.total() - r.bill.total();
        let miss = if world.shared() { TRIALS - r.hit } else { 0 };
        let false_alarm = if world.shared() { 0 } else { r.notices };
        worst[m] = worst[m].max(errors[m] - best);
        println!(
            "{} | {} {miss} {} {} {false_alarm} / {} | {reads} {reads} {} {} / {} {} | {} {} {} {} | {saved:+} | {:+}/{reads}",
            METERS[m],
            r.hit,
            r.early,
            r.late,
            r.delay,
            r.notices,
            r.effective,
            r.changed,
            r.first_response,
            r.bill.paid,
            r.bill.wait,
            r.bill.moves,
            r.bill.left,
            saved - r.notices as i64 - r.effective as i64
        );
    }
}

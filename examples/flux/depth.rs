//! A governor limits its child's step from the last change the child could not finish.

use super::paced::{Arm, DEPTH, GRANT, HELD, targets};
use super::throttle::STATIONS;
use crate::{DAY, LEAST, MOST, MOVES, WARM, Week};

type Stack = [Arm; DEPTH + 1];

fn tick(arms: &mut Stack, warm: u64, t: usize, arrival: u64, target: u64) {
    let mut shallower = None;
    for (d, arm) in arms.iter_mut().enumerate() {
        arm.govern(d, target);
        let head = arm.serve(d, t, arrival, warm);
        arm.different += usize::from(shallower.is_some_and(|other| other != head));
        shallower = Some(head);
    }
}

fn drain(arms: &mut Stack, end: usize, warm: u64) {
    for (d, arm) in arms.iter_mut().enumerate() {
        while arm.plant.waiting != 0 {
            arm.serve(d, end + arm.drain, 0, warm);
            arm.drain += 1;
        }
    }
}

fn run(week: &Week, moving: u64) -> Stack {
    let mut arms = std::array::from_fn(|_| Arm::new(week.warm));
    for (t, (&arrival, target)) in week.jobs.iter().zip(targets(week, moving)).enumerate() {
        tick(&mut arms, week.warm, t, arrival, target);
    }
    drain(&mut arms, week.jobs.len(), week.warm);
    arms
}

// The actuator still receives integer jobs. Rounding the *measurement* is the
// intervention; it never changes the offered work. Over each cycle both sums agree.
fn resolution(name: &str, offset: impl Fn(usize) -> i64) {
    let len = 7 * DAY;
    let coarse = vec![HELD; len];
    let mut remainder = 0;
    let actual: Vec<u64> = (0..len)
        .map(|t| {
            remainder += (16 * HELD as i64 + offset(t)) as u64;
            let jobs = remainder / 16;
            remainder %= 16;
            jobs
        })
        .collect();
    assert_eq!(actual.iter().sum::<u64>(), HELD * len as u64);
    println!(
        "Resolution {name}: same {} whole jobs for both sensors; {} input minutes differ from rounded forecast 20. Exact sums sixteenths before rounding, coarse rounds each minute first. Only the five station references use the sensor; both plants see their real queues.",
        HELD * len as u64,
        actual.iter().filter(|&&n| n != HELD).count()
    );
    println!(
        "warm move depth | requests and headcounts differing across sensors | service exact rounded | fee-one exact rounded | marginal fee-one exact rounded | headcounts differing from depth below, exact rounded | level up/down events exact / rounded (head to top)"
    );
    let mut wins = [[0; 2]; DEPTH + 1];
    for warm in WARM {
        let exact = Week::new(warm, &actual, &[]);
        let rounded = Week::new(warm, &coarse, &[]);
        for moving in MOVES {
            let mut fine = std::array::from_fn(|_| Arm::new(warm));
            let mut rough = std::array::from_fn(|_| Arm::new(warm));
            let mut discord = [0; DEPTH + 1];
            let mut requests_differ = 0;
            let readings = targets(&exact, moving).zip(targets(&rounded, moving));
            for (t, (&arriving, (a, b))) in actual.iter().zip(readings).enumerate() {
                requests_differ += usize::from(a != b);
                tick(&mut fine, warm, t, arriving, a);
                tick(&mut rough, warm, t, arriving, b);
                for (d, count) in discord.iter_mut().enumerate() {
                    *count += usize::from(fine[d].plant.held != rough[d].plant.held);
                }
            }
            drain(&mut fine, len, warm);
            drain(&mut rough, len, warm);
            for d in 0..=DEPTH {
                let prev = d.saturating_sub(1);
                let (a, b) = (fine[d].bill(moving, 1), rough[d].bill(moving, 1));
                let marginal = [
                    a - fine[prev].bill(moving, 1),
                    b - rough[prev].bill(moving, 1),
                ];
                for (count, delta) in wins[d].iter_mut().zip(marginal) {
                    *count += usize::from(delta < 0);
                }
                print!(
                    "{name} {warm} {moving} {d} | {} {} | {} {} | {a} {b} | {:+} {:+} | {} {}",
                    if d >= 2 { requests_differ } else { 0 },
                    discord[d],
                    fine[d].bill(moving, 0),
                    rough[d].bill(moving, 0),
                    marginal[0],
                    marginal[1],
                    fine[d].different,
                    rough[d].different
                );
                for arm in [&fine[d], &rough[d]] {
                    print!(" |");
                    for [up, down] in arm.changes {
                        print!(" {up}/{down}");
                    }
                }
                println!();
            }
        }
    }
    for (d, w) in wins.iter().enumerate().skip(4) {
        println!(
            "{name} {} to {d}: lower bill including fees in {}/16 exact and {}/16 rounded cases",
            d - 1,
            w[0],
            w[1]
        );
    }
}

pub(crate) fn print(recorded: &[u64]) {
    println!(
        "When does limiting a change to a limit help? 0 hold 20 workers; 1 size within band (+15 spare); 2 move the spare target on last minute's station bills; 3 limit its step; 4 limit the change in that step allowance; 5 limit the change of the fourth setting. Every governor requests max(1, last unfilled change below). Initial upper allowances 1; no future samples."
    );
    println!(
        "All start empty; cap 256; serve the same jobs through drain; upper settings held after last input, no forced teardown. Service = worker-minutes + waiting job-minutes + move price*(starts+stops). Fee 1 adds one per alteration at levels 2 and higher, not per evaluation. No caller settings or wall clock."
    );
    println!(
        "shape warm move depth | paid waited starts stops drain | service vs-hold delta | with-fee vs-hold delta | different-headcount-input-ticks top-grant-bound-ticks | up/down events (head, reserve, step, change-of-step, change-of-change)"
    );
    let mut jobs = Vec::with_capacity(7 * DAY);
    // Pairs of adjacent depths. Separate service and control-priced win/tie/loss counts.
    let mut tally = [[[0usize; 3]; 2]; DEPTH + 1];
    for shape in ["flat", "step-up", "square-30", "recorded"] {
        let jobs: &[u64] = if shape == "recorded" {
            recorded
        } else {
            jobs.clear();
            jobs.extend((0..7 * DAY).map(|t| match shape {
                "flat" => 20,
                "step-up" if t < 7 * DAY / 2 => 8,
                "step-up" => 32,
                _ if t % 30 < 15 => 8,
                _ => 32,
            }));
            &jobs
        };
        for warm in WARM {
            let week = Week::new(warm, jobs, &[]);
            // All fixed paths are already simulated by Week. One pass per band
            // supplies the four tariffs; none can ask for more than our grant.
            let held: [_; (MOST - LEAST + 1) as usize] = std::array::from_fn(|i| {
                week.line(LEAST + i as u64)
                    .iter()
                    .fold((0u128, 0u128), |(base, moves), m| {
                        assert!(m.size <= GRANT);
                        (
                            base + u128::from(m.size) + u128::from(m.waiting),
                            moves + u128::from(m.moved),
                        )
                    })
            });
            for moving in MOVES {
                let fixed_bill = |spare: u64| {
                    let (base, moves) = held[(spare - LEAST) as usize];
                    base + u128::from(moving) * moves
                };
                let five = STATIONS.into_iter().min_by_key(|&s| fixed_bill(s)).unwrap();
                let fine = (LEAST..=MOST).min_by_key(|&s| fixed_bill(s)).unwrap();
                println!(
                    "held menu {shape} {warm} {moving}: five {five} bill {}, all {fine} bill {}, saving {}",
                    fixed_bill(five),
                    fixed_bill(fine),
                    fixed_bill(five) - fixed_bill(fine)
                );
                let arms = run(&week, moving);
                for (d, a) in arms.iter().enumerate() {
                    let s = a.service;
                    print!(
                        "{shape} {warm} {moving} {d} | {} {} {} {} {}",
                        s.paid, s.waited, s.started, s.stopped, a.drain
                    );
                    for fee in 0..=1 {
                        let bill = a.bill(moving, fee);
                        let delta = bill - arms[d.saturating_sub(1)].bill(moving, fee);
                        print!(" | {bill} {:+} {delta:+}", bill - arms[0].bill(moving, fee));
                        if d > 0 {
                            tally[d][fee as usize][(1 + delta.signum()) as usize] += 1;
                        }
                    }
                    print!(" | {} {} |", a.different, a.binds);
                    for [up, down] in a.changes {
                        print!(" {up}/{down}");
                    }
                    println!();
                }
            }
        }
    }
    for (d, counts) in tally.iter().enumerate().skip(1) {
        println!(
            "{} to {d}: cheaper/tied/dearer service {:?}, including alteration fee {:?}",
            d - 1,
            counts[0],
            counts[1]
        );
    }
    println!(
        "Fractional offsets from 20 jobs/minute: triangle -7/16 to +7/16 and back in 28 ticks; +/-1/16 in runs of 16; the same +/-1/16 alternating. Zero initial remainder, same remainder available to every depth."
    );
    resolution("drift", |t| 7 - (t % 28).abs_diff(14) as i64);
    resolution("persist", |t| if t % 32 < 16 { 1 } else { -1 });
    resolution("cancel", |t| if t % 2 == 0 { 1 } else { -1 });
}

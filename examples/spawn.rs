//! Count ready workers by deadline. `spawn [MAX_TARGET]` prints a row for every size in 1..=MAX_TARGET.
#[path = "stations/grid.rs"]
mod grid;
use morph::split::Weights;
#[path = "spawn/pool.rs"]
mod pool;
use pool::{Run, Shock};

#[derive(Clone, Copy)]
struct Times {
    busy: usize,
    warm: usize,
}
impl Times {
    fn capacities(self, bound: usize) -> Vec<usize> {
        let mut c = vec![1];
        while c[c.len() - 1] < bound {
            let t = c.len();
            c.push(if t < self.warm {
                1
            } else {
                c[t - self.busy] + c[t - self.warm]
            });
        }
        c
    }
    fn child_share(self) -> f64 {
        if self.busy == self.warm {
            return 0.5;
        }
        let (mut lo, mut hi) = (0.0_f64, 1.0);
        for _ in 0..54 {
            let x = (lo + hi) * 0.5;
            if x.powi(self.busy as i32) + x.powi(self.warm as i32) > 1.0 {
                hi = x;
            } else {
                lo = x;
            }
        }
        ((lo + hi) * 0.5).powi(self.warm as i32)
    }
}

fn portions(p: f64, bound: usize) -> Vec<usize> {
    let pair = [p, 1.0 - p];
    let weights = Weights::of(&pair).unwrap();
    (0..=bound)
        .map(|n| {
            if n < 2 {
                0
            } else {
                (weights.ends(n as u64).next().unwrap() as usize).clamp(1, n - 1)
            }
        })
        .collect()
}

#[derive(Default)]
struct Extremum {
    value: usize,
    first: usize,
    count: usize,
}
impl Extremum {
    fn see(&mut self, x: usize, n: usize) {
        if self.count == 0 || x > self.value {
            *self = Self {
                value: x,
                first: n,
                count: 1,
            };
        } else if x == self.value {
            self.count += 1;
        }
    }
}

fn compare(time: Times, bound: usize) {
    let c = time.capacities(bound);
    let p = time.child_share();
    let local = portions(p, bound);
    let half = portions(0.5, bound);
    println!(
        "\nbusy {}, warm {}, child share {p:.9}; maximum simultaneously ready by tick 0..{}: {c:?}",
        time.busy,
        time.warm,
        c.len() - 1
    );
    let mut late: [Extremum; 3] = std::array::from_fn(|_| Extremum::default());
    let mut excess: [Extremum; 3] = std::array::from_fn(|_| Extremum::default());
    let mut optimal = [0; 3];
    println!(
        "target  earliest    local(t,+,h)      half(t,+,h)     delayed(t,+,h); t=quiescent ready tick, +=extra identities, h=spawn handoffs"
    );
    for n in 1..=bound {
        let earliest = c.partition_point(|&v| v < n);
        let split_by_time = |q| {
            let t = c.partition_point(|&v| v < q);
            q - (q - 1).min(c[t - time.busy])
        };
        let witness = pool::quota(n, time, split_by_time, Shock::None);
        assert_eq!((witness.tick, witness.count), (earliest, n));
        let arms = [
            pool::quota(n, time, |q| local[q], Shock::None),
            pool::quota(n, time, |q| half[q], Shock::None),
            pool::delayed(n, time),
        ];
        print!("{n:6} {earliest:9}");
        for (j, run) in arms.into_iter().enumerate() {
            let Run {
                tick,
                count,
                attempts,
                ..
            } = run;
            assert_eq!(attempts + 1, count);
            let over = count.checked_sub(n).expect("finished short of target");
            let lag = tick.checked_sub(earliest).expect("violated ready capacity");
            late[j].see(lag, n);
            excess[j].see(over, n);
            optimal[j] += usize::from(tick == earliest && count == n);
            print!("   ({tick:2},{over:3},{attempts:3})");
        }
        println!();
    }
    for (j, name) in ["local", "half", "delayed"].iter().enumerate() {
        let l = &late[j];
        let e = &excess[j];
        println!(
            "{name}: exact size at earliest tick {}/{} targets; largest finish delay {} (first target {}, {} tied); largest overshoot {} (first target {}, {} tied)",
            optimal[j], bound, l.value, l.first, l.count, e.value, e.first, e.count
        );
    }
}

fn main() -> Result<(), &'static str> {
    if grid::run("spawn ready tick (32 workers, busy 1, warm 3)", |x, _| {
        let child = portions(1.0 - x, 32);
        pool::quota(32, Times { busy: 1, warm: 3 }, |n| child[n], Shock::None).tick
    }) {
        return Ok(());
    }
    let mut args = std::env::args().skip(1);
    let bound: usize = args
        .next()
        .as_deref()
        .unwrap_or("64")
        .parse()
        .map_err(|_| "expected maximum target 1..=512")?;
    if !(1..=512).contains(&bound) || args.next().is_some() {
        return Err("expected maximum target 1..=512");
    }
    for (busy, warm) in [(1, 1), (1, 2), (2, 3), (1, 3)] {
        compare(Times { busy, warm }, bound);
    }
    let n = 32;
    let assumed = Times { busy: 1, warm: 1 };
    let actual = Times { busy: 1, warm: 3 };
    let even = portions(assumed.child_share(), n);
    let tuned = portions(actual.child_share(), n);
    let run = |shock| pool::quota(n, actual, |q| tuned[q], shock);
    let ok = run(Shock::None);
    let lost = run(Shock::LoseFirstChild);
    let frozen = run(Shock::FreezeAfterFirstTick);
    let stale = pool::quota(n, actual, |q| even[q], Shock::None);
    println!(
        "\nshock controls at target {n}, actual 1:3: all {} ready at tick {}, reversed {} successful handoffs to one owner",
        ok.count, ok.tick, ok.attempts
    );
    println!(
        "lose first child and its {} permits: {} ready at tick {} after {} attempts",
        lost.lost, lost.count, lost.tick, lost.attempts
    );
    println!(
        "assume 1:1 but execute at 1:3: {} ready at tick {} instead of {}",
        stale.count, stale.tick, ok.tick
    );
    println!(
        "lower cap 32 -> 1 at tick 1, freeze all new starts: {} identities already committed, {} ready at tick {}, {} over the new limit",
        frozen.count,
        frozen.count,
        frozen.tick,
        frozen.count - 1
    );
    Ok(())
}

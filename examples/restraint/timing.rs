//! Time a sizing decision, not the service or the choice of its settings.
use super::plant::{Follow, Ratio, Size};
use super::{pool, ratio};
use std::{hint::black_box, time::Instant};

const SPARE: u64 = 16;
const STEPS: usize = 4096;
const BATCHES: usize = 64;

// A direct implementation specialized to horizon 2, no cap, and the
// bounded inputs below. Even held * up fits u64 here; this is not a
// replacement for the full-domain checked function.
fn direct(held: u64, waiting: u64, limit: Option<Ratio>) -> u64 {
    let need = waiting.div_ceil(2);
    let target = held.clamp(need, need + SPARE);
    let Some(r) = limit else { return target };
    let high = (held * r.up).div_ceil(r.per).max(held + 1);
    target.clamp(held * r.per / r.up, high)
}

fn sample(jobs: &[u64], decide: impl Fn(u64, u64) -> u64) -> f64 {
    let start = Instant::now();
    for _ in 0..BATCHES {
        let mut held = 0;
        for &waiting in black_box(jobs) {
            held = decide(held, waiting);
        }
        black_box(held);
    }
    start.elapsed().as_secs_f64() * 1e9 / (jobs.len() * BATCHES) as f64
}

pub(super) fn print() {
    println!("Horizon 2, 16 spare; median ns per carried decision, 7 warm batches.");
    println!("jobs <    policy         checked    direct");
    for max in [64, 4096, 1 << 20] {
        // Same normalized workload at each scale: alternate quiet stretches
        // with jumps to an independently drawn backlog, not a queue replay.
        let mut state = 42u64;
        let jobs: [u64; STEPS] = std::array::from_fn(|i| {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            if i % 32 < 8 {
                0
            } else {
                ((state >> 32) * max) >> 32
            }
        });
        for (label, limit) in [("band", None), ("band+plastic", Some(ratio(1.0)))] {
            let size = Size::Follow(Follow {
                slack: SPARE,
                grow: limit,
                shrink: limit,
                ..Follow::at(2)
            });
            let checked = |held, waiting: u64| pool::sized(size, held, waiting.into()).unwrap();
            let plain = |held, waiting| direct(held, waiting, limit);
            let mut held = 0;
            for &waiting in &jobs {
                let next = checked(held, waiting);
                assert_eq!(next, plain(held, waiting));
                held = next;
            }
            sample(&jobs, checked);
            sample(&jobs, plain);
            let (mut a, mut b) = ([0.0; 7], [0.0; 7]);
            for i in 0..a.len() {
                if i % 2 == 0 {
                    a[i] = sample(&jobs, checked);
                    b[i] = sample(&jobs, plain);
                } else {
                    b[i] = sample(&jobs, plain);
                    a[i] = sample(&jobs, checked);
                }
            }
            a.sort_unstable_by(f64::total_cmp);
            b.sort_unstable_by(f64::total_cmp);
            println!("{max:8}  {label:12}  {:7.2}  {:7.2}", a[3], b[3]);
        }
    }
}

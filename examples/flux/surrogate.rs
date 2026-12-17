//! Rapid switching against the middle station, without using any judged bills to pick it.

use super::plans::{SEEDS, drawn};
use super::throttle::STATIONS;
use crate::{MOVES, Minute, Pool, Price, WARM, step};

pub(crate) fn print(jobs: &[u64]) {
    let fixed = STATIONS[STATIONS.len() / 2];
    println!(
        "Middle of ordered menu {STATIONS:?}: hold {fixed}. All random plans change each minute."
    );
    println!(
        "warm seed | delta paid waited moved | unequal-size-min unequal-wait-min | fixed bill at 0 | delta bill at 0 1 4 16"
    );
    let references = WARM.map(|warm| {
        // A paid minute after the last arrival is counted only until this pool clears.
        let mut pool = Pool::default();
        let mut held = Vec::with_capacity(jobs.len());
        for t in 0.. {
            if t >= jobs.len() && pool.waiting == 0 {
                break;
            }
            held.push(step(
                &mut pool,
                fixed,
                warm,
                t,
                jobs.get(t).copied().unwrap_or(0),
            ));
        }
        let base: u128 = held.iter().map(|m| m.cost(0)).sum();
        (held, base)
    });
    for seed in 1..=SEEDS {
        let plan = drawn(1, seed, jobs.len());
        for (warm, (held, base)) in WARM.into_iter().zip(&references) {
            let mut pool = Pool::default();
            let mut delta = Price::default();
            let (mut sizes, mut queues) = (0, 0);
            for t in 0.. {
                let running = t < jobs.len() || pool.waiting != 0;
                if !running && t >= held.len() {
                    break;
                }
                let actual = if running {
                    // With gap one, drawn emits exactly one station for every input minute.
                    let (_, spare) = plan[t.min(plan.len() - 1)];
                    step(&mut pool, spare, warm, t, jobs.get(t).copied().unwrap_or(0))
                } else {
                    Minute::default()
                };
                let reference = held.get(t).copied().unwrap_or_default();
                sizes += usize::from(actual.size != reference.size);
                queues += usize::from(actual.waiting != reference.waiting);
                delta.add(actual, reference);
            }
            println!(
                "{warm} {seed} | {} {} {} | {sizes} {queues} | {base} | {} {} {} {}",
                delta.paid,
                delta.waited,
                delta.moved,
                delta.at(MOVES[0]),
                delta.at(MOVES[1]),
                delta.at(MOVES[2]),
                delta.at(MOVES[3])
            );
        }
    }
}

use super::Times;

struct Worker {
    parent: usize,
    ready: usize, // earliest next action, or readiness after its last handoff
    quota: usize,
}

#[derive(Default)]
pub(super) struct Run {
    pub tick: usize, // first post-decision tick where everyone is ready and no more spawns occur
    pub count: usize, // live identities including warming children
    pub attempts: usize,
    pub lost: usize,
}

pub(super) enum Shock {
    None,
    LoseFirstChild,
    FreezeAfterFirstTick,
}

/// Every decision below depends only on a worker's own quota (unless the host freezes starts).
pub(super) fn quota(
    target: usize,
    time: Times,
    split: impl Fn(usize) -> usize,
    shock: Shock,
) -> Run {
    let mut pool = Vec::with_capacity(target);
    pool.push(Worker {
        parent: 0,
        ready: 0,
        quota: target,
    });
    let mut out = Run::default();
    for t in 0.. {
        let freeze = t > 0 && matches!(shock, Shock::FreezeAfterFirstTick);
        if !freeze {
            for id in 0..pool.len() {
                let w = &mut pool[id];
                if w.ready > t || w.quota == 1 {
                    continue;
                }
                let child = split(w.quota);
                assert!((1..w.quota).contains(&child));
                w.quota -= child;
                w.ready = t + time.busy;
                out.attempts += 1;
                if out.attempts == 1 && matches!(shock, Shock::LoseFirstChild) {
                    out.lost = child;
                } else {
                    pool.push(Worker {
                        parent: id,
                        ready: t + time.warm,
                        quota: child,
                    });
                }
            }
        }
        assert!(pool.len() <= target);
        assert_eq!(
            pool.iter().map(|w| w.quota).sum::<usize>() + out.lost,
            target
        );
        if pool.iter().all(|w| w.ready <= t) {
            assert!(freeze || pool.iter().all(|w| w.quota == 1));
            out.tick = t;
            out.count = pool.len();
            break;
        }
    }
    // Reverse successful handoffs: descendants always have larger IDs than their parents.
    while pool.len() > 1 {
        let child = pool.pop().unwrap();
        pool[child.parent].quota += child.quota;
    }
    assert_eq!(pool[0].quota, target - out.lost);
    out
}

/// Before each batch, all ready workers observe the same count of reserved identities
/// from the START of the preceding tick (initially 1). No atomic claim in the batch.
pub(super) fn delayed(target: usize, time: Times) -> Run {
    let mut due = [0usize; 4]; // timings admitted by this demo have warm <=3
    let mut idle = 1;
    let mut count = 1;
    let mut previous = 1;
    let mut attempts = 0;
    for t in 0.. {
        let slot = t % 4;
        idle += std::mem::take(&mut due[slot]);
        let before = count;
        if previous < target {
            attempts += idle;
            count += idle;
            due[(t + time.busy) % 4] += idle;
            due[(t + time.warm) % 4] += idle;
            idle = 0;
        }
        previous = before;
        if idle == count {
            return Run {
                tick: t,
                count,
                attempts,
                lost: 0,
            };
        }
    }
    unreachable!()
}

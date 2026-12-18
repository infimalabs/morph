//! A second fixed list, or a moving head that must actually get home.
use super::{Ring, physical};
use std::collections::HashMap;

const HALF: u32 = 64;
const RUN: u32 = 4;
const FIRST: u32 = HALF / RUN;
const SECOND: usize = (5 * RUN - 1) as usize;
const DEADLINE: u32 = FIRST + SECOND as u32;

fn second_batch(ring: Ring) -> [u32; SECOND] {
    // Lift all survivors into one half, even if spent runs have a hole.
    let (live, clean) = ring.counts();
    let first = (0..2 * ring.m)
        .find(|&g| {
            ring.at(g).0 && (g..g + ring.m).filter(|&r| ring.at(r).0).count() == live as usize
        })
        .unwrap();
    let mut batch = [0; SECOND]; // pad the spent-only list with gap zero
    let mut used = 0;
    let mut prev = ring.at(first).1;
    for r in first + 1..first + ring.m {
        let (alive, flag) = ring.at(r);
        if alive {
            let end = used + 1 + usize::from(prev) + usize::from(flag);
            batch[used..end].fill(r % (2 * ring.m));
            used = end;
            prev = flag;
        }
    }
    if clean == 0 {
        assert!(used < 2 * RUN as usize);
    } else {
        assert_eq!((live, clean, used), (3 * RUN, RUN, SECOND));
    }
    batch
}

#[test]
fn ring_inspections_paused_halves() {
    let mut spent_only = false;
    for rank in 0..2 * HALF {
        for lie in 0..=DEADLINE {
            let mut ring = Ring::new(HALF);
            for tick in 0..FIRST {
                let gap = RUN * tick;
                ring = ring.answer(gap, physical(HALF, gap, rank) ^ (tick == lie));
            }
            spent_only |= ring.counts().1 == 0;
            for (i, gap) in second_batch(ring).into_iter().enumerate() {
                ring = ring.answer(gap, physical(HALF, gap, rank) ^ (FIRST + i as u32 == lie));
            }
            assert_eq!(ring.counts(), (1, u32::from(lie == DEADLINE)));
            assert!(ring.at(rank).0);
        }
    }
    assert!(spent_only);
}

// Both possible replies must permit a return. Even a singleton pays travel.
fn home(ring: Ring, head: u32, left: u32, memo: &mut HashMap<(Ring, u32, u32), bool>) -> bool {
    let n = 2 * ring.m;
    let (live, _) = ring.counts();
    if live == 0 {
        return true;
    }
    if head.min(n - head) > left {
        return false;
    }
    if live == 1 || left == 0 {
        return live == 1;
    }
    let key = (ring, head, left);
    if let Some(&ok) = memo.get(&key) {
        return ok;
    }
    let ok = [head, (head + 1) % n, (head + n - 1) % n]
        .into_iter()
        .any(|g| {
            [true, false]
                .into_iter()
                .all(|yes| home(ring.answer(g, yes), g, left - 1, memo))
        });
    memo.insert(key, ok);
    ok
}

fn opening(m: u32, noisy: bool) -> Ring {
    let mut ring = Ring::new(m);
    if !noisy {
        for (_, clean) in &mut ring.halves {
            *clean = 0;
        }
    }
    ring
}

#[test]
fn ring_inspections_return_to_physical_zero() {
    for m in (2..=16).chain([64]) {
        for noisy in [false, true] {
            let budget = if noisy { 2 * m + 1 } else { 2 * m - 1 };
            let initial = opening(m, noisy);
            if m <= 7 {
                let mut memo = HashMap::new();
                for reads in [budget - 1, budget] {
                    let wins = [true, false]
                        .into_iter()
                        .all(|yes| home(initial.answer(0, yes), 0, reads - 1, &mut memo));
                    assert_eq!(wins, reads == budget);
                }
            }
            let mut worst = 0;
            for rank in 0..2 * m {
                for lie in (if noisy { 0 } else { budget })..=budget {
                    let mut ring = initial;
                    let (mut head, mut tick) = (0u32, 0);
                    let mut read = |gap| {
                        assert!(head.abs_diff(gap) <= 1);
                        head = gap;
                        let answer = physical(m, gap, rank) ^ (tick == lie);
                        ring = ring.answer(gap, answer);
                        tick += 1;
                        answer
                    };
                    let mut outward = 0u128;
                    for g in 0..m {
                        outward |= u128::from(read(g)) << g;
                    }
                    for g in (0..if noisy { m } else { m - 1 }).rev() {
                        if read(g) != (outward & (1 << g) != 0) {
                            read(g);
                        }
                    }
                    assert_eq!(head, 0);
                    assert!(tick <= budget);
                    worst = worst.max(tick);
                    assert_eq!(ring.counts().0, 1);
                    assert!(ring.at(rank).0);
                }
            }
            assert_eq!(worst, budget);
        }
    }
}

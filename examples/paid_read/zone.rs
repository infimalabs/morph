//! One contiguous decision on a stationary mark, not a rank search.
use super::physical;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
enum Plan {
    Fixed,
    Pause,
    Feedback,
}

fn paused(gaps: [u32; 2], t: u32, read: &mut impl FnMut(u32) -> bool) -> bool {
    let counts = [t + 1, t];
    let yes =
        std::array::from_fn::<_, 2, _>(|i| (0..counts[i]).filter(|_| read(gaps[i])).count() as u32);
    if yes[0] + yes[1] <= t {
        return false; // outside the radius-t ball around 11
    }
    // The words for 01 and 10 are complements on this odd first batch.
    let i = usize::from(yes[0] + counts[1] - yes[1] > t);
    let extra = (counts[i]..2 * t + 1).filter(|_| read(gaps[i])).count() as u32;
    yes[i] + extra > t
}

fn settle(gap: u32, budget: &mut u32, read: &mut impl FnMut(u32) -> bool) -> bool {
    let mut votes = [0, 0];
    loop {
        let bit = read(gap);
        votes[bit as usize] += 1;
        if votes[bit as usize] > *budget {
            *budget -= votes[!bit as usize];
            return bit;
        }
    }
}

fn reject(
    m: u32,
    start: u32,
    width: u32,
    t: u32,
    plan: Plan,
    mut read: impl FnMut(u32) -> bool,
) -> bool {
    let n = 2 * m;
    if width == 0 || width == n {
        return width == n;
    }
    let majority = |g, read: &mut dyn FnMut(u32) -> bool| {
        (0..2 * t + 1).filter(|_| read(g)).count() as u32 > t
    };
    if width == m {
        return majority(start, &mut read);
    }
    let end = (start + width) % n;
    let (left, right) = if width < m {
        (start, end)
    } else {
        (end, start)
    };
    let gaps = [left, (right + m) % n];
    let inside = match plan {
        Plan::Fixed => majority(gaps[0], &mut read) & majority(gaps[1], &mut read),
        Plan::Pause => paused(gaps, t, &mut read),
        Plan::Feedback => {
            let mut budget = t;
            gaps.into_iter().all(|g| settle(g, &mut budget, &mut read))
        }
    };
    inside ^ (width > m)
}

// Independent strategy search. Keep each physical bin's observed mismatch
// count, capping dead bins at t+1. No assumption on useful scan positions.
struct Search {
    zone: Vec<bool>,
    t: u32,
    memo: HashMap<(u32, Vec<u32>), bool>,
}

impl Search {
    fn wins(&mut self, misses: Vec<u32>, remaining: u32) -> bool {
        let mut possible = [false; 2];
        for (&lost, &inside) in misses.iter().zip(&self.zone) {
            if lost <= self.t {
                possible[inside as usize] = true;
            }
        }
        if possible != [true; 2] {
            return true;
        }
        if remaining == 0 {
            return false;
        }
        let key = (remaining, misses);
        if let Some(&result) = self.memo.get(&key) {
            return result;
        }
        let n = self.zone.len() as u32;
        let result = (0..n).any(|gap| {
            [false, true].into_iter().all(|reply| {
                let next = key
                    .1
                    .iter()
                    .enumerate()
                    .map(|(rank, &k)| {
                        let truth = physical(n / 2, gap, rank as u32);
                        (k + u32::from(truth != reply)).min(self.t + 1)
                    })
                    .collect();
                self.wins(next, remaining - 1)
            })
        });
        self.memo.insert(key, result);
        result
    }
}

fn replay(m: u32, start: u32, width: u32, t: u32, plan: Plan, zone: &[bool]) -> u32 {
    let bound = if width == 0 || width == 2 * m {
        0
    } else if width == m {
        2 * t + 1
    } else if matches!(plan, Plan::Fixed) {
        4 * t + 2
    } else {
        3 * t + 2
    };
    let mut worst = 0;
    let mut last_wrong = false;
    for mask in (0u32..1 << bound).filter(|w| w.count_ones() <= t) {
        for (rank, &expected) in zone.iter().enumerate() {
            let mut used = 0;
            let result = reject(m, start, width, t, plan, |gap| {
                assert!(used < bound && gap < 2 * m);
                let wrong = mask & (1 << used) != 0;
                used += 1;
                last_wrong |= wrong && used == bound;
                physical(m, gap, rank as u32) ^ wrong
            });
            assert_eq!(
                result, expected,
                "{plan:?}: {zone:?} rank={rank} lies={mask:b}"
            );
            worst = worst.max(used);
        }
    }
    assert_eq!(worst, bound);
    if bound > 0 && t > 0 {
        // A deciding vote in the feedback loop must be honest.
        assert_eq!(last_wrong, width == m || !matches!(plan, Plan::Feedback));
    }
    worst
}

#[test]
fn ring_inspections_zone_all_cuts_and_faults() {
    for m in 1..=6 {
        for start in 0..2 * m {
            for width in 0..=2 * m {
                let mut zone = vec![false; (2 * m) as usize];
                for i in start..start + width {
                    zone[(i % (2 * m)) as usize] = true;
                }
                for t in 0..=2 {
                    replay(m, start, width, t, Plan::Fixed, &zone);
                    let calls = replay(m, start, width, t, Plan::Pause, &zone);
                    assert_eq!(replay(m, start, width, t, Plan::Feedback, &zone), calls);
                    if m <= 3 && start == 0 {
                        let mut search = Search {
                            zone: zone.clone(),
                            t,
                            memo: HashMap::new(),
                        };
                        let clean = vec![0; zone.len()];
                        if calls > 0 {
                            assert!(!search.wins(clean.clone(), calls - 1));
                        }
                        assert!(search.wins(clean, calls));
                    }
                }
            }
        }
    }
}

#[test]
fn ring_inspections_zone_does_not_need_a_location() {
    let trace = |rank| {
        let mut reads = Vec::new();
        assert!(reject(4, 7, 2, 1, Plan::Pause, |gap| {
            let yes = physical(4, gap, rank);
            reads.push((gap, yes));
            yes
        }));
        reads
    };
    assert_eq!(trace(7), trace(0));
    assert_eq!(trace(0).len(), 5);
}

//! Choose which one of four public source IDs to read; values never enter planning.
use super::{golden, mixed, rank};
const IDS: usize = 4;
const BLOCK: usize = 8;
const FRAMES: usize = 512;
#[derive(Clone, Copy, Debug)]
enum Rule {
    Adaptive,
    Rotated,
    Fixed,
    Golden,
}
const RULES: [Rule; 4] = [Rule::Adaptive, Rule::Rotated, Rule::Fixed, Rule::Golden];
#[derive(Default)]
struct Reader {
    last: [Option<(usize, u32)>; IDS],
    // Most recent *observed* absolute change per elapsed frame.
    slope: [(u32, usize); IDS],
    assigned: [usize; IDS],
    plan: [usize; BLOCK],
    totals: [i64; IDS],
    reads: [usize; IDS],
    comparisons: usize,
    draws: usize,
    moved: usize,
    explored: usize,
    order: [usize; BLOCK],
}
impl Reader {
    fn schedule(&mut self, block: usize, rule: Rule, seed: u64) {
        let mut q = [1usize; IDS];
        let key = |k| mixed((block * BLOCK + k) as u64, seed);
        let rotation = rank(key(0), IDS as u64) as usize;
        if matches!(rule, Rule::Adaptive | Rule::Rotated) {
            self.draws += 1;
            for _ in IDS..BLOCK {
                let mut best = 0;
                for i in 1..IDS {
                    self.comparisons += 1;
                    let rate = |s: usize| {
                        let (n, d) = self.slope[s];
                        (u128::from(n), (d.max(1) * q[s] * (q[s] + 1)) as u128)
                    };
                    let (n, d) = rate(i);
                    let (m, e) = rate(best);
                    if (n * e, q[best]) > (m * d, q[i]) {
                        best = i;
                    }
                }
                q[best] += 1;
            }
            if matches!(rule, Rule::Rotated) {
                q.rotate_right(rotation);
            }
        } else {
            q = [BLOCK / IDS; IDS];
        }
        if block != 0 {
            self.moved += q
                .iter()
                .zip(self.assigned)
                .map(|(x, y)| x.abs_diff(y))
                .sum::<usize>()
                / 2;
        }
        self.assigned = q;
        let mut n = 0;
        for (i, count) in q.into_iter().enumerate() {
            self.plan[n..n + count].fill(i);
            n += count;
        }
        if matches!(rule, Rule::Golden) {
            self.order = std::array::from_fn(|i| i);
            self.order
                .sort_unstable_by_key(|&i| golden((block * BLOCK + i) as u64));
            let plan = self.plan;
            self.plan = self.order.map(|i| plan[i]);
        } else {
            for j in (1..BLOCK).rev() {
                let i = rank(key(j), j as u64 + 1) as usize;
                self.plan.swap(i, j);
                self.draws += 1;
            }
        }
        self.explored += IDS;
    }
    fn step(&mut self, t: usize, rule: Rule, seed: u64, read: impl FnOnce(usize) -> u32) -> usize {
        if t.is_multiple_of(BLOCK) {
            self.schedule(t / BLOCK, rule, seed);
        }
        let id = self.plan[t % BLOCK];
        let value = read(id);
        if let Some((old, p)) = self.last[id] {
            self.slope[id] = (p.abs_diff(value), t - old);
        }
        self.last[id] = Some((t, value));
        self.reads[id] += 1;
        for (i, p) in self.last.iter().enumerate() {
            self.totals[i] += p.map_or(0, |(_, v)| i64::from(v));
        }
        id
    }
}
#[derive(Clone, Copy, Debug)]
enum Input {
    Flat,
    Rare,
    Periodic,
    Return,
}
fn value(input: Input, t: usize, id: usize) -> u32 {
    let base = (id as u32 + 1) * 4;
    base + match input {
        Input::Flat => 0,
        Input::Rare => u32::from((t + id * 3).is_multiple_of(61)) * 256,
        Input::Periodic => u32::from(t % BLOCK == id) * 64,
        Input::Return => {
            let active = if (FRAMES / 3..2 * FRAMES / 3).contains(&t) {
                3
            } else {
                0
            };
            u32::from(id == active) * ((t % 11) as u32) * 8
        }
    }
}
pub(super) fn run() {
    println!(
        "One read granted before each four-ID frame; one read per ID required in each eight-frame block. Initial estimate zero. Skips use last paid value, not inverse-probability expansion. Costs are counts, not CPU time."
    );
    for input in [Input::Flat, Input::Rare, Input::Periodic, Input::Return] {
        for seed in super::SEEDS {
            for rule in RULES {
                let mut r = Reader::default();
                let mut truth = [0i64; IDS];
                for t in 0..FRAMES {
                    r.step(t, rule, seed, |id| value(input, t, id));
                    for (i, y) in truth.iter_mut().enumerate() {
                        *y += i64::from(value(input, t, i));
                    }
                }
                let err = std::array::from_fn::<_, IDS, _>(|i| r.totals[i] - truth[i]);
                let worst = err.iter().copied().min().unwrap_or(0).min(0);
                println!(
                    "{input:?} {rule:?} seed={seed} signed bytes={err:?} absolute sum={} worst undercount={} bytes; reads={:?}, floor reads={}, quota moves={}, marginal comparisons={}, keyed draws={}",
                    err.map(i64::unsigned_abs).iter().sum::<u64>(),
                    -worst,
                    r.reads,
                    r.explored,
                    r.moved,
                    r.comparisons,
                    r.draws
                );
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unseen_values_and_future_changes_do_not_select_reads() {
        for rule in RULES {
            let mut a = Reader::default();
            let mut b = Reader::default();
            for t in 0..2 * BLOCK {
                let mut chosen = None;
                let x = a.step(t, rule, 17, |i| {
                    chosen = Some(i);
                    value(Input::Return, t, i)
                });
                let y = b.step(t, rule, 17, |i| {
                    if Some(i) == chosen {
                        value(Input::Return, t, i)
                    } else {
                        u32::MAX
                    }
                });
                assert_eq!(x, y);
                assert_eq!(a.totals, b.totals);
            }
            let x = a.step(16, rule, 17, |_| 0);
            let y = b.step(16, rule, 17, |_| 2048);
            assert_eq!(x, y);
            assert_eq!(b.totals[y] - a.totals[x], 2048);
        }
    }
    #[test]
    fn each_prefix_spends_only_granted_reads_and_each_block_meets_the_floor() {
        for rule in RULES {
            let mut r = Reader::default();
            let mut n = 0;
            let mut floor = [0; IDS];
            for t in 0..FRAMES {
                let i = r.step(t, rule, 31, |i| {
                    n += 1;
                    value(Input::Rare, t, i)
                });
                floor[i] += 1;
                assert_eq!(n, t + 1);
                assert_eq!(r.reads.iter().sum::<usize>(), n);
                if (t + 1) % BLOCK == 0 {
                    assert!(floor.iter().all(|&k| k >= 1));
                    floor = [0; IDS];
                }
            }
        }
    }
    #[test]
    fn marginal_reads_follow_paid_changes_and_return_to_equal_for_flat_receipts() {
        let mut r = Reader::default();
        r.slope[3] = (32, 1);
        r.schedule(1, Rule::Adaptive, 17);
        assert_eq!(r.assigned, [1, 1, 1, 5]);
        r.slope.fill((0, 10));
        r.schedule(2, Rule::Adaptive, 17);
        assert_eq!(r.assigned, [2; IDS]);
    }
}

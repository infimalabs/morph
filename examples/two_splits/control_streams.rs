//! Paired streams for the priced rewrite audit. The original workload is unchanged.
use super::{
    Arena, BTreeMap, Bill, CAPACITY, Holder, Ladder, Placing, Plain, Rejoining, Request, Rng, serve,
};

// Independent safety witness: reject overlapping live intervals or an invalid release.
struct Checked<H> {
    inner: H,
    live: BTreeMap<u64, u64>,
    receipts: u64,
}

impl<H: Holder> Holder for Checked<H> {
    fn take(&mut self, units: u64) -> Option<(u64, u64)> {
        let (start, size) = self.inner.take(units)?;
        let end = start.checked_add(size).unwrap();
        assert!(end <= CAPACITY && size >= units);
        assert!(
            self.live
                .range(..start)
                .next_back()
                .is_none_or(|(_, e)| *e <= start)
        );
        assert!(
            self.live
                .range(start..)
                .next()
                .is_none_or(|(s, _)| end <= *s)
        );
        self.live.insert(start, end);
        self.receipts += 1;
        Some((start, size))
    }
    fn give(&mut self, start: u64, size: u64) {
        assert_eq!(self.live.remove(&start), Some(start + size));
        self.inner.give(start, size);
    }
    fn work(&self) -> (u64, u64) {
        self.inner.work()
    }
    fn settled(&self) {
        assert!(self.live.is_empty());
        self.inner.settled();
    }
}

fn measured(holder: impl Holder, tape: &[Request]) -> (Bill, u64) {
    let mut checked = Checked {
        inner: holder,
        live: BTreeMap::new(),
        receipts: 0,
    };
    (serve(&mut checked, tape), checked.receipts)
}

pub(super) fn run(ladders: &[Ladder]) {
    const N: usize = 128;
    // Same names and constructors as the full two_splits replay, in display order.
    let names = ["exact", "buddy", "short", "long", "both", "lag13", "lag34"];
    let mut worst = [0.0_f64; 7];
    // The five lag menus share placement and rejoin permissions.
    const FIRST_LAG: usize = 2;
    let mut lag_worst = [0.0_f64; 5];
    for (regime, (lo, hi)) in [(16, 96), (64, 192)].into_iter().enumerate() {
        for rejoin in [Rejoining::Siblings, Rejoining::Neighbors] {
            let mut totals = [Bill::default(); 7];
            let mut receipts = [0; 7];
            let mut hits = [0; 7];
            let mut lag_hits = [0; 5];
            for seed in 0..N {
                let mut rng = Rng(931001 + (regime * N + seed) as u64);
                let tape: Vec<_> = (0..1024)
                    .map(|t| Request {
                        units: if t < 512 {
                            rng.between(100, 600)
                        } else {
                            rng.between(600, 2400)
                        },
                        ticks: rng.between(lo, hi),
                    })
                    .collect();
                let mut costs = [0; 7];
                for (i, slot) in [None, Some(0), Some(2), Some(3), Some(4), Some(5), Some(6)]
                    .into_iter()
                    .enumerate()
                {
                    let (bill, count) = match slot {
                        Some(k) => measured(
                            Arena::new(&ladders[k], (Placing::SmallestBlock, rejoin), CAPACITY),
                            &tape,
                        ),
                        None => measured(Plain::new(&[]), &tape),
                    };
                    totals[i].add(bill);
                    receipts[i] += count;
                    costs[i] = bill.refused + 16 * (bill.splits + bill.joins);
                }
                let best = *costs.iter().min().unwrap();
                for (h, cost) in hits.iter_mut().zip(costs) {
                    *h += usize::from(100 * cost <= 105 * best);
                }
                let lag_costs = &costs[FIRST_LAG..];
                let best_lag = lag_costs.iter().min().unwrap();
                for (h, cost) in lag_hits.iter_mut().zip(lag_costs) {
                    *h += usize::from(100 * cost <= 105 * best_lag);
                }
            }
            let costs = totals.map(|b| b.refused + 16 * (b.splits + b.joins));
            let best = *costs.iter().min().unwrap() as f64;
            let rights = if rejoin == Rejoining::Siblings {
                "siblings"
            } else {
                "neighbors"
            };
            println!(
                "lives {lo}..{hi}, {rights}; arm mean-bill gap% hits/128 hit% fulfilled refused-units refused-requests splits joins receipts"
            );
            for i in 0..7 {
                let b = totals[i];
                let gap = 100. * (costs[i] as f64 / best - 1.);
                worst[i] = worst[i].max(gap);
                println!(
                    "{} {:.2} {:.2} {} {:.1} {} {} {} {} {} {}",
                    names[i],
                    costs[i] as f64 / N as f64,
                    gap,
                    hits[i],
                    100. * hits[i] as f64 / N as f64,
                    b.asked - b.refused,
                    b.refused,
                    1024 * N as u64 - receipts[i],
                    b.splits,
                    b.joins,
                    receipts[i]
                );
            }
            let lag_costs = &costs[FIRST_LAG..];
            let best_lag = *lag_costs.iter().min().unwrap() as f64;
            for (i, cost) in lag_costs.iter().enumerate() {
                let gap = 100. * (*cost as f64 / best_lag - 1.);
                lag_worst[i] = lag_worst[i].max(gap);
                println!(
                    "lag-only {}: {gap:.2}% mean gap, {}/{N} within 5%",
                    names[FIRST_LAG + i],
                    lag_hits[i]
                );
            }
        }
    }
    for (name, gap) in names.into_iter().zip(worst) {
        println!("worst {name}: {gap:.2}%");
    }
    for (name, gap) in names[FIRST_LAG..].iter().zip(lag_worst) {
        println!("worst lag-only {name}: {gap:.2}%");
    }
}

//! Release only the end of the open menu. The first missing entry still competes.
use super::*;

const LEN: usize = DAY + 1;

#[derive(Clone)]
struct History {
    awake: Vec<Rung>,
    flat: Vec<usize>,
    opened: usize,
    top: u64,
    now: usize,
    selector: WindowSelector,
    choices: [usize; LOOKS],
}

impl History {
    fn new(menu: &[u64], warm: u64, price: u64) -> Self {
        let rule = initial(menu, warm, price);
        Self {
            awake: rule.rungs,
            flat: vec![0],
            opened: 1,
            top: 0,
            now: 0,
            selector: rule.selector,
            choices: [0; LOOKS],
        }
    }

    fn wake(&mut self, menu: &[u64], jobs: u64, warm: u64) -> usize {
        let start = self.awake.len();
        for &reserve in &menu[start..self.opened] {
            let h = reserve.min(self.top);
            if jobs <= h {
                break;
            }
            let mut pool = Pool::with_warmup(warm as usize);
            pool.reseat(h, 0);
            // Rank differences only. The reconstructed baseline need not
            // equal the bill that preceded the last day of constant rent.
            let offset = (self.now - DAY) % LEN;
            let prefix = (0..LEN)
                .map(|i| ((i + LEN - offset) % LEN) as u128 * u128::from(h))
                .collect();
            self.awake.push(Rung {
                reserve,
                pool,
                prefix,
                seen: self.now,
            });
            self.flat.push(DAY);
        }
        self.awake.len() - start
    }

    fn release(&mut self) {
        while self.flat.last().is_some_and(|&n| n >= DAY) {
            let last = self.awake.last().unwrap();
            if self.awake.len() == self.opened {
                self.top = last.pool.held;
            }
            if last.pool.held != self.top.min(last.reserve) {
                break;
            }
            self.awake.pop();
            self.flat.pop();
        }
    }

    fn rank(&self, menu: &[u64]) -> [usize; LOOKS] {
        let sleeping = menu[self.awake.len()..self.opened].first();
        WindowSelector::choices(
            self.now,
            std::array::from_fn(|i| i),
            || 0,
            |from| {
                let end = self.now % LEN;
                self.awake
                    .iter()
                    .map(move |r| from.map(|t| r.cost_between(t % LEN, end)))
                    .chain(sleeping.map(|&r| {
                        from.map(|t| (self.now - t) as u128 * u128::from(r.min(self.top)))
                    }))
            },
        )
    }

    fn advance(&mut self, menu: &[u64], jobs: u64, warm: u64, price: u64) -> usize {
        let restored = self.wake(menu, jobs, warm);
        if self.awake.len() == self.opened {
            expand(&mut self.awake, menu, jobs);
            self.opened = self.awake.len();
            self.flat.resize(self.opened, 0);
        }
        // The six rule pools and their cumulative scores never sleep.
        self.selector
            .observe(|i, pool| step(pool, menu[self.choices[i]], warm, self.now, jobs).cost(price));
        for (r, n) in self.awake.iter_mut().zip(&mut self.flat) {
            let h = r.pool.held;
            r.advance(jobs, warm, price);
            if h == r.pool.held && h <= r.reserve && r.pool.ready() == h && r.pool.waiting == 0 {
                *n += 1;
            } else {
                *n = 0;
            }
        }
        self.release();
        self.now += 1;
        if self.now.is_multiple_of(DAY) {
            self.selector.renew();
        }
        self.choices = self.rank(menu);
        restored
    }

    fn spare(&self, menu: &[u64]) -> u64 {
        if self.now < DAY {
            FIRST
        } else {
            menu[self.choices[self.selector.rule]]
        }
    }

    fn check(&self, eager: &Lookback, menu: &[u64]) {
        assert_eq!(self.spare(menu), eager.spare);
        assert_eq!(self.selector.rule, eager.shadow.lookback_index());
        for (i, choice) in self.choices.into_iter().enumerate() {
            assert_eq!(choice, eager.shadow.favoured_for_rule(i));
        }
    }
}

#[test]
fn quiet_suffix_wakes_in_order_before_expanding() {
    let menu = [0, 4, 8, 16, 32, 64];
    let mut jobs = vec![0; 2 * DAY];
    jobs[..2].copy_from_slice(&[16, 8]);
    jobs.extend([4, 8, 96, 0, 0]);
    let mut history = History::new(&menu, 0, 1);
    let mut eager = Lookback::new(&menu, 0);
    let service = replay(&jobs, 0, |_, previous, _| {
        if let Some(x) = previous {
            history.advance(&menu, x, 0, 1);
            eager.choose(&menu, previous, 0, 1);
            history.check(&eager, &menu);
            if history.now >= 2 * DAY {
                let expected = [(0, 3), (1, 3), (2, 3), (3, 3), (5, 5)];
                assert_eq!(
                    (history.awake.len(), history.opened),
                    expected[history.now - 2 * DAY]
                );
            }
        }
        history.spare(&menu)
    });
    assert_eq!(service, lookback(&jobs, 0, 1, &menu).service);
}

fn restart(menu: &[u64; 2], first: [u64; 2], price: u64, h: u64) -> History {
    let mut history = History::new(menu, 0, price);
    let mut eager = Lookback::new(menu, 0);
    for t in 0..2 * DAY {
        let jobs = first.get(t).copied().unwrap_or(0);
        history.advance(menu, jobs, 0, price);
        eager.choose(menu, Some(jobs), 0, price);
        history.check(&eager, menu);
    }
    assert!(history.awake.is_empty());
    assert_eq!((history.opened, history.top), (2, h));
    history
}

#[test]
fn quiet_suffix_charges_the_still_sleeping_loser() {
    let menu = [0, 32];
    for (first, h, expected) in [([32, 12], 16, (32, 6, 0)), ([39, 8], 20, (0, 3, 3))] {
        let mut history = restart(&menu, first, 1, h);
        let mut live = Pool::default();
        step(&mut live, history.spare(&menu), 0, history.now, 12);
        assert_eq!(history.advance(&menu, 12, 0, 1), 1);
        let spare = history.spare(&menu);
        let next = step(&mut live, spare, 0, history.now, 0);
        assert_eq!((spare, next.size, next.waiting), expected);
    }
}

#[test]
#[ignore = "rebuild both buffers for each separating burst in release"]
fn quiet_suffix_retains_a_byte_without_either_buffer() {
    const M: u64 = 1 << 19;
    let menu = [0, M];
    let v = |i| M / 2 + 256 * i + (255 - i);
    let count = |i| 2 * (M - v(i));
    for i in 0u64..256 {
        let h = count(i);
        let saved = restart(&menu, [2 * h, 2 * v(i) - h], 0, h);
        // Run the h == a side once; it is identical for every larger partner.
        for a in (i..256).map(count) {
            let mut history = saved.clone();
            let mut live = Pool::default();
            let burst = 2 * (a - 1);
            step(&mut live, history.spare(&menu), 0, history.now, burst);
            assert_eq!(history.advance(&menu, burst, 0, 0), 2);
            assert_eq!(history.spare(&menu), 0);
            for (jobs, mut branch, mut pool) in
                [(1, history.clone(), live.clone()), (2, history, live)]
            {
                step(&mut pool, branch.spare(&menu), 0, branch.now, jobs);
                branch.advance(&menu, jobs, 0, 0);
                let wins = jobs == 2 && h == a;
                assert_eq!(branch.spare(&menu), if wins { M } else { 0 });
                let next = step(&mut pool, branch.spare(&menu), 0, branch.now, 0);
                assert_eq!(next.size, if wins { a / 2 + 1 } else { a.div_ceil(4) });
            }
        }
    }
}

#[test]
#[ignore = "seven recorded weeks at sixteen settings in release"]
fn quiet_suffix_storage_and_service() {
    let menu = powers();
    let (mut peak, mut rebuilt, mut burst) = (0, 0, 0);
    for (_, jobs) in recordings() {
        for warm in WARM {
            for price in MOVES {
                let mut eager = Lookback::new(&menu, warm);
                let mut history = History::new(&menu, warm, price);
                let service = replay(&jobs, warm, |_, previous, _| {
                    if let Some(x) = previous {
                        let restored = history.advance(&menu, x, warm, price);
                        peak = peak.max(history.opened - history.awake.len());
                        rebuilt += restored;
                        burst = burst.max(restored);
                        eager.choose(&menu, previous, warm, price);
                        history.check(&eager, &menu);
                    }
                    history.spare(&menu)
                });
                assert_eq!(service, lookback(&jobs, warm, price, &menu).service);
            }
        }
    }
    assert_eq!((peak, rebuilt), (9, 240));
    println!(
        "peak absent {peak} buffers ({} prefix bytes); rebuilt {rebuilt} buffers ({} entries), at most {burst} in one minute",
        peak * LEN * size_of::<u128>(),
        rebuilt * LEN
    );
}

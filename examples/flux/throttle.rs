//! The online controller, its input, station menu and four-part service bill.
use crate::{DAY, Follow, HORIZON, Pool, Size, pool::sized, step};

#[path = "transition_sharing.rs"]
pub(crate) mod sharing;

/// The spare workers of the bands a setting changes between: the kernel's
/// five cubic stations, forward at charges -2 to 2, times the middle count
/// and rounded.
pub(crate) const STATIONS: [u64; 5] = [7, 10, 15, 20, 24];
/// Minutes between choices from the minutes just past.
pub(crate) const DWELLS: [usize; 6] = [1440, 240, 60, 15, 5, 1];

/// The station every plan starts at.
pub(crate) const START: usize = 2;
/// Rules that decide every minute, told apart by the minutes of the past
/// each ranks the stations on.
pub(crate) const LOOKS: usize = DWELLS.len();

/// A rule's lookback in minutes, the shortest first.
pub(crate) fn look(rule: usize) -> usize {
    DWELLS[LOOKS - 1 - rule]
}
/// A pool that stays from the workers that would clear the jobs waiting in
/// HORIZON minutes to `spare` more.
pub(crate) fn band(spare: u64) -> Size {
    clearing_band(spare, HORIZON)
}

pub(super) fn clearing_band(spare: u64, horizon: u64) -> Size {
    Size::Follow(Follow {
        slack: spare,
        ..Follow::at(horizon)
    })
}

pub(crate) fn station(spare: u64, held: u64, work: u64) -> u64 {
    sized(band(spare), held, work.into()).unwrap()
}

/// Hold the starting band through day one of delivered readings, then hold `spare`.
pub(crate) fn fixed_band(spare: u64, delay: usize) -> impl Fn(usize, u64, Option<Reading>) -> u64 {
    move |t, held, reading| {
        let target = if t.saturating_sub(delay) < DAY {
            STATIONS[START]
        } else {
            spare
        };
        reading.map_or(held, |r| station(target, held, r.waiting))
    }
}

const N: usize = STATIONS.len();
pub(crate) const SHADOWS: usize = N + LOOKS;

/// Six lookbacks compete on cumulative bills. The menu supplies its ordered
/// interval costs; it need not store fixed and changing rungs the same way.
#[cfg_attr(test, derive(Clone))]
pub(super) struct WindowSelector {
    pools: [Pool; LOOKS],
    totals: [u128; LOOKS],
    pub(super) rule: usize,
}

impl WindowSelector {
    pub(super) fn new(warm: u64) -> Self {
        Self {
            pools: std::array::from_fn(|_| Pool::with_warmup(warm as usize)),
            totals: [0; LOOKS],
            rule: 0,
        }
    }

    /// First minimum for each window, in one pass over the ordered live menu.
    pub(super) fn choices<const K: usize, I: Iterator<Item = [u128; K]>>(
        now: usize,
        rules: [usize; K],
        start: impl FnOnce() -> usize,
        costs: impl FnOnce([usize; K]) -> I,
    ) -> [usize; K] {
        if now == 0 {
            return [start(); K];
        }
        let mut rows = costs(rules.map(|r| now.saturating_sub(look(r))));
        let mut best = rows.next().unwrap();
        let mut choice = [0; K];
        for (i, row) in rows.enumerate() {
            for k in 0..K {
                if row[k] < best[k] {
                    best[k] = row[k];
                    choice[k] = i + 1;
                }
            }
        }
        choice
    }

    pub(super) fn observe(&mut self, mut bill: impl FnMut(usize, &mut Pool) -> u128) {
        for (i, (pool, total)) in self.pools.iter_mut().zip(&mut self.totals).enumerate() {
            *total += bill(i, pool);
        }
    }

    pub(super) fn renew(&mut self) {
        self.rule = (0..LOOKS).min_by_key(|&i| self.totals[i]).unwrap();
    }
}

#[cfg_attr(test, derive(Clone))]
pub(crate) struct Cursor {
    pub(crate) now: usize,
    stations: Vec<Pool>,
    selector: WindowSelector,
    // Prefix sums survive one full day, the longest ranking window.
    prefix: Vec<u128>,
}

impl Cursor {
    pub(crate) fn new(warm: u64) -> Self {
        Self::with_stations(warm, N)
    }

    pub(super) fn with_stations(warm: u64, count: usize) -> Self {
        Self {
            now: 0,
            stations: (0..count)
                .map(|_| Pool::with_warmup(warm as usize))
                .collect(),
            selector: WindowSelector::new(warm),
            prefix: vec![0; (DAY + 1) * count],
        }
    }

    pub(super) fn first_pool(&self) -> &Pool {
        &self.stations[0]
    }

    /// Check a two-reserve restart. Only the losing station still holds workers.
    #[cfg(test)]
    pub(super) fn quiet_pair(&self, totals: [u128; LOOKS]) -> (&Pool, u128) {
        assert_eq!(self.stations.len(), 2);
        assert_eq!(self.first_pool(), &Pool::default());
        for pool in &self.selector.pools {
            assert_eq!(pool, &Pool::default());
        }
        assert_eq!(self.selector.totals, totals);
        assert_eq!(self.window(), 1);
        let low = self.prefix_at(self.now)[0];
        assert!(self.prefix.chunks_exact(2).all(|row| row[0] == low));
        (&self.stations[1], low)
    }

    fn station(&self, rule: usize, start: usize) -> usize {
        self.choices([rule], start)[0]
    }

    fn choices<const K: usize>(&self, rules: [usize; K], start: usize) -> [usize; K] {
        WindowSelector::choices(
            self.now,
            rules,
            || start,
            |from| {
                let before = from.map(|t| self.prefix_at(t));
                self.prefix_at(self.now)
                    .iter()
                    .enumerate()
                    .map(move |(i, &total)| std::array::from_fn(|k| total - before[k][i]))
            },
        )
    }

    fn row(tick: usize, count: usize) -> usize {
        tick % (DAY + 1) * count
    }

    fn prefix_at(&self, tick: usize) -> &[u128] {
        let n = self.stations.len();
        let start = Self::row(tick, n);
        &self.prefix[start..start + n]
    }

    /// First cheapest constant reserve from a retained opening through now.
    #[cfg(test)]
    pub(super) fn cheapest_since(&self, start: usize) -> (usize, u128) {
        assert!((1..=DAY).contains(&(self.now - start)));
        self.prefix_at(self.now)
            .iter()
            .zip(self.prefix_at(start))
            .map(|(end, begin)| end - begin)
            .enumerate()
            .min_by_key(|&(_, cost)| cost)
            .unwrap()
    }

    /// Index in the candidate menu, first candidate winning a tie.
    pub(crate) fn favoured_index(&self) -> usize {
        self.favoured_for_rule(self.selector.rule)
    }

    pub(super) fn favoured_for_rule(&self, rule: usize) -> usize {
        self.station(rule, START)
    }

    pub(super) fn lookback_index(&self) -> usize {
        self.selector.rule
    }

    pub(super) fn window(&self) -> usize {
        look(self.selector.rule)
    }

    /// Drop what each lookback's shadow pool has paid, so the next choice
    /// of a lookback to follow ranks them on what they pay from here.
    pub(super) fn forget(&mut self) {
        self.selector.totals = [0; LOOKS];
    }

    /// One tick of every shadow pool, each billed by `bill` from its index,
    /// its pool and its current candidate index.
    pub(crate) fn settle(&mut self, bill: impl FnMut(usize, &mut Pool, usize) -> u128) {
        self.settle_from::<true>(START, bill);
    }

    fn settle_from<const RANK_WINDOWS: bool>(
        &mut self,
        start: usize,
        mut bill: impl FnMut(usize, &mut Pool, usize) -> u128,
    ) {
        let n = self.stations.len();
        if RANK_WINDOWS {
            // Each shadow acts before learning this minute's cost.
            let choices = self.choices(std::array::from_fn::<_, LOOKS, _>(|i| i), start);
            self.selector
                .observe(|i, pool| bill(n + i, pool, choices[i]));
        }
        self.close::<RANK_WINDOWS>(|i, pool| bill(i, pool, i));
    }

    fn close<const RANK_WINDOWS: bool>(&mut self, mut bill: impl FnMut(usize, &mut Pool) -> u128) {
        let n = self.stations.len();
        let current = Self::row(self.now, n);
        self.now += 1;
        let following = Self::row(self.now, n);
        let (head, tail) = self.prefix.split_at_mut(current.max(following));
        let (previous, next) = if current < following {
            (&head[current..], &mut tail[..n])
        } else {
            (&tail[..n], &mut head[..n])
        };
        for (i, ((pool, &total), dst)) in
            self.stations.iter_mut().zip(previous).zip(next).enumerate()
        {
            *dst = total + bill(i, pool);
        }
        if RANK_WINDOWS && self.now.is_multiple_of(DAY) {
            self.selector.renew();
        }
    }

    pub(super) fn observe_on(
        &mut self,
        menu: &[u64],
        start: usize,
        jobs: u64,
        warm: u64,
        price: u64,
    ) {
        self.observe_menu::<true>(menu, start, jobs, warm, price);
    }

    /// A known window needs station histories but no window shadows.
    pub(super) fn observe_stations(&mut self, menu: &[u64], jobs: u64, warm: u64, price: u64) {
        self.observe_menu::<false>(menu, START, jobs, warm, price);
    }

    fn observe_menu<const RANK_WINDOWS: bool>(
        &mut self,
        menu: &[u64],
        start: usize,
        jobs: u64,
        warm: u64,
        price: u64,
    ) {
        let t = self.now;
        self.settle_from::<RANK_WINDOWS>(start, |_, pool, i| {
            step(pool, menu[i], warm, t, jobs).cost(price)
        });
    }
}

impl Cursor {
    pub(crate) fn favoured(&self) -> u64 {
        STATIONS[self.favoured_index()]
    }

    pub(crate) fn observe(&mut self, jobs: u64, warm: u64, price: u64) {
        self.observe_on(&STATIONS, START, jobs, warm, price);
    }

    pub(crate) fn catch_up(&mut self, target: usize, jobs: &[u64], warm: u64, price: u64) -> u64 {
        for &count in &jobs[self.now..target] {
            self.observe(count, warm, price);
        }
        self.favoured()
    }
}
#[derive(Clone, Copy)]
pub(crate) struct Reading {
    // Emitted together before service: present backlog including arrivals, and
    // the previous completed input minute (for updating the shadow pools).
    pub(crate) waiting: u64,
    pub(crate) previous: Option<u64>,
}

pub(crate) struct Decision {
    shadow: Cursor,
    pub(super) spare: u64,
}

impl Decision {
    pub(crate) fn new(warm: u64) -> Self {
        Self {
            shadow: Cursor::new(warm),
            spare: STATIONS[START],
        }
    }

    pub(crate) fn tick(
        &mut self,
        held: u64,
        reading: Option<Reading>,
        warm: u64,
        price: u64,
    ) -> u64 {
        let Some(r) = reading else { return held };
        if let Some(arrived) = r.previous {
            self.shadow.observe(arrived, warm, price);
            if self.shadow.now >= DAY {
                self.spare = self.shadow.favoured();
            }
        }
        station(self.spare, held, r.waiting)
    }
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(crate) struct Bill {
    pub(crate) rent: u64,
    pub(crate) wait: u64,
    pub(crate) grow: u64,
    pub(crate) shrink: u64,
}
impl Bill {
    pub(crate) fn priced(self, moving: u64) -> u64 {
        self.rent + self.wait + moving * (self.grow + self.shrink)
    }
}

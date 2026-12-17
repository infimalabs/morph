//! A reserve menu measured from the warm-up day and re-centred on an end that wins.
use super::nasa::{self, study};
use super::{FIRST, LOOKS, MOVES, Pool, Score, WARM, daily, fixed_run, lookback, replay, step};
use crate::DAY;
use crate::trials::recording;
use crate::trials::throttle::{WindowSelector, look};
use morph::cubic::{CubicStep, Orientation::Forward};
use morph::paid_read::{ReadValue, price_read};
use std::fmt::Write;

pub(crate) mod adjacent;
pub(crate) mod beam;
pub(crate) mod full_grid;
pub(crate) mod matched;
#[cfg(test)]
mod opening;
pub(crate) mod priced;

/// Where a ladder's five rungs sit between the end factors of the kernel's stations.
#[derive(Clone, Copy)]
pub(super) enum Placement {
    /// The forward factors at charges −2 to 2.
    Cubic,
    /// Even steps between the same two end factors.
    Uniform,
    /// Even integer rungs on the cubic ladder's rounded, deduplicated envelope.
    MatchedUniform,
    /// Five consecutive indices on one absolute plastic beam: index k holds
    /// round(ρ^k), k ≥ 0, and no reference scale enters.
    Beam,
}

impl Placement {
    fn ruler(self) -> Ruler {
        if matches!(self, Self::Beam) {
            return Ruler::Absolute(beam::PowerBeam::new());
        }
        Ruler::Relative(self.factors())
    }

    fn factors(self) -> [f64; 5] {
        let cubic = [-2.0, -1.0, 0.0, 1.0, 2.0].map(|charge| {
            let step = CubicStep::new(charge, Forward).expect("a charge within two");
            step.scale().factor().expect("a finite factor")
        });
        match self {
            Self::Uniform => {
                let (low, high) = (cubic[0], cubic[4]);
                std::array::from_fn(|k| low + (high - low) * k as f64 / 4.0)
            }
            _ => cubic,
        }
    }
}

/// When a derived menu moves to an adjacent ladder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Moves {
    /// The starting ladder stays.
    Hold,
    /// A winning end re-centres at once; both adjacent ladders stay live.
    Edge,
    /// Move at midnight only for a strictly cheaper adjacent window.
    Window,
    /// At midnight only, when the completed-day ledger pays the discovery.
    Priced,
    /// At midnight only, when the adjacent ladder's own issued actions,
    /// shadowed all day beside the acting ones, pay the discovery and `Gate`.
    Adjacent(Gate),
}

/// What a midnight purchase must show beyond a strict fee-adjusted gain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Gate {
    /// Nothing more.
    Gain,
    /// `price_read` over the three columns also buys at the fee.
    Read,
    /// Read newest day first, every running fee-adjusted gain stays positive.
    Backward,
}

/// One direction's historical case at a midnight. Cells are hundredths of a
/// bill unit; every completed day since the ladder was placed has mass one;
/// the fee is the move's missing candidate-minutes at one hundredth each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Quote {
    /// Summed stay and direction columns.
    pub(super) stay: u64,
    pub(super) moved: u64,
    pub(super) fee: u64,
    pub(super) days: u64,
    /// `price_read` over the stay, down and up columns at this fee: naming
    /// the day is perfect information about these rows only.
    pub(super) read: ReadValue,
    /// Every suffix of the rows, newest first, gains more than its fee.
    pub(super) backward: bool,
}

impl Quote {
    /// `column` is 1 for down, 2 for up; `None` with no completed day.
    pub(super) fn new(rows: &[[u64; 3]], column: usize, fee: u64) -> Option<Self> {
        let days = rows.len() as u64;
        let read = price_read(rows, days, fee)?;
        let sum = |c: usize| rows.iter().map(|row| row[c]).sum();
        let mut running = 0;
        let backward = rows.iter().rev().all(|row| {
            running += i128::from(row[0]) - i128::from(row[column]) - i128::from(fee);
            running > 0
        });
        Some(Self {
            stay: sum(0),
            moved: sum(column),
            fee,
            days,
            read,
            backward,
        })
    }

    /// Stay minus the direction minus the fee charged on every day of mass:
    /// the same normalization `price_read` applies to its fee.
    pub(super) fn advantage(&self) -> i128 {
        i128::from(self.stay)
            - i128::from(self.moved)
            - i128::from(self.fee) * i128::from(self.days)
    }

    pub(super) fn passes(&self, gate: Gate) -> bool {
        self.advantage() > 0
            && match gate {
                Gate::Gain => true,
                Gate::Read => self.read.buy,
                Gate::Backward => self.backward,
            }
    }
}

/// The direction a midnight purchase takes, 0 down and 1 up: the larger
/// strict fee-adjusted advantage among quotes that pass `gate`, down on a tie.
pub(super) fn purchase(quotes: [Option<Quote>; 2], gate: Gate) -> Option<usize> {
    (0..2)
        .filter(|&d| quotes[d].is_some_and(|q| q.passes(gate)))
        .max_by_key(|&d| (quotes[d].unwrap().advantage(), std::cmp::Reverse(d)))
}

/// One midnight of a midnight-moving menu: the direction the rule in force
/// pointed at, the day's ledger row, both quotes and the direction bought.
#[derive(Clone, Copy, Debug)]
pub(super) struct Receipt {
    pub(super) minute: usize,
    /// The acting ladder's middle through the day; tests replay its
    /// neighbours apart.
    #[cfg_attr(not(test), expect(dead_code))]
    middle: Center,
    pub(super) pointed: Option<usize>,
    /// Hundredths: issued actions, then the down and up columns.
    pub(super) row: [u64; 3],
    /// Hundredths: the acting ladder's bottom and top rungs over the day.
    pub(super) ends: [u64; 2],
    /// Neighbour work (shared rungs counted once), already in the work bill.
    pub(super) beside_online: usize,
    pub(super) beside_discovery: usize,
    pub(super) quotes: [Option<Quote>; 2],
    pub(super) bought: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Center {
    Scale(f64),
    Index(usize),
}

enum Ruler {
    Relative([f64; 5]),
    Absolute(beam::PowerBeam),
}

/// Distinct whole reserves nearest `middle` times each factor, ascending.
fn ladder(factors: &[f64; 5], middle: f64) -> Vec<u64> {
    let mut rungs: Vec<u64> = factors
        .iter()
        .map(|factor| (middle * factor).round() as u64)
        .collect();
    rungs.dedup();
    rungs
}

/// One candidate reserve's shadow pool, run from minute zero.
#[cfg_attr(test, derive(Clone))]
struct Rung {
    reserve: u64,
    pool: Pool,
    seen: usize,
    /// Only one day of prefix differences can enter a lookback.
    prefix: Box<[u128]>,
}

impl Rung {
    fn cost_between(&self, before: usize, after: usize) -> u128 {
        self.prefix[after] - self.prefix[before]
    }

    fn advance(&mut self, jobs: u64, warm: u64, price: u64) {
        let cost = step(&mut self.pool, self.reserve, warm, self.seen, jobs).cost(price);
        self.record(cost);
    }

    fn record(&mut self, cost: u128) {
        let total = self.prefix[self.seen % (DAY + 1)] + cost;
        self.seen += 1;
        self.prefix[self.seen % (DAY + 1)] = total;
    }

    /// Advance through every completed minute this shadow has not seen.
    fn catch_up(&mut self, arrivals: &[u64], warm: u64, price: u64) -> usize {
        let from = self.seen;
        // Older minutes affect the physical state, but every live window
        // subtracts their bill. Start a fresh prefix at the common boundary.
        let before_window = arrivals.len().saturating_sub(DAY);
        if from < before_window {
            for &jobs in &arrivals[from..before_window] {
                step(&mut self.pool, self.reserve, warm, self.seen, jobs);
                self.seen += 1;
            }
            self.prefix[self.seen % (DAY + 1)] = 0;
        }
        for &jobs in &arrivals[self.seen..] {
            self.advance(jobs, warm, price);
        }
        arrivals.len() - from
    }
}

/// The lookback selector over a ladder derived from day one. A winning end
/// re-centres the ladder on itself as `moves` allows; a bottom end at the zero
/// floor stays put.
pub(super) struct Derived {
    ruler: Ruler,
    placement: Placement,
    moves: Moves,
    warm: u64,
    price: u64,
    arrivals: Vec<u64>,
    /// Minutes every live shadow has been advanced through.
    now: usize,
    middle: Center,
    rungs: Vec<Rung>,
    /// The acting ladder, ascending.
    ladder: Vec<usize>,
    /// Down and up comparison rungs, kept by the strict-window control and
    /// by `Adjacent`, whose neighbours run their own selectors.
    neighbors: [Vec<usize>; 2],
    /// Rungs advanced every minute.
    live: Vec<usize>,
    selector: WindowSelector,
    side_selectors: [Option<WindowSelector>; 2],
    spare: u64,
    /// Shadow steps taken as minutes arrive.
    pub(super) online: usize,
    /// Shadow steps replaying completed minutes for rungs that join.
    pub(super) discovery: usize,
    pub(super) recentred: usize,
    /// The lowest and highest reserve any acting ladder offered.
    pub(super) reach: (u64, u64),
    /// The lookback chosen at each midnight, in minutes.
    pub(super) windows: Vec<usize>,
    /// The bill, so far today, of the rung each issued action named.
    issued: u128,
    /// The bill, so far today, of the rung each neighbour's issued action named.
    beside: [u128; 2],
    /// Neighbour work since the last receipt.
    beside_online: usize,
    beside_discovery: usize,
    /// Completed days on the acting ladder since it was placed, in hundredths:
    /// issued actions, then the down and up columns.
    ledger: Vec<[u64; 3]>,
    /// Every scored midnight of a midnight-moving menu.
    pub(super) receipts: Vec<Receipt>,
}

impl Derived {
    pub(super) fn new(placement: Placement, moves: Moves, warm: u64, price: u64) -> Self {
        Self {
            ruler: placement.ruler(),
            placement,
            moves,
            warm,
            price,
            arrivals: Vec::new(),
            now: 0,
            middle: match placement {
                Placement::Beam => Center::Index(2),
                _ => Center::Scale(0.0),
            },
            rungs: Vec::new(),
            neighbors: Default::default(),
            ladder: Vec::new(),
            live: Vec::new(),
            selector: WindowSelector::new(warm),
            side_selectors: [None, None],
            spare: FIRST,
            online: 0,
            discovery: 0,
            recentred: 0,
            reach: (u64::MAX, 0),
            windows: Vec::new(),
            issued: 0,
            beside: [0; 2],
            beside_online: 0,
            beside_discovery: 0,
            ledger: Vec::new(),
            receipts: Vec::new(),
        }
    }

    /// Reserves this selector has kept a shadow for.
    pub(super) fn rungs(&self) -> usize {
        self.rungs.len()
    }

    pub(super) fn choose(&mut self, previous: Option<u64>) -> u64 {
        let Some(count) = previous else {
            return self.spare;
        };
        self.arrivals.push(count);
        let arrived = self.arrivals.len();
        if arrived < DAY {
            return self.spare;
        }
        if arrived == DAY {
            // No scored minute can reach the starting ladder.
            let total = self.arrivals.iter().sum::<u64>();
            self.place_start(total);
            for _ in 0..DAY {
                self.discovery += self.advance();
            }
            self.beside_discovery += std::mem::take(&mut self.beside_online);
            // The warm-up day issued the first spare, not a ladder rung.
            self.issued = 0;
            self.beside = [0; 2];
        } else {
            self.online += self.advance();
            if self.now.is_multiple_of(DAY) {
                match self.moves {
                    Moves::Window => {
                        if let Some(d) = self.cheaper_neighbor() {
                            self.recentre(d);
                        }
                    }
                    Moves::Priced | Moves::Adjacent(_) => self.midnight(),
                    _ => {}
                }
            }
        }
        let reserve = self.chosen_reserve();
        self.spare = reserve;
        if self.moves == Moves::Edge
            && let Some(up) = self.pointed(reserve)
        {
            let next = self.shifted(self.middle, up == 1);
            if next != self.middle {
                self.recentred += 1;
                self.place(next);
            }
        }
        self.spare
    }

    /// The end `reserve` sits at, 0 bottom and 1 top; a zero bottom is no end.
    fn pointed(&self, reserve: u64) -> Option<usize> {
        let bottom = self.rungs[self.ladder[0]].reserve;
        let top = self.rungs[self.ladder[self.ladder.len() - 1]].reserve;
        if reserve == top {
            Some(1)
        } else if reserve == bottom && bottom > 0 {
            Some(0)
        } else {
            None
        }
    }

    /// All three minima use the same completed window of the rule just renewed.
    /// Strict improvement keeps the current ladder on a tie; down wins a tie
    /// between improving neighbors.
    fn cheaper_neighbor(&self) -> Option<usize> {
        let before = (self.now - look(self.selector.rule)) % (DAY + 1);
        let after = self.now % (DAY + 1);
        let best = |ids: &[usize]| {
            ids.iter()
                .map(|&i| self.rungs[i].cost_between(before, after))
                .min()
                .unwrap()
        };
        let stay = best(&self.ladder);
        self.neighbors
            .iter()
            .map(|ids| best(ids))
            .enumerate()
            .filter(|&(_, bill)| bill < stay)
            .min_by_key(|&(_, bill)| bill)
            .map(|(d, _)| d)
    }

    fn recentre(&mut self, d: usize) {
        self.recentred += 1;
        self.place(self.shifted(self.middle, d == 1));
    }

    /// Price a completed day and move if the quote buys. A move starts a fresh
    /// ledger, since its columns name the ends or neighbours of the acting
    /// ladder.
    fn midnight(&mut self) {
        let (after, before) = (self.now % (DAY + 1), (self.now - DAY) % (DAY + 1));
        let day = |i: usize| self.rungs[i].prefix[after] - self.rungs[i].prefix[before];
        let ends = [self.ladder[0], self.ladder[self.ladder.len() - 1]];
        let fixed = ends.map(day);
        let beside = std::mem::take(&mut self.beside);
        let sides = match self.moves {
            Moves::Adjacent(_) => beside,
            _ => fixed,
        };
        let cents =
            |bill: u128| u64::try_from(100 * bill).expect("a day's bill in hundredths fits u64");
        let row = [std::mem::take(&mut self.issued), sides[0], sides[1]].map(cents);
        // An unavailable move is not a zero-cost alternative for price_read.
        let mut legal = row;
        if matches!(self.moves, Moves::Adjacent(_)) {
            for (d, side) in self.side_selectors.iter().enumerate() {
                if side.is_none() {
                    legal[d + 1] = row[0];
                }
            }
        }
        self.ledger.push(legal);
        let pointed = self.pointed(self.chosen_reserve());
        let mut quotes = [None; 2];
        for (d, (quote, next)) in quotes.iter_mut().zip(self.beyond(self.middle)).enumerate() {
            let Some(next) = next else {
                continue;
            };
            let fee = self.missing(next) as u64;
            *quote = Quote::new(&self.ledger, d + 1, fee);
        }
        let bought = match self.moves {
            Moves::Adjacent(gate) => purchase(quotes, gate),
            _ => purchase(quotes, Gate::Read),
        };
        self.receipts.push(Receipt {
            minute: self.now,
            middle: self.middle,
            pointed,
            row,
            ends: fixed.map(cents),
            beside_online: std::mem::take(&mut self.beside_online),
            beside_discovery: std::mem::take(&mut self.beside_discovery),
            quotes,
            bought,
        });
        if let Some(d) = bought {
            let before = self.discovery;
            if matches!(self.moves, Moves::Adjacent(_)) {
                // The purchased ladder keeps its trained paths, not just today's winner.
                self.selector = self.side_selectors[d].take().unwrap();
            }
            self.recentre(d);
            let fee = quotes[d].unwrap().fee;
            assert_eq!(
                (self.discovery - before) as u64,
                fee,
                "the fee is the replay charged"
            );
            self.ledger.clear();
        }
    }

    /// The middles of the ladders below and above `middle`; none below a zero
    /// bottom or where the shift stays put.
    fn beyond(&mut self, middle: Center) -> [Option<Center>; 2] {
        let floor = self.acting(middle)[0] == 0;
        [false, true].map(|up| {
            let next = self.shifted(middle, up);
            (next != middle && (up || !floor)).then_some(next)
        })
    }

    /// The distinct reserves a ladder placed at `middle` keeps live.
    fn joining(&mut self, middle: Center) -> Vec<u64> {
        let mut live = self.acting(middle);
        if matches!(self.moves, Moves::Adjacent(_)) {
            for next in self.beyond(middle).into_iter().flatten() {
                for reserve in self.acting(next) {
                    if !live.contains(&reserve) {
                        live.push(reserve);
                    }
                }
            }
        }
        live
    }

    /// Candidate-minutes the ladder around `middle`, with any neighbours it
    /// keeps live, has not seen: whole history for a new reserve, the gap
    /// since it went dormant for a returning one, nothing for a live one.
    fn missing(&mut self, middle: Center) -> usize {
        let now = self.now;
        self.joining(middle)
            .into_iter()
            .map(|reserve| {
                self.rungs
                    .iter()
                    .find(|rung| rung.reserve == reserve)
                    .map_or(now, |rung| now - rung.seen)
            })
            .sum()
    }

    /// The acting reserves around `middle`, ascending.
    fn acting(&mut self, middle: Center) -> Vec<u64> {
        let mut acting = self.window(middle);
        if matches!(self.placement, Placement::MatchedUniform) {
            matched::evenly_space(&mut acting);
        }
        acting
    }

    fn place_start(&mut self, total: u64) {
        let center = match &mut self.ruler {
            Ruler::Absolute(beam) => Center::Index(beam.nearest(total, DAY as u64)),
            Ruler::Relative(_) => Center::Scale(total as f64 / DAY as f64),
        };
        self.place(center);
    }

    /// The middle of the adjacent ladder centred on the top or bottom end. On
    /// the beam that is two indices along, never below the first full window.
    fn shifted(&self, middle: Center, up: bool) -> Center {
        match (&self.ruler, middle) {
            (Ruler::Absolute(_), Center::Index(k)) => {
                Center::Index(if up { k + 2 } else { (k - 2).max(2) })
            }
            (Ruler::Relative(factors), Center::Scale(middle)) => {
                Center::Scale(middle * factors[if up { 4 } else { 0 }])
            }
            _ => unreachable!("center matches ruler"),
        }
    }

    /// The distinct reserves of the ladder around `middle`, ascending.
    fn window(&mut self, middle: Center) -> Vec<u64> {
        match (&mut self.ruler, middle) {
            (Ruler::Absolute(beam), Center::Index(k)) => beam.window(k),
            (Ruler::Relative(factors), Center::Scale(middle)) => ladder(factors, middle),
            _ => unreachable!("center matches ruler"),
        }
    }

    fn rung(&mut self, reserve: u64) -> usize {
        self.rungs
            .iter()
            .position(|rung| rung.reserve == reserve)
            .unwrap_or_else(|| {
                self.rungs.push(Rung {
                    reserve,
                    pool: Pool::with_warmup(self.warm as usize),
                    seen: 0,
                    prefix: vec![0; DAY + 1].into_boxed_slice(),
                });
                self.rungs.len() - 1
            })
    }

    fn place(&mut self, middle: Center) {
        let visited = self.rungs.len();
        self.middle = middle;
        let acting = self.acting(middle);
        self.reach = (
            self.reach.0.min(acting[0]),
            self.reach.1.max(acting[acting.len() - 1]),
        );
        self.ladder = acting
            .into_iter()
            .map(|reserve| self.rung(reserve))
            .collect();
        self.live.clone_from(&self.ladder);
        if matches!(self.moves, Moves::Edge | Moves::Window | Moves::Adjacent(_)) {
            let beyond = self.beyond(middle);
            for up in [true, false] {
                let d = usize::from(up);
                let center = self.shifted(middle, up);
                let menu = match self.moves {
                    Moves::Edge => self.window(center),
                    Moves::Window => self.acting(center),
                    _ => beyond[d].map_or_else(Vec::new, |next| self.acting(next)),
                };
                self.neighbors[d].clear();
                for reserve in menu {
                    let i = self.rung(reserve);
                    if self.moves != Moves::Edge {
                        self.neighbors[d].push(i);
                    }
                    if !self.live.contains(&i) {
                        self.live.push(i);
                    }
                }
            }
        }
        if matches!(self.moves, Moves::Adjacent(_)) {
            self.side_selectors = self
                .neighbors
                .each_ref()
                .map(|ids| (!ids.is_empty()).then(|| WindowSelector::new(self.warm)));
        }
        if matches!(self.placement, Placement::Beam) {
            // Only the acting window moves. A visited reserve remains current
            // at the price of one online step per later delivered minute.
            for i in visited..self.rungs.len() {
                let steps =
                    self.rungs[i].catch_up(&self.arrivals[..self.now], self.warm, self.price);
                self.discovery += steps;
                self.beside_discovery += steps * usize::from(self.only_beside(i));
            }
            self.live.clear();
            self.live.extend(0..self.rungs.len());
            return;
        }
        for k in 0..self.live.len() {
            let i = self.live[k];
            let steps = self.rungs[i].catch_up(&self.arrivals[..self.now], self.warm, self.price);
            self.discovery += steps;
            self.beside_discovery += steps * usize::from(self.only_beside(i));
        }
    }

    /// Rung `i` is live for an `Adjacent` neighbour's sake alone.
    fn only_beside(&self, i: usize) -> bool {
        matches!(self.moves, Moves::Adjacent(_))
            && !self.ladder.contains(&i)
            && self.neighbors.iter().any(|n| n.contains(&i))
    }

    /// The ladder position a lookback rule would act at now: the rung nearest
    /// day one's reserve before any minute, else the cheapest over the rule's
    /// window, the smaller reserve on a tie.
    fn choices<const K: usize>(&self, rules: [usize; K]) -> [usize; K] {
        self.choices_on(&self.ladder, rules)
    }

    fn choices_on<const K: usize>(&self, ladder: &[usize], rules: [usize; K]) -> [usize; K] {
        WindowSelector::choices(
            self.now,
            rules,
            || {
                ladder
                    .iter()
                    .enumerate()
                    .min_by_key(|&(_, &i)| self.rungs[i].reserve.abs_diff(FIRST))
                    .unwrap()
                    .0
            },
            |from| {
                let before = from.map(|t| t % (DAY + 1));
                let after = self.now % (DAY + 1);
                ladder.iter().map(move |&i| {
                    std::array::from_fn(|k| self.rungs[i].cost_between(before[k], after))
                })
            },
        )
    }

    fn chosen_reserve(&self) -> u64 {
        self.rungs[self.ladder[self.choices([self.selector.rule])[0]]].reserve
    }

    /// One minute of every rule's shadow and every live rung, each rule acting
    /// before it learns the minute's cost. Returns the shadow steps taken.
    fn advance(&mut self) -> usize {
        self.advance_observing(|_| {})
    }

    fn advance_observing(&mut self, acted: impl FnMut(usize)) -> usize {
        self.advance_count(self.arrivals[self.now], acted)
    }

    fn advance_count(&mut self, jobs: u64, mut acted: impl FnMut(usize)) -> usize {
        let t = self.now;
        let choices = self.choices(std::array::from_fn::<_, LOOKS, _>(|i| i));
        let issued = self.ladder[choices[self.selector.rule]];
        let beside: [Option<[usize; LOOKS]>; 2] = [0, 1].map(|d| {
            self.side_selectors[d].as_ref().map(|_| {
                let ids = &self.neighbors[d];
                self.choices_on(ids, std::array::from_fn(|i| i))
                    .map(|i| ids[i])
            })
        });
        self.selector.observe(|i, pool| {
            let rung = self.ladder[choices[i]];
            acted(rung);
            step(pool, self.rungs[rung].reserve, self.warm, t, jobs).cost(self.price)
        });
        let mut side_work = 0;
        let mut side_issued = [None; 2];
        for (d, (selector, choices)) in self.side_selectors.iter_mut().zip(beside).enumerate() {
            if let (Some(selector), Some(choices)) = (selector, choices) {
                side_issued[d] = Some(choices[selector.rule]);
                selector.observe(|i, pool| {
                    step(pool, self.rungs[choices[i]].reserve, self.warm, t, jobs).cost(self.price)
                });
                side_work += LOOKS;
            }
        }
        self.beside_online += side_work;
        for k in 0..self.live.len() {
            let i = self.live[k];
            self.rungs[i].advance(jobs, self.warm, self.price);
            self.beside_online += usize::from(self.only_beside(i));
        }
        let minute = |i: usize| self.rungs[i].cost_between(t % (DAY + 1), (t + 1) % (DAY + 1));
        if matches!(self.moves, Moves::Priced | Moves::Adjacent(_)) {
            self.issued += minute(issued);
        }
        for (total, rung) in self.beside.iter_mut().zip(side_issued) {
            *total += rung.map_or(0, minute);
        }
        self.now += 1;
        if self.now.is_multiple_of(DAY) {
            self.selector.renew();
            for selector in self.side_selectors.iter_mut().flatten() {
                selector.renew();
            }
            self.windows.push(look(self.selector.rule));
        }
        LOOKS + self.live.len() + side_work
    }
}

/// Replay one carried pool under a derived menu. The score counts online
/// shadow steps; the selector keeps discovery work and coverage.
pub(super) fn run(
    jobs: &[u64],
    warm: u64,
    price: u64,
    placement: Placement,
    moves: Moves,
) -> (Score, Derived) {
    let mut rule = Derived::new(placement, moves, warm, price);
    let service = replay(jobs, warm, |_, previous, _| rule.choose(previous));
    (Score::new(service, price, rule.online), rule)
}

/// One arm's service and the shadow work that chose it.
#[derive(Clone, Copy, Default)]
struct Arm {
    /// Shadow steps here count only online work.
    score: Score,
    discovery: usize,
}

impl Arm {
    /// The bill plus 0.01 per shadow step, in hundredths.
    fn charged(&self) -> u128 {
        100 * self.score.bill + (self.score.shadow_steps + self.discovery) as u128
    }

    fn add(&mut self, other: Self) {
        self.score.add(other.score);
        self.discovery += other.discovery;
    }
}

fn hundredths(value: u128) -> String {
    format!("{}.{:02}", value / 100, value % 100)
}

const FAMILY: [(&str, Placement, Moves); 3] = [
    ("derived", Placement::Cubic, Moves::Edge),
    ("one-scale", Placement::Cubic, Moves::Hold),
    ("uniform", Placement::Uniform, Moves::Edge),
];
const FIVE: &str = "five lookback";

/// Score every arm in the 16 cases; print each case, then the totals.
fn table(trace: &str, jobs: &[u64], fixed: Option<u64>) -> Vec<(String, Arm)> {
    let wide = format!("0-{}", study::WIDE[study::WIDE.len() - 1]);
    let mut totals: Vec<(String, Arm)> = Vec::new();
    println!(
        "{trace} | warm-up | move price | arm | bill | waiting | online steps | discovery steps | charged | reach | re-centred | rungs kept | midnight lookbacks"
    );
    for warm in WARM {
        for price in MOVES {
            let mut arms: Vec<(String, Arm, String)> = Vec::new();
            for (name, placement, moves) in FAMILY {
                let (score, rule) = run(jobs, warm, price, placement, moves);
                let (low, high) = rule.reach;
                let mut windows = String::new();
                for (day, window) in rule.windows.iter().enumerate() {
                    let sep = if day == 0 { "" } else { "/" };
                    write!(windows, "{sep}{window}").unwrap();
                }
                let coverage = format!(
                    "{low}-{high} | {} | {} | {windows}",
                    rule.recentred,
                    rule.rungs()
                );
                let arm = Arm {
                    score,
                    discovery: rule.discovery,
                };
                arms.push((name.into(), arm, coverage));
            }
            let five = lookback(jobs, warm, price, &study::FIVE);
            arms.push((FIVE.into(), Arm::from(five), "7-24 | - | 5 | -".into()));
            if let Some(reserve) = fixed {
                let held = Score::new(fixed_run(jobs, warm, reserve), price, 0);
                let coverage = format!("{reserve}-{reserve} | - | 0 | -");
                arms.push((format!("fixed {reserve}"), Arm::from(held), coverage));
                for (name, score) in [
                    ("wide lookback", lookback(jobs, warm, price, &study::WIDE)),
                    ("wide daily", daily(jobs, warm, price, &study::WIDE)),
                ] {
                    let coverage = format!("{wide} | - | {} | -", study::WIDE.len());
                    arms.push((name.into(), Arm::from(score), coverage));
                }
            }
            if totals.is_empty() {
                totals = arms
                    .iter()
                    .map(|(name, ..)| (name.clone(), Arm::default()))
                    .collect();
            }
            for ((name, arm, coverage), (_, total)) in arms.into_iter().zip(&mut totals) {
                let Arm { score, discovery } = arm;
                println!(
                    "{trace} | {warm} | {price} | {name} | {} | {} | {} | {discovery} | {} | {coverage}",
                    score.bill,
                    score.service.waited,
                    score.shadow_steps,
                    hundredths(arm.charged())
                );
                total.add(arm);
            }
        }
    }
    println!("{trace} totals | arm | bill | waiting | online steps | discovery steps | charged");
    for (name, arm) in &totals {
        let Arm { score, discovery } = arm;
        println!(
            "{trace} totals | {name} | {} | {} | {} | {discovery} | {}",
            score.bill,
            score.service.waited,
            score.shadow_steps,
            hundredths(arm.charged())
        );
    }
    totals
}

impl From<Score> for Arm {
    fn from(score: Score) -> Self {
        Self {
            score,
            discovery: 0,
        }
    }
}

/// Arms whose charged total the derived arm fails to undercut: strictly, or
/// with a tie allowed.
fn unbeaten<'a>(totals: &'a [(String, Arm)], rivals: &[&str], strict: bool) -> Vec<&'a str> {
    let charged = |name: &str| {
        let (_, arm) = totals.iter().find(|(arm, _)| arm == name).unwrap();
        arm.charged()
    };
    let derived = charged(FAMILY[0].0);
    totals
        .iter()
        .map(|(name, _)| name.as_str())
        .filter(|name| rivals.contains(name))
        .filter(|&name| derived > charged(name) || (strict && derived == charged(name)))
        .collect()
}

pub(crate) fn print() -> Result<(), String> {
    let google = crate::google_minutes()?;
    let earth = super::helios()?;
    let training = recording::counts(study::TRAIN)?;
    let holdout = recording::counts(study::HOLDOUT)?;
    let august = recording::counts(recording::AUGUST[0])?;
    println!(
        "Derived menus: the kernel's five cubic stations times the warm-up day's mean arrivals per minute, re-centred on a winning end, under the lookback selector. Day one at 15 spare, then through drain; no final retirement. Charged adds 0.01 per shadow step."
    );
    let mut regressed = Vec::new();
    for (trace, jobs) in [("Google", &google), ("Helios", &earth)] {
        let totals = table(trace, jobs, None);
        let holds = unbeaten(&totals, &[FIVE], false).is_empty();
        let verdict = if holds { "holds" } else { "fails" };
        println!("{trace} non-regression, derived charged at most five lookback: {verdict}");
        if !holds {
            regressed.push(trace);
        }
    }
    let (reserve, _) = nasa::select(&training);
    table("NASA July 8–14, retrospective", &holdout, Some(reserve));
    let totals = table("NASA August 5–11, scored once", &august, Some(reserve));
    let fixed = format!("fixed {reserve}");
    let missed = unbeaten(&totals, &[&fixed, FIVE, FAMILY[1].0, FAMILY[2].0], true);
    println!(
        "August, derived charged strictly below fixed {reserve}, five lookback, one-scale and uniform: {}",
        if missed.is_empty() { "holds" } else { "fails" }
    );
    if regressed.is_empty() && missed.is_empty() {
        println!("Promotion: the stock stations become the derived menu.");
    } else {
        println!(
            "Promotion: none; the stock stations stay. Not undercut in August: {}. Regressed on: {}.",
            listed(&missed),
            listed(&regressed)
        );
    }
    Ok(())
}

fn listed(names: &[&str]) -> String {
    if names.is_empty() {
        "none".into()
    } else {
        names.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trials::throttle::STATIONS;
    use crate::{MOVES, WARM};

    #[test]
    fn fifteen_a_minute_derives_the_five_stations_and_the_same_lookback_bills() {
        assert_eq!(ladder(&Placement::Cubic.factors(), 15.0), STATIONS);
        let mut jobs = crate::tests::stimulus(2 * DAY);
        jobs[..DAY].fill(15);
        for warm in WARM {
            for price in MOVES {
                let (score, rule) = run(&jobs, warm, price, Placement::Cubic, Moves::Hold);
                let stock = super::super::lookback(&jobs, warm, price, &STATIONS);
                assert_eq!(score.bill, stock.bill, "warm-up {warm}, move price {price}");
                assert_eq!(rule.online + rule.discovery, stock.shadow_steps);
            }
        }
    }

    #[test]
    fn no_scored_minute_changes_the_starting_ladder() {
        let mut jobs: Vec<u64> = (0..DAY as u64 + 5).map(|t| t % 31).collect();
        let starting = |jobs: &[u64]| {
            let mut rule = Derived::new(Placement::Cubic, Moves::Hold, 1, 4);
            for &count in &jobs[..DAY] {
                rule.choose(Some(count));
            }
            let ladder: Vec<u64> = rule.ladder.iter().map(|&i| rule.rungs[i].reserve).collect();
            ladder
        };
        let before = starting(&jobs);
        let mean = jobs[..DAY].iter().sum::<u64>() as f64 / DAY as f64;
        jobs[DAY..].fill(1_000_000);
        assert_eq!(starting(&jobs), before);
        assert_eq!(before, ladder(&Placement::Cubic.factors(), mean));
    }

    #[test]
    fn a_winning_top_re_centres_onto_reserves_the_one_scale_ladder_lacks() {
        // Bursts that idle workers absorb only if they were kept, ready.
        let mut jobs = vec![10; DAY];
        jobs.extend((0..DAY).map(|t| if t % 5 == 0 { 100 } else { 10 }));
        let (fixed, one) = run(&jobs, 10, 16, Placement::Cubic, Moves::Hold);
        let (moved, derived) = run(&jobs, 10, 16, Placement::Cubic, Moves::Edge);
        assert_eq!((one.reach, one.recentred), ((5, 16), 0));
        assert!(derived.reach.1 > 16 && derived.recentred > 0);
        assert!(moved.bill < fixed.bill);
    }

    #[test]
    fn an_idle_warm_up_day_holds_zero_and_never_re_centres() {
        let mut jobs = vec![0; DAY];
        jobs.extend([50; 60]);
        let (_, derived) = run(&jobs, 0, 0, Placement::Cubic, Moves::Edge);
        assert_eq!((derived.reach, derived.recentred), ((0, 0), 0));
    }

    #[test]
    fn uniform_spacing_shares_the_cubic_ends() {
        let (cubic, uniform) = (Placement::Cubic.factors(), Placement::Uniform.factors());
        assert_eq!((uniform[0], uniform[4]), (cubic[0], cubic[4]));
        assert_eq!(ladder(&uniform, 44.94), [20, 33, 47, 60, 73]);
        assert_eq!(ladder(&cubic, 44.94), [20, 31, 45, 60, 73]);
    }
}

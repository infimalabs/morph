use morph::paid_read::prepare_read;

const REPLIES: usize = 5;
const MISTAKE: u64 = 8;
const WAIT: u64 = 4;
pub const ALL: u8 = u8::MAX;
pub const TIMEOUT: usize = REPLIES - 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Check {
    First,
    Second,
    Both,
}

const CHECKS: [Check; 3] = [Check::First, Check::Second, Check::Both];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Route {
    Wait,
    Serial,
    Separate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Move {
    Stop(Route),
    Buy(Check),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rules {
    pub fees: [u64; 3],
    pub half_late: bool,
    pub separate: bool,
}

pub const POSTED: Rules = Rules {
    fees: [1, 1, 5],
    half_late: false,
    separate: true,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct View {
    pub possible: u8,
    pub ticks: u8,
    pub purse: u64,
    first: bool,
    reads: u8,
}

impl View {
    pub const fn start(ticks: u8, purse: u64) -> Self {
        Self {
            possible: ALL,
            ticks,
            purse,
            first: false,
            reads: 0,
        }
    }

    pub fn mass(self) -> u64 {
        self.possible.count_ones().into()
    }

    pub fn worlds(self) -> impl Iterator<Item = usize> {
        (0..8).filter(move |&w| self.possible & (1 << w) != 0)
    }

    pub fn carry(mut self, check: Check, reply: usize, rules: Rules) -> Option<Self> {
        if reply >= REPLIES || reply == TIMEOUT {
            return None;
        }
        self.possible = self
            .worlds()
            .filter(|&w| answer(w, check, rules) == reply)
            .fold(0, |mask, w| mask | (1 << w));
        self.first |= matches!(check, Check::First | Check::Both);
        (self.possible != 0).then_some(self)
    }

    pub fn offered(self, check: Check, rules: Rules) -> bool {
        self.ticks != 0
            && fee(check, rules) <= self.purse
            && match check {
                Check::First => true, // A repeated read is available, but adds no information.
                Check::Second => self.first,
                Check::Both => self.reads == 0,
            }
    }

    pub fn observe(mut self, check: Check, reply: usize, rules: Rules) -> Option<Self> {
        if !self.offered(check, rules) || reply >= REPLIES {
            return None;
        }
        self.ticks -= 1;
        self.reads += 1;
        self.purse -= fee(check, rules);
        self.possible = self
            .worlds()
            .filter(|&w| answer(w, check, rules) == reply)
            .fold(0, |mask, w| mask | (1 << w));
        self.first |= matches!(check, Check::First | Check::Both) && reply != TIMEOUT;
        (self.possible != 0).then_some(self)
    }

    pub fn ordered(self, rules: Rules) -> Option<Check> {
        if self.mass() <= 2 {
            return None;
        }
        let check = if self.first {
            Check::Second
        } else {
            Check::First
        };
        self.offered(check, rules).then_some(check)
    }
}

pub fn fee(check: Check, rules: Rules) -> u64 {
    rules.fees[check as usize]
}

pub fn answer(world: usize, check: Check, rules: Rules) -> usize {
    let pair = world / 2;
    match check {
        Check::First => pair / 2,
        Check::Second if rules.half_late && !world.is_multiple_of(2) => TIMEOUT,
        Check::Second => pair % 2,
        Check::Both => pair,
    }
}

pub fn loss(world: usize, route: Route) -> u64 {
    if route == Route::Wait {
        return WAIT;
    }
    let pair = world / 2;
    let same = pair == 0 || pair == 3;
    if same == (route == Route::Serial) {
        0
    } else {
        MISTAKE
    }
}

#[derive(Debug, Default)]
pub struct Work {
    pub loss_cells: u64,
    pub comparisons: u64,
}

pub type Score = (u64, Move);

pub fn advise(view: View, rules: Rules, depth: u8, work: &mut Work) -> Score {
    if rules.separate {
        price(
            view,
            rules,
            depth,
            [Route::Wait, Route::Serial, Route::Separate],
            work,
        )
    } else {
        price(view, rules, depth, [Route::Wait, Route::Serial], work)
    }
}

fn price<const A: usize>(
    view: View,
    rules: Rules,
    depth: u8,
    routes: [Route; A],
    work: &mut Work,
) -> Score {
    let mass = view.mass();
    let mut totals = [0; A];
    for w in view.worlds() {
        for (total, route) in totals.iter_mut().zip(routes) {
            *total += loss(w, route);
            work.loss_cells += 1;
        }
    }
    let stop_plan = prepare_read::<A, 1>(&[totals], mass).unwrap();
    let stop = stop_plan.at_fee(0).unwrap();
    let mut best = (
        stop.quote().stop,
        Move::Stop(routes[stop.act(|| None).unwrap()]),
    );
    for check in CHECKS
        .into_iter()
        .filter(|&check| depth > 0 && view.offered(check, rules))
    {
        let amount = fee(check, rules);
        let score = if depth == 1 {
            let mut joint = [[0; A]; REPLIES];
            for w in view.worlds() {
                for (cell, route) in joint[answer(w, check, rules)].iter_mut().zip(routes) {
                    *cell += loss(w, route);
                    work.loss_cells += 1;
                }
            }
            let quote = prepare_read::<A, REPLIES>(&joint, mass)
                .unwrap()
                .at_fee(amount)
                .unwrap()
                .quote();
            quote.informed + mass * amount
        } else {
            // An entire continuation is selected under each possible first answer.
            // Its numerator already includes the second fee on that branch only.
            mass * amount
                + (0..REPLIES)
                    .filter_map(|r| view.observe(check, r, rules))
                    .map(|branch| price(branch, rules, depth - 1, routes, work).0)
                    .sum::<u64>()
        };
        work.comparisons += 1;
        best = best.min((score, Move::Buy(check)));
    }
    best
}

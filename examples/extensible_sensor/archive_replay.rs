use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Tape {
    Quiet,
    Change,
    Training,
}

impl Tape {
    fn fine(self, t: usize) -> bool {
        match self {
            Self::Quiet => false,
            Self::Change => (STEP..2 * STEP).contains(&t),
            Self::Training => (8..16).contains(&t),
        }
    }

    pub(super) fn point(self, t: usize) -> u64 {
        [1855, 1856, 1811, 1879][(5 * t + usize::from(self == Self::Training)) % 4]
    }

    pub(super) fn delivery(t: usize) -> Reply {
        match t % 7 {
            0 => Reply::Late,
            1 => Reply::Stale,
            2 => Reply::Silent,
            _ => Reply::Timely,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Policy {
    Held,
    Fixed(Depth),
    Last,
    Clock(usize),
    Adaptive,
    Hindsight([Depth; 3]),
}

const FAST: usize = 1;
const SLOW: usize = 6;
const PRESSURE: i8 = 3;

struct Controller {
    policy: Policy,
    depth: Depth,
    epoch: u8,
    pressure: i8,
    last: Depth,
    period: usize,
    next: usize,
    fresh: bool,
}

impl Controller {
    fn new(policy: Policy) -> Self {
        let depth = match policy {
            Policy::Fixed(depth) => depth,
            Policy::Hindsight(path) => path[0],
            _ => Depth::Band,
        };
        let period = match policy {
            Policy::Clock(period) => period,
            _ => 3,
        };
        Self {
            policy,
            depth,
            epoch: 0,
            pressure: 0,
            last: Depth::Band,
            period,
            next: period,
            fresh: false,
        }
    }

    fn observe(&mut self, goal: Depth, cap: Depth, archive_answered: bool) {
        if !matches!(
            self.policy,
            Policy::Last | Policy::Clock(_) | Policy::Adaptive
        ) {
            return;
        }
        // A cap denial is not a demand that a deeper capture can satisfy.
        if goal == Depth::Fine && cap == Depth::Band {
            return;
        }
        self.last = goal;
        self.fresh = true;
        let evidence = match (goal, archive_answered) {
            (Depth::Fine, false) => 2, // a delivered archive miss
            (Depth::Fine, true) => 1,  // a delivered answer still used the offset
            (Depth::Band, _) => -1,
        };
        self.pressure = (self.pressure + evidence).clamp(-PRESSURE, PRESSURE);
    }

    fn choose(&mut self, t: usize, bill: &mut Bill) {
        let depth = match self.policy {
            Policy::Hindsight(path) => path[t / STEP],
            Policy::Last if self.fresh => {
                self.fresh = false;
                bill.reviews += 1;
                self.last
            }
            Policy::Clock(_) | Policy::Adaptive if t == self.next => {
                bill.reviews += 1;
                let candidate = match self.pressure {
                    2.. => Depth::Fine,
                    ..=-2 => Depth::Band,
                    _ => self.depth,
                };
                if self.policy == Policy::Adaptive {
                    self.period = if candidate == self.depth {
                        (self.period + 1).min(SLOW)
                    } else {
                        FAST
                    };
                }
                self.next = t + self.period;
                candidate
            }
            _ => self.depth,
        };
        if depth != self.depth {
            self.epoch += 1;
            self.depth = depth;
            bill.switches += 1;
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Answer {
    pub(super) due: usize,
    pub(super) source: usize,
    pub(super) archived: bool,
    pub(super) fine: bool,
    pub(super) cap: Depth,
    pub(super) epoch: u8,
    pub(super) depth: Depth,
    pub(super) value: Option<u64>,
}

impl Answer {
    fn new(due: usize, source: usize, archived: bool, fine: bool, cap: Depth, row: Row) -> Self {
        Self {
            due,
            source,
            archived,
            fine,
            cap,
            epoch: row.wire[2],
            depth: row.depth(),
            value: None,
        }
    }

    fn query(self) -> Request {
        match (self.archived, self.fine) {
            (true, true) => Request::Position,
            (false, true) => SPLIT,
            _ => ALIGNED,
        }
    }

    fn solve(&mut self, view: &Chart<'_>, row: Row, suffix: Option<Suffix>) {
        self.value = row.answer(view, self.query(), self.cap, suffix);
    }
}

struct Pending {
    row: Row,
    answer: Answer,
    delivery: Option<(usize, Suffix)>,
}

impl Pending {
    fn advance(&mut self, view: &Chart<'_>, now: usize, bill: &mut Bill) -> bool {
        if let Some((at, reply)) = self.delivery.filter(|(at, _)| *at == now) {
            self.delivery = None;
            bill.suffix += reply.0.len() as u64;
            if at > self.answer.due {
                bill.late += 1;
            } else if reply.stamp() != self.row.stamp() {
                bill.refused += 1;
            } else {
                self.answer.solve(view, self.row, Some(reply));
            }
            return true;
        }
        if now == self.answer.source + DRAIN {
            bill.silent += 1;
            return true;
        }
        false
    }
}

fn charge(bill: &mut Bill, answer: Answer, tape: Tape, emit: &mut impl FnMut(Answer)) {
    let x = tape.point(answer.source);
    let truth = answer.query().answer(x..x + 1).unwrap();
    let loss = match answer.value {
        None => MISS,
        Some(value) if value == truth => 0,
        Some(_) => WRONG,
    };
    if answer.archived {
        bill.archive += loss
    } else {
        bill.live += loss
    }
    emit(answer);
}

struct Replay<'a, 'chart, F> {
    view: &'a Chart<'chart>,
    tape: Tape,
    emit: F,
    meter: Controller,
    bills: [Bill; 3],
    rows: Vec<Row>,
    in_flight: Vec<Pending>,
}

impl<F: FnMut(Answer)> Replay<'_, '_, F> {
    fn settle(&mut self, now: usize) {
        self.in_flight.retain_mut(|flight| {
            let bill = &mut self.bills[flight.answer.source / STEP];
            let settled = flight.advance(self.view, now, bill);
            if now == flight.answer.due {
                charge(bill, flight.answer, self.tape, &mut self.emit);
            }
            !settled
        });
    }

    fn capture(&mut self, now: usize) {
        let bill = &mut self.bills[now / STEP];
        self.meter.choose(now, bill);
        let address = self.view.encode(self.tape.point(now)).unwrap();
        let row = Row::capture(now, self.meter.epoch, self.meter.depth, address);
        self.rows.push(row);
        bill.rows += row.bytes();
        let fine = self.tape.fine(now);
        let mut live = Answer::new(now + LIVE_WAIT, now, false, fine, Depth::Fine, row);
        live.solve(self.view, row, None);
        if live.value.is_none() {
            let stamp = row.stamp();
            bill.probes += 1;
            bill.request += stamp.len() as u64;
            let delivery = Tape::delivery(now)
                .schedule(address[2], stamp)
                .map(|(delay, reply)| (now + delay, reply));
            self.in_flight.push(Pending {
                row,
                answer: live,
                delivery,
            });
        } else {
            charge(bill, live, self.tape, &mut self.emit);
        }
        self.archived(now);
    }

    fn archived(&mut self, now: usize) {
        let Some(source) = now.checked_sub(LOOKBACK) else {
            return;
        };
        if now % 7 == 3 {
            return;
        } // no request is not a completed comparison
        let fine = self.tape.fine(now);
        let cap = if now.is_multiple_of(8) {
            Depth::Band
        } else {
            Depth::Fine
        };
        let row = self.rows[source];
        let mut answer = Answer::new(now, source, true, fine, cap, row);
        answer.solve(self.view, row, None);
        self.meter.observe(
            if fine { Depth::Fine } else { Depth::Band },
            cap,
            answer.value.is_some(),
        );
        charge(
            &mut self.bills[now / STEP],
            answer,
            self.tape,
            &mut self.emit,
        );
    }
}

pub(super) fn replay(
    view: &Chart<'_>,
    tape: Tape,
    policy: Policy,
    len: usize,
    emit: impl FnMut(Answer),
) -> [Bill; 3] {
    let mut state = Replay {
        view,
        tape,
        emit,
        meter: Controller::new(policy),
        bills: [Bill::default(); 3],
        rows: Vec::with_capacity(len),
        in_flight: Vec::with_capacity(DRAIN),
    };
    for now in 0..len + DRAIN {
        state.settle(now);
        if now < len {
            state.capture(now)
        }
    }
    assert!(state.in_flight.is_empty());
    state.bills
}

fn total(bill: [Bill; 3]) -> u64 {
    bill.into_iter().map(Bill::total).sum()
}

fn train(view: &Chart<'_>, choices: impl IntoIterator<Item = Policy>) -> Policy {
    choices
        .into_iter()
        .min_by_key(|&p| total(replay(view, Tape::Training, p, STEP, |_| {})))
        .unwrap()
}

fn hindsight(view: &Chart<'_>, tape: Tape) -> Policy {
    (0..8)
        .map(|mask| {
            Policy::Hindsight(std::array::from_fn(|i| {
                if mask & (1 << i) == 0 {
                    Depth::Band
                } else {
                    Depth::Fine
                }
            }))
        })
        .min_by_key(|&p| total(replay(view, tape, p, RUN, |_| {})))
        .unwrap()
}

pub(super) fn demo(view: &Chart<'_>) {
    let fixed = train(view, [Depth::Band, Depth::Fine].map(Policy::Fixed));
    let clock = train(view, [FAST, 2, 4, SLOW].map(Policy::Clock));
    println!(
        "Trained on separate prefix: {fixed:?}, {clock:?}. Costs: byte 1, probe {PROBE}, review {REVIEW}, switch {SWITCH}, miss {MISS}, wrong {WRONG}."
    );
    for tape in [Tape::Quiet, Tape::Change] {
        for policy in [
            Policy::Held,
            fixed,
            Policy::Last,
            clock,
            Policy::Adaptive,
            hindsight(view, tape),
        ] {
            let bills = replay(view, tape, policy, RUN, |_| {});
            println!(
                "{tape:?} {policy:?} total={} (probe fees and late bytes included through drain)",
                total(bills)
            );
            for (name, bill) in ["steady", "transition", "return"].into_iter().zip(bills) {
                println!("  {name}: total={} {bill:?}", bill.total());
            }
        }
    }
}

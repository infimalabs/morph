//! Discover periods and phases on one paid count port; score unobserved ticks separately.
use std::collections::VecDeque;

#[path = "cadences/consensus.rs"]
pub(super) mod consensus;
#[path = "cadences/count.rs"]
pub(super) mod count;

const MAX_PERIOD: usize = 6;
const WINDOW: usize = 24;
const HORIZON: usize = 128;
const SHIFT: usize = 48;
const RETURN: usize = 88;
const STREAK: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pulse {
    period: usize,
    phase: usize,
}

impl Pulse {
    fn at(self, tick: usize) -> u8 {
        u8::from(tick % self.period == self.phase)
    }
}

const fn pulse(period: usize, phase: usize) -> Pulse {
    Pulse { period, phase }
}

fn pulses() -> impl Iterator<Item = Pulse> {
    (1..=MAX_PERIOD).flat_map(|period| (0..period).map(move |phase| pulse(period, phase)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Law {
    Quiet,
    Shared(Pulse, u8),
    Pair(Pulse, Pulse),
}

impl Law {
    fn at(self, tick: usize) -> u8 {
        match self {
            Self::Quiet => 0,
            Self::Shared(clock, count) => count * clock.at(tick),
            Self::Pair(a, b) => a.at(tick) + b.at(tick),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refusal {
    NoFit,
    Alias,
    Cold,
}

type Forecast = Result<u8, Refusal>;

#[derive(Clone, Copy, Debug)]
struct Candidate {
    law: Law,
    misses: u8,
}

struct Bank {
    candidates: Vec<Candidate>,
    checks: usize,
    forecast_checks: usize,
    updates: usize,
}

impl Bank {
    fn new(multiple: bool) -> Self {
        let pulses: Vec<_> = pulses().collect();
        let mut hypotheses = Vec::with_capacity(
            1 + 2 * pulses.len()
                + if multiple {
                    pulses.len() * (pulses.len() - 1) / 2
                } else {
                    0
                },
        );
        let mut add = |law| hypotheses.push(Candidate { law, misses: 0 });
        add(Law::Quiet);
        for (i, &a) in pulses.iter().enumerate() {
            add(Law::Shared(a, 1));
            add(Law::Shared(a, 2));
            if multiple {
                // Exchangeable components are represented once; identical pulses are Shared.
                for &b in &pulses[i + 1..] {
                    add(Law::Pair(a, b));
                }
            }
        }
        Self::from_candidates(hypotheses)
    }

    fn from_candidates(candidates: Vec<Candidate>) -> Self {
        Self {
            candidates,
            checks: 0,
            forecast_checks: 0,
            updates: 0,
        }
    }

    fn receive(&mut self, received: Receipt, evicted: Option<Receipt>) {
        self.updates += 1;
        self.checks += self.candidates.len() * (1 + usize::from(evicted.is_some()));
        for candidate in &mut self.candidates {
            if let Some(old) = evicted {
                candidate.misses -= u8::from(candidate.law.at(old.tick) != old.count);
            }
            candidate.misses += u8::from(candidate.law.at(received.tick) != received.count);
        }
    }

    fn forecast(&mut self, tick: usize) -> Forecast {
        let (forecast, checks) = self.evaluate(tick);
        self.forecast_checks += checks;
        forecast
    }

    fn evaluate(&self, tick: usize) -> (Forecast, usize) {
        if self.updates == 0 {
            return (Err(Refusal::Cold), 0);
        }
        let mut agreed = None;
        for (index, candidate) in self.candidates.iter().enumerate() {
            if candidate.misses != 0 {
                continue;
            }
            let count = candidate.law.at(tick);
            if agreed.is_some_and(|y| y != count) {
                return (Err(Refusal::Alias), index + 1);
            }
            agreed = Some(count);
        }
        (agreed.ok_or(Refusal::NoFit), self.candidates.len())
    }
}

#[derive(Clone, Copy)]
struct Receipt {
    tick: usize,
    count: u8,
}

struct Reader {
    banks: [Bank; 2],
    tape: VecDeque<Receipt>,
}

impl Reader {
    fn new() -> Self {
        Self {
            banks: [Bank::new(false), Bank::new(true)],
            tape: VecDeque::with_capacity(WINDOW),
        }
    }

    fn issue(&mut self, tick: usize) -> [Forecast; 3] {
        [
            self.banks[0].forecast(tick),
            self.banks[1].forecast(tick),
            self.last().ok_or(Refusal::Cold),
        ]
    }

    fn last(&self) -> Option<u8> {
        self.tape.back().map(|r| r.count)
    }

    fn receive(&mut self, tick: usize, count: u8) {
        let previous = if self.tape.len() == WINDOW {
            self.tape.pop_front()
        } else {
            None
        };
        let receipt = Receipt { tick, count };
        self.tape.push_back(receipt);
        for bank in &mut self.banks {
            bank.receive(receipt, previous);
        }
    }
}

const BASE: Pulse = pulse(3, 0);
const HIDDEN: Pulse = pulse(2, 1);

#[derive(Clone, Copy, Debug)]
enum Input {
    Shared,
    Independent,
    ChangeReturn,
    PhaseSlip,
    OutOfBank,
    Alias(bool),
}

impl Input {
    fn count(self, tick: usize) -> u8 {
        match self {
            Self::Shared => 2 * pulse(4, 1).at(tick),
            Self::Independent => BASE.at(tick) + pulse(5, 1).at(tick),
            Self::ChangeReturn if (SHIFT..RETURN).contains(&tick) => {
                pulse(4, 1).at(tick) + pulse(6, 4).at(tick)
            }
            Self::ChangeReturn => Self::Independent.count(tick),
            Self::PhaseSlip => BASE.at(tick) + pulse(4, usize::from(tick >= 67)).at(tick),
            Self::OutOfBank => 3,
            Self::Alias(hidden) => BASE.at(tick) + u8::from(hidden) * HIDDEN.at(tick),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Port {
    Full,
    Even,
    Interleave,
    Rotation,
    Adaptive,
    AdaptiveEven,
}

impl Port {
    fn paid(self, tick: usize) -> bool {
        match self {
            Self::Full => true,
            Self::Interleave if tick >= WINDOW => matches!(tick % 8, 1 | 4 | 6 | 7),
            Self::Rotation if tick >= WINDOW => {
                tick.is_multiple_of(2) != odd_exploration(tick & !1)
            }
            _ => tick.is_multiple_of(2),
        }
    }
}

fn odd_exploration(even_tick: usize) -> bool {
    (even_tick / 2) % 4 == (even_tick / 8) % 4
}

#[derive(Default, Debug)]
struct Chooser {
    defer: bool,
    spent_on_disagreement: usize,
    odd_exploration: usize,
    agreeing_pairs: usize,
    lookahead_checks: usize,
}

impl Chooser {
    fn paid(&mut self, port: Port, tick: usize, current: Forecast, bank: &Bank) -> bool {
        if !matches!(port, Port::Adaptive | Port::AdaptiveEven) || tick < WINDOW {
            return port.paid(tick);
        }
        if !tick.is_multiple_of(2) {
            return self.defer;
        }
        // The next read is set before either count in this pair is received.
        self.defer = false;
        match current {
            Err(Refusal::Alias) => self.spent_on_disagreement += 1,
            Ok(_) if matches!(port, Port::AdaptiveEven) => self.agreeing_pairs += 1,
            Ok(_) => {
                let (odd, checks) = bank.evaluate(tick + 1);
                self.lookahead_checks += checks;
                if odd == Err(Refusal::Alias) {
                    self.defer = true;
                    self.spent_on_disagreement += 1;
                } else {
                    self.agreeing_pairs += 1;
                    self.explore(tick);
                }
            }
            _ if matches!(port, Port::Adaptive) => self.explore(tick),
            _ => {}
        }
        !self.defer
    }

    fn explore(&mut self, tick: usize) {
        // Offer a rotating odd phase when the bank cannot steer. The other
        // pairs keep the even read, covering both parities over time.
        self.defer = odd_exploration(tick);
        self.odd_exploration += usize::from(self.defer);
    }
}

#[derive(Default, Debug)]
struct Score {
    issued: usize,
    wrong: usize,
    issued_loss: usize,
    filled_loss: usize,
    no_fit: usize,
    disagreement: usize,
}

impl Score {
    fn mark(&mut self, call: Forecast, actual: u8, fallback: u8) {
        match call {
            Ok(predicted) => {
                self.issued += 1;
                let error = usize::from(predicted.abs_diff(actual));
                self.wrong += usize::from(error > 0);
                self.issued_loss += error;
            }
            Err(Refusal::NoFit | Refusal::Cold) => self.no_fit += 1,
            Err(Refusal::Alias) => self.disagreement += 1,
        }
        self.filled_loss += usize::from(call.unwrap_or(fallback).abs_diff(actual));
    }
}

#[derive(Default)]
struct Recovery {
    streak: usize,
    lag: Option<usize>,
}

impl Recovery {
    fn mark(&mut self, elapsed: usize, correct: bool) {
        self.streak = if correct { self.streak + 1 } else { 0 };
        if self.streak == STREAK && self.lag.is_none() {
            self.lag = Some(elapsed + 1 - STREAK);
        }
    }
}

struct Case {
    scores: [Score; 3],
    recovery: [[Recovery; 2]; 3],
    work: [(usize, usize, usize, usize); 2],
    chooser: Chooser,
    marks: [bool; HORIZON],
}

fn replay(input: Input, port: Port) -> Case {
    let mut r = Reader::new();
    let mut scores: [Score; 3] = std::array::from_fn(|_| Score::default());
    let mut recovery: [[Recovery; 2]; 3] =
        std::array::from_fn(|_| std::array::from_fn(|_| Recovery::default()));
    let mut chooser = Chooser::default();
    let mut marks = [false; HORIZON];
    for (tick, mark) in marks.iter_mut().enumerate() {
        let calls = r.issue(tick);
        let paid = chooser.paid(port, tick, calls[1], &r.banks[1]);
        *mark = paid;
        let actual = input.count(tick);
        if tick >= WINDOW {
            for (i, call) in calls.into_iter().enumerate() {
                scores[i].mark(call, actual, r.last().unwrap_or(0));
                if matches!(input, Input::ChangeReturn) && tick >= SHIFT {
                    let epoch = usize::from(tick >= RETURN);
                    recovery[i][epoch].mark(tick - [SHIFT, RETURN][epoch], call == Ok(actual));
                }
            }
        }
        if paid {
            r.receive(tick, actual);
        }
    }
    Case {
        scores,
        recovery,
        work: r
            .banks
            .each_ref()
            .map(|b| (b.candidates.len(), b.updates, b.checks, b.forecast_checks)),
        chooser,
        marks,
    }
}

fn run_case(input: Input, port: Port) -> Case {
    let case = replay(input, port);
    let reads = case.marks.iter().filter(|&&paid| paid).count();
    let chooser = &case.chooser;
    println!(
        "{input:?}, {port:?}: reads={reads} of {HORIZON}, scored={}, retained receipt cap={WINDOW}",
        HORIZON - WINDOW
    );
    if matches!(port, Port::Adaptive | Port::AdaptiveEven) {
        println!(
            "  chooser: extra candidate checks={}, disagreement reads={}, odd exploration={}, pairs with no reachable disagreement={}",
            chooser.lookahead_checks,
            chooser.spent_on_disagreement,
            chooser.odd_exploration,
            chooser.agreeing_pairs
        );
    }
    for (i, (name, score)) in ["single", "mixture allowed", "persistence"]
        .into_iter()
        .zip(&case.scores)
        .enumerate()
    {
        let work = case.work.get(i).copied().unwrap_or_default();
        let delays = case.recovery[i].each_ref().map(|r| r.lag);
        println!(
            "  {name}: {score:?}; slots/fit updates/receipt checks/prediction checks={work:?}; shift and return recovery={delays:?}"
        );
    }
    case
}

fn report_rotation(rotation: &Case, adaptive: &Case) {
    let fixed = &rotation.scores[1];
    let steered = &adaptive.scores[1];
    let refusals = |s: &Score| s.no_fit + s.disagreement;
    let work = |c: &Case| {
        let (_, _, receipts, forecasts) = c.work[1];
        receipts + forecasts + c.chooser.lookahead_checks
    };
    let delta = |fixed: usize, adaptive: usize| adaptive as isize - fixed as isize;
    let comparisons = [
        delta(fixed.issued_loss, steered.issued_loss),
        delta(refusals(fixed), refusals(steered)),
        delta(fixed.filled_loss, steered.filled_loss),
        delta(work(rotation), work(adaptive)),
    ];
    let departures: Vec<_> = (0..HORIZON)
        .step_by(2)
        .filter(|&even| rotation.marks[even] != adaptive.marks[even])
        .map(|even| {
            (
                even + usize::from(rotation.marks[even + 1]),
                even + usize::from(adaptive.marks[even + 1]),
            )
        })
        .collect();
    println!(
        "  disagreement minus rotation: issued loss {:+}, refusals {:+}, filled loss {:+}, mixture candidate visits {:+} (including {} lookahead); changed marks (rotation → adaptive) {departures:?}",
        comparisons[0],
        comparisons[1],
        comparisons[2],
        comparisons[3],
        adaptive.chooser.lookahead_checks
    );
    if comparisons.into_iter().all(|d| d >= 0) {
        println!("  fixed rotation is no worse on loss, refusals or candidate visits");
    } else {
        println!(
            "  disagreement improves at least one of loss, refusals or candidate visits; inspect tradeoffs above"
        );
    }
}

pub(super) fn run() {
    println!(
        "Forecast on physical ticks before new counts. Unread ticks are scored but never supplied. A shared clock can emit one or two counts; matching periodic candidates must agree to issue. Recoveries date the beginning of {STREAK} subsequent correct forecasts."
    );
    for input in [Input::Shared, Input::Independent, Input::ChangeReturn] {
        run_case(input, Port::Full);
    }
    println!(
        "Sparse comparisons buy four reads per eight ticks per arm. Rotation uses the adaptive fallback schedule without disagreement. Both buy one mark per pair. AdaptiveEven cannot reach odd marks."
    );
    for input in [
        Input::Shared,
        Input::Independent,
        Input::ChangeReturn,
        Input::Alias(false),
        Input::Alias(true),
    ] {
        for port in [Port::Even, Port::Interleave] {
            run_case(input, port);
        }
        let fixed = run_case(input, Port::Rotation);
        let adaptive = run_case(input, Port::Adaptive);
        report_rotation(&fixed, &adaptive);
    }
    for input in [Input::PhaseSlip, Input::OutOfBank] {
        let fixed = run_case(input, Port::Rotation);
        let adaptive = run_case(input, Port::Adaptive);
        report_rotation(&fixed, &adaptive);
    }
    for hidden in [false, true] {
        run_case(Input::Alias(hidden), Port::AdaptiveEven);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unrepresentable_stream_ties_when_disagreement_cannot_steer() {
        let fixed = replay(Input::OutOfBank, Port::Rotation);
        let adaptive = replay(Input::OutOfBank, Port::Adaptive);
        assert_eq!(fixed.marks, adaptive.marks);
        assert_eq!(fixed.work, adaptive.work);
        for case in [fixed, adaptive] {
            assert_eq!(case.scores[1].no_fit, HORIZON - WINDOW);
            assert_eq!(case.chooser.lookahead_checks, 0);
        }
    }

    #[test]
    fn rotation_and_disagreement_spend_one_read_per_pair_through_a_phase_slip() {
        let fixed = replay(Input::PhaseSlip, Port::Rotation);
        let adaptive = replay(Input::PhaseSlip, Port::Adaptive);
        for case in [&fixed, &adaptive] {
            assert!(case.marks.chunks_exact(2).all(|pair| pair[0] != pair[1]));
            let s = &case.scores[1];
            assert_eq!(s.issued + s.no_fit + s.disagreement, HORIZON - WINDOW);
        }
        assert_eq!(fixed.marks, replay(Input::Shared, Port::Rotation).marks);
        assert_eq!(fixed.chooser.lookahead_checks, 0);
        assert!(adaptive.chooser.lookahead_checks > 0);
        assert_ne!(fixed.marks, adaptive.marks);
    }

    #[test]
    fn placement_has_a_paid_prefix_and_moves_to_a_discriminating_mark() {
        let mut readers = [Reader::new(), Reader::new()];
        let mut choosers = [Chooser::default(), Chooser::default()];
        let mut common_prefix = true;
        let mut reads = [0; 2];
        for t in 0..HORIZON {
            let calls = readers.each_mut().map(|r| r.issue(t));
            let paid: [bool; 2] = std::array::from_fn(|i| {
                choosers[i].paid(Port::Adaptive, t, calls[i][1], &readers[i].banks[1])
            });
            if common_prefix {
                assert_eq!(calls[0], calls[1]);
                assert_eq!(paid[0], paid[1]);
                if paid[0] && !t.is_multiple_of(2) {
                    assert_eq!(t, 25);
                    assert_eq!(calls[0][1], Err(Refusal::Alias));
                    common_prefix = false;
                }
            }
            for i in 0..2 {
                if paid[i] {
                    reads[i] += 1;
                    readers[i].receive(t, Input::Alias(i == 1).count(t));
                }
            }
            if !t.is_multiple_of(2) {
                assert_eq!(reads, [t / 2 + 1; 2]);
            }
        }
        assert!(!common_prefix);
        assert!(choosers[1].spent_on_disagreement > 0);
    }

    #[test]
    fn a_held_port_cannot_buy_any_mark_that_distinguishes_the_hidden_clock() {
        let mut r = Reader::new();
        let mut chooser = Chooser::default();
        for t in 0..HORIZON {
            let call = r.issue(t)[1];
            if chooser.paid(Port::AdaptiveEven, t, call, &r.banks[1]) {
                assert!(t.is_multiple_of(2));
                let y = Input::Alias(false).count(t);
                assert_eq!(y, Input::Alias(true).count(t));
                r.receive(t, y);
            } else if t >= WINDOW {
                assert_eq!(call, Err(Refusal::Alias));
            }
        }
        assert_eq!(chooser.spent_on_disagreement, 0);
        assert_eq!(chooser.agreeing_pairs, (HORIZON - WINDOW) / 2);
    }

    #[test]
    fn fitting_two_unknown_periods_predicts_counts_that_one_cannot() {
        let mut r = Reader::new();
        for t in 0..48 {
            let calls = r.issue(t);
            let actual = Input::Independent.count(t);
            if t >= WINDOW {
                assert_eq!(calls[0], Err(Refusal::NoFit));
                assert_eq!(calls[1], Ok(actual));
            }
            r.receive(t, actual);
        }
    }

    #[test]
    fn even_ticks_hide_a_clock_for_the_entire_replay_at_the_same_budget() {
        let mut r = Reader::new();
        for block in (0..HORIZON).step_by(8) {
            assert_eq!(
                (block..block + 8)
                    .filter(|&t| Port::Interleave.paid(t))
                    .count(),
                4
            );
            assert_eq!(
                (block..block + 8).filter(|&t| Port::Even.paid(t)).count(),
                4
            );
            for t in block..block + 8 {
                if Port::Even.paid(t) {
                    let count = Input::Alias(false).count(t);
                    assert_eq!(count, Input::Alias(true).count(t));
                    r.receive(t, count);
                } else if t >= WINDOW {
                    assert_eq!(r.issue(t)[1], Err(Refusal::Alias));
                }
            }
        }
    }

    #[test]
    fn off_grid_receipt_separates_the_shared_prefix_without_rewriting_calls() {
        let mut readers = [Reader::new(), Reader::new()];
        let (a, b) = (Input::Alias(false), Input::Alias(true));
        for t in 0..25 {
            let calls = readers.each_mut().map(|r| r.issue(t));
            assert_eq!(calls[0], calls[1]);
            if Port::Interleave.paid(t) {
                assert_eq!(a.count(t), b.count(t));
                readers[0].receive(t, a.count(t));
                readers[1].receive(t, b.count(t));
            }
        }
        assert_eq!(
            readers.each_mut().map(|r| r.issue(25)[1]),
            [Err(Refusal::Alias); 2]
        );
        assert!(Port::Interleave.paid(25));
        assert!(!Port::Even.paid(25));
        let candidates = |reader: &Reader, law| {
            reader.banks[1]
                .candidates
                .iter()
                .find(|m| m.law == law)
                .unwrap()
                .misses
        };
        let hidden = Law::Pair(HIDDEN, BASE);
        let base = Law::Shared(BASE, 1);
        assert_eq!(
            (
                candidates(&readers[0], hidden),
                candidates(&readers[1], base)
            ),
            (0, 0)
        );
        readers[0].receive(25, a.count(25));
        readers[1].receive(25, b.count(25));
        assert_eq!(
            (
                candidates(&readers[0], hidden),
                candidates(&readers[1], base)
            ),
            (1, 1)
        );
        for t in 26..HORIZON {
            let calls = readers.each_mut().map(|r| r.issue(t)[1]);
            if t >= 72 {
                assert_eq!(calls, [Ok(a.count(t)), Ok(b.count(t))]);
            }
            if Port::Interleave.paid(t) {
                readers[0].receive(t, a.count(t));
                readers[1].receive(t, b.count(t));
            }
        }
    }

    #[test]
    fn conflicts_expire_only_after_paid_receipts_and_both_changes_recover() {
        let mut r = Reader::new();
        for t in 0..HORIZON {
            let [_, forecast, _] = r.issue(t);
            let count = Input::ChangeReturn.count(t);
            if (SHIFT + WINDOW..RETURN).contains(&t) || t >= RETURN + WINDOW {
                assert_eq!(forecast, Ok(count));
            }
            r.receive(t, count);
            if t >= WINDOW {
                assert_eq!(r.tape.len(), WINDOW);
            }
        }
    }
}

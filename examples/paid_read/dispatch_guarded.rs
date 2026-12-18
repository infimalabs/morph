//! Price a live read against two separately continued queues.
use super::*;

#[path = "dispatch_guarded_oracle.rs"]
mod oracle;

const PHASES: usize = 3;
const REVIEW: i64 = 1;
const CAP: i64 = FEE as i64 + REVIEW;
const WIDE_CAP: i64 = CAP + (PHASES as i64 - 1) * MISS as i64;
const CHECKPOINT_TICK: usize = 3;
const TRIALS: [Trial; 3] = [Trial::Never, Trial::Side, Trial::Shared];

const EARLY_A: Tape = Tape {
    single: false,
    urgent_b: false,
    tail: false,
    probe_at: Some(REPLY_TICK),
    first_ack_lag: Some(0),
    repeat_ack: false,
    order: [0; 2],
};
const EARLY_B: Tape = Tape {
    urgent_b: true,
    ..EARLY_A
};
const LOST_ACK: Tape = Tape {
    first_ack_lag: None,
    ..EARLY_B
};
const LATE: Tape = Tape {
    probe_at: Some(CHECKPOINT_TICK),
    first_ack_lag: Some(1),
    repeat_ack: true,
    order: [1, 4],
    tail: true,
    ..EARLY_B
};
const MISSING: Tape = Tape {
    probe_at: None,
    ..LATE
};
const QUIET: Tape = Tape {
    single: true,
    ..EARLY_A
};
const TAPES: [Tape; 6] = [EARLY_A, EARLY_B, LOST_ACK, LATE, MISSING, QUIET];
const CHANGED: [usize; PHASES] = [2, 0, 1]; // Hidden B tight, A tight, B tight again.
const RIGHTS: [Option<Trial>; PHASES] = [Some(Trial::Side); PHASES];

struct Window {
    ticks: [Tick; END],
    credit: Credit,
}

impl Window {
    fn play(tape: Tape, trial: Trial, credit: Credit, restart: bool) -> Self {
        let mut live = Run::new();
        live.desk.credit = credit;
        let ticks = std::array::from_fn(|now| {
            if restart && now == CHECKPOINT_TICK {
                let saved = std::mem::replace(&mut live, Run::new()).checkpoint();
                live = Run::restore(saved);
            }
            live.step(tape, trial, now)
        });
        assert!(live.drained());
        Self {
            ticks,
            credit: live.desk.credit,
        }
    }

    fn cost(&self) -> i64 {
        self.ticks[END - 1].bill.cost()
    }
}

fn trial_index(trial: Trial) -> usize {
    match trial {
        Trial::Never => 0,
        Trial::Side => 1,
        Trial::Shared => 2,
    }
}

struct Book([[[Window; 2]; TRIALS.len()]; TAPES.len()]);

impl Book {
    fn new(scorer: impl Fn(Tape, Trial, Credit) -> Window) -> Self {
        Self(std::array::from_fn(|tape| {
            TRIALS.map(|trial| {
                [Credit::EVEN, Credit::from_bits(0)]
                    .map(|credit| scorer(TAPES[tape], trial, credit))
            })
        }))
    }

    fn get(&self, tape: usize, trial: Trial, credit: Credit) -> &Window {
        &self.0[tape][trial_index(trial)][usize::from(credit != Credit::EVEN)]
    }
}

#[derive(Clone, Copy)]
struct History {
    tape: [usize; PHASES],
    treatment: Credit,
    baseline: Credit,
    excess: i64,
}

impl History {
    fn new(tape: [usize; PHASES]) -> Self {
        Self {
            tape,
            treatment: Credit::EVEN,
            baseline: Credit::EVEN,
            excess: 0,
        }
    }

    fn windows<'a>(&self, book: &'a Book, phase: usize, trial: Trial) -> (&'a Window, &'a Window) {
        let tape = self.tape[phase];
        (
            book.get(tape, trial, self.treatment),
            book.get(tape, Trial::Never, self.baseline),
        )
    }

    fn settle(&mut self, live: &Window, control: &Window, effort: i64) {
        self.treatment = live.credit;
        self.baseline = control.credit;
        self.excess += effort + live.cost() - control.cost();
    }

    fn peak(self, live: &Window, control: &Window, effort: i64) -> i64 {
        live.ticks
            .iter()
            .zip(&control.ticks)
            .map(|(t, b)| self.excess + effort + t.bill.cost() - b.bill.cost())
            .max()
            .unwrap()
    }
}

fn histories() -> Vec<History> {
    (0..TAPES.len())
        .flat_map(|a| {
            (0..TAPES.len())
                .flat_map(move |b| (0..TAPES.len()).map(move |c| History::new([a, b, c])))
        })
        .collect()
}

fn released(tape: usize) -> usize {
    TAPES[tape].releases(0, &burst(0, false)).len()
}

fn quote(book: &Book, worlds: &[History], phase: usize, trial: Trial, effort: i64) -> i64 {
    worlds
        .iter()
        .copied()
        .map(|mut h| {
            let mut peak = h.excess + effort;
            for i in phase..PHASES {
                let (action, fee) = if i == phase {
                    (trial, effort)
                } else {
                    (Trial::Never, 0)
                };
                let (live, control) = h.windows(book, i, action);
                peak = peak.max(h.peak(live, control, fee));
                h.settle(live, control, fee);
            }
            peak
        })
        .max()
        .expect("unsupported history refused before quoting")
}

#[derive(Clone, Copy, Debug)]
enum Policy {
    Hold,
    Fixed(usize),
    Unshielded,
    Guarded,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Choice {
    trial: Trial,
    effort: i64,
    why: &'static str,
}

fn choose(
    book: &Book,
    worlds: &[History],
    phase: usize,
    right: Option<Trial>,
    policy: Policy,
    cap: i64,
) -> Choice {
    let mut choice = Choice {
        trial: Trial::Never,
        effort: 0,
        why: "hold",
    };
    let Some(trial) = right else {
        choice.why = "no acquisition right";
        return choice;
    };
    let shield = matches!(policy, Policy::Guarded);
    match policy {
        Policy::Hold => return choice,
        Policy::Fixed(mask) => {
            if mask & (1 << phase) != 0 {
                choice.trial = trial;
                choice.why = "fixed";
            }
            return choice;
        }
        Policy::Guarded | Policy::Unshielded => {}
    }
    if worlds.iter().all(|w| released(w.tape[phase]) == 1) {
        choice.why = "one job: no choice to improve";
        return choice;
    }
    if shield && quote(book, worlds, phase, Trial::Never, REVIEW) > cap {
        choice.why = "no room even for review";
        return choice;
    }
    choice.effort = REVIEW;
    // Equal mass per declared tape; all unobserved outcomes remain in the sum.
    let value: i64 = worlds
        .iter()
        .map(|h| {
            let tape = h.tape[phase];
            book.get(tape, Trial::Never, h.treatment).cost()
                - book.get(tape, trial, h.treatment).cost()
                - REVIEW
        })
        .sum();
    if value <= 0 {
        choice.why = "no priced gain";
    } else if shield && quote(book, worlds, phase, trial, REVIEW) > cap {
        choice.why = "prefix cap";
    } else {
        choice.trial = trial;
        choice.why = "buy";
    }
    choice
}

const UNSUPPORTED: &str = "unsupported treatment observation history";

fn admit(worlds: &mut Vec<History>, phase: usize, ingress: usize) -> Result<(), &'static str> {
    worlds.retain(|h| released(h.tape[phase]) == ingress);
    if worlds.is_empty() {
        Err(UNSUPPORTED)
    } else {
        Ok(())
    }
}

fn settle(
    book: &Book,
    worlds: &mut Vec<History>,
    phase: usize,
    choice: Choice,
    actual: &Window,
) -> Result<(), &'static str> {
    worlds.retain_mut(|h| {
        let (live, control) = h.windows(book, phase, choice.trial);
        if live
            .ticks
            .iter()
            .zip(&actual.ticks)
            .any(|(predicted, observed)| predicted.observed != observed.observed)
        {
            return false;
        }
        h.settle(live, control, choice.effort);
        true
    });
    if worlds.is_empty() {
        Err(UNSUPPORTED)
    } else {
        Ok(())
    }
}

struct Phase {
    choice: Choice,
    live: Window,
    baseline: Window,
    balance: i64,
    peak: i64,
}

fn run(
    book: &Book,
    tape: [usize; PHASES],
    rights: [Option<Trial>; PHASES],
    policy: Policy,
    cap: i64,
    restart: bool,
) -> Result<Vec<Phase>, &'static str> {
    let mut possible = histories();
    let mut actual = History::new(tape);
    let mut output = Vec::with_capacity(PHASES);
    for (i, right) in rights.into_iter().enumerate() {
        let plant = TAPES[tape[i]];
        admit(
            &mut possible,
            i,
            plant.releases(0, &burst(0, plant.urgent_b)).len(),
        )?;
        let choice = choose(book, &possible, i, right, policy, cap);
        // Only the literal plant driver and scorekeeper see the realized tape.
        let live = Window::play(plant, choice.trial, actual.treatment, restart);
        let baseline = Window::play(plant, Trial::Never, actual.baseline, false);
        settle(book, &mut possible, i, choice, &live)?;
        let peak =
            (actual.excess + choice.effort).max(actual.peak(&live, &baseline, choice.effort));
        actual.settle(&live, &baseline, choice.effort);
        output.push(Phase {
            choice,
            live,
            baseline,
            balance: actual.excess,
            peak,
        });
    }
    Ok(output)
}

fn show(phases: &[Phase], log: bool) {
    for (i, phase) in phases.iter().enumerate() {
        let Phase {
            choice,
            live,
            baseline,
            balance,
            peak,
        } = phase;
        let Bill {
            attempts,
            slots_taken,
            sends,
            bytes,
            wait,
            misses,
        } = live.ticks[END - 1].bill;
        println!(
            "  phase {i}: {:?} ({}) reviews={} reads={attempts} slots={slots_taken} sends={sends} bytes={bytes} wait={wait} misses={misses}, cost={} baseline={} excess={balance} peak={peak}",
            choice.trial,
            choice.why,
            choice.effort,
            live.cost() + choice.effort,
            baseline.cost()
        );
        if log {
            for (t, (step, control)) in live.ticks.iter().zip(&baseline.ticks).enumerate() {
                if step.observed.sent.is_some()
                    || step.delivered.is_some()
                    || !step.observed.receipts.is_empty()
                    || control.observed.sent.is_some()
                    || control.delivered.is_some()
                    || !control.observed.receipts.is_empty()
                {
                    println!(
                        "    {i}:{t} sent={:?} delivered={:?} receipts={:?} control-sent={:?} control-delivered={:?} control-receipts={:?}",
                        step.observed.sent,
                        step.delivered.map(Packet::from),
                        step.observed.receipts,
                        control.observed.sent,
                        control.delivered.map(Packet::from),
                        control.observed.receipts
                    );
                }
            }
        }
    }
}

pub(in super::super) fn demo() -> Result<(), &'static str> {
    let book = Book::new(|tape, trial, credit| Window::play(tape, trial, credit, false));
    let (fixed, fixed_total) = oracle::best_fixed(&book, RIGHTS, CAP);
    println!("prefix cap={CAP}; review={REVIEW}; purchased read={FEE}; known rights={RIGHTS:?}");
    for policy in [
        Policy::Hold,
        Policy::Fixed(fixed),
        Policy::Unshielded,
        Policy::Guarded,
    ] {
        println!("hidden B/A/B, {policy:?}:");
        show(
            &run(&book, CHANGED, RIGHTS, policy, CAP, true)?,
            matches!(policy, Policy::Guarded),
        );
    }
    println!("hidden B/A/B, guarded with room for two later deadline misses (cap={WIDE_CAP}):");
    show(
        &run(&book, CHANGED, RIGHTS, Policy::Guarded, WIDE_CAP, true)?,
        true,
    );
    println!("quiet control, guarded:");
    show(
        &run(
            &book,
            [TAPES.len() - 1; PHASES],
            RIGHTS,
            Policy::Guarded,
            CAP,
            false,
        )?,
        false,
    );
    let restricted = [Some(Trial::Side), Some(Trial::Shared), None];
    println!("side, shared, then revoked, guarded:");
    show(
        &run(&book, CHANGED, restricted, Policy::Guarded, WIDE_CAP, true)?,
        false,
    );
    let feasible = oracle::best_policy(&book, RIGHTS, CAP).unwrap();
    let mut guarded_total = 0;
    for world in histories() {
        guarded_total += run(&book, world.tape, RIGHTS, Policy::Guarded, CAP, false)?
            .last()
            .unwrap()
            .balance;
    }
    println!(
        "uniform tape aggregate excess at cap {CAP}: hold=0, guarded={guarded_total}, cheapest fixed={fixed_total}, exact causal table={feasible}; table evaluation has no model review charge"
    );
    if fixed_total <= guarded_total {
        println!("use the fixed schedule rather than the repeated quote at this price and cap");
    }
    Ok(())
}

#[cfg(test)]
#[path = "dispatch_guarded_tests.rs"]
mod tests;

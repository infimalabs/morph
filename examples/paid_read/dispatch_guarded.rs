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

#[derive(Debug, PartialEq, Eq)]
struct Window {
    ticks: [Tick; END],
}

impl Window {
    fn play(tape: Tape, trial: Trial, credit: Credit, restart: bool) -> Self {
        let mut live = Run::new();
        live.desk.credit = credit;
        let ticks = std::array::from_fn(|now| {
            if restart && now == CHECKPOINT_TICK {
                live.restart();
            }
            live.step(tape, trial, now)
        });
        assert!(live.drained());
        Self { ticks }
    }

    fn word(&self) -> impl Iterator<Item = &Observation> + Clone {
        self.ticks.iter().map(|t| &t.observed)
    }

    fn credit(&self) -> Credit {
        self.ticks[END - 1].credit
    }

    fn cost(&self) -> i64 {
        self.ticks[END - 1].bill.cost()
    }

    fn exposure(&self, control: &Self, fee: i64) -> Exposure {
        let mut exposure = Exposure::fee(fee);
        for (live, base) in self.ticks.iter().zip(&control.ticks) {
            exposure.record(fee + live.bill.cost() - base.bill.cost());
        }
        exposure
    }
}

struct Book {
    windows: [[[Window; 2]; TRIALS.len()]; TAPES.len()],
    tail: [[i64; 4]; PHASES],
}

impl Book {
    fn new(scorer: impl Fn(Tape, Trial, Credit) -> Window) -> Self {
        let mut book = Self {
            windows: TAPES
                .map(|tape| TRIALS.map(|trial| CREDITS.map(|credit| scorer(tape, trial, credit)))),
            tail: [[0; 4]; PHASES],
        };
        for left in 1..PHASES {
            book.tail[left] = std::array::from_fn(|pair| {
                (0..TAPES.len())
                    .map(|tape| book.peak(tape, pair, Trial::Never, 0, left - 1))
                    .max()
                    .unwrap()
            });
        }
        book
    }

    fn get(&self, tape: usize, trial: Trial, credit: Credit) -> &Window {
        &self.windows[tape][trial as usize][slot(credit)]
    }

    fn pair(&self, tape: usize, pair: usize, trial: Trial) -> (&Window, &Window) {
        (
            self.get(tape, trial, CREDITS[pair / 2]),
            self.get(tape, Trial::Never, CREDITS[pair % 2]),
        )
    }

    fn peak(&self, tape: usize, pair: usize, trial: Trial, fee: i64, left: usize) -> i64 {
        let (live, base) = self.pair(tape, pair, trial);
        let e = live.exposure(base, fee);
        e.peak.max(e.excess + self.tail[left][outgoing(live, base)])
    }
}

const CREDITS: [Credit; 2] = [Credit::EVEN, Credit::from_bits(0)];

fn slot(credit: Credit) -> usize {
    usize::from(credit != Credit::EVEN)
}

fn outgoing(live: &Window, base: &Window) -> usize {
    2 * slot(live.credit()) + slot(base.credit())
}

#[derive(Clone, Copy)]
struct Cut {
    pair: usize,
    excess: i64,
}

const OPEN: Cut = Cut { pair: 0, excess: 0 };

fn released(tape: usize) -> usize {
    TAPES[tape].releases(0, &burst(0, false)).len()
}

fn menu(ingress: usize) -> impl Iterator<Item = usize> {
    (0..TAPES.len()).filter(move |&tape| released(tape) == ingress)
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
    cut: Cut,
    ingress: usize,
    left: usize,
    right: Option<Trial>,
    policy: Policy,
    cap: i64,
) -> Choice {
    let mut choice = Choice {
        trial: Trial::Never,
        effort: 0,
        why: "no acquisition right",
    };
    let Some(trial) = right else {
        return choice;
    };
    choice.why = "hold";
    let shield = matches!(policy, Policy::Guarded);
    match policy {
        Policy::Hold => return choice,
        Policy::Fixed(mask) => {
            if mask & (1 << (PHASES - 1 - left)) != 0 {
                choice.trial = trial;
                choice.why = "fixed";
            }
            return choice;
        }
        Policy::Guarded | Policy::Unshielded => {}
    }
    if ingress == 1 {
        choice.why = "one job: no choice to improve";
        return choice;
    }
    let peak = |trial| {
        menu(ingress)
            .map(|tape| cut.excess + book.peak(tape, cut.pair, trial, REVIEW, left))
            .max()
            .unwrap()
    };
    if shield && peak(Trial::Never) > cap {
        choice.why = "no room even for review";
        return choice;
    }
    choice.effort = REVIEW;
    // Past multiplicity cancels. Count each fresh tape, even on a shared word.
    let credit = CREDITS[cut.pair / 2];
    let value: i64 = menu(ingress)
        .map(|tape| {
            let cost = |action| book.get(tape, action, credit).cost();
            cost(Trial::Never) - cost(trial) - REVIEW
        })
        .sum();
    if value <= 0 {
        choice.why = "no priced gain";
    } else if shield && peak(trial) > cap {
        choice.why = "prefix cap";
    } else {
        choice.trial = trial;
        choice.why = "buy";
    }
    choice
}

const UNSUPPORTED: &str = "unsupported treatment observation history";

fn admit(ingress: usize) -> Result<(), &'static str> {
    menu(ingress).next().map(|_| ()).ok_or(UNSUPPORTED)
}

// On this menu every match has the same successor and bill difference.
fn settle<'a>(
    book: &Book,
    cut: Cut,
    ingress: usize,
    choice: Choice,
    word: impl Iterator<Item = &'a Observation> + Clone,
) -> Result<Cut, &'static str> {
    let (live, base) = menu(ingress)
        .map(|t| book.pair(t, cut.pair, choice.trial))
        .find(|(live, _)| live.word().eq(word.clone()))
        .ok_or(UNSUPPORTED)?;
    Ok(Cut {
        pair: outgoing(live, base),
        excess: cut.excess + choice.effort + live.cost() - base.cost(),
    })
}

#[derive(Debug, PartialEq, Eq)]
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
    let mut cut = OPEN;
    let mut credits = [Credit::EVEN; 2];
    let mut balance = 0;
    let mut output = Vec::with_capacity(PHASES);
    for (i, right) in rights.into_iter().enumerate() {
        let plant = TAPES[tape[i]];
        let ingress = plant.releases(0, &burst(0, plant.urgent_b)).len();
        admit(ingress)?;
        let choice = choose(book, cut, ingress, PHASES - 1 - i, right, policy, cap);
        // Only the literal plant driver and scorekeeper see the realized tape.
        let live = Window::play(plant, choice.trial, credits[0], restart);
        let baseline = Window::play(plant, Trial::Never, credits[1], false);
        cut = settle(book, cut, ingress, choice, live.word())?;
        let exposure = live.exposure(&baseline, choice.effort);
        credits = [live.credit(), baseline.credit()];
        let peak = balance + exposure.peak;
        balance += exposure.excess;
        output.push(Phase {
            choice,
            live,
            baseline,
            balance,
            peak,
        });
    }
    Ok(output)
}

fn show(phases: &[Phase], log: bool) {
    for (i, phase) in phases.iter().enumerate() {
        let choice = phase.choice;
        println!(
            "  phase {i}: {:?} ({}) reviews={} {:?}, cost={} baseline={} excess={} peak={}",
            choice.trial,
            choice.why,
            choice.effort,
            phase.live.ticks[END - 1].bill,
            phase.live.cost() + choice.effort,
            phase.baseline.cost(),
            phase.balance,
            phase.peak
        );
        if log {
            let ticks = phase.live.ticks.iter().zip(&phase.baseline.ticks);
            for (t, (step, control)) in ticks.enumerate() {
                show_tick(i, t, step, control);
            }
        }
    }
}

pub(in super::super) fn demo() -> Result<(), &'static str> {
    let book = Book::new(|tape, trial, credit| Window::play(tape, trial, credit, false));
    let (fixed, fixed_total) = oracle::best_fixed(&book, RIGHTS, CAP);
    println!("prefix cap={CAP}; review={REVIEW}; purchased read={FEE}; known rights={RIGHTS:?}");
    use Policy::*;
    let replay = |tape, rights, policy, cap| run(&book, tape, rights, policy, cap, true);
    for policy in [Hold, Fixed(fixed), Unshielded, Guarded] {
        println!("hidden B/A/B, {policy:?}:");
        show(
            &replay(CHANGED, RIGHTS, policy, CAP)?,
            matches!(policy, Guarded),
        );
    }
    println!("hidden B/A/B, guarded with room for two later deadline misses (cap={WIDE_CAP}):");
    show(&replay(CHANGED, RIGHTS, Guarded, WIDE_CAP)?, true);
    println!("quiet control, guarded:");
    let quiet = [TAPES.len() - 1; PHASES];
    show(&replay(quiet, RIGHTS, Guarded, CAP)?, false);
    let restricted = [Some(Trial::Side), Some(Trial::Shared), None];
    println!("side, shared, then revoked, guarded:");
    show(&replay(CHANGED, restricted, Guarded, WIDE_CAP)?, false);
    let feasible = oracle::best_policy(&book, RIGHTS, CAP).unwrap();
    let mut guarded_total = 0;
    for tape in oracle::tapes() {
        guarded_total += run(&book, tape, RIGHTS, Policy::Guarded, CAP, false)?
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

//! Compare preparation and hold rules for one worker under stated prices and deadlines.
//! `--blocks` scores minute-count tapes from stdin with the same rules.
//! `--warned` and `--echo` bill told hold rules on generated records from stdin.
//! `--hold-panel GOOGLE HELIOS` bills the supplied weeks of Google and Helios counts.
//! `--gap-boundaries` compares observed gap breakpoints with three fixed golden grids.
use morph::experimental::hold::{BlockClock, GapAccount, Slack, Tariff};
use morph::experimental::readiness::Work;

#[path = "readiness/gap_boundaries.rs"]
mod gap_boundaries;
#[path = "readiness/panel_draw.rs"]
mod panel_draw;
#[path = "readiness/panel_engine.rs"]
mod panel_engine;
#[path = "readiness/panel_public.rs"]
mod panel_public;
#[path = "readiness/preparation.rs"]
mod preparation;
#[path = "readiness/sparse.rs"]
mod sparse;
#[path = "readiness/told_report.rs"]
mod told_report;
use preparation::{
    Even, POLICIES, Run, Tick, WAITS, advise, prices, replay, replay_by, transition,
};
use sparse::sparse_arms;

#[cfg(test)]
#[path = "readiness/due_receipt.rs"]
mod due_receipt;

// Hold rules keep a started worker for some minutes after the last offer.
// A gap is the count of empty minutes between two minutes with offers. Letting a
// worker go and starting one again costs two moves, a warming minute and a waiting
// minute, so the break-even hold is `2 * price + 2` minutes, the timeout's horizon.
const GOLDEN: f64 = morph::ring::Golden::PHI;
const PLASTIC: f64 = morph::ring::Plastic::RHO;
const LADDERS: [&str; 3] = ["golden", "plastic", "doubling"];

// Hold lengths in whole minutes; the last entry is the hold. Golden and plastic
// climb by the forward law and descend by its inverse, so a step up undoes a step
// down exactly. Doubling halves with rounding down. A rung may take its law more than
// once: such a ladder is every second or third rung of the same one, counted from its seed, or
// from so many steps of the law above or below its seed.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ladder {
    Golden([usize; 2]),
    Plastic([usize; 3]),
    Doubling(usize),
}

impl Ladder {
    fn law(self) -> &'static str {
        match self {
            Ladder::Golden(_) => LADDERS[0],
            Ladder::Plastic(_) => LADDERS[1],
            Ladder::Doubling(_) => LADDERS[2],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Step {
    rung: Ladder,
    on: bool,      // off is a hold of zero, below the foot of the ladder
    stride: usize, // the times a rung takes the law
}

impl Step {
    // A kind is a law and, after it, the times a rung takes that law, once where none is given,
    // and then an `a` or a `b` for each step of the law above or below the hold it is seeded at
    // from which its rungs are counted.
    fn seed(kind: &str, even: usize) -> Self {
        let paced = kind.trim_end_matches(['a', 'b']);
        let law = paced.trim_end_matches(|c: char| c.is_ascii_digit());
        let stride = paced[law.len()..].parse().unwrap_or(1);
        let back = |ratio: f64, steps| (even as f64 / ratio.powi(steps)).round() as usize;
        let rung = match law {
            "golden" => Ladder::Golden([back(GOLDEN, 1), even]),
            "plastic" => Ladder::Plastic([back(PLASTIC, 2), back(PLASTIC, 1), even]),
            _ => Ladder::Doubling(even),
        };
        let once = Step {
            rung,
            on: true,
            stride: 1,
        };
        let from = kind[paced.len()..]
            .chars()
            .fold(once, |step, side| match side {
                'a' => step.up(usize::MAX),
                _ => step.down(),
            });
        Step { stride, ..from }
    }

    fn hold(self) -> usize {
        match self.rung {
            _ if !self.on => 0,
            Ladder::Golden([_, hold]) | Ladder::Plastic([_, _, hold]) | Ladder::Doubling(hold) => {
                hold
            }
        }
    }

    // The forward law until the hold has grown once for each time a rung takes it; no rung
    // beyond the first that spans a whole block.
    fn up(self, span: usize) -> Self {
        if !self.on {
            return Step { on: true, ..self };
        }
        let mut next = self;
        if self.hold() < span {
            for _ in 0..self.stride {
                let from = next.hold();
                while next.hold() == from {
                    next.rung = match next.rung {
                        Ladder::Golden([a, b]) => Ladder::Golden([b, a + b]),
                        Ladder::Plastic([a, b, c]) => Ladder::Plastic([b, c, a + b]),
                        Ladder::Doubling(b) => Ladder::Doubling(2 * b),
                    };
                }
            }
        }
        next
    }

    // The inverse law until the hold has shrunk as many times; off where that would leave no
    // shorter positive hold, so that a step up from off returns to the rung it left.
    fn down(self) -> Self {
        let mut next = self;
        for _ in 0..self.stride {
            let from = next.hold();
            while self.on && next.hold() == from {
                let rung = match next.rung {
                    Ladder::Golden([a, b]) => b.checked_sub(a).map(|c| Ladder::Golden([c, a])),
                    Ladder::Plastic([a, b, c]) => {
                        c.checked_sub(a).map(|d| Ladder::Plastic([d, a, b]))
                    }
                    Ladder::Doubling(b) => Some(Ladder::Doubling(b / 2)),
                };
                match rung.map(|rung| Step { rung, ..self }) {
                    Some(lower) if 0 < lower.hold() && lower.hold() <= from => next = lower,
                    _ => return Step { on: false, ..self },
                }
            }
        }
        next
    }
}

// A kind may end in `+even` or `-even`: the ladder of the kind before that ending, seeded and
// begun as that kind is, with the break-even hold added to its rungs (`true`) or taken from them.
fn amended(kind: &str, even: usize) -> (Step, Option<bool>) {
    let base = kind.trim_end_matches("+even").trim_end_matches("-even");
    let amend = (base != kind).then_some(kind.ends_with("+even"));
    (Step::seed(base, even), amend)
}

// Walk down through off, then up past the seed to the first rung spanning a block.
// Each caller collects and orders its own representation (hold lengths or billed steps).
fn ladder(step: Step, amend: Option<bool>, even: usize, span: usize) -> impl Iterator<Item = Step> {
    let down = std::iter::successors(Some(step), |s| s.on.then(|| s.down()));
    let up = std::iter::successors(Some(step), move |s| (s.hold() < span).then(|| s.up(span)));
    let added = (amend == Some(true)).then(|| Step {
        stride: step.stride,
        ..Step::seed(step.rung.law(), even)
    });
    down.chain(up.skip(1))
        .filter(move |s| amend != Some(false) || s.hold() != even)
        .chain(added)
}

// Every hold the ladder of a kind reaches from its seed, from off to the first rung spanning a
// block.
// Used by the fixed-grid control as well as ladder tests.
fn rungs(kind: &str, even: usize, span: usize) -> Vec<usize> {
    let (seed, amend) = amended(kind, even);
    let mut all: Vec<usize> = ladder(seed, amend, even, span).map(Step::hold).collect();
    all.sort_unstable();
    all.dedup();
    all
}

#[test]
fn rounded_ladders_stop_at_the_first_spanning_hold() {
    assert_eq!(
        rungs("golden", 18, 120),
        [0, 1, 3, 4, 7, 11, 18, 29, 47, 76, 123]
    );
    assert_eq!(
        rungs("plastic", 18, 120),
        [0, 2, 4, 6, 8, 10, 14, 18, 24, 32, 42, 56, 74, 98, 130]
    );
    assert_eq!(rungs("doubling", 6, 120), [0, 1, 3, 6, 12, 24, 48, 96, 192]);
    assert_eq!(rungs("golden", 4, 12), [0, 2, 4, 6, 10, 16]);
    assert_eq!(rungs("plastic", 4, 12), [0, 1, 2, 3, 4, 5, 7, 9, 12]);
    assert_eq!(rungs("doubling", 4, 12), [0, 1, 2, 4, 8, 16]);
    assert_eq!(rungs("golden", 18, 12), [0, 1, 3, 4, 7, 11, 18]);
    assert_eq!(rungs("doubling", 18, 18), [0, 1, 2, 4, 9, 18]);
}

// A rule's own estimate for one gap: idle until the hold runs out, then the break-even amount.
fn spent(hold: usize, gap: usize, even: usize) -> i64 {
    (hold.min(gap) + if hold < gap { even } else { 0 }) as i64
}

// What the tally stepper's estimate of a gap counts beyond worker minutes.
#[derive(Clone, Copy, PartialEq)]
enum Charge {
    Minutes, // nothing: `spent`
    // The read and test of each held minute, the test alone at a hold spanning the block, and
    // the three reads and two tests of the look a run-out forces.
    Ledger,
}

impl Charge {
    // One gap under one hold: minutes, or the units of the tariff once anything else is counted.
    fn spent(self, hold: usize, gap: usize, even: Even, span: usize) -> i64 {
        if self == Charge::Minutes {
            return spent(hold, gap, even.hold);
        }
        let held = hold.min(gap) as i64;
        let clock = even.looks(i64::from(hold < span), 1) * held;
        let ran_out = 0 < hold && hold < gap;
        even.idle * held
            + if hold < gap { even.restart } else { 0 }
            + clock
            + if ran_out { even.looks(3, 2) } else { 0 }
    }
}

// The full account again, kept by bracket. A rung is charged a constant for a gap longer than it
// and so much a minute for a gap it covers, so the gaps of each bracket between two rungs and
// their minutes give every sum; bracket `b` has the gaps that `b` rungs are shorter than.
#[derive(Clone, Default)]
struct Brackets {
    book: Option<GapAccount>,
    eager: Vec<i128>, // independent, unbilled replay verifier
    rebuilt: Vec<i128>,
    slack: Option<Grow>,
}

impl Brackets {
    fn summed(&self) -> u64 {
        self.book.as_ref().map_or(0, GapAccount::summings)
    }

    fn learn(
        &mut self,
        ladder: &mut [(Step, i64)],
        entry: Step,
        gap: usize,
        even: Even,
        span: usize,
        weight: i64,
    ) -> Step {
        let span = u32::try_from(span).unwrap();
        let book = self.book.get_or_insert_with(|| {
            let growth = match self.slack {
                None => Slack::None,
                Some(Grow::Never) => Slack::Once,
                Some(Grow::Ladder(r)) => Slack::Ratio(r),
            };
            GapAccount::on_ladder(
                even.tariff,
                ladder.iter().map(|(s, _)| s.hold()).collect(),
                entry.hold(),
                growth,
            )
            .unwrap()
        });
        let before = book.summings();
        let hold = book
            .learn(gap.try_into().unwrap(), span, weight.try_into().unwrap())
            .unwrap();

        // Research only: rebuild even on a skipped summing and compare every
        // rung against a literal account; neither check informs the decision.
        self.rebuilt.resize(ladder.len(), 0);
        self.eager.resize(ladder.len(), 0);
        book.totals_into(&mut self.rebuilt);
        let mut best = entry;
        let mut least = i128::MAX;
        for (((step, sum), eager), &rebuilt) in
            ladder.iter_mut().zip(&mut self.eager).zip(&self.rebuilt)
        {
            *eager += i128::from(weight)
                * i128::from(Charge::Ledger.spent(step.hold(), gap, even, span as usize));
            assert_eq!(rebuilt, *eager);
            *sum = rebuilt.try_into().unwrap();
            if rebuilt < least {
                least = rebuilt;
                best = *step;
            }
        }
        let at = ladder
            .binary_search_by_key(&hold, |(s, _)| s.hold())
            .unwrap();
        let prior = ladder
            .binary_search_by_key(&entry.hold(), |(s, _)| s.hold())
            .unwrap();
        let summed = before != book.summings();
        assert_eq!(
            ladder[at].0,
            if summed && self.eager[prior] > least {
                best
            } else {
                entry
            }
        );
        if ladder.len() > 1 {
            let lead = self
                .eager
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != at)
                .map(|(_, s)| *s - self.eager[at])
                .min()
                .unwrap();
            let (room, granted, _) = book.allowance();
            assert!(summed || self.eager[prior] - least <= granted);
            if summed {
                assert_eq!(room, lead + granted);
            } else {
                assert!((0..=lead + granted).contains(&room));
            }
        }
        ladder[at].0
    }
}

#[derive(Clone)]
struct Tally {
    step: Step,
    lead: [i64; 2], // what the hold spent beyond the neighbor above and below since the last move
    margin: Step,
    reach: usize,
    charge: Charge,
    account: Vec<(Step, i64)>, // under `kept`: every rung, the shortest first, and what it was charged
    amend: Option<bool>, // under `kept`: the break-even hold added to the ladder or taken from it
    kept: Option<Box<Brackets>>, // it sits on the rung its account by bracket has charged least
}

// The tally law at every level: the larger lead moves, once it exceeds the margin.
fn winner(lead: [i64; 2], margin: Step) -> Option<usize> {
    let margin = margin.hold() as i64;
    match lead {
        [up, down] if up > margin && up >= down => Some(0),
        [_, down] if down > margin => Some(1),
        _ => None,
    }
}

impl Tally {
    // The frozen stepper: any lead moves it, one rung.
    fn seed(step: Step) -> Self {
        let mut margin = step;
        while margin.on {
            margin = margin.down();
        }
        Tally {
            step,
            lead: [0; 2],
            margin,
            reach: 1,
            charge: Charge::Minutes,
            account: Vec::new(),
            amend: None,
            kept: None,
        }
    }

    // Learn from one ended gap standing for `weight` gaps of its length; return what the hold in
    // force spent on it.
    fn weigh(&mut self, gap: usize, even: Even, span: usize, weight: i64) -> i64 {
        let charge = self.charge;
        let cost = |hold: usize| charge.spent(hold, gap, even, span);
        let own = cost(self.step.hold());
        if let Some(kept) = self.kept.as_mut() {
            if self.account.is_empty() {
                self.account
                    .extend(ladder(self.step, self.amend, even.hold, span).map(|rung| (rung, 0)));
                self.account.sort_by_key(|(rung, _)| rung.hold());
            }
            assert!(charge == Charge::Ledger);
            self.step = kept.learn(&mut self.account, self.step, gap, even, span, weight);
            return own;
        }
        let mut near = [self.step; 2];
        for _ in 0..self.reach {
            near = [near[0].up(span), near[1].down()];
        }
        for (sum, other) in self.lead.iter_mut().zip(near) {
            *sum += weight * (own - cost(other.hold()));
        }
        if let Some(side) = winner(self.lead, self.margin) {
            (self.step, self.lead) = (near[side], [0; 2]);
        }
        own
    }
}

// How the spacing of a sparse stepper grows after a gap that did not move its hold.
#[derive(Clone, Copy)]
enum Grow {
    Never,       // it learns from every gap and pays no countdown
    Ladder(f64), // to the next whole number on this ratio
}

impl Grow {
    // The spacing after one that moved nothing.
    fn next(self, space: usize) -> usize {
        match self {
            Grow::Never => 1,
            Grow::Ladder(ratio) => (space + 1).max((space as f64 * ratio).ceil() as usize),
        }
    }
}

// A sparse stepper that counts blocks. It wakes for one block in each spacing and sleeps
// through the rest as a fixed hold at its rung; the spacing grows by one after a waking block
// that ended on the hold it began on and returns to one otherwise.
struct Nap {
    clock: BlockClock,
    blocks: u64,   // blocks that began
    woken: u64,    // those of them it woke for
    compared: u64, // those of them that followed a waking block
    slept: u64,    // gaps that ended while it slept
}

// Modeled work only: the learner never sees this count. A rebuild visits each
// bracket and each rung; growing the slack also inspects the spacing and move.
fn bracket_work(book: &GapAccount, before: u64, grows: bool) -> (u64, u64) {
    let n = book.rungs().len() as u64;
    let halves = u64::from((n + 1).next_power_of_two().trailing_zeros());
    let rebuilt = u64::from(book.summings() != before);
    let brackets = (n + 1) * book.span_count() as u64;
    (
        3 + rebuilt * (2 * brackets + u64::from(grows)),
        halves + 3 + rebuilt * (2 * n + u64::from(grows)),
    )
}

// The tally stepper learning from one gap in each spacing, the spacing growing while
// the hold stands still. A timeout request forces learning, even if mandatory service vetoes it.
struct Sparse {
    tally: Tally,
    grow: Grow,
    space: usize,  // gaps from one it learns from to the next
    left: usize,   // gaps until the next one it learns from
    ran_out: bool, // its age test failed in the gap in progress
    stay: bool,    // a run-out that moved nothing leaves the spacing and the countdown alone
    gaps: u64,     // gaps that ended
    top: u64,      // those of them that ended while the hold spanned the block
    skipped: u64,  // countdown only, not learned
    // Gaps learned from, and those of them that moved the hold: after a run-out, at spacing
    // one, at a wider spacing.
    causes: [[u64; 2]; 3],
    nap: Option<Nap>,
}

impl Sparse {
    fn seed(tally: Tally, grow: Grow) -> Self {
        Sparse {
            tally,
            grow,
            space: 1,
            left: 1,
            ran_out: false,
            stay: false,
            gaps: 0,
            top: 0,
            skipped: 0,
            causes: [[0; 2]; 3],
            nap: None,
        }
    }

    // A block begins. A stepper that counts blocks reads and tests its countdown, and after a
    // waking block reads the hold it woke on and tests it against its hold; return both counts.
    fn begin(&mut self) -> (u64, u64) {
        let Some(nap) = &mut self.nap else {
            return (0, 0);
        };
        let compared = u64::from(nap.clock.awake());
        let awake = nap.clock.begin(self.tally.step.hold());
        nap.blocks += 1;
        nap.woken += u64::from(awake);
        nap.compared += compared;
        self.ran_out &= awake; // a run-out whose gap ends in a sleeping block forces nothing
        (1 + compared, 1 + compared)
    }

    fn asleep(&self) -> bool {
        self.nap.as_ref().is_some_and(|nap| !nap.clock.awake())
    }

    // Learn from one ended gap, or count it; return the reads and tests it took.
    fn learn(&mut self, gap: usize, even: Even, span: usize) -> (u64, u64) {
        self.gaps += 1;
        self.top += u64::from(self.tally.step.hold() >= span);
        if let Some(nap) = self.nap.as_mut().filter(|nap| !nap.clock.awake()) {
            nap.slept += 1;
            return (0, 0);
        }
        let forced = std::mem::take(&mut self.ran_out);
        let counts = !matches!(self.grow, Grow::Never);
        if counts && !forced {
            self.left -= 1;
            if self.left > 0 {
                self.skipped += 1;
                return (1, 1);
            }
        }
        // A gap learned from on the countdown stands for the gaps skipped before it.
        let weight = if forced { 1 } else { self.space };
        let cause = if forced {
            0
        } else {
            1 + usize::from(self.space > 1)
        };
        let (before, summed) = (
            self.tally.step,
            self.tally.kept.as_ref().map(|kept| kept.summed()),
        );
        self.tally.weigh(gap, even, span, weight as i64);
        let moved = self.tally.step != before;
        self.causes[cause][0] += 1;
        self.causes[cause][1] += u64::from(moved);
        if !(forced && self.stay && !moved) {
            self.space = if forced || moved {
                1
            } else {
                self.grow.next(self.space)
            };
            self.left = self.space;
        }
        // A stepper reads the gap and the two leads and tests each lead. The account kept by
        // bracket reads the two numbers of the gap's bracket and the room, and tests its way to
        // the bracket by halves, whether the hold covers the gap, which end of the ladder is
        // cheaper and whether the room is used up; at a summing it reads every bracket's two
        // numbers and tests every rung twice, for the lowest sum and for the room. A countdown is
        // one more of each.
        let (reads, tests) = match &self.tally.kept {
            Some(kept) => bracket_work(
                kept.book.as_ref().unwrap(),
                summed.unwrap(),
                matches!(kept.slack, Some(Grow::Ladder(_))),
            ),
            None => (2, 2),
        };
        (1 + reads + u64::from(counts), tests + u64::from(counts))
    }
}

enum Rule {
    Fixed(usize),
    Sparse(Box<Sparse>), // the tally stepper keeping at its top rung and learning sparsely
}

impl Rule {
    fn hold(&self) -> usize {
        match self {
            Rule::Fixed(hold) => *hold,
            Rule::Sparse(sparse) => sparse.tally.step.hold(),
        }
    }

    // Learn from one ended gap; return the reads and tests it took.
    fn learn(&mut self, gap: usize, even: Even, span: usize) -> (u64, u64) {
        match self {
            Rule::Fixed(_) => (0, 0),
            Rule::Sparse(sparse) => sparse.learn(gap, even, span),
        }
    }

    // Whether a held minute needs no read: the hold is as long as the block and cannot run out.
    fn keeps(&self, span: usize) -> bool {
        matches!(self, Rule::Sparse(_)) && self.hold() >= span
    }

    // The age test requested release; this is not a receipt that the worker stopped.
    fn ran_out(&mut self) {
        if let Rule::Sparse(sparse) = self {
            sparse.ran_out = !sparse.asleep();
        }
    }

    // A block begins; return the reads and tests a rule that counts blocks took.
    fn begin(&mut self) -> (u64, u64) {
        match self {
            Rule::Sparse(sparse) => sparse.begin(),
            _ => (0, 0),
        }
    }
}

// What moves an arm to ask for a worker beyond its rule. `Keep` and `Start` are told, exactly
// and at no charge, that the next minute holds an offer. An echo is told nothing: it asks for
// the minute the next offer would come in if the gap now open repeated the last one.
#[derive(Clone, Copy)]
enum Warning {
    Unheard,
    Keep,  // a worker that is present stays
    Start, // and one that is absent starts
    // The empty minutes of the last two gaps, latest first; a twin asks only when they are equal.
    Echo {
        gaps: [Option<usize>; 2],
        twin: bool,
    },
}

struct Arm {
    name: String,
    rule: Rule,
    quiet: Option<usize>, // empty minutes since the last offer, across blocks
    carry: Option<usize>, // offers in the last minute of the block before
    warning: Warning,
}

// What a rule saw at one opening, for the control that repeats its timing.
#[derive(Clone, Copy)]
struct Seen {
    quiet: Option<usize>,
    skipped_clock: bool,
    timed: bool, // a held worker's age was tested
    shorter_than_block: bool,
}

impl Seen {
    // A held worker's age read at the opening after an offer: the offer already says it is zero.
    fn fresh(&self) -> bool {
        self.timed && self.shorter_than_block && !self.skipped_clock && self.quiet == Some(0)
    }
}

// A held worker reads the minute of the last offer and tests its age; a hold that is off holds nobody.
fn held(ready: bool, quiet: Option<usize>, hold: usize, learned: (u64, u64)) -> (bool, u64, u64) {
    if !ready || hold == 0 {
        return (false, learned.0, learned.1);
    }
    (
        quiet.is_some_and(|age| age < hold),
        learned.0 + 1,
        learned.1 + 1,
    )
}

impl Arm {
    // Count empty minutes from a completed bin; an offer ends the gap before it.
    fn ended(&mut self, closed: Option<usize>, skip: usize) -> Option<usize> {
        let gap = match (closed, &mut self.quiet) {
            (Some(0), Some(quiet)) => {
                *quiet += 1;
                None
            }
            (Some(0) | None, _) => None,
            (Some(_), quiet) => quiet.replace(0).filter(|&gap| gap > 0),
        };
        if let Some(quiet) = &mut self.quiet {
            *quiet += skip;
        }
        if let (Some(gap), Warning::Echo { gaps, .. }) = (gap, &mut self.warning) {
            *gaps = [Some(gap), gaps[0]];
        }
        gap
    }

    fn observe(
        &mut self,
        closed: Option<usize>,
        skip: usize,
        even: Even,
        span: usize,
    ) -> (u64, u64) {
        let gap = self.ended(closed, skip);
        gap.map_or((0, 0), |g| self.rule.learn(g, even, span))
    }

    // Advance only from a completed bin, before the service decision for this opening.
    fn opening(
        &mut self,
        closed: Option<usize>,
        skip: usize,
        ready: bool,
        even: Even,
        span: usize,
    ) -> ((bool, u64, u64), Seen) {
        let learned = self.observe(closed, skip, even, span);
        let hold = self.rule.hold();
        let mut decision = held(ready, self.quiet, hold, learned);
        if ready && self.rule.keeps(span) {
            assert!(decision.0);
            decision.1 -= 1;
        } else if ready && hold > 0 && !decision.0 {
            self.rule.ran_out();
        }
        (
            decision,
            Seen {
                quiet: self.quiet,
                skipped_clock: decision.1 == learned.0,
                timed: decision.2 > learned.1,
                shorter_than_block: hold < span,
            },
        )
    }

    // One cold service block; skipped minutes extend the quiet spell, not the worker's bill.
    fn told_decision<'a>(
        &'a mut self,
        tape: &'a [Tick],
        skip: usize,
        even: Even,
    ) -> impl FnMut(usize, bool) -> ((bool, u64, u64), Seen) + 'a {
        let begun = self.rule.begin();
        // A worker started ahead of an offer that was foretold, or that an echo expects, is not
        // the rule's to judge when that minute opens: it looks at no age there and counts no
        // run-out.
        let mut ahead = false;
        move |t, ready| {
            let closed = if t == 0 {
                self.carry.take()
            } else {
                Some(tape[t - 1].offers)
            };
            let (mut decision, reading) = self.opening(
                closed,
                if t == 0 { skip } else { 0 },
                ready && !ahead,
                even,
                tape.len(),
            );
            if t == 0 {
                decision.1 += begun.0;
                decision.2 += begun.1;
            }
            let foretold = tape.get(t + 1).is_some_and(|next| next.offers > 0);
            let told = match self.warning {
                Warning::Unheard => false,
                Warning::Keep => ready && foretold,
                Warning::Start => foretold,
                Warning::Echo { gaps, twin } => {
                    let asks = (!twin || gaps[0] == gaps[1])
                        && self
                            .quiet
                            .zip(gaps[0])
                            .is_some_and(|(quiet, gap)| quiet + 1 == gap);
                    // Each ask reads the mark the echo set and tests the age against it.
                    decision.1 += u64::from(asks);
                    decision.2 += u64::from(asks);
                    asks
                }
            };
            ahead = told && !ready && tape[t].offers == 0;
            decision.0 |= told;
            (decision, reading)
        }
    }

    fn run(&mut self, tape: &[Tick], skip: usize, even: Even) -> (Run, Vec<Seen>) {
        let mut seen = Vec::with_capacity(tape.len());
        let mut opening = self.told_decision(tape, skip, even);
        let run = replay_by(tape, |t, ready| {
            let (decision, reading) = opening(t, ready);
            seen.push(reading);
            decision
        });
        drop(opening);
        self.carry = tape.last().map(|tick| tick.offers);
        (run, seen)
    }
}

#[cfg(test)]
#[path = "readiness/hold_clock_tests.rs"]
mod hold_clock_tests;

// `--warned`: the break-even hold, the golden sleeping stepper and starting on demand, each as
// it is, then keeping a worker that is present when the next minute holds an offer, then also
// starting one that is absent. The warning is exact and free: the last two are not rules to run.
// `--echo`: the same three as they are, then with the echo, then with the twin echo. An echo is
// told nothing and pays for each ask, so these are rules that could run.
fn told_arms(mode: &str, even: Even) -> Vec<Arm> {
    let echo = |twin| Warning::Echo {
        gaps: [None; 2],
        twin,
    };
    let words = match mode {
        "--warned" => [
            ("", Warning::Unheard),
            ("kept-", Warning::Keep),
            ("warned-", Warning::Start),
        ],
        _ => [
            ("", Warning::Unheard),
            ("echo-", echo(false)),
            ("twin-", echo(true)),
        ],
    };
    let mut arms = Vec::new();
    for (word, warning) in words {
        let mut set = sparse_arms(even, "--warned");
        set.push(Arm {
            name: "demand".into(),
            rule: Rule::Fixed(0),
            quiet: None,
            carry: None,
            warning,
        });
        for mut arm in set {
            arm.name = format!("{word}{}", arm.name);
            arm.warning = warning;
            arms.push(arm);
        }
    }
    arms
}

#[cfg(test)]
#[path = "readiness/priced_timer.rs"]
mod priced_timer;

// Add what each sparse arm counted to its sums before a cold start replaces the arm: the gaps
// that ended, those ended at a hold spanning the block, those skipped, and those learned from
// and those of them that moved the hold, after a run-out, at spacing one and at a wider spacing.
// Then, for one that counts blocks: the gaps slept through, the blocks that began, those woken
// for, and those that followed a waking block.
fn bank(tops: &mut Vec<[u64; 13]>, arms: &[Arm]) {
    tops.resize(arms.len(), [0; 13]);
    for (sums, arm) in tops.iter_mut().zip(arms) {
        if let Rule::Sparse(sparse) = &arm.rule {
            let [[a, b], [c, d], [e, f]] = sparse.causes;
            let [g, h, i, j] = sparse.nap.as_ref().map_or([0; 4], |nap| {
                [nap.slept, nap.blocks, nap.woken, nap.compared]
            });
            let counts = [
                sparse.gaps,
                sparse.top,
                sparse.skipped,
                a,
                b,
                c,
                d,
                e,
                f,
                g,
                h,
                i,
                j,
            ];
            for (sum, count) in sums.iter_mut().zip(counts) {
                *sum += count;
            }
        }
    }
}

// `--warned` and `--echo`: for generated records, the seven counts behind the bill of each
// reference and each arm of `told_arms`, summed over a record, then for an arm the openings at
// which it tested its age, read it, and read it after an offer, and what `bank` counts. A
// `record NAME` line starts a record and a `reset` line a cold start.
fn told_bills(mode: &str) {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    for price in std::env::args().skip(2) {
        let price: u64 = price.parse().unwrap();
        let even = Even::of(&prices(price), true);
        let (mut arms, mut sums): (Vec<Arm>, Vec<Work>) = (Vec::new(), Vec::new());
        let mut tops = Vec::<[u64; 13]>::new();
        let mut clock = Vec::<[u64; 3]>::new(); // openings with the age tested, read, read after an offer
        let (mut record, mut cold) = ("", true);
        for line in input.lines().chain(["record"]) {
            if line == "reset" {
                cold = true;
            } else if let Some(next) = line.strip_prefix("record") {
                bank(&mut tops, &arms);
                let names = POLICIES[..2].iter().copied();
                let rows = names.chain(arms.iter().map(|arm| &*arm.name)).zip(&sums);
                for (at, (name, sum)) in rows.enumerate() {
                    let [a, b, c, d] = [sum.reads, sum.predicates, sum.idle, sum.warm];
                    let [e, f, g] = [sum.serving, sum.waits, sum.moves];
                    print!("{price} {record} {name} {a} {b} {c} {d} {e} {f} {g}");
                    let (clock, tops) = at
                        .checked_sub(2)
                        .map_or(([0; 3], [0; 13]), |arm| (clock[arm], tops[arm]));
                    for count in clock.iter().chain(&tops) {
                        print!(" {count}");
                    }
                    println!();
                }
                (record, cold) = (next.split_whitespace().next().unwrap_or(""), true);
                sums.clear();
                arms.clear(); // counted above; the cold start that follows makes them anew
                tops.clear();
                clock.clear();
            } else {
                let mut fields = line.split_whitespace();
                let skip: usize = fields.nth(1).unwrap().parse().unwrap();
                let tape: Vec<Tick> = fields
                    .map(|count| Tick {
                        offers: count.parse().unwrap(),
                        ..Tick::default()
                    })
                    .collect();
                if cold {
                    bank(&mut tops, &arms);
                    (arms, cold) = (told_arms(mode, even), false);
                }
                sums.resize(2 + arms.len(), Work::default());
                for (sum, &policy) in sums.iter_mut().zip(&POLICIES[..2]) {
                    *sum = sum.join(replay(&tape, policy, even.hold).work).unwrap();
                }
                clock.resize(arms.len(), [0; 3]);
                for (i, (sum, arm)) in sums[2..].iter_mut().zip(&mut arms).enumerate() {
                    let (run, seen) = arm.run(&tape, skip, even);
                    *sum = sum.join(run.work).unwrap();
                    for at in &seen {
                        let counts = [at.timed, at.timed && !at.skipped_clock, at.fresh()];
                        for (sum, count) in clock[i].iter_mut().zip(counts) {
                            *sum += u64::from(count);
                        }
                    }
                }
            }
        }
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("--gap-boundaries") => return gap_boundaries::run(),
        Some("--hold-panel") => {
            let mut args = std::env::args_os().skip(2);
            let (Some(google), Some(helios), None) = (args.next(), args.next(), args.next()) else {
                panic!("expected --hold-panel GOOGLE HELIOS");
            };
            return panel_public::run(google.as_ref(), helios.as_ref());
        }
        Some(mode @ ("--hold-warned" | "--hold-echo")) => return told_report::run(mode),
        Some("--blocks") => return preparation::blocks(),
        Some(mode @ ("--warned" | "--echo")) => return told_bills(mode),
        Some(mode) => panic!("unknown mode {mode}"),
        None => {}
    }
    preparation::generated();
}

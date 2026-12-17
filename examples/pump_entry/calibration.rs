//! Finite calibration witness: the fixture declares possible continuations, not the actual one.
use super::companion::{extend, tick};
use morph::experimental::cartan::Cartan;
use morph::polynomial::exact_quotient;

const TICKS: usize = 36;
const EARLY: usize = 10;
const LATE: usize = 22;
const DELTA: [i128; 9] = [2, 4, 6, 5, 4, 3, 2, 1, 3];
const DIVISORS: [&[i128]; 2] = [&[1, -2, 1], &[1, 0, -1, -1, 0, 1]];

struct Family {
    grams: [Cartan; 3],
    ticks: [Vec<Vec<i64>>; 3],
    parent: Vec<i128>,
}

impl Family {
    fn new() -> Self {
        let grams = [8, 9, 10].map(|n| Cartan::e_series(n).unwrap());
        let ticks = grams.each_ref().map(|g| g.coxeter_element().unwrap());
        let parent: Vec<_> = grams[1]
            .coxeter_law()
            .unwrap()
            .into_iter()
            .map(i128::from)
            .collect();
        assert!(exact_quotient(&parent, DIVISORS[1]).unwrap().is_some());
        assert!(exact_quotient(DIVISORS[1], DIVISORS[0]).unwrap().is_some());
        Self {
            grams,
            ticks,
            parent,
        }
    }

    fn law(&self, level: usize) -> &[i128] {
        DIVISORS.get(level).copied().unwrap_or(&self.parent)
    }
}

#[derive(Clone, Copy, Debug)]
enum Spec {
    Native {
        rank: usize,
        phase: i128,
        lift: usize,
    },
    Divisor {
        level: usize,
        sign: i128,
    },
}

impl Spec {
    fn tier(self) -> usize {
        match self {
            Self::Native { rank, lift, .. } => {
                if lift < TICKS {
                    2
                } else {
                    rank - 8
                }
            }
            Self::Divisor { level, .. } => level,
        }
    }

    fn prepare(self, family: &Family, staged: bool, work: &mut Work) -> State {
        let values = match self {
            Self::Native { rank, phase, lift } => {
                // Reserve the new slot only for a clock allowed to open it.
                let mut v = Vec::with_capacity(rank + usize::from(lift < TICKS));
                v.resize(rank, 0);
                if rank == 9 {
                    for (word, delta) in v.iter_mut().zip(DELTA) {
                        *word = phase * delta;
                    }
                    v[0] += 1;
                } else {
                    v[0] = phase;
                }
                work.setup += v.len();
                v
            }
            Self::Divisor { level, sign } => {
                // Scalar companion chart, with a cyclic prefix in the small law.
                // Extend it to the parent chart without obtaining any extra reads.
                let law = family.law(level);
                let n = law.len() - 1;
                let width = if staged { n } else { family.parent.len() - 1 };
                let mut seed = Vec::with_capacity(width);
                seed.resize(n, 0);
                seed[n - 1] = sign;
                work.setup += width + n * (width - n);
                extend(seed, law, width)
            }
        };
        State {
            spec: self,
            values,
            viable: true,
        }
    }
}

fn native(rank: usize, phase: i128, lift: usize) -> Spec {
    Spec::Native { rank, phase, lift }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Action(usize, i128);

#[derive(Clone, Copy)]
struct Sample {
    mark: i128,
    action: Action,
}

struct State {
    spec: Spec,
    values: Vec<i128>,
    viable: bool,
}

impl State {
    fn lift(&mut self, t: usize, work: &mut Work) {
        if matches!(self.spec, Spec::Native { lift, .. } if lift == t) {
            // Embed old simple roots, shifting only the branch. The new tip is zero.
            self.values.insert(8, 0);
            work.lift += self.values.len() - 8;
        }
    }

    fn mark(&self, family: &Family, t: usize) -> i128 {
        let v = &self.values;
        match self.spec {
            Spec::Native { .. } => {
                // A common marked old simple-root pairing in the nested chart.
                family.grams[v.len() - 8].rows()[t % 7]
                    .iter()
                    .zip(v)
                    .map(|(&c, x)| i128::from(c) * x)
                    .sum()
            }
            Spec::Divisor { .. } => v[0],
        }
    }

    fn action(&self) -> Action {
        let v = &self.values;
        match self.spec {
            // Coordinate seven in the common ten-node chart, absent at E8.
            Spec::Native { .. } => Action(v.len(), if v.len() == 8 { 0 } else { v[7] }),
            Spec::Divisor { level, .. } => Action([2, 5, 9][level], v[1]),
        }
    }

    fn sample(&self, family: &Family, t: usize) -> Sample {
        Sample {
            mark: self.mark(family, t),
            action: self.action(),
        }
    }

    fn advance(&mut self, family: &Family, work: &mut usize) {
        let n = self.values.len();
        *work += n;
        match self.spec {
            Spec::Native { .. } => {
                let v = &mut self.values;
                let tick = &family.ticks[n - 8];
                let image: [i128; 10] = std::array::from_fn(|i| {
                    tick.get(i).map_or(0, |row| {
                        row.iter()
                            .zip(v.iter())
                            .map(|(&a, x)| i128::from(a) * x)
                            .sum()
                    })
                });
                v.copy_from_slice(&image[..n]);
            }
            Spec::Divisor { level, .. } => {
                let law = if n == 9 {
                    &family.parent
                } else {
                    family.law(level)
                };
                tick(law, self.values.as_mut_slice());
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Arm {
    FullFirst,
    Staged,
    FixedFull,
}

#[derive(Debug, Default)]
struct Work {
    setup: usize,
    catch_up: usize,
    updates: usize,
    lift: usize,
    comparisons: usize,
    ordinary_reads: usize,
    signed_reads: usize,
    peak_model_words: usize,
    peak_history_words: usize,
}

impl Work {
    fn bill(&self) -> usize {
        self.setup
            + self.catch_up
            + self.updates
            + self.lift
            + self.comparisons
            + self.ordinary_reads
            + self.signed_reads
    }
}

struct Reader<'a> {
    family: &'a Family,
    specs: &'a [Spec],
    arm: Arm,
    pending: usize,
    states: Vec<State>,
    history: Vec<i128>,
    work: Work,
}

impl<'a> Reader<'a> {
    fn new(family: &'a Family, specs: &'a [Spec], arm: Arm) -> Self {
        let mut this = Self {
            family,
            specs,
            arm,
            pending: 0,
            states: Vec::new(),
            history: Vec::new(),
            work: Work::default(),
        };
        if !matches!(arm, Arm::Staged) {
            for _ in 0..3 {
                this.open_tier();
            }
        }
        this
    }

    fn record_width(&mut self, opening: usize) {
        let words = self.states.iter().map(|s| s.values.len()).sum::<usize>();
        self.work.peak_model_words = self.work.peak_model_words.max(words + opening);
    }

    fn open_tier(&mut self) {
        let staged = matches!(self.arm, Arm::Staged);
        let tier = self.pending;
        for &spec in self.specs.iter().filter(|s| s.tier() == tier) {
            let mut s = spec.prepare(self.family, staged, &mut self.work);
            self.record_width(s.values.len());
            for (t, &mark) in self.history.iter().enumerate() {
                s.lift(t, &mut self.work);
                self.work.comparisons += 1;
                s.viable = mark == s.mark(self.family, t);
                if !s.viable {
                    break;
                }
                s.advance(self.family, &mut self.work.catch_up);
            }
            if s.viable {
                self.states.push(s);
            }
        }
        self.pending += 1;
        if self.pending == 3 {
            self.history = Vec::new();
        }
    }

    fn decide(
        &mut self,
        t: usize,
        ordinary: i128,
        signed: Option<impl FnOnce() -> i128>,
    ) -> Option<Action> {
        if self.pending != 3 {
            self.open_tier();
        }
        for s in &mut self.states {
            s.lift(t, &mut self.work);
            if s.viable {
                self.work.comparisons += 1;
                s.viable = s.mark(self.family, t) == ordinary;
            }
        }
        self.record_width(0);
        self.work.ordinary_reads += 1;
        let action = if self.pending != 3 {
            self.history.push(ordinary);
            self.work.peak_history_words = self.work.peak_history_words.max(self.history.len());
            None
        } else {
            let action = self.agreement();
            if let Some(read) = signed
                && action.is_none()
                && self.states.iter().any(|s| s.viable)
            {
                let value = read();
                self.work.signed_reads += 1;
                for s in self.states.iter_mut().filter(|s| s.viable) {
                    self.work.comparisons += 1;
                    s.viable = s.action().1 == value;
                }
                self.agreement()
            } else {
                action
            }
        };
        if !matches!(self.arm, Arm::FixedFull) {
            self.states.retain(|s| s.viable);
        }
        action
    }

    fn agreement(&mut self) -> Option<Action> {
        let mut possible = self.states.iter().filter(|s| s.viable).map(State::action);
        let first = possible.next()?;
        possible
            .all(|a| {
                self.work.comparisons += 1;
                a == first
            })
            .then_some(first)
    }

    fn advance(&mut self) {
        for s in &mut self.states {
            s.advance(self.family, &mut self.work.updates);
        }
    }
}

#[derive(Clone, Copy)]
struct Tape {
    source: Spec,
    blind: bool,
    outside: usize,
}

impl Tape {
    fn new(source: Spec) -> Self {
        Self {
            source,
            blind: false,
            outside: TICKS,
        }
    }
}

#[derive(Debug, Default)]
struct Score {
    first: Option<(usize, usize)>,
    false_admissions: usize,
    abstentions: usize,
    return_after_lift: Option<(usize, usize)>,
}

fn replay(
    family: &Family,
    specs: &[Spec],
    tape: Tape,
    arm: Arm,
    mut issue: impl FnMut(Option<Action>),
) -> (Score, Work) {
    let mut oracle = tape.source.prepare(family, false, &mut Work::default());
    let mut reader = Reader::new(family, specs, arm);
    let mut score = Score::default();
    for t in 0..TICKS {
        oracle.lift(t, &mut Work::default());
        let sample = oracle.sample(family, t);
        let outside = t >= tape.outside;
        // The outside suffix is a foreign signal, not an extra reader hypothesis.
        let ordinary = if outside { 1 << 40 } else { sample.mark };
        let action = reader.decide(
            t,
            ordinary,
            (!tape.blind && t % 6 == 5).then_some(|| sample.action.1),
        );
        issue(action);
        match action {
            None => score.abstentions += 1,
            Some(a) if !outside && a == sample.action => {
                let bill = (t, reader.work.bill());
                score.first.get_or_insert(bill);
                if matches!(tape.source, Spec::Native { lift, .. } if t >= lift) {
                    score.return_after_lift.get_or_insert(bill);
                }
            }
            Some(_) => score.false_admissions += 1,
        }
        reader.advance();
        oracle.advance(family, &mut 0);
    }
    (score, reader.work)
}

fn native_specs() -> [Spec; 10] {
    [
        native(8, -1, TICKS),
        native(8, 1, TICKS),
        native(9, -1, TICKS),
        native(9, 1, TICKS),
        native(10, -1, TICKS),
        native(10, 1, TICKS),
        native(9, -1, EARLY),
        native(9, 1, EARLY),
        native(9, -1, LATE),
        native(9, 1, LATE),
    ]
}

fn divisor_specs() -> [Spec; 6] {
    std::array::from_fn(|i| Spec::Divisor {
        level: i / 2,
        sign: if i % 2 == 0 { -1 } else { 1 },
    })
}

const ARMS: [Arm; 3] = [Arm::FullFirst, Arm::Staged, Arm::FixedFull];

pub(super) fn run() {
    let family = Family::new();
    println!(
        "{TICKS} origins; 1 ordinary read, 1 optional signed read every sixth origin (unless blind). Fixed generated laws shared; bill uses unit setup/lift word, updated word, comparison and acquired scalar. Peak words exclude coefficients and metadata."
    );
    let report = |specs: &[Spec], name: &str, tape: Tape| {
        for arm in ARMS {
            let (score, work) = replay(&family, specs, tape, arm, |_| {});
            println!("{name} {arm:?}: {score:?}; bill={}; {work:?}", work.bill());
        }
    };
    let native = native_specs();
    for (name, index) in [
        ("steady E8", 1),
        ("steady E9", 3),
        ("steady E10", 4),
        ("hidden lift", 7),
    ] {
        report(&native, name, Tape::new(native[index]));
    }
    let mut blind = Tape::new(native[2]);
    blind.blind = true;
    report(&native, "null paired, blind", blind);
    let mut outside = Tape::new(native[1]);
    outside.outside = EARLY;
    report(&native, "outside suffix", outside);
    println!(
        "Same E9 companion tapes: (x-1)^2 divides (x²-1)(x³-1) divides E9. Action names the scalar law's degree, not the source rank."
    );
    let divisors = divisor_specs();
    for (name, index) in [("degree 2", 0), ("degree 5", 3), ("degree 9", 5)] {
        report(&divisors, name, Tape::new(divisors[index]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn actions(
        f: &Family,
        specs: &[Spec],
        t: Tape,
        arm: Arm,
    ) -> (Vec<Option<Action>>, Score, Work) {
        let mut issued = Vec::new();
        let (score, work) = replay(f, specs, t, arm, |a| issued.push(a));
        (issued, score, work)
    }

    #[test]
    fn calibration_equal_prefix_lift_and_outside_are_matched() {
        let f = Family::new();
        let specs = native_specs();
        for arm in ARMS {
            let base = Tape::new(specs[3]);
            let (plain, score, metered) = actions(&f, &specs, base, arm);
            assert!(score.first.is_some());
            assert_eq!(score.false_admissions, 0);
            assert!(metered.signed_reads > 0);
            let (lift, score, _) = actions(
                &f,
                &specs,
                Tape {
                    source: specs[7],
                    ..base
                },
                arm,
            );
            assert_eq!(plain[..EARLY], lift[..EARLY]);
            let recovery = score.return_after_lift.unwrap().0;
            assert!(recovery >= EARLY);
            assert_eq!(lift[recovery].unwrap().0, 10);
            assert_eq!(score.false_admissions, 0);
            let (outside, score, _) = actions(
                &f,
                &specs,
                Tape {
                    outside: EARLY,
                    ..base
                },
                arm,
            );
            assert_eq!(plain[..EARLY], outside[..EARLY]);
            assert!(outside[EARLY..].iter().all(Option::is_none));
            assert_eq!(score.false_admissions, 0);
        }
    }

    #[test]
    fn calibration_blind_pair_and_finite_counterfactual_agreement() {
        let f = Family::new();
        let specs = native_specs();
        for arm in ARMS {
            let base = Tape {
                blind: true,
                ..Tape::new(specs[2])
            };
            let (blind, score, work) = actions(&f, &specs, base, arm);
            let (opposite, _, _) = actions(
                &f,
                &specs,
                Tape {
                    source: specs[3],
                    ..base
                },
                arm,
            );
            assert_eq!(blind, opposite);
            assert_eq!(score.abstentions, TICKS);
            assert_eq!(work.signed_reads, 0);
        }
        for source in specs {
            let tape = Tape::new(source);
            let (full, _, work) = actions(&f, &specs, tape, Arm::FullFirst);
            let (fixed, score, baseline) = actions(&f, &specs, tape, Arm::FixedFull);
            let (staged, staged_score, _) = actions(&f, &specs, tape, Arm::Staged);
            assert_eq!(full, fixed);
            assert_eq!(staged[2..], fixed[2..]);
            assert_eq!(staged_score.false_admissions, 0);
            assert_eq!(score.false_admissions, 0);
            assert!(work.updates < baseline.updates);
        }
    }

    #[test]
    fn divisor_prefix_keeps_the_older_marks_across_advances() {
        // (x−1)² and seed (0,−1) give the signed ramp −t.
        let f = Family::new();
        let mut work = Work::default();
        let mut state = Spec::Divisor { level: 0, sign: -1 }.prepare(&f, false, &mut work);
        let width = f.parent.len() - 1;
        assert_eq!(work.setup, width + 2 * (width - 2));
        for t in 0..TICKS {
            let mark = -(t as i128);
            assert_eq!(state.mark(&f, t), mark);
            assert_eq!(state.action(), Action(2, mark - 1));
            assert_eq!(state.values[width - 1], mark - (width - 1) as i128);
            tick(f.law(0), state.values.as_mut_slice());
        }
    }

    #[test]
    fn calibration_divisors_keep_the_same_observable_scalar_sequences() {
        let f = Family::new();
        let specs = divisor_specs();
        for source in specs {
            let mut whole = source.prepare(&f, false, &mut Work::default());
            let mut short = source.prepare(&f, true, &mut Work::default());
            for t in 0..TICKS {
                let (a, b) = (whole.sample(&f, t), short.sample(&f, t));
                assert_eq!((a.mark, a.action), (b.mark, b.action));
                whole.advance(&f, &mut 0);
                short.advance(&f, &mut 0);
            }
            let tape = Tape::new(source);
            let (full, _, _) = actions(&f, &specs, tape, Arm::FullFirst);
            let (staged, score, work) = actions(&f, &specs, tape, Arm::Staged);
            assert_eq!(staged[2..], full[2..]);
            assert!(score.first.is_some());
            assert_eq!(score.false_admissions, 0);
            assert!(work.catch_up > 0);
        }
    }
}

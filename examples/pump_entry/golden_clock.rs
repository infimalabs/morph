//! Read a fifth-root clock inside the rank-nine companion, without treating its trace as growth.

const PARENT: [i64; 9] = [1, 1, 0, -1, -1, -1, -1, 0, 1];
const AFFINE: [i64; 5] = [1, 0, -1, -1, 0]; // (x^2 - 1)(x^3 - 1)
const FIFTH: [i64; 4] = [1; 4];
const PROJECT5: [i64; 9] = [3, 0, -2, -2, -1, 1, -1, 1, 1];
const SEED: [i64; 5] = [2, 1, -2, 3, 1];
const TICKS: usize = 90;
const CHANGE: usize = 40;

fn step<const N: usize>(s: &mut [i64; N], law: &[i64; N]) {
    let tail = s[N - 1];
    s.rotate_right(1);
    s[0] = 0;
    for (value, &coefficient) in s.iter_mut().zip(law) {
        if coefficient != 0 {
            *value -= coefficient * tail;
        }
    }
}

fn polynomial_on_parent(coefficients: [i64; 9], mut state: [i64; 9]) -> [i64; 9] {
    let mut result = [0; 9];
    for (degree, coefficient) in coefficients.into_iter().enumerate() {
        if coefficient != 0 {
            for (r, a) in result.iter_mut().zip(state) {
                *r += coefficient * a;
            }
        }
        if degree < 8 {
            step(&mut state, &PARENT);
        }
    }
    result
}

fn phase_state(phase: usize) -> [i64; 4] {
    if phase == 4 {
        FIFTH.map(|c| -c)
    } else {
        let mut state = [0; 4];
        state[phase] = 1;
        state
    }
}

fn pack(affine: [i64; 5], fifth: [i64; 4]) -> [i64; 9] {
    let a: [i64; 9] = std::array::from_fn(|i| affine.get(i).copied().unwrap_or(0));
    let d = std::array::from_fn(|i| fifth.get(i).copied().unwrap_or(0) - a[i]);
    let p = polynomial_on_parent(PROJECT5, d);
    std::array::from_fn(|i| 5 * a[i] + p[i])
}

fn parent_read(s: &[i64; 9]) -> i64 {
    // Constant coefficients after reduction modulo AFFINE plus modulo FIFTH.
    let numerator = 2 * s[0] - s[4] - s[7] - s[8];
    assert_eq!(numerator % 5, 0);
    numerator / 5
}

fn phase_read(phase: usize, tick: usize) -> i64 {
    match (phase + tick % 5) % 5 {
        0 => 1,
        4 => -1,
        _ => 0,
    }
}

#[derive(Clone, Copy, Debug)]
enum Mode {
    Whole,
    Split,
    Selective,
}

enum Clock {
    Unknown,
    Whole([i64; 9]),
    Child(usize),
}

#[derive(Debug, Default)]
struct Work {
    paid_marks: usize,
    candidate_checks: usize,
    builds: usize,
    children: usize,
    retirements: usize,
    parent_steps: usize,
    child_reads: usize,
    joins: usize,
    peak_words: usize,
}

struct Reader {
    mode: Mode,
    candidates: u8,
    fresh_checks: u8,
    affine: [i64; 5],
    clock: Clock,
    work: Work,
}

fn phases(mask: u8) -> impl Iterator<Item = usize> {
    (0..5).filter(move |i| mask & (1 << i) != 0)
}

fn unique(mask: u8) -> Option<usize> {
    (mask.count_ones() == 1).then(|| mask.trailing_zeros() as usize)
}

impl Reader {
    fn new(mode: Mode) -> Self {
        Self {
            mode,
            candidates: 0b1_1111,
            fresh_checks: 0,
            affine: SEED,
            clock: Clock::Unknown,
            work: Work {
                peak_words: 5,
                ..Work::default()
            },
        }
    }

    fn forecast(&mut self, tick: usize) -> Option<i64> {
        match &self.clock {
            Clock::Whole(s) => Some(parent_read(s)),
            Clock::Child(phase) => {
                self.work.child_reads += 1;
                self.work.joins += 1;
                Some(self.affine[0] + phase_read(*phase, tick))
            }
            Clock::Unknown => {
                let mut candidate = phases(self.candidates).map(|p| phase_read(p, tick));
                let first = candidate.next()?;
                candidate.all(|c| c == first).then(|| {
                    self.work.joins += 1;
                    self.affine[0] + first
                })
            }
        }
    }

    fn receive(&mut self, tick: usize, count: i64) {
        self.work.paid_marks += 1;
        self.work.candidate_checks += 5;
        let previous = unique(self.candidates);
        let compatible = phases(0b1_1111).fold(0, |mask, phase| {
            mask | (u8::from(self.affine[0] + phase_read(phase, tick) == count) << phase)
        });
        if self.candidates & compatible == 0 {
            // Restart on an actual contradiction, without inventing a change time.
            self.candidates = compatible;
            if matches!(self.clock, Clock::Child(_)) {
                self.work.retirements += 1;
            }
            self.clock = Clock::Unknown;
            self.fresh_checks = 0;
        } else {
            self.candidates &= compatible;
            if previous.is_some() {
                self.fresh_checks = self.fresh_checks.saturating_add(1);
            }
        }
        let Some(phase) = unique(self.candidates) else {
            return;
        };
        let child = matches!(self.mode, Mode::Split)
            || (matches!(self.mode, Mode::Selective) && self.fresh_checks >= 2);
        if child {
            if !matches!(self.clock, Clock::Child(_)) {
                self.work.children += 1;
                self.work.peak_words = self.work.peak_words.max(6);
                self.clock = Clock::Child(phase);
            }
        } else if matches!(self.clock, Clock::Unknown) {
            self.work.builds += 1;
            self.work.peak_words = self.work.peak_words.max(14);
            self.clock = Clock::Whole(pack(self.affine, phase_state((phase + tick % 5) % 5)));
        }
    }

    fn advance(&mut self) {
        step(&mut self.affine, &AFFINE);
        if let Clock::Whole(s) = &mut self.clock {
            self.work.parent_steps += 1;
            step(s, &PARENT);
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Tape {
    Known,
    Held(usize),
    Marked(usize),
    Change,
}

impl Tape {
    fn first_phase(self) -> usize {
        match self {
            Self::Held(p) | Self::Marked(p) => p,
            _ => 1,
        }
    }

    fn paid(self, tick: usize) -> bool {
        match self {
            Self::Known | Self::Change => tick % 5 <= 2,
            Self::Held(_) => tick.is_multiple_of(5),
            Self::Marked(_) => tick.is_multiple_of(5) || (tick >= 30 && tick % 5 == 2),
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Score {
    claims: usize,
    mistakes: usize,
    refusals: usize,
}

fn trial(tape: Tape, mode: Mode) -> (Score, Work) {
    let mut oracle = pack(SEED, phase_state(tape.first_phase()));
    let mut remainder = SEED;
    let mut reader = Reader::new(mode);
    let mut score = Score::default();
    for tick in 0..TICKS {
        let issued = reader.forecast(tick);
        if matches!(tape, Tape::Change) && tick == CHANGE {
            oracle = pack(remainder, phase_state((2 + tick) % 5));
        }
        let truth = parent_read(&oracle);
        if let Some(prediction) = issued {
            score.claims += 1;
            score.mistakes += usize::from(prediction != truth);
        } else {
            score.refusals += 1;
        }
        if tape.paid(tick) {
            reader.receive(tick, truth);
        }
        reader.advance();
        step(&mut oracle, &PARENT);
        step(&mut remainder, &AFFINE);
    }
    (score, reader.work)
}

pub(super) fn run() {
    println!(
        "Rank nine, one common five-word calibration, one scalar per paid mark, {TICKS} scored physical ticks. Forecast before looking. State slots exclude scalar control metadata; count parent updates, child readouts and signed rejoining separately."
    );
    for tape in [
        Tape::Known,
        Tape::Held(1),
        Tape::Held(2),
        Tape::Marked(1),
        Tape::Marked(2),
        Tape::Change,
    ] {
        for mode in [Mode::Whole, Mode::Split, Mode::Selective] {
            let (score, work) = trial(tape, mode);
            println!("{tape:?} {mode:?}: {score:?}; {work:?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use morph::experimental::cartan::Cartan;

    #[test]
    fn golden_clock_factor_and_integer_projector_match_the_native_rungs() {
        fn mod_fifth(law: &[i64]) -> [i64; 4] {
            let mut v = [0; 4];
            let mut z = [1, 0, 0, 0];
            for &a in law {
                for (r, c) in v.iter_mut().zip(z) {
                    *r += a * c;
                }
                step(&mut z, &FIFTH);
            }
            v
        }
        for n in [9, 10, 12] {
            let law = Cartan::e_series(n).unwrap().coxeter_law().unwrap();
            assert_eq!(mod_fifth(&law) == [0; 4], n == 9);
            if n == 9 {
                assert_eq!(law[..9], PARENT);
                assert_eq!(law[9], 1);
            }
        }
        for axis in 0..9 {
            let mut unit = [0; 9];
            unit[axis] = 1;
            let r = polynomial_on_parent(PROJECT5, unit);
            let c = std::array::from_fn(|i| 5 * unit[i] - r[i]);
            let mut p_step = r;
            let mut c_step = c;
            for _ in 0..5 {
                step(&mut p_step, &PARENT);
            }
            assert_eq!(p_step, r);
            assert_eq!(polynomial_on_parent(PROJECT5, r), r.map(|x| 5 * x));
            assert_eq!(polynomial_on_parent(PROJECT5, c), [0; 9]);
            step(&mut unit, &PARENT);
            assert_eq!(polynomial_on_parent(PROJECT5, unit), {
                step(&mut p_step, &PARENT);
                p_step
            });
            step(&mut c_step, &PARENT);
            assert_eq!(
                std::array::from_fn::<_, 9, _>(|i| p_step[i] + c_step[i]),
                unit.map(|x| 5 * x)
            );
        }
        assert_ne!(PROJECT5[0] % 5, 0);
    }

    #[test]
    fn golden_clock_signed_readout_matches_every_basis_pair_before_and_after_advancing() {
        for i in 0..5 {
            for j in 0..4 {
                let mut a = [0; 5];
                a[i] = -2;
                let mut b = [0; 4];
                b[j] = 3;
                let mut whole = pack(a, b);
                for _ in 0..31 {
                    assert_eq!(parent_read(&whole), a[0] + b[0]);
                    assert_eq!(whole, pack(a, b));
                    step(&mut whole, &PARENT);
                    step(&mut a, &AFFINE);
                    step(&mut b, &FIFTH);
                }
            }
        }
    }

    #[test]
    fn golden_clock_hidden_phase_cannot_spawn_but_changed_marks_resolve_it() {
        let mut readers = [Reader::new(Mode::Selective), Reader::new(Mode::Selective)];
        for t in 0..=32 {
            assert_eq!(readers[0].forecast(t), readers[1].forecast(t));
            if Tape::Marked(1).paid(t) {
                if t == 32 {
                    assert_eq!(readers[0].forecast(t), None);
                }
                for (i, reader) in readers.iter_mut().enumerate() {
                    reader.receive(t, reader.affine[0] + phase_read(i + 1, t));
                }
            }
            for reader in &mut readers {
                reader.advance();
            }
        }
        assert_eq!(readers[1].candidates, 1 << 2);
        assert_ne!(readers[0].candidates, readers[1].candidates);
        for p in [1, 2] {
            let (_, held) = trial(Tape::Held(p), Mode::Selective);
            let (_, marked) = trial(Tape::Marked(p), Mode::Selective);
            assert_eq!(held.children, 0);
            assert_eq!(marked.children, 1);
        }
    }

    #[test]
    fn golden_clock_selection_preserves_issued_scores_and_retires_on_real_contradiction() {
        for tape in [
            Tape::Known,
            Tape::Held(1),
            Tape::Held(2),
            Tape::Marked(1),
            Tape::Marked(2),
            Tape::Change,
        ] {
            let (expected, whole) = trial(tape, Mode::Whole);
            let (fixed, split) = trial(tape, Mode::Split);
            let (adaptive, selective) = trial(tape, Mode::Selective);
            assert_eq!(fixed, expected);
            assert_eq!(adaptive, expected);
            assert_eq!(whole.paid_marks, split.paid_marks);
            assert_eq!(whole.paid_marks, selective.paid_marks);
            if matches!(tape, Tape::Change) {
                assert_eq!(selective.children, 2);
                assert_eq!(selective.retirements, 1);
                assert!(selective.parent_steps < whole.parent_steps);
            }
        }
    }
}

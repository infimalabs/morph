//! Compare `turn::plastic` with conventional two-coordinate observation schedules.
use morph::turn;

#[cfg(test)]
#[path = "plastic_selector/interrupted.rs"]
mod interrupted;

#[path = "plastic_selector/movement.rs"]
mod movement;
#[path = "plastic_selector/onsets.rs"]
mod onsets;
#[path = "plastic_selector/packets.rs"]
mod packets;

const READS: usize = 128;
const SEED: u64 = 0x5eed_2d63_656c_6c73;
const SQRT2_RECIP: u64 = 0xb504_f333_f9de_6485;
const LATTICE_PERIOD: usize = 257;

#[derive(Clone, Copy, Debug)]
enum GridKind {
    Plain,
    Rotated,
    Scrambled,
    Moving,
}

#[derive(Clone, Copy, Debug)]
struct Grid {
    name: &'static str,
    channels: usize,
    lags: usize,
    kind: GridKind,
}

impl Grid {
    const fn cells(self) -> usize {
        self.channels * self.lags
    }

    fn transform(self, channel: usize, lag: usize, turn: usize) -> (usize, usize) {
        match self.kind {
            GridKind::Plain => (channel, lag),
            GridKind::Rotated => (self.channels - 1 - channel, self.lags - 1 - lag),
            GridKind::Scrambled => ((3 * channel + 1) % self.channels, (2 * lag + 1) % self.lags),
            GridKind::Moving => (
                (channel + turn / 4) % self.channels,
                (lag + turn / 7) % self.lags,
            ),
        }
    }

    fn map(self, positions: (u64, u64), turn_index: usize) -> usize {
        let channel = turn::rank(positions.0, self.channels as u64) as usize;
        let lag = turn::rank(positions.1, self.lags as u64) as usize;
        let (channel, lag) = self.transform(channel, lag, turn_index);
        channel * self.lags + lag
    }

    fn position_for(self, cell: usize, turn_index: usize) -> (u64, u64) {
        for channel in 0..self.channels {
            for lag in 0..self.lags {
                let positions = (midpoint(channel, self.channels), midpoint(lag, self.lags));
                if self.map(positions, turn_index) == cell {
                    return positions;
                }
            }
        }
        unreachable!("grid transform is a permutation")
    }
}

const TRAINING: [Grid; 3] = [
    Grid {
        name: "train 4x4",
        channels: 4,
        lags: 4,
        kind: GridKind::Plain,
    },
    Grid {
        name: "train 5x3",
        channels: 5,
        lags: 3,
        kind: GridKind::Plain,
    },
    Grid {
        name: "train 8x8",
        channels: 8,
        lags: 8,
        kind: GridKind::Plain,
    },
];

const HELD_OUT: [Grid; 6] = [
    Grid {
        name: "prime 7x5",
        channels: 7,
        lags: 5,
        kind: GridKind::Plain,
    },
    Grid {
        name: "power-two 8x4",
        channels: 8,
        lags: 4,
        kind: GridKind::Plain,
    },
    Grid {
        name: "skinny 3x17",
        channels: 3,
        lags: 17,
        kind: GridKind::Plain,
    },
    Grid {
        name: "rotated 5x7",
        channels: 5,
        lags: 7,
        kind: GridKind::Rotated,
    },
    Grid {
        name: "scrambled 7x5",
        channels: 7,
        lags: 5,
        kind: GridKind::Scrambled,
    },
    Grid {
        name: "moving-cut 6x5",
        channels: 6,
        lags: 5,
        kind: GridKind::Moving,
    },
];

fn midpoint(index: usize, count: usize) -> u64 {
    ((((2 * index + 1) as u128) << 63) / count as u128) as u64
}

fn splitmix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

fn radical_inverse(mut n: u64, base: u64) -> u64 {
    let mut place = (1_u128 << 64) / u128::from(base);
    let mut value = 0_u128;
    while n != 0 && place != 0 {
        value += u128::from(n % base) * place;
        n /= base;
        place /= u128::from(base);
    }
    value as u64
}

fn sobol(index: u64) -> (u64, u64) {
    let mut first = [0_u64; 64];
    let mut second = [0_u64; 64];
    for (i, direction) in first.iter_mut().enumerate() {
        *direction = 1_u64 << (63 - i);
    }
    second[0] = 1_u64 << 63;
    for i in 1..64 {
        second[i] = second[i - 1] ^ (second[i - 1] >> 1);
    }
    let gray = index ^ (index >> 1);
    let mut point = (0, 0);
    for (i, (&x, &y)) in first.iter().zip(&second).enumerate() {
        if gray & (1 << i) != 0 {
            point.0 ^= x;
            point.1 ^= y;
        }
    }
    point
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Selector {
    Plastic,
    DuplicateGolden,
    GoldenIndependent,
    Halton,
    Sobol,
    Lattice,
    RoundRobin,
    Random,
    Oracle,
}

impl Selector {
    const ALL: [Self; 9] = [
        Self::Plastic,
        Self::DuplicateGolden,
        Self::GoldenIndependent,
        Self::Halton,
        Self::Sobol,
        Self::Lattice,
        Self::RoundRobin,
        Self::Random,
        Self::Oracle,
    ];

    const fn index(self) -> usize {
        self as usize
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Plastic => "plastic pair",
            Self::DuplicateGolden => "duplicate golden",
            Self::GoldenIndependent => "golden + sqrt2",
            Self::Halton => "Halton 2/3",
            Self::Sobol => "Sobol",
            Self::Lattice => "trained lattice",
            Self::RoundRobin => "nested round-robin",
            Self::Random => "seeded random",
            Self::Oracle => "scorer oracle",
        }
    }
}

fn positions(
    selector: Selector,
    turn_index: usize,
    grid: Grid,
    lattice: usize,
    oracle_cell: Option<usize>,
) -> (u64, u64) {
    let k = turn_index as u64 + 1;
    match selector {
        Selector::Plastic => turn::plastic(k),
        Selector::DuplicateGolden => {
            let p = turn::golden(k);
            (p, p)
        }
        Selector::GoldenIndependent => (turn::golden(k), k.wrapping_mul(SQRT2_RECIP)),
        Selector::Halton => (radical_inverse(k, 2), radical_inverse(k, 3)),
        Selector::Sobol => sobol(k),
        Selector::Lattice => (
            midpoint(turn_index % LATTICE_PERIOD, LATTICE_PERIOD),
            midpoint((lattice * turn_index) % LATTICE_PERIOD, LATTICE_PERIOD),
        ),
        Selector::RoundRobin => {
            let cell = turn_index % grid.cells();
            (
                midpoint(cell / grid.lags, grid.channels),
                midpoint(cell % grid.lags, grid.lags),
            )
        }
        Selector::Random => (
            splitmix(SEED ^ k),
            splitmix(SEED.rotate_left(29) ^ k.wrapping_mul(0xd134_2543_de82_ef95)),
        ),
        Selector::Oracle => {
            grid.position_for(oracle_cell.unwrap_or(turn_index % grid.cells()), turn_index)
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Coverage {
    uncovered: usize,
    first_full: Option<usize>,
    discrepancy_scaled: usize,
}

fn coverage(selector: Selector, grid: Grid, lattice: usize) -> Coverage {
    let mut counts = [0_usize; 64];
    let mut first_full = None;
    for turn_index in 0..READS {
        let cell = grid.map(
            positions(selector, turn_index, grid, lattice, None),
            turn_index,
        );
        counts[cell] += 1;
        if first_full.is_none() && counts[..grid.cells()].iter().all(|&n| n != 0) {
            first_full = Some(turn_index + 1);
        }
    }
    let uncovered = counts[..grid.cells()].iter().filter(|&&n| n == 0).count();
    let discrepancy_scaled = counts[..grid.cells()]
        .iter()
        .map(|&n| (n * grid.cells()).abs_diff(READS))
        .max()
        .unwrap();
    Coverage {
        uncovered,
        first_full,
        discrepancy_scaled,
    }
}

fn tune_lattice() -> usize {
    const CANDIDATES: [usize; 8] = [3, 5, 7, 11, 13, 17, 19, 23];
    CANDIDATES
        .into_iter()
        .min_by_key(|&candidate| {
            TRAINING.iter().fold((0, 0), |(u, d), &grid| {
                let score = coverage(Selector::Lattice, grid, candidate);
                (u + score.uncovered, d + score.discrepancy_scaled)
            })
        })
        .unwrap()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fixture {
    NewPulse,
    MissingPulse,
    Burst,
    Lull,
    PhaseShift,
    Censored,
}

impl Fixture {
    const ALL: [Self; 6] = [
        Self::NewPulse,
        Self::MissingPulse,
        Self::Burst,
        Self::Lull,
        Self::PhaseShift,
        Self::Censored,
    ];

    const fn index(self) -> usize {
        self as usize
    }

    const fn sign(self) -> i8 {
        match self {
            Self::MissingPulse | Self::Lull => -1,
            _ => 1,
        }
    }

    const fn duration(self) -> usize {
        match self {
            Self::NewPulse | Self::MissingPulse => 1,
            Self::Burst | Self::Lull | Self::PhaseShift => 8,
            Self::Censored => 2,
        }
    }

    fn starts(self) -> std::ops::Range<usize> {
        let last = READS - self.duration();
        if self == Self::Censored {
            last..last + 1
        } else {
            4..last - 4
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Observation {
    cell: usize,
    residual: Option<i8>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Answer {
    cell: usize,
    sign: i8,
    at: usize,
}

fn onset(seed: u64, grid: Grid, fixture: Fixture, target: usize) -> usize {
    let starts = fixture.starts();
    if fixture == Fixture::Censored {
        return starts.start;
    }
    let key = grid.cells() * 31 + target * 7 + fixture.index();
    starts.start + splitmix(seed ^ key as u64) as usize % starts.len()
}

fn active_cell(fixture: Fixture, target: usize, cells: usize, at: usize, start: usize) -> usize {
    if fixture == Fixture::PhaseShift && at >= start + fixture.duration() / 2 {
        (target + 1) % cells
    } else {
        target
    }
}

fn decode(trace: &[Observation; READS]) -> Option<Answer> {
    trace.iter().enumerate().find_map(|(at, observation)| {
        observation.residual.and_then(|residual| {
            (residual != 0).then_some(Answer {
                cell: observation.cell,
                sign: residual.signum(),
                at,
            })
        })
    })
}

fn episode(
    grid: Grid,
    fixture: Fixture,
    target: usize,
    start: usize,
    read: impl Fn(usize, Option<usize>) -> usize,
) -> ([Observation; READS], Option<Answer>, bool) {
    let end = start + fixture.duration();
    let mut trace = [Observation::default(); READS];
    for (at, observation) in trace.iter_mut().enumerate() {
        let active = (start..end).contains(&at);
        let truth_cell = active_cell(fixture, target, grid.cells(), at, start);
        let oracle_cell = active.then_some(truth_cell);
        let cell = read(at, oracle_cell);
        let residual = if active && cell == truth_cell {
            if fixture == Fixture::Censored {
                None
            } else {
                Some(fixture.sign())
            }
        } else {
            Some(0)
        };
        *observation = Observation { cell, residual };
    }
    let answer = decode(&trace);
    let correct = answer.is_some_and(|answer| {
        let cell = active_cell(fixture, target, grid.cells(), answer.at, start);
        (start..end).contains(&answer.at) && answer.cell == cell && answer.sign == fixture.sign()
    });
    (trace, answer, correct)
}

#[derive(Clone, Copy, Default)]
struct Detection {
    eligible: usize,
    hits: usize,
    misses: usize,
    false_alarms: usize,
    abstentions: usize,
    delay_sum: usize,
    worst_delay: usize,
    reads: usize,
}

impl Detection {
    fn record(&mut self, start: usize, answer: Option<Answer>, correct: bool) {
        self.eligible += 1;
        self.reads += READS;
        if correct {
            let delay = answer.unwrap().at - start;
            self.hits += 1;
            self.delay_sum += delay;
            self.worst_delay = self.worst_delay.max(delay);
        } else {
            self.misses += 1;
            if answer.is_none() {
                self.abstentions += 1;
            } else {
                self.false_alarms += 1;
            }
        }
    }

    fn add(&mut self, other: Self) {
        self.eligible += other.eligible;
        self.hits += other.hits;
        self.misses += other.misses;
        self.false_alarms += other.false_alarms;
        self.abstentions += other.abstentions;
        self.delay_sum += other.delay_sum;
        self.worst_delay = self.worst_delay.max(other.worst_delay);
        self.reads += other.reads;
    }
}

fn packet_command(args: &[String]) -> std::io::Result<()> {
    use packets::{FRAME, HEADER, LOCAL, number, receive, send};
    use std::io;
    let input = io::stdin().lock();
    match args {
        [mode, size] if mode == "send" => send(
            input,
            io::BufWriter::new(io::stdout().lock()),
            number(Some(size))?,
        ),
        [mode, epoch, tick, count, limit] if mode == "read" => {
            let threshold: i64 = number(Some(limit))?;
            let count = number(Some(count))?;
            let (block, frames) = receive(input, number(Some(epoch))?, number(Some(tick))?, count)?;
            println!(
                "energy={} lag={} reversals={} score={} alarm={}",
                block.energy,
                block.lag,
                block.flips,
                block.score(),
                block.score() > threshold
            );
            println!(
                "frames={frames} bytes={} local_only={} raw={}",
                frames * FRAME,
                frames * LOCAL,
                frames * HEADER + 4 * u64::from(count)
            );
            Ok(())
        }
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "--packets send SIZE | --packets read EPOCH FIRST COUNT THRESHOLD",
        )),
    }
}

fn main() {
    let mode = std::env::args_os().nth(1);
    if mode.as_deref() == Some(std::ffi::OsStr::new("--packets")) {
        if let Err(error) = packet_command(&std::env::args().skip(2).collect::<Vec<_>>()) {
            eprintln!("unknown: {error}");
            std::process::exit(1);
        }
        return;
    }
    if mode.as_deref() == Some(std::ffi::OsStr::new("--drifting")) {
        movement::run();
        return;
    }
    let lattice = tune_lattice();
    if mode.as_deref() == Some(std::ffi::OsStr::new("--onsets")) {
        onsets::run(lattice);
        return;
    }
    println!(
        "Two-coordinate selector trial. Seed 0x{SEED:016x}; {READS} one-scalar reads per episode."
    );
    println!(
        "Mapping: each selector returns (x,y) u64; cell=(rank(x,channels),rank(y,lags)). Rotated reverses both ranks; scrambled applies (3c+1,2l+1); moving-cut adds floor(t/4),floor(t/7). One pair names one cell and buys one scalar read, never two observations."
    );
    println!(
        "Plastic multipliers: c13fa9a902a6328f / 91e10da5c79e7b1d. Duplicate golden reads one 9e3779b97f4a7c15 position twice; independent control pairs it with b504f333f9de6485. Halton bases 2/3; Sobol standard two-dimensional direction recurrence; lattice period {LATTICE_PERIOD}, generator {lattice}; nested round-robin is fixed cell order; random seed printed above."
    );
    println!(
        "Training only chose the lattice generator on 4x4, 5x3 and 8x8 coverage. Held-out grids and pulse phases were not used."
    );
    println!(
        "Keep test fixed before results: retain plastic only if it has strictly more correct held-out detections than the best usable conventional selector and no fewer in any fixture family, at equal reads and no extra false alarms. Oracle is diagnostic only."
    );
    println!(
        "Detector: first delivered nonzero signed residual at its labelled cell; silence and censored delivery abstain. Identical delivered transcripts must decode identically.\n"
    );

    println!(
        "Coverage after {READS} reads: grid | selector | uncovered | first-full/slowest-cover read | max |count*cells-reads| (exact scaled discrepancy)"
    );
    for grid in HELD_OUT {
        for selector in Selector::ALL {
            let score = coverage(selector, grid, lattice);
            let full = score.first_full.map_or("-".to_owned(), |n| n.to_string());
            println!(
                "{} | {} | {} | {} | {}",
                grid.name,
                selector.name(),
                score.uncovered,
                full,
                score.discrepancy_scaled
            );
        }
    }

    let (totals, families) = detect_held_out(lattice);

    println!(
        "\nDetection totals: selector | correct/eligible | misses | false alarms | abstentions | delay sum | worst delay | reads"
    );
    for selector in Selector::ALL {
        let score = totals[selector.index()];
        println!(
            "{} | {}/{} | {} | {} | {} | {} | {} | {}",
            selector.name(),
            score.hits,
            score.eligible,
            score.misses,
            score.false_alarms,
            score.abstentions,
            score.delay_sum,
            score.worst_delay,
            score.reads
        );
    }

    report_verdict(&totals, &families);
}

fn detect_held_out(lattice: usize) -> ([Detection; 9], [[Detection; 6]; 9]) {
    let mut totals = [Detection::default(); 9];
    let mut families = [[Detection::default(); 6]; 9];
    for grid in HELD_OUT {
        for fixture in Fixture::ALL {
            for target in 0..grid.cells() {
                let mut traces = [[Observation::default(); READS]; 9];
                let mut answers = [None; 9];
                let start = onset(SEED, grid, fixture, target);
                for selector in Selector::ALL {
                    let (trace, answer, correct) =
                        episode(grid, fixture, target, start, |at, oracle_cell| {
                            grid.map(positions(selector, at, grid, lattice, oracle_cell), at)
                        });
                    traces[selector.index()] = trace;
                    answers[selector.index()] = answer;
                    let score = &mut families[selector.index()][fixture.index()];
                    score.record(start, answer, correct);
                }
                for left in 0..Selector::ALL.len() {
                    for right in left + 1..Selector::ALL.len() {
                        if traces[left] == traces[right] {
                            assert_eq!(answers[left], answers[right]);
                        }
                    }
                }
            }
        }
    }
    for selector in Selector::ALL {
        for family in families[selector.index()] {
            totals[selector.index()].add(family);
        }
    }
    (totals, families)
}

fn report_verdict(totals: &[Detection; 9], families: &[[Detection; 6]; 9]) {
    let conventional = Selector::ALL[1..8]
        .iter()
        .copied()
        .max_by_key(|selector| {
            let score = totals[selector.index()];
            (
                score.hits,
                std::cmp::Reverse(score.false_alarms),
                std::cmp::Reverse(selector.index()),
            )
        })
        .unwrap();
    println!(
        "\nHeld-out fixture family | plastic correct/eligible | best conventional {} correct/eligible",
        conventional.name()
    );
    let mut no_worse = true;
    for fixture in Fixture::ALL {
        let plastic = families[Selector::Plastic.index()][fixture.index()];
        let control = families[conventional.index()][fixture.index()];
        no_worse &= plastic.hits >= control.hits && plastic.false_alarms <= control.false_alarms;
        println!(
            "{fixture:?} | {}/{} | {}/{}",
            plastic.hits, plastic.eligible, control.hits, control.eligible
        );
    }
    let plastic = totals[Selector::Plastic.index()];
    let control = totals[conventional.index()];
    let keep = plastic.hits > control.hits
        && plastic.false_alarms <= control.false_alarms
        && plastic.reads == control.reads
        && no_worse;
    println!(
        "\nVerdict: plastic selector {}. Plastic {}/{} correct versus {}/{} for {}; family floor satisfied={no_worse}; equal reads={}. Existing behavior unchanged.",
        if keep { "passes" } else { "fails" },
        plastic.hits,
        plastic.eligible,
        control.hits,
        control.eligible,
        conventional.name(),
        plastic.reads == control.reads
    );
    println!(
        "The oracle knows the planted active cell but still receives one scalar and cannot recover censored delivery. No selector predicts unobserved values; no quadratic conservation, API or default change is claimed."
    );
}

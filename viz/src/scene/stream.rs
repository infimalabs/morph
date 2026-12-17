//! A stream of integer samples, read as they arrive. Each sample is judged by
//! `rank::Reader` against candidate laws, granted a cell by `credit::serve`,
//! and owned by the cell `Partition::locate` finds for its value. When no
//! candidate fits, `rank::infer` may learn the law the newest samples follow
//! and add it; when no law of low order fits either, the shortest delay at
//! which the newest samples repeat within the error may be added instead.
//! New samples append dots; outgrowing the box lays every dot again.

use core::fmt::Write;

use morph::credit;
use morph::experimental::rank::{self, Abstain, AfterMiss, Reader, Verdict};
use morph::partition::Partition;
use morph::turn;

use super::{GUIDE, Label, PALETTE, Refusal, STRIDE, Side, cells, fractions, push};

mod advice;
mod closest;
mod delay;
#[cfg(any(target_arch = "wasm32", test))]
pub(super) mod guide;
mod parts;
mod phase;
mod rows;
mod wave;
pub use rows::{RowForm, Rows, Strands, parse_rows};

/// Candidate laws when the page gives none: constant, the sixth turn
/// x^2 - x + 1, and the quarter turn x^2 + 1, coefficients oldest first.
pub const LAWS: &str = "-1 1; 1 -1 1; 1 0 1";
/// Highest order `rank::infer` is asked for.
const ORDER: usize = 8;
/// Newest samples a learned law must explain: what `rank::infer` needs for
/// [`ORDER`], and four more it checks.
const LEARN: usize = 2 * ORDER + 4;
/// Keep the dense step-up certificate for the original search range.
/// Longer learned delays use only the candidate checks.
const DENSE_ORDER: usize = ORDER * ORDER;
/// Most samples a stream keeps.
pub const LIMIT: usize = 1 << 20;
/// Most stored samples read again per frame after a setting changes, so a
/// full stream replays over frames instead of stalling one.
pub const REPLAY: usize = 8192;
/// Highest total `credit::serve` never refuses from zero balances, as its
/// documentation states for every split into at most ten cells.
const GRANTABLE: u64 = 1 << 57;

/// How the dots are placed, in rising dimension.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Shape {
    /// Arrival across, sample up.
    Time,
    /// The previous sample across, the sample up, arrival in depth: a law of
    /// order two traces a closed curve or a line in the front view.
    Plane,
    /// The two previous samples and the sample: the delay space a law of
    /// order three lives in.
    Space,
    /// A chosen turn: two contrasts in front, common level in depth.
    Wave(wave::Wave),
}

impl Shape {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "time" => Self::Time,
            "plane" => Self::Plane,
            "space" => Self::Space,
            "wave" => Self::Wave(wave::Wave::SIX),
            _ => return None,
        })
    }

    fn name(self) -> &'static str {
        match self {
            Self::Time => "time",
            Self::Plane => "plane",
            Self::Space => "space",
            Self::Wave(_) => "wave",
        }
    }

    /// Follow higher orders in space, showing three coordinates at a time.
    fn holding(order: usize) -> Self {
        match order {
            0 | 1 => Self::Time,
            2 => Self::Plane,
            _ => Self::Space,
        }
    }

    /// The box the dots fill.
    fn bounds(self) -> [f32; 6] {
        match self {
            Self::Time => [-1.0, -1.0, 0.0, 1.0, 1.0, 0.0],
            Self::Wave(_) => [-4. / 3., -1.16, -1., 4. / 3., 1.16, 1.],
            _ => [-1.0, -1.0, -1.0, 1.0, 1.0, 1.0],
        }
    }
}

/// A chart choice: `auto` follows the laws, `None`; any other name holds
/// that chart.
pub fn parse_chart(name: &str) -> Option<Option<Shape>> {
    match name {
        "auto" => Some(None),
        name => Shape::parse(name).map(Some),
    }
}

/// How the dots are colored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hue {
    /// `rank::Reader`'s verdict on the sample: the forecasting law's color.
    Verdict,
    /// The cell `credit::serve` grants the sample.
    Grant,
    /// The cell `Partition::locate` finds for the sample's value.
    Owner,
}

impl Hue {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "verdict" => Self::Verdict,
            "grant" => Self::Grant,
            "owner" => Self::Owner,
            _ => return None,
        })
    }

    fn name(self) -> &'static str {
        match self {
            Self::Verdict => "verdict",
            Self::Grant => "grant",
            Self::Owner => "owner",
        }
    }
}

/// The stream's readers and display choices.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub laws: Result<Vec<Vec<i64>>, Refusal>,
    /// Counts each reading may be off by.
    pub error: u64,
    /// Optional, separately checked layout of the text feed for advice only.
    pub aligned: Option<Result<usize, &'static str>>,
    /// A declared row form: each channel read as its own strand.
    pub rows: Result<Option<RowForm>, Refusal>,
    /// Whether a sample no candidate fits asks `rank::infer` for a new law.
    pub learn: bool,
    /// The chart held, or `None` to start on time and move up to the
    /// lowest chart holding each law that forecasts.
    pub shape: Option<Shape>,
    pub hue: Hue,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            laws: parse_laws(LAWS),
            error: 0,
            aligned: None,
            rows: Ok(None),
            learn: true,
            shape: None,
            hue: Hue::Grant,
        }
    }
}

/// Parse laws separated by semicolons or new lines, each a list of integer
/// coefficients, oldest first, separated by spaces or commas.
pub fn parse_laws(text: &str) -> Result<Vec<Vec<i64>>, Refusal> {
    let laws: Vec<Vec<i64>> = text
        .split([';', '\n'])
        .map(|law| {
            law.split(|c: char| c == ',' || c.is_whitespace())
                .filter(|part| !part.is_empty())
                .map(|part| part.parse().map_err(|_| Refusal::Laws))
                .collect::<Result<Vec<i64>, Refusal>>()
        })
        .filter(|law| law.as_ref().map_or(true, |law| !law.is_empty()))
        .collect::<Result<_, _>>()?;
    if laws.len() > PALETTE.len() {
        return Err(Refusal::Laws);
    }
    Ok(laws)
}

/// Samples in `text`: every number, rounded to a whole count. Returns the
/// samples and how many tokens were not numbers.
pub fn parse_samples(text: &str) -> (Vec<i64>, usize) {
    let mut skipped = 0;
    let samples = text
        .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .filter_map(|part| match part.parse::<f64>() {
            Ok(value) if value.is_finite() => Some(value.round() as i64),
            _ => {
                skipped += 1;
                None
            }
        })
        .collect();
    (samples, skipped)
}

/// Readings the reader keeps: enough for every law's window twice over.
fn capacity(laws: &[Vec<i64>]) -> usize {
    2 * laws.iter().map(Vec::len).max().unwrap_or(1) + 2
}

/// Samples per demo segment.
pub const SEGMENT: u64 = 240;
/// The demo's laws, a segment each, with noise between: the sixth turn, the
/// third turn x^3 - 1, the quarter turn, and the twelfth turn x^4 - x^2 + 1,
/// all bounded so no segment dwarfs the others. The default candidates name
/// the first and third; the reader must learn the others.
const DEMO: [&[i64]; 6] = [
    &[1, -1, 1],
    &[],
    &[-1, 0, 0, 1],
    &[1, 0, 1],
    &[],
    &[1, 0, -1, 0, 1],
];

/// Demo sample `i` given the samples before it: inside a law's segment, the
/// word `rank::next_word` forces from the newest samples; otherwise, and for
/// the seeds a law needs, small noise read from `turn::golden(i)`.
pub fn demo(i: u64, words: &[i64]) -> i64 {
    let law = DEMO[(i / SEGMENT) as usize % DEMO.len()];
    let noise = (turn::golden(i) >> 60) as i64 - 8;
    let seeded = (i % SEGMENT) as usize >= law.len().saturating_sub(1);
    if law.is_empty() || !seeded {
        return noise;
    }
    rank::next_word(law, words).unwrap_or(noise)
}

/// What the demo feeds, segment by segment.
pub fn describe_demo() -> String {
    let segments: Vec<String> = DEMO
        .iter()
        .map(|law| match law.is_empty() {
            true => "noise".to_string(),
            false => polynomial(law),
        })
        .collect();
    format!("demo, {SEGMENT} each: {}", segments.join(" · "))
}

/// What the readers said about one sample.
#[derive(Clone, Copy, Debug)]
struct Mark {
    verdict: Verdict,
    grant: usize,
    owner: usize,
}

/// A sample a law of several blocks forecasts from, drawn with its parts.
#[derive(Clone, Copy, Debug)]
struct Parted {
    at: usize,
    law: usize,
    /// Where its parts begin in [`Stream::parts`], one per block.
    start: usize,
}

/// A stream being read.
#[derive(Debug)]
pub struct Stream {
    laws: Vec<Vec<i64>>,
    descriptions: Vec<parts::Description>,
    /// Laws the page gave; the rest were learned.
    given: usize,
    reader: Reader,
    error: u64,
    learn: bool,
    /// The chart drawn.
    shape: Shape,
    /// Whether the chart follows the laws.
    auto: bool,
    /// Each move up of a following chart: samples read, and the law.
    moves: Vec<(usize, usize)>,
    hue: Hue,
    ends: Vec<u64>,
    owed: Vec<i64>,
    drift: morph::split::PrefixDrift,
    words: Vec<i64>,
    marks: Vec<Mark>,
    aligned: Option<Result<advice::Aligned, &'static str>>,
    waiting: &'static str,
    /// The forecast standing for the next sample, and its law.
    pending: Option<(usize, i64)>,
    /// What the most recent arrival tested, before any restart or learning.
    tested: Option<(usize, i64)>,
    /// Per law: forecasts made, and those the next sample kept.
    forecasts: Vec<u64>,
    kept: Vec<u64>,
    delays: delay::Delays,
    phase: phase::Phase,
    /// Each sample a law of several blocks forecasts from, oldest first.
    parted: Vec<Parted>,
    /// Every block's part of each parted sample: exact numerators over the
    /// law's [`Projectors::scale`](morph::experimental::polynomial::Projectors::scale).
    parts: Vec<i128>,
    /// Samples such a law forecasts from whose parts exhausted exact arithmetic.
    unparted: u64,
    /// Verdicts by kind: forecast, step down, step up, too few, several,
    /// neither, overflow.
    tally: [u64; 7],
    /// For each run of missing ticks: the sample after it, and the ticks
    /// missing through it.
    gaps: Vec<(usize, usize)>,
    /// Squared differences at each delay over the newest ticks.
    returns: closest::Returns,
    chart: Chart,
}

impl Stream {
    pub fn new(settings: &Settings, weights: &[f64], total: u64) -> Result<Self, Refusal> {
        let laws = settings.laws.clone()?;
        let reader = Reader::new(
            laws.clone(),
            capacity(&laws),
            settings.error,
            AfterMiss::Restart,
        )
        .ok_or(Refusal::Laws)?;
        if total > GRANTABLE {
            return Err(Refusal::Grants);
        }
        let mut ends = Vec::new();
        let widths = fractions(cells(&mut ends, weights, total)?);
        let n = widths.len();
        let mut drift = morph::split::PrefixDrift::default();
        drift.reset(&widths).ok_or(Refusal::Weights)?;
        Ok(Self {
            given: laws.len(),
            descriptions: laws
                .iter()
                .map(|law| parts::Description::new(law))
                .collect(),
            forecasts: vec![0; PALETTE.len()],
            kept: vec![0; PALETTE.len()],
            laws,
            reader,
            error: settings.error,
            learn: settings.learn,
            shape: settings.shape.unwrap_or(Shape::Time),
            auto: settings.shape.is_none(),
            moves: Vec::new(),
            hue: settings.hue,
            ends,
            owed: vec![0; n],
            drift,
            words: Vec::new(),
            marks: Vec::new(),
            aligned: settings
                .aligned
                .map(|layout| layout.and_then(advice::Aligned::new)),
            waiting: "Too few samples. Add more samples.",
            pending: None,
            tested: None,
            tally: [0; 7],
            gaps: Vec::new(),
            returns: closest::Returns::new(closest::LOOKBACK, closest::LONGEST),
            delays: delay::Delays::default(),
            phase: phase::Phase::default(),
            parted: Vec::new(),
            parts: Vec::new(),
            unparted: 0,
            chart: Chart::default(),
        })
    }

    /// Samples read so far.
    pub fn words(&self) -> &[i64] {
        &self.words
    }

    /// Invalid optional controls do not stop the sample reader.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn input_warning(&self) -> Option<&'static str> {
        match &self.aligned {
            Some(Err(reason)) => Some(*reason),
            _ => None,
        }
    }

    /// The samples read so far, giving up the stream.
    pub fn into_words(self) -> Vec<i64> {
        self.words
    }

    pub fn is_full(&self) -> bool {
        self.words.len() >= LIMIT
    }

    /// A tick with no sample. The reader's history and the delay returns
    /// restart, so no forecast is scored and no law fitted across the gap.
    pub fn miss(&mut self) {
        self.pending = None;
        self.tested = None;
        self.waiting = "Missing reading. Waiting for a new run.";
        self.phase.stop();
        self.delays = delay::Delays::default();
        self.reader.restart();
        self.returns.push(None);
        let at = self.words.len();
        match self.gaps.last_mut() {
            Some((after, missed)) if *after == at => *missed += 1,
            _ => self.gaps.push((at, self.missed() + 1)),
        }
    }

    /// Ticks missing so far.
    pub fn missed(&self) -> usize {
        self.gaps.last().map_or(0, |&(_, missed)| missed)
    }

    /// The first sample after the last gap at or before sample `i`, and the
    /// ticks missing before sample `i`.
    fn run(&self, i: usize) -> (usize, usize) {
        let k = self.gaps.partition_point(|&(after, _)| after <= i);
        k.checked_sub(1).map_or((0, 0), |k| self.gaps[k])
    }

    /// Read one sample through every reader.
    pub fn push(&mut self, word: i64) {
        if self.is_full() {
            return;
        }
        self.tested = self.pending.take();
        if let Some((law, value)) = self.tested {
            self.kept[law] += u64::from(value == word);
            if value != word {
                self.phase.start(law, &self.laws[law], self.words.len());
            }
        }
        self.words.push(word);
        self.returns.push(Some(word));
        if let Some(Ok(aligned)) = &mut self.aligned {
            aligned.receive(&self.words);
        }
        let verdict = self.reader.push(word);
        self.stand(verdict);
        let shares = match Partition::from_ends(&self.ends) {
            Some(shares) => shares,
            None => unreachable!("Weights::partition writes nondecreasing ends"),
        };
        let grant = match credit::serve(&mut self.owed, shares) {
            Some(cell) => cell,
            None => unreachable!("totals up to 2^57 never overflow from zero balances"),
        };
        let total = shares.total();
        let owner = match shares.locate(turn::rank(turn::golden(word as u64), total)) {
            Some((cell, _)) => cell,
            None => unreachable!("rank lies below a nonzero total, the last end"),
        };
        self.drift
            .receive(grant)
            .expect("grant is a cell and the stream is below LIMIT");
        let kind = match verdict {
            Verdict::Forecast { .. } => 0,
            Verdict::StepDown { .. } => 1,
            Verdict::StepUp { .. } => 2,
            Verdict::Abstain(Abstain::TooFew) => 3,
            Verdict::Abstain(Abstain::Several) => 4,
            Verdict::Abstain(Abstain::Neither) => 5,
            Verdict::Overflow => 6,
        };
        // A step up certifies an order beyond every candidate; neither
        // certifies nothing, but a lower law may still fit.
        if self.learn && matches!(kind, 2 | 5) {
            self.learn();
        }
        // The stored cycle may bridge a restart, never overrule a verdict
        // or supply a sample to inference. Keep the reader's mark unchanged.
        if kind == 3 {
            if let Some(issue) = self.phase.next(&self.words, &self.laws) {
                self.pending = Some(issue);
                self.waiting = "";
            }
        } else {
            self.phase.stop();
        }
        // Learning can replace the verdict with a forecast. Count only the
        // answer standing now, never the intermediate ones from replay.
        if let Some((law, _)) = self.pending {
            self.forecasts[law] += 1;
            self.separate(law);
            let up = Shape::holding(self.laws[law].len() - 1);
            if self.auto && up > self.shape {
                self.shape = up;
                self.moves.push((self.words.len(), law));
            }
        }
        self.tally[kind] += 1;
        self.marks.push(Mark {
            verdict,
            grant,
            owner,
        });
    }

    /// Ask `rank::infer` for the lowest law the newest [`LEARN`] samples
    /// follow, and start reading with it too. A factor x^k of the law only
    /// excuses the oldest k samples, as when the window straddles the start
    /// of a law, so it is dropped. When it yields no law up to [`ORDER`],
    /// try the shortest delay supported by the uninterrupted run.
    fn learn(&mut self) {
        if self.laws.len() >= PALETTE.len() {
            return;
        }
        // Never fit across a gap.
        let since = self.gaps.last().map_or(0, |&(after, _)| after);
        let Some(start) = self.words.len().checked_sub(LEARN).filter(|&s| s >= since) else {
            return;
        };
        let law = match rank::infer(&self.words[start..], ORDER) {
            Ok(found) => {
                let excused = found.law.iter().take_while(|&&c| c == 0).count();
                found.law[excused..].to_vec()
            }
            Err(_) => match self
                .delays
                .learn(&self.words[since..], &self.laws, self.error)
            {
                Some(law) => law,
                None => return,
            },
        };
        if law.len() < 2 || self.laws.contains(&law) {
            return;
        }
        let mut laws = self.laws.clone();
        laws.push(law);
        let Some(mut reader) = Reader::new(
            laws.clone(),
            capacity(&laws),
            self.error,
            AfterMiss::Restart,
        ) else {
            return;
        };
        if laws[self.given..]
            .iter()
            .any(|law| law.len() > DENSE_ORDER + 1)
        {
            reader = reader.without_step_up();
        }
        // Replay the new bank's window, never crossing a gap.
        let start = self.words.len().saturating_sub(capacity(&laws)).max(since);
        let mut last = None;
        for &word in &self.words[start..] {
            last = Some(reader.push(word));
        }
        if let Some(verdict) = last {
            self.stand(verdict);
        }
        self.descriptions
            .push(parts::Description::new(&laws[self.laws.len()]));
        (self.laws, self.reader) = (laws, reader);
    }

    /// Each block's part of the newest sample, when `law`, which forecasts
    /// from it, has several blocks. The window is the newest samples, as many
    /// as the law's order, that the forecast was made from.
    fn separate(&mut self, law: usize) {
        let Some(projectors) = &self.descriptions[law].projectors else {
            return;
        };
        let window = &self.words[self.words.len() + 1 - self.laws[law].len()..];
        let start = self.parts.len();
        for block in 0..projectors.blocks() {
            match projectors.part(block, window) {
                Ok(part) => self.parts.push(part),
                Err(_) => {
                    self.parts.truncate(start);
                    self.unparted += 1;
                    return;
                }
            }
        }
        let at = self.words.len() - 1;
        self.parted.push(Parted { at, law, start });
    }

    /// Each part of every sample from `from` on, in order: the sample, the
    /// block and the part's height.
    fn heights(&self, from: usize) -> impl Iterator<Item = (usize, usize, f64)> + '_ {
        let first = self.parted.partition_point(|p| p.at < from);
        self.parted[first..].iter().flat_map(move |p| {
            let Some(projectors) = &self.descriptions[p.law].projectors else {
                unreachable!("only a law with projectors parts a sample")
            };
            let scale = projectors.scale() as f64;
            let parts = &self.parts[p.start..p.start + projectors.blocks()];
            let parts = parts.iter().enumerate();
            parts.map(move |(block, &part)| (p.at, block, part as f64 / scale))
        })
    }

    /// Sample `i` placed by `shape`, before scaling, on the clock that counts
    /// missing ticks; samples before the first since a gap read as that one.
    fn raw(&self, i: usize, shape: Shape) -> [f64; 3] {
        self.position(i, self.words[i], shape)
    }

    /// Hold the preceding words fixed when comparing a guess with a reading.
    fn position(&self, i: usize, word: i64, shape: Shape) -> [f64; 3] {
        let (start, missed) = self.run(i);
        let back = |k: usize| self.words[i.saturating_sub(k).max(start)] as f64;
        let tick = (i + missed) as f64;
        match shape {
            Shape::Time => [tick, word as f64, 0.0],
            Shape::Plane => [back(1), word as f64, tick],
            Shape::Space => [back(2), back(1), word as f64],
            Shape::Wave(_) => unreachable!("waves use three trailing sums"),
        }
    }

    /// Lay every sample not yet drawn into `points`, and the axes into
    /// `labels`. In the time chart a sample a law of several blocks forecasts
    /// from is followed by its parts, a dot in each block's tint. Returns the
    /// first vertex written: the old vertex count when the new dots were only
    /// appended, zero when every dot was laid again.
    pub fn lay(&mut self, points: &mut Vec<f32>, labels: &mut Vec<Label>) -> usize {
        let mut chart = core::mem::take(&mut self.chart);
        let from = chart.lay(
            core::slice::from_ref(self),
            self.shape,
            self.hue,
            points,
            labels,
        );
        self.chart = chart;
        from
    }

    fn color(&self, mark: Mark, hue: Hue) -> [f32; 3] {
        match hue {
            Hue::Verdict => match mark.verdict {
                Verdict::Forecast { law, .. } => PALETTE[law],
                Verdict::StepDown { law, .. } => PALETTE[law].map(|c| c * 0.6),
                Verdict::StepUp { .. } => [1.0, 1.0, 1.0],
                Verdict::Abstain(Abstain::TooFew) => [0.25, 0.27, 0.30],
                Verdict::Abstain(Abstain::Several) => GUIDE,
                Verdict::Abstain(Abstain::Neither) => [0.45, 0.28, 0.28],
                Verdict::Overflow => [1.0, 0.1, 0.6],
            },
            Hue::Grant => PALETTE[mark.grant],
            Hue::Owner => PALETTE[mark.owner],
        }
    }

    /// The box the dots fill.
    pub fn bounds(&self) -> [f32; 6] {
        self.shape.bounds()
    }

    fn latest(&self) -> Option<i64> {
        if self
            .gaps
            .last()
            .is_some_and(|&(at, _)| at == self.words.len())
        {
            return None;
        }
        self.words.last().copied()
    }

    fn forecast(&self, out: &mut String) {
        let tick = self.words.len() + self.missed();
        let Some(word) = self.latest() else {
            if tick == 0 {
                out.push_str("Waiting for the first sample");
            } else {
                let _ = write!(out, "#{tick} missing · no test");
            }
            return;
        };
        let describe = |out: &mut String, (law, value): (usize, i64)| {
            let origin = if law < self.given {
                "given"
            } else {
                "inferred"
            };
            let _ = write!(out, "{value} · {origin} {}", self.descriptions[law].name);
        };
        let _ = write!(out, "□ #{tick} saw {word} · ");
        match self.tested {
            Some(issue) => {
                out.push_str(if issue.1 == word {
                    "hit "
                } else {
                    "miss: expected "
                });
                describe(out, issue);
            }
            None => out.push_str("no prior forecast"),
        }
        out.push('\n');
        match self.pending {
            Some(issue) => {
                out.push_str("○ Next ");
                describe(out, issue);
            }
            None => out.push_str("Next withheld"),
        }
    }

    pub fn summary(&self, out: &mut String) {
        self.summary_on(self.shape, out);
    }

    /// The summary, naming `chart` as the one the dots are drawn in.
    pub(super) fn summary_on(&self, chart: Shape, out: &mut String) {
        let n = self.words.len();
        let full = if self.is_full() { " (full)" } else { "" };
        if let Some(rows) = &self.aligned {
            match rows {
                Ok(rows) => rows.summary(out),
                Err(reason) => {
                    let _ = write!(out, "Cannot check aligned ports. {reason}");
                }
            }
            out.push_str("\nForecasts read samples in arrival order, not by port.\n");
        }
        let auto = if self.auto { "auto, " } else { "" };
        let _ = writeln!(
            out,
            "{n} samples{full}, error {} · {reader_path} · chart {auto}{} · color {}",
            self.error,
            chart.name(),
            self.hue.name(),
            reader_path = path!(experimental::rank::Reader)
        );
        if !self.moves.is_empty() {
            out.push_str("chart moved up:");
            for (k, &(at, law)) in self.moves.iter().enumerate() {
                let shape = Shape::holding(self.laws[law].len() - 1);
                let gap = if k == 0 { " " } else { " · " };
                let name = &self.descriptions[law].name;
                let _ = write!(out, "{gap}{} at sample {at} ({name})", shape.name());
            }
            out.push('\n');
        }
        let [forecast, down, up, few, several, neither, overflow] = self.tally;
        let _ = writeln!(
            out,
            "forecast {forecast} · down {down} · up {up} · few {few} · several {several} \
             · neither {neither} · overflow {overflow}"
        );
        let _ = write!(
            out,
            "laws (issued/kept, * inferred) · first return within {} ticks, × scale",
            parts::HORIZON
        );
        for (k, law) in self.descriptions.iter().enumerate() {
            let learned = if k < self.given { "" } else { "*" };
            let _ = write!(
                out,
                "\n{}{learned} {}/{} · {}",
                law.name, self.forecasts[k], self.kept[k], law.parts
            );
        }
        self.phase.summary(out);
        if !self.parted.is_empty() || self.unparted > 0 {
            let _ = write!(
                out,
                "\nparts of {} samples a split law forecasts from ({}): a trace per block \
                 in the time chart, summing exactly to each sample",
                self.parted.len(),
                path!(experimental::polynomial::Projectors)
            );
            if self.unparted > 0 {
                let _ = write!(
                    out,
                    "; {} more not drawn: exact arithmetic exhausted",
                    self.unparted
                );
            }
        }
        let _ = write!(
            out,
            "\nlaws read newest first ({}), not a direction test for the samples: ",
            path!(polynomial::reciprocal)
        );
        let mut reversible = false;
        for (i, law) in self.descriptions.iter().enumerate() {
            if i != 0 {
                out.push_str(" · ");
            }
            let _ = write!(out, "{} → ", law.name);
            match &law.reverse {
                Backwards::Same => {
                    out.push_str("same law");
                    reversible |= self.pending.is_some_and(|(law, _)| law == i);
                }
                Backwards::Other(reverse) => out.push_str(&polynomial(reverse)),
                Backwards::NoMonicReverse => out.push_str("no monic integer reverse"),
            }
        }
        if !self.waiting.is_empty() {
            let _ = write!(out, "\nForecast withheld: {}", self.waiting);
        }
        if self.aligned.is_none() && reversible && self.error == 0 {
            out.push_str("\nThis port’s current law reads the same backwards. It cannot tell turn direction. A second port at a known offset could.");
        }
        if n > 0 {
            let drift = self.drift.widest();
            let _ = write!(out, "\ngrant drift {drift:.3}");
        }
        self.returns.summary(out);
    }
}

impl super::Scene {
    pub(crate) fn forecast(&self, out: &mut String) {
        if let Some(stream) = self.stream() {
            if stream.aligned.is_some() {
                out.push_str("Arrival order · ");
            }
            stream.forecast(out);
            if let Shape::Wave(wave) = stream.shape {
                wave.report(stream, out);
            }
        } else if let Some(rows) = self.strands() {
            for (i, (column, reader)) in rows.columns().iter().zip(rows.strands()).enumerate() {
                if i > 0 {
                    out.push('\n');
                }
                let _ = write!(out, "Column {column} · ");
                reader.forecast(out);
                if let Some(Shape::Wave(wave)) = rows.shape {
                    wave.report(reader, out);
                }
            }
        }
    }
}

/// The box one or more strands share, and how many of each strand's samples
/// it holds.
#[derive(Debug, Default)]
struct Chart {
    laid: Vec<usize>,
    frame: [[f64; 2]; 3],
    wave: wave::Frame,
    /// The chart the laid dots are in.
    shape: Option<Shape>,
}

impl Chart {
    fn fit(x: f64, [lo, hi]: [f64; 2]) -> f32 {
        (2.0 * (x - lo) / (hi - lo) - 1.0) as f32
    }

    fn point(raw: [f64; 3], shape: Shape, frame: &[[f64; 2]; 3]) -> [f32; 3] {
        let [x, y, z] = core::array::from_fn(|k| Self::fit(raw[k], frame[k]));
        [x, y, if shape == Shape::Time { 0.0 } else { z }]
    }

    /// Lay every new sample of `strands`; in the time chart a sample a law
    /// of several blocks forecasts from is followed by its parts, a dot in
    /// each block's tint. Returns the first vertex written: the old vertex
    /// count when the new dots were only appended, zero when every dot was
    /// laid again.
    fn lay(
        &mut self,
        strands: &[Stream],
        shape: Shape,
        hue: Hue,
        points: &mut Vec<f32>,
        labels: &mut Vec<Label>,
    ) -> usize {
        if let Shape::Wave(wave) = shape {
            labels.clear();
            self.lay_wave(strands, wave, hue, points);
            return 0;
        }
        self.laid.resize(strands.len(), 0);
        let fresh = self.laid.iter().all(|&n| n == 0) || self.shape != Some(shape);
        self.shape = Some(shape);
        let outside = |x: f64, [lo, hi]: [f64; 2]| x < lo || x > hi;
        let outgrown = strands.iter().zip(&self.laid).any(|(s, &laid)| {
            (laid..s.words.len()).any(|i| {
                let raw = s.raw(i, shape);
                raw.iter()
                    .zip(self.frame)
                    .any(|(&x, edge)| outside(x, edge))
            }) || shape == Shape::Time && s.heights(laid).any(|(_, _, y)| outside(y, self.frame[1]))
        });
        if fresh || outgrown {
            self.reframe(strands, shape, fresh);
            points.clear();
            labels.clear();
            self.axes(shape, labels);
            self.laid.fill(0);
        }
        let from = points.len() / STRIDE;
        for (s, laid) in strands.iter().zip(&mut self.laid) {
            let mut parts = (shape == Shape::Time).then(|| s.heights(*laid).peekable());
            for i in *laid..s.words.len() {
                let raw = s.raw(i, shape);
                let [x, y, z] = Self::point(raw, shape, &self.frame);
                push(points, x, y, z, s.color(s.marks[i], hue));
                while let Some((_, block, part)) = parts
                    .as_mut()
                    .and_then(|parts| parts.next_if(|&(at, _, _)| at == i))
                {
                    let tint = PALETTE[block % PALETTE.len()].map(|c| c * 0.6);
                    push(points, x, Self::fit(part, self.frame[1]), 0.0, tint);
                }
            }
            *laid = s.words.len();
        }
        from
    }

    /// Fit the box to every sample: from scratch for a new chart, else
    /// doubling each side the samples crossed, so a growing stream lays
    /// every dot again only a logarithmic number of times.
    fn reframe(&mut self, strands: &[Stream], shape: Shape, fresh: bool) {
        for k in 0..3 {
            let parts = strands
                .iter()
                .filter(|_| shape == Shape::Time && k == 1)
                .flat_map(|s| s.heights(0).map(|(_, _, y)| y));
            let (min, max) = strands
                .iter()
                .flat_map(|s| (0..s.words.len()).map(move |i| s.raw(i, shape)[k]))
                .chain(parts)
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
                    (lo.min(x), hi.max(x))
                });
            if min > max {
                self.frame[k] = [-0.5, 0.5];
                continue;
            }
            let span = (max - min).max(1.0);
            let [lo, hi] = self.frame[k];
            self.frame[k] = if fresh {
                [min - 0.5, max + 0.5]
            } else {
                [
                    if min < lo { min - span } else { lo },
                    if max > hi { max + span } else { hi },
                ]
            };
        }
    }

    /// Axis names and the box's raw extents at its edges.
    fn axes(&self, shape: Shape, labels: &mut Vec<Label>) {
        let names = match shape {
            Shape::Time => ["arrival", "sample", ""],
            Shape::Plane => ["previous", "sample", "arrival"],
            Shape::Space => ["t-2", "t-1", "t"],
            Shape::Wave(_) => return,
        };
        for (k, name) in names.into_iter().enumerate() {
            if name.is_empty() {
                continue;
            }
            let [lo, hi] = self.frame[k];
            let at = |value: f32| {
                let depth = if shape == Shape::Time { 0.0 } else { -1.08 };
                let mut point = [-1.08_f32, -1.08, depth];
                point[k] = value;
                point
            };
            let label = |at: [f32; 3], text: String, side| Label { at, text, side };
            // The box pads whole samples by half a sample; name the sample.
            let whole = |edge: f64| (edge.trunc() as i64).to_string();
            labels.push(label(at(-1.0), whole(lo), Side::Center));
            labels.push(label(at(1.0), whole(hi), Side::Center));
            labels.push(label(at(0.0), name.to_string(), Side::Center));
        }
    }
}

/// Reversing one law says nothing about other laws the same run may fit.
#[derive(Debug, PartialEq, Eq)]
enum Backwards {
    /// The law is its own reverse, as every pure turn is.
    Same,
    /// A different monic integer law.
    Other(Vec<i128>),
    /// The oldest coefficient is not ±1.
    NoMonicReverse,
}

fn backwards(law: &[i128]) -> Backwards {
    match morph::polynomial::reciprocal(law) {
        // The double reverse is the original led by +1. Compare it to the single reverse.
        Ok(reverse) if morph::polynomial::reciprocal(&reverse).as_ref() == Ok(&reverse) => {
            Backwards::Same
        }
        Ok(reverse) => Backwards::Other(reverse),
        Err(morph::polynomial::Error::InvalidFactor) => Backwards::NoMonicReverse,
        Err(morph::polynomial::Error::ArithmeticLimit) => {
            unreachable!("the reverse of an i64 law fits i128")
        }
    }
}

/// A law's polynomial, highest power first.
fn polynomial<C: Copy + Into<i128>>(law: &[C]) -> String {
    let mut text = String::new();
    for (power, c) in law.iter().enumerate().rev() {
        let c: i128 = (*c).into();
        if c == 0 {
            continue;
        }
        let sign = match (text.is_empty(), c < 0) {
            (true, true) => "-",
            (true, false) => "",
            (false, true) => " - ",
            (false, false) => " + ",
        };
        let size = c.unsigned_abs();
        let coefficient = if size == 1 && power > 0 {
            String::new()
        } else {
            size.to_string()
        };
        let x = match power {
            0 => String::new(),
            1 => "x".to_string(),
            _ => format!("x^{power}"),
        };
        let _ = write!(text, "{sign}{coefficient}{x}");
    }
    text
}

#[cfg(test)]
mod calendar;
#[cfg(test)]
mod counts;
#[cfg(test)]
mod eisenstein;
#[cfg(test)]
mod jobs;
#[cfg(test)]
mod ordered;
#[cfg(test)]
mod ports;
#[cfg(test)]
mod rennes;
#[cfg(test)]
mod returns;
#[cfg(test)]
mod sampled;
#[cfg(test)]
mod strides;
#[cfg(test)]
mod tide;
#[cfg(test)]
mod tones;
#[cfg(test)]
mod words;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::STRIDE;

    fn read(settings: &Settings, count: u64) -> Stream {
        let mut stream = Stream::new(settings, &[3.0, 2.0, 1.0], 6).unwrap();
        for i in 0..count {
            let word = demo(i, stream.words());
            stream.push(word);
        }
        stream
    }

    #[test]
    fn samples_append_dots_until_they_outgrow_their_box() {
        let time = Settings {
            shape: Some(Shape::Time),
            ..Settings::default()
        };
        let mut stream = read(&time, SEGMENT);
        let (mut points, mut labels) = (Vec::new(), Vec::new());
        assert_eq!(stream.lay(&mut points, &mut labels), 0);
        // Arrival 240 lies past the fitted box, which doubles.
        stream.push(demo(SEGMENT, stream.words()));
        assert_eq!(stream.lay(&mut points, &mut labels), 0);
        let before = points.clone();
        for i in SEGMENT + 1..SEGMENT + 20 {
            stream.push(demo(i, stream.words()));
        }
        assert_eq!(stream.lay(&mut points, &mut labels), SEGMENT as usize + 1);
        assert_eq!(points.len(), (SEGMENT as usize + 20) * STRIDE);
        assert_eq!(points[..before.len()], before[..]);
    }

    #[test]
    fn verdict_colors_the_forecast_and_owner_colors_the_samples_rank() {
        let settings = Settings {
            shape: Some(Shape::Plane),
            hue: Hue::Verdict,
            ..Settings::default()
        };
        let mut turning = read(&settings, SEGMENT);
        let (mut points, mut labels) = (Vec::new(), Vec::new());
        turning.lay(&mut points, &mut labels);
        let colors: Vec<&[f32]> = points.chunks(STRIDE).map(|dot| &dot[3..]).collect();
        let sixth = colors.iter().filter(|&&color| color == PALETTE[1]).count();
        assert!(sixth > 200, "{sixth} dots forecast by x^2 - x + 1");
        assert!(turning.forecasts[1] == turning.kept[1] + 1);

        let pinned = Settings {
            shape: Some(Shape::Time),
            hue: Hue::Owner,
            ..Settings::default()
        };
        let mut chosen = read(&pinned, SEGMENT);
        let (mut points, mut labels) = (Vec::new(), Vec::new());
        chosen.lay(&mut points, &mut labels);
        let mut ends = Vec::new();
        let shares = cells(&mut ends, &[3.0, 2.0, 1.0], 6).unwrap();
        for (dot, &word) in points.chunks(STRIDE).zip(chosen.words()) {
            let rank = turn::rank(turn::golden(word as u64), 6);
            assert_eq!(dot[3..], PALETTE[shares.locate(rank).unwrap().0]);
        }
    }

    #[test]
    fn every_standing_forecast_is_issued_once_even_on_the_learning_sample() {
        let mut stream = read(&Settings::default(), 0);
        let mut issued = [0; PALETTE.len()];
        let mut kept = [0; PALETTE.len()];
        for i in 0..3 * SEGMENT {
            let word = demo(i, stream.words());
            if let Some((law, prediction)) = stream.pending {
                kept[law] += u64::from(prediction == word);
            }
            let before = stream.laws.len();
            stream.push(word);
            if let Some((law, _)) = stream.pending {
                issued[law] += 1;
            }
            if stream.laws.len() != before {
                let (law, _) = stream
                    .pending
                    .expect("the third turn predicts on admission");
                assert_eq!(law, before);
                assert!(matches!(
                    stream.marks.last().unwrap().verdict,
                    Verdict::StepUp { .. } | Verdict::Abstain(Abstain::Neither)
                ));
                assert_eq!((issued[law], kept[law]), (1, 0));
            }
            assert_eq!(stream.forecasts, issued, "sample {i}");
            assert_eq!(stream.kept, kept, "sample {i}");
        }
        let (last, _) = stream.pending.unwrap();
        assert!(last >= stream.given);
        assert_eq!(issued[last], kept[last] + 1);
        let mut summary = String::new();
        stream.summary(&mut summary);
        for (k, law) in stream.laws.iter().enumerate() {
            let star = if k < stream.given { "" } else { "*" };
            let counts = format!("{}{star} {}/{} ·", polynomial(law), issued[k], kept[k]);
            assert!(summary.contains(&counts), "{summary}");
        }
    }

    #[test]
    fn an_auto_chart_moves_up_to_each_forecasting_order_and_never_down() {
        let mut stream = read(&Settings::default(), 0);
        let (mut points, mut labels) = (Vec::new(), Vec::new());
        let mut shown = vec![stream.shape];
        for i in 0..4 * SEGMENT {
            let before = stream.shape;
            stream.push(demo(i, stream.words()));
            let from = stream.lay(&mut points, &mut labels);
            assert!(stream.shape >= before, "sample {i}");
            if stream.shape != before {
                assert_eq!(from, 0, "a new chart lays every dot again");
                assert_eq!(points.len(), stream.words.len() * STRIDE);
                shown.push(stream.shape);
            }
        }
        // The sixth turn, then the learned third turn; the quarter turn,
        // of order two, leaves the chart in space.
        assert_eq!(shown, [Shape::Time, Shape::Plane, Shape::Space]);
        let moved: Vec<&[i64]> = stream
            .moves
            .iter()
            .map(|&(_, law)| &stream.laws[law][..])
            .collect();
        assert_eq!(moved, [&[1, -1, 1][..], &[-1, 0, 0, 1]]);
        let mut summary = String::new();
        stream.summary(&mut summary);
        let [(plane, _), (space, _)] = stream.moves[..] else {
            unreachable!("two moves")
        };
        let moves = format!(
            "chart auto, space · color grant\nchart moved up: plane at sample {plane} \
             (x^2 - x + 1) · space at sample {space} (x^3 - 1)"
        );
        assert!(summary.contains(&moves), "{summary}");

        let held = Settings {
            shape: Some(Shape::Time),
            ..Settings::default()
        };
        let held = read(&held, 4 * SEGMENT);
        assert_eq!((held.shape, held.moves.len()), (Shape::Time, 0));
    }

    #[test]
    fn samples_no_candidate_fits_teach_the_reader_their_law() {
        let stream = read(&Settings::default(), 3 * SEGMENT);
        let third = vec![-1, 0, 0, 1];
        let learned = stream.laws.iter().position(|law| *law == third);
        let Some(law) = learned else {
            panic!("laws {:?}", stream.laws)
        };
        assert!(law >= stream.given);
        assert!(stream.forecasts[law] > 150, "{}", stream.forecasts[law]);
        let mut summary = String::new();
        stream.summary(&mut summary);
        assert!(summary.contains("x^3 - 1*"), "{summary}");

        // The twelfth turn x^4 - x^2 + 1 after the second noise segment.
        let stream = read(&Settings::default(), 6 * SEGMENT);
        let twelfth = stream.laws.iter().position(|law| *law == [1, 0, -1, 0, 1]);
        let Some(twelfth) = twelfth else {
            panic!("laws {:?}", stream.laws)
        };
        assert!(
            stream.forecasts[twelfth] > 150,
            "{}",
            stream.forecasts[twelfth]
        );

        // Four rounds of the demo teach those two laws and nothing from noise.
        let stream = read(&Settings::default(), 24 * SEGMENT);
        assert_eq!(
            stream.laws[stream.given..],
            [vec![-1, 0, 0, 1], vec![1, 0, -1, 0, 1]]
        );
    }

    /// A stream with the default laws, fed `words`.
    fn fed(words: impl Iterator<Item = i64>) -> Stream {
        let mut stream = Stream::new(&Settings::default(), &[3.0, 2.0, 1.0], 6).unwrap();
        for word in words {
            stream.push(word);
        }
        stream
    }

    #[test]
    fn a_run_read_newest_first_teaches_the_reverse_its_summary_shows() {
        // Padovan's numbers obey x^3 - x - 1, which is not its own reverse.
        let mut run = vec![1_i64, 1, 1];
        while run.len() < 64 {
            let n = run.len();
            run.push(run[n - 2] + run[n - 3]);
        }
        let forward = fed(run.iter().copied());
        let backward = fed(run.iter().rev().copied());
        assert_eq!(forward.laws[forward.given..], [vec![-1, -1, 0, 1]]);
        let Backwards::Other(shown) = &forward.descriptions[forward.given].reverse else {
            panic!("expected a different reverse law")
        };
        let shown: Vec<i64> = shown.iter().map(|&c| c.try_into().unwrap()).collect();
        assert_eq!(backward.laws[backward.given..], [shown]);
        let mut summary = String::new();
        forward.summary(&mut summary);
        assert!(summary.contains("x^3 - x - 1 → x^3 + x^2 - 1"), "{summary}");
        let mut summary = String::new();
        backward.summary(&mut summary);
        assert!(summary.contains("x^3 + x^2 - 1 → x^3 - x - 1"), "{summary}");
    }

    #[test]
    fn a_pure_turn_reads_the_same_both_ways_and_doubling_only_forwards() {
        let mut summary = String::new();
        read(&Settings::default(), 0).summary(&mut summary);
        for law in ["x - 1", "x^2 - x + 1", "x^2 + 1"] {
            assert!(summary.contains(&format!("{law} → same law")), "{summary}");
        }
        // A law led by -1 is still its own reverse.
        assert_eq!(backwards(&[1, -1]), Backwards::Same);
        let doubling = Settings {
            laws: parse_laws("-2 1"),
            ..Settings::default()
        };
        let mut summary = String::new();
        read(&doubling, 0).summary(&mut summary);
        assert!(
            summary.contains("x - 2 → no monic integer reverse"),
            "{summary}"
        );
    }

    #[test]
    fn a_level_fits_laws_with_all_three_reversals() {
        let settings = Settings {
            laws: parse_laws("-1 1; 2 -3 1; 1 0 -1 -1 1"),
            ..Settings::default()
        };
        let mut stream = read(&settings, 0);
        let mut run = [7; LEARN];
        for _ in 0..2 {
            assert_eq!(rank::infer(&run, ORDER).unwrap().law, [-1, 1]);
            for law in &stream.laws {
                for at in law.len() - 1..run.len() {
                    assert_eq!(rank::next_word(law, &run[..at]).unwrap(), run[at]);
                }
            }
            run.reverse();
        }
        for word in run {
            stream.push(word);
        }
        let mut summary = String::new();
        stream.summary(&mut summary);
        assert!(summary.contains("x - 1 → same law"), "{summary}");
        assert!(
            summary.contains("x^2 - 3x + 2 → no monic integer reverse"),
            "{summary}"
        );
        assert!(
            summary.contains("x^4 - x^3 - x^2 + 1 → x^4 - x^2 - x + 1"),
            "{summary}"
        );
    }

    #[test]
    fn laws_and_samples_parse_from_text() {
        assert_eq!(
            parse_laws(LAWS),
            Ok(vec![vec![-1, 1], vec![1, -1, 1], vec![1, 0, 1]])
        );
        assert_eq!(parse_laws("1 x"), Err(Refusal::Laws));
        assert_eq!(parse_samples("3, -2.6 x 1e2"), (vec![3, -3, 100], 1));
        assert_eq!(polynomial(&[1, -2, 1]), "x^2 - 2x + 1");
        assert_eq!(polynomial(&[-1, 0, 0, 1]), "x^3 - 1");
    }
}

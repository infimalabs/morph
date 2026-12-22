//! Geometry for each view, computed through Morph's own API.
//!
//! Builders write interleaved vertices `[x, y, z, r, g, b]` into buffers the
//! scene keeps between builds. Nothing here touches the browser, so host tests
//! cover every number the page draws. Each view's front-on pose, looking down
//! `-z`, shows its flat picture; depth carries the dimension that picture
//! hides, so rotating takes it apart. [`View::pose`] opens a view from the
//! corner where the flat picture lays over one another what depth separates.

use core::fmt::{self, Write};
use core::ops::Range;

use morph::credit;
use morph::cubic::{CubicStep, Orientation};
use morph::partition::Partition;
use morph::split::Weights;
use morph::turn;

use crate::camera::Pose;

pub(crate) mod axis;
mod belt;
pub(crate) mod corner_clock;
pub mod detector;
mod direct;
mod fan;
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) mod grid;
mod horn;
mod lab;
#[cfg(any(target_arch = "wasm32", test))]
mod marks;
pub mod mixer;
mod neck;
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) mod neighbors;
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) mod open_credit;
mod paid;
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) mod register;
mod replay;
mod roll;
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) mod service;
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) mod shadows;
mod spin;
#[cfg(test)]
#[path = "../../examples/support/splitmix64.rs"]
mod splitmix64;
mod stream;
pub(crate) mod sweep_clock;
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) mod timing;
pub mod tree;
mod tube;

pub use lab::gaps;
pub use lab::registration;
pub use lab::ringdown;
pub use lab::{Bends, Chart, Lab, Paint, Source, warp_at};
#[cfg(target_arch = "wasm32")]
pub(crate) use lab::{Status, packed};
pub use paid::{LOSS, Paid};
#[cfg(target_arch = "wasm32")]
pub(crate) use paid::{MASS, WHOLE as RATE};
pub use replay::Replay;
pub use spin::Spin;
pub use stream::{
    Hue, LIMIT, REPLAY, RowForm, Rows, Settings, Strands, Stream, demo, describe_demo, parse_chart,
    parse_laws, parse_rows, parse_samples,
};

/// Floats per vertex: position, then color.
pub const STRIDE: usize = 6;

/// One color per cell; a partition may have at most this many cells.
pub const PALETTE: [[f32; 3]; 10] = [
    [0.31, 0.62, 0.98],
    [0.98, 0.55, 0.24],
    [0.36, 0.80, 0.45],
    [0.93, 0.33, 0.40],
    [0.70, 0.52, 0.95],
    [0.96, 0.82, 0.30],
    [0.35, 0.84, 0.86],
    [0.95, 0.52, 0.78],
    [0.62, 0.70, 0.38],
    [0.78, 0.78, 0.80],
];

const GUIDE: [f32; 3] = [0.42, 0.45, 0.50];
const WHOLE: f64 = 18_446_744_073_709_551_616.0; // 2^64

/// What the page draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// A source of turns placed by two charts, morphing between them.
    Lab,
    /// Samples read as they arrive by `rank::Reader`, `credit::serve` and
    /// `Partition::locate`.
    Stream,
    /// `credit::serve` balances over successive turns, a recipient per depth.
    Credit,
    /// Whether a prospective reply is worth its fee, as `morph::paid_read`
    /// prices it over priors and reply qualities.
    Paid,
}

impl View {
    /// The view named by a control value.
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "lab" => Self::Lab,
            "stream" => Self::Stream,
            "credit" => Self::Credit,
            "paid" => Self::Paid,
            _ => return None,
        })
    }

    /// Lab opens at an angle to show both its sheet and the chart it bends into.
    pub fn pose(self) -> Pose {
        match self {
            Self::Lab => Pose::Iso,
            Self::Stream | Self::Credit | Self::Paid => Pose::Front,
        }
    }
}

const K: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Group {
    pub center: usize,
    pub others: [usize; K],
    // In the same order as `others`, not re-sorted after a bend.
    // Links made before lengths were recorded have only the IDs.
    lengths: Option<[f32; K]>,
}

impl Group {
    pub fn decode(text: &str, count: usize) -> Option<Self> {
        let mut parts = text.split('~').peekable();
        let mut fields = parts.next()?.split('.');
        let mut ids = [0; K + 1];
        for j in 0..ids.len() {
            let i = fields.next()?.parse::<usize>().ok()?;
            if i >= count || ids[..j].contains(&i) {
                return None;
            }
            ids[j] = i;
        }
        let [center, others @ ..] = ids;
        if fields.next().is_some() {
            return None;
        }
        let lengths = if parts.peek().is_some() {
            let mut lengths = [0_f32; K];
            for r in &mut lengths {
                *r = parts.next()?.parse().ok()?;
                if !r.is_finite() || *r < 0. {
                    return None;
                }
            }
            if parts.next().is_some() {
                return None;
            }
            Some(lengths)
        } else {
            None
        };
        Some(Self {
            center,
            others,
            lengths,
        })
    }
}

/// Everything a build reads.
#[derive(Clone, Debug, PartialEq)]
pub struct Params {
    pub view: View,
    /// Turns the lab places.
    pub count: u64,
    /// Cell weights for every view.
    pub weights: Vec<f64>,
    /// Whole units the weights divide.
    pub total: u64,
    /// Turns served by the credit view.
    pub turns: u64,
    /// The lab's Steps chain, as parsed by [`parse_steps`].
    pub steps: Result<Vec<Step>, Refusal>,
    /// The lab view's source, charts, coloring and operator.
    pub lab: Lab,
    /// The stream view's laws and pinned choices.
    pub stream: Settings,
    /// The paid read view's losses and fee.
    pub paid: Paid,
}

/// Why a build drew nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// `split::Weights::of` refused the weights.
    Weights,
    /// More cells than the palette has colors.
    Cells,
    /// The total has no units or exceeds what `credit::serve` accepts.
    Total,
    /// A step token is not a charge in `[-2, 2]`, optionally followed by `r`
    /// and then `f`.
    Steps,
    /// `experimental::bend` refused a share or amount outside `[0, 1]`.
    Bend,
    /// `cover::rests` refused the law's rests at this count.
    Clocks,
    /// The plastic disk's window could not decide an address.
    Window,
    /// The fixed plastic disk supplies places, not shares for another chart.
    FixedDisk,
    /// A custom cubic needs two whole coefficients and a unit constant.
    Cubic,
    /// The cubic has a rational root, so its turns are dependent.
    Factored,
    /// The library could not certify both turn steps.
    Powers,
    /// `cover::real_rests` found no three real rests apart.
    Rests,
    /// `experimental::arc::ProjectiveWarp` refused the warp's pair.
    Warp,
    /// A law is empty, not integers, not monic, or one of more than ten.
    Laws,
    /// A row form names no channel, repeats or zeroes a column, or has no
    /// positive scale.
    Rows,
    /// More units than `credit::serve` grants without refusing.
    Grants,
    /// The paid read view prices losses of 1 to [`LOSS`] at a fee up to it.
    Paid,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Weights => "weights: finite, nonnegative, positive sum",
            Self::Cells => "at most ten weights",
            Self::Total => "total: a whole number, 1 to 2^63 - 1",
            Self::Steps => {
                "steps: charges in [-2, 2], r for reciprocal, f to reflect, such as 2 1r -1 2f"
            }
            Self::Bend => "bend: shares and amount in [0, 1]",
            Self::Clocks => "clocks: cover::rests refused the law’s rests at this count",
            Self::Window => "plastic disk: the window could not decide an address at this count",
            Self::FixedDisk => "plastic disk: set From to disk and To to none",
            Self::Cubic => {
                "cubic: enter whole coefficients a b and a final −1 or 1, such as 1 -2 -1"
            }
            Self::Factored => "cubic: the law factors, so its two turns are dependent",
            Self::Powers => "cubic: cover::powers could not certify turns from a root above 1",
            Self::Rests => {
                "cubic: cover::real_rests found no three real rests apart to read the law at"
            }
            Self::Warp => "warp: the library refused the pair",
            Self::Laws => "laws: integer coefficients, monic, ; between, at most ten",
            Self::Rows => {
                "rows: clock N channels N N … scale N, columns from 1, at most ten channels"
            }
            Self::Grants => "the stream grants on at most 2^57 units",
            Self::Paid => "paid read: each loss 1 to 100, fee 0 to 100",
        })
    }
}

/// Parse weights separated by spaces or commas.
pub fn parse_weights(text: &str) -> Result<Vec<f64>, Refusal> {
    text.split(|c: char| c == ',' || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .map(|part| part.parse().map_err(|_| Refusal::Weights))
        .collect()
}

/// Golden and both plastic stops, in shares of a whole turn.
pub fn turn_stops() -> [f64; 3] {
    let (first, second) = turn::plastic(1);
    [turn::golden(1), first, second].map(|value| value as f64 / WHOLE)
}

/// One Steps token: a cubic step whose power moves the cut, or, marked
/// reflected, moves `1 - cut`, so its transport crowds the other way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub cubic: CubicStep,
    pub reflected: bool,
}

/// Parse steps separated by spaces or commas: a charge, then `r` for the
/// reciprocal orientation, then `f` to act on the reflected cut.
pub fn parse_steps(text: &str) -> Result<Vec<Step>, Refusal> {
    text.split(|c: char| c == ',' || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .map(|part| {
            let (part, reflected) = match part.strip_suffix(['f', 'F']) {
                Some(part) => (part, true),
                None => (part, false),
            };
            let (charge, orientation) = match part.strip_suffix(['r', 'R']) {
                Some(charge) => (charge, Orientation::Reciprocal),
                None => (part, Orientation::Forward),
            };
            let charge = charge.parse().map_err(|_| Refusal::Steps)?;
            let cubic = CubicStep::new(charge, orientation).ok_or(Refusal::Steps)?;
            Ok(Step { cubic, reflected })
        })
        .collect()
}

/// Whole units as a number control writes them: digits, or a decimal or
/// exponent form of a whole number below 2^63, such as `1e12`.
pub fn parse_total(text: &str) -> Option<u64> {
    let text = text.trim();
    text.parse().ok().or_else(|| {
        let value: f64 = text.parse().ok()?;
        let whole = value.fract() == 0.0 && (0.0..9_223_372_036_854_775_808.0).contains(&value);
        whole.then_some(value as u64)
    })
}

/// Text anchored at a world point; the page projects it each frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    pub at: [f32; 3],
    pub text: String,
    pub side: Side,
}

/// Where a label's text sits against its anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Centered on the anchor.
    Center,
    /// Ending at the anchor.
    Left,
    /// Starting at the anchor.
    Right,
}

impl Side {
    /// The left and right edges of text `width` wide anchored at `x`.
    pub fn edges(self, x: f32, width: f32) -> [f32; 2] {
        let left = match self {
            Self::Center => x - width / 2.0,
            Self::Left => x - width,
            Self::Right => x,
        };
        [left, left + width]
    }
}

/// Whether a label's box (left, top, right, bottom in CSS pixels) leaves a
/// three-pixel gap from each earlier label on at least one axis.
pub fn clear(kept: &[[f32; 4]], label: [f32; 4]) -> bool {
    const GAP: f32 = 3.0;
    kept.iter().all(|other| {
        label[2] + GAP <= other[0]
            || other[2] + GAP <= label[0]
            || label[3] + GAP <= other[1]
            || other[3] + GAP <= label[1]
    })
}

/// Indices whose library calls run between two clock reads.
const CHUNK: u64 = 4096;

/// Milliseconds the morph crate's own calls took in the last build, read
/// from `clock` when one is set; without one nothing is timed.
#[derive(Clone, Copy, Debug, Default)]
pub struct Watch {
    pub clock: Option<fn() -> f64>,
    pub library: f64,
}

impl Watch {
    fn start(&self) -> Option<f64> {
        self.clock.map(|now| now())
    }

    /// Count the time since `started` as library time.
    fn stop(&mut self, started: Option<f64>) {
        if let (Some(now), Some(started)) = (self.clock, started) {
            self.library += now() - started;
        }
    }

    fn time<T>(&mut self, call: impl FnOnce() -> T) -> T {
        let started = self.start();
        let result = call();
        self.stop(started);
        result
    }

    /// Run `call`, the library's work, for each index in `0..count` a chunk
    /// at a time and timed as library time, then `lay`, the viewer's work,
    /// over that chunk's results. Chunks keep clock reads rare and the
    /// results buffer small.
    fn chunked<T>(
        &mut self,
        count: u64,
        mut call: impl FnMut(u64) -> T,
        mut lay: impl FnMut(u64, T) -> Result<(), Refusal>,
    ) -> Result<(), Refusal> {
        let mut results = Vec::with_capacity(usize::try_from(count.min(CHUNK)).unwrap_or(0));
        let mut start = 0;
        while start < count {
            let end = count.min(start + CHUNK);
            self.time(|| results.extend((start..end).map(&mut call)));
            for (i, result) in (start..end).zip(results.drain(..)) {
                lay(i, result)?;
            }
            start = end;
        }
        Ok(())
    }
}

/// Built geometry and the buffers it reuses.
#[derive(Debug, Default)]
pub struct Scene {
    /// Vertices drawn as points.
    pub points: Vec<f32>,
    /// A width factor for each point, or none when every point is as wide
    /// as the next.
    pub(crate) sizes: Vec<f32>,
    /// Vertices drawn as line strips.
    pub lines: Vec<f32>,
    /// Vertex ranges of `lines`, one strip each.
    pub strips: Vec<Range<usize>>,
    /// World box to fit: `[x0, y0, z0, x1, y1, z1]`.
    pub bounds: [f32; 6],
    /// Looking along each axis, does the chart fill a round outline
    /// inscribed in its box? The cylinder knife then stops at the rim.
    pub(crate) round_axes: [bool; 3],
    /// Plain-text readout of the build.
    pub summary: String,
    /// The uncut Lab frame, independent of camera and visible dot count.
    pub(crate) material: String,
    /// Function probe on this frame’s uncut centres, only with Spin paint.
    pub spin: Option<Spin>,
    /// Dots marked by Crowded, or none when that paint was not read.
    pub crowded: Option<usize>,
    /// Axis ticks, axis names and landmarks.
    pub labels: Vec<Label>,
    /// Time spent in the morph crate during the last build.
    pub watch: Watch,
    ends: Vec<u64>,
    /// Actual grant indices. With fixed weights the restart is the prefix.
    pub(crate) grants: Vec<u8>,
    /// Least worthwhile accuracy at each prior in the Paid grid.
    pub(crate) first_buy: Vec<Option<u8>>,
    owed: Vec<i64>,
    drift: morph::split::PrefixDrift,
    /// The dots of the lab's clock cover, kept between builds.
    walked: lab::Walked,
    /// The exact pair and hole reading for the last eligible placement.
    pub(crate) spacing: Option<lab::Spacing>,
    /// The stream being read, kept across rebuilds so new readers re-read
    /// its samples.
    stream: Option<Stream>,
    /// The channels a declared row form reads, each its own stream.
    strands: Option<Strands>,
    #[cfg(any(target_arch = "wasm32", test))]
    capture: stream::guide::Capture,
    /// Samples the last stream held, read again [`REPLAY`] per frame
    /// before any new one, and how many have been.
    replay: Vec<i64>,
    replayed: usize,
}

impl Scene {
    /// Replace the geometry with the view `params` selects. A refusal leaves
    /// nothing to draw. Each view's builder is `#[inline(never)]`: written
    /// into this function they make one longer than some browsers optimise,
    /// and every view's loops then run in the slowest tier.
    pub fn build(&mut self, params: &Params) -> Result<(), Refusal> {
        self.clear();
        self.summary.clear();
        self.material.clear();
        self.watch.library = 0.0;
        let built = match params.view {
            View::Lab => self.lab(params),
            View::Stream => self.read_stream(params),
            View::Credit => self.credit(params),
            View::Paid => self.paid(params),
        };
        if params.view != View::Lab {
            self.walked = Default::default();
        }
        if params.view != View::Lab || built.is_err() {
            self.spacing = None;
        }
        if built.is_err() {
            // A refusal can arrive mid-run; drop what was already written.
            self.clear();
        }
        built
    }

    /// The box of the drawn dots and every label's anchor: what a camera fits.
    pub fn extent(&self) -> [f32; 6] {
        let anchors = self.labels.iter().map(|label| label.at);
        anchors.fold(self.bounds, |mut extent, at| {
            for (axis, &at) in at.iter().enumerate() {
                extent[axis] = extent[axis].min(at);
                extent[axis + 3] = extent[axis + 3].max(at);
            }
            extent
        })
    }

    fn clear(&mut self) {
        self.grants.clear();
        self.first_buy.clear();
        self.points.clear();
        self.crowded = None;
        self.spin = None;
        self.sizes.clear();
        self.round_axes = [false; 3];
        self.lines.clear();
        self.strips.clear();
        self.labels.clear();
    }

    /// Drop the stream's samples, so the next stream build starts empty.
    pub fn forget_stream(&mut self) {
        self.stream = None;
        self.strands = None;
        self.replay = Vec::new();
        self.replayed = 0;
    }

    /// A shorter built-in replay keeps its prefix, never the old reader or
    /// the unseen suffix. Read it again in the usual bounded chunks.
    #[cfg(any(target_arch = "wasm32", test))]
    pub(crate) fn rewind_stream(&mut self, stop: usize) {
        if self.replaying().is_none() {
            if self.fed() <= stop {
                return;
            }
            self.replay = self.stream.take().unwrap().into_words();
        } else if self.replay.len() > stop {
            self.stream = None;
        } else {
            return;
        }
        self.replay.truncate(stop);
        self.replayed = 0;
    }

    /// The stream being read, if any.
    pub fn stream(&self) -> Option<&Stream> {
        self.stream.as_ref()
    }

    /// The strands a declared row form reads, if any.
    pub fn strands(&self) -> Option<&Strands> {
        self.strands.as_ref()
    }

    /// Samples the stream has read, or ticks the strands have.
    pub fn fed(&self) -> usize {
        match (&self.stream, &self.strands) {
            (Some(stream), _) => stream.words().len(),
            (None, Some(strands)) => strands.ticks(),
            (None, None) => 0,
        }
    }

    /// While stored samples are still being read again: how many have been,
    /// of how many.
    pub fn replaying(&self) -> Option<(usize, usize)> {
        match &self.strands {
            Some(strands) => strands.replaying(),
            None => {
                (self.replayed < self.replay.len()).then_some((self.replayed, self.replay.len()))
            }
        }
    }

    /// Start reading the stream `params` describes. The samples the last one
    /// held, including any it had not finished reading again, are read
    /// again first, [`REPLAY`] now and as many per later feed.
    #[inline(never)]
    fn read_stream(&mut self, params: &Params) -> Result<(), Refusal> {
        #[cfg(any(target_arch = "wasm32", test))]
        self.capture_guides(None);
        if let Some(form) = params.stream.rows.clone()? {
            // Ticks the last strands read are read again only on the same columns.
            let tape = self
                .strands
                .take()
                .filter(|old| old.columns() == form.channels)
                .map_or_else(Vec::new, Strands::into_tape);
            let strands = Strands::new(&params.stream, &form, &params.weights, params.total, tape)?;
            self.forget_stream();
            self.strands = Some(strands);
            self.feed_rows(0, |_, _| false);
            return Ok(());
        }
        self.strands = None;
        let stream = Stream::new(&params.stream, &params.weights, params.total)?;
        if let Some(old) = self.stream.take() {
            let mut words = old.into_words();
            // Samples the old stream never reached come after the ones it read.
            if self.replayed < self.replay.len() {
                words.extend_from_slice(&self.replay[words.len()..]);
            }
            (self.replay, self.replayed) = (words, 0);
        }
        self.stream = Some(stream);
        self.feed(0, |_| None);
        Ok(())
    }

    /// Read the next [`REPLAY`] stored samples or, once none remain, up to
    /// `count` samples from `next`, which sees the samples read so far, into
    /// the stream and lay their dots. Returns the first vertex that changed,
    /// zero when every dot was laid again; `None` without a stream.
    pub fn feed(
        &mut self,
        count: usize,
        mut next: impl FnMut(&[i64]) -> Option<i64>,
    ) -> Option<usize> {
        let stream = self.stream.as_mut()?;
        self.watch.library = 0.0;
        let started = self.watch.start();
        if let Some(left) = self
            .replay
            .get(self.replayed..)
            .filter(|left| !left.is_empty())
        {
            let chunk = &left[..left.len().min(REPLAY)];
            for &word in chunk {
                stream.push(word);
            }
            self.replayed += chunk.len();
        } else {
            for _ in 0..count {
                match next(stream.words()) {
                    Some(word) if !stream.is_full() => stream.push(word),
                    _ => break,
                }
            }
        }
        self.watch.stop(started);
        let from = stream.lay(&mut self.points, &mut self.labels);
        self.bounds = stream.bounds();
        self.summary.clear();
        stream.summary(&mut self.summary);
        if let Some((replayed, total)) = self.replaying() {
            let _ = write!(self.summary, "\nreplay {replayed} / {total}");
        } else if !self.replay.is_empty() {
            (self.replay, self.replayed) = (Vec::new(), 0);
        }
        Some(from)
    }

    /// Read up to `count` rows from `next` into the strands, after any stored
    /// ones, and lay their dots, as [`Scene::feed`] does for one stream.
    /// `next` sees the ticks read so far and appends one row.
    pub fn feed_rows(
        &mut self,
        count: usize,
        next: impl FnMut(usize, &mut Vec<Option<i64>>) -> bool,
    ) -> Option<usize> {
        let strands = self.strands.as_mut()?;
        self.watch.library = 0.0;
        let started = self.watch.start();
        strands.feed(count, next);
        self.watch.stop(started);
        let from = strands.lay(&mut self.points, &mut self.labels);
        self.bounds = strands.bounds();
        self.summary.clear();
        strands.summary(&mut self.summary);
        if let Some((replayed, total)) = strands.replaying() {
            let _ = write!(self.summary, "\nreplay {replayed} / {total}");
        }
        Some(from)
    }

    #[inline(never)]
    fn credit(&mut self, params: &Params) -> Result<(), Refusal> {
        let Params { turns, total, .. } = *params;
        let started = self.watch.start();
        let shares = cells(&mut self.ends, &params.weights, total);
        self.watch.stop(started);
        let shares = shares?;
        if i64::try_from(total).is_err() {
            return Err(Refusal::Total);
        }
        let n = params.weights.len();
        self.owed.clear();
        self.owed.resize(n, 0);
        // Strip c holds recipient c's balance after each turn, in units, at
        // depth c: head-on the balances overlay, turned they separate.
        let per = turns as usize + 1;
        self.lines.resize(n * per * STRIDE, 0.0);
        let unit = 1.0 / total as f64;
        let depth = |cell: usize| depth(cell, n);
        let across = |t: u64| (2.0 * t as f64 / turns.max(1) as f64 - 1.0) as f32;
        let (mut most, mut ahead) = (0_i64, 0_i64);
        self.grants.reserve(turns as usize);
        let (owed, lines) = (&mut self.owed, &mut self.lines);
        self.watch.chunked(
            turns + 1,
            // Balances after turn t, or none when serving refuses.
            |t| {
                let grant = if t > 0 {
                    Some(credit::serve(owed, shares)? as u8)
                } else {
                    None
                };
                let mut row = [0_i64; PALETTE.len()];
                row[..n].copy_from_slice(owed);
                Some((row, grant))
            },
            |t, row| {
                let (row, grant) = row.ok_or(Refusal::Total)?;
                if let Some(cell) = grant {
                    self.grants.push(cell);
                }
                for (cell, &balance) in row[..n].iter().enumerate() {
                    most = most.max(balance);
                    ahead = ahead.min(balance);
                    let at = (cell * per + t as usize) * STRIDE;
                    let [r, g, b] = PALETTE[cell];
                    lines[at..at + STRIDE].copy_from_slice(&[
                        across(t),
                        (balance as f64 * unit) as f32,
                        depth(cell),
                        r,
                        g,
                        b,
                    ]);
                }
                Ok(())
            },
        )?;
        self.strips
            .extend((0..n).map(|cell| cell * per..(cell + 1) * per));
        // The bounds stated on credit::serve, as planes through every depth;
        // folded from +0 since an empty f64 sum is −0, which prints as -0.
        let owed_bound = (2..=n).fold(0.0, |sum, k| sum + 1.0 / k as f64);
        let ahead_bound = 1.0 - 1.0 / n as f64;
        let (front, back) = (depth(n - 1), depth(0));
        for y in [owed_bound as f32, 0.0, -ahead_bound as f32] {
            let start = self.lines.len() / STRIDE;
            for (x, z) in [
                (-1.0, back),
                (1.0, back),
                (1.0, front),
                (-1.0, front),
                (-1.0, back),
            ] {
                push(&mut self.lines, x, y, z, GUIDE);
            }
            self.strips.push(start..start + 5);
        }
        let pad = 0.1 * (owed_bound + ahead_bound).max(0.5);
        self.bounds = [
            -1.0,
            (-ahead_bound - pad) as f32,
            back,
            1.0,
            (owed_bound + pad) as f32,
            front,
        ];
        let labels = &mut self.labels;
        let floor = (-ahead_bound - pad) as f32;
        put(labels, [-1.0, floor, front], "turn 0");
        put(labels, [1.0, floor, front], format!("turn {turns}"));
        let owed = format!("owed {owed_bound:.3}");
        put(labels, [1.04, owed_bound as f32, back], owed);
        let behind = format!("ahead {ahead_bound:.3}");
        put(labels, [1.04, -ahead_bound as f32, back], behind);
        put(labels, [1.04, 0.0, back], "even");
        for cell in 0..n {
            put(labels, [-1.04, 0.0, depth(cell)], format!("c{cell}"));
        }
        for label in labels {
            label.side = if label.at[0] < 0. {
                Side::Right
            } else {
                Side::Left
            };
        }
        let _ = write!(
            self.summary,
            "{serve_path}: {turns} turns, {n} cells, {total} units\n\
             owed {:.4} ≤ {owed_bound:.4}\n\
             ahead {:.4} ≤ {ahead_bound:.4}",
            most as f64 * unit,
            -ahead as f64 * unit,
            serve_path = path!(credit::serve)
        );
        Ok(())
    }
}
/// Divide `total` by `weights` into `ends` through `split::Weights::partition`.
fn cells<'a>(
    ends: &'a mut Vec<u64>,
    weights: &[f64],
    total: u64,
) -> Result<Partition<'a>, Refusal> {
    if weights.len() > PALETTE.len() {
        return Err(Refusal::Cells);
    }
    if total == 0 {
        return Err(Refusal::Total);
    }
    ends.clear();
    ends.resize(weights.len(), 0);
    Weights::of(weights)
        .and_then(|weights| weights.partition(total, ends))
        .ok_or(Refusal::Weights)
}

/// Each cell's width as a fraction of the total.
fn fractions(shares: Partition<'_>) -> Vec<f64> {
    let total = shares.total() as f64;
    (0..)
        .map_while(|cell| shares.range(cell))
        .map(|range| (range.end - range.start) as f64 / total)
        .collect()
}

fn len(count: u64) -> usize {
    usize::try_from(count).map_or(usize::MAX, |count| count.saturating_mul(STRIDE))
}

/// Depth of recipient `cell` among `n`, spread over `[-1/2, 1/2]`.
fn depth(cell: usize, n: usize) -> f32 {
    if n < 2 {
        0.0
    } else {
        cell as f32 / (n - 1) as f32 - 0.5
    }
}

/// A share of the way along as a color: indigo, through magenta, to yellow.
fn ramp_at(share: f32) -> [f32; 3] {
    const STOPS: [[f32; 3]; 3] = [[0.18, 0.10, 0.62], [0.86, 0.26, 0.50], [0.98, 0.90, 0.28]];
    let t = share * 2.0;
    let (from, to, t) = if t < 1.0 {
        (STOPS[0], STOPS[1], t)
    } else {
        (STOPS[1], STOPS[2], t - 1.0)
    };
    [0, 1, 2].map(|c| from[c] + (to[c] - from[c]) * t)
}

/// Turn order as a color, along [`ramp_at`].
fn ramp(i: u64, count: u64) -> [f32; 3] {
    ramp_at((i as f64 / count.max(1) as f64) as f32)
}

/// A pair of cells as a color: the first cell's hue, darker for later
/// second cells.
fn shade(first: usize, second: usize, n: usize) -> [f32; 3] {
    let dim = 1.0 - 0.55 * second as f32 / n.saturating_sub(1).max(1) as f32;
    PALETTE[first].map(|c| c * dim)
}

fn put(labels: &mut Vec<Label>, at: [f32; 3], text: impl Into<String>) {
    labels.push(Label {
        at,
        text: text.into(),
        side: Side::Center,
    });
}

fn push(buffer: &mut Vec<f32>, x: f32, y: f32, z: f32, [r, g, b]: [f32; 3]) {
    buffer.extend_from_slice(&[x, y, z, r, g, b]);
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn params(view: View) -> Params {
        Params {
            view,
            count: 6000,
            weights: vec![3.0, 2.0, 1.0],
            total: 6,
            turns: 2000,
            steps: Ok(vec![]),
            lab: Lab::default(),
            stream: Settings::default(),
            paid: Paid::default(),
        }
    }

    #[test]
    fn neighbouring_labels_leave_room_between_their_text() {
        // Text 40 wide: centered on its anchor, ending at it, starting at it.
        assert_eq!(Side::Center.edges(100.0, 40.0), [80.0, 120.0]);
        assert_eq!(Side::Left.edges(100.0, 40.0), [60.0, 100.0]);
        assert_eq!(Side::Right.edges(100.0, 40.0), [100.0, 140.0]);
        let kept = [[80.0, 10.0, 120.0, 21.0]];
        // Exactly the gap is enough on each of the four sides.
        for (dx, dy) in [(43.0, 0.0), (-43.0, 0.0), (0.0, 14.0), (0.0, -14.0)] {
            let shifted = |k: f32| [80.0 + dx * k, 10.0 + dy * k, 120.0 + dx * k, 21.0 + dy * k];
            assert!(clear(&kept, shifted(1.0)));
            assert!(!clear(&kept, shifted(0.99)));
        }
        // The same anchor twice, as a row of names seen end-on.
        assert!(!clear(&kept, kept[0]));
        assert!(clear(&[], kept[0]));
    }

    #[test]
    fn a_total_is_read_in_any_whole_form_a_number_control_writes() {
        assert_eq!(parse_total(" 1000 "), Some(1000));
        assert_eq!(parse_total("1e12"), Some(1_000_000_000_000));
        assert_eq!(parse_total("2500.0"), Some(2500));
        assert_eq!(parse_total("18446744073709551615"), Some(u64::MAX));
        for refused in ["", "abc", "1.5", "-5", "1e30", "inf", "NaN"] {
            assert_eq!(parse_total(refused), None, "{refused}");
        }
        // A whole form reaches the build like its digits; none builds nothing.
        let (mut scene, mut wanted) = (Scene::default(), params(View::Credit));
        wanted.total = parse_total("6e3").unwrap();
        assert_eq!(scene.build(&wanted), Ok(()));
        assert!(scene.summary.contains("6000 units"), "{}", scene.summary);
        wanted.total = parse_total("1.5").unwrap_or(0);
        assert_eq!(scene.build(&wanted), Err(Refusal::Total));
    }

    #[test]
    fn a_view_opens_off_the_front_only_with_depth_to_show() {
        for name in ["lab", "stream", "credit", "paid"] {
            let view = View::parse(name).unwrap();
            if view.pose() == Pose::Front {
                continue;
            }
            // No view opens from the top or the side.
            assert!(view.pose() == Pose::Iso, "{name}");
            let mut scene = Scene::default();
            assert_eq!(scene.build(&params(view)), Ok(()), "{name}");
            assert!(scene.bounds[5] > scene.bounds[2], "{name}");
        }
    }

    fn built(params: &Params) -> Scene {
        let mut scene = Scene::default();
        scene.build(params).unwrap();
        scene
    }

    #[test]
    fn credit_restart_repeats_the_opening_not_the_unpaid_cells_turn() {
        let mut p = Params {
            weights: vec![1., 1.],
            total: 2,
            turns: 4,
            ..params(View::Credit)
        };
        let mut scene = built(&p);
        // Every second grant repays cell 1. Restarting then loses that claim;
        // after a complete pair both rules break the next tie for cell 0.
        assert_eq!(scene.grants, [0, 1, 0, 1]);
        p.weights.truncate(1);
        scene.build(&p).unwrap();
        assert_eq!(scene.grants, [0; 4]);
        p.total = 0;
        assert_eq!(scene.build(&p), Err(Refusal::Total));
        assert!(scene.grants.is_empty());
    }

    #[test]
    fn credit_balances_stay_within_the_documented_bounds_one_depth_each() {
        let p = Params {
            weights: vec![5.0, 3.0, 1.0, 1.0],
            total: 10,
            ..params(View::Credit)
        };
        let scene = built(&p);
        assert_eq!(scene.strips.len(), 4 + 3);
        let (owed, ahead) = (0.5 + 1.0 / 3.0 + 0.25, 1.0 - 0.25);
        let mut depths = Vec::new();
        for strip in &scene.strips[..4] {
            assert_eq!(strip.len(), 2001);
            let vertices = &scene.lines[strip.start * STRIDE..strip.end * STRIDE];
            depths.push(vertices[2]);
            for vertex in vertices.chunks(STRIDE) {
                assert!((-ahead..=owed).contains(&vertex[1]), "{}", vertex[1]);
                assert_eq!(vertex[2], depths[depths.len() - 1]);
            }
        }
        assert!(
            depths.windows(2).all(|pair| pair[0] < pair[1]),
            "{depths:?}"
        );
        // Every turn serves exactly one unit, so the balances keep summing to zero.
        let last = |cell: usize| scene.lines[(scene.strips[cell].end - 1) * STRIDE + 1];
        assert!((0..4).map(last).sum::<f32>().abs() < 1e-5);
    }

    #[test]
    fn one_cell_credit_states_unsigned_zero_bounds() {
        let scene = built(&Params {
            weights: vec![1.0],
            ..params(View::Credit)
        });
        assert!(!scene.summary.contains("-0"), "{}", scene.summary);
        assert!(
            scene.summary.contains("owed 0.0000 ≤ 0.0000"),
            "{}",
            scene.summary
        );
    }

    #[test]
    fn refusals_leave_nothing_to_draw() {
        let mut scene = built(&params(View::Lab));
        for (change, refusal) in [
            (
                Params {
                    weights: vec![],
                    ..params(View::Credit)
                },
                Refusal::Weights,
            ),
            (
                Params {
                    weights: vec![1.0, -1.0],
                    ..params(View::Credit)
                },
                Refusal::Weights,
            ),
            (
                Params {
                    weights: vec![1.0; 11],
                    ..params(View::Stream)
                },
                Refusal::Cells,
            ),
            (
                Params {
                    total: 0,
                    ..params(View::Credit)
                },
                Refusal::Total,
            ),
            (
                Params {
                    total: u64::MAX,
                    ..params(View::Credit)
                },
                Refusal::Total,
            ),
        ] {
            assert_eq!(scene.build(&change), Err(refusal));
            assert!(scene.points.is_empty() && scene.strips.is_empty());
        }
    }

    #[test]
    fn weights_parse_from_spaces_or_commas() {
        assert_eq!(parse_weights(" 3, 2 1 "), Ok(vec![3.0, 2.0, 1.0]));
        assert_eq!(parse_weights("3 x"), Err(Refusal::Weights));
    }

    #[test]
    fn steps_parse_a_charge_then_optional_reciprocal_and_reflected_marks() {
        let steps = parse_steps("2, 1r -1.5R 2f -1rF").unwrap();
        let read: Vec<(f64, Orientation, bool)> = steps
            .iter()
            .map(|step| {
                (
                    step.cubic.charge(),
                    step.cubic.orientation(),
                    step.reflected,
                )
            })
            .collect();
        assert_eq!(
            read,
            [
                (2.0, Orientation::Forward, false),
                (1.0, Orientation::Reciprocal, false),
                (-1.5, Orientation::Reciprocal, false),
                (2.0, Orientation::Forward, true),
                (-1.0, Orientation::Reciprocal, true),
            ]
        );
        assert_eq!(parse_steps(" "), Ok(vec![]));
        for bad in ["3", "-2.5r", "x", "r", "f", "NaN", "2fr"] {
            assert_eq!(parse_steps(bad), Err(Refusal::Steps), "{bad}");
        }
        let mut scene = built(&params(View::Lab));
        let refused = Params {
            steps: parse_steps("2 9"),
            ..params(View::Lab)
        };
        assert_eq!(scene.build(&refused), Err(Refusal::Steps));
        assert!(scene.points.is_empty() && scene.strips.is_empty());
    }

    #[test]
    fn turn_stops_are_the_golden_and_plastic_fractions() {
        let [golden, first, second] = turn_stops();
        // One minus 1/phi^2 of a full turn: the golden angle's complement.
        let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
        assert!((golden + 1.0 / (phi * phi) - 1.0).abs() < 1e-9);
        // The plastic turns step by 1/rho and 1/rho^2 of a full turn, where
        // rho^3 = rho + 1.
        let rho = 1.324_717_957_244_746;
        assert!((first - 1.0 / rho).abs() < 1e-9);
        assert!((second - 1.0 / (rho * rho)).abs() < 1e-9);
    }

    #[test]
    fn a_setting_change_reads_stored_samples_again_in_bounded_chunks() {
        let mut params = params(View::Stream);
        let stored = 2 * REPLAY + 100;
        let mut scene = built(&params);
        scene.feed(stored, |words| Some(demo(words.len() as u64, words)));
        let words = scene.stream().unwrap().words().to_vec();
        assert_eq!(words.len(), stored);

        // A change mid-replay keeps the samples the old readers never reached.
        params.stream.learn = false;
        scene.build(&params).unwrap();
        params.stream.error = 1;
        scene.build(&params).unwrap();
        assert_eq!(scene.replaying(), Some((REPLAY, stored)));
        let progress = format!("replay {REPLAY} / {stored}");
        assert!(scene.summary.contains(&progress), "{}", scene.summary);
        // No frame reads more than its chunk, and no new sample cuts in.
        let mut read = REPLAY;
        while scene.replaying().is_some() {
            scene.feed(1000, |words| Some(demo(words.len() as u64, words)));
            let now = scene.stream().unwrap().words().len();
            assert!(now - read <= REPLAY, "{read} -> {now}");
            read = now;
        }
        assert_eq!(scene.stream().unwrap().words(), words);

        let mut fresh = Stream::new(&params.stream, &params.weights, params.total).unwrap();
        for &word in &words {
            fresh.push(word);
        }
        // The box is the viewer's and grows with reading history; what the
        // readers answered, each dot's color and the summary, must match.
        let (mut points, mut labels, mut summary) = (Vec::new(), Vec::new(), String::new());
        fresh.lay(&mut points, &mut labels);
        fresh.summary(&mut summary);
        let colors = |points: &[f32]| -> Vec<[f32; 3]> {
            points
                .chunks(STRIDE)
                .map(|dot| [dot[3], dot[4], dot[5]])
                .collect()
        };
        assert_eq!(colors(&scene.points), colors(&points));
        assert_eq!(scene.summary, summary);
    }
}

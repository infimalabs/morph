//! Read several ports of one closed box together.
//!
//! The caller supplies whole-number samples from a few ports on one clock and
//! says nothing about how they line up, what scale each has or what each
//! carries. [`read`] answers from the samples alone, and every answer is a
//! value: a finding, an answer that the samples do not decide, or advice
//! carrying the samples and law it rests on.
//!
//! - **Stretches.** Each port is cut into maximal runs on which one least
//!   monic law of order at most the ceiling holds exactly. A run is at least
//!   `2 * order + 1` samples long so even a law at the ceiling must meet a
//!   sample beyond the `2d` that determine a least law of order `d` if one
//!   exists. Even `[0, 1]` has no order-one law. A law with a zero
//!   root only leaves its first samples free, so a run's law has none and the
//!   run starts after them. Each law is split into parts, one per monic
//!   irreducible factor, by the exact projector of the coprime factorization.
//!   With [`Limits::readmit`], each start after a break first tries the laws
//!   of the port's earlier stretches, most recent first. A known law has no
//!   free coefficient, so `d + 1` samples it explains, with every part of it
//!   live, readmit it; only then does a fresh fit, still needing
//!   `2 * order + 1` samples, run. [`Stretch::readmitted`] tells the two
//!   apart. A run on which a part is spent obeys a lesser law, which a fit
//!   must find. A readmitted stretch carries the last `d` samples of the
//!   law's latest earlier stretch across the gap and reports whether it
//!   resumed in phase or else the exact shift ([`Return`]). Each law's
//!   returns are read as a feed of their own ([`Reading::returns`]): a law
//!   that returns every `c` ticks shows the constant spacing `c`.
//! - **Relations.** [`Reading::relations`] lists direct links (one offset per
//!   port) and constants. [`Reading::filters`] also tries several offsets of
//!   a port. Both minimize the number of ports, then the number of terms,
//!   keeping all ties. A tied delay can be settled by later samples.
//!   Each equation starts at offset zero and runs through the entire overlap.
//!   For `m` terms it needs at least `m + 2` ticks and exactly one dependence
//!   among the terms and level, with every term used. A cross-port equation
//!   therefore cannot contain a law of just one of its ports: that would be
//!   another dependence on a proper subset. A filter constrains samples,
//!   not causal direction; a running total can still carry an initial level.
//!   Keep port sets and delay `D` small. Full modular rank of all shifted
//!   columns rules out every subset at once. Otherwise the filter search
//!   can be exponential in the number of ports times `D + 1`.
//! - **Integer reach.** [`joint()`] tests one common law on complete runs.
//!   A filter can make the second reading redundant over the rationals
//!   while its windows are needed to reach all integer states. The schedule
//!   matters: a tap every sixth tick does not buy the five intervening taps.
//! - **Segments.** [`Reading::segments`] repeats that search between
//!   stretch boundaries. A set of counters can keep a sum fixed between
//!   two changes of bins while no fixed sum survives the whole recording.
//!   [`Segment::watch`] can test an old link again when a pattern returns.
//! - **Pieces.** [`balances`] pools short ranges the caller kept, each at a
//!   level of its own, and finds the whole weights their changes share, so
//!   pieces too short to teach a link alone teach it together.
//!   [`Balance::check`] tests the weights on a later piece in time order.
//! - **Edges.** [`Reading::edges`] groups the internal starts and ends
//!   across laws, even when only one side has a stretch. A jump compares
//!   the sample to the old law at its first miss. Direct pair relations
//!   align the clocks when consistent. A shared boundary does not imply a
//!   shared cause. The same stretch search reads the event times themselves.
//! - **Breaks.** Where one stretch of a port ends and the next begins, the
//!   parts that changed are named; a part whose comparison runs out of words
//!   is listed as refused, neither changed nor kept. For an irreducible law
//!   `g`, the ratio of two ports' parts is the polynomial `r` modulo `g` with
//!   `a = r(T) b`. Proved: when one source carries the law, each port reads it
//!   through a fixed `r`, so the ratio does not depend on the source's state.
//!   Each port's old part is continued and its new part taken whole, so a
//!   delay between the ports is part of `r`. Hence if the ratio of two ports
//!   breaking at one tick changes, at least two sources share the law.
//! - **Kept parts.** A port that kept the part also shows two sources, under
//!   one assumption: every port reads every source through a filter spanning
//!   at most the delay ceiling of ticks. Proved under it: when a port's law
//!   of order `m` breaks at `at`, the source changed after
//!   `at − m − delay` and before `at + m`, since a nonzero trajectory of a
//!   law of order `m` cannot vanish on `m` ticks in a row. A port whose part
//!   stays one trajectory of its laws, of greatest order `k`, from
//!   `m + delay + k` ticks before `at` to as many after would have shown
//!   that change. A port that covers less is no witness: one change can reach
//!   ports at different ticks, through a delay or a sample it leaves equal.
//!   With one port changed at `at` and another carrying the law near it, the
//!   break is unaligned; with no other port near, the reader asks for one.
//! - **Advice** for a port with no stretch, naming the samples it rests on:
//!   when the window is shorter than a law of the ceiling's order needs, how
//!   many more samples, since no law was fitted and nothing is decided; the
//!   least stride at which every strand of samples has a law within the
//!   ceiling; and, labelled inferred, a law fitted to `2d` consecutive
//!   samples whose residuals across the port stay within what rounding each
//!   sample to the nearest count could cause, so that a finer scale may expose
//!   it. A break only one port saw names that port's stretches meeting there.
//! - **Gaps.** [`fill`] fills a port's missing samples from its law run
//!   forwards, the reversed law run back (only for a unit constant
//!   coefficient) or a direct relation, choosing the least exact bound on
//!   what a count error of one per sample used can do. For plastic,
//!   `t^3 − t − 1`, ten ticks reach 21 forwards and 8 backwards, forty
//!   ticks 97,229 and 353. Sources that disagree beyond their bounds are
//!   reported, never averaged: the reversed law of a unit law has the same
//!   residuals, so it is no independent reading.
//! - **Next sample.** With no law, [`gaps`] ranks the gaps between a port's
//!   samples by how much squared interpolation error one sample at a gap's
//!   middle would remove if the port wandered as a random walk. The walk is
//!   an assumption, so the ranking is inferred. Each gap carries its local
//!   step variance as an exact fraction and the samples it rests on.
//!
//! Arithmetic is checked and exact. Laws and independence are first decided
//! modulo the prime `2^61 − 1` wherever that is a proof: a rank there never
//! exceeds the rank over the rationals, and a law found there is lifted and
//! checked against every sample. Only the rest falls to whole-number
//! elimination, which may run out of words. A refusal certifies nothing:
//! stretches report the ticks they could not decide, relations the ports.
//!
//! For an alignment of `k` ports, [`independent_ticks`] gives the first
//! `k + 1` samples independent **modulo that prime**, including the level.
//! If this proves independence the search stops. Otherwise it sends the
//! **entire** overlap to exact elimination. This saves work on unrelated
//! ports, not on true copies or on data whose first disagreement comes last.
//!
//! Exact relations first remove each port's initial level. Differences of
//! two `i64` readings fit in `i128`, but products of differences need not.
//! If this runs out of room, eliminate the original readings instead.
//! Either order can overflow before a division or while recovering the
//! level, even if the final primitive coefficients would fit.
//!
//! [`Reading::watch`] carries learned equations through jitter without a
//! new fit. Each [`Watch::push`] checks the single receipt ending each
//! equation, not a range of possible break times. Opposing jumps can keep
//! a sum while breaking two copies. Even perfect agreement cannot exclude
//! a change that moves all the ports together along those equations.
//! [`Watch::echoes`] tests whether one changed sample would account for
//! the signed misses across several beats, including delayed taps.
//! [`Echoes::next_split`] names the earliest future check that can separate
//! a tie. This is a request for evidence, not an extra receipt.
//!
//! # Measured
//!
//! Month lengths over 2001–2025 beside their running total (a default test):
//! neither port has a stretch within order 8 and no relation of one offset
//! per port joins them. Both are read in strands: the lengths every sixth
//! month, the total every eighth. The unique shortest filter reads
//! `length[t+1] + total[t] - total[t+1] = 0`.
//!
//! Seeded whole-number noise can fit short stretches even with no underlying
//! clock. A constant law is easy to readmit after two equal samples; a
//! checked suffix distinguishes a surviving fit from an initial fit.
//! Run `cargo test --locked --offline --features experimental --lib chance_stretches_on_noise_are_checked_on_few_samples`.
//!
//! A gap ranking prices a sample under a walk model, not its actual error
//! on unread ticks. In a generated control with four pilot reads and one
//! purchase, longest-first beats [`gaps`] on one tape and loses on another
//! with identical pilot readings. Neither sees the excursion before buying
//! the sample. The `ports::tests::gaps` checks also cover rescaling, ties
//! and exhaustion.

use super::polynomial::MAX_DEGREE;
use crate::polynomial::gcd_counted;
use std::{ops::Range, vec, vec::Vec};

mod watch;
pub use watch::{Check, Echo, EchoPlan, EchoSplit, Echoes, Residual, Suspect, Watch};

#[cfg(test)]
mod tests;

mod edges;
pub use edges::{Boundary, Change, Edge, Edges};

mod segments;
pub use segments::Segment;

mod pieces;
pub use pieces::{Balance, Held, balances};

mod fill;
pub use fill::{Estimate, Fill, Source, fill};

mod sampling;
pub use sampling::{Gap, gaps};

mod runs;
use runs::{advise, breaks, lasting, residual, returns, stretches};

mod joint;
pub use joint::{Joint, joint};

/// What the reader may try.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Limits {
    /// Greatest law order tried on one port, from 1 through [`MAX_DEGREE`].
    pub order: usize,
    /// Greatest whole-tick offset tried between two ports.
    pub delay: usize,
    /// Greatest stride tried on a port with no stretch.
    pub stride: usize,
    /// Whether each start after a break first tries the laws of the port's
    /// earlier stretches, most recent first, before fitting afresh.
    pub readmit: bool,
}

/// Why something was not read.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// No ports, ports of unequal length, an order outside 1 through
    /// [`MAX_DEGREE`], or sample ticks that do not strictly increase.
    Shape,
    /// Checked arithmetic or a bounded factor search ran out. This says
    /// nothing about the box.
    Refused,
}

/// One maximal run of a port's samples obeying one law.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Stretch {
    /// First tick of the run.
    pub start: usize,
    /// One past the last tick: the first sample the law does not explain, or
    /// the end of the window.
    pub end: usize,
    /// The run's least monic law, oldest coefficient first. A readmitted law
    /// is least on the run as the law continues it.
    pub law: Vec<i64>,
    /// One part per monic irreducible factor of the law.
    pub parts: Vec<Part>,
    /// How the law came back, when it was readmitted from an earlier
    /// stretch of the port rather than fitted afresh.
    pub readmitted: Option<Return>,
}

impl Stretch {
    /// How many samples beyond those that fix the law the law was checked on.
    /// A fitted law of order `d` is fixed by its first `2d` samples, so only
    /// the rest could have refuted it. A readmitted law has no free
    /// coefficient: only its first `d` samples, the state, are not
    /// predictions. Chance fits on noise keep this small for their order;
    /// the reader keeps every stretch and leaves any cut to the caller.
    pub fn checked(&self) -> usize {
        let order = self.law.len() - 1;
        let fixed = if self.readmitted.is_some() {
            order
        } else {
            2 * order
        };
        self.end - self.start - fixed
    }
}

/// A readmitted stretch against the port's latest earlier stretch with the
/// same law of order `d`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Return {
    /// One past the last tick of that earlier stretch; the gap runs from here
    /// to the readmitted stretch's start.
    pub left: usize,
    /// The returning state, the readmitted stretch's first `d` samples, minus
    /// the earlier stretch's last `d` samples carried across the gap by the
    /// law, exactly. All zero when the structure ran on unseen and resumed in
    /// phase. `None` when carrying ran out of words.
    pub shift: Option<Vec<i128>>,
}

impl Return {
    /// Whether the law resumed in phase, or `None` when that was refused.
    pub fn in_phase(&self) -> Option<bool> {
        self.shift.as_ref().map(|s| s.iter().all(|&v| v == 0))
    }
}

/// One law's returns on one port, read as a feed of their own.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Returns {
    /// The law, as in [`Stretch::law`].
    pub law: Vec<i64>,
    /// Starts of the port's readmitted stretches with this law, in time
    /// order.
    pub at: Vec<usize>,
    /// The same stretch reader, with the same order ceiling and no
    /// readmission, applied to the spacings between consecutive returns.
    /// Indices refer to those spacings, not the sample clock. A law that
    /// returns every `c` ticks reads as the constant `c` once there are
    /// enough spacings for a fit; a single return has none.
    pub spacing: Vec<Stretch>,
    /// Starting spacing indices where reading them ran out of words.
    pub refused: Vec<usize>,
}

/// The component of a stretch annihilated by `factor^power` and by no other
/// factor of its law.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Part {
    /// Monic irreducible factor, ascending coefficients.
    pub factor: Vec<i128>,
    /// Its multiplicity in the law.
    pub power: usize,
    /// The part's first `power * (factor.len() - 1)` values from the stretch
    /// start, as numerators over `scale`.
    pub seed: Vec<i128>,
    /// Positive common denominator, reduced against the seed.
    pub scale: i128,
}

/// `level + Σ coefficient · port[t + offset] = 0` at every tick `t` of the
/// window where each term has a sample.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Relation {
    /// Terms in ascending (port, offset) order; the least offset is zero.
    pub terms: Vec<Term>,
    /// The constant term.
    pub level: i128,
}

/// One port's place in a [`Relation`].
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Term {
    /// Port index in the caller's order.
    pub port: usize,
    /// Ticks after `t` at which this port is read.
    pub offset: usize,
    /// Whole-number weight.
    pub coefficient: i128,
}

/// What a changed part says about the sources behind it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sources {
    /// One port saw the change and no other port carries the law near it,
    /// which yields [`Advice::AnotherPort`]; or a changed part appeared,
    /// vanished or repeats a factor so ratios do not apply, which yields no
    /// advice. One source fits, and so do several.
    Undecided,
    /// One port saw the change at this tick, and another carrying the law
    /// near it may see the same change at another tick: one source fits, and
    /// so do several.
    Unaligned,
    /// Every pair of changed ports kept its ratio and no port is shown to
    /// have kept the part: one source fits.
    OneFits,
    /// A ratio changed, or a port kept the part around every tick the change
    /// could have reached it from: at least two sources share the law.
    Several,
    /// Arithmetic ran out comparing parts or ratios, and nothing compared
    /// showed two sources.
    Refused,
}

/// A part that changed, or could not be compared, where stretches of one or
/// more ports meet.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Break {
    /// First tick of the new stretches.
    pub at: usize,
    /// Monic irreducible factor of the part.
    pub factor: Vec<i128>,
    /// Ports whose part with this factor changed at `at`, ascending.
    pub ports: Vec<usize>,
    /// Ports whose part with this factor could not be compared at `at`
    /// because exact arithmetic ran out, ascending. They count as neither
    /// changed nor kept.
    pub refused: Vec<usize>,
    /// What the change says about the sources.
    pub sources: Sources,
}

/// What would let the reader see more. Each answer names what it rests on by
/// sample range or by index into the [`Reading`], so a caller can check it
/// against its own samples without reading again.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Advice {
    /// No law was fitted to the port's samples `window`: they are fewer than
    /// the `2 * order + 1` a law of the ceiling's order needs, and `more` are
    /// missing. Nothing about the port is decided, neither a law nor its
    /// absence.
    Samples {
        port: usize,
        window: Range<usize>,
        more: usize,
    },
    /// No law within the ceiling holds at every tick, but strand `r`, every
    /// `stride`-th sample from tick `r`, obeys `laws[r]` at every sample.
    Stride {
        port: usize,
        stride: usize,
        laws: Vec<Vec<i64>>,
    },
    /// Inferred, not proved: `law`, fitted to and holding exactly on the
    /// samples `fit`, leaves every residual across the port within `bound`,
    /// the most that rounding each sample to the nearest count could move it.
    /// A rounded run of the law needs this but is not shown by it: no
    /// sequence obeying the law and rounding to every sample was found. A
    /// finer scale may expose the law.
    Scale {
        port: usize,
        fit: Range<usize>,
        law: Vec<i64>,
        bound: i128,
    },
    /// Only this port saw the part of [`Reading::breaks`]`[change]` change,
    /// where its stretches `stretch - 1` and `stretch` meet: a port reading
    /// the box in another mix would tell one source from several sharing the
    /// law.
    AnotherPort {
        port: usize,
        change: usize,
        stretch: usize,
    },
}

/// Everything [`read`] found.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reading {
    /// Each port's stretches in time order. An empty list is a port that was
    /// not read.
    pub stretches: Vec<Vec<Stretch>>,
    /// For each port, how many ticks the search for a stretch could not
    /// decide because exact arithmetic ran out there; a stretch may start at
    /// any of them.
    pub refused: Vec<usize>,
    /// For each port, the shortest direct relations (one offset per port),
    /// sorted, or a refusal up through that size.
    pub relations: Vec<Result<Vec<Relation>, Error>>,
    shorter: Links,
    length: usize,
    delay: usize,
    /// Changed parts, and parts that could not be compared, by tick and factor.
    pub breaks: Vec<Break>,
    /// Observed boundaries across laws, and the clock they form.
    pub edges: Edges,
    /// For each port, the laws its readmitted stretches brought back, in
    /// order of first return. Empty unless [`Limits::readmit`].
    pub returns: Vec<Vec<Returns>>,
    /// Advice, by port.
    pub advice: Vec<Advice>,
}

impl Reading {
    /// Fewest ports, then fewest terms, allowing several offsets per port.
    /// Falls back to the direct answer when no filter uses fewer ports.
    /// A single port can report a constant, not its own recurrence.
    pub fn filters(&self, port: usize) -> Result<&[Relation], Error> {
        filters(&self.relations, &self.shorter, port)
    }

    /// The distinct factors of the laws of the stretches covering `tick`, each
    /// with the ports that have it, in ascending order.
    pub fn parts(&self, tick: usize) -> Vec<(Vec<i128>, Vec<usize>)> {
        let mut found: Vec<(Vec<i128>, Vec<usize>)> = Vec::new();
        for (port, stretches) in self.stretches.iter().enumerate() {
            let covering = stretches.iter().find(|s| (s.start..s.end).contains(&tick));
            for part in covering.into_iter().flat_map(|s| &s.parts) {
                match found.iter_mut().find(|(f, _)| *f == part.factor) {
                    Some((_, ports)) => ports.push(port),
                    None => found.push((part.factor.clone(), vec![port])),
                }
            }
        }
        found.sort();
        found
    }
}

/// Read equally long ports sampled on one clock.
pub fn read(ports: &[&[i64]], limits: Limits) -> Result<Reading, Error> {
    let Some(first) = ports.first() else {
        return Err(Error::Shape);
    };
    if !(1..=MAX_DEGREE).contains(&limits.order) || ports.iter().any(|p| p.len() != first.len()) {
        return Err(Error::Shape);
    }
    let (stretches, refused): (Vec<_>, Vec<_>) = ports
        .iter()
        .map(|p| stretches(p, limits.order, limits.readmit))
        .unzip();
    let breaks = breaks(&stretches, limits.delay);
    let mut advice = Vec::new();
    for (port, (samples, found)) in ports.iter().zip(&stretches).enumerate() {
        if found.is_empty() {
            advice.extend(advise(port, samples, limits));
        }
    }
    let undecided = breaks.iter().enumerate();
    let undecided =
        undecided.filter(|(_, b)| b.sources == Sources::Undecided && b.ports.len() == 1);
    for (change, b) in undecided {
        // A port that saw the change has a stretch starting at the break.
        advice.extend(b.ports.iter().map(|&port| Advice::AnotherPort {
            port,
            change,
            stretch: stretches[port].partition_point(|s| s.start < b.at),
        }));
    }
    let (relations, shorter) = relate(ports, limits.delay);
    let edges = edges::collect(ports, &stretches, &refused, &relations, limits.order);
    let returns = if limits.readmit {
        stretches.iter().map(|s| returns(s, limits.order)).collect()
    } else {
        vec![Vec::new(); ports.len()]
    };
    Ok(Reading {
        relations,
        shorter,
        length: first.len(),
        delay: limits.delay,
        stretches,
        refused: refused.iter().map(Vec::len).collect(),
        edges,
        returns,
        breaks,
        advice,
    })
}

fn gcd(a: i128, b: i128) -> Result<i128, Error> {
    i128::try_from(gcd_counted(a.unsigned_abs(), b.unsigned_abs(), &mut 0))
        .map_err(|_| Error::Refused)
}

fn lcm(a: i128, b: i128) -> Result<i128, Error> {
    a.checked_div(gcd(a, b)?)
        .and_then(|a| a.checked_mul(b))
        .and_then(i128::checked_abs)
        .ok_or(Error::Refused)
}

/// Gauss–Jordan elimination keeping each row primitive with a positive pivot.
/// Returns the nonzero rows in reduced echelon form.
fn reduced(mut rows: Vec<Vec<i128>>) -> Result<Vec<Vec<i128>>, Error> {
    let width = rows.first().map_or(0, Vec::len);
    let mut rank = 0;
    for c in 0..width {
        let Some(p) = (rank..rows.len()).find(|&i| rows[i][c] != 0) else {
            continue;
        };
        rows.swap(rank, p);
        primitive(&mut rows[rank])?;
        let pivot = rows[rank].clone();
        for (i, row) in rows.iter_mut().enumerate() {
            if i == rank || row[c] == 0 {
                continue;
            }
            let lead = row[c];
            for (x, &y) in row.iter_mut().zip(&pivot) {
                *x = x
                    .checked_mul(pivot[c])
                    .zip(lead.checked_mul(y))
                    .and_then(|(u, v)| u.checked_sub(v))
                    .ok_or(Error::Refused)?;
            }
            primitive(row)?;
        }
        rank += 1;
    }
    rows.truncate(rank);
    Ok(rows)
}

/// Divide a row by its content, signed so its first nonzero entry is positive.
fn primitive(row: &mut [i128]) -> Result<(), Error> {
    let Some(&lead) = row.iter().find(|&&x| x != 0) else {
        return Ok(());
    };
    let common = row
        .iter()
        .fold(0, |g, &x| gcd_counted(g, x.unsigned_abs(), &mut 0));
    let common = i128::try_from(common).map_err(|_| Error::Refused)?;
    let common = if lead < 0 { -common } else { common };
    for x in row {
        *x = x.checked_div(common).ok_or(Error::Refused)?;
    }
    Ok(())
}

/// Rank of the first `columns` columns by fraction-free elimination with
/// column skipping. Every entry stays a minor of the input, so each division
/// is exact. Rows from the rank onward are zero in those columns, and their
/// remaining columns hold the combinations that cancelled them.
fn echelon(rows: &mut [Vec<i128>], columns: usize) -> Result<usize, Error> {
    let (mut rank, mut previous) = (0, 1_i128);
    for c in 0..columns {
        if rank == rows.len() {
            break;
        }
        let Some(p) = (rank..rows.len()).find(|&i| rows[i][c] != 0) else {
            continue;
        };
        rows.swap(rank, p);
        let (top, rest) = rows.split_at_mut(rank + 1);
        let pivot = &top[rank];
        for row in rest {
            let lead = row[c];
            for (x, &y) in row[c..].iter_mut().zip(&pivot[c..]) {
                *x = x
                    .checked_mul(pivot[c])
                    .zip(lead.checked_mul(y))
                    .and_then(|(u, v)| u.checked_sub(v))
                    .and_then(|v| v.checked_div(previous))
                    .ok_or(Error::Refused)?;
            }
        }
        previous = pivot[c];
        rank += 1;
    }
    Ok(rank)
}

/// A prime for ranks that never exceed the rank over the rationals.
const PRIME: u128 = (1 << 61) - 1;

fn power_mod(mut base: u128, mut exponent: u128) -> u128 {
    let mut out = 1;
    while exponent > 0 {
        if exponent & 1 == 1 {
            out = out * base % PRIME;
        }
        base = base * base % PRIME;
        exponent >>= 1;
    }
    out
}

fn residue(y: i64) -> u128 {
    i128::from(y).rem_euclid(PRIME as i128) as u128
}

/// First ticks increasing rank modulo `2^61 - 1` through full rank, including
/// a constant alongside the aligned ports. They prove rational independence,
/// but an earlier rational witness can disappear modulo the prime. `None`
/// is inconclusive. Pass equal-length slices trimmed to the desired overlap.
///
/// ```
/// use morph::experimental::ports::independent_ticks;
/// let a = [1, 2, 3, 4, 5];
/// let b = [2, 4, 6, 7, 9];
/// assert_eq!(independent_ticks(&[&a, &b]), Ok(Some(vec![0, 1, 3])));
/// let prime = (1_i64 << 61) - 1;
/// assert_eq!(independent_ticks(&[&[0, prime, 1]]), Ok(Some(vec![0, 2])));
/// ```
pub fn independent_ticks(aligned: &[&[i64]]) -> Result<Option<Vec<usize>>, Error> {
    let width = aligned.first().ok_or(Error::Shape)?.len();
    if aligned.iter().any(|p| p.len() != width) {
        return Err(Error::Shape);
    }
    if width <= aligned.len() {
        return Ok(None);
    }
    let mut basis = Basis::new(aligned.len());
    let proved = basis.scan(width, |j, t| aligned[j][t]);
    Ok(proved.then_some(basis.ticks))
}

// Scratch reused across all subsets and offsets of the same size. Pivot
// rows are indexed by leading column, not by the order they arrived in.
struct Basis {
    pivots: Vec<u128>,
    row: Vec<u128>,
    ticks: Vec<usize>,
    /// Whether a constant column leads every row.
    affine: bool,
}

impl Basis {
    /// The ports' columns after a constant one.
    fn new(ports: usize) -> Self {
        Self::with(ports + 1, true)
    }

    /// The columns alone, for changes, which carry no level.
    fn homogeneous(columns: usize) -> Self {
        Self::with(columns, false)
    }

    fn with(n: usize, affine: bool) -> Self {
        Self {
            pivots: vec![0; n * n],
            row: vec![0; n],
            ticks: Vec::with_capacity(n),
            affine,
        }
    }

    fn scan(&mut self, width: usize, sample: impl Fn(usize, usize) -> i64) -> bool {
        self.residues(width, |j, t| residue(sample(j, t)))
    }

    /// Whether some rows, as many as columns, are independent modulo the
    /// prime; `ticks` names them.
    fn residues(&mut self, width: usize, sample: impl Fn(usize, usize) -> u128) -> bool {
        let n = self.row.len();
        let free = usize::from(self.affine);
        self.ticks.clear();
        self.pivots.fill(0);
        for t in 0..width {
            if self.affine {
                self.row[0] = 1;
            }
            for (j, value) in self.row[free..].iter_mut().enumerate() {
                *value = sample(j, t);
            }
            for (c, pivot) in self.pivots.chunks_exact_mut(n).enumerate() {
                let lead = self.row[c];
                if lead == 0 {
                    continue;
                }
                if pivot[c] == 0 {
                    pivot[c..].copy_from_slice(&self.row[c..]);
                    self.ticks.push(t);
                    if self.ticks.len() == n {
                        return true;
                    }
                    break;
                }
                // Eliminate without inversion. Two products fit in 123 bits;
                // the cancelled prefix is never read again on this tick.
                for (x, &y) in self.row[c + 1..].iter_mut().zip(&pivot[c + 1..]) {
                    *x = (*x * pivot[c] + PRIME * PRIME - lead * y) % PRIME;
                }
            }
        }
        false
    }
}

/// Advance to the next ascending choice of `subset.len()` ports out of `n`.
fn next_subset(subset: &mut [usize], n: usize) -> bool {
    let k = subset.len();
    let Some(i) = (0..k).rev().find(|&i| subset[i] < n - k + i) else {
        return false;
    };
    let start = subset[i] + 1;
    for (x, value) in subset[i..].iter_mut().zip(start..) {
        *x = value;
    }
    true
}

/// Advance the offset counter, keeping the minimum offset zero. If no
/// higher digit is zero, skip straight to the next carry.
fn next_offsets(offsets: &mut [usize], delay: usize) -> bool {
    let carry = usize::from(!offsets[1..].contains(&0));
    let Some(i) = (carry..offsets.len()).find(|&i| offsets[i] < delay) else {
        return false;
    };
    offsets[i] += 1;
    offsets[..i].fill(0);
    true
}

type Links = Vec<Result<Vec<Relation>, Error>>;

fn filters<'a>(
    direct: &'a Links,
    shorter: &'a Links,
    port: usize,
) -> Result<&'a [Relation], Error> {
    let shorter = shorter[port].as_deref().map_err(|&e| e)?;
    if shorter.is_empty() {
        direct[port].as_deref().map_err(|&e| e)
    } else {
        Ok(shorter)
    }
}

fn undecided<T>(links: &Result<Vec<T>, Error>) -> bool {
    matches!(links, Ok(list) if list.is_empty())
}

// Independence survives discarding columns and restoring any extra ticks
// of a smaller support. The converse fails.
fn all_independent(ports: &[&[i64]], delay: usize) -> bool {
    let width = ports[0].len() - delay;
    let stride = delay + 1;
    if ports.len() > width.saturating_sub(1) / stride {
        return false;
    }
    Basis::new(ports.len() * stride).scan(width, |i, t| ports[i / stride][i % stride + t])
}

fn relate(ports: &[&[i64]], delay: usize) -> (Links, Links) {
    let n = ports.len();
    let length = ports[0].len();
    let delay = delay.min(length.saturating_sub(4));
    let mut direct = vec![Ok(Vec::new()); n];
    let mut shorter = vec![Ok(Vec::new()); n];
    if delay != 0 && n > 1 && all_independent(ports, delay) {
        return (direct, shorter);
    }
    // Direct links win ties on port count. Keep looking for them even
    // after a filter on fewer ports has won the broader comparison.
    for k in 1..=n.min(length.saturating_sub(2)) {
        let delay = if k == 1 { 0 } else { delay.min(length - k - 2) };
        let mut open: Vec<_> = direct.iter().map(undecided).collect();
        if !open.contains(&true) {
            break;
        }
        let mut subset: Vec<usize> = (0..k).collect();
        let mut basis = Basis::new(k);
        let mut offsets = vec![0; k];
        loop {
            if subset.iter().any(|&j| open[j]) {
                offsets.fill(0);
                loop {
                    let width = length - offsets.iter().max().unwrap();
                    let result = minimal(ports, &subset, &offsets, width, &mut basis);
                    record(&mut direct, &open, &subset, result);
                    if !next_offsets(&mut offsets, delay) {
                        break;
                    }
                }
            }
            if !next_subset(&mut subset, n) {
                break;
            }
        }
        if delay == 0 {
            continue;
        }
        for terms in k + 1..=(k * (delay + 1)).min(length - 2) {
            // Freeze eligibility across this entire size to retain ties.
            for (j, slot) in open.iter_mut().enumerate() {
                *slot = undecided(&direct[j]) && undecided(&shorter[j]);
            }
            let stride = 1 + delay.min(length - terms - 2);
            if terms > k * stride || !open.contains(&true) {
                break;
            }
            filters_at_size(ports, &open, &mut shorter, k, terms, stride);
        }
    }
    for list in direct.iter_mut().chain(&mut shorter).flatten() {
        list.sort();
    }
    (direct, shorter)
}

fn record<T: Clone>(
    links: &mut [Result<Vec<T>, Error>],
    open: &[bool],
    subset: &[usize],
    result: Result<Option<T>, Error>,
) {
    for &j in subset.iter().filter(|&&j| open[j]) {
        match &result {
            Ok(Some(relation)) => {
                if let Ok(list) = &mut links[j] {
                    list.push(relation.clone());
                }
            }
            Err(error) => links[j] = Err(*error),
            Ok(None) => return,
        }
    }
}

// Choose distinct taps from k blocks of `stride` successive offsets.
// No block may be skipped; at least one tap must anchor the start.
fn filters_at_size(
    ports: &[&[i64]],
    open: &[bool],
    links: &mut Links,
    k: usize,
    terms: usize,
    stride: usize,
) {
    let mut subset: Vec<_> = (0..k).collect();
    let mut taps: Vec<_> = (0..terms).collect();
    let mut indices = vec![0; terms];
    let mut offsets = vec![0; terms];
    let mut basis = Basis::new(terms);
    loop {
        if subset.iter().any(|&j| open[j]) {
            for (i, tap) in taps.iter_mut().enumerate() {
                *tap = i;
            }
            loop {
                for (i, &tap) in taps.iter().enumerate() {
                    indices[i] = subset[tap / stride];
                    offsets[i] = tap % stride;
                }
                if offsets.contains(&0) && indices.chunk_by(|a, b| a == b).count() == k {
                    let width = ports[0].len() - offsets.iter().max().unwrap();
                    let result = minimal(ports, &indices, &offsets, width, &mut basis);
                    record(links, open, &subset, result);
                }
                if !next_subset(&mut taps, k * stride) {
                    break;
                }
            }
        }
        if !next_subset(&mut subset, ports.len()) {
            break;
        }
    }
}

/// The one relation among these ports at these offsets and the level, when
/// they are dependent and every port takes part.
fn minimal(
    ports: &[&[i64]],
    subset: &[usize],
    offsets: &[usize],
    width: usize,
    basis: &mut Basis,
) -> Result<Option<Relation>, Error> {
    let k = subset.len();
    let samples = |i: usize| &ports[subset[i]][offsets[i]..offsets[i] + width];
    if basis.scan(width, |i, t| samples(i)[t]) {
        return Ok(None);
    }
    // Pivoting the constant first replaces each row x by x - x[0].
    // Keep -x[0] in its level column so the same row operations recover
    // the constant, without a separate dot product after elimination.
    let mut rows = Vec::with_capacity(k + 1);
    for _ in 0..k {
        rows.push(vec![0_i128; width + k + 1]);
    }
    let mut solve = |centered: bool| {
        for (i, row) in rows.iter_mut().enumerate() {
            let input = samples(i);
            let origin = if centered { i128::from(input[0]) } else { 0 };
            for (x, &y) in row.iter_mut().zip(input) {
                *x = i128::from(y) - origin;
            }
            row[width..].fill(0);
            row[width + i] = 1;
            row[width + k] = -origin;
        }
        // Order pivots by samples, never labels. The identity columns
        // travel with each row, so the weights stay in caller order.
        rows.sort_unstable_by(|a, b| {
            let key = |&x: &i128| (x.unsigned_abs(), x);
            a[..width]
                .iter()
                .map(key)
                .cmp(b[..width].iter().map(key))
                .then_with(|| a[width + k].cmp(&b[width + k]))
        });
        if !centered {
            let mut level = vec![0; width + k + 1];
            level[..width].fill(1);
            level[width + k] = 1;
            rows.push(level);
        }
        echelon(&mut rows, width)
    };
    // Opposite extremes can have a larger difference than either input.
    let rank = match solve(true) {
        Err(Error::Refused) => solve(false)?,
        result => result?,
    };
    // Two or more independent relations would leave one without some port,
    // and that one belongs to a smaller choice.
    if rank + 1 != rows.len() {
        return Ok(None);
    }
    let weights = &mut rows[rank][width..];
    if weights[..k].contains(&0) {
        return Ok(None);
    }
    primitive(weights)?;
    // Renumbering may flip the primitive relation's sign. Both orientations
    // must fit, including the level.
    if weights.contains(&i128::MIN) {
        return Err(Error::Refused);
    }
    let terms = subset
        .iter()
        .zip(offsets)
        .zip(weights.iter())
        .map(|((&port, &offset), &coefficient)| Term {
            port,
            offset,
            coefficient,
        })
        .collect();
    Ok(Some(Relation {
        terms,
        level: weights[k],
    }))
}

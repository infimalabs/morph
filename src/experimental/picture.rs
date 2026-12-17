//! Lay out one indexed point at a time.
//!
//! Start with an index `i`; return a position and a local measure factor.
//! A picture applies four operations in this order:
//!
//! 1. A [`Source`] maps `i` to one to three normalized inputs in `[0, 1]`.
//!    A [`Cover`] uses [`cover::golden`] or [`cover::plastic`]; another
//!    picture or a caller can supply inputs too. The last input is order.
//! 2. [`Chain::carry`] transforms every input except the last.
//! 3. [`Warp::fraction`] adjusts the first carried angle, leaving zero fixed.
//!    With one input, neither operation changes it: it is order.
//! 4. A [`Layout`] places the resulting inputs on a chart or at a
//!    specified progress along a route.
//!
//! [`Picture::new`] checks the source width and prepares the layout once.
//! [`Picture::lay`] gives the result of the separate calls with the same
//! layout preparation, or a [`Refusal`] identifying the rejection.
//! The factor is the layout's signed local [`stretch`](Form::stretch) on
//! length, area or volume. It excludes changes made by the source, chain or warp.
//!
//! The chain and the warp move shares; the layout holds them and moves the
//! space. All three act on every frame, each by its own amount, and none
//! is a step the caller lines up. [`Layout::Together`] is the motion with
//! no stops: the legs of the route overlap and no chart between is
//! reached. [`Layout::Along`] rests on each chart of the route in turn.
//!
//! A picture is a source too: its dots' shares as its chain and warp have
//! moved them. A picture whose source is another moves those shares further
//! and lays them out afresh. To keep those shares and continue from the
//! picture's *current shape*, use [`Picture::toward`]: even halfway
//! through a bend, the next motion starts exactly where each dot is.
//!
//! ```
//! use morph::cut::Chain;
//! use morph::experimental::arc::Warp;
//! use morph::experimental::bend::Chart;
//! use morph::experimental::picture::{Layout, Picture};
//! use morph::{cover, LogScale};
//!
//! let chain = Chain::new([(LogScale::from_factor(2.0).unwrap(), false)], 0.5).unwrap();
//! let warp = Warp::new(0.25, 0.0).unwrap();
//! let route = Chart::Disk.route(Chart::Sphere);
//! let picture =
//!     Picture::even(1000, chain.clone(), warp, Layout::Together(route, 0.5)).unwrap();
//!
//! // Read index 7, carry and warp its angle, then place it with its order.
//! let [turn, order] = cover::golden(7, 1000);
//! let moved = warp.fraction(chain.carry(turn).unwrap()).unwrap();
//! let form = route.together(0.5).unwrap().prepare().unwrap();
//! assert_eq!(Ok(form.lay(&[moved, order]).unwrap()), picture.lay(7));
//! ```

use crate::cover;
use crate::cut::Chain;
use crate::experimental::arc::Warp;
use crate::experimental::bend::{Chart, Form, Prepared, Route};

/// Which operation refused to build the frame or place the point.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal {
    /// The source supplies zero or more than three inputs, or too few for
    /// the layout. This checks the whole route, even at progress zero,
    /// before checking progress itself.
    Shares,
    /// [`Chain::carry`] rejected a non-normalized input, or a run that moves
    /// an interior input has no finite positive scale in binary64.
    Carry,
    /// [`Warp::fraction`] rounded a positive partial arc to zero or the
    /// whole circle. A zero input bypasses the warp.
    Warp,
    /// The layout rejected progress outside `[0, 1]`, an out-of-range input
    /// it checks (for example an order above 1), or invalid geometry such
    /// as a cap wider than its sphere or a shell deeper than its centre.
    Bend,
}

/// Maps a point index to normalized inputs.
pub trait Source {
    /// Number of inputs, from one to three. The last is the point's order;
    /// neither the chain nor the warp changes it.
    fn deals(&self) -> usize;

    /// Inputs in `[0, 1]` for index `dot`, in the first [`Source::deals`] places.
    fn shares(&self, dot: u64) -> Result<[f64; 3], Refusal>;
}

impl<S: Source + ?Sized> Source for &S {
    fn deals(&self) -> usize {
        (**self).deals()
    }

    #[inline]
    fn shares(&self, dot: u64) -> Result<[f64; 3], Refusal> {
        (**self).shares(dot)
    }
}

/// An even covering of this many dots.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cover {
    /// [`cover::golden`]: a golden turn, then the order.
    Two(u64),
    /// [`cover::plastic`]: the plastic pair, then the order.
    Three(u64),
}

impl Source for Cover {
    fn deals(&self) -> usize {
        match self {
            Self::Two(_) => 2,
            Self::Three(_) => 3,
        }
    }

    #[inline]
    fn shares(&self, dot: u64) -> Result<[f64; 3], Refusal> {
        Ok(match *self {
            Self::Two(count) => {
                let [turn, order] = cover::golden(dot, count);
                [turn, order, 0.0]
            }
            Self::Three(count) => cover::plastic(dot, count),
        })
    }
}

/// Where a picture lays its shares out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Layout {
    /// At rest on a chart: [`Chart::place`].
    On(Chart),
    /// At this progress along a route with its legs run together, each
    /// starting before the one ahead of it stops: [`Route::together`], laid
    /// as [`Form::prepare`] lays it.
    Together(Route, f64),
    /// At this progress along a route, its legs run in turn and each chart
    /// between reached: [`Route::place`].
    Along(Route, f64),
}

impl Layout {
    /// How many shares the source must deal: the chart's, or the most any
    /// chart on the route lays out.
    #[must_use]
    pub fn reads(&self) -> usize {
        match self {
            Self::On(chart) => chart.reads(),
            Self::Together(route, _) | Self::Along(route, _) => route.reads(),
        }
    }

    /// Check the whole route's source width before reading its current form,
    /// input range and seed policy.
    fn frame(&self, deals: usize) -> Result<(Form, usize, bool), Refusal> {
        if self.reads() > deals {
            return Err(Refusal::Shares);
        }
        let chart = match *self {
            Self::On(chart) => chart,
            Self::Together(route, progress) => {
                return Ok((route.together(progress).ok_or(Refusal::Bend)?, 0, true));
            }
            Self::Along(route, progress) => match route.at(progress) {
                Some((index, amount)) => {
                    let bend = route.legs()[index].bend;
                    let form = Form::of(bend.ends()[0]).bent(bend, amount);
                    return Ok((form, bend.reads(), false));
                }
                None if (0.0..=1.0).contains(&progress) => route.from(),
                None => return Err(Refusal::Bend),
            },
        };
        Ok((Form::of(chart), chart.reads(), false))
    }
}

/// A source, a chain, a warp and a layout fixed for laying many dots.
#[derive(Clone, Debug)]
pub struct Picture<S = Cover> {
    source: S,
    // Shares each dot has before its order.
    carried: usize,
    chain: Chain,
    warp: Warp,
    // Shares the layout wants on [0, 1] before it places any.
    checked: usize,
    laid: Prepared,
}

impl Picture {
    /// The picture of `count` dots dealt by the covering that is even on
    /// what `layout` reads: [`Cover::Three`] for three shares, else
    /// [`Cover::Two`].
    pub fn even(count: u64, chain: Chain, warp: Warp, layout: Layout) -> Result<Self, Refusal> {
        let cover = if layout.reads() >= 3 {
            Cover::Three(count)
        } else {
            Cover::Two(count)
        };
        Self::new(cover, chain, warp, layout)
    }
}

impl<S: Source> Picture<S> {
    /// Prepare a frame. Check the source width for the whole layout first
    /// ([`Refusal::Shares`]), then check progress and prepare the geometry
    /// ([`Refusal::Bend`]).
    pub fn new(source: S, chain: Chain, warp: Warp, layout: Layout) -> Result<Self, Refusal> {
        let deals = source.deals();
        if !(1..=3).contains(&deals) {
            return Err(Refusal::Shares);
        }
        let (form, checked, seeded) = layout.frame(deals)?;
        Ok(Self {
            source,
            carried: deals - 1,
            chain,
            warp,
            checked,
            laid: form.geometry(seeded).ok_or(Refusal::Bend)?,
        })
    }

    /// Continue from this frame toward `target`, keeping the source,
    /// transport and warp. Each bend amount moves linearly from its
    /// current value to the target's, without a stop on a chart. At 0
    /// this lays the original frame bit for bit; at 1 it lays the target.
    /// Between a square or cube and a bowl, sphere or ball the frames do
    /// not approach the square or cube's as progress nears that end: see
    /// the note on a vanishing fan in [`bend`](super::bend).
    /// The target must fit the source, even at 0. As with a route run
    /// together, the intermediate form must admit the requested bends.
    pub fn toward(mut self, target: Layout, progress: f64) -> Result<Self, Refusal> {
        let (form, checked, seeded) = target.frame(self.deals())?;
        if !(0.0..=1.0).contains(&progress) {
            return Err(Refusal::Bend);
        }
        if progress == 1.0 {
            self.laid = form.geometry(seeded).ok_or(Refusal::Bend)?;
            self.checked = checked;
        } else if progress > 0.0 {
            self.laid = self.laid.toward(form, progress).ok_or(Refusal::Bend)?;
            // Prepared::lay checks the shares this intermediate form reads.
            self.checked = 0;
        }
        Ok(self)
    }

    /// How many shares each dot has.
    #[must_use]
    pub const fn deals(&self) -> usize {
        self.carried + 1
    }

    /// Inputs for index `dot` as the layout receives them, in the first
    /// [`Picture::deals`] places. Carry all but order, then warp the first
    /// carried input if it is positive. Order stays as supplied.
    #[inline]
    pub fn shares(&self, dot: u64) -> Result<[f64; 3], Refusal> {
        let mut shares = self.source.shares(dot)?;
        let carried = &mut shares[..self.carried];
        for share in &mut *carried {
            *share = self.chain.carry(*share).ok_or(Refusal::Carry)?;
        }
        if let Some(first) = carried.first_mut()
            && *first > 0.0
        {
            *first = self.warp.fraction(*first).ok_or(Refusal::Warp)?;
        }
        Ok(shares)
    }

    /// Position and signed local [`Form::stretch`]: a factor on the layout's
    /// length, area or volume, not on the transformation of the source inputs.
    #[inline]
    pub fn lay(&self, dot: u64) -> Result<([f64; 3], f64), Refusal> {
        let shares = self.shares(dot)?;
        let dealt = &shares[..=self.carried];
        if !dealt[..self.checked]
            .iter()
            .all(|share| (0.0..=1.0).contains(share))
        {
            return Err(Refusal::Bend);
        }
        self.laid.lay(dealt).ok_or(Refusal::Bend)
    }
}

impl<S: Source> Source for Picture<S> {
    fn deals(&self) -> usize {
        self.deals()
    }

    #[inline]
    fn shares(&self, dot: u64) -> Result<[f64; 3], Refusal> {
        self.shares(dot)
    }
}

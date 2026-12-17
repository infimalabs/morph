impl Chart {
    /// Every chart, lower dimensions first within each family.
    pub const ALL: [Self; 11] = [
        Self::Line,
        Self::Circle,
        Self::Square,
        Self::Cylinder,
        Self::Torus,
        Self::Disk,
        Self::Bowl,
        Self::Sphere,
        Self::Cube,
        Self::Ball,
        Self::Shadow,
    ];

    /// Number of coordinates used by [`Self::place`], starting at the front
    /// of the supplied slice. Extra coordinates do not affect the point.
    ///
    /// For example, [`crate::cover::powers`] for a cubic gives two turns
    /// followed by the arrival rank as a fraction. A disk reads the first
    /// turn as angle and the second as enclosed area fraction. To use the
    /// rank for area instead, pass `[first_turn, rank]` explicitly.
    #[must_use]
    pub const fn reads(self) -> usize {
        match self {
            Self::Line | Self::Circle => 1,
            Self::Square
            | Self::Cylinder
            | Self::Torus
            | Self::Disk
            | Self::Bowl
            | Self::Sphere => 2,
            Self::Cube | Self::Ball | Self::Shadow => 3,
        }
    }

    /// Where the point with `shares` sits on this chart. Only the first
    /// [`Self::reads`] shares must be present and in `[0, 1]`.
    #[must_use]
    pub fn place(self, shares: &[f64]) -> Option<[f64; 3]> {
        Form::of(self).place(shares)
    }

    /// The shortest chain of bends from this chart to `to`, found breadth
    /// first out of `to` over [`Bend::ALL`], whose order settles ties.
    #[must_use]
    pub fn route(self, to: Self) -> Route {
        // Breadth first out of `to`: `toward[c]` is the leg chart c takes.
        let mut toward = [None; Self::ALL.len()];
        let mut queue = [to; Self::ALL.len()];
        let (mut head, mut tail) = (0, 1);
        while head < tail {
            let near = queue[head];
            head += 1;
            for bend in Bend::ALL {
                let [first, second] = bend.ends();
                let (far, back) = if second == near {
                    (first, false)
                } else if first == near {
                    (second, true)
                } else {
                    continue;
                };
                if far != to && toward[far as usize].is_none() {
                    toward[far as usize] = Some(Leg { bend, back });
                    queue[tail] = far;
                    tail += 1;
                }
            }
        }
        let mut route = Route {
            from: self,
            legs: [Leg {
                bend: Bend::Roll,
                back: false,
            }; 8],
            len: 0,
        };
        let mut chart = self;
        while let Some(leg) = toward[chart as usize] {
            route.legs[route.len] = leg;
            route.len += 1;
            chart = leg.ends()[1];
        }
        route
    }
}

/// One step of a [`Route`]: a bend run from its first chart to its second,
/// or back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Leg {
    /// The bend this leg runs.
    pub bend: Bend,
    /// Whether it runs from the bend's second chart back to its first.
    pub back: bool,
}

impl Leg {
    /// The charts this leg leaves and reaches.
    #[must_use]
    pub const fn ends(self) -> [Chart; 2] {
        let [first, second] = self.bend.ends();
        if self.back {
            [second, first]
        } else {
            [first, second]
        }
    }
}

/// The shortest chain of bends from one chart to another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Route {
    from: Chart,
    legs: [Leg; 8],
    len: usize,
}

impl Route {
    /// The chart this route leaves.
    #[must_use]
    pub const fn from(&self) -> Chart {
        self.from
    }

    /// The legs in order; none when the route stays on its chart.
    #[must_use]
    pub fn legs(&self) -> &[Leg] {
        &self.legs[..self.len]
    }

    /// How many shares the route reads: the most any chart on it lays out.
    #[must_use]
    pub fn reads(&self) -> usize {
        self.legs()
            .iter()
            .map(|leg| leg.bend.reads())
            .fold(self.from.reads(), usize::max)
    }

    /// The leg running at `progress` on `[0, 1]` and its bend's amount
    /// there. Each leg takes an equal part of the progress, which is a
    /// convention: the bends say where points go, not how fast. `None` off
    /// `[0, 1]` or with no legs.
    #[must_use]
    pub fn at(&self, progress: f64) -> Option<(usize, f64)> {
        if !(0.0..=1.0).contains(&progress) || self.len == 0 {
            return None;
        }
        let scaled = progress * self.len as f64;
        let index = (scaled as usize).min(self.len - 1);
        let along = scaled - index as f64;
        let amount = if self.legs[index].back {
            1.0 - along
        } else {
            along
        };
        Some((index, amount))
    }

    /// Where the point with `shares` sits at `progress` along the route.
    /// Fewer shares than [`Route::reads`] are refused for the whole route,
    /// not only on the leg that would need them.
    #[must_use]
    pub fn place(&self, shares: &[f64], progress: f64) -> Option<[f64; 3]> {
        if shares.len() < self.reads() {
            return None;
        }
        match self.at(progress) {
            Some((index, amount)) => self.legs[index].bend.place(shares, amount),
            None if (0.0..=1.0).contains(&progress) => self.from.place(shares),
            None => None,
        }
    }

    /// The chart this route reaches.
    #[must_use]
    pub fn to(&self) -> Chart {
        self.legs().last().map_or(self.from, |leg| leg.ends()[1])
    }

    /// Between the square, disk, bowl, sphere, cube and ball, interpolate
    /// the fan, cap/fan, slab and fill together. At the square or cube,
    /// where fan is zero, use zero for the limiting ratio. The squared
    /// half-angle sine of the inner rim is `(1 − fan)² (cap/fan)² / (4π)`,
    /// so leaving either chart requires cap/fan → 0. The coordinate follows from this limit;
    /// linear progress in it is a convention, not a shortest-path theorem.
    /// Elsewhere each leg starts once its predecessor has run 3/8 of
    /// its way, to avoid folds. A single bend runs as itself. A
    /// projected leg among others changes the fill and shadow amounts
    /// linearly, not the dimension of an already complete ball. `None` off
    /// `[0, 1]`.
    #[must_use]
    pub fn together(&self, progress: f64) -> Option<Form> {
        let amounts = self.together_amounts(progress)?;
        Some(
            self.legs()
                .iter()
                .zip(amounts)
                .fold(Form::of(self.from), |form, (leg, amount)| {
                    if leg.bend == Bend::Project && self.len > 1 {
                        form.bent(Bend::Fill, amount).bent(Bend::Shadow, amount)
                    } else {
                        form.bent(leg.bend, amount)
                    }
                }),
        )
    }

    /// Each leg's bend amount at `progress` with the legs run together, in
    /// order of the legs: from 0 to 1 as the leg runs, from 1 to 0 on a
    /// leg run back. `None` off `[0, 1]`.
    pub fn together_amounts(&self, progress: f64) -> Option<impl Iterator<Item = f64> + '_> {
        (0.0..=1.0).contains(&progress).then(|| {
            let offset = self.leg_offset();
            let span = self.span(offset);
            let fan = if offset == 0.0 {
                self.legs().iter().find(|leg| leg.bend == Bend::Fan)
            } else {
                None
            };
            let fan = fan.map_or(1.0, |leg| if leg.back { 1.0 - progress } else { progress });
            self.legs().iter().enumerate().map(move |(index, leg)| {
                let run = progress
                    .mul_add(span, -(index as f64) * offset)
                    .clamp(0.0, 1.0);
                let amount = if leg.back { 1.0 - run } else { run };
                if matches!(leg.bend, Bend::Cup | Bend::Cap) {
                    fan * amount
                } else {
                    amount
                }
            })
        })
    }

    fn leg_offset(&self) -> f64 {
        if self.legs().iter().all(|leg| {
            matches!(
                leg.bend,
                Bend::Fan | Bend::Cup | Bend::Close | Bend::Cap | Bend::Slab | Bend::Fill
            )
        }) {
            0.0
        } else {
            STAGGER
        }
    }

    fn span(&self, offset: f64) -> f64 {
        (self.len.max(1) - 1) as f64 * offset + 1.0
    }

    /// Each progress where a leg run together starts or stops, in order of
    /// the legs.
    pub(crate) fn turns(&self) -> impl Iterator<Item = f64> {
        let offset = self.leg_offset();
        let span = self.span(offset);
        let windows = if offset == 0.0 {
            self.len.min(1)
        } else {
            self.len
        };
        (0..windows).flat_map(move |index| {
            let start = index as f64 * offset;
            [start / span, (start + 1.0) / span]
        })
    }

    /// The form at `progress` with the legs run in turn, which
    /// [`Route::place`] lays out. `None` off `[0, 1]`.
    fn in_turn(&self, progress: f64) -> Option<Form> {
        match self.at(progress) {
            Some((index, amount)) => {
                let bend = self.legs[index].bend;
                Some(Form::of(bend.ends()[0]).bent(bend, amount))
            }
            None => (0.0..=1.0).contains(&progress).then(|| Form::of(self.from)),
        }
    }

    /// Where this route leans most with its legs run in turn, as
    /// [`Route::place`] lays them: see [`Lean`].
    #[must_use]
    pub fn lean_in_turn(&self) -> Lean {
        self.lean(|progress| self.in_turn(progress))
    }

    /// Where this route leans most with its legs run together, as
    /// [`Route::together`] lays them: see [`Lean`].
    #[must_use]
    pub fn lean_together(&self) -> Lean {
        self.lean(|progress| self.together(progress))
    }

    fn lean(&self, frame: impl Fn(f64) -> Option<Form>) -> Lean {
        let (low, high) = (PINCH_STEP, 1.0 - PINCH_STEP);
        let levels = [low, 0.125, 0.375, 0.625, 0.875, high];
        let reads = self.reads();
        // `[progress, shares…]`; shares past the route's reads stay at ½.
        let mut least = (f64::INFINITY, [0.0, 0.5, 0.5, 0.5]);
        for k in 0..=LEAN_FRAMES {
            let progress = f64::from(k) / f64::from(LEAN_FRAMES);
            let Some(form) = frame(progress).and_then(|form| form.prepare()) else {
                continue;
            };
            for code in 0..levels.len().pow(reads as u32) {
                let mut x = [progress, 0.5, 0.5, 0.5];
                for (axis, place) in x[1..=reads].iter_mut().enumerate() {
                    *place = levels[code / levels.len().pow(axis as u32) % levels.len()];
                }
                if let Some(crossing) = form.lean(&x[1..])
                    && crossing < least.0
                {
                    least = (crossing, x);
                }
            }
        }
        let crossing_at = |x: [f64; 4]| {
            frame(x[0])
                .and_then(|form| form.geometry(false))
                .and_then(|form| form.lean(&x[1..]))
                .unwrap_or(f64::INFINITY)
        };
        let (mut step, mut spent) = (LEAN_STEP, 0);
        'search: while step >= LEAN_STEP_LEAST {
            let mut moved = false;
            for axis in 0..=reads {
                let (low, high) = if axis == 0 { (0.0, 1.0) } else { (low, high) };
                for sign in [-1.0_f64, 1.0] {
                    if spent == LEAN_READS {
                        break 'search;
                    }
                    spent += 1;
                    let mut x = least.1;
                    x[axis] = sign.mul_add(step, x[axis]).clamp(low, high);
                    let crossing = crossing_at(x);
                    if crossing < least.0 {
                        least = (crossing, x);
                        moved = true;
                    }
                }
            }
            if !moved {
                step /= 2.0;
            }
        }
        let (crossing, [progress, first, second, third]) = least;
        Lean {
            crossing,
            progress,
            shares: [first, second, third],
        }
    }
}

/// Outside the unrolled fan and layer family, this is how far each leg
/// has run when the next starts;
/// the legs overlap by the rest. At 1 the legs run in turn; at 0 they run
/// all at once. Positive local stretch alone does not make 0 safe: an
/// unrolling cylinder can wrap a growing flat fan over itself without
/// changing either signed length factor. The delay of 3/8 is a convention,
/// not a curvature identity. At this delay every multi-leg route's measured
/// least crossing is above 0.86 (see [`Route::lean_together`]).
const STAGGER: f64 = 0.375;

/// Frames [`Route::lean`] reads first, `k / LEAN_FRAMES` of the way.
const LEAN_FRAMES: u32 = 32;
/// The first step of [`Route::lean`]'s compass search.
const LEAN_STEP: f64 = 1.0 / 16.0;
/// The step at which [`Route::lean`]'s compass search stops.
const LEAN_STEP_LEAST: f64 = 1.0 / 1_073_741_824.0;
/// The most readings [`Route::lean`]'s compass search takes.
const LEAN_READS: u32 = 1 << 14;
/// The least a share's step must move a point for [`Route::lean`] to read
/// the share's direction: `2⁻³⁰`, where the `2⁻⁵³` to which a coordinate of
/// a unit chart is rounded turns that direction by less than `10⁻⁶`.
const LEAN_RESOLVED: f64 = 1.0 / 1_073_741_824.0;

/// The least [`crossing`] found over a route's frames and shares, and
/// where: how far a cover laid along the route can lose its spacing to a
/// lean of one share toward another.
///
/// **The search.** Every frame at `k/32` of the route, and in each the
/// shares at `1/8, 3/8, 5/8, 7/8` and a [`PINCH_STEP`] in from either end
/// on every share the route reads; then, from the least of those, a
/// compass search over the progress and those shares, stepping each by
/// `±1/16` while that lowers the crossing and halving the step down to
/// `2⁻³⁰`, for `2¹⁴` readings at most. The shares stay a [`PINCH_STEP`]
/// in from their ends, where [`Prepared::crossing`]'s difference is
/// two-sided; at an end a share's direction can vanish and read 0 where
/// the chart only turns.
///
/// **What it reads.** [`Prepared::crossing`] over the shares whose step
/// moves the point by more than `2⁻³⁰`. A share whose step moves it less
/// is left out, as a share the frame does not read is: the difference
/// cannot tell its direction from rounding. So it is where
/// [`Bend::Project`] is near dimension 1: over most of the third share
/// the ball lies on its sphere to the last bit, the step moves no point,
/// and [`Prepared::crossing`] reads 0 between perpendicular directions.
///
/// The crossing returned is one the route reaches, so the least is at
/// most it; that it is the least is **measured**, not proved: on every
/// route between two charts, both ways, it is below, or within `10⁻⁷` of,
/// the least over every frame at `k/64` and nine shares a side.
///
/// Every chart and every bend crosses squarely, so a route run in turn
/// reads 1 to within the difference's error, under `10⁻⁶` on every route
/// between two charts (**measured**), and a route with no legs reads its
/// chart's crossing. With the motions composed by [`Route::together`],
/// the measured crossing is at least 0.86 on every route.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lean {
    /// The least crossing found.
    pub crossing: f64,
    /// The route's progress at the frame where it was found.
    pub progress: f64,
    /// The shares where it was found; any past the route's reads are ½.
    pub shares: [f64; 3],
}

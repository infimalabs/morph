//! [`SixRegister`] holds an exact mixed scale register. [`PhaseStep`] acts
//! on an ordered bank of these registers. [`FrameStep`] instead transports
//! a marked vector and its inverse-transpose reader together. [`PlasticExchange`]
//! lets two independently moving plastic frames meet without sending a shift.
//! [`BallRead`] describes a coaxial cut on a uniform marked ball. [`wrapped`]
//! fits two plastic clock snapshots or reads a sum count on a single
//! plastic or mixed mark.
//!
#![doc = ::core::include_str!("../../docs/proofs/frame/README.md")]
#![doc = ::core::include_str!("../../docs/proofs/frame/withdrawal.md")]
#![doc = ::core::include_str!("../../docs/proofs/frame/scales.md")]
#![doc = ::core::include_str!("../../docs/proofs/frame/histories.md")]
#![doc = ::core::include_str!("../../docs/proofs/frame/intervals.md")]
#![doc = ::core::include_str!("../../docs/proofs/frame/waveform.md")]
#![doc = ::core::include_str!("../../docs/proofs/frame/laws.md")]
#![doc = ::core::include_str!("../../docs/proofs/frame/patterns.md")]

use crate::ring::{Golden, Plastic};

pub mod lap;
pub mod tag;
pub mod wrapped;

use super::joining::{short_next, short_prev};

// The carried plastic reader and each mixed-register row use (1, ρ, ρ²).
// Carrying the reader divides by ρ; advancing the register multiplies by ρ.
fn power_basis(row: [i64; 3]) -> Plastic {
    Plastic(row.map(i128::from))
}

fn row_trace(row: [i64; 3]) -> i128 {
    power_basis(row).trace().expect("i64 row trace fits i128")
}

fn step_row(row: [i64; 3], step: impl FnOnce(Plastic) -> Option<Plastic>) -> Option<[i64; 3]> {
    narrow(step(power_basis(row))?.0)
}

pub(super) fn narrow([a, b, c]: [i128; 3]) -> Option<[i64; 3]> {
    Some([a.try_into().ok()?, b.try_into().ok()?, c.try_into().ok()?])
}

/// One determinant-one change of frame (FRAME.EXT).
///
/// In the ordered area coordinates `01, 02, 03; 23, 31, 12`, the first
/// triple moves by `T` and the second by its inverse transpose. Their dot
/// product is unchanged, not necessarily their lengths. This is not a
/// [`SixRegister`], whose plastic step moves both rows forward.
///
/// All inputs are signed `i64` coordinates. Each operation returns `None`
/// exactly when an output coordinate would not fit. A pair is returned
/// together or not at all. Keep the chosen steps and undo them in reverse
/// order; changing their order can change the result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameStep {
    /// Oldest-first plastic window: `(a,b,c) → (b,c,a+b)`.
    Plastic,
    /// Golden window with the spare axis reversed: `(a,b,c) → (b,a+b,−c)`.
    PaddedGolden,
}

impl FrameStep {
    /// Move a vector by `T`.
    pub fn vector(self, [a, b, c]: [i64; 3]) -> Option<[i64; 3]> {
        match self {
            Self::Plastic => short_next([a, b, c]),
            Self::PaddedGolden => Some([b, a.checked_add(b)?, c.checked_neg()?]),
        }
    }

    /// Carry a reader by `T⁻ᵀ` so it gives the same answer on the moved vector.
    pub fn reader(self, [a, b, c]: [i64; 3]) -> Option<[i64; 3]> {
        match self {
            Self::Plastic => step_row([a, b, c], Plastic::checked_div_rho),
            Self::PaddedGolden => Some([b.checked_sub(a)?, a, c.checked_neg()?]),
        }
    }

    /// Move `[vector, reader]` in the six marked slots.
    pub fn pair(self, [a, b, c, x, y, z]: [i64; 6]) -> Option<[i64; 6]> {
        let [a, b, c] = self.vector([a, b, c])?;
        let [x, y, z] = self.reader([x, y, z])?;
        Some([a, b, c, x, y, z])
    }

    /// Apply `T⁻¹` to a moved vector.
    pub fn undo_vector(self, vector: [i64; 3]) -> Option<[i64; 3]> {
        match self {
            Self::Plastic => short_prev(vector),
            Self::PaddedGolden => self.reader(vector), // T is symmetric.
        }
    }

    /// Apply `Tᵀ` to a carried reader.
    pub fn undo_reader(self, reader: [i64; 3]) -> Option<[i64; 3]> {
        match self {
            Self::Plastic => step_row(reader, Plastic::checked_mul_rho),
            Self::PaddedGolden => self.vector(reader),
        }
    }

    /// Undo [`Self::pair`] with the same command.
    pub fn undo_pair(self, [a, b, c, x, y, z]: [i64; 6]) -> Option<[i64; 6]> {
        let [a, b, c] = self.undo_vector([a, b, c])?;
        let [x, y, z] = self.undo_reader([x, y, z])?;
        Some([a, b, c, x, y, z])
    }
}

/// Convert between a local frame and a common frame without a message header.
///
/// Agree on payload axes once. Both stations must then take the same number
/// of [`positive_step`](super::joining::positive_step) moves, not necessarily
/// the same moves. Each carries its own vectors by the returned powers of
/// [`FrameStep::Plastic`] and readers by their inverse transposes.
///
/// Add up **your own** shifts since alignment. Starting on the seven-cycle
/// keeps this sum in `-6..=6` forever. To send, call [`Self::vector`] or
/// [`Self::reader`]. To receive, undo with **your** exchange, not the sender's.
/// These operations change coordinates, not the positive controller window.
/// They refuse exactly when an output slot would not fit `i64`.
///
/// ```
/// use morph::experimental::{frame::PlasticExchange, joining::positive_step};
/// let (_, left) = positive_step([1, 1, 1]).unwrap();
/// let (_, right) = positive_step([2, 3, 4]).unwrap();
/// // The point (1,1,1) now has different coordinates at the two stations.
/// let wire = PlasticExchange::new(left).unwrap().vector([2, 2, 3]).unwrap();
/// assert_eq!(wire, [0, 1, 1]);
/// assert_eq!(PlasticExchange::new(right).unwrap().undo_vector(wire), Some([0, 0, 1]));
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PlasticExchange {
    ahead: bool,
}

impl PlasticExchange {
    /// Refuse a net shift outside the cycle's displacement range.
    /// This cannot detect a missed move at the other station.
    pub fn new(shift: i64) -> Option<Self> {
        (-6..=6)
            .contains(&shift)
            .then_some(Self { ahead: shift > 0 })
    }

    /// Export a vector by `T−I` if ahead, `T+I` otherwise.
    pub fn vector(self, v: [i64; 3]) -> Option<[i64; 3]> {
        let [a, b, c] = v.map(i128::from);
        if self.ahead {
            narrow([b - a, c - b, a + b - c])
        } else {
            narrow([a + b, b + c, a + b + c])
        }
    }

    /// Import a vector by `T⁴` if ahead, `T⁻³` otherwise.
    pub fn undo_vector(self, v: [i64; 3]) -> Option<[i64; 3]> {
        let [a, b, c] = v.map(i128::from);
        if self.ahead {
            narrow([b + c, a + b + c, a + 2 * b + c])
        } else {
            narrow([c - b, a + b - c, c - a])
        }
    }

    /// Export a reader by the inverse transpose of the vector map.
    pub fn reader(self, [a, b, c]: [i64; 3]) -> Option<[i64; 3]> {
        // Swapping slots 1 and 2 conjugates T to its transpose.
        let [x, z, y] = self.undo_vector([a, c, b])?;
        Some([x, y, z])
    }

    /// Import a reader, preserving its pairing with an imported vector.
    pub fn undo_reader(self, [a, b, c]: [i64; 3]) -> Option<[i64; 3]> {
        let [x, z, y] = self.vector([a, c, b])?;
        Some([x, y, z])
    }
}

/// Coefficients of `(1, ρ, ρ² | φ, φρ, φρ²)` as two rows, `A` and `B`.
/// FRAME.REG. All i64 inputs are valid; arithmetic refuses an unrepresentable
/// output rather than wrapping. Traces are sums, not normalized averages.
///
/// Undo successful steps in reverse order. Multiplication by φ and ρ
/// commutes, but only retracing the path guarantees that every intermediate
/// register fits. For a rational blend see [`PhaseStep`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SixRegister(pub [[i64; 3]; 2]);

// Accumulate at most 36 signed products. Even after basis reduction each
// half sums at most 36 terms of magnitude below 2^64. Carry only at readout.
fn add_product(low: &mut i128, high: &mut i128, x: i64, y: i64) {
    let p = i128::from(x) * i128::from(y);
    *low += i128::from(p as u64);
    *high += p >> 64;
}

fn finish_product(low: i128, high: i128) -> Option<i128> {
    let signed = i64::try_from(high + (low >> 64)).ok()?;
    Some((i128::from(signed) << 64) | i128::from(low as u64))
}

impl SixRegister {
    /// Lift an integer point into the mixed register at twice the usual
    /// conformal scale. The constant term of the product of two lifts is
    /// minus twice their squared Euclidean distance.
    ///
    /// Returns `None` exactly when the squared length exceeds 2^63.
    /// Ordinary clock moves need not preserve this chart; undo them before
    /// calling [`Self::to_point`].
    pub fn from_point([x, y, z]: [i64; 3]) -> Option<Self> {
        let radius = [x, y, z]
            .into_iter()
            .map(i128::from)
            .try_fold(0_i128, |r, v| r.checked_sub(v * v))?;
        let negative_square = i64::try_from(radius).ok()?;
        // Each coordinate now has magnitude below 2^32.
        let spatial = [2 * (y + z), 2 * y, -2 * z];
        Some(Self([[2 * x, 2, negative_square], spatial]))
    }

    /// Invert [`Self::from_point`], rejecting a different scale, a nonzero
    /// normal component, or an inconsistent squared length.
    pub fn to_point(self) -> Option<[i64; 3]> {
        let [[a, _, _], [_, b, c]] = self.0;
        let point = [a / 2, b / 2, -(c / 2)];
        (Self::from_point(point)? == self).then_some(point)
    }

    fn map_rows<T>(self, f: impl Fn([i64; 3]) -> Option<T>) -> Option<[T; 2]> {
        let [a, b] = self.0;
        Some([f(a)?, f(b)?])
    }

    /// Read the constant coefficient of `self * lens`. Returns `None` only
    /// if that scalar exceeds `i128`, even when [`Self::checked_mul`] refuses.
    /// To apply ordinary row weights, swap the last two slots in each row
    /// of the weights to make the lens: `ρ · ρ²` contributes one, `ρ² · ρ²` zero.
    ///
    /// ```
    /// use morph::experimental::frame::SixRegister;
    /// let x = SixRegister([[1, i64::MIN, 0], [0; 3]]);
    /// let lens = SixRegister([[2, 0, 0], [0; 3]]);
    /// assert_eq!(x.checked_mul(lens), None);
    /// assert_eq!(x.checked_pairing(lens), Some(2));
    /// ```
    pub fn checked_pairing(self, lens: Self) -> Option<i128> {
        let (mut low, mut high) = (0, 0);
        for ([a, b, c], [d, e, f]) in self.0.into_iter().zip(lens.0) {
            add_product(&mut low, &mut high, a, d);
            add_product(&mut low, &mut high, b, f);
            add_product(&mut low, &mut high, c, e);
        }
        finish_product(low, high)
    }

    /// Multiply two numbers in the mixed basis. Returns `None` exactly when a
    /// reduced coefficient is outside `i64`, not on intermediate cancellation.
    /// For a single generator use [`Self::golden_step`] or [`Self::plastic_step`].
    pub fn checked_mul(self, other: Self) -> Option<Self> {
        let mut parts = [[[0_i128; 5]; 3]; 2];
        let [lo, hi] = &mut parts;
        for (i, row) in self.0.iter().enumerate() {
            for (j, &x) in row.iter().enumerate() {
                for (k, col) in other.0.iter().enumerate() {
                    for (l, &y) in col.iter().enumerate() {
                        add_product(&mut lo[i + k][j + l], &mut hi[i + k][j + l], x, y);
                    }
                }
            }
        }
        let [low, high] = parts.map(|rows| {
            // ρ³ = 1 + ρ, ρ⁴ = ρ + ρ², φ² = 1 + φ.
            let [a, b, c] = rows.map(|[u, v, w, x, y]| [u + x, v + x + y, w + y]);
            [a, b].map(|row| core::array::from_fn::<_, 3, _>(|i| row[i] + c[i]))
        });
        let mut out = [[0; 3]; 2];
        for i in 0..2 {
            for j in 0..3 {
                out[i][j] = finish_product(low[i][j], high[i][j])?.try_into().ok()?;
            }
        }
        Some(Self(out))
    }

    /// Recover the multiplicative inverse without knowing the original steps.
    /// Returns `None` for nonunits or if the inverse needs a slot outside `i64`.
    /// For a known step use [`Self::undo_golden`] or [`Self::undo_plastic`].
    ///
    /// ```
    /// use morph::experimental::frame::SixRegister;
    /// let gap = SixRegister([[0, 0, 1], [-1, 0, 0]]); // 1/ρ − 1/φ
    /// let zoom = gap.checked_inverse().unwrap();
    /// assert_eq!(zoom, SixRegister([[1, 1, 0], [0, 1, 1]]));
    /// ```
    pub fn checked_inverse(self) -> Option<Self> {
        // A fitting inverse has a unique signed representative mod 2^64.
        // The exact product rejects both false units and wider inverses.
        let inverse = wrapped::inverse_candidate(self)?;
        let one = Self([[1, 0, 0], [0; 3]]);
        (self.checked_mul(inverse)? == one).then_some(inverse)
    }

    /// Exact sum over all six embeddings, without normalizing (FRAME.CLOCK).
    /// Every register fits, even when both [`Self::golden_trace`] and
    /// [`Self::plastic_trace`] exceed their `i64` output ranges.
    pub fn total_trace(self) -> i128 {
        Golden(self.0.map(row_trace))
            .trace()
            .expect("total trace fits: |2A + B| ≤ 15·2^63")
    }

    /// Sum over the three plastic roots, keeping `1, φ` (FRAME.REG).
    pub fn golden_trace(self) -> Option<[i64; 2]> {
        self.map_rows(|row| row_trace(row).try_into().ok())
    }

    /// Sum over the two golden roots, keeping `1, ρ, ρ²` (FRAME.REG).
    pub fn plastic_trace(self) -> Option<[i64; 3]> {
        let [a, b] = self.0;
        let mut out = [0; 3];
        for j in 0..3 {
            let column = Golden([a[j], b[j]].map(i128::from));
            out[j] = column.trace()?.try_into().ok()?;
        }
        Some(out)
    }

    /// Multiply by φ: `(A,B) → (B,A+B)`; only commit the returned state.
    pub fn golden_step(self) -> Option<Self> {
        let [a, b] = self.0;
        let mut sum = [0; 3];
        for j in 0..3 {
            sum[j] = a[j].checked_add(b[j])?;
        }
        Some(Self([b, sum]))
    }

    /// Undo one known golden step, not a rounded reading.
    pub fn undo_golden(self) -> Option<Self> {
        let [b, sum] = self.0;
        let mut a = [0; 3];
        for j in 0..3 {
            a[j] = sum[j].checked_sub(b[j])?;
        }
        Some(Self([a, b]))
    }

    fn step_rows(self, step: impl Fn(Plastic) -> Option<Plastic>) -> Option<Self> {
        self.map_rows(|row| step_row(row, &step)).map(Self)
    }

    /// Multiply both rows by ρ: `(a,b,c) → (c,a+c,b)` since ρ³ = 1 + ρ.
    pub fn plastic_step(self) -> Option<Self> {
        self.step_rows(Plastic::checked_mul_rho)
    }

    /// Undo one [`Self::plastic_step`] on the full register.
    pub fn undo_plastic(self) -> Option<Self> {
        self.step_rows(Plastic::checked_div_rho)
    }

    /// Multiply by φρ in one tick. Only the six **final** coefficients
    /// must fit `i64`. Use the separate steps if the intermediate matters.
    ///
    /// Moving each cubic row costs one sum. Combining the rows costs
    /// three more. Five is sharp for a fixed linear clock of up to eight
    /// words with signed copies free (certificate: `examples/unity_clock/cost.rs`).
    ///
    /// ```
    /// use morph::experimental::frame::SixRegister;
    /// let x = SixRegister([[i64::MAX, 0, 1], [1, 0, -2]]);
    /// assert_eq!(x.golden_step(), None);
    /// assert_eq!(x.plastic_step(), None);
    /// let y = x.mixed_step().unwrap();
    /// assert_eq!(y.0, [[-2, -1, 0], [-1, i64::MAX, 0]]);
    /// assert_eq!(y.undo_mixed(), Some(x));
    /// ```
    pub fn mixed_step(self) -> Option<Self> {
        let [a, b] = self.0.map(power_basis);
        let first = b.checked_mul_rho()?;
        let second = a.checked_mul_rho()?.checked_add(first)?;
        Some(Self([narrow(first.0)?, narrow(second.0)?]))
    }

    /// Divide by φρ, undoing [`Self::mixed_step`] with the same final-word check.
    pub fn undo_mixed(self) -> Option<Self> {
        let [b, sum] = self.0.map(power_basis);
        let second = b.checked_div_rho()?;
        let first = sum.checked_div_rho()?.checked_sub(second)?;
        Some(Self([narrow(first.0)?, narrow(second.0)?]))
    }

    /// Recover the entry register from plastic trace numerators before and
    /// after one known golden step. Refuse pairs outside the integer image.
    /// This checks arithmetic compatibility, not source identity or freshness.
    pub fn from_plastic_pair(before: [i64; 3], after: [i64; 3]) -> Option<Self> {
        let mut rows = [[0; 3]; 2];
        for j in 0..3 {
            let u = i128::from(before[j]);
            let v = i128::from(after[j]);
            let a5 = 3 * u - v;
            if a5 % 5 != 0 {
                return None;
            }
            // v ≡ 3u mod 5 also gives 2v ≡ u mod 5. Both quotients
            // lie in i64: the absolute numerators are at most 4 * 2^63.
            rows[0][j] = (a5 / 5) as i64;
            rows[1][j] = ((2 * v - u) / 5) as i64;
        }
        Some(Self(rows))
    }
}

/// One setting `p/q` toward plastic. The caller supplies `p` here and
/// `q` as the length of the ordered register bank on each call.
///
/// Both directions work in place without allocation. An empty bank,
/// `p > q` or an unrepresentable coefficient returns `None` with every
/// register in its original position and unchanged.
///
/// To move every column of a matrix by the same clock without changing
/// column order, store each as one [`SixRegister`]. Use `FromGolden(0)`
/// for φ or `FromUnity(columns.len())` for ρ. For a direction read as
/// `M B` on the mixed basis column `B`, this one pass gives `U M B`.
/// Moving the rows too would only add a common scale, since `Uᵀ B` is
/// φ or ρ times `B`. This shortcut does not preserve a bilinear form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseStep {
    /// Leave unwrapped registers unchanged.
    FromUnity(usize),
    /// Multiply unwrapped registers by φ.
    FromGolden(usize),
}

impl PhaseStep {
    /// Shift right by `p`, multiplying the `p` wrapped registers by ρ
    /// and applying the chosen base to the rest.
    pub fn advance(self, phases: &mut [SixRegister]) -> Option<()> {
        self.run(phases, false)
    }

    /// Undo the multiplications, then shift left by `p`. Retrace the
    /// actual commands in reverse order to undo a switched sequence.
    pub fn undo(self, phases: &mut [SixRegister]) -> Option<()> {
        self.run(phases, true)
    }

    fn run(self, phases: &mut [SixRegister], undo: bool) -> Option<()> {
        let (p, active) = match self {
            Self::FromUnity(p) => (p, p),
            Self::FromGolden(p) => (p, phases.len()),
        };
        if phases.is_empty() || p > phases.len() {
            return None;
        }
        if !undo {
            phases.rotate_right(p);
        }

        let step = |x: SixRegister, i: usize, inverse: bool| match (i < p, inverse) {
            (true, false) => x.plastic_step(),
            (true, true) => x.undo_plastic(),
            (false, false) => x.golden_step(),
            (false, true) => x.undo_golden(),
        };
        for (i, x) in phases[..active].iter_mut().enumerate() {
            let Some(next) = step(*x, i, undo) else {
                // Each earlier slot took exactly one invertible step.
                for (j, y) in phases[..i].iter_mut().enumerate() {
                    *y = step(*y, j, !undo).expect("the original register fit");
                }
                if !undo {
                    phases.rotate_left(p);
                }
                return None;
            };
            *x = next;
        }
        if undo {
            phases.rotate_left(p);
        }
        Some(())
    }
}

/// Fractions of projected disk area, inherited skin area and bulk volume
/// **inside** one coaxial cylinder through a uniform 3-ball (FRAME.BALL).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BallRead {
    pub disk: f64,
    pub skin: f64,
    pub bulk: f64,
}

impl BallRead {
    /// Observe a coaxial cylinder at squared projected radius `disk` on a
    /// unit ball. Rationalized formulas avoid subtracting nearly equal ones
    /// near the axis. The outputs are binary64 approximations.
    pub fn from_disk(disk: f64) -> Option<Self> {
        if !(0.0..=1.0).contains(&disk) {
            return None;
        }
        let outside = 1.0 - disk;
        let skin = disk / (1.0 + outside.sqrt());
        let bulk = outside.mul_add(skin, disk);
        Some(Self { disk, skin, bulk })
    }

    /// Infer a disk fraction from the inside skin share, then check both
    /// inside shares by rereading that disk. `tolerance` is an absolute
    /// error budget in `[0,1]` on each share, not on the radius.
    /// Agreement assumes the uniform 3-ball model; it does not identify
    /// the source or its dimension. `None` means invalid input or this
    /// reconstruction exceeded the budget, not that every cut would fail.
    pub fn from_skin_bulk(skin: f64, bulk: f64, tolerance: f64) -> Option<Self> {
        if ![skin, bulk, tolerance]
            .into_iter()
            .all(|x| (0.0..=1.0).contains(&x))
        {
            return None;
        }
        let read = Self::from_disk((1.0 - skin).mul_add(skin, skin))?;
        ((read.skin - skin).abs() <= tolerance && (read.bulk - bulk).abs() <= tolerance)
            .then_some(read)
    }
}

#[cfg(test)]
mod tests {
    use super::FrameStep::{self, PaddedGolden, Plastic};
    use super::PlasticExchange;
    use crate::experimental::joining::positive_step;

    #[test]
    fn plastic_steps_disagree_between_step_and_undo() {
        let start = super::SixRegister([[1, 0, 0]; 2]);
        let slots = |super::SixRegister([[a, b, c], [x, y, z]])| [a, b, c, x, y, z];
        let pair = slots(start);
        let register = start.plastic_step().unwrap();
        let frame = Plastic.pair(pair).unwrap();

        let read = |[a, b, c, x, y, z]: [i64; 6]| (a * x + b * y + c * z, x);
        assert_eq!(read(slots(register)), (1, 0));
        assert_eq!(read(frame), (1, -1));
        assert_eq!(register.undo_plastic(), Some(start));
        assert_eq!(Plastic.undo_pair(frame), Some(pair));
    }

    #[test]
    fn plastic_exchange_agrees_across_all_private_phases() {
        let axes = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
        let mut start = [1, 1, 1];
        for _ in 0..7 {
            let mut window = start;
            let mut shift = 0;
            for common in [3, -1, 2, -2, 1, -3, 0, 3] {
                let here = PlasticExchange::new(shift).unwrap();
                for v in axes {
                    let carry = |n: i64| {
                        let pair = [v[0], v[1], v[2], v[0], v[1], v[2]];
                        let step = if n < 0 {
                            FrameStep::undo_pair
                        } else {
                            FrameStep::pair
                        };
                        (0..n.abs()).fold(pair, |p, _| step(Plastic, p).unwrap())
                    };
                    let [a, b, c, x, y, z] = carry(shift);
                    let [d, e, f, u, w, r] = carry(common);
                    assert_eq!(here.vector([a, b, c]), Some([d, e, f]));
                    assert_eq!(here.reader([x, y, z]), Some([u, w, r]));
                    assert_eq!(here.undo_vector([d, e, f]), Some([a, b, c]));
                    assert_eq!(here.undo_reader([u, w, r]), Some([x, y, z]));
                }
                let (next, delta) = positive_step(window).unwrap();
                window = next;
                shift += delta;
            }
            start = Plastic.vector(start).unwrap();
        }
    }

    #[test]
    fn plastic_exchange_needs_alignment_not_just_identical_words() {
        let start = PlasticExchange::new(0).unwrap();
        let fast = PlasticExchange::new(3).unwrap();
        let slow = PlasticExchange::new(-4).unwrap();
        let x = [1, 0, 0];
        let receive = |sender: PlasticExchange| fast.undo_vector(sender.vector(x).unwrap());
        assert_eq!(receive(fast), Some(x));
        assert_eq!(receive(slow), Some([1, 2, 2]));
        // A missed move: the same original x, not the same wire value.
        assert_eq!(start.vector(x), Some([1, 0, 1]));
        assert_eq!(fast.vector([1, 0, 1]), Some([-1, 1, 0]));
        assert_eq!(PlasticExchange::new(-7), None);
        assert_eq!(PlasticExchange::new(7), None);

        let max = i64::MAX;
        assert_eq!(Plastic.undo_vector([-1, 1, max]), None);
        let wire = fast.vector([-1, 1, max]).unwrap();
        assert_eq!(fast.undo_vector(wire), Some([-1, 1, max]));
        assert_eq!(slow.vector([max, 1, 0]), None);
        assert_eq!(fast.reader([0, 0, max]), None);
    }

    #[test]
    fn plastic_exchange_carries_the_unknown_through_two_readings() {
        let send = PlasticExchange::new(-4).unwrap();
        let take = PlasticExchange::new(3).unwrap();
        let wire = send.vector([0, 0, 1]).unwrap();
        assert_eq!(wire, [0, 1, 1]);
        let direction = take.undo_vector(wire).unwrap();
        assert_eq!(direction, [2, 2, 3]);
        let reader = take.undo_reader(send.reader([0, 0, 1]).unwrap()).unwrap();
        let mut seen = [0_u8; 3];
        for k in 0..6 {
            let x = [1, 2, k];
            let common = send.vector(x).unwrap();
            assert_eq!(common[1] - 2, k);
            let y = take.undo_vector(common).unwrap();
            let shifted = (0..4).fold(x, |v, _| Plastic.vector(v).unwrap());
            assert_eq!(y, core::array::from_fn(|i| x[i] + 2 * shifted[i]));
            assert_eq!(y.map(|v| v % 2), x.map(|v| v % 2));
            for i in 0..3 {
                seen[i] |= 1 << (y[i] % 6);
            }
            let measured: i64 = (0..3).map(|i| reader[i] * (y[i] % 6)).sum();
            assert_eq!(measured.rem_euclid(6), k);
        }
        assert_eq!(seen.map(u8::count_ones), [3, 3, 2]);
    }

    #[test]
    fn plastic_exchange_contracts_before_the_outer_power_overflows() {
        let send = PlasticExchange::new(-4).unwrap();
        let take = PlasticExchange::new(3).unwrap();
        let x = take.undo_vector(send.vector([1, 1, 1]).unwrap()).unwrap();
        let f = take.undo_reader(send.reader([0, 0, 1]).unwrap()).unwrap();
        assert_eq!((x, f), ([5, 7, 9], [2, 0, -1]));
        // Contract each slot of x^⊗20 with f, keeping just the partial product.
        let mut answer = 1_i64;
        for _ in 0..20 {
            answer = (0..3).map(|i| answer * x[i] * f[i]).sum();
        }
        assert_eq!(answer, 1);
        assert!(x[2].checked_pow(19).is_some());
        assert_eq!(x[2].checked_pow(20), None);
    }

    #[test]
    fn refused_switch_leaves_the_pair_ready_for_another_word() {
        let entry = [1, 2, 3, i64::MIN, i64::MIN, 0];
        let saved = Plastic.pair(entry).unwrap();
        assert_eq!(PaddedGolden.pair(saved), None);
        let next = Plastic.pair(saved).and_then(|p| PaddedGolden.pair(p));
        assert_eq!(next, Some([3, 6, -5, i64::MIN, 0, 0]));
        let back = next
            .and_then(|p| PaddedGolden.undo_pair(p))
            .and_then(|p| Plastic.undo_pair(p));
        assert_eq!(back, Some(saved));
        assert_eq!(back.and_then(|p| Plastic.undo_pair(p)), Some(entry));
    }

    #[test]
    fn padded_golden_two_ticks_keep_prefix_refusal_and_reading() {
        let (min, max) = (i64::MIN, i64::MAX);
        // Independent position formulas over Z. Narrow a position only after
        // computing all its coordinates, not while forming its linear map.
        fn in_box<const N: usize>(position: [i128; N]) -> Option<[i64; N]> {
            position
                .iter()
                .all(|&slot| (i128::from(i64::MIN)..=i128::from(i64::MAX)).contains(&slot))
                .then(|| position.map(|slot| i64::try_from(slot).unwrap()))
        }

        for (entry, first_fits, endpoint_fits) in [
            ([1, 2, min, 4, 5, 6], false, true),
            ([1, 2, min + 1, 4, 5, 6], true, true),
            ([1, 2, 3, 4, 5, min], false, true),
            ([1, 2, 3, 4, 5, min + 1], true, true),
            ([max, 1, 3, 4, 5, 6], false, false),
            ([0, max, 3, 4, 5, 6], true, false),
            ([1, (max - 1) / 2, 3, 4, 5, 6], true, true),
            ([1, 2, 3, -1, max, 6], false, false),
            ([1, 2, 3, max, 0, 6], true, false),
            ([1, 2, 3, max / 2, -1, 6], true, true),
        ] {
            let [a, b, c, x, y, z] = entry.map(i128::from);
            let first = in_box([b, a + b, -c, y - x, x, -z]);
            let endpoint = in_box([a + b, a + 2 * b, c, 2 * x - y, y - x, z]);
            assert_eq!(
                (first.is_some(), endpoint.is_some()),
                (first_fits, endpoint_fits),
                "prefix and endpoint domains at {entry:?}",
            );
            let actual = PaddedGolden.pair(entry);
            assert_eq!(actual, first, "first pair at {entry:?}");
            assert_eq!(
                actual.and_then(|pair| PaddedGolden.pair(pair)),
                first.and(endpoint),
                "second pair at {entry:?}",
            );

            let vector = [entry[0], entry[1], entry[2]];
            let first = in_box([b, a + b, -c]);
            let endpoint = in_box([a + b, a + 2 * b, c]);
            let actual = PaddedGolden.vector(vector);
            assert_eq!(actual, first, "first vector at {vector:?}");
            assert_eq!(
                actual.and_then(|vector| PaddedGolden.vector(vector)),
                first.and(endpoint),
                "second vector at {vector:?}",
            );
        }

        let first = PaddedGolden.pair([1, 2, 3, 4, 5, 6]).unwrap();
        let last = PaddedGolden.pair(first).unwrap();
        // Read the marked spare coordinates, not the invariant dot product.
        assert_eq!(
            ([first[2], first[5]], [last[2], last[5]]),
            ([-3, -6], [3, 6])
        );
    }

    #[test]
    fn frame_step_refuses_overflow_in_either_triple() {
        let (min, max) = (i64::MIN, i64::MAX);
        for step in [Plastic, PaddedGolden] {
            assert_eq!(step.pair([max, 1, 0, 0, 0, 0]), None);
            assert_eq!(step.pair([0, 0, 0, -1, max, 0]), None);
            let entry = [max, min, 0, -1, max - 1, 0];
            let moved = step.pair(entry).unwrap();
            assert_eq!(moved[3], max);
            assert_eq!(step.undo_pair(moved), Some(entry));
        }
        for state in [[0, 0, min, 0, 0, 0], [0, 0, 0, 0, 0, min]] {
            assert_eq!(PaddedGolden.pair(state), None);
            assert_eq!(PaddedGolden.undo_pair(state), None);
            let moved = Plastic.pair(state).unwrap();
            assert_eq!(Plastic.undo_pair(moved), Some(state));
        }
        assert_eq!(Plastic.undo_pair([1, 0, min, 0, 0, 0]), None);
        assert_eq!(Plastic.undo_pair([0, 0, 0, max, 0, 1]), None);
        assert_eq!(PaddedGolden.undo_pair([-1, max, 0, 0, 0, 0]), None);
        assert_eq!(PaddedGolden.undo_pair([0, 0, 0, max, 1, 0]), None);
    }
}

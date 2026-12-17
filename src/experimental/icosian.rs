//! Period-30 two-sided quaternion step in a marked icosian order. State is
//! eight integers, not its golden norm: the norm cannot recover the phase.
//! `None` on an arithmetic operation means a final doubled coordinate is
//! outside `i32`. Products and both sides of a tick are widened before packing.

use crate::ring::Golden;

mod shell;
pub mod tape;

// Doubled coordinates are `i32`, and the fixed weights are single digits, so
// every product, sum and conjugate formed here stays far inside `i128`.
const WIDE: &str = "products of doubled i32 coordinates fit i128";

fn times(a: Golden, b: Golden) -> Golden {
    a.checked_mul(b).expect(WIDE)
}

fn plus(a: Golden, b: Golden) -> Golden {
    a.checked_add(b).expect(WIDE)
}

// Exact on admitted states: the marked root basis spans the whole order.
fn half(g: Golden) -> Golden {
    debug_assert_eq!(g.0.map(|v| v % 2), [0, 0]);
    Golden(g.0.map(|v| v / 2))
}

type Wide = [Golden; 4];
fn hamilton(x: Wide, y: Wide) -> Wide {
    let mut out = [Golden([0, 0]); 4];
    for (i, a) in x.into_iter().enumerate() {
        for (j, b) in y.into_iter().enumerate() {
            let negative = (i != 0 && i == j) || matches!((i, j), (2, 1) | (3, 2) | (1, 3));
            let [c, d] = times(a, b).0;
            let [u, v] = &mut out[i ^ j].0;
            if negative {
                *u -= c;
                *v -= d
            } else {
                *u += c;
                *v += d
            }
        }
    }
    out
}

/// Why an exact two-port output cannot be returned in the marked order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HalfShareError {
    /// The inputs differ modulo `(1+i)L`; the mathematical outputs are not lattice points.
    Unmatched,
    /// The outputs are lattice points, but a doubled coordinate does not fit `i32`.
    OutOfRange,
}

/// Which quaternion carries the marked root coefficients of
/// [`Icosian::from_roots`]. A state whose imaginary doubled coordinate is
/// `i32::MIN` in one chart is `2^31` in the other, so the two stored ranges
/// differ; conversions widen before conjugating.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Chart {
    /// Each marked simple root is its own quaternion.
    Root,
    /// Each marked simple root is its quaternion conjugate; here
    /// [`Icosian::tick`] is the marked lap.
    Tick,
}

impl Chart {
    // Quaternion conjugation is an involution: it takes either chart to the other.
    fn orient(self, mut p: Wide) -> Wide {
        if self == Self::Tick {
            for v in &mut p[1..] {
                v.0 = v.0.map(|c| -c);
            }
        }
        p
    }
}

/// Doubled root-chart coordinates of the marked `H_4` simple roots: `1`,
/// `(−φ−i+(φ−1)j)/2`, `(φi+(1−φ)j−k)/2` and `k`, with successive quaternion
/// dot products `−φ/2, −1/2, −1/2`.
const SIMPLE: [[[i128; 2]; 4]; 4] = [
    [[2, 0], [0, 0], [0, 0], [0, 0]],
    [[0, -1], [-1, 0], [-1, 1], [0, 0]],
    [[0, 0], [0, 1], [1, -1], [-1, 0]],
    [[0, 0], [0, 0], [0, 0], [2, 0]],
];

/// Quaternion with coordinates `(a+bφ)/2` along `1,i,j,k`. Not every
/// half-integral tuple belongs to this order; use [`Self::from_doubled`].
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Icosian([[i32; 2]; 4]);

impl Icosian {
    /// Multiplicative identity.
    pub const ONE: Self = Self([[2, 0], [0, 0], [0, 0], [0, 0]]);
    /// Left factor; real part (φ−1)/2 and order five.
    pub const LEFT: Self = Self([[-1, 1], [0, 0], [0, -1], [-1, 0]]);
    /// Right factor; real part 1/2 and order six.
    pub const RIGHT: Self = Self([[1, 0], [1, 0], [1, 0], [-1, 0]]);

    /// Admit precisely the order spanned over `Z[φ]` by `1,i,(1+i+j+k)/2`
    /// and `(i+φj+(φ−1)k)/2`. Check the two integral-coordinate parities.
    pub fn from_doubled(p: [[i32; 2]; 4]) -> Option<Self> {
        let [x, y, z, w] = p.map(|e| e.map(|v| v & 1));
        let [a, b] = [z[0] ^ w[0], z[1] ^ w[1]]; // coefficient of the fourth generator mod 2
        let c = [z[0] ^ b, z[1] ^ a ^ b]; // z − φ(a+bφ)
        (x == c && y == [c[0] ^ a, c[1] ^ b]).then_some(Self(p))
    }
    /// Doubled coefficients in the order `1,i,j,k`; round trips without rounding.
    pub const fn doubled(self) -> [[i32; 2]; 4] {
        self.0
    }
    fn wide(self) -> Wide {
        self.0.map(|e| Golden(e.map(i128::from)))
    }
    fn pack(p: Wide, divisor: i128) -> Option<Self> {
        let mut out = [[0; 2]; 4];
        for (v, s) in out.iter_mut().zip(p) {
            for (dst, c) in v.iter_mut().zip(s.0) {
                debug_assert_eq!(c % divisor, 0);
                *dst = i32::try_from(c / divisor).ok()?;
            }
        }
        Some(Self(out))
    }
    /// Signed pairing with the fixed quaternion `1` in the E8 root metric.
    /// For doubled real component `a + bφ`, the reading is `a + b`.
    pub const fn unit_reading(self) -> i64 {
        self.0[0][0] as i64 + self.0[0][1] as i64
    }
    /// Recover the initial quaternion from its unit reading and the next seven
    /// readings under [`Self::tick`], oldest first. The integer observation
    /// matrix is unimodular: any integer tape names one lattice point, but
    /// `None` means that its *initial* doubled coordinates exceed `i32`.
    /// This decodes the tape; it does not authenticate the clock or later ticks.
    pub fn from_unit_readings(y: [i64; 8]) -> Option<Self> {
        // Columns: integral dual probes O⁻¹ in doubled Cartesian tick coordinates.
        // Rows: coefficients of 1, φ in each quaternion component (1,i,j,k).
        const D: [[[i8; 8]; 2]; 4] = [
            [[2, 0, -1, -1, 0, 0, 0, 1], [-1, 0, 1, 1, 0, 0, 0, -1]],
            [[1, 2, -1, -3, -1, 2, 1, 0], [-1, -1, 1, 2, 1, -1, -1, 0]],
            [[0, 1, 1, 0, -3, -1, 1, 2], [0, -1, -1, 0, 2, 1, 0, -1]],
            [[1, 1, 1, -2, -2, -1, 2, 1], [0, 0, -1, 1, 1, 0, -1, 0]],
        ];
        let p = D.map(|pair| {
            Golden(pair.map(|row| {
                row.iter()
                    .zip(&y)
                    .map(|(&a, &b)| i128::from(a) * i128::from(b))
                    .sum()
            }))
        });
        Self::pack(p, 1)
    }
    /// Quaternion conjugation (reverse all three imaginary signs), not Galois conjugation.
    pub fn conjugate(self) -> Option<Self> {
        let mut p = self.0;
        for v in &mut p[1..] {
            for c in v {
                *c = c.checked_neg()?;
            }
        }
        Some(Self(p))
    }
    /// Coefficientwise field conjugation of the doubled Cartesian coordinates.
    /// The result belongs to the conjugate order, not in general this marking.
    pub fn galois_doubled(self) -> [Golden; 4] {
        self.wide().map(|g| g.galois().expect(WIDE))
    }
    /// Ordered Hamilton product, exact before the final range check.
    pub fn checked_mul(self, rhs: Self) -> Option<Self> {
        Self::pack(hamilton(self.wide(), rhs.wide()), 2)
    }
    /// `LEFT * self * RIGHT` in the quaternion-conjugate simple-root chart.
    pub fn tick(self) -> Option<Self> {
        Self::pack(
            hamilton(hamilton(Self::LEFT.wide(), self.wide()), Self::RIGHT.wide()),
            4,
        )
    }
    /// The state `Σ_m c[2m−2]·u_m + c[2m−1]·(φ−1)u_m` over the ordered marked
    /// basis `u_1, (φ−1)u_1, …, u_4, (φ−1)u_4` of the order, read in `chart`.
    /// Every integer vector is a lattice point, so `None` means only that a
    /// final doubled coordinate leaves `i32`; contributions are summed wide.
    pub fn from_roots(c: [i32; 8], chart: Chart) -> Option<Self> {
        let mut p = [Golden([0, 0]); 4];
        for (m, u) in SIMPLE.into_iter().enumerate() {
            let [a, b] = [c[2 * m], c[2 * m + 1]].map(i128::from);
            let g = Golden([a - b, b]); // a + b(φ − 1)
            for (dst, e) in p.iter_mut().zip(u) {
                *dst = plus(*dst, times(g, Golden(e)));
            }
        }
        let point = Self::pack(chart.orient(p), 1)?;
        debug_assert!(Self::from_doubled(point.0).is_some());
        Some(point)
    }
    /// Inverse of [`Self::from_roots`] in the same chart. On root-chart doubled
    /// coordinates `p`: `g_3 = φp_i + φ²p_j`, `g_2 = g_3 + φp_j`,
    /// `g_1 = (p_1 + φg_2)/2`, `g_4 = (p_k + g_3)/2`, then
    /// `g_m = c[2m−2] + c[2m−1](φ−1)`. Each state has exactly one integer vector;
    /// `None` means only that a coefficient leaves `i32`. The chart is the
    /// caller's convention: decoding in the other one reads the conjugate
    /// state and returns its vector, not a refusal.
    pub fn roots(self, chart: Chart) -> Option<[i32; 8]> {
        let [real, i, j, k] = chart.orient(self.wide());
        let phi = Golden([0, 1]);
        let g3 = plus(times(phi, i), times(Golden([1, 1]), j));
        let g2 = plus(g3, times(phi, j));
        let g = [half(plus(real, times(phi, g2))), g2, g3, half(plus(k, g3))];
        let mut out = [0; 8];
        for (pair, [a, b]) in out.chunks_exact_mut(2).zip(g.map(|g| g.0)) {
            pair[0] = i32::try_from(a + b).ok()?;
            pair[1] = i32::try_from(b).ok()?;
        }
        Some(out)
    }
    /// Split a matched pair into its sum and difference, each left multiplied by `(1−i)/2`.
    /// Both outputs are returned together; two successful passes left multiply both inputs by `−i`.
    pub fn half_share(pair: [Self; 2]) -> Result<[Self; 2], HalfShareError> {
        Self::mix_pair(pair, -1)
    }

    /// Undo [`Self::half_share`] directly with `(1+i)/2`, on the same matched-pair domain.
    pub fn undo_half_share(pair: [Self; 2]) -> Result<[Self; 2], HalfShareError> {
        Self::mix_pair(pair, 1)
    }

    fn mix_pair([a, b]: [Self; 2], hand: i64) -> Result<[Self; 2], HalfShareError> {
        let port = |sign: i64| {
            let mut p = [[0; 2]; 4];
            let mut fits = true;
            for k in 0..2 {
                let [x, y, z, w] =
                    std::array::from_fn(|j| i64::from(a.0[j][k]) + sign * i64::from(b.0[j][k]));
                for (dst, n) in
                    p.iter_mut()
                        .zip([x - hand * y, y + hand * x, z - hand * w, w + hand * z])
                {
                    if n % 2 != 0 {
                        return Err(HalfShareError::Unmatched);
                    }
                    let coordinate = n / 2;
                    // Keep the low bits for order admission even if the full result will not fit.
                    dst[k] = coordinate as i32;
                    fits &= i64::from(dst[k]) == coordinate;
                }
            }
            let point = Self::from_doubled(p).ok_or(HalfShareError::Unmatched)?;
            fits.then_some(point).ok_or(HalfShareError::OutOfRange)
        };
        Ok([port(1)?, port(-1)?])
    }
    /// Quaternion squared norm in `Z[φ]`, without constructing the conjugate as a bounded state.
    pub fn norm(self) -> Golden {
        let (mut a, mut b) = (0, 0);
        for v in self.wide() {
            let [c, d] = times(v, v).0;
            a += c;
            b += d;
        }
        debug_assert_eq!((a % 4, b % 4), (0, 0));
        Golden([a / 4, b / 4])
    }
    /// Numerators over **five** of the two squared lengths in root normalization.
    /// For `N=self.norm()` the unweighted readings are `N` and `N.galois()`.
    pub fn port_energy_fifths(self) -> [Golden; 2] {
        let n = times(self.norm(), Golden([4, 2]));
        [n, n.galois().expect(WIDE)]
    }
    /// The 120 quaternion norm-one units, once each, without allocating.
    pub fn units() -> impl ExactSizeIterator<Item = Self> {
        (0usize..120).map(|n| {
            let sign = |bits: usize, j: usize| if bits & (1 << j) == 0 { 1 } else { -1 };
            if n < 8 {
                let mut p = [[0; 2]; 4];
                p[n / 2] = [2 * sign(n, 0), 0];
                return Self(p);
            }
            if n < 24 {
                return Self(std::array::from_fn(|j| [sign(n - 8, j), 0]));
            }
            let n = n - 24;
            let p = [0, 1 + n / 32, (1 + n / 32) % 3 + 1, (2 + n / 32) % 3 + 1];
            // Klein four double transpositions times the three cycles of imaginary axes.
            let seed = [[0, 0], [1, 0], [0, 1], [-1, 1]];
            Self(std::array::from_fn(|j| {
                let i = p[j ^ (n / 8 % 4)];
                if i == 0 {
                    seed[0]
                } else {
                    seed[i].map(|v| v * sign(n, i - 1))
                }
            }))
        })
    }
}

/// Hamilton product of real quaternions along `1, i, j, k`.
fn product(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

/// Complex product of `[re, im]` pairs.
fn turn([a, b]: [f64; 2], [c, d]: [f64; 2]) -> [f64; 2] {
    [a * c - b * d, a * d + b * c]
}

/// The four planes [`Icosian::tick`] turns: two in the embedding
/// `φ = (1 + √5)/2` and two in its conjugate. Each real embedding of a
/// state is a point of ℝ⁴, and the tick, a left factor of angle α times a
/// right factor of angle β, turns two orthogonal planes of it by `α − β`
/// and `α + β`: [`Planes::TURNS`] thirtieths of a turn. A plane's
/// coordinate is `[re, im]`, oriented so the tick turns it counterclockwise
/// and phased so [`Icosian::ONE`] sits on its positive real axis.
#[derive(Clone, Copy, Debug)]
pub struct Planes {
    /// Per embedding, the unit quaternions `p̄` and `s` that carry the
    /// factors' axes to `i`: `p̄·x·s = z₁ + z₂j` with complex `z₁`, `z₂`.
    frames: [[[f64; 4]; 2]; 2],
    /// Per plane, the unit phase that brings the identity's reading to the
    /// positive real axis.
    phases: [[f64; 2]; 4],
}

impl Default for Planes {
    fn default() -> Self {
        Self::new()
    }
}

impl Planes {
    /// Thirtieths of a turn one tick turns each plane by: 1 and 11 in the
    /// first embedding, 7 and 13 in its conjugate. With their negatives
    /// these are the eight exponents of `E₈`.
    pub const TURNS: [u8; 4] = [1, 11, 7, 13];

    /// The planes of the marked lap, from [`Icosian::LEFT`] and
    /// [`Icosian::RIGHT`].
    #[must_use]
    pub fn new() -> Self {
        // The unit quaternion p with p·i·p̄ along a factor's imaginary part,
        // 1 − âi normalized; neither factor's axis is −i.
        let toward = |factor: [f64; 4]| {
            let length = factor[1..].iter().map(|v| v * v).sum::<f64>().sqrt();
            let axis = [0.0, factor[1], factor[2], factor[3]].map(|v| v / length);
            let [a, b, c, d] = product(axis, [0.0, 1.0, 0.0, 0.0]);
            let raw = [1.0 - a, -b, -c, -d];
            let norm = raw.iter().map(|v| v * v).sum::<f64>().sqrt();
            raw.map(|v| v / norm)
        };
        let frames = [0, 1].map(|embedding| {
            let [l, r] = [Icosian::LEFT, Icosian::RIGHT].map(|q| embed(q, embedding));
            let [a, b, c, d] = toward(l);
            [[a, -b, -c, -d], toward(r)]
        });
        let mut planes = Self {
            frames,
            phases: [[1.0, 0.0]; 4],
        };
        planes.phases = planes.read(Icosian::ONE).map(|[re, im]| {
            let length = re.hypot(im);
            [re / length, -im / length]
        });
        planes
    }

    /// `state` on the four planes, in the order of [`Planes::TURNS`]. The
    /// first two squared lengths sum to the state's quaternion norm and the
    /// last two to the norm's conjugate.
    #[must_use]
    pub fn read(&self, state: Icosian) -> [[f64; 2]; 4] {
        let [first, second] = [0, 1].map(|embedding| {
            let [left, right] = self.frames[embedding];
            product(product(left, embed(state, embedding)), right)
        });
        // z₁ turns by α + β and z₂ by α − β. In the conjugate embedding α is
        // two fifths of a turn, so z₁ turns by 17 thirtieths: its mirror
        // image turns by 13.
        let raw = [
            [first[2], first[3]],
            [first[0], first[1]],
            [second[2], second[3]],
            [second[0], -second[1]],
        ];
        let mut planes = [[0.0; 2]; 4];
        for ((plane, raw), phase) in planes.iter_mut().zip(raw).zip(self.phases) {
            *plane = turn(raw, phase);
        }
        planes
    }

    /// A reading turned by `laps` ticks: each plane by its share of
    /// [`Planes::TURNS`]. At a whole number this is the reading of the
    /// ticked state; between whole numbers it is not a lattice point.
    #[must_use]
    pub fn turned(planes: [[f64; 2]; 4], laps: f64) -> [[f64; 2]; 4] {
        // Remove complete periods while laps is still in tick units.
        let laps = laps % 30.0;
        let mut turned = planes;
        for (plane, thirtieths) in turned.iter_mut().zip(Self::TURNS) {
            let (sin, cos) =
                (core::f64::consts::TAU * f64::from(thirtieths) * laps / 30.0).sin_cos();
            *plane = turn(*plane, [cos, sin]);
        }
        turned
    }
}

/// A state's quaternion in one real embedding: φ as `(1 + √5)/2`, or its
/// conjugate `(1 − √5)/2` when `embedding` is 1.
fn embed(state: Icosian, embedding: usize) -> [f64; 4] {
    let root = 5.0f64.sqrt();
    let phi = if embedding == 0 {
        1.0 + root
    } else {
        1.0 - root
    } / 2.0;
    state
        .doubled()
        .map(|[a, b]| f64::from(b).mul_add(phi, f64::from(a)) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    fn value(g: Golden, embedding: usize) -> f64 {
        let g = if embedding == 0 {
            g
        } else {
            g.galois().unwrap()
        };
        g.value()
    }

    #[test]
    fn large_finite_lap_counts_keep_their_phase() {
        let read = Planes::new().read(Icosian::ONE);
        let periods = 30.0 * f64::from(2).powi(50);
        for laps in [periods, -periods] {
            assert_eq!(Planes::turned(read, laps), read);
        }
        // MAX = 2^1024 − 2^971 ≡ 16 − 8 (mod 30).
        for sign in [-1.0, 1.0] {
            assert_eq!(
                Planes::turned(read, sign * f64::MAX),
                Planes::turned(read, sign * 8.0)
            );
        }
        let back = Planes::turned(Planes::turned(read, -0.25), 0.25);
        for (a, b) in back.iter().flatten().zip(read.iter().flatten()) {
            assert!((a - b).abs() < 1e-14);
        }
    }

    #[test]
    fn one_tick_turns_each_plane_by_its_thirtieths() {
        let planes = Planes::new();
        // The identity sits on each plane's positive real axis.
        for [re, im] in planes.read(Icosian::ONE) {
            assert!(re > 0.1 && im.abs() < 1e-15, "{re} {im}");
        }
        // The 240 roots, units and their multiples by φ − 1, then signed
        // lattice points.
        let scale = Icosian::from_doubled([[-2, 2], [0, 0], [0, 0], [0, 0]]).unwrap();
        let mut states: Vec<Icosian> = Icosian::units().collect();
        states.extend(Icosian::units().map(|unit| unit.checked_mul(scale).unwrap()));
        assert_eq!(states.len(), 240);
        for roots in [[3, -1, 0, 2, -5, 4, 1, -2], [0, 7, -9, 0, 0, 1, 30, -4]] {
            states.push(Icosian::from_roots(roots, Chart::Tick).unwrap());
        }
        for state in states {
            let read = planes.read(state);
            let size = read.iter().flatten().fold(1.0f64, |a, b| a.max(b.abs()));
            let near = |a: [[f64; 2]; 4], b: [[f64; 2]; 4]| {
                a.iter()
                    .flatten()
                    .zip(b.iter().flatten())
                    .all(|(a, b)| (a - b).abs() < 1e-12 * size)
            };
            // A whole tick is the turn by one lap, and thirty return.
            let mut ticked = state;
            for lap in 1..=30 {
                ticked = ticked.tick().unwrap();
                let turned = Planes::turned(read, f64::from(lap));
                assert!(near(planes.read(ticked), turned), "{state:?} {lap}");
            }
            assert_eq!(ticked, state);
            // A share of a lap composes.
            let twice = Planes::turned(Planes::turned(read, 0.3), 0.7);
            assert!(near(twice, Planes::turned(read, 1.0)));
            // Each embedding's two planes carry its squared length: the
            // quaternion norm and its conjugate, five times which over
            // 4 + 2φ and its conjugate are the two port energies.
            let norm = state.norm();
            let fifths = state.port_energy_fifths();
            for embedding in 0..2 {
                let [a, b] = [read[2 * embedding], read[2 * embedding + 1]];
                let length = a[0] * a[0] + a[1] * a[1] + b[0] * b[0] + b[1] * b[1];
                let exact = value(norm, embedding);
                assert!((length - exact).abs() < 1e-12 * size * size, "{state:?}");
                let weight = value(Golden([4, 2]), embedding);
                let port = value(fifths[embedding], 0);
                assert!((port - weight * exact).abs() < 1e-9 * size * size);
            }
        }
    }
}

#[cfg(test)]
mod hopf;

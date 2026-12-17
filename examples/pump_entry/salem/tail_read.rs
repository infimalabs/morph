//! Two same-colour taps on the long arm of the plastic star T(1,2,∞) remove
//! both bound Coxeter modes from a full-lap read, while a centre pulse still
//! shows. Exact in `Z[ρ]`: every entry of either bound mode is a power of ρ.
use super::{Poly, star};
use morph::ring::Plastic;
use std::ops::{Add, Sub};

const RHO: f64 = Plastic::RHO;
/// The marked taps: tail depths 6 and 8, one colour.
const NEAR: usize = 6;
const FAR: usize = NEAR + 2;
/// Tail sites of the long cut, and the laps before the cut reaches the far tap.
const CUT: usize = 40;
const LAPS: usize = (CUT + 1 - FAR) / 2;

/// A site value in `Z[ρ]`; the lap only adds and subtracts.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Site(Plastic);

impl Add for Site {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self(Plastic(std::array::from_fn(|i| self.0.0[i] + other.0.0[i])))
    }
}

impl Sub for Site {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self(Plastic(std::array::from_fn(|i| self.0.0[i] - other.0.0[i])))
    }
}

impl Site {
    const ONE: Self = Self(Plastic([1, 0, 0]));

    /// Multiply by `ρᵏ` one exact tick at a time.
    fn shift(self, k: i32) -> Self {
        let step = if k < 0 {
            Plastic::checked_div_rho
        } else {
            Plastic::checked_mul_rho
        };
        Self(
            (0..k.unsigned_abs())
                .try_fold(self.0, |x, _| step(x))
                .unwrap(),
        )
    }

    fn times(self, k: i128) -> Self {
        Self(Plastic(self.0.0.map(|a| k * a)))
    }

    fn value(self) -> f64 {
        self.0.value()
    }
}

/// Depth of each node of `star([1, 2, n])`: the centre, the one-node arm, the
/// two-node arm, then the tail.
fn node_depths(n: usize) -> Vec<usize> {
    [0, 1, 1, 2].into_iter().chain(1..=n).collect()
}

/// The node at tail depth `d`.
const fn tail(d: usize) -> usize {
    3 + d
}

/// One Coxeter lap: odd depths reflect, then even depths.
fn lap<T: Copy + Default + Add<Output = T> + Sub<Output = T>>(
    rows: &[Poly],
    depths: &[usize],
    state: &mut [T],
) {
    for color in [1, 0] {
        for (i, depth) in depths.iter().enumerate() {
            if depth % 2 == color {
                let incident = rows[i]
                    .iter()
                    .zip(&*state)
                    .filter(|&(edge, _)| *edge == -1)
                    .fold(T::default(), |sum, (_, &a)| sum + a);
                state[i] = incident - state[i];
            }
        }
    }
}

/// The spatial read on one full-lap state: far tap minus `ρ⁻¹` times near tap.
fn read(state: &[Site]) -> Site {
    state[tail(FAR)] - state[tail(NEAR)].shift(-1)
}

/// The infinite-star Coxeter mode with multiplier `ρ` (`expanding`) or `ρ⁻¹`,
/// restricted to `n` tail sites. With `t = ρ^(−1/2)` and `μ = t + 1/t`, the
/// adjacency entries `1, 1/μ, μ/(μ² − 1), 1/(μ² − 1), tʲ` and the odd-depth
/// factor `μ/(1 + λ)` combine into powers of ρ, since `μ² − 1 = ρ⁴`,
/// `1 + ρ = ρ³` and `1 + ρ⁻¹ = ρ²`.
fn bound(n: usize, expanding: bool) -> Vec<Site> {
    let (one_arm, two_arm) = if expanding { (-3, -2) } else { (-2, -1) };
    let tail = (1..=n as i32).map(|j| match (j % 2, expanding) {
        (0, _) => -j / 2,
        (_, true) => -(j + 1) / 2,
        (_, false) => (1 - j) / 2,
    });
    [0, one_arm, two_arm, -4]
        .into_iter()
        .chain(tail)
        .map(|k| Site::ONE.shift(k))
        .collect()
}

/// Three of the expanding mode minus five of the contracting one.
fn mixture(n: usize) -> Vec<Site> {
    bound(n, true)
        .into_iter()
        .zip(bound(n, false))
        .map(|(up, down)| up.times(3) - down.times(5))
        .collect()
}

#[test]
fn two_same_colour_taps_remove_both_plastic_bound_modes() {
    let rows = star([1, 2, CUT]);
    let depths = node_depths(CUT);
    let laps = |mut state: Vec<Site>| -> Vec<Vec<Site>> {
        (0..=LAPS)
            .map(|k| {
                if k > 0 {
                    lap(&rows, &depths, &mut state);
                }
                state.clone()
            })
            .collect()
    };

    // Each mode is exact wherever the cut is not yet felt, and reads zero.
    for (expanding, multiplier) in [(true, 1), (false, -1)] {
        let history = laps(bound(CUT, expanding));
        for (k, state) in history.iter().enumerate() {
            for (i, &depth) in depths.iter().enumerate() {
                if depth + 2 * k <= CUT + 1 {
                    assert_eq!(state[i], history[0][i].shift(multiplier * k as i32));
                }
            }
            assert_eq!(read(state), Site::default());
        }
    }

    // Any mixture of the pair plus a centre pulse reads exactly as the pulse.
    let mut pulse = vec![Site::default(); depths.len()];
    pulse[0] = Site::ONE;
    let mixed = laps(
        mixture(CUT)
            .into_iter()
            .zip(&pulse)
            .map(|(m, &p)| m + p)
            .collect(),
    );
    let alone = laps(pulse);
    let reads: Vec<_> = alone.iter().map(|state| read(state)).collect();
    for (state, &expected) in mixed.iter().zip(&reads) {
        assert_eq!(read(state), expected);
    }

    // Silent before arrival, −ρ⁻¹ on arrival at lap three, then smaller,
    // while the near tap itself grows with the expanding mode the pulse feeds.
    assert!(reads[..3].iter().all(|&r| r == Site::default()));
    assert_eq!(reads[3], Site::ONE.shift(-1).times(-1));
    assert!(
        reads[4..]
            .iter()
            .all(|r| r.value().abs() < reads[3].value().abs())
    );
    assert!(alone[LAPS][tail(NEAR)].value() > 50.0);

    // A cut at tail depth n is first felt by the read at lap n − 3.
    for short in [FAR, 10, 14] {
        let (rows, depths) = (star([1, 2, short]), node_depths(short));
        let mut state = vec![Site::default(); depths.len()];
        state[0] = Site::ONE;
        let felt = (0..=LAPS).find(|&k| {
            if k > 0 {
                lap(&rows, &depths, &mut state);
            }
            read(&state) != reads[k]
        });
        assert_eq!(felt, Some(short - 3));
    }

    // The integer time filter F(S)R(S) also kills the pair at one tap, but
    // needs seven aligned laps.
    const FILTER: [i128; 7] = [1, 1, -1, -3, -1, 1, 1];
    let filtered = |history: &[Vec<Site>], k: usize| {
        FILTER
            .iter()
            .enumerate()
            .fold(Site::default(), |sum, (i, &c)| {
                sum + history[k + i][tail(NEAR)].times(c)
            })
    };
    let modes = laps(mixture(CUT));
    for k in 0..=LAPS - 6 {
        assert_eq!(filtered(&modes, k), Site::default());
    }
    assert_ne!(filtered(&alone, 0), Site::default());
}

#[test]
fn a_wrong_gain_or_a_native_finite_mode_leaves_a_tail_read() {
    let rows = star([1, 2, CUT]);
    let depths = node_depths(CUT);
    // Gain 3/4 in place of ρ⁻¹ ≈ 0.755 leaves the mode itself, scaled by ρ^±1
    // every lap.
    let wrong = |state: &[Site]| state[tail(FAR)].times(4) - state[tail(NEAR)].times(3);
    for (expanding, multiplier) in [(true, 1), (false, -1)] {
        let mut state = bound(CUT, expanding);
        let first = wrong(&state);
        assert_ne!(first, Site::default());
        for k in 1..=LAPS {
            lap(&rows, &depths, &mut state);
            assert_eq!(wrong(&state), first.shift(multiplier * k as i32));
        }
    }

    // A finite star's own growing mode is not the infinite one: the matched
    // read stays nonzero at every cut and shrinks as the cut moves out.
    let mut previous = f64::INFINITY;
    for n in [FAR, 14, 20, 30] {
        let (rows, depths) = (star([1, 2, n]), node_depths(n));
        let mut state = vec![1.0; depths.len()];
        let mut growth = 0.0;
        for _ in 0..400 {
            lap(&rows, &depths, &mut state);
            growth = state[0];
            state.iter_mut().for_each(|a| *a /= growth);
        }
        assert!(1.0 < growth && growth < RHO, "n = {n}: {growth}");
        let residual = state[tail(FAR)] - state[tail(NEAR)] / RHO;
        assert!(
            residual < 0.0 && -residual < previous,
            "n = {n}: {residual}"
        );
        previous = -residual;
    }
}

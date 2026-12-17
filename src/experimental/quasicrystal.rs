//! Plastic's fixed disk. The complex reading places a dot and the real
//! reading orders it. Increasing the count leaves earlier places unchanged.

use std::vec::Vec;

/// One algebraic integer and its place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dot<const D: usize> {
    /// Coefficients of 1, t, t², t³ respectively; unused powers are zero.
    pub coefficients: [i64; 4],
    /// Real and imaginary parts of the upper conjugate first if present,
    /// followed by the other real conjugate if present.
    pub place: [f64; D],
}

// Floors of 2^80 times ρ and ρ², padded to three axes for the window check.
const PLASTIC: [i128; 3] = [
    0x1_5320_b74e_ca44_adac_1788,
    0x1_c13f_a9a9_02a6_328f_434f,
    0,
];
const SCALE: i128 = 1 << 80;

fn plastic_imaginary() -> f64 {
    let t = PLASTIC[0] as f64 / SCALE as f64;
    (1.0 / t - t * t / 4.0).sqrt()
}

// The comparisons below fix the window and zoom the places instead.
#[cfg(test)]
const POWERS: [[i128; 3]; 3] = [
    [0x1_9e37_79b9_7f4a_7c15_f39c, 0, 0],
    PLASTIC,
    [
        0x1_3882_af30_2acd_39d9_bf08,
        0x1_7d7e_cdbb_cd22_9906_2bfe,
        0x1_d1b5_4a32_d192_ed03_9fdc,
    ],
];
#[cfg(test)]
use core::f64::consts::PI;
#[cfg(test)]
const VOLUME: [f64; 3] = [2.0, PI, 4.0 * PI / 3.0];

#[cfg(test)]
type Triple = [f64; 3];
#[cfg(test)]
fn inner(a: Triple, b: Triple) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
#[cfg(test)]
fn cross(a: Triple, b: Triple) -> Triple {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn constant(powers: [i128; 3], e: [i64; 3]) -> Option<i64> {
    let base: i128 = (0..3).map(|j| powers[j] * i128::from(e[j])).sum();
    let lo = base + e.iter().map(|&v| i128::from(v.min(0))).sum::<i128>();
    let hi = base + e.iter().map(|&v| i128::from(v.max(0))).sum::<i128>();
    // For a nonzero e both bounds are strict. Only zero has an integer reading.
    let floor = lo >> 80;
    (lo == hi || floor == ((hi - 1) >> 80)).then(|| -floor as i64)
}

#[cfg(test)]
/// The readings of the basis `1, t, …, t^D`, padded to three axes.
struct Frame {
    /// floor(2^80 t^j), j = 1..=D.
    powers: [i128; 3],
    /// The place of the whole number 1: one on each real-part axis.
    carries: Triple,
    /// The place of `t^j`, j = 1..=D, padded with identity axes.
    columns: [Triple; 3],
    /// The cofactors of `M`, whose columns are the places of `t^j` less
    /// the carried turn.
    cofactors: [Triple; 3],
    /// `|det M|`, the room one dot takes among the places.
    det: f64,
}

#[cfg(test)]
fn frame<const D: usize>() -> Frame {
    let powers = POWERS[D - 1];
    let t = powers[0] as f64 / SCALE as f64;
    let other = if D == 3 {
        let mut x = -1.0_f64;
        for _ in 0..8 {
            x -= (x.powi(4) - x - 1.0) / (4.0 * x.powi(3) - 1.0);
        }
        x
    } else {
        -1.0 / t
    };
    let (re, im) = match D {
        1 => (other, 0.0),
        2 => (-t / 2.0, plastic_imaginary()),
        _ => {
            let re = -(t + other) / 2.0;
            (re, (-1.0 / (t * other) - re * re).sqrt())
        }
    };
    embedding::<D>(powers, other, re, im)
}

#[cfg(test)]
fn embedding<const D: usize>(powers: [i128; 3], other: f64, re: f64, im: f64) -> Frame {
    let carries = [1., 0., f64::from(D == 3)];
    let mut columns = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
    let (mut x, mut y) = (1.0, 0.0);
    for (j, column) in columns[..D].iter_mut().enumerate() {
        (x, y) = (re * x - im * y, im * x + re * y);
        *column = [x, y, if D == 3 { other.powi(j as i32 + 1) } else { 0. }];
    }
    // M e is the place less its carried turn, padded with identity axes.
    let m: [Triple; 3] = core::array::from_fn(|j| {
        core::array::from_fn(|k| columns[j][k] - carries[k] * powers[j] as f64 / SCALE as f64)
    });
    let cofactors = [cross(m[1], m[2]), cross(m[2], m[0]), cross(m[0], m[1])];
    let det = inner(m[0], cofactors[0]).abs();
    Frame {
        powers,
        carries,
        columns,
        cofactors,
        det,
    }
}

/// First `count` places in increasing squared distance from zero, with
/// coefficient order breaking numerical ties. `D` is 1, 2 or 3. The common
/// zoom fits both the last place and the radius at bulk density. Thus growing
/// a prefix never changes an address or its unscaled place. Addresses are
/// integers; conjugate positions, distance comparisons and zoom use `f64`.
/// Returns `None` if the 80-bit window comparison cannot decide an address.
#[cfg(test)]
pub(crate) fn cover<const D: usize>(count: u32) -> Option<Vec<Dot<D>>> {
    const { assert!(D >= 1 && D <= 3) };
    through_window(count, frame::<D>())
}

/// Direct placements in a solid ball. The numbers distinguish the two
/// Salem laws by the absolute value of their discriminants.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Solid {
    /// `x⁴ − x − 1`.
    Quartic,
    /// `x⁴ − x³ − x² − x + 1`.
    Salem507,
    /// `x⁴ − 3x³ + 3x² − 3x + 1`.
    Salem275,
}

#[cfg(test)]
impl Solid {
    /// The same order, zoom and possible window refusal as [`cover`].
    pub fn cover(self, count: u32) -> Option<Vec<Dot<3>>> {
        let frame = match self {
            Self::Quartic => frame::<3>(),
            Self::Salem507 => salem::LAWS[0].frame(),
            Self::Salem275 => salem::LAWS[1].frame(),
        };
        through_window(count, frame)
    }
}

#[cfg(test)]
fn through_window<const D: usize>(count: u32, frame: Frame) -> Option<Vec<Dot<D>>> {
    if count == 0 {
        return Some(Vec::new());
    }
    let Frame {
        powers,
        carries,
        columns,
        cofactors,
        det,
    } = frame;
    let bulk = (f64::from(count) * det / VOLUME[D - 1]).powf(1.0 / D as f64);
    let mut reach = bulk + 2.;
    let mut found = Vec::new();
    loop {
        // Every accepted place of length <= reach has |M e| <= pad. Apply
        // the rows of M^-1 to bound *all* coefficients, not a guessed shell.
        let pad = reach + inner(carries, carries).sqrt();
        let limit: [i64; 3] = core::array::from_fn(|j| {
            if j < D {
                (pad * inner(cofactors[j], cofactors[j]).sqrt() / det).ceil() as i64
            } else {
                0
            }
        });
        for a in -limit[0]..=limit[0] {
            for b in -limit[1]..=limit[1] {
                for c in -limit[2]..=limit[2] {
                    let e = [a, b, c];
                    let k = constant(powers, e)?;
                    let place: [f64; D] = core::array::from_fn(|i| {
                        k as f64 * carries[i]
                            + a as f64 * columns[0][i]
                            + b as f64 * columns[1][i]
                            + c as f64 * columns[2][i]
                    });
                    let r2: f64 = place.iter().map(|x| x * x).sum();
                    if r2 <= reach * reach {
                        found.push((
                            r2,
                            Dot {
                                coefficients: [k, a, b, c],
                                place,
                            },
                        ));
                    }
                }
            }
        }
        if found.len() >= count as usize {
            break;
        }
        found.clear();
        reach *= 1.25;
    }
    found.sort_unstable_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then_with(|| a.1.coefficients.cmp(&b.1.coefficients))
    });
    found.truncate(count as usize);
    let zoom = bulk.max(found.last()?.0.sqrt());
    Some(
        found
            .into_iter()
            .map(|(_, mut dot)| {
                dot.place = dot.place.map(|x| x / zoom);
                dot
            })
            .collect(),
    )
}

/// The first `count` whole numbers of plastic's law in the closed unit disk,
/// starting at zero and ordered by their real reading. The complex reading
/// places each dot without zoom: a longer deal only appends dots.
///
/// The order uses the 80-bit powers. An integer norm decides membership
/// against the floor of the real reading. Returns `None` if the powers do
/// not settle a floor or the result cannot be allocated. Only the returned
/// coordinates use binary64; no rounded place decides a cut or a tie.
pub fn plastic_disk(count: u32) -> Option<Vec<Dot<2>>> {
    use crate::ring::Plastic;

    let mut dots = Vec::new();
    if count == 0 {
        return Some(dots);
    }
    // Two final rows of at most eight candidates each.
    dots.try_reserve_exact((count as usize).checked_add(16)?)
        .ok()?;
    let [rho, square, _] = PLASTIC;
    let im = plastic_imaginary();
    let reading = |dot: &Dot<2>| {
        let [a, b, c, _] = dot.coefficients.map(i128::from);
        a * SCALE + b * rho + c * square
    };

    // Write x + iy for the place and h for the real reading. Then
    // y = im (b − ρc), 2x = 2(a+c) − bρ − cρ², and
    // h = (3ρ²−1)c + x + 3ρy/(2 im). On the disk the last two terms
    // together have size < 4 by Cauchy-Schwarz, while 3ρ²−1 > 4.
    // Thus c starts at zero and only adjacent rows can interleave.
    // Each row has a dot: round b to the nearest ρc, then choose a
    // making |x| ≤ 1/2. So c never exceeds count, even with one extra row.
    for c in 0..=i128::from(count) {
        let before = dots.len();
        let mid = rho * c / SCALE;
        // 1/im < 1.79; truncating ρ shifts the centre by less than 2^-48.
        for b in mid - 1..=mid + 2 {
            let base = b * rho + c * square;
            let floor = -i128::from(constant(PLASTIC, [b as i64, c as i64, 0])?);
            // |x| ≤ 1 leaves two consecutive choices, except for b=c=0
            // where the third, −1, has a negative real reading.
            let first = floor.div_euclid(2) - c;
            for a in [first, first + 1] {
                // Norm = h (x²+y²). At h=0 only the origin is possible.
                if a + floor < 0 || Plastic([a, b, c]).norm()? > a + floor {
                    continue;
                }
                let x = (2 * (a + c) * SCALE - base) as f64 / (2 * SCALE) as f64;
                let y = (b * SCALE - rho * c) as f64 / SCALE as f64 * im;
                let dot = Dot {
                    coefficients: [a as i64, b as i64, c as i64, 0],
                    place: [x, y],
                };
                // A nonzero difference has norm at least one in magnitude
                // and placed length ≤ 2, hence a real gap ≥ 1/4. The error
                // in either key is at most (|b|+c)/2^80 < 2^-46.
                let key = a * SCALE + base;
                let mut at = dots.len();
                while at > 0 && reading(&dots[at - 1]) > key {
                    at -= 1;
                }
                dots.insert(at, dot);
            }
        }
        if before >= count as usize {
            break;
        }
    }
    dots.truncate(count as usize);
    Some(dots)
}

#[cfg(test)]
mod salem;
#[cfg(test)]
pub(crate) mod sextic;
#[cfg(test)]
mod tests;

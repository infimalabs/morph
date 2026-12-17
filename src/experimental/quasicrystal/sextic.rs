//! Whole numbers of a polygon with six real rests, placed by three of the
//! rests and windowed by the other three. A whole number is `x + ty` for
//! whole numbers `x` and `y` of the heptagon.
//! `docs/research/phase/twenty-one.md` proves the enlargement by the unit
//! and measures these deals beside the crystal: each is worse.

use super::{Triple, cross, inner};
use crate::cover;
use core::{array::from_fn, f64::consts::PI};
use std::vec::Vec;

/// `x⁶ − x⁵ − 6x⁴ + 6x³ + 8x² − 8x + 1`. Its rests are `2cos(2πk/21)` for
/// k = 1, 2, 4, 5, 8, 10, greatest first.
pub(crate) const TWENTY_ONE: [i64; 6] = [1, -8, 8, 6, -6, -1];
/// `x⁶ − 7x⁴ + 14x² − 7`. Its rests are `2cos(2πk/28)` for
/// k = 1, 3, 5, 9, 11, 13, greatest first.
pub(crate) const TWENTY_EIGHT: [i64; 6] = [-7, 0, 14, 0, -7, 0];

/// Three shown rests, each beside the windowed rest at which the
/// heptagon's number reads the same.
pub(crate) type Split = [(usize, usize); 3];
/// The 21-gon's rests that keep `√21`: k = 1, 4, 5 beside 8, 10, 2.
pub(crate) const ROOT: Split = [(0, 4), (2, 5), (3, 1)];
/// The 28-gon's rests that keep `√7`: k = 1, 3, 9 beside 13, 11, 5.
pub(crate) const ROOT_28: Split = [(0, 5), (1, 4), (3, 2)];

/// The heptagon's number `2cos(2π/7)` as a whole number of each polygon.
pub(crate) fn seven_in_21(t: f64) -> f64 {
    t * (t * t - 3.)
}

pub(crate) fn seven_in_28(t: f64) -> f64 {
    let s = t * t;
    s * (s - 4.) + 2.
}

fn length(v: Triple) -> f64 {
    inner(v, v).sqrt()
}

/// The room one whole number takes in all six readings: the product of
/// the differences of the rests.
pub(crate) fn room(rests: [f64; 6]) -> f64 {
    (0..6)
        .flat_map(|i| (0..i).map(move |j| (rests[i] - rests[j]).abs()))
        .product()
}

/// A polygon of six readings over the heptagon's three, dealt by the split
/// that keeps a square root: three readings place a whole number and the
/// other three must fall in a ball about zero. Multiplying by one unit
/// enlarges the places equally in every direction and shrinks the windowed
/// readings as much, so windows of radius `ρ` and `unit · ρ` keep the same
/// set at two sizes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Round {
    /// The 21-gon, placed by the readings that keep `√21`.
    TwentyOne,
    /// The 28-gon, placed by the readings that keep `√7`.
    TwentyEight,
}

impl Round {
    /// The unit that enlarges the deal: `(5 + √21)/2` and `8 + 3√7`.
    pub fn unit(self) -> f64 {
        match self {
            Self::TwentyOne => (5. + 21f64.sqrt()) / 2.,
            Self::TwentyEight => 8. + 3. * 7f64.sqrt(),
        }
    }

    /// The window radius at `share` of one unit range: from 1 for the
    /// 21-gon and from a quarter for the 28-gon, at share 0, to the unit
    /// times that at share 1.
    pub fn radius(self, share: f64) -> f64 {
        let radius = self.unit().powf(share);
        match self {
            Self::TwentyOne => radius,
            Self::TwentyEight => radius / 4.,
        }
    }

    /// The `count` whole numbers nearest zero by their three placing
    /// readings, among those whose other three readings lie within `radius`
    /// of zero, zoomed into the unit ball as [`super::cover`] zooms. Window
    /// and distance are decided in `f64`, so a whole number on the window's
    /// edge or two at one distance may fall either way.
    ///
    /// Returns `None` outside `0.25..=5.0`. This bounds the search in both
    /// sets of readings and contains a full unit range for either law.
    /// For a repeated deal, pass the fractional share to [`Self::radius`].
    pub fn ball(self, radius: f64, count: usize) -> Option<Vec<Triple>> {
        if !(0.25..=5.0).contains(&radius) {
            return None;
        }
        let (law, seven, split): (_, fn(f64) -> f64, _) = match self {
            Self::TwentyOne => (TWENTY_ONE, seven_in_21, ROOT),
            Self::TwentyEight => (TWENTY_EIGHT, seven_in_28, ROOT_28),
        };
        let rests = cover::real_rests(law)?;
        Some(direct(rests, seven, split, radius, count))
    }
}

/// [`Round::ball`] for any split of six `rests` into three shown and three
/// windowed. `x` and `y` are whole numbers of the heptagon, which `seven`
/// reads from `t` alike at both rests of each pair; such pairs are all the
/// whole numbers of the law.
pub(crate) fn direct(
    rests: [f64; 6],
    seven: fn(f64) -> f64,
    split: Split,
    radius: f64,
    count: usize,
) -> Vec<Triple> {
    if count == 0 {
        return Vec::new();
    }
    let shown = split.map(|(at, _)| rests[at]);
    let hidden = split.map(|(_, at)| rests[at]);
    // Row i reads a heptagon number at the i-th pair of rests.
    let v: [Triple; 3] = shown.map(|t| {
        let c = seven(t);
        [1., c, c * c]
    });
    let cofactors = [cross(v[1], v[2]), cross(v[2], v[0]), cross(v[0], v[1])];
    let det = inner(v[0], cofactors[0]);
    let inverse: [Triple; 3] = from_fn(|j| from_fn(|i| cofactors[i][j] / det));
    let apart: Triple = from_fn(|i| shown[i] - hidden[i]);
    let unit = 4. * PI / 3.;
    let bulk = (count as f64 * room(rests) / (unit * radius.powi(3)) / unit).cbrt();
    let half: Triple = inverse.map(|row| radius * length(row));
    let mut reach = 1.02 * bulk;
    loop {
        // A place is its windowed part, shorter than `radius`, plus the
        // lattice point `apart ∘ Vy`.
        let far = reach + radius;
        let limit: [i64; 3] =
            inverse.map(|row| (far * length(from_fn(|i| row[i] / apart[i]))).ceil() as i64);
        let mut found: Vec<(f64, Triple)> = Vec::new();
        for y0 in -limit[0]..=limit[0] {
            for y1 in -limit[1]..=limit[1] {
                for y2 in -limit[2]..=limit[2] {
                    let y = [y0, y1, y2].map(|k| k as f64);
                    let at: Triple = from_fn(|i| inner(v[i], y));
                    let lattice: Triple = from_fn(|i| apart[i] * at[i]);
                    if inner(lattice, lattice) > far * far {
                        continue;
                    }
                    let pull: Triple = from_fn(|i| hidden[i] * at[i]);
                    let [a, b, c] = from_fn(|j| {
                        let centre = -inner(inverse[j], pull);
                        (centre - half[j]).ceil() as i64..=(centre + half[j]).floor() as i64
                    });
                    for x0 in a {
                        for x1 in b.clone() {
                            for x2 in c.clone() {
                                let x = [x0, x1, x2].map(|k| k as f64);
                                let window: Triple = from_fn(|i| inner(v[i], x) + pull[i]);
                                if inner(window, window) >= radius * radius {
                                    continue;
                                }
                                let place: Triple = from_fn(|i| window[i] + lattice[i]);
                                let r2 = inner(place, place);
                                if r2 <= reach * reach {
                                    found.push((r2, place));
                                }
                            }
                        }
                    }
                }
            }
        }
        if found.len() >= count {
            found.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.partial_cmp(&b.1).unwrap()));
            found.truncate(count);
            let zoom = bulk.max(found[count - 1].0.sqrt());
            return found
                .into_iter()
                .map(|(_, p)| p.map(|x| x / zoom))
                .collect();
        }
        reach *= 1.25;
    }
}

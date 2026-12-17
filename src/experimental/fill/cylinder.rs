use super::cells;
use crate::experimental::bend::{Bend, Chart, Form};
use std::vec::Vec;

/// How far past the seam a first reading repeats dots, in spacings.
const NEAR: f64 = 16.0;

/// Each dot's reach on the plain cylinder, [`Chart::Cylinder`]: how far
/// along the surface the farthest point of its cell lies from it, in the
/// chart's units, in which the cylinder is 2 round and 2 high. The
/// greatest is the cylinder's largest hole. `shares` are the chart's: a
/// dot's turn round the cylinder, then its height.
///
/// The cylinder unrolls onto a strip without stretching, so a dot's cell
/// is its cell on the strip among the dots and each dot repeated every
/// whole turn to either side, bounded by the two rims. Distance is along
/// the surface. The straight chord through space, which
/// [`closest_pair`](super::closest_pair) reads on placed dots, is
/// shorter: two points `d ≤ 1` apart round the cylinder are
/// `(2/π)·sin(πd/2)` apart by the chord, short of `d` by less than the
/// share `π²d²/24` of it.
///
/// Read with the same cuts as [`cells`](super::cells()) on a sheet that
/// holds the dots and, past each side of the seam, the dots within 16
/// spacings of it once more, a spacing being `2/√n`. **Proved:** a dot
/// left out lies farther from a cell's own dot than those 16 spacings,
/// so if no cell reaches more than half that far, each point of each
/// cell is nearer its own dot than any dot left out. The reading is then
/// the one all the repeats would give. Where a cell reaches farther,
/// and at 1,024 dots or fewer, every dot is
/// repeated once to each side. **Proved:** that suffices for any dots,
/// since a cell lies within half a turn of its dot and the nearest repeat
/// of any dot to a point that close is one of those three.
///
/// Each share is rounded once more as it is moved onto the sheet. Dots
/// that coincide there share a reach. A reach is read from its cell's
/// corners as they are cut, before [`cells`](super::cells()) joins those
/// within 2⁻⁴⁰ units round and up to draw an outline. So a cell too thin
/// to outline still has its reach, not zero: even a thin strip can run
/// from rim to rim. In exact geometry every dot has positive reach,
/// since a neighbourhood of the dot lies in its cell. `None` for a share
/// outside `[0, 1]` or not finite, or a cut leaving no corners.
///
/// ```
/// use morph::experimental::fill::cylinder_radii;
///
/// // One dot at mid-height has the whole cylinder: the farthest points
/// // are half a turn round, on either rim.
/// let alone = cylinder_radii(&[[0.25, 0.5]]).unwrap();
/// assert!((alone[0] - 2.0_f64.sqrt()).abs() <= 1e-12);
/// // Two dots opposite each other share it: each reaches a quarter of
/// // the way round, on either rim.
/// let pair = cylinder_radii(&[[0.0, 0.5], [0.5, 0.5]]).unwrap();
/// assert!(pair.iter().all(|r| (r - 1.25_f64.sqrt()).abs() <= 1e-12));
/// ```
#[must_use]
pub fn cylinder_radii(shares: &[[f64; 2]]) -> Option<Vec<f64>> {
    let near = NEAR * 2.0 / (shares.len() as f64).sqrt();
    if near < 1.0 {
        let reaches = repeated(shares, near, 0.5)?;
        if reaches.iter().all(|reach| 2.0 * reach <= near) {
            return Some(reaches);
        }
    }
    repeated(shares, 2.0, 0.25)
}

/// The reaches with each dot within `near` of the seam repeated once past
/// it, read on a sheet `scale` times the strip's size, which must hold
/// the strip and `near` to either side.
pub(super) fn repeated(shares: &[[f64; 2]], near: f64, scale: f64) -> Option<Vec<f64>> {
    let whole = |share: f64| (0.0..=1.0).contains(&share);
    if !shares
        .iter()
        .all(|&[turn, height]| whole(turn) && whole(height))
    {
        return None;
    }
    let sheet = Form::of(Chart::Line).bent(Bend::Sheet, scale).prepare()?;
    // A place `x` round the strip, which runs from −1 to 1, as the
    // sheet's first share.
    let moved = |x: f64, height: f64| [(scale * x + 1.0) / 2.0, height];
    let round = |turn: f64| 2.0 * turn - 1.0;
    let mut sites: Vec<_> = (shares.iter())
        .map(|&[turn, height]| moved(round(turn), height))
        .collect();
    for &[turn, height] in shares {
        let x = round(turn);
        if x >= 1.0 - near {
            sites.push(moved(x - 2.0, height));
        }
        if x <= near - 1.0 {
            sites.push(moved(x + 2.0, height));
        }
    }
    let mut radii = cells::sheet_radii(&sheet, &sites, shares.len())?;
    for radius in &mut radii {
        *radius /= scale;
    }
    Some(radii)
}

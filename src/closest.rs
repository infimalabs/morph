//! The closest pair of a finite point set.

use std::{vec, vec::Vec};

const GRID_MARGIN: f64 = 1e-9;

/// Points to a cell, counted over the cells that hold any, past which the
/// cells are made finer before any pair is compared.
const CROWD: usize = 4;

fn initial_side(extent: f64, cells_across: f64) -> f64 {
    // Coarsen very long axes rather than use indices too large for GRID_MARGIN.
    extent / cells_across.min((1 << 20) as f64)
}

// Distances compared on this thread, for the tests that bound them.
#[cfg(test)]
std::thread_local! {
    static COMPARED: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// Count `pairs` more comparisons in a test build.
#[inline]
fn compared(pairs: usize) {
    #[cfg(test)]
    COMPARED.with(|sum| sum.set(sum.get() + pairs));
    #[cfg(not(test))]
    let _ = pairs;
}

/// The minimum non-periodic Euclidean distance (in `f64`) between two entries
/// with finite coordinates: zero for a repeat, infinity if fewer than two
/// entries exist or the minimum overflows. Grid pruning is conservative;
/// when the grid is unsuitable, compare all pairs. Points gathered onto a
/// sheet or a line, which leave most of their box empty, get cells as fine
/// as the points that fill a box do.
/// Returns NaN for a nonfinite coordinate.
#[must_use]
pub fn closest_pair<const D: usize>(points: &[[f64; D]]) -> f64 {
    let Some(&first) = points.first() else {
        return f64::INFINITY;
    };
    let (mut low, mut high) = (first, first);
    for p in points {
        for k in 0..D {
            if !p[k].is_finite() {
                return f64::NAN;
            }
            low[k] = low[k].min(p[k]);
            high[k] = high[k].max(p[k]);
        }
    }
    let extent = (0..D).map(|k| high[k] - low[k]).fold(0.0, f64::max);
    if points.len() < 2 || extent == 0.0 {
        return if points.len() < 2 { f64::INFINITY } else { 0.0 };
    }
    // About one point per cell of the bounding cube. If the stencil would
    // cost more than comparing every point, don't build the grid.
    let stencil = 3_usize.checked_pow(D.try_into().unwrap_or(u32::MAX));
    let mut side = initial_side(extent, (points.len() as f64).powf(1.0 / D as f64));
    // Points on a sheet or a line crowd the few cells of that cube they
    // reach: the cells are made finer, twice at most and never past the
    // finest GRID_MARGIN allows, before the first pairs are compared.
    let mut finest = Some((initial_side(extent, f64::INFINITY), 2));
    while let Some(stencil) = stencil.filter(|&s| s <= points.len() && side.is_normal()) {
        let least = match neighbours(points, low, high, side, stencil, finest.map(|f| f.0)) {
            Some(Found::Least(least)) => least,
            Some(Found::Crowded(finer)) => {
                side = finer;
                finest = finest.and_then(|(floor, left)| (left > 1).then_some((floor, left - 1)));
                continue;
            }
            None => break,
        };
        finest = None;
        // In cell units, rounding the subtraction and division in (x-low)/side
        // costs at most 2ε per cell per endpoint. No axis has more than 2^20
        // cells across, and 4ε(2^20+1) < GRID_MARGIN; widening only reduces
        // this bound.
        if least < side * (1.0 - GRID_MARGIN) {
            return least;
        }
        if side >= extent {
            // All pairs were in range. Squaring may still have overflowed.
            if least.is_finite() {
                return least;
            }
            break;
        }
        side = if least.is_finite() {
            least * (1.0 + 1e-6)
        } else {
            2.0 * side
        };
    }
    all_pairs(points)
}

/// Which points have another nearer than `reach`, by the Euclidean
/// distance in `f64`: `true` at each such point. None is marked when
/// `reach` is not positive, and a point with a coordinate that is not a
/// number never is.
#[must_use]
pub fn crowded<const D: usize>(points: &[[f64; D]], reach: f64) -> Vec<bool> {
    let mut marks = vec![false; points.len()];
    let Some(&first) = points.first() else {
        return marks;
    };
    if reach.is_nan() || reach <= 0.0 {
        return marks;
    }
    let near = |p: &[f64; D], q: &[f64; D]| distance(p, q) < reach;
    let (mut low, mut high) = (first, first);
    for p in points {
        for k in 0..D {
            low[k] = low[k].min(p[k]);
            high[k] = high[k].max(p[k]);
        }
    }
    // Cells wider than `reach` by GRID_MARGIN, so a point's near neighbours
    // lie in its own cell or the cells round it. They are widened until no
    // axis has more than 2^20 of them, the most the margin covers, and
    // there are at most eight to a point.
    let most = points.len().saturating_mul(8);
    let mut side = reach * (1.0 + GRID_MARGIN);
    let sides: [usize; D] = loop {
        let sides: [usize; D] =
            core::array::from_fn(|k| (((high[k] - low[k]) / side) as usize).saturating_add(1));
        let cells = sides.iter().try_fold(1_usize, |n, &s| n.checked_mul(s));
        if sides.iter().all(|&s| s <= 1 << 20) && cells.is_some_and(|cells| cells <= most) {
            break sides;
        }
        side *= 2.0;
    };
    let cell = |p: &[f64; D]| -> [usize; D] {
        core::array::from_fn(|k| (((p[k] - low[k]) / side) as usize).min(sides[k] - 1))
    };
    let index = |c: [usize; D]| (0..D).fold(0, |at, k| at * sides[k] + c[k]);
    // A counting sort: each cell's points end where the next cell's start.
    let mut starts = vec![0_usize; sides.iter().product::<usize>() + 1];
    for p in points {
        starts[index(cell(p))] += 1;
    }
    let mut sum = 0;
    for start in &mut starts {
        sum += *start;
        *start = sum;
    }
    let mut sorted = vec![0_usize; points.len()];
    for (i, p) in points.iter().enumerate().rev() {
        let at = index(cell(p));
        starts[at] -= 1;
        sorted[starts[at]] = i;
    }
    // In cell units the two rounded positions cost less than GRID_MARGIN
    // together (at most 2^20 cells per axis, as in closest_pair). On a
    // sheet, widening can leave most faces farther away than the reach.
    let radius = reach / side + GRID_MARGIN;
    for &i in &sorted {
        if marks[i] {
            continue;
        }
        let p = &points[i];
        let mut first = [0; D];
        let mut last = [0; D];
        for k in 0..D {
            let x = (p[k] - low[k]) / side;
            first[k] = (x - radius) as usize;
            last[k] = ((x + radius) as usize).min(sides[k] - 1);
        }
        // Adjacent cells along the last axis form one contiguous run.
        let outer = D.saturating_sub(1);
        let width = if D == 0 {
            1
        } else {
            last[outer] - first[outer] + 1
        };
        let mut key = first;
        loop {
            let at = index(key);
            let held = &sorted[starts[at]..starts[at + width]];
            if let Some(&j) = held.iter().find(|&&j| j != i && near(p, &points[j])) {
                marks[i] = true;
                marks[j] = true;
                break;
            }
            let Some(k) = (0..outer).rev().find(|&k| key[k] < last[k]) else {
                break;
            };
            key[k] += 1;
            key[k + 1..outer].copy_from_slice(&first[k + 1..outer]);
        }
    }
    marks
}

// Scale only the difference whose square lost range. Scaling the whole
// cloud by its largest coordinate can erase a close pair elsewhere.
fn distance<const D: usize>(p: &[f64; D], q: &[f64; D]) -> f64 {
    let squared: f64 = (0..D).map(|k| (p[k] - q[k]).powi(2)).sum();
    if squared.is_normal() || squared.is_nan() {
        return squared.sqrt();
    }
    let scale = (0..D).map(|k| (p[k] - q[k]).abs()).fold(0.0, f64::max);
    if scale == 0.0 || scale.is_infinite() {
        return scale;
    }
    scale
        * (0..D)
            .map(|k| ((p[k] - q[k]) / scale).powi(2))
            .sum::<f64>()
            .sqrt()
}

fn all_pairs<const D: usize>(points: &[[f64; D]]) -> f64 {
    let mut best = f64::INFINITY;
    for (i, p) in points.iter().enumerate() {
        for (examined, q) in points[..i].iter().enumerate() {
            let gap = distance(p, q);
            if gap == 0.0 {
                compared(examined + 1);
                return 0.0;
            }
            best = best.min(gap);
        }
        compared(i);
    }
    best
}

/// What one grid of cells found.
enum Found {
    /// The closest pair among points in the same or adjacent cells.
    Least(f64),
    /// More than [`CROWD`] points to a cell that holds any: the side at
    /// which a cell would hold about one.
    Crowded(f64),
}

/// The closest pair among points in the same or adjacent cells of side
/// `side`, by a counting sort into the grid over `[low, high]`. With a
/// `finest` side, a grid whose cells are crowded is not searched: the finer
/// side its points ask for is returned, no less than `finest`.
fn neighbours<const D: usize>(
    points: &[[f64; D]],
    low: [f64; D],
    high: [f64; D],
    side: f64,
    stencil: usize,
    finest: Option<f64>,
) -> Option<Found> {
    let count = points.len();
    let sides: [usize; D] = core::array::from_fn(|k| ((high[k] - low[k]) / side) as usize + 1);
    let cell = |p: &[f64; D]| -> [usize; D] {
        core::array::from_fn(|k| (((p[k] - low[k]) / side) as usize).min(sides[k] - 1))
    };
    // A grid of few enough cells is held whole. Finer cells over gathered
    // points are mostly empty and too many to hold: those that hold a point
    // are numbered as they are met, and a table hashed by cell holds one
    // more than each one's number. It is at least twice the points long, so
    // a free slot always ends a search.
    let whole = (sides.iter())
        .try_fold(1_usize, |n, &s| n.checked_mul(s))
        .filter(|&cells| cells <= count.saturating_mul(8));
    let mut met: Vec<[usize; D]> = Vec::new();
    let mut table: Vec<u32> = match whole {
        Some(_) => Vec::new(),
        None if u32::try_from(count).is_err() => return None,
        None => vec![0; count.checked_mul(2)?.checked_next_power_of_two()?],
    };
    let index = |c: [usize; D]| (0..D).fold(0, |at, k| at * sides[k] + c[k]);
    // Where the table holds cell `c`'s number, or the free slot where it
    // would.
    let slot = |table: &[u32], met: &[[usize; D]], c: [usize; D]| {
        let mixed = c.iter().fold(0_u64, |mixed, &x| {
            (mixed.rotate_left(5) ^ x as u64).wrapping_mul(0x517c_c1b7_2722_0a95)
        });
        let mut at = (mixed >> 32) as usize & (table.len() - 1);
        while table[at] != 0 && met[table[at] as usize - 1] != c {
            at = (at + 1) & (table.len() - 1);
        }
        at
    };
    let mut starts = vec![0_usize; whole.unwrap_or(0).checked_add(1)?];
    for p in points {
        let c = cell(p);
        let at = if whole.is_some() {
            index(c)
        } else {
            let at = slot(&table, &met, c);
            if table[at] == 0 {
                met.push(c);
                starts.push(0);
                table[at] = met.len() as u32;
            }
            table[at] as usize - 1
        };
        starts[at] += 1;
    }
    if let Some(finer) = finest.and_then(|finest| finer_side(&sides, &starts, count, side, finest))
    {
        return Some(Found::Crowded(finer));
    }
    for i in 1..starts.len() {
        starts[i] += starts[i - 1];
    }
    let at = |c: [usize; D]| {
        if whole.is_some() {
            return Some(index(c));
        }
        (table[slot(&table, &met, c)] as usize).checked_sub(1)
    };
    let mut sorted = vec![[0.0; D]; count];
    // Scatter backward from each cell's end, keeping input order within
    // the cell. The final entry stays at count, the last cell's end.
    for p in points.iter().rev() {
        let at = at(cell(p))?;
        starts[at] -= 1;
        sorted[starts[at]] = *p;
    }
    search_cells(&sorted, &starts, &sides, stencil, cell, at)
}

fn finer_side<const D: usize>(
    sides: &[usize; D],
    starts: &[usize],
    count: usize,
    side: f64,
    finest: f64,
) -> Option<f64> {
    let held = starts.iter().filter(|&&points| points > 0).count();
    if count <= CROWD * held {
        return None;
    }
    // Points filling a set of some dimension hold about the cells
    // across to that power, and a side smaller by the points to a cell
    // to one over it leaves one to a cell.
    let across = sides.iter().copied().max().unwrap_or(1);
    let dimension = if across > 1 {
        ((held as f64).ln() / (across as f64).ln()).clamp(1.0, D as f64)
    } else {
        1.0
    };
    let finer = (side * (held as f64 / count as f64).powf(1.0 / dimension)).max(finest);
    (finer < 0.75 * side).then_some(finer)
}

fn search_cells<const D: usize>(
    sorted: &[[f64; D]],
    starts: &[usize],
    sides: &[usize; D],
    stencil: usize,
    cell: impl Fn(&[f64; D]) -> [usize; D],
    at: impl Fn([usize; D]) -> Option<usize>,
) -> Option<Found> {
    let mut least = f64::INFINITY;
    for (i, p) in sorted.iter().enumerate() {
        let home = cell(p);
        // Each pair once: of two adjacent cells one is searched from the
        // other, and a cell's own points each against those after it.
        'near: for near in stencil / 2..stencil {
            let (mut key, mut rest) = (home, near);
            for k in 0..D {
                key[k] = match (key[k] + rest % 3).checked_sub(1) {
                    Some(x) if x < sides[k] => x,
                    _ => continue 'near,
                };
                rest /= 3;
            }
            let Some(at) = at(key) else {
                continue;
            };
            let from = if near == stencil / 2 {
                i + 1
            } else {
                starts[at]
            };
            let later = &sorted[from..starts[at + 1]];
            for (examined, q) in later.iter().enumerate() {
                let squared: f64 = (0..D).map(|k| (p[k] - q[k]).powi(2)).sum();
                // Distinct coordinates can also square to zero by underflow.
                if squared == 0.0 && p == q {
                    compared(examined + 1);
                    return Some(Found::Least(0.0));
                }
                least = least.min(squared);
            }
            compared(later.len());
        }
    }
    // Recover distances whose squares lost precision by scaling in all_pairs.
    if least < f64::MIN_POSITIVE {
        return None;
    }
    Some(Found::Least(least.sqrt()))
}

#[cfg(test)]
mod tests {
    use super::{closest_pair, crowded};
    use std::{vec, vec::Vec};

    #[test]
    fn the_same_unit_pairs_can_hide_a_closer_neighbour() {
        // Work in quarter units so every squared distance is an integer.
        for x in [12_i32, 1] {
            let sites = [[0, 0], [4, 0], [0, 4], [-4, 0], [0, -4], [x, 0]];
            let mut units = Vec::new();
            let mut nearest = [i32::MAX; 6];
            for (i, [a, b]) in sites.into_iter().enumerate() {
                for (j, [c, d]) in sites[..i].iter().copied().enumerate() {
                    let squared = (a - c).pow(2) + (b - d).pow(2);
                    if squared == 16 {
                        units.push((j, i));
                    }
                    nearest[i] = nearest[i].min(squared);
                    nearest[j] = nearest[j].min(squared);
                }
            }
            assert_eq!(units, [(0, 1), (0, 2), (0, 3), (0, 4)]);
            let points = sites.map(|p| p.map(|v| f64::from(v) / 4.0));
            let minimum = *nearest.iter().min().unwrap();
            assert_eq!(minimum, if x == 12 { 16 } else { 1 });
            assert_eq!(closest_pair(&points), f64::from(minimum).sqrt() / 4.0);
            assert_eq!(crowded(&points, 1.0), nearest.map(|d| d < 16));
        }
    }

    #[test]
    fn long_axes_keep_close_pairs_within_the_adjacent_cell_search() {
        // Ask for over four million cells without constructing the point set.
        let extent = 37.0;
        let side = super::initial_side(extent, (1 << 23) as f64);
        let index_error = 4.0 * f64::EPSILON * (extent / side + 1.0);
        assert!(index_error < super::GRID_MARGIN);
    }

    fn brute<const D: usize>(points: &[[f64; D]]) -> f64 {
        let mut least = f64::INFINITY;
        for (i, p) in points.iter().enumerate() {
            for q in &points[..i] {
                least = least.min((0..D).map(|k| (p[k] - q[k]).powi(2)).sum());
            }
        }
        least.sqrt()
    }

    fn scatter<const D: usize>(seed: u64, count: usize, scale: [f64; D]) -> Vec<[f64; D]> {
        let mut state = seed;
        let mut next = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 11) as f64 / (1_u64 << 53) as f64
        };
        (0..count)
            .map(|_| core::array::from_fn(|k| scale[k] * next()))
            .collect()
    }

    #[test]
    fn agrees_with_every_pair_in_two_and_three_dimensions() {
        for seed in 0..200 {
            let count = 2 + seed as usize % 60;
            let flat = scatter(seed, count, [1.0, 0.01 + seed as f64]);
            assert_eq!(closest_pair(&flat), brute(&flat), "{seed}");
            let solid = scatter(seed, count, [3.0, 1.0, 1e-3]);
            assert_eq!(closest_pair(&solid), brute(&solid), "{seed}");
        }
    }

    #[test]
    fn crowded_marks_agree_with_every_pair() {
        fn agree<const D: usize>(points: &[[f64; D]], reach: f64) {
            let near = |p: &[f64; D], q: &[f64; D]| {
                let squared: f64 = (0..D).map(|k| (p[k] - q[k]).powi(2)).sum();
                squared.sqrt() < reach
            };
            let every: Vec<bool> = (0..points.len())
                .map(|i| (0..points.len()).any(|j| j != i && near(&points[i], &points[j])))
                .collect();
            assert_eq!(crowded(points, reach), every, "{D}D, reach {reach}");
        }
        // Spread and gathered points, one of them given twice; the least
        // reach makes the cells wider than it.
        for seed in 0..10 {
            let (mut solids, mut flats) = gathered(seed, 200);
            solids[0].push(solids[0][7]);
            flats[0].push(flats[0][7]);
            for reach in [1e-9, 0.02, 0.1, 0.3, 2.0] {
                solids.iter().for_each(|points| agree(points, reach));
                flats.iter().for_each(|points| agree(points, reach));
            }
        }
        // A one-cell axis, and a chain whose last point can only use an
        // already marked neighbour. The last link crosses a cell face.
        for gap in [1.0_f64.next_down(), 1.0, 1.0_f64.next_up()] {
            agree(&[[-0.5, 2.0], [0.0, 2.0], [gap, 2.0]], 1.0);
        }
        // A large extent forces wider cells; the pair straddles a face.
        let face = 16.0 * (1.0 + super::GRID_MARGIN);
        agree(&[[0.0], [face - 0.25], [face + 0.5], [400.0]], 1.0);
        agree(&[[0.0; 64], [0.5; 64], [0.5; 64]], 1.0);
        agree(&[[], []], 1.0);
        // A pair exactly `reach` apart is not crowded, and no reach of zero
        // crowds a repeat.
        assert_eq!(crowded(&[[0.0], [1.0], [1.5]], 1.0), [false, true, true]);
        assert_eq!(crowded(&[[0.5, 0.5]; 3], f64::MIN_POSITIVE), [true; 3]);
        assert_eq!(crowded(&[[0.5, 0.5]; 3], 0.0), [false; 3]);
        assert_eq!(crowded::<3>(&[], 1.0), [false; 0]);
    }

    #[test]
    fn one_step_either_side_of_a_tie_matches_all_pairs() {
        fn check(points: &[[f64; 2]; 9]) {
            // One nearest distance per input index, even when several pairs tie.
            let mut nearest = [f64::INFINITY; 9];
            for (i, &[x, y]) in points.iter().enumerate() {
                for (j, &[u, v]) in points[..i].iter().enumerate() {
                    let gap = ((x - u).powi(2) + (y - v).powi(2)).sqrt();
                    nearest[i] = nearest[i].min(gap);
                    nearest[j] = nearest[j].min(gap);
                }
            }
            let least = nearest.into_iter().fold(f64::INFINITY, f64::min);
            assert_eq!(closest_pair(points), least, "{points:?}");
            for (i, gap) in nearest.into_iter().enumerate() {
                if nearest[..i].contains(&gap) {
                    continue;
                }
                for reach in [gap.next_down(), gap, gap.next_up()] {
                    assert_eq!(
                        crowded(points, reach),
                        nearest.map(|d| d < reach),
                        "{points:?}, reach {reach:?}"
                    );
                }
            }
        }

        // Nine sites reach the 2-D grid. Keep the three adjacent x values
        // from the squeezed chord check, with six distant sites on the line.
        let square = core::array::from_fn(|i| [(i % 3) as f64, (i / 3) as f64]);
        let line = core::array::from_fn(|i| [i as f64, 0.4]);
        let mut squeezed = line;
        squeezed[0][0] = 0.3;
        squeezed[1][0] = 0.3_f64.next_down();
        squeezed[2][0] = 0.3_f64.next_up();
        for mut points in [square, line, squeezed] {
            check(&points);
            for i in 0..points.len() {
                for axis in 0..2 {
                    let x = points[i][axis];
                    for step in [x.next_down(), x.next_up()] {
                        points[i][axis] = step;
                        check(&points);
                    }
                    points[i][axis] = x;
                }
            }
        }
    }

    #[test]
    fn rounding_a_south_pole_address_can_create_a_repeat() {
        let step = f64::from_bits(1);
        let rays = [[0.0, 0.0, -1.0], [step, 0.0, -1.0]];
        // From the north pole the exact second x is step/(sqrt(1+step²)+1).
        // Even its upper bound step/2 rounds to zero.
        let projected = [[0.0, 0.0], [step / 2.0, 0.0]];
        assert_eq!(closest_pair(&rays), step);
        assert_eq!(crowded(&rays, step), [false; 2]);
        assert_eq!(closest_pair(&projected), 0.0);
        assert_eq!(crowded(&projected, step), [true; 2]);
    }

    #[test]
    fn crowded_keeps_strict_ties_when_squares_lose_range() {
        for gap in [1e-200, 1e-160, 1e200, f64::from_bits(1)] {
            let pair = [[0.0], [gap]];
            assert_eq!(crowded(&pair, gap), [false; 2]);
            assert_eq!(crowded(&pair, 2.0 * gap), [true; 2]);
            let diagonal = [[0.0, 0.0], [gap, gap]];
            assert_eq!(crowded(&diagonal, gap), [false; 2]);
            assert_eq!(crowded(&diagonal, 2.0 * gap), [true; 2]);
        }
        let points = [[f64::NAN], [0.0], [1e-200], [1e200]];
        assert_eq!(crowded(&points, 2e-200), [false, true, true, false]);
    }

    /// Four sets of points in `D` dimensions.
    type Sets<const D: usize> = [Vec<[f64; D]>; 4];

    /// Points spread through a cube or a square, and the same count gathered
    /// onto sheets and lines: flat to an axis, tilted, and curved.
    fn gathered(seed: u64, count: usize) -> (Sets<3>, Sets<2>) {
        let on = scatter(3 * seed + 2, count, [1.0, 1.0]);
        let along = scatter(3 * seed + 3, count, [1.0]);
        let turn = |t: f64| (core::f64::consts::TAU * t).sin_cos();
        (
            [
                scatter(3 * seed + 1, count, [1.0; 3]),
                on.iter().map(|&[u, v]| [u, 0.5, v]).collect(),
                on.iter().map(|&[u, v]| [u, v, 0.3 * u + 0.7 * v]).collect(),
                (on.iter())
                    .map(|&[u, v]| {
                        let ((s, c), z) = (turn(u), 2.0 * v - 1.0);
                        let wide = (1.0 - z * z).sqrt();
                        [wide * c, wide * s, z]
                    })
                    .collect(),
            ],
            [
                on.clone(),
                along.iter().map(|&[t]| [t, 0.25]).collect(),
                along.iter().map(|&[t]| [t, 0.37 * t]).collect(),
                along.iter().map(|&[t]| <[f64; 2]>::from(turn(t))).collect(),
            ],
        )
    }

    /// The distance and the number of comparisons from the same search.
    fn measured<const D: usize>(points: &[[f64; D]]) -> (f64, usize) {
        super::COMPARED.with(|sum| sum.set(0));
        let distance = closest_pair(points);
        (distance, super::COMPARED.with(core::cell::Cell::get))
    }

    #[test]
    fn one_more_site_in_a_crowded_grid_keeps_the_work_local() {
        fn check<const D: usize>(points: &[[f64; D]]) {
            let n = points.len();
            assert_eq!(closest_pair(&points[..n - 1]), 1.0);
            let (distance, pairs) = measured(points);
            assert_eq!(distance, 0.5);
            assert!(pairs <= 4 * n, "{D}D: {pairs} comparisons for {n} points");
        }
        // At unit spacing the initial line has 20 sites in five occupied
        // cells; the two rows of the sheet have 32 in eight. Adding a
        // half-step changes the closest pair and fills no new cell.
        let mut line = [[0.5, 0.0]; 21];
        for (i, p) in line[..20].iter_mut().enumerate() {
            p[0] = i as f64;
        }
        let mut sheet = [[0.5, 0.0, 0.0]; 33];
        for (i, p) in sheet[..32].iter_mut().enumerate() {
            *p = [(i % 16) as f64, (15 * (i / 16)) as f64, 0.0];
        }
        check(&line);
        check(&sheet);
    }

    #[test]
    #[ignore = "production-count replay: cargo test --release gathered_points_cost -- --ignored"]
    fn gathered_points_cost_few_more_comparisons_than_spread_ones() {
        // Cells are made finer until those that hold a point hold four at
        // most on average, and spread points lie about one to a cell: a
        // line searches three cells where a square searches nine, a sheet
        // nine where a cube searches twenty-seven.
        let ([solid, mut sheets @ ..], [flat, lines @ ..]) = gathered(0, 131_072);
        let (solid, flat) = (measured(&solid).1, measured(&flat).1);
        for (which, sheet) in sheets.iter().enumerate() {
            let sheet = measured(sheet).1;
            assert!(sheet <= 2 * solid, "sheet {which}: {sheet}, {solid}");
        }
        for (which, line) in lines.iter().enumerate() {
            let line = measured(line).1;
            assert!(line <= 2 * flat, "line {which}: {line}, {flat}");
        }
        // One point given twice is found by the grid that holds it, not by
        // comparing every pair.
        let twice = &mut sheets[1];
        twice.push(twice[twice.len() / 2]);
        let (distance, comparisons) = measured(twice);
        assert_eq!(distance, 0.0);
        assert!(comparisons <= 2 * solid, "{comparisons}, {solid}");
    }

    #[test]
    fn a_coincident_group_stops_the_search_but_underflow_is_not_a_repeat() {
        // Nine entries are the first count eligible for the 2-D grid.
        let mut group = [[0.0, 0.0]; 9];
        group[0] = [1.0, 0.0];
        let (distance, comparisons) = measured(&group);
        assert_eq!(distance, 0.0);
        assert!(comparisons <= group.len());

        let mut distinct = [[0.0]; 16];
        for (i, p) in distinct.iter_mut().enumerate().skip(2) {
            p[0] = i as f64;
        }
        distinct[1] = [1e-200];
        assert_eq!(closest_pair(&distinct), 1e-200);
    }

    #[test]
    fn gathered_and_repeated_points_agree_with_every_pair() {
        fn agree<const D: usize>(seed: u64, sets: &Sets<D>) {
            for (which, points) in sets.iter().enumerate() {
                assert_eq!(closest_pair(points), brute(points), "{seed}: {which}");
                if seed > 0 {
                    continue;
                }
                // One point given twice, and every point given eight times.
                let mut twice = points.clone();
                twice.push(points[points.len() / 2]);
                assert_eq!(closest_pair(&twice), 0.0, "{which}");
                let often: Vec<_> = points.iter().flat_map(|&p| [p; 8]).collect();
                assert_eq!(closest_pair(&often), 0.0, "{which}");
            }
        }
        for seed in 0..20 {
            let (solids, flats) = gathered(seed, if seed == 0 { 2_000 } else { 600 });
            agree(seed, &solids);
            agree(seed, &flats);
        }
    }

    #[test]
    fn a_grid_finds_the_closest_pair_of_the_same_and_adjacent_cells() {
        // Side one makes the cell coordinates readable. With two points a
        // 4×2×2 grid fits whole; a wider bounding box forces sparse lookup.
        for high in [[3.5, 1.5, 1.5], [64.0; 3]] {
            let cases = [
                // Same cell; crossing one face; crossing three faces in mixed directions.
                ([[0.0; 3], [0.5, 0.0, 0.0]], 0.5),
                ([[0.75, 0.5, 0.5], [1.25, 0.5, 0.5]], 0.5),
                ([[0.75, 1.25, 0.75], [1.25, 0.75, 1.25]], 0.75_f64.sqrt()),
                // A whole cell between the points: no candidate until the grid widens.
                ([[0.75, 0.5, 0.5], [2.0, 0.5, 0.5]], f64::INFINITY),
            ];
            for (points, expected) in cases {
                let found = super::neighbours(&points, [0.0; 3], high, 1.0, 27, None);
                assert!(
                    matches!(found, Some(super::Found::Least(d)) if d == expected),
                    "points {points:?}, high {high:?}"
                );
            }

            // The closest pair straddles the last occupied cell, with
            // another two-point cell separated by an empty stretch.
            let last = high.map(f64::floor);
            let mut before = last;
            before[0] -= 0.25;
            for points in [
                [last, [0.0; 3], before, [0.0, 0.5, 0.0]],
                [[0.0; 3], before, [0.0, 0.5, 0.0], last],
            ] {
                let found = super::neighbours(&points, [0.0; 3], high, 1.0, 27, None);
                let expected = brute(&points);
                assert!(matches!(found, Some(super::Found::Least(d)) if d == expected));
            }
        }
    }

    #[test]
    fn extreme_scales_and_sparse_high_dimensions() {
        for gap in [1e-200, 1e200, f64::from_bits(1)] {
            assert_eq!(closest_pair(&[[0.0], [gap]]), gap);
        }
        assert_eq!(closest_pair(&[[-f64::MAX], [f64::MAX]]), f64::INFINITY);
        assert_eq!(closest_pair(&[[0.0; 64], [1.0; 64]]), 8.0);
        let cluster = [[0.0], [1e-200], [1.0], [2.0], [3.0], [1e200]];
        assert_eq!(closest_pair(&cluster), 1e-200);
        // Normal grid dimensions, but all candidate squares overflow.
        assert_eq!(closest_pair(&[[0.0], [1e200], [2e200]]), 1e200);
    }

    #[test]
    fn repeats_boundaries_and_sparse_sets() {
        assert_eq!(closest_pair::<2>(&[]), f64::INFINITY);
        assert_eq!(closest_pair(&[[0.5, 0.5]]), f64::INFINITY);
        assert_eq!(closest_pair(&[[0.5, 0.5]; 3]), 0.0);
        let repeat = [[0.0, 0.0], [0.3, 0.7], [1.0, 1.0], [0.3, 0.7]];
        assert_eq!(closest_pair(&repeat), 0.0);
        assert_eq!(closest_pair(&[[0.0, 0.0], [1.0, 1.0]]), 2.0_f64.sqrt());
        let cluster = vec![[0.0; 3], [1e6, 1e6, 1e6], [1e-9, 0.0, 0.0]];
        assert_eq!(closest_pair(&cluster), brute(&cluster));
        // The sets above are smaller than a stencil and are compared pair by
        // pair; sixteen points reach the grid. A lattice's spacing is wider
        // than its first cells of side 3/4, which widen once.
        let mut lattice: Vec<[f64; 2]> = (0..16)
            .map(|i| [f64::from(i % 4), f64::from(i / 4)])
            .collect();
        assert_eq!(closest_pair(&lattice), 1.0);
        // Eighteen points start with cells of side 3/sqrt(18), and this pair
        // sits on either side of the cell boundary x = sqrt(2).
        lattice.extend([[1.41, 0.5], [1.42, 0.5]]);
        assert_eq!(closest_pair(&lattice), brute(&lattice));
        assert!((closest_pair(&lattice) - 0.01).abs() < 1e-12);
        // A repeat squares to zero in the grid, which finds its two alike.
        lattice.push([2.0, 3.0]);
        assert_eq!(closest_pair(&lattice), 0.0);
    }
}

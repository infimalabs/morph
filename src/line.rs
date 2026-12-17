//! Can one straight line meet every measured vertical band?
//!
//! Supply exact abscissas and closed ordinate bounds in fixed units per axis.
//! A witness asserts existence, not that the unknown points actually lie on it.
//! Excluding every line requires affine dimension two for these measurements;
//! it does not identify a recurrence order, a clock count or the next point.

/// One measurement: exact `x` and an inclusive interval in `y`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Band {
    /// Measured abscissa.
    pub x: i32,
    low: i32,
    high: i32,
}

impl Band {
    /// Returns `None` for reversed bounds. Equal endpoints give an exact point.
    pub const fn new(x: i32, low: i32, high: i32) -> Option<Self> {
        if low <= high {
            Some(Self { x, low, high })
        } else {
            None
        }
    }

    /// Inclusive lower and upper ordinates, in the supplied units.
    pub const fn bounds(self) -> (i32, i32) {
        (self.low, self.high)
    }
}

/// Geometric support of the supplied bands, not a fitted motion law.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Support {
    /// No measurements supplied.
    Empty,
    /// No real affine line intersects all the closed intervals.
    Excluded,
    /// The vertical line at this abscissa meets every band.
    Vertical(i32),
    /// One witness, specified by two points on the line in increasing x order.
    /// Different endpoint pairs can specify the same line.
    Through((i32, i32), (i32, i32)),
}

type Edge = ((i32, i32), (i32, i32));

fn slope_less((a, b): Edge, (c, d): Edge) -> bool {
    // Both x differences are positive. Each difference needs at most 33 signed bits.
    let diff = |p: i32, q: i32| i128::from(p) - i128::from(q);
    diff(b.1, a.1) * diff(d.0, c.0) < diff(d.1, c.1) * diff(b.0, a.0)
}

/// A slope bound with the original indices of its two rows.
type Bound = (Edge, [usize; 2]);

/// The search result with the original indices behind each exclusion.
enum Search {
    Empty,
    Vertical(i32),
    Through(Edge),
    /// Two disjoint bands at one abscissa.
    Disjoint(usize, usize),
    /// The rows defining the greatest lower and least upper slope bounds.
    Crossed([usize; 4]),
}

fn search(rows: &[Band]) -> Search {
    let Some(first) = rows.first() else {
        return Search::Empty;
    };
    if rows.iter().all(|r| r.x == first.x) {
        return Search::Vertical(first.x);
    }
    if let Some(anchor) = rows.iter().position(|r| r.low == r.high) {
        search_pairs::<true>(rows, anchor)
    } else {
        search_pairs::<false>(rows, 0)
    }
}

fn search_pairs<const ANCHORED: bool>(rows: &[Band], anchor: usize) -> Search {
    let mut bounds: Option<(Bound, Bound)> = None;
    for (i, &a) in rows.iter().enumerate() {
        // An exact point fixes the intercept for each slope. Its pairs alone
        // constrain that slope, including same-column conflicts.
        let start = if ANCHORED { anchor } else { 0 };
        let end = if ANCHORED {
            if i == anchor {
                continue;
            }
            anchor + 1
        } else {
            i
        };
        for (j, &b) in rows[start..end].iter().enumerate() {
            let j = start + j;
            let ((l, li), (r, ri)) = if a.x < b.x {
                ((a, i), (b, j))
            } else {
                ((b, j), (a, i))
            };
            if l.x == r.x {
                if l.low > r.high || r.low > l.high {
                    return Search::Disjoint(j, i);
                }
                continue;
            }
            let mut lo = (((l.x, l.high), (r.x, r.low)), [li, ri]);
            let mut hi = (((l.x, l.low), (r.x, r.high)), [li, ri]);
            if let Some((prev_lo, prev_hi)) = bounds {
                if slope_less(lo.0, prev_lo.0) {
                    lo = prev_lo;
                }
                if slope_less(prev_hi.0, hi.0) {
                    hi = prev_hi;
                }
                if slope_less(hi.0, lo.0) {
                    let ([p, q], [s, t]) = (lo.1, hi.1);
                    return Search::Crossed([p, q, s, t]);
                }
            }
            bounds = Some((lo, hi));
        }
    }
    let ((edge, _), _) = bounds.expect("two distinct abscissas");
    Search::Through(edge)
}

/// Find a line through every band in O(n) time when a band is an exact point,
/// otherwise O(n²), using O(1) auxiliary space.
/// No allocation, floating point or arithmetic exhaustion on `i32` coordinates.
///
/// For `x_i < x_j`, the slope lies between `(low_j − high_i) / (x_j − x_i)`
/// and `(high_j − low_i) / (x_j − x_i)`. At a common slope, the permitted
/// intercepts are intervals; pairwise intersection implies joint intersection.
/// At the greatest lower slope bound, two of these intervals touch, giving
/// the witness endpoints. Equal abscissas require overlap only for a nonvertical line.
/// At an exact point, every admissible line must pass through that point, so
/// only slope bounds relative to it are needed.
///
/// ```
/// use morph::line::{Band, Support, through_bands};
/// let left = Band::new(0, 0, 1).unwrap();
/// let right = Band::new(2, 0, 1).unwrap();
/// let middle = Band::new(1, 1, 3).unwrap();
/// assert!(matches!(through_bands(&[left, right, middle]), Support::Through(..)));
/// let refined = Band::new(1, 2, 2).unwrap();
/// assert_eq!(through_bands(&[left, right, refined]), Support::Excluded);
/// ```
pub fn through_bands(rows: &[Band]) -> Support {
    match search(rows) {
        Search::Empty => Support::Empty,
        Search::Vertical(x) => Support::Vertical(x),
        Search::Through((a, b)) => Support::Through(a, b),
        Search::Disjoint(..) | Search::Crossed(_) => Support::Excluded,
    }
}

/// Three indices into `rows`, ascending, whose bands alone admit no line,
/// vertical or not, exactly when [`through_bands`] returns
/// [`Support::Excluded`]. `None` for empty, vertical or feasible input.
///
/// The indices refer to this slice in this order; reordering or editing the
/// bands voids them. A recipient can check the three bands without the rest,
/// with integer products below 2^66. Same cost and arithmetic as
/// [`through_bands`]; no allocation.
///
/// A disjoint pair at one abscissa excludes only nonvertical lines, so the
/// third index is the first band elsewhere. Otherwise the two slope bounds
/// that cross come from at most four bands, and by Helly's theorem in the
/// plane of slopes and intercepts three of them already admit no line.
///
/// ```
/// use morph::line::{Band, excluding_triple};
/// let band = |x, low, high| Band::new(x, low, high).unwrap();
/// let rows = [band(0, 0, 1), band(5, -9, 9), band(2, 0, 1), band(1, 2, 2)];
/// assert_eq!(excluding_triple(&rows), Some([0, 2, 3]));
/// assert_eq!(excluding_triple(&rows[..3]), None);
/// ```
pub fn excluding_triple(rows: &[Band]) -> Option<[usize; 3]> {
    let mut triple = match search(rows) {
        Search::Disjoint(i, j) => {
            let off = rows
                .iter()
                .position(|r| r.x != rows[i].x)
                .expect("search reports a vertical line when every abscissa is equal");
            [i, j, off]
        }
        Search::Crossed([p, q, s, t]) => {
            if s == p || s == q {
                [p, q, t]
            } else if t == p || t == q {
                [p, q, s]
            } else {
                let four = [p, q, s, t];
                (0..4)
                    .map(|skip| {
                        let mut kept = [0; 3];
                        for (k, &row) in four.iter().filter(|&&r| r != four[skip]).enumerate() {
                            kept[k] = row;
                        }
                        kept
                    })
                    .find(|&[a, b, c]| {
                        through_bands(&[rows[a], rows[b], rows[c]]) == Support::Excluded
                    })
                    .expect("Helly: three of four crossing bands admit no line")
            }
        }
        _ => return None,
    };
    triple.sort_unstable();
    Some(triple)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meets(support: Support, row: Band) -> bool {
        match support {
            Support::Vertical(x) => x == row.x,
            Support::Through((x, y), (end_x, end_y)) => {
                let dx = i128::from(end_x) - i128::from(x);
                let dy = i128::from(end_y) - i128::from(y);
                let value = i128::from(y) * dx + (i128::from(row.x) - i128::from(x)) * dy;
                dx > 0 && (i128::from(row.low) * dx..=i128::from(row.high) * dx).contains(&value)
            }
            _ => false,
        }
    }

    #[test]
    fn small_bands_match_independent_half_grid_search() {
        let bands: std::vec::Vec<_> = (-1..=1)
            .flat_map(|x| {
                (-1..=1).flat_map(move |l| (l..=1).map(move |h| Band::new(x, l, h).unwrap()))
            })
            .collect();
        for &a in &bands {
            for &b in &bands {
                for &c in &bands {
                    let rows = [a, b, c];
                    // Any extreme feasible graph on this grid has an endpoint pair
                    // separated by 1 or 2; enumerate half-integer m,b directly.
                    let feasible = (a.x == b.x && a.x == c.x)
                        || (-4..=4).any(|m| {
                            (-6..=6).any(|k| {
                                rows.iter()
                                    .all(|r| (2 * r.low..=2 * r.high).contains(&(m * r.x + k)))
                            })
                        });
                    let found = through_bands(&rows);
                    assert_eq!(found != Support::Excluded, feasible, "{rows:?}");
                    if feasible {
                        assert!(rows.iter().all(|&r| meets(found, r)));
                    }
                }
            }
        }
    }

    #[test]
    fn extreme_spans_vertical_and_invalid_data() {
        let (l, h) = (i32::MIN, i32::MAX);
        assert!(Band::new(0, h, l).is_none());
        assert_eq!(through_bands(&[]), Support::Empty);
        let point = |x, y| Band::new(x, y, y).unwrap();
        let ends = [point(l, h), point(h, l)];
        let rows = [ends[1], point(0, -1), ends[0]];
        let found = through_bands(&rows);
        assert!(rows.iter().all(|&r| meets(found, r)));
        assert_eq!(
            through_bands(&[ends[0], point(0, 0), ends[1]]),
            Support::Excluded
        );
        let vertical = [point(h, l), point(h, h)];
        assert_eq!(through_bands(&vertical), Support::Vertical(h));
        assert_eq!(
            through_bands(&[vertical[0], ends[0], vertical[1]]),
            Support::Excluded
        );
    }

    /// Independent of the search: can any line, vertical or not, meet three bands?
    fn admits_line(mut rows: [Band; 3]) -> bool {
        if rows.iter().all(|r| r.x == rows[0].x) {
            return true;
        }
        rows.sort_by_key(|r| r.x);
        let overlap = |a: Band, b: Band| a.low <= b.high && b.low <= a.high;
        let [a, b, c] = rows;
        if a.x == b.x {
            return overlap(a, b);
        }
        if b.x == c.x {
            return overlap(b, c);
        }
        // Lines through the outer bands take every value between these at `b.x`.
        let w = |p: i32, q: i32| i128::from(p) - i128::from(q);
        let (left, right, span) = (w(c.x, b.x), w(b.x, a.x), w(c.x, a.x));
        let low = i128::from(a.low) * left + i128::from(c.low) * right;
        let high = i128::from(a.high) * left + i128::from(c.high) * right;
        low <= i128::from(b.high) * span && i128::from(b.low) * span <= high
    }

    fn certify(rows: &[Band]) -> Option<[usize; 3]> {
        let found = excluding_triple(rows);
        assert_eq!(
            found.is_some(),
            through_bands(rows) == Support::Excluded,
            "{rows:?}"
        );
        if let Some([i, j, k]) = found {
            assert!(i < j && j < k && k < rows.len(), "{rows:?}");
            assert!(!admits_line([rows[i], rows[j], rows[k]]), "{rows:?}");
        }
        found
    }

    #[test]
    fn every_small_exclusion_carries_three_original_rows() {
        let bands: std::vec::Vec<_> = (-1..=2)
            .flat_map(|x| {
                (-1..=1).flat_map(move |l| (l..=1).map(move |h| Band::new(x, l, h).unwrap()))
            })
            .collect();
        for &a in &bands {
            for &b in &bands {
                certify(&[a, b]);
                for &c in &bands {
                    certify(&[a, b, c]);
                    for &d in &bands {
                        let rows = [a, b, c, d];
                        let feasible = [[1, 2, 3], [0, 2, 3], [0, 1, 3], [0, 1, 2]]
                            .into_iter()
                            .all(|[i, j, k]| admits_line([rows[i], rows[j], rows[k]]));
                        let found = through_bands(&rows);
                        assert_eq!(found != Support::Excluded, feasible, "{rows:?}");
                        if feasible {
                            assert!(rows.iter().all(|&r| meets(found, r)), "{rows:?}");
                        }
                        certify(&rows);
                    }
                }
            }
        }
    }

    #[test]
    fn certificates_cover_ties_columns_permutations_and_extremes() {
        let band = |x, low, high| Band::new(x, low, high).unwrap();
        assert_eq!(certify(&[]), None);
        // Closed ties: touching bounds still admit a line; refining one excludes.
        assert_eq!(
            certify(&[band(0, 0, 1), band(2, 0, 1), band(1, 1, 3)]),
            None
        );
        assert_eq!(
            certify(&[band(0, 0, 1), band(2, 0, 1), band(1, 2, 2)]),
            Some([0, 1, 2])
        );
        // One exact midpoint, opposite sides and two touching slope bounds.
        let anchor = band(0, 0, 0);
        let left = band(-2, -4, -2);
        let right = band(2, 0, 2);
        let touching = [left, anchor, right];
        let found = through_bands(&touching);
        assert!(touching.iter().all(|&r| meets(found, r)));
        assert_eq!(certify(&[left, anchor, band(2, 0, 1)]), Some([0, 1, 2]));
        // Disjoint readings in one column admit the vertical line only.
        let column = [band(3, 0, 0), band(3, 5, 5)];
        assert_eq!(certify(&column), None);
        // An off-column row removes the vertical line, wherever it sits.
        assert_eq!(
            certify(&[column[0], column[1], band(7, 0, 9)]),
            Some([0, 1, 2])
        );
        assert_eq!(
            certify(&[band(7, 0, 9), column[0], band(3, -1, 9), column[1]]),
            Some([0, 1, 3])
        );
        // Every order of an excluded slice certifies, with indices into that order.
        let base = [band(0, 0, 1), band(5, -9, 9), band(2, 0, 1), band(1, 2, 2)];
        for p in 0..24usize {
            let mut pool = base.to_vec();
            let mut rows = [base[0]; 4];
            let mut code = p;
            for (n, slot) in rows.iter_mut().enumerate() {
                *slot = pool.remove(code % (4 - n));
                code /= 4 - n;
            }
            assert!(certify(&rows).is_some());
        }
        let (l, h) = (i32::MIN, i32::MAX);
        let point = |x, y| band(x, y, y);
        let ends = [point(l, h), point(h, l)];
        assert_eq!(certify(&[ends[1], point(0, -1), ends[0]]), None);
        assert_eq!(certify(&[ends[0], point(0, 0), ends[1]]), Some([0, 1, 2]));
        let vertical = [point(h, l), point(h, h)];
        assert_eq!(certify(&vertical), None);
        assert_eq!(
            certify(&[vertical[0], ends[0], vertical[1]]),
            Some([0, 1, 2])
        );
    }
}

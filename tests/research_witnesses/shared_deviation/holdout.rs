//! A withheld squared distance tests an arrangement, not just a fitted radius.
//! The two extra sites never see one another in the predictor's input.

use super::{sphere, squared};
use std::array::from_fn;

type Point = [i128; 3];

struct PartialRanges<const K: usize> {
    anchors: [[i128; K]; K],
    to_anchors: [[i128; K]; 2],
}

fn observe<const K: usize>(anchors: [Point; K], sites: [Point; 2]) -> PartialRanges<K> {
    let row = |p| anchors.map(|a| squared(p, a));
    PartialRanges {
        anchors: anchors.map(row),
        to_anchors: sites.map(row),
    }
}

// The generated families use integer squared projections and height products.
fn quotient(num: i128, den: i128) -> i128 {
    assert_eq!(num % den, 0);
    num / den
}

#[derive(Debug, PartialEq, Eq)]
struct Predictions {
    same: i128,
    opposite: i128,
}

impl Predictions {
    fn from_heights(offset2: i128, h2: i128, k2: i128) -> Self {
        let middle = offset2 + h2 + k2;
        let product = (h2 * k2).isqrt();
        assert_eq!(product * product, h2 * k2);
        Self {
            same: middle - 2 * product,
            opposite: middle + 2 * product,
        }
    }

    // In codimension one only the endpoints fit. Another direction fills
    // the interval. Coincident endpoints need no extra direction.
    fn rank(&self, dimension: usize, reading: i128) -> Option<usize> {
        if reading == self.same || reading == self.opposite {
            Some(dimension)
        } else if (self.same..self.opposite).contains(&reading) {
            Some(dimension + 1)
        } else {
            None
        }
    }
}

impl PartialRanges<3> {
    fn axial(&self) -> (Predictions, Option<i128>) {
        let [[_, a, b], [_, _, c], _] = self.anchors;
        // Circumradius squared from the three squared chord lengths.
        let r2 = quotient(a * b * c, 4 * a * b - (a + b - c).pow(2));
        let [h2, k2] = self.to_anchors.map(|[x, y, z]| {
            assert_eq!([x, y], [y, z]);
            x - r2
        });
        assert!(h2 > 0 && k2 > 0 && h2 != k2);
        let pair = Predictions::from_heights(0, h2, k2);
        // Distinct axial intercepts of a common sphere have product −r².
        let diameter2 = (h2 * k2 == r2 * r2).then_some(pair.opposite);
        (pair, diameter2)
    }
}

impl PartialRanges<2> {
    fn planar(&self) -> Predictions {
        let base2 = self.anchors[0][1];
        // Twice each projection times the baseline length. Swapping the
        // anchors changes the origin and direction but not the prediction.
        let [x, y] = self.to_anchors.map(|[a, b]| base2 + a - b);
        let projected2 = |v: i128| quotient(v * v, 4 * base2);
        Predictions::from_heights(
            projected2(x - y),
            self.to_anchors[0][0] - projected2(x),
            self.to_anchors[1][0] - projected2(y),
        )
    }
}

// Independent check after reveal. Anchor at the last site, form twice the
// Gram matrix, eliminate by positive pivots. A zero diagonal in a PSD
// remainder requires its entire row to vanish. Small integers, N <= 5.
fn gram_rank<const N: usize>(ranges: [[i128; N]; N]) -> Option<usize> {
    let d = ranges[N - 1];
    let mut gram: [[i128; N]; N] = from_fn(|i| from_fn(|j| d[i] + d[j] - ranges[i][j]));
    let mut rank = 0;
    for i in 0..N - 1 {
        let pivot = gram[i][i];
        if pivot < 0 {
            return None;
        }
        if pivot == 0 {
            if gram[i][i..].iter().any(|&entry| entry != 0) {
                return None;
            }
            continue;
        }
        rank += 1;
        for j in i + 1..N - 1 {
            for k in i + 1..N - 1 {
                gram[j][k] = pivot * gram[j][k] - gram[j][i] * gram[i][k];
            }
        }
    }
    Some(rank)
}

fn table<const N: usize>(points: [Point; N]) -> [[i128; N]; N] {
    points.map(|p| points.map(|q| squared(p, q)))
}

fn reveal<const N: usize>(mut full: [[i128; N]; N], reading: i128) -> Option<usize> {
    full[N - 2][N - 1] = reading;
    full[N - 1][N - 2] = reading;
    gram_rank(full)
}

#[test]
fn a_tenth_range_can_reject_only_the_sphere_or_even_euclidean_space() {
    // Unit equator, heights 2 and 1/2 at scale 2, plus other axial ratios.
    for ratio in [2_i128, 3, 4] {
        for scale in [1, 2] {
            let r = scale * ratio;
            let high = ratio * r;
            let anchors = [[r, 0, 0], [-r, 0, 0], [0, r, 0]];
            for [a, b, c] in [anchors, [anchors[2], anchors[0], anchors[1]]] {
                for sign in [-1, 1] {
                    let d = [0, 0, sign * high];
                    let e = [0, 0, sign * scale];
                    let reflected = [0, 0, -sign * scale];
                    let prefix = observe([a, b, c], [d, e]);
                    assert_eq!(
                        prefix.to_anchors,
                        observe([a, b, c], [d, reflected]).to_anchors
                    );
                    let (pair, predicted) = prefix.axial();
                    let (rank, num, den) = sphere(table([a, b, c, d])).unwrap();
                    assert_eq!(rank, 3);
                    assert_eq!(predicted.unwrap() * den, 4 * num);
                    assert_eq!(predicted, Some(squared(d, reflected)));
                    assert_eq!(pair.same, squared(d, e));
                    assert_ne!(predicted, Some(pair.same));
                    let full = table([a, b, c, d, e]);
                    for last in 0..=pair.opposite + 1 {
                        assert_eq!(pair.rank(3, last), reveal(full, last));
                    }
                    assert_eq!(reveal(full, high * high), Some(4));
                    assert_eq!(reveal(full, pair.opposite + 1), None);
                    // Same axis, but not the other intercept of this sphere.
                    let wrong = [0, 0, r];
                    assert_eq!(observe([a, b, c], [d, wrong]).axial().1, None);
                }
            }
        }
    }
}

#[test]
fn a_sixth_range_tests_planarity_without_an_orientation() {
    for scale in [1_i128, 2, 5] {
        let a = [0; 3];
        let b = [2 * scale, 0, 0];
        for h in 0..=4 {
            let c = [0, h * scale, 0];
            let d = [scale, scale, 0];
            let other = [scale, -scale, 0];
            let off_plane = [scale, 0, scale];
            let prefix = observe([a, b], [c, d]);
            let pair = prefix.planar();
            assert_eq!(pair, observe([b, a], [d, c]).planar());
            for p in [other, off_plane] {
                assert_eq!(prefix.to_anchors, observe([a, b], [c, p]).to_anchors);
            }
            assert_eq!(pair.same, squared(c, d));
            assert_eq!(pair.opposite, squared(c, other));
            let full = table([a, b, c, d]);
            for last in 0..=pair.opposite + 1 {
                assert_eq!(pair.rank(2, last), reveal(full, last));
            }
            assert_eq!(
                reveal(full, squared(c, off_plane)),
                Some(if h == 0 { 2 } else { 3 })
            );
        }
    }
}

#[derive(Debug, PartialEq)]
enum Decision {
    Inconsistent,
    Unresolved,
    Near,
    Far,
}

// Only under a planar promise. At zero height there is no side to name.
fn decide(pair: &Predictions, replies: &[(i128, i128)]) -> Decision {
    let fits = |value: i128| replies.iter().all(|&(y, e)| (value - y).abs() <= e);
    match (fits(pair.same), fits(pair.opposite)) {
        (false, false) => Decision::Inconsistent,
        (true, true) => Decision::Unresolved,
        (true, false) => Decision::Near,
        (false, true) => Decision::Far,
    }
}

#[test]
fn buy_a_cross_check_only_if_it_can_resolve_the_side() {
    use Decision::*;
    // Scale by eight to examine small heights without rounded ranges.
    let unit = 8;
    for height in 0..=2 * unit {
        let c = [0, height, 0];
        let d = [unit, unit, 0];
        let pair = observe([[0; 3], [2 * unit, 0, 0]], [c, d]).planar();
        let middle = (pair.same + pair.opposite) / 2;
        let gap = pair.opposite - pair.same;
        assert_eq!(gap, 4 * height * unit);
        assert_eq!(decide(&pair, &[]), Unresolved);
        // Both endpoints can report the same midpoint at the boundary.
        let biased = (middle, gap / 2);
        assert_eq!(decide(&pair, &[biased, biased]), Unresolved);
        if height == 0 {
            assert_eq!(decide(&pair, &[(squared(c, d), 0)]), Unresolved);
            continue;
        }
        assert_eq!(decide(&pair, &[(middle, gap / 2 - 1)]), Inconsistent);
        for (point, expected) in [(d, Near), ([unit, -unit, 0], Far)] {
            let direct = squared(c, point);
            let offset = (middle - direct).signum();
            for error in [0, gap / 2 - 1, gap / 2, gap / 2 + 1] {
                let measured = (direct + offset * error, error);
                let decision = decide(&pair, &[measured]);
                if 2 * error < gap {
                    assert_eq!(decision, expected);
                } else {
                    assert_eq!(decision, Unresolved);
                }
            }
            assert_eq!(decide(&pair, &[biased, (direct, 0)]), expected);
            assert_eq!(expected == Far, direct > middle);
        }
    }
}

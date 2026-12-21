use super::{Spread, direct, row_total, squared};
use std::array::from_fn;

#[path = "holdout.rs"]
mod holdout;

// Distances are squared Euclidean distances on four labels. This is not an
// embedding validator. The Gram matrix uses twice the ordinary inner products.
fn sphere(ranges: [[i128; 4]; 4]) -> Option<(usize, i128, i128)> {
    let d = from_fn::<_, 3, _>(|i| ranges[0][i + 1]);
    let g = from_fn::<_, 3, _>(|i| from_fn(|j| d[i] + d[j] - ranges[i + 1][j + 1]));
    let mut basis = [0; 3];
    let mut rank = 0;
    for i in 0..3 {
        basis[rank] = i;
        if determinant(principal(g, basis), rank + 1) > 0 {
            rank += 1;
        }
    }
    let a = principal(g, basis);
    let den = determinant(a, rank);
    // Solve G a = 2d in a basis, with the actual center measured from label 0.
    let num: [i128; 3] = from_fn(|j| {
        if j >= rank {
            return 0;
        }
        let mut replaced = a;
        for i in 0..rank {
            replaced[i][j] = 2 * d[basis[i]];
        }
        determinant(replaced, rank)
    });
    // These coefficients describe twice the center. All other rows must agree.
    if (0..3).any(|i| (0..rank).map(|j| g[i][basis[j]] * num[j]).sum::<i128>() != 2 * d[i] * den) {
        return None;
    }
    let radius = (0..rank).map(|j| num[j] * d[basis[j]]).sum();
    Some((rank, radius, 4 * den))
}

fn principal(g: [[i128; 3]; 3], basis: [usize; 3]) -> [[i128; 3]; 3] {
    from_fn(|i| from_fn(|j| g[basis[i]][basis[j]]))
}

fn determinant([[a, b, c], [d, e, f], [g, h, i]]: [[i128; 3]; 3], rank: usize) -> i128 {
    match rank {
        0 => 1,
        1 => a,
        2 => a * e - b * d,
        3 => a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g),
        _ => unreachable!(),
    }
}

fn readings(points: [[i128; 3]; 4]) -> [[i128; 4]; 4] {
    points.map(|p| points.map(|q| squared(p, q)))
}

fn spread(ranges: [[i128; 4]; 4], weights: [i128; 4]) -> (Spread, [i128; 4]) {
    let totals = ranges.map(|row| row_total(row, weights));
    let measure = Spread::from_totals(totals, weights);
    let deviations = totals.map(|s| measure.deviation(s));
    (measure, deviations)
}

#[test]
fn shared_deviation_weighted_center_and_sphere_are_different_questions() {
    let circle = [[-1, 0, 0], [1, 0, 0], [0, 1, 0], [0, -1, 0]];
    let ranges = readings(circle);
    let (rank, num, den) = sphere(ranges).unwrap();
    assert_eq!((rank, num), (2, den));
    for h in [-3_i128, 0, 2] {
        assert!(
            circle
                .into_iter()
                .all(|p| squared(p, [0, 0, h]) * den == num + h * h * den)
        );
    }
    for weights in [[1; 4], [2, 1, 1, 1]] {
        let (shape, deviations) = spread(ranges, weights);
        assert_eq!(deviations, direct(circle, weights));
        let equidistant = deviations.iter().all(|&q| q == shape.variance);
        let row_totals = ranges.map(|row| row_total(row, weights));
        assert_eq!(
            equidistant,
            row_totals.into_iter().all(|q| q == row_totals[0])
        );
        assert_eq!(equidistant, weights[0] == 1);
    }
    let mut off_circle = circle;
    off_circle[3][1] = -2;
    assert_eq!(sphere(readings(off_circle)), None);
    assert_eq!(
        spread(readings(off_circle), [1; 4]).1,
        direct(off_circle, [1; 4])
    );
}

fn rigid_relabel(points: [[i128; 3]; 4], order: [usize; 4]) -> [[i128; 3]; 4] {
    let [tx, ty, tz] = [5, -13, 11];
    order.map(|i| {
        let [x, y, z] = points[i];
        [z + tx, y + ty, x + tz]
    })
}

#[test]
fn shared_deviation_near_flat_ranges_bound_spread_but_not_the_sphere() {
    for unit in [16, 32, 64, 100] {
        let family = [0, 1].map(|offset| {
            [
                [-unit, 0, 0],
                [unit, 0, 0],
                [0, unit, 0],
                [0, -unit - offset, 1],
            ]
        });
        let [a, b] = family.map(readings);
        // The common report is (a+b)/2; multiply the error bound by two.
        let twice_error = 4 * unit + 1;
        assert_eq!(
            (0..4)
                .flat_map(|i| (0..4).map(move |j| (a[i][j] - b[i][j]).abs()))
                .max(),
            Some(twice_error)
        );
        let mut variances = [0; 2];
        for (k, points) in family.into_iter().enumerate() {
            let ranges = readings(points);
            let (rank, num, den) = sphere(ranges).unwrap();
            assert_eq!(rank, 3);
            let center_numerator = if k == 0 { 1 } else { 2 * unit + 2 };
            let expected = points.map(|p| squared(p.map(|x| 2 * x), [0, 0, center_numerator]));
            assert!(expected.into_iter().all(|q| 4 * num == q * den));
            let (limit_num, limit_den) = (5 * unit, 4_i128);
            assert_eq!(limit_den.pow(2) * num <= limit_num.pow(2) * den, k == 0);
            let (measure, deviations) = spread(ranges, [1; 4]);
            assert_eq!(deviations, direct(points, [1; 4]));
            variances[k] = measure.variance;

            let order = [3, 1, 0, 2];
            let moved = readings(rigid_relabel(points, order));
            let (new_rank, new_num, new_den) = sphere(moved).unwrap();
            assert_eq!((rank, num * new_den), (new_rank, new_num * den));
            let weights = [2, 3, 1, 2];
            let (weighted, before) = spread(ranges, weights);
            let (moved_weighted, after) = spread(moved, order.map(|i| weights[i]));
            assert_eq!(before, direct(points, weights));
            assert_eq!(after, order.map(|i| before[i]));
            assert_eq!(weighted.variance, moved_weighted.variance);
        }
        assert_eq!(variances[1] - variances[0], 8 * unit + 3);
    }
}

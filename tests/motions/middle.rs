//! Timed jumps through prescribed frames, not a continuous bend.
use super::{Bend, Point, at, cross, norm};
use morph::experimental::arc::Alignment;
use std::array::from_fn;

fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

// Rows of E[m dᵀ], where m is the proposed middle and d the free one.
// Exact comparisons here are for small dyadic witnesses, not noisy data.
fn optimal(h: [Point; 3]) -> bool {
    let trace = h[0][0] + h[1][1] + h[2][2];
    let mut k = h;
    for (i, row) in k.iter_mut().enumerate() {
        *row = row.map(|x| -x);
        row[i] += trace;
        if row[i] < 0. {
            return false;
        }
    }
    for (i, j) in [(0, 1), (1, 2), (2, 0)] {
        if k[i][j] != k[j][i] || k[i][i] * k[j][j] < k[i][j].powi(2) {
            return false;
        }
    }
    dot(k[0], cross(k[1], k[2])) >= 0.
}

// Images of the sheet's x and z axes. Parallel columns leave a free spin.
fn sheet_axes(a: Point, b: Point) -> Option<[Point; 2]> {
    let unit = |v: Point| {
        let r = norm(v);
        (r > 0.).then(|| v.map(|x| x / r))
    };
    let n = unit(cross(a, b))?;
    let side = cross(b, n);
    let u = unit(from_fn(|i| a[i] + side[i]))?;
    Some([u, cross(n, u)])
}

#[test]
fn fixed_times_charge_for_leaving_the_straight_trip() {
    let cost = |positions: &[f64], durations: &[f64]| {
        positions
            .array_windows()
            .zip(durations)
            .map(|(&[p, q], &dt)| (q - p).powi(2) / dt)
            .sum::<f64>()
    };
    assert_eq!(cost(&[0., 1., 2.], &[0.5, 0.5]), 4.);
    assert_eq!(cost(&[0., 1., 2.], &[0.25, 0.75]), 16. / 3.);

    let times = [0.25, 0.25, 0.5];
    let direct = [0., 0.5, 1., 2.];
    let detour = [0., 0., 1., 2.];
    let two_points = |weight: f64, first| weight * cost(first, &times) + cost(&direct, &times);
    assert_eq!(two_points(1., &direct), 8.);
    assert_eq!(two_points(1., &detour), 10.);
    assert_eq!(two_points(0., &direct), 4.);
    assert_eq!(two_points(0., &detour), 4.);
}

#[test]
fn the_sheet_is_free_on_a_depth_reversal_but_not_a_collapse() {
    // Rotate the slab a half turn around (1,0,1). In the first delivery
    // depth changes sign. In the second it stops at zero instead.
    let marks: [_; 8] = from_fn(|i| {
        let shares = [0, 1, 2].map(|bit| ((i >> bit) & 1) as f64);
        let m = at(Bend::Sheet, shares, 1.);
        let [x, y, z] = at(Bend::Slab, shares, 1.);
        let w = if x == z { 3. / 16. } else { 1. / 16. };
        (w, shares, m, [z, -y, x])
    });
    for (depth, free, best) in [(-1., 4., 4.), (0., 1., 2.)] {
        let mut h = [[0.; 3]; 3];
        for (w, _, m, [x, y, z]) in marks {
            let d = [x, (1. + depth) * y / 2., z];
            for i in 0..3 {
                for j in 0..3 {
                    h[i][j] += w * m[i] * d[j];
                }
            }
        }
        // Positive diagonal of tr(H)I−H: every coordinate axis alone
        // strictly prefers no turn. The mixed xz minor rejects it.
        assert_eq!(h, [[0.5, 0., 1.], [0.; 3], [1., 0., 0.5]]);
        assert!(!optimal(h));
        let [u, v] = sheet_axes(h[0], h[2]).unwrap();
        let mut cost = [0.; 3];
        for (w, shares, m, p) in marks {
            let q = [p[0], depth * p[1], p[2]];
            let chord: Point = from_fn(|i| (p[i] + q[i]) / 2.);
            let turned = from_fn(|i| u[i] * m[0] + v[i] * m[2]);
            let [x, y, z] = at(Bend::Slab, shares, (1. + depth) / 2.);
            assert_eq!(chord, [z, -y, x]);
            for (sum, mid) in cost.iter_mut().zip([chord, turned, m]) {
                for i in 0..3 {
                    *sum += 2. * w * ((p[i] - mid[i]).powi(2) + (mid[i] - q[i]).powi(2));
                }
            }
        }
        assert_eq!(cost, [free, best, best + 8.]);
    }
}

#[test]
fn a_flat_score_can_tie_or_hide_a_better_oblique_turn() {
    let zero = [0.; 3];
    let diag = [1., 0., 1.];
    assert_eq!(sheet_axes(diag, diag), None);
    assert_eq!(sheet_axes(zero, zero), None);
    assert!(optimal([diag, zero, diag]));
    assert!(optimal([zero; 3]));

    let negative_identity = [[-1., 0., 0.], [0., -1., 0.], [0., 0., -1.]];
    assert!(!optimal(negative_identity));
    let rotated_score =
        |h: [Point; 3], diagonal: Point| (0..3).map(|i| diagonal[i] * h[i][i]).sum::<f64>();
    let half_turn_first = [1., -1., -1.];
    let half_turn_second = [-1., 1., -1.];
    let identity = [1.; 3];
    assert_eq!(rotated_score(negative_identity, identity), -3.);
    assert_eq!(rotated_score(negative_identity, half_turn_first), 1.);

    let rank_one = [[1., 0., 0.], zero, zero];
    assert!(optimal(rank_one));
    assert_eq!(
        rotated_score(rank_one, half_turn_first),
        rotated_score(rank_one, identity)
    );
    assert_eq!(rotated_score(rank_one, half_turn_second), -1.);

    // A three-dimensional example: all two-axis principal minors pass,
    // but the half turn 2nnᵀ−I, n parallel to (1,1,1), raises the score.
    let h = [[3., 4., 4.], [4., 3., 4.], [4., 4., 3.]];
    assert!(!optimal(h));
    let turned = h.map(|r| r.map(|x| 22. - 3. * x)); // 3 times the rotated rows
    assert!(optimal(turned));
    assert!(turned[0][0] > 3. * h[0][0]);
    assert!(!optimal([[1., 1., 0.], [0., 1., 0.], [0., 0., 1.]]));
}

// Eliminate one free rotation at a time. The witnesses use exact small
// sums; rounded data near a zero pivot need not resolve the decision.
fn best_chain(jumps: &[Alignment]) -> bool {
    let (first, rest) = jumps.split_first().unwrap();
    let (mut a, b) = (first.dot, first.cross);
    for (i, &Alignment { dot: c, cross }) in rest.iter().enumerate() {
        if cross != b || a + c < 0. {
            return false;
        }
        if a + c == 0. {
            if c == 0. && b == 0. {
                continue;
            }
            return i + 1 == rest.len();
        }
        a = (a * c - b * b) / (a + c);
    }
    true
}

#[test]
fn two_turns_can_save_what_neither_can_save_alone() {
    // Antipodes have identical products and squared jumps. Price one.
    let jump = |p, q| Alignment::default().with_pair(p, q, 1.).unwrap();
    let cost = |path: [[f64; 2]; 4]| {
        path.array_windows()
            .map(|&[[x, y], [u, v]]| (x - u).powi(2) + (y - v).powi(2))
            .sum::<f64>()
    };
    for y in [-0.5, 0., 0.5] {
        let [p, q, r, s] = [[1., 0.], [1., 1.], [0., 1.], [-1., y]];
        let legs = [jump(p, q), jump(q, r), jump(r, s)];
        for [left, right] in legs.array_windows() {
            assert_eq!(left.cross, right.cross);
            assert!(left.dot + right.dot > 0.);
        }
        assert_eq!(best_chain(&legs), y >= 0.);
        let reflected = [p, [1., -1.], [0., -1.], s];
        assert_eq!(cost(reflected) - cost([p, q, r, s]), 4. * y);
    }

    // At a half turn, another eighth in the same direction breaks the tie.
    let eighth = jump([1., 0.], [1., 1.]);
    assert!(best_chain(&[eighth; 4]));
    assert!(!best_chain(&[eighth; 5]));
    let along = |x| jump([1., 0.], [x, 0.]);
    assert!(!best_chain(&[along(1.), eighth]));
    assert!(best_chain(&[along(0.), along(0.), along(1.)]));
    assert!(!best_chain(&[along(1.), along(-1.), along(1.)]));
    assert!(best_chain(&[along(1.), along(1.), along(-0.5)]));
    assert!(!best_chain(&[along(1.), along(1.), along(-0.75)]));
}

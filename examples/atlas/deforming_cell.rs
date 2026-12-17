//! A marked A2 cell carried through four physical steps in two coordinate charts.
use crate::ga::plane;
use std::fmt::Write as _;

type Point = [i64; 2];
type Mat = [Point; 2];
type Cell = [Point; 3];

const ROOTS: Mat = [[1, 0], [0, 1]];
const METRIC: Mat = [[2, -1], [-1, 2]];
const CHART: Mat = [[0, 1], [1, 2]];
const COLLAPSE: Mat = [[1, 0], [0, 0]];

fn dot([a, b]: Point, [x, y]: Point) -> i64 {
    a * x + b * y
}

fn wedge([a, b]: Point, [x, y]: Point) -> i64 {
    a * y - b * x
}

fn add([a, b]: Point, [x, y]: Point) -> Point {
    [a + x, b + y]
}

fn sub([a, b]: Point, [x, y]: Point) -> Point {
    [a - x, b - y]
}

fn transpose([[a, b], [c, d]]: Mat) -> Mat {
    [[a, c], [b, d]]
}

fn apply(m: Mat, v: Point) -> Point {
    m.map(|row| dot(row, v))
}

fn product(a: Mat, b: Mat) -> Mat {
    transpose(transpose(b).map(|v| apply(a, v)))
}

// Only the integer inverse is needed for these fixtures.
fn inverse([[a, b], [c, d]]: Mat) -> Option<Mat> {
    let s = wedge([a, b], [c, d]);
    (s.abs() == 1).then(|| [[s * d, -s * b], [-s * c, s * a]])
}

fn reflect(g: Mat, root: Point, x: Point) -> Point {
    // The original roots, and their transported copies, have square 2.
    let weighted = apply(g, root);
    assert_eq!(dot(root, weighted), 2);
    sub(x, root.map(|c| dot(weighted, x) * c))
}

fn affine(m: Mat, offset: Point, x: Point) -> Point {
    add(apply(m, x), offset)
}

fn calibrate(m: Mat, [p, q, _]: Cell, [first, second]: [Point; 2]) -> Option<Point> {
    // Only translation is unknown. Two markers do not identify arbitrary J.
    let offset = sub(first, apply(m, p));
    (affine(m, offset, q) == second).then_some(offset)
}

fn area([p, q, r]: Cell) -> i64 {
    wedge(sub(q, p), sub(r, p))
}

fn squared_sides([p, q, r]: Cell, g: Mat) -> [i64; 3] {
    [sub(q, p), sub(r, p), sub(r, q)].map(|v| dot(v, apply(g, v)))
}

pub(super) fn witness() -> String {
    let undo = inverse(CHART).unwrap();
    let g1 = product(transpose(undo), product(METRIC, undo));
    let conjugate = |j| product(CHART, product(j, undo));
    let a = ROOTS[0];
    let reflected = transpose(ROOTS.map(|v| reflect(METRIC, a, v)));
    let plane = plane();
    let blade = |[p, q, r]: Cell| {
        let edge = |x| plane.vector(&sub(x, p).map(|c| c as f64));
        plane.wedge(&edge(q), &edge(r))[3]
    };

    let mut cell = [[0, 0], [1, 0], [0, 1]];
    let mut report = String::from(
        "A2 cell: each physical tick commits to the held-out third marker after the two calibration receipts",
    );
    for (t, (name, j, observed)) in [
        ("shear", [[1, 1], [0, 1]], [[1, -1], [2, -1], [2, 0]]),
        ("dilate", [[2, 0], [0, 2]], [[3, -3], [5, -3], [5, -1]]),
        ("reflect", reflected, [[-5, -4], [-7, -4], [-5, -2]]),
        ("collapse", COLLAPSE, [[-4, -1], [-6, -1], [-4, -1]]),
    ]
    .into_iter()
    .enumerate()
    {
        let paid = [observed[0], observed[1]];
        let b = calibrate(j, cell, paid).unwrap();
        let charted = cell.map(|x| apply(CHART, x));
        let j1 = conjugate(j);
        let b1 = calibrate(j1, charted, paid.map(|x| apply(CHART, x))).unwrap();
        assert_eq!(b1, apply(CHART, b));
        let prediction = affine(j, b, cell[2]);
        let charted_prediction = affine(j1, b1, charted[2]);
        assert_eq!(prediction, apply(undo, charted_prediction));
        let d = wedge(j[0], j[1]);
        let predicted_area = d * area(cell);
        // The third receipt was not in either translation calibration.
        let residual: i64 = sub(prediction, observed[2]).map(i64::abs).into_iter().sum();
        assert_eq!(residual, 0);
        assert_eq!(predicted_area, area(observed));
        assert_eq!(blade(observed), predicted_area as f64);
        assert_eq!(area(observed.map(|x| apply(CHART, x))), -predicted_area);
        let sides = squared_sides(observed, METRIC);
        assert_eq!(sides, squared_sides(observed.map(|x| apply(CHART, x)), g1));
        let shape: i64 = sides
            .into_iter()
            .zip(squared_sides(cell, METRIC))
            .map(|(x, y)| (x - y).abs())
            .sum();
        assert_eq!(shape, [4, 18, 0, 8][t]);
        write!(report, "\n  tick {} {name}: double area={predicted_area:+}, squared-side residual={shape}, third-marker L1={residual}", t + 1).unwrap();

        if name == "collapse" {
            // Even the full first two receipts fit an intact translated cell.
            let intact_offset = calibrate(ROOTS, cell, paid).unwrap();
            let intact = cell.map(|x| affine(ROOTS, intact_offset, x));
            assert_eq!(intact.map(|x| x[0]), observed.map(|x| x[0]));
            assert_ne!(intact[2][1], observed[2][1]);
            assert_ne!(area(intact), 0);
            assert_eq!(inverse(j), None);
            assert_eq!(apply(j, [0, 1]), [0, 0]);
            assert_ne!(apply(j, [1, 0]), [0, 0]);
            write!(
                report,
                "; x reads tie despite blade {} vs 0, buy third y ({} vs {})",
                area(intact),
                intact[2][1],
                observed[2][1]
            )
            .unwrap();
        }
        cell = observed;
    }

    // A transported root and metric must yield exactly the conjugated generator.
    for root in ROOTS {
        for x in ROOTS {
            assert_eq!(
                reflect(g1, apply(CHART, root), apply(CHART, x)),
                apply(CHART, reflect(METRIC, root, x))
            );
        }
    }
    let [ra, rb] = ROOTS;
    let q = apply(CHART, rb);
    let correct = apply(CHART, reflect(METRIC, ra, rb));
    assert_ne!(apply(reflected, q), correct);
    assert_ne!(reflect(METRIC, apply(CHART, ra), q), correct);
    // A hard switch from α to β can still alias at a particular fixed port.
    let m = [1, 2];
    let first = reflect(METRIC, ra, m);
    let second = reflect(METRIC, rb, m);
    assert_eq!(first[0], second[0]);
    assert_ne!(first[1], second[1]);
    assert_ne!(reflect(METRIC, ra, ra)[0], reflect(METRIC, rb, ra)[0]);
    // The next x is identifiable from x under collapse, but not under shear.
    assert_eq!(apply(COLLAPSE, [0, 1])[0], apply(COLLAPSE, [0, 0])[0]);
    let shear = [[1, 1], [0, 1]];
    assert_ne!(apply(shear, [0, 1])[0], apply(shear, [0, 0])[0]);
    write!(report, "\n  passive chart: matching predictions (untransported generator or metric fails); switched reflections on (1,2) agree on x={} but give y={} vs {}", first[0], first[1], second[1]).unwrap();
    report
}

#[test]
fn power_walls_close_only_with_one_scale_per_site() {
    const OUT: [Point; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];
    let scale = |n: i64, p: Point| p.map(|x| n * x);
    // Fix the origin's weight to zero. A tie at each side midpoint
    // determines the four other weights once the sites are known.
    let scores = |lengths: [i64; 4]| {
        let sites = std::array::from_fn::<_, 4, _>(|i| {
            let p = scale(lengths[i], OUT[i]);
            let d = sub(OUT[i], p);
            (p, dot(d, d) - dot(OUT[i], OUT[i]))
        });
        move |x: Point| {
            sites.map(|(p, w)| {
                let d = sub(x, p);
                dot(d, d) - w
            })
        }
    };

    // A ray leaves its corner by a steps along this normal and b
    // along the next. Transport b*d_next = a*d around the square.
    for mut code in 0..81_usize {
        let rays: [Point; 4] = std::array::from_fn(|_| {
            let ray = [[1, 2], [1, 1], [2, 1]][code % 3];
            code /= 3;
            ray
        });
        let mut lengths = [8; 4]; // clears three possible halvings
        for i in 0..3 {
            let [a, b] = rays[i];
            lengths[i + 1] = a * lengths[i] / b;
        }
        let closes = rays.iter().map(|r| r[0]).product::<i64>()
            == rays.iter().map(|r| r[1]).product::<i64>();
        let score = scores(lengths);
        for i in 0..4 {
            let j = (i + 1) % 4;
            let [a, b] = rays[i];
            let corner = add(OUT[i], OUT[j]);
            let step = add(scale(a, OUT[i]), scale(b, OUT[j]));
            for t in [-1, 0, 1, 2] {
                let x = add(corner, scale(t, step));
                let d = score(x);
                let centre = dot(x, x);
                if t == 0 {
                    assert_eq!([d[i], d[j]], [centre; 2]);
                    continue;
                }
                assert_eq!(d[i] == d[j], i < 3 || closes);
                if d[i] == d[j] {
                    assert_eq!(d[i] < centre && d[i] == *d.iter().min().unwrap(), t > 0);
                }
            }
        }
    }

    // Same square and two opposite rays. Climb from (3,1): the
    // missing north-east crossing is at y=3 or y=2 respectively.
    for q in [1, 2] {
        let score = scores([1, q, q, 1]);
        for y in 1..=4 {
            let [east, north, west, south] = score([3, y]);
            assert!(east.min(north) < west.min(south).min(9 + y * y));
            assert_eq!(east.cmp(&north), y.cmp(&(1 + 2 / q)));
        }
    }

    // Omit the E-W check. Both fit reports (2,1,1,1) and N-S=1
    // with one faulty corner, but give opposite winners at (4,3).
    for east in [1, 2] {
        let d = [east, 2, 2, 2];
        let ratios = [2, 1, 1, 1];
        assert_eq!(
            (0..4)
                .filter(|&i| ratios[i] * d[i] != d[(i + 1) % 4])
                .count(),
            1
        );
        let [e, n, w, s] = scores(d)([4, 3]);
        assert!(e.min(n) < w.min(s).min(25));
        assert_eq!(e < n, east == 2);
    }
}

#[test]
fn power_walls_locate_one_bad_ray_with_hidden_opposites() {
    // Store positive ratios as integer powers of two to keep every
    // product exact. The decoder sees only edge and opposite readings.
    const MAX: usize = 32;
    for m in 2..=MAX / 2 {
        let n = 2 * m;
        let log = |i: usize| ((i % n) * 3 % 5) as i32;
        let mut worst = 0;
        for bad in 0..=n + m {
            // all n+m fixed probes, then no fault
            let report = |i: usize, span: usize| {
                let id = if span == 1 { i } else { n + i };
                log(i + span) - log(i) + 3 * i32::from(id == bad)
            };
            let mut path = [0_i32; MAX + 1];
            for i in 0..n {
                path[i + 1] = path[i] + report(i, 1);
            }
            let error = path[n];
            // Materialize the fixed list; count only entries actually
            // inspected when a query may depend on earlier answers.
            let mut opposite = [0_i32; MAX / 2];
            for (i, value) in opposite[..m].iter_mut().enumerate() {
                *value = report(i, m);
            }
            let mut asked = 0_u32;
            if error != 0 {
                let mut first_half = |i: usize| {
                    let bit = 1 << i;
                    assert_eq!(asked & bit, 0);
                    asked |= bit;
                    path[i + m] - path[i] != opposite[i]
                };
                let first = first_half(0);
                let (mut lo, mut hi) = (0, m);
                while hi - lo > 1 {
                    let mid = (hi + lo) / 2;
                    if first_half(mid) == first {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                let edge = if first { lo } else { m + lo };
                assert_eq!(edge, bad);
                for x in &mut path[edge + 1..=n] {
                    *x -= error;
                }
            }
            worst = worst.max(asked.count_ones());
            // Test the recovered wall against the two true powers.
            // Specify x by its projections on consecutive unit normals.
            // At the tie use H_i = d_next and H_next = d_i in recovered
            // units. The common |x|² cancels from squared distances.
            for i in 0..n {
                let power = |j, h: i64| {
                    let d = 1_i64 << log(j);
                    let weight = d * d - 2 * d;
                    d * d - 2 * d * (1 + h) - weight
                };
                let here = 1_i64 << path[i + 1];
                let next = 1_i64 << path[i];
                for step in [-1_i64, 0, 1] {
                    assert_eq!(power(i, here + step).cmp(&power(i + 1, next)), 0.cmp(&step));
                }
            }
        }
        assert_eq!(worst, n.ilog2() + u32::from(!n.is_power_of_two()));
    }
}

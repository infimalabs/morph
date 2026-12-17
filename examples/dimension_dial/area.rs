//! Exact representatives: normalize once, dividing the area by the squared length.
type Triple = [i64; 3];

fn tick([a, b, c]: Triple) -> Triple {
    [b, c, a + b]
}

fn golden([a, b, c]: Triple) -> Triple {
    [b, a + b, -c]
}

fn dot(u: Triple, v: Triple) -> i64 {
    u.into_iter().zip(v).map(|(a, b)| a * b).sum()
}

fn cross([a, b, c]: Triple, [x, y, z]: Triple) -> Triple {
    [b * z - c * y, c * x - a * z, a * y - b * x]
}

fn read(t: i64, u: Triple, v: Triple) -> (Triple, i64) {
    let q = cross(u, v).map(|s| 2 * s);
    let (uu, vv) = (dot(u, u), dot(v, v));
    (q, t * t + uu + vv)
}

#[test]
fn quadratic_shadow_moves_by_the_dual_only_before_normalization() {
    let pairs = [
        (1, [1, -2, 3], [-2, 4, -6]),
        (0, [1, 0, 0], [0, 1, 0]),
        (0, [1, 0, 0], [0, 2, 0]),
        (0, [2, 0, 0], [0, 1, 0]),
    ];
    let [zero, edge, first, second] = pairs.map(|(t, mut u, mut v)| {
        let start = read(t, u, v);
        let mut q = start.0;
        for _ in 0..9 {
            assert_eq!(
                dot(q, q) + (dot(u, u) - dot(v, v)).pow(2) + 4 * dot(u, v).pow(2),
                (dot(u, u) + dot(v, v)).pow(2)
            );
            let [a, b, c] = q;
            (u, v) = (tick(u), tick(v));
            q = read(t, u, v).0;
            assert_eq!(q, [b - a, c, a]);
        }
        start
    });
    assert_eq!(zero.0, [0; 3]);
    assert_eq!(edge, ([0, 0, 2], 2));
    assert_eq!(first, ([0, 0, 4], 5));
    assert_eq!(first, second);
    let after = |(t, u, v)| read(t, tick(u), tick(v));
    assert_eq!(after(pairs[2]), ([0, 4, 0], 9));
    assert_eq!(after(pairs[3]), ([0, 4, 0], 6));
}

#[test]
fn quadratic_shadow_needs_the_power_sum_even_with_a_full_difference_trace() {
    // Omit the common amplitude 1/(2φⁿ). Return twice each port power
    // to keep the balanced combiner's 1/√2 out of the arithmetic.
    let ports = |u: Triple, v: Triple| {
        [(1, 2), (2, 0), (0, 1)]
            .map(|(i, j)| [1, -1].map(|s| (u[i] + s * v[j]).pow(2) + (v[i] - s * u[j]).pow(2)))
    };
    let v = [0, 1, 0];
    let [plus, minus] = [[1, 1, 0], [1, -1, 0]];
    assert_eq!(ports(plus, v), ports(minus, v));
    let after = [plus, minus].map(|u| {
        let (u, v) = (tick(u), tick(v));
        let outputs = ports(u, v);
        let differences = outputs.map(|[a, b]| a - b);
        // Pair (3,1), untouched channel 2 and the separate scalar t=1.
        let total = outputs[1].iter().sum::<i64>() + 2 * (u[1] * u[1] + v[1] * v[1] + 1);
        let (q, power) = read(1, u, v);
        assert_eq!((differences, total), (q.map(|x| 2 * x), 2 * power));
        (differences, total)
    });
    assert_eq!(after, [([0, 4, 0], 16), ([0, 4, 0], 8)]);
}

#[test]
fn quadratic_shadow_and_two_in_phase_reads_recover_the_frame_at_the_rim() {
    // Work before division by √power. The reference has raw amplitude one.
    let in_phase = |x: i64, y: i64| {
        let power = |s: i64| (x + s).pow(2) + y * y;
        (power(1) - power(-1)) / 4
    };
    let (a, b) = ([1, 4, 8], [8, -4, 1]);
    for (u, v) in [(a, b), (b, a), (b, a.map(|x| -x))] {
        let (q, power) = read(0, u, v);
        assert_eq!(dot(q, q), power * power);
        let x = in_phase(u[0], v[0]);
        let z = in_phase(u[2], v[2]);
        let y = -(q[0] * x + q[2] * z) / q[1];
        assert_eq!([x, y, z], u);
        assert_eq!(cross(q, [x, y, z]), v.map(|s| power * s));
    }

    // Same signed area, reference readings and axis powers. The hidden
    // parallel component uses the whole remaining budget, even at u = 0.
    for a in 0..=5 {
        let u = [a, 0, 0];
        let [plus, minus] = [3, -3].map(|b| {
            let v = [b, a, 0];
            let (q, power) = read(0, u, v);
            assert_eq!(power - q[2], b * b);
            let ports = [0, 1, 2].map(|j| (in_phase(u[j], v[j]), u[j] * u[j] + v[j] * v[j]));
            let next = read(0, tick(u), tick(v));
            ((q, power, ports, next.0), next.1)
        });
        assert_eq!(plus.0, minus.0);
        assert_eq!(plus.1 - minus.1, 12 * a);
    }
}

#[test]
fn quadratic_shadow_full_wedge_predicts_the_rim_but_can_lose_the_divisor_inside() {
    // Keep the common denominator separate from the six signed areas.
    let wedge = |t, u, v: Triple| {
        let (q, d) = read(t, u, v);
        let w = v.map(|x| 2 * t * x);
        assert_eq!(dot(w, q), 0);
        let gram = [t * t + dot(u, u), dot(u, v), dot(v, v)];
        assert_eq!(dot(w, w) + dot(q, q), 4 * det(gram));
        (w, q, d)
    };
    let e = [1, 0, 0];
    let f = [0, 1, 0];
    // Same scalar, projected area and divisor, but opposite ends of the
    // pure-pair range: one empty row versus two orthogonal equal rows.
    assert_eq!(wedge(1, e, [0; 3]), ([0; 3], [0; 3], 2));
    assert_eq!(wedge(1, [0; 3], e), ([2, 0, 0], [0; 3], 2));

    // Hold the full projected vector at 4e₃/5. Move the parallel component
    // of u into t, keeping both row lengths fixed (9² + 12² = 15²).
    for (t, k) in [(0, 15), (9, 12), (15, 0)] {
        let (w, q, d) = wedge(t, [20, k, 0], [0, 25, 0]);
        assert_eq!(q.map(|x| 5 * x), [0, 0, 4 * d]);
        assert_eq!(dot(w, w) + dot(q, q), d * d - (50 * k).pow(2));
    }

    for (scale, divisor) in [(1, 4), (2, 10)] {
        let v = f.map(|x| x * scale);
        let k = 2 * scale;
        let (w, [a, b, c], d) = wedge(1, e, v);
        assert_eq!((w, [a, b, c], d), ([0, k, 0], [0, 0, k], 3 * scale));
        assert_eq!(
            wedge(1, tick(e), tick(v)),
            (tick(w), [b - a, c, a], divisor)
        );
    }

    // At the rim the skew area matrix divided by d has BBᵀ = P.
    // Forecast by advancing its columns, independently of the original pair.
    let (t, mut u, mut v) = (1, [1, 1, 0], [1, -1, 1]);
    let (w, [a, b, c], d) = wedge(t, u, v);
    assert_eq!(dot(w, w) + dot([a, b, c], [a, b, c]), d * d);
    let mut columns = [w.map(|x| -x), [0, -c, b], [c, 0, -a], [-b, a, 0]];
    for _ in 0..9 {
        columns = columns.map(tick);
        let trace = dot(w, w) + columns.iter().map(|&x| dot(x, x)).sum::<i64>();
        (u, v) = (tick(u), tick(v));
        assert_eq!(trace, 2 * d * read(t, u, v).1);
    }
}

// Displacements in (t,u); area slots in the same (w,Q) order as above.
type Four = [i64; 4];
const PLANES: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (2, 3), (3, 1), (1, 2)];

fn wedge(a: Four, b: Four) -> [i64; 6] {
    PLANES.map(|(i, j)| a[i] * b[j] - a[j] * b[i])
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
struct Trace {
    end: Four,
    area: [i64; 6],
}

impl Trace {
    fn then(self, other: Self) -> Self {
        let join = wedge(self.end, other.end);
        Self {
            end: std::array::from_fn(|i| self.end[i] + other.end[i]),
            area: std::array::from_fn(|i| self.area[i] + other.area[i] + join[i]),
        }
    }

    fn record(steps: &[Four]) -> Self {
        steps.iter().fold(Self::default(), |path, &end| {
            path.then(Self { end, area: [0; 6] })
        })
    }

    fn project(self, x: Four, y: Four) -> i64 {
        self.area.iter().zip(wedge(x, y)).map(|(a, b)| a * b).sum()
    }
}

#[test]
fn planimeter_merges_before_the_plane_is_known() {
    // Independent reading in a translated plane, including the closing chord.
    let planar = |steps: &[Four], x: Four, y: Four| {
        let (mut a, mut b, mut sum) = (3, -7, 0);
        for step in steps {
            let read = |r: Four| step.iter().zip(r).map(|(u, v)| u * v).sum::<i64>();
            let (c, d) = (a + read(x), b + read(y));
            sum += a * d - b * c;
            (a, b) = (c, d);
        }
        sum - 7 * a - 3 * b
    };
    let path = [
        [1, 0, 0, 0],
        [0, 1, 0, 0],
        [-1, -1, 0, 0],
        [0, 0, 1, 0],
        [0, 0, 0, 1],
        [0, 0, -1, -1],
        [2, 1, -3, 4],
    ];
    let whole = Trace::record(&path);
    assert_eq!(whole.area, [1, 0, 0, 1, 0, 0]); // w·Q = 1
    let mut reverse = path.map(|s| s.map(|x| -x));
    reverse.reverse();
    assert_eq!(Trace::record(&reverse).area, whole.area.map(|x| -x));
    for i in 0..=path.len() {
        for j in i..=path.len() {
            let a = Trace::record(&path[..i]);
            let b = Trace::record(&path[i..j]);
            let c = Trace::record(&path[j..]);
            assert_eq!(a.then(b).then(c), whole);
            assert_eq!(a.then(b.then(c)), whole);
        }
    }

    let axis = |i| std::array::from_fn(|j| i64::from(i == j));
    for (i, j) in PLANES {
        let (x, y) = (axis(i), axis(j));
        for n in 0..=path.len() {
            let prefix = &path[..n];
            assert_eq!(Trace::record(prefix).project(x, y), planar(prefix, x, y));
        }
    }
    let (x, y) = ([1, -2, 3, 4], [-3, 2, 1, 5]);
    assert_eq!(whole.project(x, y), planar(&path, x, y));
    assert_eq!(whole.project(y, x), -planar(&path, x, y));

    // Change chart with an open triangle, then append the rest.
    let turn = |[t, a, b, c]: Four| {
        let [i, j, k] = tick([a, b, c]);
        [t, i, j, k]
    };
    let Trace {
        end,
        area: [i, j, k, a, b, c],
    } = Trace::record(&path[..5]);
    let moved = Trace {
        end: turn(end),
        area: [j, k, i + j, b - a, c, a],
    };
    let turned = path.map(turn);
    let resumed = moved.then(Trace::record(&turned[5..]));
    assert_eq!(resumed, Trace::record(&turned));
    assert_eq!(resumed.project(x, y), planar(&turned, x, y));

    // Drop axis 0, pad back with zero. Two closed prefixes now tie.
    let cut = path.map(|[_, a, b, c]| [0, a, b, c]);
    assert_eq!(Trace::record(&cut[..6]), Trace::record(&cut[3..6]));
    assert_eq!(Trace::record(&path[3..]).end, whole.end);
    assert_eq!(whole.project(axis(0), axis(1)), 1);
    assert_eq!(planar(&path[3..], axis(0), axis(1)), 0);
    let bow = [[2, 2, 0, 0], [-2, 0, 0, 0], [2, -2, 0, 0], [-2, 0, 0, 0]];
    assert_eq!(planar(&bow, axis(0), axis(1)), 0);
    assert_eq!(Trace::record(&bow), Trace::default());
}

#[test]
fn planimeter_charges_for_independent_diagonals_not_their_support() {
    // Close under single steps, without constructing any prescribed loops.
    let count = |steps: &[Four], m| {
        let mut seen = std::collections::HashSet::from([Trace::default()]);
        let mut pending = vec![Trace::default()];
        while let Some(prefix) = pending.pop() {
            for &step in steps {
                let mut next = prefix.then(Trace::record(&[step]));
                next.end = next.end.map(|x| x.rem_euclid(m));
                next.area = next.area.map(|x| x.rem_euclid(m));
                if seen.insert(next) {
                    pending.push(next);
                }
            }
        }
        seen.len()
    };
    let mut axes: Vec<Four> = (0..4)
        .map(|i| std::array::from_fn(|j| i64::from(i == j)))
        .collect();
    assert_eq!(count(&axes[..2], 3), 27);
    assert_eq!(count(&axes[..2], 4), 32);
    assert_eq!(count(&axes, 2), 16);
    axes.push([1; 4]);
    assert_eq!(count(&axes, 2), 32);
    for (i, j) in PLANES {
        axes.push(std::array::from_fn(|k| i64::from(k == i || k == j)));
    }
    assert_eq!(count(&axes, 2), 1024);
}

#[test]
fn planimeter_and_edge_counts_miss_two_bits_of_a_rolling_cube() {
    // Start at (0,0) on the seam. Number horizontal edges left to right
    // on each row, then the three verticals. Positive means east or north.
    let roll = |laps: &[[u8; 4]]| {
        let mut traffic = [0; 7];
        let mut trace = Trace::default();
        let mut signs = (false, false); // negative top, negative east
        let mut faces = [1, 2, 3, -1, -2, -3];
        for &step in laps.as_flattened() {
            // Independent six-label roll, without opposite-face arithmetic.
            let [t, e, n, d, w, s] = faces;
            let (dx, dy, next) = match step {
                b'E' => (1, 0, [w, t, n, e, d, s]),
                b'W' => (-1, 0, [e, d, n, w, t, s]),
                b'N' => (0, 1, [s, e, t, n, w, d]),
                b'S' => (0, -1, [n, e, d, s, w, t]),
                _ => unreachable!(),
            };
            faces = next;

            let [x, y, ..] = trace.end;
            let odd = (x + y) & 1 != 0;
            let (top, east) = signs;
            let north = odd ^ top ^ east;
            signs = if dx != 0 {
                (east ^ (dx > 0), top ^ (dx < 0))
            } else {
                (north ^ (dy > 0), east)
            };
            let edge = if dx != 0 {
                1 + x.min(x + dx) + 2 * y
            } else {
                5 + x
            };
            traffic[edge as usize] += dx + dy;
            trace = trace.then(Trace::record(&[[dx, dy, 0, 0]]));

            // Restore at every cut, including cuts inside a lap.
            let [a, b, c, d, e, f, g] = traffic;
            let axis = -a + b + c - d + e - f + g;
            let label = |i: i64, negative| {
                let face = 1 + i.rem_euclid(3);
                if negative { -face } else { face }
            };
            let side = if odd { 1 } else { -1 }; // colour after the roll
            let (t, e) = signs;
            let restored = [
                label(axis, t),
                label(axis + side, e),
                label(axis - side, !odd ^ t ^ e),
            ];
            assert_eq!(restored, faces[..3]);
        }
        (traffic, trace, [faces[0], faces[4]]) // top now and after east
    };

    let (a, b, undo_b) = (*b"ENWS", *b"NWSE", *b"WNES");
    assert_eq!(roll(&[*b"EWNS", a, b, undo_b]), roll(&[a]));
    assert_eq!(roll(&[a, a, a]).2, roll(&[]).2);
    assert_ne!(roll(&[a, b]).2[0], roll(&[b, a]).2[0]);
    let (counts, area, _) = roll(&[a, a, b, b]);
    let mut readings = std::collections::HashSet::new();
    for ([i, j, k, l], expected) in [
        ([a, b, a, b], [1, -2]),
        ([a, a, b, b], [-1, 2]),
        ([b, b, a, a], [1, 2]),
        ([a, b, b, a], [-1, -2]),
    ] {
        let path = [i, j, k, l, a, undo_b, a, undo_b];
        for n in [4, 6, 8] {
            let (traffic, trace, pair) = roll(&path[..n]);
            assert_eq!(trace, area);
            if n == 4 {
                assert_eq!(traffic, counts);
                assert_eq!(pair, expected);
            }
            assert!(readings.insert(pair));
        }
    }
    assert_eq!(readings.len(), 12);
}

// Restrict the squared-length changes to a basis of the initial normal plane.
// Coefficients multiply (X₁₁, X₁₂, X₂₂) of a symmetric two-by-two matrix.
fn rows(mut u: Triple, mut v: Triple) -> [Triple; 5] {
    let gram = |a, b| [dot(a, a), 2 * dot(a, b), dot(b, b)];
    let base = gram(u, v);
    std::array::from_fn(|_| {
        (u, v) = (tick(u), tick(v));
        let now = gram(u, v);
        std::array::from_fn(|i| now[i] - base[i])
    })
}

fn det([a, b, c]: Triple) -> i64 {
    a * c - b * b
}

#[test]
fn small_area_hides_shape_but_not_a_large_next_radius_change() {
    let [e, f] = [[1, 0, 0], [0, 1, 0]];
    let [a, _, b, c, _] = rows(e, f);
    assert_ne!(dot(cross(a, b), c), 0);
    for n in [2_i64, 4, 8, 16, 32, 64] {
        let scale = n * n + 1;
        let (mut u, mut v) = (e, f);
        // X differs by (n²−1)/scale on each diagonal after normalization.
        assert!(5 * (n * n - 1) >= 3 * scale);
        for j in 0..=5 {
            let (q, g) = read(0, u.map(|x| n * x), v);
            let (p, h) = read(0, u, v.map(|x| n * x));
            assert_eq!(q, p);
            if j == 0 {
                assert_eq!((q, g, h), ([0, 0, 2 * n], scale, scale));
            }
            // The rays agree. Compare |q/g − q/h|² to r² = (2n/scale)²
            // by clearing denominators, on the same pair at every tick.
            let left = i128::from(dot(q, q)) * i128::from((h - g) * scale).pow(2);
            let right = i128::from(2 * n * g * h).pow(2);
            if matches!(j, 1 | 3 | 4) {
                assert!(left <= 4 * right);
            }
            if j == 1 {
                assert!(16 * left >= right);
            }
            if j == 5 {
                assert!(400 * left >= right && left <= right);
            }
            (u, v) = (tick(u), tick(v));
        }
    }
}

#[test]
fn six_noisy_areas_can_change_both_the_normal_and_the_radius() {
    // Squared distance of normalized areas, kept as a fraction.
    let gap = |(q, g): (Triple, i64), (p, h): (Triple, i64)| {
        let diff: Triple = std::array::from_fn(|i| h * q[i] - g * p[i]);
        (
            diff.map(|x| i128::from(x).pow(2)).iter().sum::<i128>(),
            i128::from(g * h).pow(2),
        )
    };
    for n in [4, 8, 16, 32] {
        for (mut v, mut w) in [
            ([-2 * n, 0, n], [-2 * n, 0, n + 1]), // tilt off (1,1,2)
            ([-2, 0, 1], [0, 0, 1]),              // fixed tilt near zero
            ([-2, 0, 1], [0; 3]),                 // compare to zero
        ] {
            let mut u = [-n, n, 0];
            let (q, g) = read(0, u, v);
            let (p, h) = read(0, u, w);
            assert_eq!(q, [q[0], q[0], 2 * q[0]]);
            assert_ne!(dot(q, q) * h * h, dot(p, p) * g * g);
            if p != [0; 3] {
                assert_ne!(cross(q, p), [0; 3]);
            }
            let (a, b) = gap((q, g), (p, h));
            // Initial squared error shrinks as 1/n². Compare all later
            // errors, including the forecast, to this first observed one.
            let scaled = a * i128::from(n * n);
            assert!(100 * scaled >= b && scaled <= 16 * b);
            for _ in 1..=6 {
                (u, v, w) = (tick(u), tick(v), tick(w));
                let (c, d) = gap(read(0, u, v), read(0, u, w));
                assert!(c * b <= 100 * a * d);
            }
        }
    }
}

#[test]
fn five_areas_can_hide_the_next_radius_but_the_sixth_resolves_it() {
    let history = |t, mut u| -> [_; 6] {
        let mut v = [0, 0, 1];
        std::array::from_fn(|_| {
            let at = read(t, u, v);
            (u, v) = (tick(u), tick(v));
            at
        })
    };
    let a = history(2, [-1, 1, 0]);
    let b = history(0, [-1, 1, -2]);
    assert_eq!(a[..5], b[..5]);
    assert_eq!(a[0], ([2, 2, 0], 7));
    assert_eq!(a[5], ([2, 2, -2], 12));
    assert_eq!(b[5], ([2, 2, -2], 20));

    // The two exceptional lines have opposite signs of the missing determinant.
    for (z, count) in [(0, 4), (2, 5)] {
        let r = rows([-1, 1, 0], [-z, 0, 1]);
        let d = cross(r[0], r[1]);
        assert!(r[..count].iter().all(|&row| dot(row, d) == 0));
        if z == 0 {
            assert!(det(d) < 0);
            assert_ne!(dot(r[4], d), 0);
        } else {
            assert!(det(d) > 0);
        }
    }
}

#[test]
fn no_two_later_ticks_can_always_resolve_the_shape_even_if_chosen_adaptively() {
    let (u, v) = ([-1, 1, -1], [-1, 0, 10]);
    assert_eq!(cross(u, v), [10, 11, 1]);
    let r = rows(u, v);
    assert_ne!(dot(cross(r[0], r[1]), r[2]), 0);
    let shape = [2, 1, 1];
    for (i, &a) in r.iter().enumerate() {
        for &b in &r[i + 1..] {
            let d = cross(a, b);
            let scale = -det(d);
            assert!(scale > 0);
            let slope = d[0] - 2 * d[1] + 2 * d[2];
            let other = std::array::from_fn(|j| scale * shape[j] + slope * d[j]);
            assert!(other[0] > 0);
            assert_eq!(det(other), scale * scale * det(shape));
            let tied = |row| dot(row, other) == scale * dot(row, shape);
            assert!(tied(a) && tied(b));
            assert!(r.iter().any(|&row| !tied(row)));
        }
    }
}

#[test]
fn two_plastic_steps_separate_a_pair_after_any_golden_prefix() {
    let exchange = |t, u, v| {
        let ([x, y, z], divisor) = read(t, golden(u), golden(v));
        assert_eq!(read(t, tick(u), tick(v)), ([x, -z, y], divisor));
    };
    exchange(1, [1, 2, 3], [2, 0, 1]);
    let [mut u, mut w, mut v] = [[0, 1, 1], [0, 1, -1], [0, 0, 1]];
    for _ in 0..24 {
        assert_eq!(read(0, u, v), read(0, w, v));
        exchange(0, u, v);
        exchange(0, w, v);
        assert_eq!(read(0, tick(u), tick(v)), read(0, tick(w), tick(v)));
        let twice = |a| tick(tick(a));
        let (q, g) = read(0, twice(u), twice(v));
        let (p, h) = read(0, twice(w), twice(v));
        assert_eq!(q, p);
        assert_ne!(q, [0; 3]);
        assert_eq!(g - h, 4 * v[2] * u[1]);
        assert_ne!(g, h);
        [u, w, v] = [u, w, v].map(golden);
    }
}

#[test]
fn two_three_tick_runs_recover_the_ellipse_from_normalized_vectors() {
    // A reading is a vector of fractions with a common denominator.
    // Scale the recovered M by the denominator chosen for the first q.
    let recover = |(q, p): (Triple, i64), samples: [(Triple, i64); 5]| {
        let dual_t = |[x, y, z]: Triple| [y - x, z, x];
        let [x, y, z] = q;
        let t = dual_t(q);
        let tt = dual_t(t);
        let gt = dual_t([y - x, x, -z]);
        let dual = [t, tt, gt, dual_t(tt), dual_t(gt)];
        let [t, tt, gt, ttt, gtt] = std::array::from_fn(|i| {
            let (n, d) = samples[i];
            let j = n.iter().position(|&x| x != 0).unwrap();
            dual[i][j] * d / n[j]
        });
        let (h, ht, hg, htt, hgt) = (t - p, tt - t, gt - t, ttt - tt, gtt - gt);
        // Twice the particular solution at M_yy = 0.
        let a = hg - 2 * h;
        let c = htt - hg + h + hgt;
        let e = 2 * c - hgt - ht;
        let f = ht - c;
        let m = [[2 * a, h, e], [h, 0, f], [e, f, 2 * c]];
        let d = [[-2, -1, 2], [-1, 2, -1], [2, -1, 2]];
        let i = d.iter().position(|&row| dot(row, q) != 0).unwrap();
        let b = -dot(m[i], q) / dot(d[i], q);
        std::array::from_fn::<_, 3, _>(|i| {
            std::array::from_fn::<_, 3, _>(|j| (m[i][j] + b * d[i][j]) / 2)
        })
    };
    for (t, u, v) in [
        (0, [1, 0, 0], [0, 1, 0]),
        (2, [1, 0, 0], [0, 0, 1]),
        // The first two components of Dq vanish. Reverse the normal too.
        (100, [-2, -1, 2], [-1, 2, -1]),
        (100, [-1, 2, -1], [-2, -1, 2]),
    ] {
        let pair = [u, v];
        let first = pair.map(tick);
        let tt = first.map(tick);
        let gt = pair.map(golden).map(tick);
        let samples = [first, tt, gt, tt.map(tick), gt.map(tick)].map(|[x, y]| {
            let (q, p) = read(t, x, y);
            // The fraction's denominator is not itself the power.
            (q.map(|a| 3 * a), 3 * p)
        });
        let m = recover(read(t, u, v), samples);
        for (i, row) in m.into_iter().enumerate() {
            assert_eq!(row, std::array::from_fn(|j| u[i] * u[j] + v[i] * v[j]));
        }
    }
}

#[test]
fn one_adaptive_three_tick_run_or_unlimited_two_tick_runs_can_miss_a_split() {
    let choices: [fn(Triple) -> Triple; 2] = [tick, golden];
    let base = [[1, 0, 0], [0, 0, 1]];
    for (first, other, rival) in [
        (choices[0], choices[1], [[1, 0, 0], [-2, 0, 1]]),
        (choices[1], choices[0], [[1, 0, 2], [0, 0, 1]]),
    ] {
        let tied = |[u, v]: [Triple; 2], [x, y]: [Triple; 2]| read(2, u, v) == read(0, x, y);
        assert!(tied(base, rival));
        let (a, b) = (base.map(first), rival.map(first));
        assert!(tied(a, b));
        for second in choices {
            let (c, d) = (a.map(second), b.map(second));
            assert!(tied(c, d));
            for third in choices {
                assert!(tied(c.map(third), d.map(third)));
            }
        }
        assert!(!tied(base.map(other).map(tick), rival.map(other).map(tick)));
    }

    let [u, v] = [[2, 0, 0], [1, 1, 0]];
    let [r, s] = [[1, -1, 0], [0, 2, 0]];
    assert_eq!(read(0, u, v), read(0, r, s));
    for first in choices {
        assert_eq!(read(0, first(u), first(v)), read(0, first(r), first(s)));
        for second in choices {
            let probe = |x| second(first(x));
            assert_eq!(read(0, probe(u), probe(v)), read(0, probe(r), probe(s)));
        }
    }
    let ttt = |x| tick(tick(tick(x)));
    let after = |x, y| read(0, ttt(x), ttt(y));
    assert_eq!(after(u, v).0, after(r, s).0);
    assert_ne!(after(u, v).0, [0; 3]);
    assert_eq!((after(u, v).1, after(r, s).1), (17, 13));

    // A quarter turn leaves the original forecasts alone, not the twin's.
    let twin = |x: Triple, y: Triple| {
        let reflected = std::array::from_fn(|i| x[i] - 2 * dot(x, y) * y[i] / dot(y, y));
        read(0, tick(reflected), tick(y))
    };
    let minus_u = u.map(|a| -a);
    assert_eq!(read(0, u, v), read(0, v, minus_u));
    assert_eq!(after(u, v), after(v, minus_u));
    let (a, b) = (twin(u, v), twin(v, minus_u));
    assert_eq!(a.0, b.0);
    assert_eq!((a.1, b.1), (13, 5));
}

#[test]
fn a_visible_slot_can_read_or_replace_the_hidden_one_before_a_cut() {
    let visible = |[a, b, _]: Triple| [a, b];
    let undo = |x: Triple| {
        let remaining = b"TTGTGG".iter().cycle().skip(1).take(23);
        remaining.fold(x, |v, &step| if step == b'T' { tick(v) } else { golden(v) })
    };
    let cut = [3, -2, 0];
    for c in [-5, 7] {
        let full = [3, -2, c];
        // R⁻¹ = G T⁻¹ opens the same port without stretching the frame.
        let [a, seen, last] = golden(undo(full));
        assert_eq!([a, seen, last], [3, c, 2]);
        let close = |d| [a, -last, d];
        assert_eq!(close(seen), full);
        assert_eq!(close(11), [3, -2, 11]);
        let (mut x, mut y) = (full, cut);
        for _ in 0..24 {
            assert_eq!(visible(x), visible(y));
            (x, y) = (golden(x), golden(y));
        }
        let mut probe = tick(full);
        assert_eq!(visible(probe), [-2, c]);
        assert_eq!(visible(tick(cut)), [-2, 0]);
        assert_eq!(undo(probe), full);
        probe[1] = 11;
        assert_eq!(undo(probe), [3, -2, 11]);
    }
}

#[test]
fn clock_residual_routes_every_channel_but_a_cut_can_lose_the_next_sign() {
    let sub = |a: Triple, b: Triple| std::array::from_fn(|i| a[i] - b[i]);
    let spare = |x| sub(sub(golden(golden(x)), golden(x)), x);
    let project = |x| sub(x, spare(x));
    let axes = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
    for x in axes {
        let z = sub(tick(tick(x)), x);
        for (j, input) in [sub(tick(x), z), z, x].into_iter().enumerate() {
            let y = spare(input);
            let outputs = [sub(tick(tick(y)), y), tick(y), y];
            for (output, axis) in outputs.into_iter().zip(axes) {
                assert_eq!(output, axis.map(|a| a * x[j]));
            }
        }
    }

    let [ex, ey, ez] = axes;
    for sign in [-1, 1] {
        let u = [1, 0, sign];
        assert_eq!((project(u), project(ey)), (ex, ey));
        let (a, b) = (tick(u), tick(ey));
        let (area, power) = read(0, project(a), project(b));
        assert_eq!((area, power), ([0, 0, -2 * sign], 2));
        // For diag(1,1,0) the cofactor is exactly the spare projector.
        assert_eq!(area, spare(read(0, a, b).0));
    }
    assert_eq!(read(0, project(ex), project(ez)), ([0; 3], 1));
    assert_eq!(read(0, project(ez), project(ez)), ([0; 3], 0));
}

fn inverse_rows([a, b, c]: [Triple; 3]) -> [Triple; 3] {
    assert_eq!(dot(a, cross(b, c)), 1);
    [cross(b, c), cross(c, a), cross(a, b)]
}

#[test]
fn moving_reader_keeps_only_relative_plastic_time_until_a_switch() {
    let axes = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
    let lock = |basis, x| inverse_rows(basis).map(|row| dot(row, x));
    let back = |[a, b, c]: Triple| [c - a, a, b];
    let h = |x| back(golden(x));
    let steps: [fn(Triple) -> Triple; 2] = [tick, golden];
    let mut ends = [([0; 3], [0; 3]); 2];
    for ((plastic, padded), s) in ends.iter_mut().zip([1, 2]) {
        let start = [s, 0, 0];
        let (mut basis, mut probe, mut relative) = (axes, start, start);
        for advance in [tick as fn(Triple) -> Triple, back] {
            for _ in 0..12 {
                basis = basis.map(advance);
                probe = advance(advance(probe));
                relative = advance(relative);
                assert_eq!(lock(basis, probe), relative);
            }
        }
        assert_eq!((basis, probe), (axes, start));

        // One tick cannot distinguish I from H, even with both switches.
        for reader in steps {
            for drive in steps {
                assert_eq!(
                    lock(axes.map(reader), drive(start)),
                    lock(axes.map(h).map(reader), drive(h(start)))
                );
            }
        }
        let after = |first: fn(Triple) -> Triple| {
            let b = axes.map(first);
            let x = first(start);
            assert_eq!(lock(b, x), start);
            let observed = lock(b.map(tick), golden(x));
            assert_eq!(observed, lock(b, h(x)));
            observed
        };
        *plastic = after(tick);
        *padded = after(golden);
        assert_eq!(*plastic, [s, -s, 0]);
        assert_eq!(*padded, [2 * s, -s, -s]);
    }
    let [(lo, other), (hi, _)] = ends;
    assert_eq!(hi[0], other[0]); // Both include their shared boundary.
    assert_ne!(hi[2], other[2]);
    assert!(hi[0] + lo[1] > 0); // A false alarm from mixing endpoints.

    // All two-tick continuations. Undo the reader in reverse order
    // independently of the determinant-one lock at each prefix.
    let inverse: [fn(Triple) -> Triple; 2] = [back, |[a, b, c]| [b - a, a, -c]];
    let mut rows = [[0; 9]; 16];
    for (word, row) in rows.iter_mut().enumerate() {
        let [a, b, c, d] = [0, 1, 2, 3].map(|i| (word >> i) & 1_usize);
        let first = axes.map(steps[a]);
        let second = first.map(steps[c]);
        let apply = |x| {
            let p = steps[b](x);
            let q = steps[d](p);
            assert_eq!(lock(first, p), inverse[a](p));
            let observed = lock(second, q);
            assert_eq!(observed, inverse[a](inverse[c](q)));
            observed
        };
        assert_eq!(apply([0; 3]), [0; 3]);
        row.copy_from_slice(axes.map(apply).as_flattened());
    }
    assert!(full_column_rank(&mut rows));
}

#[test]
fn moving_reader_linear_ports_need_nine_products_each() {
    let axes = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
    let steps: [fn(Triple) -> Triple; 2] = [tick, golden];
    // r -> r U^-1, independently of recomputing the inverse from basis columns.
    let dual: [fn(Triple) -> Triple; 2] = [|[a, b, c]| [b - a, c, a], |[a, b, c]| [b - a, a, -c]];
    let lift = |x: Triple, r: Triple| x.map(|v| r.map(|w| v * w));
    let transpose = |p: [Triple; 3]| [0, 1, 2].map(|i| p.map(|row| row[i]));

    // Same launch, all independent five-tick histories. Check every prefix.
    let mut readers = [[0; 9]; 32];
    let mut probes = [[0; 3]; 32];
    for (u, reader) in readers.iter_mut().enumerate() {
        for (v, probe) in probes.iter_mut().enumerate() {
            let (mut basis, mut x) = (axes, axes[0]);
            let mut rows = axes;
            let mut products = rows.map(|r| lift(x, r));
            for i in 0..5 {
                let (a, b) = ((u >> i) & 1, (v >> i) & 1);
                basis = basis.map(steps[a]);
                x = steps[b](x);
                rows = rows.map(dual[a]);
                products = products.map(|p| transpose(transpose(p.map(dual[a])).map(steps[b])));
                assert_eq!(rows, inverse_rows(basis));
                assert_eq!(products, rows.map(|r| lift(x, r)));
                assert_eq!(
                    products.map(|p| p[0][0] + p[1][1] + p[2][2]),
                    rows.map(|r| dot(r, x))
                );
            }
            reader.copy_from_slice(rows.as_flattened());
            *probe = x;
        }
    }
    // Independent choices give the Cartesian product of these spanning sets.
    // The two-tick continuations above test all nine entries of each block.
    assert!(full_column_rank(&mut readers));
    assert!(full_column_rank(&mut probes));
}

#[test]
fn restarting_from_the_ellipse_commutes_with_each_step_and_its_inverse() {
    // Use unnormalized numerators, with one common power denominator.
    let ellipse = |x: Triple, y: Triple| {
        std::array::from_fn::<_, 3, _>(|i| {
            std::array::from_fn::<_, 3, _>(|j| x[i] * x[j] + y[i] * y[j])
        })
    };
    let untick = |[x, y, z]: Triple| [z - x, x, y];
    let ungolden = |[x, y, z]: Triple| [y - x, x, -z];
    let steps: [fn(Triple) -> Triple; 6] = [tick, golden, tick, untick, ungolden, untick];
    for (t, x, y) in [
        (0, [1, 0, 0], [0, 1, 0]),
        (-2, [0, 1, 3], [0, -2, 1]),
        (1, [1, 2, 3], [-2, -4, -6]),
        (1, [0; 3], [0; 3]),
    ] {
        let (mut u, mut v) = (x, y);
        for step in steps {
            let (q, power) = read(t, u, v);
            let m = ellipse(u, v);
            (u, v) = (step(u), step(v));
            let (next, divisor) = read(t, u, v);
            if q == [0; 3] {
                // All zero readings admit the same stationary pole.
                assert_eq!(next, read(1, step([0; 3]), step([0; 3])).0);
                continue;
            }
            let i = (0..3).find(|&i| m[i][i] > 0).unwrap();
            let s = m[i][i];
            let mut axis = [0; 3];
            axis[i] = 1;
            let a = step(m[i]);
            let b = step(cross(q, axis).map(|z| z / 2));
            // Clear √s on both lifted columns, hence s on their products.
            let lift_square = power - m[0][0] - m[1][1] - m[2][2];
            let (area, columns) = read(0, a, b);
            assert_eq!(area, next.map(|z| z * s));
            assert_eq!(columns + lift_square * s, divisor * s);
            assert_eq!(ellipse(a, b), ellipse(u, v).map(|row| row.map(|z| z * s)));
        }
        assert_eq!((u, v), (x, y));
    }
}

type Frame = [Triple; 3];

// Meet once on all three axes. Keep multiplicities for shortest words.
fn assert_shortest_switch_words(
    axes: Frame,
    targets: impl Iterator<Item = (Frame, usize, usize)> + Clone,
    inverse: [fn(Triple) -> Triple; 2],
) {
    fn extend(level: &mut Vec<Frame>, [a, b]: [fn(Triple) -> Triple; 2]) {
        for i in 0..level.len() {
            let frame = level[i];
            level[i] = frame.map(a);
            level.push(frame.map(b));
        }
    }
    const SPLIT: usize = 17;
    let mut level = Vec::with_capacity(1 << SPLIT);
    level.push(axes);
    for _ in 1..=SPLIT {
        extend(&mut level, [tick, golden]);
        for (target, _, _) in targets.clone() {
            assert!(!level.contains(&target));
        }
    }
    let mut prefixes = std::collections::HashMap::with_capacity(level.len());
    for frame in level.drain(..) {
        *prefixes.entry(frame).or_insert(0_usize) += 1;
    }
    for (target, last, count) in targets {
        level.clear();
        level.push(target);
        for n in SPLIT + 1..=last {
            extend(&mut level, inverse);
            let hits: usize = level.iter().filter_map(|v| prefixes.get(v)).sum();
            assert_eq!(hits, if n == last { count } else { 0 });
        }
    }
}

// A = positive shear, B = T followed by the negative shear (cycle).
// Spell B⁻¹ A⁻¹ B A in time order. The reader never has to pause.
fn assert_shear_cycle(
    axes: Frame,
    shear: &[u8],
    negative_shear: &[u8],
    step: impl Fn(u8) -> fn(Triple) -> Triple,
) {
    let cycle = || b"T".iter().chain(negative_shear);
    let circuit = b"TTGTGG";
    let undo = |letter: &u8| {
        let start = circuit.iter().position(|c| c == letter).unwrap();
        circuit.iter().cycle().skip(start + 1).take(23)
    };
    let mut probe = axes[0];
    for expected in [[1, 0, 1], [1, -1, 2]] {
        let reverse = cycle().rev().chain(shear.iter().rev()).flat_map(undo);
        let mut reader = axes;
        for (i, &letter) in reverse.chain(cycle()).chain(shear).enumerate() {
            reader = reader.map(step(circuit[i % circuit.len()]));
            probe = step(letter)(probe);
        }
        assert_eq!((reader, probe), (axes, expected));
    }
}

#[test]
fn forward_switches_return_the_frame_and_generate_a_shear_and_cycle() {
    let axes = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
    let untick = |[a, b, c]: Triple| [c - a, a, b];
    let ungolden = |[a, b, c]: Triple| [b - a, a, -c];
    let turn = |[a, b, c]: Triple| [a, -c, b];
    let h = |[a, b, c]: Triple| [b, a + b, c];
    let p = |[a, b, c]: Triple| [a, -a - c, 3 * a + b + c];
    let m = |x| golden(tick(golden(untick(untick(x)))));
    let step = |letter| -> fn(Triple) -> Triple {
        match letter {
            b'T' => tick,
            b'G' => golden,
            _ => unreachable!(),
        }
    };
    let run = |word: &[u8], x| word.iter().fold(x, |v, &letter| step(letter)(v));
    let words: [(&[u8], _); 4] = [
        (
            b"TGTGGTTGTGGTTGTGGTTGTGGG",
            axes.map(|[a, b, c]| [a, c, -b]),
        ),
        (
            b"TTGGGGTGGTTGTGGTTGTGGTTGTGGGTGGTG",
            axes.map(turn).map(turn),
        ),
        (
            b"TTGGTGTTTGTTGTTGTGTTTGTTTGTGTGGTG",
            axes.map(|[a, b, c]| [a, b, c + a]),
        ),
        (
            b"TTGTGGTTGTTTTTTGTTTGTGTTGTGGGTTGTGG",
            axes.map(|[a, b, c]| [a, b, c - a]),
        ),
    ];
    for (word, target) in words {
        assert_eq!(axes.map(|v| run(word, v)), target);
    }
    let [x, y, z] = axes.map(p);
    assert_eq!(dot(cross(x, y), z), 1);
    for v @ [a, b, c] in axes {
        assert_eq!(tick(untick(v)), v);
        assert_eq!(golden(ungolden(v)), v);
        assert_eq!(tick(ungolden(v)), turn(v));
        assert_eq!(run(b"TTGTGG", p(v)), p(turn(v)));
        assert_eq!(m(m(v)), [a, b, c - a]);
        assert_eq!(m(m(tick(v))), [b, c, a]);
        for w in axes {
            assert_eq!(dot(h(v), tick(w)), dot(tick(v), h(w)));
            assert_eq!(dot(h(v), golden(w)), dot(golden(v), h(w)));
        }
    }

    assert_shear_cycle(axes, words[2].0, words[3].0, step);

    // For the displayed witnesses only shorter lengths need to be excluded.
    let counts = [
        (axes, 24, 12),
        (axes.map(untick), 23, 6),
        (axes.map(ungolden), 23, 6),
        (axes.map(turn), 24, 6),
    ];
    let targets = counts
        .into_iter()
        .chain(words.map(|(w, frame)| (frame, w.len() - 1, 0)));
    assert_shortest_switch_words(axes, targets, [untick, ungolden]);
    for mut block in [*b"TTGTGG", *b"GGTGTT"] {
        for _ in 0..6 {
            assert_eq!(axes.map(|v| (0..4).fold(v, |x, _| run(&block, x))), axes);
            block.rotate_left(1);
        }
    }
}

// Ticks 1..=N. Each row acts on (xx, yy, zz, xy, xz, yz).
fn trace_changes<const N: usize>() -> [[i64; 6]; N] {
    let mut basis = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
    std::array::from_fn(|_| {
        basis = basis.map(tick);
        let [x, y, z] = basis;
        let [a, b, c] = basis.map(|u| dot(u, u) - 1);
        [a, b, c, 2 * dot(x, y), 2 * dot(x, z), 2 * dot(y, z)]
    })
}

fn determinant([a, b, c, d, e, f]: [i64; 6]) -> i64 {
    a * b * c + 2 * d * e * f - a * f * f - b * e * e - c * d * d
}

fn response(row: [i64; 6], difference: [i64; 6]) -> i64 {
    row.into_iter().zip(difference).map(|(a, b)| a * b).sum()
}

#[test]
fn a_fixed_timer_cannot_skip_any_of_the_first_six_areas() {
    let rows = trace_changes::<7>();
    let changes = |difference| rows.map(|row| response(row, difference));
    let first = [-2, 0, 0, 1, 1, -1];
    for (difference, response) in [
        (first, [2, 0, 0, 0, 0, 0, -4]),
        ([0, 0, 2, 0, -3, 1], [0, 4, 0, 0, 0, -2, 4]),
        ([4, 0, 0, 0, -1, 0], [0, 0, 2, 0, 0, 6, 8]),
        ([0, 0, 2, 0, 1, -1], [0, 0, 0, 0, 4, 6, 12]),
    ] {
        assert_eq!(changes(difference), response);
        assert_eq!(determinant(difference), 0);
        let [a, _, c, _, e, _] = difference;
        assert!(det([a, e, c]) < 0);
    }

    // A determinant zero strictly between these endpoints is indefinite:
    // the second diagonal stays positive and the third becomes negative.
    let left = [6, 4, 0, -2, -3, 0];
    let right = [0, 4, -6, -2, -3, 3];
    assert_eq!(changes(left), [0, 0, 0, 2, 0, 12, 24]);
    assert_eq!(changes(right), [0, 0, 0, 8, 0, 6, 12]);
    assert_eq!((determinant(left), determinant(right)), (-36, 24));
    assert!(left[1] > 0 && right[1] > 0 && left[2] == 0 && right[2] < 0);

    // Only tick 1 omitted: det(u D₁ + v K) = 2u²v. The two pure cubes
    // vanish, so values at (1, ±1) pin down both mixed coefficients.
    let k = [-8, -4, -2, 2, 3, 1];
    assert_eq!(&changes(k)[..5], &[0; 5]);
    assert_eq!(determinant(k), 0);
    assert!(k[0] < 0 && det([k[0], k[3], k[1]]) > 0);
    for v in [-1, 1] {
        let mixed = std::array::from_fn(|i| first[i] + v * k[i]);
        assert_eq!(determinant(mixed), 2 * v);
    }
}

// If the quadrics multiplied by x, y, z span all cubics, their only
// common zero is the origin. Full column rank modulo a prime suffices.
fn spans_cubics(quadrics: [[i64; 6]; 4]) -> bool {
    // Columns: xxx xxy xxz xyy xzz xyz yyy yzz yyz zzz.
    let products = [[0, 3, 4, 1, 2, 5], [1, 6, 7, 3, 5, 8], [2, 8, 9, 5, 4, 7]];
    let mut rows = [[0_i64; 10]; 12];
    for (block, quadric) in rows.chunks_exact_mut(3).zip(quadrics) {
        for (row, indices) in block.iter_mut().zip(products) {
            for (index, coefficient) in indices.into_iter().zip(quadric) {
                row[index] = coefficient;
            }
        }
    }
    full_column_rank(&mut rows)
}

fn full_column_rank<const N: usize>(rows: &mut [[i64; N]]) -> bool {
    for i in 0..N {
        let Some(pivot) = (i..rows.len()).find(|&j| rows[j][i] != 0) else {
            return false;
        };
        rows.swap(i, pivot);
        let (top, rest) = rows.split_at_mut(i + 1);
        let p = &top[i];
        for row in rest {
            for j in i + 1..N {
                row[j] = (row[j] * p[i] - row[i] * p[j]) % 1_000_003;
            }
        }
    }
    true
}

#[test]
fn five_fixed_areas_through_tick_fourteen_always_admit_rivals() {
    let rows = trace_changes::<14>();
    let exceptional = [0, 6, -16, -3, 4, 2];
    assert_eq!(determinant(exceptional), 0);
    assert!(exceptional[1] > 0 && exceptional[2] < 0);
    for d in 4..=14 {
        for c in 3..d {
            for b in 2..c {
                for a in 1..b {
                    let ticks = [a, b, c, d];
                    let equations = ticks.map(|j| rows[j - 1]);
                    if ticks == [1, 3, 7, 8] {
                        // No rank-one exclusion needed: exhibit the indefinite direction.
                        assert_eq!(equations.map(|r| response(r, exceptional)), [0; 4]);
                        assert_ne!(response(rows[8], exceptional), 0);
                    } else {
                        assert!(spans_cubics(equations), "{ticks:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn equal_lengths_at_zero_and_a_late_tick_exclude_every_interior_tick_from_four() {
    // Outward bounds for rho^k in units of 10^-8. Beyond the square,
    // rho^(k+3) = rho^(k+1) + rho^k uses only addition.
    const S: i128 = 100_000_000;
    let (lo, hi) = (132_471_795_i128, 132_471_796_i128);
    let cubic = |x: i128| x.pow(3) - x * S * S - S.pow(3);
    assert!(cubic(lo) < 0 && cubic(hi) > 0 && 100 * lo > 132 * S);
    let mut powers = [(S, S); 22];
    powers[1] = (lo, hi);
    powers[2] = (lo * lo / S, hi * hi / S + 1);
    for j in 3..powers.len() {
        let (a, b) = powers[j - 3];
        let (c, d) = powers[j - 2];
        powers[j] = (a + c, b + d);
    }
    // P = r lᵀ / (3 + 2 rho), with the same length for r and l.
    let (den_lo, den_hi) = (3 * S + 2 * lo, 3 * S + 2 * hi);
    assert!(1000 * (S + powers[2].1 + powers[4].1) < 1033 * den_lo);
    let mut columns = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
    for j in 1..=17 {
        columns = columns.map(tick);
        let (bound, gap): (i128, u32) = match j {
            1..=3 => continue,
            4..=7 => (840, 8),
            8..=11 => (520, 4),
            12..=13 => (320, 2),
            _ => (215, 1),
        };
        // Bound each entry of (3 + 2 rho) T^j - rho^j r lᵀ.
        let mut square = 0;
        for (column, exponent) in columns.into_iter().zip([0, 2, 1]) {
            for (i, entry) in column.into_iter().enumerate() {
                let (a, b) = powers[j + i + exponent];
                let entry = i128::from(entry);
                square += (entry * den_hi - a).max(b - entry * den_lo).pow(2);
            }
        }
        assert!(1_000_000 * square < (bound * den_lo).pow(2), "tick {j}");
        assert!(1033 * 100_i128.pow(gap) < (1000 - bound) * 132_i128.pow(gap));
    }
}

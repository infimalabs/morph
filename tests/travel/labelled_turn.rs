use super::*;
use morph::experimental::bend::CloudMotion;

// Two diameters of different lengths. These labels are not a uniform ring.
const MARKS: [Point; 4] = [
    [0., 0.25, 0.],
    [0.5, 0.25, 0.],
    [0.25, 0.75, 0.],
    [0.75, 0.75, 0.],
];

fn disk(label: Point) -> Point {
    at(Bend::Cap, label, 0.)
}

fn rotate([x, y, z]: Point, angle: f64) -> Point {
    let (s, c) = angle.sin_cos();
    [c * x - s * z, y, s * x + c * z]
}

fn mix(p: Point, q: Point, f: f64, g: f64) -> Point {
    [0, 1, 2].map(|i| f * p[i] + g * q[i])
}

// Transverse Gram entries for two centred, equally weighted frames.
fn gram(p: [Point; 4], q: [Point; 4]) -> Point {
    let inner = |a: [Point; 4], b: [Point; 4]| {
        a.iter()
            .zip(b)
            .map(|(u, v)| u[0] * v[0] + u[2] * v[2])
            .sum::<f64>()
            / 4.
    };
    [inner(p, p), inner(p, q), inner(q, q)]
}

fn fraction([a, b, c]: Point, f: f64, g: f64) -> Option<f64> {
    let d = (a * c - b * b).sqrt();
    if d > 0. {
        Some((d * g).atan2(a * f + b * g) / d.atan2(b))
    } else if b > 0. {
        Some(b * g / (a * f + b * g))
    } else {
        None // no unique regular clock
    }
}

fn shear([x, y, z]: Point) -> Point {
    [x - z, y, x + 2. * z]
}

fn moments_and_spin(p: [Point; 4], q: [Point; 4]) -> (Point, f64) {
    (gram(p, q), gram(p.map(|[x, _, z]| [-z, 0., x]), q)[1])
}

#[test]
fn eight_straight_spans_keep_a_quarter_turn_within_half_a_percent() {
    let p = MARKS.map(disk);
    let rms = |frame| gram(frame, frame)[0].sqrt();
    let start = rms(p);
    for scale in [1., 3., 1. / 3.] {
        let radius = |t: f64| 1. + t * (scale - 1.);
        let pose = |t| {
            let r = radius(t);
            let angle = PI / 2. * scale * t / r;
            p.map(|x| rotate(x.map(|v| v * r), angle))
        };
        let worst = |n: i32, elapsed: bool| {
            let time = |i| {
                let s = f64::from(i) / f64::from(n);
                if elapsed {
                    s
                } else {
                    s / (scale * (1. - s) + s)
                }
            };
            let mut loss = 0_f64;
            for i in 0..n {
                let (left, right) = (time(i), time(i + 1));
                let (a, b) = (pose(left), pose(right));
                let (ra, rb) = (rms(a), rms(b));
                let v = ra / (ra + rb);
                let t = left + v * (right - left);
                let chord = core::array::from_fn(|j| mix(a[j], b[j], 1. - v, v));
                let ratio = rms(chord) / (start * radius(t));
                loss = loss.max(1. - ratio);
                for (x, y) in chord.into_iter().zip(pose(t)) {
                    assert!(distance(x.map(|c| c / ratio), y) < 1e-14);
                }
            }
            loss
        };
        for n in [1, 2, 4, 7, 8] {
            let expected = 1. - (PI / (4. * f64::from(n))).cos();
            assert!((worst(n, false) - expected).abs() < 1e-14);
        }
        assert!(worst(7, false) > 0.005 && worst(8, false) < 0.005);
        assert_eq!(worst(8, true) < 0.005, scale == 1.);
    }
}

#[test]
fn one_turn_serves_the_chord_and_arc_but_their_bills_differ() {
    let p = MARKS.map(disk);
    let q = p.map(shear);
    let (moments @ [a, b, c], j) = moments_and_spin(p, q);
    let d = (a * c - b * b).sqrt();
    assert!(b > 0. && d > 0.);
    let turn = |f, g| fraction(moments, f, g).unwrap();
    let stop = 0.375;
    let held = std::array::from_fn(|i| mix(p[i], q[i], 1. - stop, stop));
    let remaining = gram(held, q);
    let progress = turn(1. - stop, stop);
    for i in 0..=32 {
        let t = stop + (1. - stop) * f64::from(i) / 32.;
        let u = (t - stop) / (1. - stop);
        let resumed = progress + (1. - progress) * fraction(remaining, 1. - u, u).unwrap();
        let reversed = 1. - fraction(gram(q, p), t, 1. - t).unwrap();
        let angle = turn(1. - t, t);
        assert!((resumed - angle).abs() < 1e-14 && (reversed - angle).abs() < 1e-14);
        let (s, cos) = t.atan2(1. - t).sin_cos();
        for (x, y) in p.into_iter().zip(q) {
            let chord = rotate(mix(x, y, 1. - t, t), angle);
            let arc = rotate(mix(x, y, cos, s), turn(cos, s));
            assert!(distance(chord.map(|v| v * (s + cos)), arc) < 1e-14);
        }
    }

    // Price the actual moving marks, including an extra whole winding.
    for delta in [-1., 2. * PI - 1.] {
        for arc in [false, true] {
            let w = if arc { PI / 2. } else { 1. };
            let body = if arc {
                w * w * (a + c) / 2. - w * b
            } else {
                a + c - 2. * b
            };
            let expected = body + w * delta * (2. * j + delta * d / d.atan2(b));
            let energy = travel(&MARKS, 4096, |label, t| {
                let p = disk(label);
                let (g, f) = if arc { (w * t).sin_cos() } else { (t, 1. - t) };
                rotate(mix(p, shear(p), f, g), delta * turn(f, g))
            })[1];
            assert!((energy - expected).abs() < 1e-4);
        }
    }
}

#[test]
fn a_prescribed_cloud_radius_can_still_let_two_marks_meet() {
    let x = [1., 0., 0.];
    let z = [0., 0., 1.];
    let labels = [x, x.map(|u| -u), z, z.map(|u| -u)];
    let target = |[x, _, z]: Point| [-x, 2. * z, z];
    let end = 3_f64.sqrt();
    let marks = labels.map(|p| {
        let [x, y, z] = target(p);
        (p, [x, y + 1., z], 1.)
    });
    let back = marks.map(|(p, q, w)| (q, p, w));
    let free = CloudMotion::new(&marks).unwrap();
    let sized = free.with_linear_radius().unwrap();
    let reverse = CloudMotion::new(&back)
        .unwrap()
        .with_linear_radius()
        .unwrap();
    let clock = |t: f64| {
        (
            (1. - t).hypot(end * t),
            fraction([1., 0., 3.], 1. - t, t).unwrap(),
        )
    };
    let natural = free.with_radius(&clock).unwrap();
    let bill = |motion: &CloudMotion| {
        travel(&labels, 2048, |p, t| {
            let i = labels.iter().position(|&x| x == p).unwrap();
            motion.at(t).unwrap().nth(i).unwrap()
        })[1]
    };
    // Orthogonal as stacked frames, not as individual directions.
    assert!((bill(&free) - 5.).abs() < 1e-12);
    let energy = bill(&sized);
    let best = 1. + (end - 1.).powi(2) + end * (PI / 2.).powi(2);
    assert!((energy - best).abs() < 1e-5);
    let meeting = 2. / (end + 2.);
    let gap = |motion: &CloudMotion, t| {
        let mut frame = motion.at(t).unwrap();
        distance(frame.next().unwrap(), frame.next().unwrap())
    };
    assert_eq!(gap(&free, 0.5), 0.);
    assert!(gap(&sized, meeting) < 1e-14);
    assert!(gap(&free, meeting) > 0. && gap(&sized, 0.5) > 0.);

    for i in 0..=16 {
        let t = f64::from(i) / 16.;
        let radius = sized
            .at(t)
            .unwrap()
            .map(|p| distance(p, [0., t, 0.]).powi(2));
        let rms = (radius.sum::<f64>() / 4.).sqrt();
        assert!((rms - (1. + (end - 1.) * t)).abs() < 1e-14);
        let backward = reverse.at(1. - t).unwrap();
        for (p, q) in sized.at(t).unwrap().zip(backward) {
            assert!(distance(p, q) < 1e-14);
        }
        for (p, q) in natural.at(t).unwrap().zip(free.at(t).unwrap()) {
            assert!(distance(p, q) < 1e-14);
        }
    }
}

#[test]
fn size_uses_one_plane_even_when_the_dot_rounds_to_minus_one() {
    let x = [1., 0., 0.];
    let opposite = [-1., 1e-10, 0.];
    let pair = [(x, opposite, 1.), (x.map(|v| -v), opposite.map(|v| -v), 1.)];
    let motion = CloudMotion::new(&pair)
        .unwrap()
        .with_linear_radius()
        .unwrap();
    let first = |t| motion.at(t).unwrap().next().unwrap();
    assert_eq!(first(0.), x);
    assert_eq!(first(1.), opposite);
    assert!(distance(first(0.5), [0., 1., 0.]) < 1e-9);
    let back = pair.map(|(p, q, w)| (q, p, w));
    let reverse = CloudMotion::new(&back)
        .unwrap()
        .with_linear_radius()
        .unwrap();
    let quarter = reverse.at(0.75).unwrap().next().unwrap();
    assert!(distance(first(0.25), quarter) < 1e-14);
    let h = 0.5_f64.sqrt();
    assert!(distance(quarter, [h, h, 0.]) < 1e-9);
}

#[test]
fn a_distant_tied_mark_cannot_turn_a_reflection_into_an_arc() {
    // Measured from 1, both clusters round to the same offset.
    // Measured from -9 their offsets differ by two ulps.
    let step = f64::EPSILON / 2.;
    let mut xs = [-15. * step; 129];
    xs[64..128].fill(-17. * step);
    xs[128] = 1.;
    let radius = (1. + 16. * step) * 128_f64.sqrt() / 129.;
    let clock = |t| (radius * (1. + 8. * t), 9. * t / (1. + 8. * t));
    for _ in 0..2 {
        let mut marks = xs.map(|x| ([x, 0., 0.], [-9. * x, 0., 0.], 1.));
        let free = CloudMotion::new(&marks).unwrap();
        assert!(free.at(0.1).unwrap().all(|p| p == [0.; 3]));
        assert!(free.with_linear_radius().is_none());
        assert!(free.with_radius(&clock).is_none());

        // A resolved tilt selects the positive y direction for the outlier.
        let tilt = 9e-10;
        for (p, q, _) in &mut marks {
            q[1] = tilt * p[0];
        }
        let near = CloudMotion::new(&marks).unwrap();
        let center = [0., 0.1 * tilt * (1. - 128. * 16. * step) / 129., 0.];
        for arc in [near.with_linear_radius(), near.with_radius(&clock)] {
            let mut total = [0.; 3];
            let mut squares = 0.;
            for (p, x) in arc.unwrap().at(0.1).unwrap().zip(xs) {
                assert_eq!(p[1] > center[1], x > 0.);
                total = mix(total, p, 1., 1. / 129.);
                squares += distance(p, center).powi(2);
            }
            assert!(distance(total, center) < 1e-13);
            assert!(((squares / 129.).sqrt() - 1.8 * radius).abs() < 1e-13);
        }
        xs.reverse();
    }
}

#[test]
fn a_light_mark_cannot_choose_the_plane_of_a_scaled_reflection() {
    let mut marks = [[-2_f64.powi(-49), 0., 0.], [21., 0., 0.], [22., 1., 0.]]
        .map(|p| (p, p.map(|x| -3. * x), 1.));
    marks[0].2 = 2_f64.powi(-70);
    let radius = |t: f64| (1. + 2. * t) / 2_f64.sqrt();
    let clock = |t| (radius(t), 3. * t / (1. + 2. * t));
    let tilt = 1e-10;
    let half_gap = (tilt / (3. * 2_f64.sqrt())).atan() / 2.;
    for _ in 0..2 {
        for _ in 0..3 {
            let free = CloudMotion::new(&marks).unwrap();
            assert!(free.at(0.25).unwrap().all(|p| p == [0.; 3]));
            assert!(free.with_linear_radius().is_none());
            assert!(free.with_radius(&clock).is_none());

            // At t=1/4 the chord collapses but a tiny transverse
            // displacement selects a definite bisector for the arc.
            for side in [-1., 1.] {
                let near = marks.map(|(p, mut q, w)| {
                    q[2] = p[1] * tilt * side;
                    (p, q, w)
                });
                let motion = CloudMotion::new(&near)
                    .unwrap()
                    .with_linear_radius()
                    .unwrap();
                for (point, (p, _, _)) in motion.at(0.25).unwrap().zip(near) {
                    // The light mark barely shifts the centre, but its
                    // own x arm is about 43 times either heavy arm.
                    let scale = 1.5 * half_gap.sin();
                    let x = (p[0] - 21.5) * scale;
                    let y = (p[1] - 0.5) * scale;
                    let arm = (2. * p[1] - 1.) * radius(0.25);
                    let z = side * (tilt / 8. + arm * half_gap.cos());
                    assert!(distance(point, [x, y, z]) < 1e-13);
                }
            }
            marks.rotate_left(1);
        }
        marks.reverse();
    }
}

#[test]
fn translating_the_cloud_cannot_choose_an_antipodal_plane() {
    let pair = |a: f64, b: f64, dy| {
        [
            ([a, 0., 0.], [b, 0., 0.], 2.),
            ([a + 1., 0., 0.], [b - 1., dy, 0.], 1.),
        ]
    };
    let reflection = pair(0., 100., 0.);
    let free = CloudMotion::new(&reflection).unwrap();
    assert!(free.at(0.5).unwrap().all(|p| p == [50., 0., 0.]));
    assert!(free.with_linear_radius().is_none());
    assert!(free.with_radius(&|t| (2_f64.sqrt() / 3., t)).is_none());

    let dy = 1e-10;
    let local = pair(0., 0., dy);
    let shifted = pair(-7., 100., dy);
    let arc = CloudMotion::new(&local)
        .unwrap()
        .with_linear_radius()
        .unwrap();
    let moved = CloudMotion::new(&shifted)
        .unwrap()
        .with_linear_radius()
        .unwrap();
    for t in [0., 0.25, 0.5, 0.75, 1.] {
        let shift = 107. * t - 7.;
        let mut points = moved.at(t).unwrap();
        let p = points.next().unwrap();
        let q = points.next().unwrap();
        let center = [shift + (1. - 2. * t) / 3., t * dy / 3., 0.];
        assert!(distance(mix(p, q, 2. / 3., 1. / 3.), center) < 3e-14);
        // The weighted RMS radius of this pair is √2/3 times its separation.
        assert!((distance(p, q) - 1.).abs() < 3e-14);
        for ([x, y, z], actual) in arc.at(t).unwrap().zip([p, q]) {
            assert!(distance([x + shift, y, z], actual) < 3e-14);
        }
    }
}

#[test]
fn changing_weight_units_cannot_collapse_a_unit_cloud() {
    let x = [1., 0., 0.];
    let y = [0., 1., 0.];
    let neg = |p: Point| p.map(|v| -v);
    let clock = |t| (1., t);
    let h = 0.5_f64.sqrt();
    for w in [1., f64::from_bits(1), f64::from_bits(3)] {
        let marks = [(x, y, w), (neg(x), neg(y), w)];
        let free = CloudMotion::new(&marks).unwrap();
        assert_eq!(free.at(0.5).unwrap().next(), Some([0.5, 0.5, 0.]));
        for arc in [free.with_linear_radius(), free.with_radius(&clock)] {
            let mut half = arc.unwrap().at(0.5).unwrap();
            assert!(distance(half.next().unwrap(), [h, h, 0.]) < 1e-14);
            assert!(distance(half.next().unwrap(), [-h, -h, 0.]) < 1e-14);
        }

        let opposite = [(x, neg(x), w), (neg(x), x, w)];
        let flip = CloudMotion::new(&opposite).unwrap();
        assert!(flip.with_linear_radius().is_none());
        assert!(flip.with_radius(&clock).is_none());
    }
}

#[test]
fn weight_units_preserve_the_side_of_a_near_antipode() {
    let p = [1., 1., 0.];
    let neg = |v: Point| v.map(|x| -x);
    let clock = |t| (2_f64.sqrt(), t);
    for w in [1., 2_f64.powi(-1020), 2_f64.powi(1021)] {
        for sign in [-1., 0., 1.] {
            let tilt = sign * 2_f64.powi(-30);
            let q = [-1. + tilt, -1. - tilt, 0.];
            let marks = [(p, q, w), (neg(p), neg(q), w)];
            let free = CloudMotion::new(&marks).unwrap();
            for arc in [free.with_linear_radius(), free.with_radius(&clock)] {
                if sign == 0. {
                    assert!(arc.is_none());
                } else {
                    let mid = arc.unwrap().at(0.5).unwrap().next().unwrap();
                    assert!(distance(mid, [sign, -sign, 0.]) < 1e-9);
                }
            }
        }
    }
}

#[test]
fn splitting_marks_preserves_the_arc_and_the_antipode_decision() {
    fn check<const N: usize>(d: f64, samples: [(f64, f64); N]) {
        let clock = |t| (d, t);
        let mut marks = samples.map(|(x, w)| ([x, 0., 0.], [0., x, 0.], w));
        let free = CloudMotion::new(&marks).unwrap();
        for arc in [free.with_linear_radius(), free.with_radius(&clock)] {
            let arc = arc.unwrap();
            for t in [0., 0.25, 0.5, 0.75, 1.] {
                let (s, c) = (t * PI / 2.).sin_cos();
                for (point, (p, _, _)) in arc.at(t).unwrap().zip(&marks) {
                    assert!(distance(point.map(|x| x / p[0]), [c, s, 0.]) < 1e-14);
                }
            }
        }
        for (p, q, _) in &mut marks {
            *q = p.map(|x| -x);
        }
        let flip = CloudMotion::new(&marks).unwrap();
        assert!(flip.with_linear_radius().is_none());
        assert!(flip.with_radius(&clock).is_none());
    }

    fn copies<const N: usize>(d: f64, w: f64) -> [(f64, f64); N] {
        std::array::from_fn(|i| (if i % 2 == 0 { d } else { -d }, w))
    }

    // The raw sum can overflow; dividing first can erase every square.
    let large = 2_f64.powi(510);
    check(large, copies::<2>(large, 0.5));
    check(large, copies::<32>(large, 1. / 32.));
    let small = 2_f64.powi(-537);
    let w = 2_f64.powi(100);
    check(small, copies::<2>(small, 8. * w));
    check(small, copies::<16>(small, w));

    // Each mark contributes 2^-12 to the weighted square sum.
    // Dividing the far positions by the RMS would overflow.
    let near = 2_f64.powi(-516);
    let [a, b] = copies(near, 2_f64.powi(1020));
    let [c, d] = copies(large, f64::from_bits(1 << 42)); // 2^-1032
    check(near * 2_f64.sqrt(), [a, b, c, d]);
}

#[test]
fn a_growing_cloud_keeps_the_small_tracks_on_their_own_scale() {
    let d = 2_f64.powi(60);
    let marks = [
        ([1., 0., 0.], [0.; 3], 1.),
        ([-1., 0., 0.], [0.; 3], 1.),
        ([0.; 3], [0., d, 0.], 1.),
        ([0.; 3], [0., -d, 0.], 1.),
    ];
    let back = marks.map(|(p, q, w)| (q, p, w));
    for (path, reverse) in [(&marks, false), (&back, true)] {
        let motion = CloudMotion::new(path)
            .unwrap()
            .with_linear_radius()
            .unwrap();
        for t in [0.25, 0.5, 0.75] {
            let mut frame = motion.at(if reverse { 1. - t } else { t }).unwrap();
            // The remaining angle is smaller than one ulp at π/2.
            // Its sine equals that angle to working precision.
            for sign in [1., -1.] {
                let expected = sign * (1. - t) * PI / 2.;
                assert!(distance(frame.next().unwrap(), [expected, 0., 0.]) < 1e-14);
            }
            for sign in [1., -1.] {
                let [x, y, z] = frame.next().unwrap();
                assert!(distance([x, y / d, z], [0., sign * t, 0.]) < 1e-14);
            }
        }
    }
}

#[test]
fn a_short_angular_leg_still_moves_an_ordinary_distance() {
    let d = 2_f64.powi(60);
    for (y, small, angle) in [(d, [1., 0., 0.], PI / 2.), (-d, [1., 1., 0.], 3. * PI / 4.)] {
        let large = [0., y, 0.];
        let marks = [1., -1.].map(|k| (large.map(|x| k * x), small.map(|x| k * x), 1.));
        let back = marks.map(|(p, q, w)| (q, p, w));
        let b = distance(small, [0.; 3]);
        let clock = |t: f64| {
            let r = (1. - t) * d + t * b;
            (r, t * b / r)
        };
        let path = CloudMotion::new(&marks).unwrap();
        for motion in [
            path.with_linear_radius().unwrap(),
            path.with_radius(&clock).unwrap(),
            CloudMotion::new(&back)
                .unwrap()
                .with_linear_radius()
                .unwrap(),
        ] {
            // At half time r sin(sγ) = bγ/2 to working precision.
            let x = angle / (2. * angle.sin());
            for ([actual, height, _], sign) in motion.at(0.5).unwrap().zip([1., -1.]) {
                assert!((actual - sign * x).abs() < 1e-14);
                assert!((height / y - sign * 0.5).abs() < 1e-14);
            }
        }

        // Split the positive mark and add a distant pair with the
        // same weighted second moment as the original diameter.
        // All offsets still scale by k. The centroid moves from 3 to -1.
        let far = 2_f64.powi(40);
        let light = 2_f64.powi(-80);
        let mut samples = [
            (1., 0.25),
            (-far, light),
            (-1., 1.),
            (1., 0.75),
            (far, light),
        ];
        let x = angle / (2. * angle.sin());
        for _ in 0..samples.len() {
            let [_, dy, _] = small;
            let shifted = samples.map(|(k, w)| ([3., y * k, 0.], [k - 1., dy * k, 0.], w));
            for path in [shifted, shifted.map(|(p, q, w)| (q, p, w))] {
                let arc = CloudMotion::new(&path)
                    .unwrap()
                    .with_linear_radius()
                    .unwrap();
                for ([a, b, c], (k, _)) in arc.at(0.5).unwrap().zip(samples) {
                    assert!(((a - 1.) / k - x).abs() < 1e-14);
                    assert!((b / (y * k) - 0.5).abs() < 1e-14);
                    assert_eq!(c, 0.);
                }
            }
            samples.rotate_left(1);
        }
    }
}

#[test]
fn a_tilt_lost_before_the_call_cannot_select_an_arc() {
    let pair = |offset: f64, tilt: f64| {
        [1., -1.].map(|k| ([k, offset, 0.], [-k, offset + k * tilt, 0.], 1.))
    };
    assert!(CloudMotion::new(&pair(0., f64::NAN)).is_none());
    for side in [-1., 1.] {
        let tilt = side * 2_f64.powi(-30);
        let local = pair(0., tilt);
        let arc = CloudMotion::new(&local)
            .unwrap()
            .with_linear_radius()
            .unwrap();
        let [x, y, _] = arc.at(0.5).unwrap().next().unwrap();
        assert!((x - tilt.abs() / 2.).abs() < 1e-15);
        assert!((y - side).abs() < 1e-15);

        let offset = 2_f64.powi(25);
        let rounded = pair(offset, tilt);
        assert_eq!(rounded, pair(offset, 0.));
        let chord = CloudMotion::new(&rounded).unwrap();
        assert!(chord.at(0.5).unwrap().all(|p| p == [0., offset, 0.]));
        assert!(chord.with_linear_radius().is_none());
    }
}

#[test]
fn a_light_distant_mark_can_carry_the_entire_radius() {
    let d = 2_f64.powi(600);
    let marks = [([0.; 3], [0.; 3], d), ([d, 0., 0.], [0., d, 0.], 1. / d)];
    let arc = CloudMotion::new(&marks)
        .unwrap()
        .with_linear_radius()
        .unwrap();
    let mut points = arc.at(0.5).unwrap();
    let near = points.next().unwrap().map(|x| x * d);
    let far = points.next().unwrap().map(|x| x / d);
    let h = 0.5_f64.sqrt();
    assert!(distance(far, [h, h, 0.]) < 1e-14);
    assert!(distance(near, [0.5 - h, 0.5 - h, 0.]) < 1e-14);
}

#[test]
fn a_fixed_radius_improves_clearance_at_matched_chord_progress() {
    let marks = [1., -1.].map(|x| ([x, 0., 0.], [0., x, 0.], 1.));
    let chord = CloudMotion::new(&marks).unwrap();
    let arc = chord.with_linear_radius().unwrap();
    let separation = |motion: &CloudMotion, t| {
        let mut frame = motion.at(t).unwrap();
        mix(frame.next().unwrap(), frame.next().unwrap(), 1., -1.)
    };
    // Match the directions at 30° and 45°: the chord slope is u/(1−u).
    for (t, slope) in [(1. / 3., 1. / 3_f64.sqrt()), (0.5, 1.)] {
        let u = slope / (1. + slope);
        let d = separation(&chord, u);
        let turned = separation(&arc, t);
        let gap = distance(d, [0.; 3]);
        assert!(gap < 2.);
        assert!(distance(turned, d.map(|x| 2. * x / gap)) < 1e-14);
    }
    assert!((distance(separation(&chord, 0.5), [0.; 3]) - 2_f64.sqrt()).abs() < 1e-14);
}

#[test]
fn clearance_and_speed_between_frames() {
    let marks = [1., -1.].map(|x| ([x, 0., 0.], [0., x, 0.], 1.));
    let chord = CloudMotion::new(&marks).unwrap();
    let arc = chord.with_linear_radius().unwrap();
    let gap = |motion: &CloudMotion, t| {
        let mut points = motion.at(t).unwrap();
        distance(points.next().unwrap(), points.next().unwrap())
    };
    let inner = |t| at(Bend::Fill, [0., 0.5, 0.], t);
    let outer = |t| at(Bend::Fill, [1. / 6., 0.5, 1.], t);
    for t in [0., 0.25, 0.75, 1.] {
        assert!(gap(&chord, t) > 1.5 && gap(&arc, t) > 1.5);
        assert!(distance(inner(t), outer(t)) > 0.9 * SPHERE);
    }
    assert!(gap(&chord, 0.5) < 1.5 && gap(&arc, 0.5) > 1.5);
    assert!(distance(inner(0.5), outer(0.5)) < 0.9 * SPHERE);

    // A secant faster than the cap already excludes the arc. Sampling
    // cannot prove a speed upper bound; the path formulas supply that.
    let secant = |motion: &CloudMotion| {
        let mark = |t| motion.at(t).unwrap().next().unwrap();
        2. * distance(mark(0.), mark(0.5))
    };
    assert!(secant(&arc) > 1.5 && secant(&chord) < 1.5);
    for i in 0..=32 {
        let t = f64::from(i) / 32.;
        assert!(distance(outer(t), outer(0.)) < 1e-14);
        assert!((distance(inner(t), inner(0.)) - SPHERE * t).abs() < 1e-14);
        let squared = 0.75 + (t - 0.5).powi(2);
        assert!((distance(inner(t), outer(t)) / SPHERE - squared.sqrt()).abs() < 1e-14);
    }
}

#[test]
fn the_radius_constraint_prices_the_weighted_cloud_not_each_mark() {
    let x = [1., 0., 0.];
    let marks = [(x, [0., 1., 0.], 3.), ([0.; 3], [0.; 3], 1.)];
    let free = CloudMotion::new(&marks).unwrap();
    let sized = free.with_linear_radius().unwrap();
    let mut half = sized.at(0.5).unwrap();
    let h = 0.5_f64.sqrt();
    for offset in [0.25, -0.75] {
        let a = 0.375 + offset * h;
        assert!(distance(half.next().unwrap(), [a, a, 0.]) < 1e-14);
    }
    assert!(sized.at(f64::NAN).is_none() && free.at(1.01).is_none());
    assert!(free.with_radius(&|_| (0., 0.5)).unwrap().at(0.5).is_none());
    assert!(free.with_radius(&|_| (1., -0.1)).unwrap().at(0.5).is_none());
    assert!(CloudMotion::new(&[]).is_none());
    assert!(CloudMotion::new(&[(x, x, 0.)]).is_none());
    assert!(CloudMotion::new(&[(x, [f64::INFINITY; 3], 1.)]).is_none());

    // A dilation or a collapse needs no direction change.
    for factor in [0., 2.] {
        let marks = [(x, [factor, 0., 0.], 3.), ([0.; 3], [0.; 3], 1.)];
        let free = CloudMotion::new(&marks).unwrap();
        let sized = free.with_linear_radius().unwrap();
        for (p, q) in sized.at(0.25).unwrap().zip(free.at(0.25).unwrap()) {
            assert!(distance(p, q) < 1e-14);
        }
    }
}

#[test]
fn radius_clock_keeps_the_sign_of_each_label() {
    // Negating the final diameter swaps the marks, not the set of positions.
    for (sign, angle) in [(1., 2. * PI / 3.), (-1., -PI / 3.)] {
        for (end, half_time) in [(1., 0.5), (2., 1. / 3.)] {
            let marks = [1., -1.].map(|x| {
                let a = sign * x * end / 2.;
                ([x, 0., 0.], [-a, 0., 3_f64.sqrt() * a], 1.)
            });
            let arc = CloudMotion::new(&marks)
                .unwrap()
                .with_linear_radius()
                .unwrap();
            let radius = 1. + (end - 1.) * half_time;
            for (point, (start, _, _)) in arc.at(half_time).unwrap().zip(marks) {
                let expected = rotate(start, angle / 2.).map(|x| radius * x);
                assert!(distance(point, expected) < 1e-14);
            }
        }
    }
}

#[test]
fn opposite_clouds_need_a_plane_unless_the_radius_can_vanish() {
    let p = [1., 0., 0.];
    let pair = [p, [-1., 0., 0.]];
    let marks = [(pair[0], pair[1], 1.), (pair[1], pair[0], 1.)];
    let free = CloudMotion::new(&marks).unwrap();
    assert!(free.at(0.5).unwrap().all(|p| p == [0.; 3]));
    assert!(free.with_linear_radius().is_none());
    for sign in [-1., 1.] {
        let arc = |p, t| rotate(p, sign * PI * t);
        assert_eq!(arc(p, 0.5)[2], sign);
        assert!(distance(arc(p, 1.), pair[1]) < 1e-14);
        assert!((travel(&pair, 2048, arc)[1] - PI * PI).abs() < 1e-5);

        // Same or opposite directions: collapse costs only radial motion.
        let radial = |p: Point, t: f64| {
            let r = (1. - 2. * t).abs();
            p.map(|x| x * r * if t < 0.5 { 1. } else { sign })
        };
        assert_eq!(travel(&pair, 2, radial)[1], 4.);
    }
}

#[test]
fn slerp_can_follow_the_shape_on_every_clock_only_if_spin_cancels() {
    let p = MARKS.map(disk);
    let ([a, b, c], j) = moments_and_spin(p, p.map(shear));
    let d = (a * c - b * b).sqrt();
    let arc = d.atan2(b);
    let spin = arc * j / d;
    let (r0, r1) = (a.sqrt(), c.sqrt());
    let sine = arc.sin();

    // Sum chords of the actual moving marks, not the two angular rates.
    for end in [r0, r1] {
        for delta in [PI / 2., -spin] {
            let bill = |body_even: bool, turn_even: bool| {
                travel(&MARKS, 2048, |label, t| {
                    let r = (1. - t) * r0 + t * end;
                    let s = end * t / r;
                    let u = if body_even { t } else { s };
                    let p = disk(label);
                    let f = r * (arc * (1. - u)).sin() / (r0 * sine);
                    let g = r * (arc * u).sin() / (r1 * sine);
                    let angle = if turn_even {
                        delta * t
                    } else {
                        delta * s + spin * (s - u)
                    };
                    rotate(mix(p, shear(p), f, g), angle)
                })[1]
            };
            let radial = (end - r0).powi(2);
            let both = bill(false, false);
            let shape_fixed = bill(true, false);
            let even = bill(true, true);
            let best = radial + r0 * end * (arc * arc + delta * (delta + 2. * spin));
            assert!((both - best).abs() < 1e-5);
            let shape_tax = radial * (arc * arc - spin * spin) / 3.;
            let turn_tax = radial * (delta + spin).powi(2) / 3.;
            assert!((shape_fixed - both - shape_tax).abs() < 1e-5);
            assert!((even - shape_fixed - turn_tax).abs() < 1e-5);
        }
    }
}

#[test]
fn a_rigid_turn_needs_the_cross_term_and_a_flat_stop_has_a_price() {
    let gamma = PI / 3.;
    let bill = |angle: fn(f64) -> f64| {
        travel(&MARKS, 2048, |label, t| {
            rotate(disk(label), gamma * angle(t))
        })[1]
    };
    let rigid = bill(|t| t * t + t * (1. - t));
    let naive = bill(|t| t * t);
    assert!((naive / rigid - 4. / 3.).abs() < 1e-6);
    let frames = |label, t| rotate(disk(label), gamma * t);
    let free = travel(&MARKS, 1, frames)[1];
    let middle = travel(&MARKS, 2, frames)[1];
    assert!(free < middle && middle < rigid);
    let [p, q, ..] = MARKS.map(disk);
    let chord = |p| mix(p, rotate(p, gamma), 0.5, 0.5);
    assert!(distance(chord(p), chord(q)) < distance(p, q));

    let sphere = |label| at(Bend::Cap, label, 1.);
    let detour = travel(&MARKS, 2, |p, t| if t == 0.5 { disk(p) } else { sphere(p) });
    let direct = travel(&MARKS, 1, |p, t| mix(sphere(p), disk(p), 1. - t, t));
    assert!(direct[1] > 0. && (detour[1] - 4. * direct[1]).abs() < 1e-14);
}

#[test]
fn losing_the_rotation_plane_can_remove_the_minimum() {
    assert_eq!(fraction([1., 2., 4.], 0.5, 0.5), Some(2. / 3.));
    assert_eq!(fraction([0.; 3], 0.5, 0.5), None);
    assert_eq!(fraction([1., -1., 1.], 0.5, 0.5), None);
    let cost = |width: f64| {
        travel(&MARKS, 2048, |p, t| {
            let phase = (0.5 + (t - 0.5) / width).clamp(0., 1.);
            rotate(disk(p).map(|x| (1. - 2. * t) * x), PI * phase)
        })[1]
    };
    let chord = travel(&MARKS, 1, |p, t| disk(p).map(|x| (1. - 2. * t) * x))[1];
    assert!(chord < cost(0.25) && cost(0.25) < cost(0.5));
}

// Full squared speed c + 2bω + (r²+x²)ω². Return both cumulative
// angles from the initial frame. The transverse coordinate x is affine.
fn reachable(
    c: f64,
    b: f64,
    r: f64,
    [start, end]: [f64; 2],
    limit2: f64,
) -> Option<impl Fn(f64) -> [f64; 2]> {
    let a = limit2 - c;
    let h2 = move |x: f64| b * b + a * (r * r + x * x);
    if h2(start).min(h2(end)) < 0.0 {
        return None;
    }
    let primitive = move |x: f64| {
        if r == 0.0 {
            return (0.0, a.sqrt() * x.signum() * x.abs().ln());
        }
        let h = h2(x).sqrt();
        let center = -(b / r) * (x / r).atan();
        let width = if b == 0.0 {
            0.0
        } else {
            (b / r) * (b * x).atan2(r * h)
        };
        let k = a.abs().sqrt();
        let rest = if a > 0.0 {
            k * (k * x / (b * b + a * r * r).sqrt()).asinh()
        } else if a < 0.0 {
            -k * (k * x).atan2(h)
        } else {
            0.0
        };
        (center, width + rest)
    };
    let (m0, w0) = primitive(start);
    let speed = end - start;
    Some(move |t: f64| {
        if speed == 0.0 {
            let width = t * a.sqrt() / r.hypot(start);
            return [-width, width];
        }
        let (m, w) = primitive(start + speed * t);
        [(m - m0 - (w - w0)) / speed, (m - m0 + (w - w0)) / speed]
    })
}

fn witness(bounds: impl Fn(f64) -> [f64; 2], delta: f64) -> Option<impl Fn(f64) -> f64> {
    let [lo, hi] = bounds(1.0);
    if !(lo..=hi).contains(&delta) {
        return None;
    }
    let share = if hi == lo {
        0.0
    } else {
        (delta - lo) / (hi - lo)
    };
    Some(move |t| {
        let [l, u] = bounds(t);
        l + share * (u - l)
    })
}

#[test]
fn rms_limit_rechecks_the_deadline_from_the_last_pose() {
    let bounds = reachable(1.0, 0.0, 0.0, [1.0, 2.0], 2.0).unwrap();
    let leg = |s: f64, t: f64| {
        let [l, u] = bounds(s);
        let [lo, hi] = bounds(t);
        [lo - l, hi - u]
    };
    let allowed = |s, a: f64, t| {
        let [lo, hi] = leg(s, t);
        let [l, u] = leg(t, 1.0);
        (a + lo).max(0.5 - u)..=(a + hi).min(0.5 - l)
    };
    let quarter = allowed(0.0, 0.0, 0.25);
    let [lo, hi] = leg(0.0, 0.25);
    assert!((lo..=hi).contains(&0.0) && !quarter.contains(&0.0));
    assert!(quarter.contains(&0.1));
    assert!(allowed(0.0, 0.0, 0.5).contains(&0.3));
    assert!(!allowed(0.25, 0.1, 0.5).contains(&0.3));

    let resume = witness(|u| leg(0.25, 0.25 + 0.75 * u), 0.4).unwrap();
    let half = 0.1 + resume(1.0 / 3.0);
    assert!(allowed(0.25, 0.1, 0.5).contains(&half));
    let point = |u| rotate([1.25 + 0.75 * u, 0.0, 0.0], 0.1 + resume(u));
    assert!(distance(point(1.0), rotate([2.0, 0.0, 0.0], 0.5)) < 1e-14);
    for i in 0..256 {
        let u = f64::from(i) / 256.0;
        assert!(distance(point(u), point(u + 1.0 / 256.0)) <= 0.75 * 2.0_f64.sqrt() / 256.0);
    }
}

#[test]
fn rms_limit_can_reverse_the_choice_of_turn() {
    let step = PI / 6.0;
    assert!(2.0 * step * step < 1.0); // either direction, turn only
    for spin in [-1.0, 1.0] {
        let bounds = |limit| reachable(1.5, spin, 1.0, [0.0, 1.0], limit);
        assert!(bounds(0.99).is_none());
        let [lo, hi] = bounds(1.0).unwrap()(1.0);
        assert!((lo + hi + spin * PI / 2.0).abs() < 1e-14);
        assert!((hi - lo - PI * (1.0 - 0.5_f64.sqrt())).abs() < 1e-14);
        assert!(witness(bounds(1.0).unwrap(), spin * step).is_none());
        assert!(witness(bounds(1.0).unwrap(), -spin * step + 2.0 * PI).is_none());

        for limit2 in [1.0, 1.5, 2.0] {
            let [lower, upper] = bounds(limit2).unwrap()(1.0);
            for delta in [lower, -spin * step, upper] {
                let angle = witness(bounds(limit2).unwrap(), delta).unwrap();
                assert!((angle(1.0) - delta).abs() < 1e-14);
                // Difference the two placed labels, including translation.
                // Both extreme clocks saturate the cap throughout.
                let pair = |t| {
                    let alpha = angle(t);
                    [-1.0, 1.0].map(|sign| {
                        let [x, _, z] = rotate([sign, 0.0, sign * spin * t], alpha);
                        [x + t / 2.0, 0.0, z + t / 2.0]
                    })
                };
                let mut last = pair(0.0);
                for i in 1..=2048 {
                    let next = pair(f64::from(i) / 2048.0);
                    let speed2 = (0..2)
                        .map(|j| (2048.0 * distance(last[j], next[j])).powi(2))
                        .sum::<f64>()
                        / 2.0;
                    assert!(speed2 <= limit2 + 1e-10);
                    if delta == lower || delta == upper {
                        assert!(limit2 - speed2 < 1e-4);
                    }
                    last = next;
                }
            }
        }
    }
}

#[test]
fn rms_limit_without_spin_includes_zero_slack() {
    let radial = |limit| reachable(1.0, 0.0, 0.0, [1.0, 2.0], limit);
    assert!(radial(0.99).is_none());
    assert_eq!(witness(radial(1.0).unwrap(), 0.0).unwrap()(0.5), 0.0);
    assert!(witness(radial(1.0).unwrap(), 0.01).is_none());
    let angle = witness(radial(2.0).unwrap(), 2.0_f64.ln()).unwrap();
    let energy = travel(&[[1., 0., 0.], [-1., 0., 0.]], 2048, |p, t| {
        rotate(p.map(|x| (1.0 + t) * x), angle(t))
    })[1];
    assert!((energy - 2.0).abs() < 1e-6);
    let fixed = reachable(1.0, 0.0, 2.0, [0.0, 0.0], 5.0).unwrap();
    assert_eq!(fixed(0.5), [-0.5, 0.5]);
    let opening = reachable(1.0, 0.0, 1.0, [0.0, 1.0], 2.0).unwrap();
    assert!((opening(1.0)[1] - 1.0_f64.asinh()).abs() < 1e-14);
}

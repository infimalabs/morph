//! One trip, three labels. Measure the actual placements independently of
//! the whole-interval speed and action formulas in docs/math/bends.md.
use super::{
    Point,
    acquisition::{Reply, Scope, unique_pair},
    distance, leg_durations,
};
use morph::experimental::{
    bend::CloudMotion,
    evidence::{Verdict, decide},
};

fn on_line(x: f64) -> Point {
    [x, 0., 0.]
}

fn check(motion: CloudMotion<'_>, progress: impl Fn(f64) -> f64, expected: [f64; 3]) -> [f64; 3] {
    // Secants check the formulas, not the other way round: a sampled
    // maximum cannot certify the speed between frames.
    const STEPS: u32 = 8192;
    let frame = |t| {
        let mut points = motion.at(progress(t)).unwrap();
        [(); 3].map(|_| points.next().unwrap())
    };
    let mut last = frame(0.);
    let mut action = [0.; 3];
    let mut peak = 0_f64;
    for step in 1..=STEPS {
        let next = frame(f64::from(step) / f64::from(STEPS));
        for i in 0..3 {
            let dx = distance(last[i], next[i]);
            let speed = dx * f64::from(STEPS);
            action[i] += dx * speed;
            peak = peak.max(speed);
        }
        last = next;
    }
    let measured = [
        action.iter().sum::<f64>() / 3.,
        action.into_iter().fold(0., f64::max),
        peak,
    ];
    for (got, want) in measured.into_iter().zip(expected) {
        assert!((got - want).abs() < 1e-7, "{got} vs {want}");
    }
    measured
}

fn check_destination_read(
    matched: &[(Point, Point, f64); 3],
    swapped: &[(Point, Point, f64); 3],
    paced: impl Fn(f64) -> f64,
) {
    let rows = [matched, swapped].map(|marks| marks.map(|(p, q, _)| q[0] - p[0]));
    assert_eq!(rows, [[4., -2., -2.], [4., -10., 6.]]);
    let equal = |[a, b]: [usize; 2]| {
        u64::from(rows[0][a] == rows[0][b]) | (u64::from(rows[1][a] == rows[1][b]) << 1)
    };
    let pairs = [[0, 1], [0, 2], [1, 2]];
    assert_eq!(pairs.map(equal), [0, 0, 0b01]);
    let cold = pairs
        .into_iter()
        .find(|&pair| matches!(equal(pair), 0b01 | 0b10))
        .unwrap();
    let warm = unique_pair([2, 1, 1]).unwrap();
    assert_eq!(cold, warm);

    let scope = Scope {
        tick: 1,
        labels: warm,
    };
    let quarter = |scope: Scope, reply: Option<Reply<bool>>, fixed_size: bool| {
        let mut possible = 0b11;
        if let Some(value) = reply.and_then(|r| r.for_scope(scope)) {
            let same = equal(scope.labels);
            possible &= if value { same } else { !same };
        }
        // This bit names the matched assignment, not the feasible assignment.
        let Verdict::Action(matches) = decide(possible, 0b01, None, scope.tick, scope.tick) else {
            return Ok(None);
        };
        let marks = if matches { matched } else { swapped };
        let required = marks
            .iter()
            .map(|(p, q, _)| distance(*p, *q))
            .fold(0., f64::max);
        if required > 4. {
            return Err(required);
        }
        let direct = CloudMotion::new(marks).unwrap();
        let t = 0.25;
        let mut points = if fixed_size {
            direct.with_linear_radius().unwrap().at(paced(t)).unwrap()
        } else {
            direct.at(t).unwrap()
        };
        Ok(Some([(); 3].map(|_| points.next().unwrap()[0])))
    };

    // A stale or wrong-pair positive may look exactly like today's answer.
    for fixed_size in [false, true] {
        assert_eq!(quarter(scope, None, fixed_size), Ok(None));
        for bad in [
            Scope { tick: 0, ..scope },
            Scope {
                labels: pairs[0],
                ..scope
            },
        ] {
            assert_eq!(
                quarter(
                    scope,
                    Some(Reply {
                        scope: bad,
                        value: true
                    }),
                    fixed_size
                ),
                Ok(None)
            );
        }
        let ab = Scope {
            labels: pairs[0],
            ..scope
        };
        assert_eq!(
            quarter(
                ab,
                Some(Reply {
                    scope: ab,
                    value: false
                }),
                fixed_size
            ),
            Ok(None)
        );
        assert_eq!(
            quarter(
                scope,
                Some(Reply {
                    scope,
                    value: false
                }),
                fixed_size
            ),
            Err(10.)
        );

        let got = quarter(scope, Some(Reply { scope, value: true }), fixed_size)
            .unwrap()
            .unwrap();
        let want = if fixed_size {
            [-1., (1. + 73_f64.sqrt()) / 2., (1. - 73_f64.sqrt()) / 2.]
        } else {
            [-1., 4.5, -3.5]
        };
        for (got, want) in got.into_iter().zip(want) {
            assert!((got - want).abs() < 1e-13, "{got} vs {want}");
        }
    }
}

#[test]
fn one_member_sets_the_clock() {
    for b in [3., 4., 8.] {
        let start = [-2., b + 1., 1. - b];
        let end = [2., b - 1., -1. - b];
        let marks = [0, 1, 2].map(|i| (on_line(start[i]), on_line(end[i]), 1.));
        let direct = CloudMotion::new(&marks).unwrap();
        let chord = check(direct, |t| t, [8., 16., 4.]);

        // Even an arbitrary path has to span each endpoint displacement.
        let lengths = marks.map(|(p, q, _)| distance(p, q));
        let rms = (lengths.map(|d| d * d).iter().sum::<f64>() / 3.).sqrt();
        let leg = [(rms, lengths.into_iter().fold(0., f64::max))];

        let arc = direct.with_linear_radius().unwrap();
        let r = (1. + b * b / 3.).sqrt();
        let h = r.recip().asin();
        let peak = 4. * r * h;
        assert!(peak * h.cos() < 4. && peak > 4.);
        let worst = peak * peak * (0.5 + (2. * h).sin() / (4. * h));
        // The caller supplies a verified cap, not a timing choice. A
        // missing reading is not a relaxation. The chord only rules out
        // impossible deadlines; the arc's own derivative decides the rest.
        let clock = |limit: Option<f64>| {
            let limit = limit?;
            leg_durations(&leg, limit)?;
            Some(move |t: f64| {
                if limit >= peak {
                    t
                } else {
                    // Invert the first label's position on the same arc.
                    // Feasible throughout this branch, optimal at limit 4.
                    (1. + ((2. * t - 1.) / r).asin() / h) / 2.
                }
            })
        };
        assert!(clock(Some(4_f64.next_down())).is_none());
        let paced = clock(Some(4.)).unwrap();
        let capped = check(arc, paced, [8. * r * r.recip().atanh(), 16., 4.]);

        assert!(clock(None).is_none());
        let released = clock(Some(5.)).unwrap();
        let even = check(arc, released, [8. * (r * h).powi(2), worst, peak]);
        assert!(chord[0] < even[0] && even[0] < capped[0]);
        assert!(even[1] > capped[1] && even[2] > 4.);

        // Move the origin and turn the line. All three marks must still
        // agree with the independent centroid and radius construction.
        let place = |x: f64| [3., 1. - 0.6 * x, 4. + 0.8 * x];
        let moved = marks.map(|(p, q, w)| (place(p[0]), place(q[0]), w));
        let turned = CloudMotion::new(&moved)
            .unwrap()
            .with_linear_radius()
            .unwrap();
        for t in [0., 0.25, 0.5, 0.75, 1.] {
            let u = 2. * t - 1.;
            let d = (b * b + 3. * (1. - u * u)).sqrt();
            let expected = [2. * u, -u + d, -u - d];
            for (point, x) in turned.at(paced(t)).unwrap().zip(expected) {
                assert!(distance(point, place(x)) < 1e-13);
            }
        }
        // Same unlabelled target, but now every displacement reverses a mark.
        let mut swapped = marks;
        (swapped[1].1, swapped[2].1) = (marks[2].1, marks[1].1);
        if b == 4. {
            check_destination_read(&marks, &swapped, paced);
            for (name, [mean, high, speed]) in [("direct", chord), ("size", even), ("cap", capped)]
            {
                println!(
                    "{name}: mean action {mean:.6}, worst action {high:.6}, peak speed {speed:.6}"
                );
            }
        }

        // The geometry also refuses the swapped arc's undetermined plane.
        let other = CloudMotion::new(&swapped).unwrap();
        assert!(other.with_linear_radius().is_none());
        assert!(distance(swapped[1].0, swapped[1].1) > 4.);
    }
}

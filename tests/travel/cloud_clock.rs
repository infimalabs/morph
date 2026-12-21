//! One trip, three labels. Measure the actual placements independently of
//! the whole-interval speed and action formulas in docs/math/bends.md.
use super::{Point, distance, leg_durations};
use morph::experimental::bend::CloudMotion;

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
        if b == 4. {
            for (name, [mean, high, speed]) in [("direct", chord), ("size", even), ("cap", capped)]
            {
                println!(
                    "{name}: mean action {mean:.6}, worst action {high:.6}, peak speed {speed:.6}"
                );
            }
        }

        // Same unlabelled target, but now every displacement reverses a mark.
        let mut swapped = marks;
        (swapped[1].1, swapped[2].1) = (marks[2].1, marks[1].1);
        let other = CloudMotion::new(&swapped).unwrap();
        assert!(other.with_linear_radius().is_none());
        assert!(distance(swapped[1].0, swapped[1].1) > 4.);
    }
}

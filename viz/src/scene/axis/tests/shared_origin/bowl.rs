use super::search::{Decision, Point, decide, distance};
use crate::scene::belt::Frame;
use core::f64::consts::{FRAC_1_PI as A, FRAC_1_SQRT_2, FRAC_2_SQRT_PI, FRAC_PI_2 as TURN};
use morph::experimental::bend::Chart;

const B: f64 = FRAC_2_SQRT_PI * FRAC_1_SQRT_2;
const RINGS: usize = 17;
const LONGITUDE: usize = 4;
const LIMIT2: f64 = 0.65 * 0.65;

fn histories<const D: usize>() -> (Vec<Point<D>>, Point<D>, Point<D>) {
    let steps = D / 3;
    let dt = 1. / steps as f64;
    let root_dt = dt.sqrt();
    let mut points = vec![[0.; D]; RINGS * LONGITUDE];
    let (mut b, mut chord) = ([0.; D], [0.; D]);
    let mut prior = [[0.; 3]; RINGS * LONGITUDE];
    let mut prior_sin = 0.;
    for step in 0..=steps {
        let t = step as f64 * dt;
        let frame = Frame::new(Chart::Circle, Chart::Bowl, t).unwrap();
        let (s, c) = (TURN * t).sin_cos();
        let shift = A + t * (B / 2. - A);
        if step > 0 {
            b[3 * (step - 1) + 1] = -B * (s - prior_sin) / root_dt;
            chord[3 * (step - 1) + 1] = -B / 2. * root_dt;
        }
        prior_sin = s;
        let rims: [Point<3>; LONGITUDE] =
            std::array::from_fn(|i| frame.place([i as f64 / LONGITUDE as f64, 1., 0.]));
        for (id, p) in points.iter_mut().enumerate() {
            let v = (id / LONGITUDE) as f64 / (RINGS - 1) as f64;
            let u = (id % LONGITUDE) as f64 / LONGITUDE as f64;
            let raw = frame.place([u, v, 0.]);
            let [x, y, z] = raw;
            let y = y - shift;
            let level = [x, s * y + c * z - B * s / 2., s * z - c * y];
            let radius = (A * c).hypot(B * s * (v * (2. - v)).sqrt());
            close(level[0].hypot(level[2]), radius, 2e-13);
            close(level[1], -B * s * (1. - v), 2e-13);
            let other = rims[id % LONGITUDE];
            let rim = [other[0], 0., s * other[2] - c * (other[1] - shift)];
            let translated = |[x, h, z]: Point<3>| [x, h + A * s, z];
            close(
                distance(&raw, &other),
                distance(&translated(level), &translated(rim)),
                2e-13,
            );
            if step > 0 {
                for k in 0..3 {
                    p[3 * (step - 1) + k] = (level[k] - prior[id][k]) / root_dt;
                }
            }
            prior[id] = level;
        }
    }
    (points, b, chord)
}

fn close(a: f64, b: f64, e: f64) {
    assert!((a - b).abs() <= e, "{a} != {b} (margin {e})");
}

fn worst<const D: usize>(labels: &[Point<D>], center: &Point<D>) -> (f64, usize) {
    labels
        .iter()
        .enumerate()
        .map(|(id, pt)| (distance(pt, center), id / LONGITUDE))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap()
}

fn replay<const D: usize>(run_grouped: bool) -> [f64; 4] {
    let (labels, b, pinned) = histories::<D>();
    let evaluate = |p| worst(&labels, &b.map(|x| p * x)).0;
    let (mut lo, mut hi) = (0., 1.);
    // Independent flat solve: quarter-turn symmetry removes horizontal
    // components, then the shared vertical history is a multiple of b.
    for _ in 0..48 {
        let p = (2. * lo + hi) / 3.;
        let q = (lo + 2. * hi) / 3.;
        if evaluate(p) <= evaluate(q) {
            hi = q;
        } else {
            lo = p;
        }
    }
    let p = (lo + hi) / 2.;
    let optimal = b.map(|x| p * x);
    let (free, _) = worst(&labels, &optimal);
    close(distance(&labels[0], &optimal), free, 1e-8);
    close(distance(labels.last().unwrap(), &optimal), free, 1e-8);
    assert!(
        labels[LONGITUDE..labels.len() - LONGITUDE]
            .iter()
            .all(|pt| distance(pt, &optimal) < free - 1e-4)
    );
    let carrier = worst(&labels, &[0.; D]);
    let centroid = worst(&labels, &b.map(|x| x / 2.));
    let fixed = worst(&labels, &pinned);
    assert_eq!((carrier.1, centroid.1, fixed.1), (0, RINGS - 1, RINGS - 1));
    // Opposite rim longitudes cancel horizontal cross terms. Their vertical
    // action is at least endpoint displacement squared, on any allowed path.
    let rim_lower = distance(labels.last().unwrap(), &[0.; D]) + B * B / 4.;
    close(fixed.0, rim_lower, 2e-13);
    assert!(free < LIMIT2 && LIMIT2 < rim_lower);
    if run_grouped {
        let groups: Vec<_> = (0..LONGITUDE)
            .map(|u| (u..labels.len()).step_by(LONGITUDE).collect())
            .collect();
        let cert = decide(&labels, &groups, None, LIMIT2, 128);
        let Decision::Fits(c, bound) = cert.verdict else {
            panic!("{:?}", cert.verdict)
        };
        assert!(free - 1e-12 <= worst(&labels, &c).0 && worst(&labels, &c).0 <= bound);
        println!(
            "bowl grouped upper {bound:.8}, at most {LIMIT2:.8}: {:?}",
            cert.bill
        );
    }
    println!(
        "bowl {} legs, {RINGS} rings: carrier {:.8}, centroid {:.8}, free {free:.8}, pinned {:.8}",
        D / 3,
        carrier.0,
        centroid.0,
        fixed.0
    );
    [carrier.0, centroid.0, free, fixed.0]
}

#[test]
fn bowl_keeps_labels_and_clock_but_can_trade_the_final_origin() {
    let coarse = replay::<{ 3 * 64 }>(true);
    let fine = replay::<{ 3 * 256 }>(false);
    let pole = TURN * TURN * (A * A + B * B) / 2.;
    let rim = TURN * TURN * (B - A).powi(2) / 2.;
    let exact = [
        pole,
        rim + B * B * TURN * TURN / 8.,
        rim + A * A * TURN * TURN / 2.,
        rim + B * B / 4.,
    ];
    for (i, continuous) in exact.into_iter().enumerate() {
        assert!(coarse[i] < fine[i] && fine[i] < continuous);
        close(fine[i], continuous, 8e-6);
    }
}

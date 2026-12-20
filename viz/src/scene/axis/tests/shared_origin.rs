mod bowl;
mod search;

use search::{Decision, Point, Weights, decide, distance};

const ROUNDS: usize = 256;
const LIMIT: (i64, i64) = (147, 100);
const RMS: f64 = LIMIT.0 as f64 / LIMIT.1 as f64;
const LIMIT2: f64 = RMS * RMS;
const INTEGER_SCALE: i64 = 5;
const AXIS_CERTIFICATE: [i64; 3] = [1, 3, 2];
const ROTATED_CERTIFICATE: [i64; 3] = [15, 41, 28];
const LOWER_BOUND_SLACK: f64 = 1e-13;
const AXES: [Point<2>; 8] = [
    [1., 0.],
    [1., 0.],
    [-1., 0.],
    [-1., 0.],
    [0., 1.],
    [0., 1.],
    [0., -1.],
    [0., -1.],
];
const ROTATED: [Point<2>; 8] = [
    [0.8, 0.6],
    [0.8, -0.6],
    [-0.8, 0.6],
    [-0.8, -0.6],
    [0.6, 0.8],
    [0.6, -0.8],
    [-0.6, 0.8],
    [-0.6, -0.8],
];

#[test]
fn summaries_cannot_certify_a_shared_origin() {
    // Rational grade: coordinates scaled by five. Each child is symmetric
    // and its points are on the unit circle, so radius one is optimal.
    for points in [AXES, ROTATED] {
        let scale = INTEGER_SCALE as f64;
        let square = INTEGER_SCALE.pow(2);
        let p = points.map(|p| p.map(|x| (scale * x).round() as i64));
        assert_eq!(p.iter().map(|[x, y]| x * y).sum::<i64>(), 0);
        for j in 0..2 {
            assert_eq!(p.iter().map(|p| p[j]).sum::<i64>(), 0);
            assert_eq!(
                p.iter().map(|p| p[j] * p[j]).sum::<i64>(),
                square * (p.len() / 2) as i64,
            );
        }
        assert!(p.iter().all(|[x, y]| x * x + y * y == square));
    }
    assert!(!exact_fit(&AXES, AXIS_CERTIFICATE));
    assert!(exact_fit(&ROTATED, ROTATED_CERTIFICATE));

    let grouped = [(0..8).collect(), vec![8]];
    let regrouped = [vec![8, 1, 3], vec![0, 2, 4], vec![5, 6, 7]];
    let all = |child: [Point<2>; 8]| [child.as_slice(), &[[2., 0.]]].concat();
    let first = all(ROTATED);
    let warm = decide(&first, &grouped, None, LIMIT2, ROUNDS);
    let Decision::Fits(center, upper) = warm.verdict else {
        panic!("{:?}", warm.verdict)
    };
    assert!(first.iter().all(|p| distance(p, &center) <= upper));
    let [_, r, d] = ROTATED_CERTIFICATE;
    assert!(upper >= (r as f64 / d as f64).powi(2) - LOWER_BOUND_SLACK);
    assert!(first.iter().any(|p| distance(p, &[2. / 9., 0.]) > LIMIT2));
    let bytes = checkpoint(warm.weights);

    let switched = all(AXES);
    let changed = decide(&switched, &regrouped, Some(restore(&bytes)), LIMIT2, ROUNDS);
    let Decision::Refused(lower) = changed.verdict else {
        panic!("{:?}", changed.verdict)
    };
    let mut seen = [false; 9];
    let total = changed
        .weights
        .iter()
        .map(|&(id, w)| {
            assert!(!std::mem::replace(&mut seen[id], true));
            w
        })
        .sum::<u32>();
    let lower_flat: f64 = changed
        .weights
        .iter()
        .map(|&(id, w)| {
            changed
                .weights
                .iter()
                .map(|&(other, v)| {
                    f64::from(w) / f64::from(total) * f64::from(v) / f64::from(total)
                        * distance(&switched[id], &switched[other])
                        / 2.
                })
                .sum::<f64>()
        })
        .sum();
    assert!(lower <= lower_flat && lower_flat <= 2.25);
    assert!(
        switched
            .iter()
            .any(|p| distance(p, &[2. / 9., 0.]) > LIMIT2)
    );
    assert!(distance(&switched[2], &center) > LIMIT2); // stale upper cannot spend

    let back = decide(&first, &regrouped, Some(restore(&bytes)), LIMIT2, ROUNDS);
    let cold = decide(&first, &regrouped, None, LIMIT2, ROUNDS);
    assert!(matches!(back.verdict, Decision::Fits(c, _) if c == center));
    assert!(matches!(cold.verdict, Decision::Fits(..)));
    assert_eq!(back.bill.distances, first.len());
    assert!(back.bill.distances < cold.bill.distances);
    let limited = decide(&first, &grouped, None, LIMIT2, 1);
    assert!(
        matches!(limited.verdict, Decision::Unresolved { low, high } if low <= LIMIT2 && high > LIMIT2)
    );
    // Exact equality is not a floating-point pass when the enclosure spans it.
    let tie = decide(&[[-1.], [1.]], &[vec![0, 1]], None, 1., ROUNDS);
    assert!(matches!(tie.verdict, Decision::Unresolved { low, high } if low <= 1. && high >= 1.));
    println!(
        "originals {}, checkpoint {} bytes; first {:?}, changed {:?}, return warm {:?}, cold {:?}",
        first.len(),
        bytes.len(),
        warm.bill,
        changed.bill,
        back.bill,
        cold.bill
    );
}

fn exact_fit(points: &[Point<2>], [cx, r, cd]: [i64; 3]) -> bool {
    let scale = INTEGER_SCALE;
    let d2 = |x: i64, y: i64| (cd * x - scale * cx).pow(2) + (cd * y).pow(2);
    let cap = (scale * r).pow(2);
    assert_eq!(d2(2 * scale, 0), cap);
    let scale_f = scale as f64;
    let mut support = None;
    for [x, y] in points {
        let (x, y) = ((scale_f * x).round() as i64, (scale_f * y).round() as i64);
        assert!(d2(x, y) <= cap);
        if d2(x, y) == cap {
            assert!(points.contains(&[x as f64 / scale_f, -y as f64 / scale_f]));
            support = Some(x);
        }
    }
    // Reflect the touching pair and average with the outsider. Their
    // convex hull contains the proposed center, proving a matching dual.
    assert!(support.unwrap() * cd < scale * cx && cx < 2 * cd);
    r * LIMIT.1 < LIMIT.0 * cd
}

fn checkpoint(weights: Weights) -> Vec<u8> {
    weights
        .into_iter()
        .flat_map(|(id, w)| {
            u32::try_from(id)
                .unwrap()
                .to_le_bytes()
                .into_iter()
                .chain(w.to_le_bytes())
        })
        .collect()
}

fn restore(bytes: &[u8]) -> Weights {
    bytes
        .chunks_exact(8)
        .map(|p| {
            (
                u32::from_le_bytes(p[..4].try_into().unwrap()) as usize,
                u32::from_le_bytes(p[4..].try_into().unwrap()),
            )
        })
        .collect()
}

#[test]
fn fixed_weights_keep_relative_drift_and_one_reference_for_the_whole_history() {
    // Each internally rigid child contributes zero variance, but the two
    // centers travel in different directions on both legs.
    let child = |x: f64| [[x, -x], [x, -x]];
    let groups = [child(1.), child(-1.)];
    let center = |[p, q]: [Point<2>; 2]| std::array::from_fn(|k| (p[k] + q[k]) / 2.);
    let centers = groups.map(center);
    let c = center(centers);
    let within: f64 = groups
        .iter()
        .zip(&centers)
        .flat_map(|(g, m)| g.iter().map(move |p| distance(p, m) / 4.))
        .sum();
    let between = centers.iter().map(|m| distance(m, &c) / 2.).sum::<f64>();
    let direct = groups
        .iter()
        .flatten()
        .map(|p| distance(p, &c) / 4.)
        .sum::<f64>();
    assert_eq!([within, between, direct], [0., 2., 2.]);
    let points = [[0., 0.], [2., 0.], [1., 4.]];
    const CENTER: Point<2> = [1., 15. / 8.];
    const ACTION: f64 = 289. / 64.;
    const MASS: [f64; 3] = [17. / 64., 17. / 64., 30. / 64.];
    let costs = |c| points.iter().map(|p| distance(p, &c)).fold(0_f64, f64::max);
    let pointwise = [1., 2.];
    assert_eq!(costs(pointwise), 5.);
    assert_eq!(costs(CENTER), ACTION);
    // All three touch and one shared set of weights gives the center.
    let m: Point<2> = std::array::from_fn(|k| points.iter().zip(MASS).map(|(p, w)| w * p[k]).sum());
    assert_eq!(m, CENTER);
    let result = decide(&points, &[vec![0, 1], vec![2]], None, 4.6, ROUNDS);
    assert!(matches!(result.verdict, Decision::Fits(_, u) if (ACTION..5.).contains(&u)));
}

//! Membership for crowded caps, without a rounded chart change.

use super::{Greater, Plane, Sum, Whole, dot, meet, parts};
use std::vec::Vec;

// Fixed root precision, enough for these fixtures; undecided is not empty.
const BITS: u64 = 160;

fn scaled(value: f64, bits: u64) -> Sum {
    let (negative, count, power) = parts(value).unwrap();
    let shift = bits as i64 + power;
    assert!(count == 0 || shift >= 0);
    Sum::of(negative, Whole::of(count).raised(shift.max(0) as u64))
}

fn units(value: f64) -> Sum {
    scaled(value, BITS)
}

fn lift(scale: &Sum, bend: &Sum) -> impl Fn([f64; 2]) -> ([Sum; 2], Sum) {
    let cube = scale.times(&units(1.0)).times(&units(1.0));
    move |p| {
        assert!(p.iter().all(|v| v.abs() <= 1.0));
        let p = p.map(units);
        let square = dot(&p, &p);
        let under = cube.less(&bend.times(&square));
        assert_eq!(under.sign(), Greater);
        // Find the lower root on the grid 2^-BITS, exactly. Each coordinate
        // of the lift errs by less than one grid step since |p_i| ≤ 1.
        let mut root = Whole::default();
        for bit in (0..=BITS).rev() {
            let next = root.plus(&Whole::of(1).raised(bit));
            let squared = Sum::of(false, next.times(&next)).times(scale);
            if squared.against(&under) != Greater {
                root = next;
            }
        }
        let root = Sum::of(false, root);
        (p.map(|v| v.times(&root)), square)
    }
}

/// On a hemisphere the equator compares horizontal projections alone.
/// If the other three strictly surround this projection and are all
/// nearer the pole, the site loses every direction, including the pole.
pub(in crate::experimental::fill::tests) fn assert_surrounded(
    site: [f64; 2],
    triangle: [[f64; 2]; 3],
) {
    let scale = units(4.0);
    let bend = units(2.0);
    let project = lift(&scale, &bend);
    let (own, square) = project(site);
    let legs = triangle.map(|p| {
        let (q, size) = project(p);
        assert_eq!(square.against(&size), Greater);
        [q[0].less(&own[0]), q[1].less(&own[1])]
    });
    // Each leg component is at most two in magnitude and errs by at
    // most two grid steps. Four product terms cost at most 16 steps
    // in the determinant, whose integer scale is 2^(4 BITS).
    let slack = Sum::of(false, Whole::of(16).raised(3 * BITS));
    for i in 0..3 {
        let [x, y] = &legs[i];
        let [u, v] = &legs[(i + 1) % 3];
        assert_eq!(x.times(v).less(&y.times(u)).against(&slack), Greater);
    }
}

/// Below the hemisphere, rays from the sphere centre biject the cap
/// with a disk of squared radius 1−k/4. The all-site halfplanes there
/// are Δ(sqrt(1−k|p|²/4) p)·x ≤ (1−k/2) Δ|p|²/2.
/// Tighten and loosen every cut by its root truncation error; agreeing
/// answers certify the exact chart without rounding any intersection.
pub(in crate::experimental::fill::tests) fn holds(
    k: f64,
    sites: &[[f64; 2]],
    at: usize,
) -> Option<bool> {
    assert!(k > 0.0 && k < 2.0);
    let zero = Sum::default;
    // Keep even a bend far smaller than a root grid step exact.
    let bits = parts(k).unwrap().2.unsigned_abs();
    let scale = scaled(4.0, bits);
    let bend = scaled(k, bits);
    let height = scaled(2.0, bits).less(&bend);
    let lift = lift(&scale, &bend);
    let (own, square) = lift(sites[at]);
    // |x_i| ≤ 1 on the disk: a difference of two lifts errs by at most
    // four grid steps in its pairing. Plane scale is 4·2^(bits + 2 BITS).
    let slack = scale.times(&units(4.0));
    let rim = [zero(), zero(), scale.clone(), bend.less(&scale)];
    let cuts: Vec<_> = sites
        .iter()
        .filter(|&&p| p != sites[at])
        .map(|&p| {
            let (p, size) = lift(p);
            [
                p[0].less(&own[0]).times(&scale),
                p[1].less(&own[1]).times(&scale),
                zero(),
                height.times(&square.less(&size)),
            ]
        })
        .collect();
    let test = |shift: &Sum| {
        let mut planes = cuts.clone();
        for plane in &mut planes {
            plane[3] = plane[3].plus(shift);
        }
        // If the origin is excluded, a nonempty intersection has a corner
        // or meets the rim at a cut. The otherwise uncut rim holds the origin.
        planes.iter().all(|p| p[3].sign() != Greater) || corners_or_rim(&planes, &rim)
    };
    let inner = test(&slack);
    (inner == test(&slack.turned())).then_some(inner)
}

fn corners_or_rim(cuts: &[Plane], rim: &Plane) -> bool {
    cuts.iter().enumerate().any(|(i, first)| {
        cuts[i + 1..]
            .iter()
            .chain(core::iter::once(rim))
            .any(|second| {
                meet(first, second).iter().any(|p| {
                    p.side(rim) != Greater && cuts.iter().all(|cut| p.side(cut) != Greater)
                })
            })
    })
}

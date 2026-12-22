//! Membership for the crowded cap fixture, without a rounded chart change.

use super::{Greater, Plane, Sum, Whole, dot, meet, parts};
use std::vec::Vec;

// Fixed dyadic precision, enough for this fixture; undecided is not empty.
const BITS: u64 = 160;

fn units(value: f64) -> Sum {
    let (negative, count, power) = parts(value).unwrap();
    let shift = BITS as i64 + power;
    assert!(count == 0 || shift >= 0);
    Sum::of(negative, Whole::of(count).raised(shift.max(0) as u64))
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
    let scale = units(4.0);
    let bend = units(k);
    let height = units(2.0).less(&bend);
    let cube = scale.times(&units(1.0)).times(&units(1.0));
    let lift = |p: [f64; 2]| {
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
            let squared = Sum::of(false, next.times(&next)).times(&scale);
            if squared.against(&under) != Greater {
                root = next;
            }
        }
        let root = Sum::of(false, root);
        (p.map(|v| v.times(&root)), square)
    };
    let (own, square) = lift(sites[at]);
    // |x_i| ≤ 1 on the disk: a difference of two lifts errs by at most
    // four grid steps in its pairing. Planes below are scaled by 4·2^(3BITS).
    let slack = units(16.0).times(&units(1.0));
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

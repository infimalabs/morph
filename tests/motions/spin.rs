//! Mean squared speed of actual world tracks, independent of the inertia bound.
use super::{Bend, PI, Point, at, cross, distance};
use std::array::from_fn;
use std::f64::consts::FRAC_PI_4;

type Corners = [Point; 8];

fn slab(t: f64) -> Corners {
    from_fn(|i| {
        let shares = [0, 1, 2].map(|bit| ((i >> bit) & 1) as f64);
        at(Bend::Slab, shares, t)
    })
}

fn tip(t: f64, angle: f64) -> Corners {
    let (s, c) = angle.sin_cos();
    slab(t).map(|[x, y, z]| [x, c * y - s * z, s * y + c * z])
}

// Secants give lower bounds on action and signed areas on each short interval.
fn measure(frame: impl Fn(f64) -> Corners, expected: Point) -> f64 {
    const STEPS: u32 = 2048;
    let mut prev = frame(0.);
    let mut cost = 0.;
    for step in 1..=STEPS {
        let next = frame(f64::from(step) / f64::from(STEPS));
        let mut momentum = [0.; 3];
        for (p, q) in prev.into_iter().zip(next) {
            let weight = f64::from(STEPS) / 8.;
            cost += weight * distance(p, q).powi(2);
            let area = cross(p, q);
            for i in 0..3 {
                momentum[i] += weight * area[i];
            }
        }
        assert!(distance(momentum, expected) < 1e-4);
        prev = next;
    }
    cost
}

#[test]
fn opposite_half_turns_tie_but_continuing_past_one_wastes_energy() {
    // Both lifts have constant angular momentum. Only the shorter one
    // minimizes action, except at the half turn. Check both travel orders.
    for end in [0.5 * PI, PI, 1.5 * PI] {
        let mut costs = [0.; 2];
        let k = end / FRAC_PI_4;
        for (cost, rate) in costs.iter_mut().zip([k, k - 8.]) {
            let forward = |t: f64| tip(t, rate * t.atan());
            let backward = |t: f64| tip(1. - t, end - rate * (t / (2. - t)).atan());
            for t in [0., 0.25, 0.5, 1.] {
                for (p, q) in forward(t).into_iter().zip(backward(1. - t)) {
                    assert!(distance(p, q) < 1e-14);
                }
            }
            *cost = measure(forward, [rate, 0., 0.]);
            assert!((*cost - (1. + FRAC_PI_4 * rate.powi(2))).abs() < 1e-4);
            assert!((*cost - measure(backward, [-rate, 0., 0.])).abs() < 1e-10);
        }
        assert!((costs[0] - costs[1] - 16. * (end - PI)).abs() < 1e-4);
    }
}

#[test]
fn the_cheapest_axis_can_give_an_inconclusive_bound() {
    // Keep the sheet and spin about its normal. Every corner moves on a
    // shortest great arc even though |momentum| exceeds π times min inertia.
    let end = 2. * PI / 3.;
    let sheet = slab(0.);
    let frame = |t: f64| {
        let (s, c) = (end * t).sin_cos();
        sheet.map(|[x, y, z]| [c * x + s * z, y, c * z - s * x])
    };
    let cost = measure(frame, [0., 2. * end, 0.]);
    let mut lower = 0.;
    for (p, q) in sheet.into_iter().zip(frame(1.)) {
        let radius = super::norm(p);
        let angle = 2. * (distance(p, q) / (2. * radius)).asin();
        lower += (radius * angle).powi(2) / 8.;
    }
    assert!((cost - lower).abs() < 1e-5);
}

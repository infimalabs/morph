//! A caller with fixed visits, free pace within each leg and one bill per label.
use super::{Bend, Chart, Point, at, distance, grid, rebuilt};
use morph::experimental::bend::Route;
use std::f64::consts::{FRAC_1_PI, FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, PI};

#[derive(Debug, PartialEq)]
enum Refusal {
    Invalid,
    OutsideModel,
    ImmediateSupport,
    Needs(f64),
}

#[derive(Debug)]
struct Clock {
    route: Route,
    duration: f64,
}

impl Clock {
    fn fit(route: Route, duration: f64, allowance: f64) -> Result<Self, Refusal> {
        if !(duration.is_finite() && duration > 0. && allowance.is_finite() && allowance >= 0.) {
            return Err(Refusal::Invalid);
        }
        let legs = route.legs();
        if legs.is_empty() {
            return Err(Refusal::OutsideModel);
        }
        // One label v=1, w=0 attains BOTH leg bounds. In general the sum
        // of the separate maxima would not justify refusing a route.
        let mut cost = 0.;
        for leg in legs {
            cost += match leg.bend {
                Bend::Cap => PI,
                Bend::Close => FRAC_PI_4,
                Bend::Fill => FRAC_1_PI,
                Bend::Project => return Err(Refusal::ImmediateSupport),
                _ => return Err(Refusal::OutsideModel),
            };
        }
        let needed = cost * legs.len() as f64 / duration;
        if needed > allowance {
            return Err(Refusal::Needs(needed));
        }
        Ok(Self { route, duration })
    }

    // Route::at already reverses the local fraction on a backwards leg.
    fn frame(&self, elapsed: f64) -> Option<(Bend, f64)> {
        let (index, t) = self.route.at(elapsed / self.duration)?;
        let bend = self.route.legs()[index].bend;
        let amount = match bend {
            Bend::Cap => (FRAC_PI_2 * t).sin(),
            Bend::Close if t > 0. && t < 1. => {
                // (sin(pi/4 + 2h) - sin(pi/4)) without subtracting at launch.
                let h = FRAC_PI_4 * t / 2.;
                (2. * (FRAC_PI_4 + h).cos() * h.sin() / (1. - FRAC_1_SQRT_2)).min(1.)
            }
            _ => t,
        };
        Some((bend, amount))
    }
}

fn place(clock: &Clock, elapsed: f64, shares: Point) -> Point {
    let (bend, amount) = clock.frame(elapsed).unwrap();
    at(bend, shares, amount)
}

#[test]
fn linear_closure_keeps_charging_the_rim_in_each_halving() {
    let rim = [0.25, 1., 0.];
    let end = Chart::Sphere.place(&rim).unwrap();
    for (from, bend, cost) in [
        (Chart::Disk, Bend::Cap, PI),
        (Chart::Bowl, Bend::Close, FRAC_PI_4),
    ] {
        let route = from.route(Chart::Sphere);
        let clock = Clock::fit(route, 1., cost).unwrap();
        assert_eq!(clock.frame(0.), Some((bend, 0.)));
        assert_eq!(clock.frame(1.), Some((bend, 1.)));
        assert_eq!(
            Clock::fit(route, 0.5, cost).unwrap_err(),
            Refusal::Needs(2. * cost)
        );
        for k in 4..=14 {
            let dt = 2_f64.powi(-k);
            let a = route.place(&rim, 1. - 2. * dt).unwrap();
            let b = route.place(&rim, 1. - dt).unwrap();
            // Disjoint intervals: each chord gives a lower bound on action.
            assert!(distance(a, b).powi(2) / dt > 0.1);
        }
        let dt = 2_f64.powi(-14);
        let last_speed = distance(place(&clock, 1. - dt, rim), end) / dt;
        assert!((last_speed - cost.sqrt()).abs() < 1e-6);
    }
}

#[test]
fn resume_through_the_required_sphere_visit() {
    for (from, first, angle, rim_cost) in [
        (Chart::Disk, Bend::Cap, 0., PI),
        (Chart::Bowl, Bend::Close, FRAC_PI_4, FRAC_PI_4),
    ] {
        let bill = rim_cost + FRAC_1_PI;
        let route = from.route(Chart::Ball);
        let forward = Clock::fit(route, 2., bill).unwrap();
        let back = Clock::fit(Chart::Ball.route(from), 2., bill).unwrap();
        assert_eq!(
            Clock::fit(route, 2., bill.next_down()).unwrap_err(),
            Refusal::Needs(bill)
        );
        assert_eq!(forward.frame(1.), Some((Bend::Fill, 0.)));
        assert_eq!(back.frame(1.), Some((first, 1.)));
        for shares in grid() {
            let sphere = Chart::Sphere.place(&shares).unwrap();
            assert_eq!(place(&forward, 1., shares), sphere);
            assert_eq!(place(&back, 1., shares), sphere);
            assert_eq!(place(&forward, 0., shares), from.place(&shares).unwrap());
            assert_eq!(
                place(&back, 0., shares),
                Chart::Ball.place(&shares).unwrap()
            );
        }

        // Save elapsed time, not bend amount. Rebuild from the original
        // contract and advance across the join, without restarting the leg.
        let saved = 0.375;
        let resumed = Clock::fit(from.route(Chart::Ball), 2., bill).unwrap();
        for tick in 1..=13 {
            let t = saved + f64::from(tick) / 8.;
            for shares in grid() {
                let p = place(&resumed, t, shares);
                assert_eq!(p, place(&forward, t, shares));
                assert_eq!(p, place(&back, 2. - t, shares));
                let expected = if t < 1. {
                    let cap = (angle + (FRAC_PI_2 - angle) * t).sin();
                    rebuilt(Bend::Cap, shares, cap)
                } else {
                    rebuilt(Bend::Fill, shares, t - 1.)
                };
                assert!(distance(p, expected) < 1e-13);
            }
        }

        let witness = [0.25, 1., 0.];
        let steps = 512;
        let mut last = place(&forward, 0., witness);
        let mut spent = 0.;
        for i in 1..=2 * steps {
            let next = place(&forward, f64::from(i) / f64::from(steps), witness);
            spent += distance(last, next).powi(2) * f64::from(steps);
            last = next;
        }
        assert!((spent - bill).abs() < 3e-6);
    }
}

#[test]
fn a_support_jump_is_not_a_shortfall_of_time() {
    let route = Chart::Sphere.route(Chart::Shadow);
    assert_eq!(
        Clock::fit(route, 1., f64::MAX).unwrap_err(),
        Refusal::ImmediateSupport
    );
    let full = Chart::Ball.route(Chart::Shadow);
    assert_eq!(Clock::fit(full, 1., 1.).unwrap_err(), Refusal::OutsideModel);
    assert_eq!(Clock::fit(route, 0., 1.).unwrap_err(), Refusal::Invalid);
    assert_eq!(
        Clock::fit(route, 1., f64::NAN).unwrap_err(),
        Refusal::Invalid
    );
}

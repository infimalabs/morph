use super::*;
use crate::scene::direct::Frame;
use morph::experimental::bend::Chart;

fn corner() -> [f64; 3] {
    [0.625, (1. + 3_f64.sqrt().recip()) / 2., 1.]
}

fn frame(a: f64, width: bool, reverse: bool) -> Frame {
    let route = if reverse {
        Chart::Ball.route(Chart::Cube)
    } else {
        Chart::Cube.route(Chart::Ball)
    };
    Frame::sweep(&route, a, width).unwrap().0
}

fn norm_sq(p: [f64; 3]) -> f64 {
    p.iter().map(|x| x * x).sum()
}

fn dist_sq(p: [f64; 3], q: [f64; 3]) -> f64 {
    norm_sq(std::array::from_fn(|i| p[i] - q[i]))
}

#[test]
fn inverse_retains_the_shell_and_retraces_each_label() {
    let mut error: f64 = 0.;
    let boundary = [
        corner(),
        [0.5, 1., 1.],
        [0.75, 0.5, 1.],
        [0.625, 0.5, 1.],
        [0., 0.4, 1.],
        [1., 0.4, 1.],
        [0.12, 0.73, 0.],
        [0.12, 0.73, 0.125],
    ];
    for width in [false, true] {
        for reverse in [false, true] {
            let clock = CornerClock::new(width, reverse);
            for bad in [-1e-12, 1. + 1e-12, f64::INFINITY, f64::NAN] {
                assert_eq!(clock.elapsed(bad), None);
                assert_eq!(clock.progress(bad), None);
            }
            for end in [0., 1.] {
                assert_eq!(clock.elapsed(end), Some(end));
                assert_eq!(clock.progress(end), Some(end));
            }
            let radii =
                [0., 1.].map(|a| norm_sq(frame(a, width, reverse).place(corner()).unwrap()).sqrt());
            let mut last = 0.;
            for elapsed in (0..=256).map(|i| f64::from(i) / 256.) {
                let a = clock.progress(elapsed).unwrap();
                assert!(a >= last);
                last = a;
                let here = frame(a, width, reverse);
                let expected_radius = radii[0] + elapsed * (radii[1] - radii[0]);
                let actual = norm_sq(here.place(corner()).unwrap()).sqrt();
                error = error.max((actual - expected_radius).abs());
                assert!((clock.elapsed(a).unwrap() - elapsed).abs() < 4e-15);
                let geometrical = elapsed;
                let round_trip = clock.progress(clock.elapsed(geometrical).unwrap()).unwrap();
                assert!((round_trip - geometrical).abs() < 6e-15);
                let flipped = CornerClock::new(width, !reverse)
                    .progress(1. - elapsed)
                    .unwrap();
                let back = frame(flipped, width, !reverse);
                for label in boundary {
                    assert!(
                        dist_sq(here.place(label).unwrap(), back.place(label).unwrap()) < 1e-27
                    );
                }
                assert!(
                    dist_sq(
                        here.place(boundary[4]).unwrap(),
                        here.place(boundary[5]).unwrap()
                    ) < 1e-28
                );
                assert_eq!(here.place(boundary[6]).unwrap(), [0.; 3]);
            }
            // Check the analytic launch slope and nonzero tiny shares on both ends.
            let speed = match (width, reverse) {
                (true, false) => 3_f64.sqrt(),
                (true, true) => 1. / 3.,
                (false, false) => 2. / 3_f64.sqrt(),
                (false, true) => clock.ball / (std::f64::consts::PI * 3_f64.sqrt()),
            };
            for p in [1e-15, 1e-12, 1e-9] {
                let elapsed = clock.elapsed(p).unwrap();
                assert!((elapsed / p - speed / clock.travel).abs() < 1e-8);
                assert!((clock.progress(elapsed).unwrap() / p - 1.).abs() < 1e-13);
            }
        }
    }
    assert!(error < 4e-15);
    println!("256 frames per route and hold: maximum placed corner error {error:.2e} world units");
}

const INTERVALS: u32 = 256;

fn bills(clock: CornerClock, labels: &[[f64; 3]], pace: impl Fn(f64) -> f64) -> Vec<f64> {
    let mut old: Vec<_> = labels
        .iter()
        .map(|&l| frame(0., clock.width, false).place(l).unwrap())
        .collect();
    let mut action = vec![0.; labels.len()];
    let scale = f64::from(INTERVALS);
    for i in 1..=INTERVALS {
        let f = frame(pace(f64::from(i) / scale), clock.width, false);
        for ((&label, before), bill) in labels.iter().zip(&mut old).zip(&mut action) {
            let point = f.place(label).unwrap();
            *bill += dist_sq(point, *before) * scale;
            *before = point;
        }
    }
    action
}

#[test]
fn chord_bills_reject_native_progress_without_inferring_the_worst_from_a_deal() {
    let mut labels: Vec<_> = morph::cover::crystal(64).collect();
    assert!(labels.iter().all(|s| s[2] < 1.));
    labels.push(corner());
    for (width, allowance, impossibly_tight) in [(true, 0.60, 0.53), (false, 0.26, 0.24)] {
        let clock = CornerClock::new(width, false);
        let [start, mid, end] =
            [0., 0.5, 1.].map(|a| frame(a, width, false).place(corner()).unwrap());
        let floor = dist_sq(start, end);
        let native_lower = 2. * (dist_sq(start, mid) + dist_sq(mid, end));
        assert!(impossibly_tight < floor && floor < allowance && allowance < native_lower);
        println!("width={width}: floor={floor:.9}, native two-chord lower bound={native_lower:.9}");
        for (name, costs) in [
            ("progress", bills(clock, &labels, |t| t)),
            ("quadratic", bills(clock, &labels, |t| t * (1. + t) / 2.)),
            (
                "corner",
                bills(clock, &labels, |t| clock.progress(t).unwrap()),
            ),
        ] {
            let (&tip, interior) = costs.split_last().unwrap();
            let sum = interior.iter().sum::<f64>();
            let mean = sum / interior.len() as f64;
            let with_corner = (sum + tip) / costs.len() as f64;
            let high = interior.iter().copied().fold(0., f64::max);
            assert!(high < tip);
            if name == "corner" {
                assert!((tip - floor).abs() < 3e-15);
            }
            println!(
                "  {name}: inner mean={mean:.6}, inner max={high:.6}, with corner mean={with_corner:.6}, max={tip:.6}"
            );
        }
    }
}

// The derivative proof bounds every point, not just this test deal. Guard the
// count at a tie using the product residual, not a rounded quotient alone.
fn intervals_for(travel: f64, limit: f64) -> Option<u32> {
    if !limit.is_finite() || limit <= 0. {
        return None;
    }
    let n = (travel / limit).max(1.) as u32;
    if f64::from(n).mul_add(-limit, travel) > 0. {
        n.checked_add(1)
    } else {
        Some(n)
    }
}

#[test]
fn the_minimum_step_count_uses_corner_displacement_not_action() {
    const N: u32 = 4;
    for width in [false, true] {
        let clock = CornerClock::new(width, false);
        let limit = clock.travel / f64::from(N);
        assert_eq!(intervals_for(clock.travel, limit.next_down()), Some(N + 1));
        assert_eq!(intervals_for(clock.travel, limit), Some(N));
        assert_eq!(intervals_for(clock.travel, limit.next_up()), Some(N));
        assert_eq!(intervals_for(clock.travel, f64::MIN_POSITIVE), None);
        for bad in [0., -1., f64::NAN, f64::INFINITY] {
            assert_eq!(intervals_for(clock.travel, bad), None);
        }
        for n in [N - 1, N, N + 1] {
            let mut prev = frame(0., width, false);
            for i in 1..=n {
                let t = f64::from(i) / f64::from(n);
                let next = frame(clock.progress(t).unwrap(), width, false);
                let tip =
                    dist_sq(prev.place(corner()).unwrap(), next.place(corner()).unwrap()).sqrt();
                assert!((tip - clock.travel / f64::from(n)).abs() < 4e-15);
                assert_eq!(tip > limit + 4e-15, n < N);
                for label in morph::cover::crystal(32).chain([[0.75, 0.5, 1.], [0.625, 0.5, 1.]]) {
                    assert!(
                        dist_sq(prev.place(label).unwrap(), next.place(label).unwrap()).sqrt()
                            <= tip + 4e-15
                    );
                }
                prev = next;
            }
        }
    }
    let below_third = 1. / 3.;
    assert_eq!(1. / below_third, 3.);
    assert_eq!(intervals_for(1., below_third), Some(4));
    assert_eq!(intervals_for(1., below_third.next_up()), Some(3));
}

#[test]
fn timed_links_consume_the_clock_without_reinterpreting_progress() {
    for hold in ["width", "volume"] {
        let shell = format!("compose=1&hold={hold}&dots=64");
        for (mode, marker) in [("progress", ""), ("corner", "&shell-clock=corner")] {
            let fwd = format!("{shell}&chart=cube&to=ball{marker}");
            let back = format!("{shell}&chart=ball&to=cube{marker}");
            let read = |hash: &str| crate::link::lab(hash).unwrap().0.lab.share;
            assert_eq!(read(&format!("{fwd}&bend=0.37")), 0.37);
            assert_eq!(
                read(&format!("{fwd}&bend=0.37&direction=-1&pace=6&elapsed_ms=0")),
                0.37
            );
            let a = read(&format!("{fwd}&direction=1&pace=6&elapsed_ms=300"));
            let b = read(&format!("{back}&direction=1&pace=6&elapsed_ms=700"));
            assert!((a + b - 1.).abs() < 4e-15);
            if mode == "progress" {
                assert!((a - 0.3).abs() < 1e-15);
            } else {
                assert!(a < 0.25);
                let again = read(&format!("{fwd}&direction=1&pace=6&elapsed_ms=1700"));
                assert!((again - a).abs() < 4e-15);
            }
        }
    }
}

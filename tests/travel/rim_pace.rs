//! Compare the published route with a uniform outer rim angle and squared
//! fill. This is a measurement, not a schedule used by the library.
use super::{Point, distance};
use morph::cover;
use morph::experimental::bend::{Bend, Chart, Form, Route};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

const STEPS: usize = 400;
const CHARTS: [Chart; 6] = [
    Chart::Square,
    Chart::Disk,
    Chart::Bowl,
    Chart::Sphere,
    Chart::Cube,
    Chart::Ball,
];

// Fan, half the outer rim angle, slab and fill at each endpoint.
fn coordinates(chart: Chart) -> [f64; 4] {
    match chart {
        Chart::Square => [0., 0., 0., 0.],
        Chart::Disk => [1., 0., 0., 0.],
        Chart::Bowl => [1., FRAC_PI_4, 0., 0.],
        Chart::Sphere => [1., FRAC_PI_2, 0., 0.],
        Chart::Cube => [0., 0., 1., 0.],
        Chart::Ball => [1., FRAC_PI_2, 0., 1.],
        _ => unreachable!("not a fan and layer chart"),
    }
}

fn trial(route: Route, t: f64) -> Form {
    let (from, to) = (route.from(), route.to());
    if t == 0. || t == 1. {
        return Form::of(if t == 0. { from } else { to });
    }
    let (a, b) = (coordinates(from), coordinates(to));
    let [f, angle, slab, fill] = std::array::from_fn(|i| a[i] + t * (b[i] - a[i]));
    let cap = f * angle.sin() / (f + (1. - f).powi(2) / (4. * PI)).sqrt();
    Form::of(from)
        .bent(Bend::Fan, f)
        .bent(Bend::Cap, cap)
        .bent(Bend::Slab, slab)
        .bent(Bend::Fill, fill * fill)
}

// Never bridge a refused frame. Report means and changes only for
// consecutive accepted frames, alongside the refusal count. The figures are
// the largest single move over its step's mean, the slowest and fastest step
// means over the trip's average, the fastest over the slowest, and the
// largest change between neighbouring step means as a percentage of the
// average.
fn measure(sites: &[Point], form: impl Fn(f64) -> Form) -> String {
    let mut previous = vec![[0.; 3]; sites.len()];
    let mut ready = false;
    let mut means = [None; STEPS];
    let (mut peak, mut refused) = (0.0_f64, 0);
    for i in 0..=STEPS {
        let shape = form(i as f64 / STEPS as f64).prepare();
        let (mut sum, mut max) = (0., 0.0_f64);
        let ok = shape.is_some_and(|frame| {
            sites.iter().zip(&mut previous).all(|(s, last)| {
                let Some((p, _)) = frame.lay(s) else {
                    return false;
                };
                if ready {
                    let step = distance(p, *last);
                    sum += step;
                    max = max.max(step);
                }
                *last = p;
                true
            })
        });
        if ok && ready {
            let mean = sum / sites.len() as f64;
            peak = peak.max(max / mean);
            means[i - 1] = Some(mean);
        }
        refused += usize::from(!ok);
        ready = ok;
    }
    let steps = || means.iter().flatten().copied();
    let (slow, fast) = steps().fold((f64::INFINITY, 0.0_f64), |(slow, fast), mean| {
        (slow.min(mean), fast.max(mean))
    });
    let avg = steps().sum::<f64>() / steps().count() as f64;
    let change = means
        .windows(2)
        .filter_map(|w| Some((w[1]? - w[0]?).abs()))
        .fold(0., f64::max);
    format!(
        "{peak:.2} / {:.2}–{:.2} / {:.3} / {:.2}% / {refused}",
        slow / avg,
        fast / avg,
        fast / slow,
        100. * change / avg
    )
}

#[test]
#[ignore = "research table: run in release with --ignored --nocapture"]
fn squared_fill_route_pace() {
    for n in [512, 8192] {
        let sites: Vec<_> = cover::crystal(n).collect();
        for from in CHARTS {
            for to in CHARTS.into_iter().filter(|&to| to != from) {
                let route = from.route(to);
                let current = measure(&sites, |t| route.together(t).unwrap());
                let squared = measure(&sites, |t| trial(route, t));
                println!("| {from:?} → {to:?} | {n} | {current} | {squared} |");
            }
        }
    }
}

// Use the same path: invert the active leg's hollow-volume coordinate
// and ask the route itself for that frame. Outside its window nothing moves
// differently, even on the staggered trips.
fn volume_time(route: Route, leg: usize, t: f64) -> f64 {
    let fill = |p| route.together_amounts(p).unwrap().nth(leg).unwrap();
    let f = fill(t);
    if f == 0. || f == 1. {
        return t;
    }
    let wanted = 1. - (1. - f).cbrt();
    let (mut a, mut b) = (0., 1.);
    loop {
        let mid = a + (b - a) * 0.5;
        if mid == a || mid == b {
            return mid;
        }
        if (fill(mid) < wanted) != route.legs()[leg].back {
            a = mid;
        } else {
            b = mid;
        }
    }
}

#[test]
#[ignore = "research table: run in release with --ignored --nocapture"]
fn hollow_volume_pace() {
    let sites: Vec<_> = cover::crystal(512).collect();
    let h = 1. / STEPS as f64;
    let r = super::SPHERE;
    let mut measured = 0.;
    let mut predicted = 0.;
    for &s in &sites {
        measured += distance(
            super::at(Bend::Fill, s, 1. - h),
            super::at(Bend::Fill, s, 1.),
        );
        predicted += r * (1. - s[2]) * h.powi(3) / (3. * s[2].cbrt().powi(2));
    }
    println!(
        "last mean: measured {:.8e}, leading term {:.8e}",
        measured / sites.len() as f64,
        predicted / sites.len() as f64
    );
    for from in Chart::ALL {
        for to in Chart::ALL {
            let route = from.route(to);
            let Some(leg) = route.legs().iter().position(|l| {
                l.bend == Bend::Fill || (route.legs().len() > 1 && l.bend == Bend::Project)
            }) else {
                continue;
            };
            let current = measure(&sites, |t| route.together(t).unwrap());
            let volume = measure(&sites, |t| {
                route.together(volume_time(route, leg, t)).unwrap()
            });
            println!("| {from:?} → {to:?} | {current} | {volume} |");
        }
    }
}

// Unlike volume_time, this moves only the fill coordinate. It is the same
// pure fill path, but not the same path when other bends are moving.
fn filled_volume(route: Route, leg: usize, t: f64) -> Form {
    let f = route.together_amounts(t).unwrap().nth(leg).unwrap();
    let hollow = (1. - f).cbrt();
    let depth = f / (1. + hollow + hollow * hollow); // 1 − hollow, including tiny f
    route.together(t).unwrap().bent(Bend::Fill, depth)
}

#[test]
#[ignore = "research table: run in release with --ignored --nocapture"]
fn fill_coordinate_pace() {
    for n in [512, 8192] {
        let sites: Vec<_> = cover::crystal(n).collect();
        for from in Chart::ALL {
            for to in Chart::ALL {
                let route = from.route(to);
                let Some(leg) = route.legs().iter().position(|l| {
                    l.bend == Bend::Fill || (route.legs().len() > 1 && l.bend == Bend::Project)
                }) else {
                    continue;
                };
                // The endpoint witness is independent of the number of dots.
                if n == 512 {
                    for p in [1e-9, 1. - 1e-9] {
                        let frame = filled_volume(route, leg, p).prepare().unwrap();
                        for w in [0., 1.] {
                            for u in [0., 0.5, 1.] {
                                for v in [0., 0.5, 1.] {
                                    let s = [u, v, w];
                                    let (x, _) = frame.lay(&s).unwrap();
                                    if from == Chart::Ball
                                        && to == Chart::Sphere
                                        && p < 0.5
                                        && s == [0.; 3]
                                    {
                                        println!(
                                            "centre gap {:.8e}, bound {:.8e}",
                                            distance(x, from.place(&s).unwrap()),
                                            2.5 * p.sqrt()
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
                let pace = measure(&sites, |t| filled_volume(route, leg, t));
                println!("| {from:?} → {to:?} | {n} | {pace} |");
            }
        }
    }
}

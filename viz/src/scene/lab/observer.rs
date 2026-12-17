use super::super::{
    Group, View,
    neighbors::{Motion, at},
    tests::params,
};
use super::*;
use Motion::{LoopXY, Ray, Shortest};

#[test]
fn moving_one_observer_can_meet_the_tenth_dot_first() {
    let mut row = [0.; 16 * STRIDE];
    for i in 1..16 {
        row[i * STRIDE] = i as f32;
    }
    let first_tie = |points: &[f32]| check(points, Shortest);
    let left = Ray([-1., 0., 0.]);
    let right = Ray([1., 0., 0.]);
    assert!(
        Group::nearest(&row, 0)
            .group
            .first_tie(&row, left)
            .is_none()
    );
    assert_eq!(first_tie(&row), (5., 1, 9));
    let west = row.map(|x| -x);
    assert!(
        Group::nearest(&west, 0)
            .group
            .first_tie(&west, LoopXY)
            .is_none()
    );
    row[10 * STRIDE] = -10.;
    assert_eq!(first_tie(&row), (1., 8, 10));
    assert_eq!(check(&row, right), (5., 1, 9));
    assert_eq!(check(&row, left), (1., 8, 10));
    row[9 * STRIDE] = -9.;
    assert_eq!(first_tie(&row), (0.5, 8, 9));
    row[9 * STRIDE] = 8.;
    assert_eq!(first_tie(&row), (0., 8, 9));

    let mut p = params(View::Lab);
    p.count = 128;
    p.lab.source = Source::Golden;
    p.lab.chart = Chart::Ball;
    p.lab.bends = Bends::Together(Chart::Disk);
    p.lab.share = 0.99;
    let mut scene = Scene::default();
    scene.build(&p).unwrap();
    let points = scene.points;
    let now = Group::nearest(&points, 0);
    let gap = now.outside(&points, &now.group) - now.group.measure(&points).0;
    assert!(gap > 0. && first_tie(&points).0 > gap / 2.);
    let (east, a, b) = check(&points, right);
    let (west, c, d) = check(&points, left);
    assert_ne!((a, b), (c, d));
    assert!(west > east && east > 100. * first_tie(&points).0);
    // At this bend the loop is large enough to see in the front view.
    p.lab.share = 0.65;
    let mut visible = Scene::default();
    visible.build(&p).unwrap();
    let (radius, gold, outsider) = check(&visible.points, LoopXY);
    assert_eq!((gold, outsider), (8, 72));
    assert!(2.2 * radius < check(&visible.points, right).0);
    p.lab.share = 1.;
    visible.build(&p).unwrap();
    assert_eq!(check(&visible.points, right).0, 0.);
    assert_eq!(check(&visible.points, LoopXY).0, 0.);
}
// Freeze all sites except arrival zero, the observer. Find the
// closest bisector, then move there and remeasure every range.
fn check(points: &[f32], motion: Motion) -> (f64, usize, usize) {
    let nearest = Group::nearest(points, 0);
    let gold = nearest.group;
    let tie = gold.first_tie(points, motion).unwrap();
    let origin = at(points, 0).map(f64::from);
    let offset = |i| -> [f64; 3] {
        let p = at(points, i);
        std::array::from_fn(|j| f64::from(p[j]) - origin[j])
    };
    let shift = tie.shift;
    let outsiders = (1..points.len() / STRIDE).filter(|i| !gold.others.contains(i));
    let margin = |shift: [f64; 3]| {
        let range = |i| {
            let p = offset(i);
            let d = |k: usize| p[k] - shift[k];
            d(0).hypot(d(1)).hypot(d(2))
        };
        outsiders.clone().map(range).fold(f64::INFINITY, f64::min)
            - gold.others.map(range).into_iter().fold(0., f64::max)
    };
    let (_, a, b) = tie.trial(points, 0, 1.);
    assert!((a - b).abs() < 1e-12);
    assert!(margin(shift).abs() < 1e-12);
    if tie.distance == 0. {
        assert_eq!(nearest.outside(points, &gold), gold.measure(points).0);
    } else {
        assert!(margin(shift.map(|x| x * 0.999)) > 0.);
        assert!(margin(shift.map(|x| x * 1.001)) < 0.);
        if matches!(motion, LoopXY) {
            let r = tie.distance;
            assert!(((shift[0] - r).hypot(shift[1]) - r).abs() < 1e-12);
            // On the loop the squared range difference is a constant
            // plus one sine and cosine. Three direct readings give
            // its minimum over the whole turn, even between samples.
            let difference = |i, j, dx: f64, dy: f64| {
                let squared = |k| {
                    let [x, y, z] = offset(k);
                    (x - dx).powi(2) + (y - dy).powi(2) + z * z
                };
                squared(j) - squared(i)
            };
            let minimum = |radius: f64| {
                let mut least = f64::INFINITY;
                for i in gold.others {
                    for j in outsiders.clone() {
                        let start = difference(i, j, 0., 0.);
                        let opposite = difference(i, j, 2. * radius, 0.);
                        let quarter = difference(i, j, radius, radius);
                        let mean = (start + opposite) / 2.;
                        least = least.min(mean - (start - mean).hypot(quarter - mean));
                    }
                }
                least
            };
            assert!(minimum(0.999 * r) > 0.);
            assert!(minimum(r).abs() < 1e-12);
            let larger = 1.1 * r;
            assert!(minimum(larger) < 0.);
            assert!(margin([0.; 3]) > 0. && margin([2. * larger, 0., 0.]) > 0.);
            // At 270° the outsider wins even though both ends pass.
            assert!(difference(tie.gold, tie.outsider, larger, -larger) < 0.);
        }
        for t in [0.9, 1.1] {
            let (_, a, b) = tie.trial(points, 0, t);
            assert_eq!(a < b, t < 1.);
        }
    }
    (tie.distance, tie.gold, tie.outsider)
}

#[test]
fn moving_one_observer_keeps_the_same_walls_after_a_turn() {
    // Eight gold dots coincide at zero. Keep 2b·x < |b|²
    // in integer form, including after a restart.
    type Point = [i64; 2];
    let dot = |a: Point, b: Point| a[0] * b[0] + a[1] * b[1];
    let wall = |b| (b, dot(b, b));
    let first = |saved: &[(Point, i64)], x: Point, u: Point| {
        let mut best = None;
        for (i, &(normal, bound)) in saved.iter().enumerate() {
            let slack = bound - 2 * dot(normal, x);
            if slack <= 0 {
                return Err(i);
            }
            let rate = 2 * dot(normal, u);
            if rate > 0 && best.is_none_or(|(_, n, d)| slack * d < rate * n) {
                best = Some((i, slack, rate));
            }
        }
        Ok(best)
    };
    let check = |sites: &[Point], saved: &[(Point, i64)], x, u, winner| {
        let (i, n, d) = first(saved, x, u).unwrap().unwrap();
        assert_eq!(i, winner);
        // Remeasure from scratch at half, exactly and past the step.
        let pin = x.map(|v| 2 * d * v);
        for k in 1..=3 {
            let at = [pin[0] + k * n * u[0], pin[1] + k * n * u[1]];
            let margin = |b: &Point| {
                let r = [2 * d * b[0] - at[0], 2 * d * b[1] - at[1]];
                dot(r, r) - dot(at, at)
            };
            assert_eq!(sites.iter().map(margin).min().unwrap().signum(), 2 - k);
            if k == 2 {
                assert_eq!(margin(&sites[i]), 0);
                assert_eq!(sites.iter().filter(|b| margin(b) == 0).count(), 1);
            }
        }
    };

    let corner = [[4, 0], [0, 8], [4, 8]];
    let saved = [wall(corner[0]), wall(corner[1])];
    check(&corner, &saved, [0, 0], [1, 1], 0);
    check(&corner, &saved, [0, 3], [1, 1], 1);
    assert_eq!(first(&saved[..1], [0, 3], [0, 1]), Ok(None));
    assert_eq!(first(&saved, [0, 3], [-1, -1]), Ok(None));
    assert_eq!(first(&saved, [1, 4], [-1, -1]), Err(1));

    let circle = [
        [10, 0],
        [6, 8],
        [0, 10],
        [-8, 6],
        [-10, 0],
        [0, -10],
        [8, -6],
    ];
    let saved = circle.map(wall);
    for (i, ray) in circle.into_iter().enumerate() {
        check(&circle, &saved, [0, 0], ray, i);
    }
}

#[test]
fn lifting_a_golden_disk_needs_the_arrival_even_when_the_next_step_ties() {
    use super::super::{Group, View, neighbors::at, parse_steps, tests::params};
    let mut p = params(View::Lab);
    p.count = 128;
    p.lab.source = Source::Golden;
    p.lab.chart = Chart::Ball;
    let mut scene = Scene::default();
    for (steps, warp) in [("0", 0.5), ("2 2f", 0.8)] {
        p.steps = parse_steps(steps);
        p.lab.warp = warp;
        p.lab.bends = Bends::Together(Chart::Disk);
        p.lab.share = 0.;
        scene.build(&p).unwrap();
        let ball = core::mem::take(&mut scene.points);
        for direct in [true, false] {
            p.lab.bends = if direct {
                Bends::Together(Chart::Disk)
            } else {
                Bends::Route(Chart::Disk)
            };
            p.lab.share = 1.;
            scene.build(&p).unwrap();
            let mut arrival = 0;
            for k in 0..16 {
                assert_eq!(arrival, k * 8);
                let nearest = Group::nearest(&scene.points, arrival);
                assert_eq!(nearest.count_here, 16);
                arrival = nearest.next_here;
            }
            assert_eq!(arrival, 0);
            let disk = Group::nearest(&scene.points, 0);
            let pin = disk.group;
            assert_eq!(disk.outside(&scene.points, &pin), 0.);
            assert_eq!(pin.initial_reach(), Some(0.));
            assert_eq!(pin.others, [8, 16, 24, 32, 40, 48, 56, 64]);

            // One arrow back. Direct already uses the volume share;
            // the route still bends only the surface.
            for t in [0.99, 0.25, 0.] {
                p.lab.share = t;
                scene.build(&p).unwrap();
                let filled = direct || t < 0.5;
                let next = Group::nearest(&scene.points, 8);
                assert_eq!(next.count_here, if filled { 1 } else { 16 });
                assert_eq!(next.next_here, if filled { 8 } else { 16 });
                let reach = pin.measure(&scene.points).0;
                assert_eq!(reach > 0., filled);
                // Independently try the smallest closed ball containing
                // the gold dots. Any larger ball keeps every intruder.
                let origin = at(&scene.points, 0);
                let chord = |i| {
                    let dot = at(&scene.points, i);
                    let d = |j: usize| f64::from(dot[j]) - f64::from(origin[j]);
                    d(0).hypot(d(1)).hypot(d(2))
                };
                let radius = pin.others.map(chord).into_iter().fold(0., f64::max);
                let inside = (1..128).filter(|&i| chord(i) <= radius).count();
                let now = Group::nearest(&scene.points, 0);
                let fits = reach < now.outside(&scene.points, &pin);
                assert_eq!(fits, inside == 8);
                if steps == "0" && t == 0.99 {
                    assert!(pin.others.iter().all(|i| now.group.others.contains(i)));
                    assert_eq!(fits, direct);
                }
                for i in 0..128 {
                    for j in (i + 8..128).step_by(8) {
                        assert_eq!(at(&scene.points, i) != at(&scene.points, j), filled);
                    }
                }
            }
            assert_eq!(scene.points, ball);
        }
    }

    // Starting on the disk alone switches golden to powers. Its second
    // share is order, not height; the old tie no longer exists.
    p.lab.chart = Chart::Disk;
    p.lab.bends = Bends::Stay;
    scene.build(&p).unwrap();
    assert_ne!(at(&scene.points, 0), at(&scene.points, 8));
}

#[test]
fn a_warp_can_hide_the_next_position_without_changing_charts() {
    use super::super::{View, neighbors::at, tests::params};
    let mut p = params(View::Lab);
    p.count = 16;
    p.lab.source = Source::Golden;
    p.lab.chart = Chart::Circle;
    p.lab.bends = Bends::Stay;
    let mut scene = Scene::default();
    for end in [0., 1.] {
        p.lab.warp = end;
        scene.build(&p).unwrap();
        assert_eq!(at(&scene.points, 1), at(&scene.points, 2));
        p.lab.warp = 0.5;
        scene.build(&p).unwrap();
        assert_ne!(at(&scene.points, 1), at(&scene.points, 2));
    }
}

#[test]
fn golden_rounds_match_sorted_words_at_and_between_splits() {
    for n in (0..=64).chain([88, 89, 90, 609, 610, 611, GAP_LIMIT]) {
        let mut words: Vec<_> = (0..n).map(turn::golden).collect();
        words.sort_unstable();
        assert_eq!(golden_gap_ratio(n), turn::gap_ratio(&words), "{n}");
    }
    assert_eq!(golden_gap_ratio(GAP_LIMIT + 1), None);
}

#[test]
fn changing_the_drawing_keeps_the_source_gap_but_a_new_deal_need_not() {
    use super::super::{View, parse_steps, tests::params};
    let mut p = params(View::Lab);
    p.lab.source = Source::Golden;
    p.lab.chart = Chart::Circle;
    p.lab.bends = Bends::Together(Chart::Disk);
    p.count = 89;
    let mut scene = Scene::default();
    let mut check = |p: &Params, expected: Option<&str>| {
        scene.build(p).unwrap();
        let gap = scene
            .summary
            .lines()
            .find_map(|s| s.strip_prefix("gap ratio "));
        assert_eq!(gap, expected);
    };
    check(&p, Some("1.6180"));
    p.lab.share = 0.5;
    p.lab.warp = 1.;
    check(&p, Some("1.6180"));
    p.count += 1;
    check(&p, Some("2.6180"));
    p.lab.source = Source::Plastic;
    check(&p, None);
    p.lab.source = Source::Golden;
    p.lab.bends = Bends::Together(Chart::Ball);
    check(&p, None);
    p.lab.bends = Bends::Stay;
    p.steps = parse_steps("2");
    check(&p, None);
    p.lab.transport = 0.;
    check(&p, Some("2.6180"));
}

/// A picture holds no walk that only an earlier one read.
#[test]
fn a_picture_releases_what_only_an_earlier_one_read() {
    use super::super::{View, tests::params};
    let mut params = params(View::Lab);
    params.lab.chart = Chart::Disk;
    params.lab.bends = Bends::Stay;
    let params_count = params.count as usize;
    let mut scene = Scene::default();
    let mut show = |source, view| {
        params.lab.source = source;
        params.view = view;
        scene.build(&params).unwrap();
        scene.walked.dots.capacity()
    };
    assert!(show(Source::Crystal, View::Lab) >= params_count);
    assert_eq!(show(Source::Golden, View::Lab), 0);
    show(Source::Crystal, View::Lab);
    assert_eq!(show(Source::Plastic, View::Lab), 0);
    show(Source::Crystal, View::Lab);
    assert_eq!(show(Source::Crystal, View::Credit), 0);
}

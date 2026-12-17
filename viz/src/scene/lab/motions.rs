use super::{tests::close, *};
use morph::cubic::{CubicStep, Orientation};
use morph::cut::{self, Shape};
#[test]
fn every_morph_share_places_turns_where_the_library_transports_them() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = 200;
    params.steps = super::super::parse_steps("2 2 2");
    params.lab = Lab {
        source: Source::Golden,
        chart: Chart::Line,
        paint: Paint::Owner,
        transport: 0.0,
        warp: 0.5,
        bends: Bends::Stay,
        fixed_width: false,
        share: 0.0,
        mix: 0.0,
        depth: 1,
    };
    let power = params.lab.transport(&params.steps).unwrap().runs()[0].whole;
    let mut still = Scene::default();
    still.build(&params).unwrap();
    for t in [0.0, 0.3, 0.5, 1.0] {
        params.lab.transport = t;
        let mut moved = Scene::default();
        moved.build(&params).unwrap();
        for i in [0_usize, 17, 199] {
            let at = i * super::super::STRIDE;
            let share = cover::golden(i as u64, params.count)[0];
            let part = power.fraction(t).unwrap();
            let expected = 2.0 * cut::transport(share, part).unwrap() - 1.0;
            assert_eq!(moved.points[at], expected as f32);
            assert_eq!(moved.points[at + 3..at + 6], still.points[at + 3..at + 6]);
        }
    }
    // Halfway is half the power, not the midpoint of the ends.
    let share = turn::golden(17) as f64 / WHOLE;
    let half = cut::transport(share, power.fraction(0.5).unwrap()).unwrap();
    let midpoint = (share + cut::transport(share, power).unwrap()) / 2.0;
    assert!((half - midpoint).abs() > 1e-3, "{half} {midpoint}");
}

#[test]
fn reflected_steps_carry_turns_through_one_minus_the_library_transport() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = 200;
    params.lab = Lab {
        source: Source::Golden,
        chart: Chart::Line,
        paint: Paint::Owner,
        transport: 0.0,
        warp: 0.5,
        bends: Bends::Stay,
        fixed_width: false,
        share: 0.0,
        mix: 0.0,
        depth: 1,
    };
    let mut shapes = Vec::new();
    for (text, orientation) in [
        ("2 2f", Orientation::Forward),
        ("2r 2rf", Orientation::Reciprocal),
    ] {
        params.steps = super::super::parse_steps(text);
        let power = CubicStep::new(2.0, orientation).unwrap().scale();
        for t in [0.0, 0.4, 1.0] {
            params.lab.transport = t;
            let mut scene = Scene::default();
            scene.build(&params).unwrap();
            let part = power.fraction(t).unwrap();
            for i in [0_usize, 17, 199] {
                let share = cover::golden(i as u64, params.count)[0];
                let pushed = cut::transport(share, part).unwrap();
                let carried = 1.0 - cut::transport(1.0 - pushed, part).unwrap();
                let at = i * super::super::STRIDE;
                let expected = 2.0 * carried - 1.0;
                assert_eq!(scene.points[at], expected as f32);
            }
            let chain = params.lab.transport(&params.steps).unwrap();
            let shape = chain.shape().unwrap();
            let named = format!("cut::Shape {shape:?}");
            assert!(scene.summary.contains(&named), "{}", scene.summary);
            if t == 0.0 {
                assert_eq!(shape, Shape::Stationary);
            } else {
                shapes.push(shape);
            }
        }
    }
    assert!(shapes.contains(&Shape::Gathers) && shapes.contains(&Shape::Spreads));
    assert!(
        shapes
            .iter()
            .all(|shape| matches!(shape, Shape::Gathers | Shape::Spreads))
    );
}

#[test]
fn every_route_places_each_turn_where_the_steps_then_the_library_bends_carry_it() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = 200;
    params.steps = super::super::parse_steps("2 2f");
    let power = CubicStep::new(2.0, Orientation::Forward).unwrap().scale();
    let carry = |share: f64| {
        let pushed = cut::transport(share, power).unwrap();
        1.0 - cut::transport(1.0 - pushed, power).unwrap()
    };
    let pairs = [
        (Chart::Line, Chart::Circle),
        (Chart::Square, Chart::Sphere),
        (Chart::Sphere, Chart::Square),
        (Chart::Line, Chart::Torus),
        (Chart::Disk, Chart::Cylinder),
        (Chart::Torus, Chart::Torus),
        (Chart::Bowl, Chart::Torus),
        (Chart::Circle, Chart::Bowl),
        // These fill a solid, which reads a third share.
        (Chart::Line, Chart::Ball),
        (Chart::Cube, Chart::Torus),
        (Chart::Ball, Chart::Bowl),
    ];
    for source in [
        Source::Golden,
        Source::Plastic,
        Source::Supergolden,
        Source::Supersilver,
        Source::Fourteen,
    ] {
        params.lab = Lab {
            source,
            chart: source.chart(),
            paint: Paint::Nested,
            transport: 1.0,
            warp: 0.5,
            bends: Bends::Stay,
            fixed_width: false,
            share: 0.0,
            mix: 0.0,
            depth: 3,
        };
        // The whole chain under transport colors each dot as a route does.
        let mut transported = Scene::default();
        transported.build(&params).unwrap();
        for (from, to) in pairs {
            let ends = [from, to].map(routed);
            let route = ends[0].route(ends[1]);
            params.lab.chart = from;
            params.lab.bends = Bends::Route(to);
            if route.reads() > source.width() + 1 {
                // Golden's rays there are the clocks' dots, not the
                // index's turns: held by
                // `golden_and_plastic_are_the_library_coverings`.
                assert_eq!(source, Source::Golden);
                continue;
            }
            check_bend_frames(&mut params, &transported, route, [from, to], carry);
        }
    }
    check_route_summary(params);
}

fn check_bend_frames(
    params: &mut Params,
    transported: &Scene,
    route: bend::Route,
    [from, to]: [Chart; 2],
    carry: impl Fn(f64) -> f64,
) {
    let ends = [from, to].map(routed);
    let source = params.lab.source;
    for t in [0.0, 0.35, 0.5, 0.8, 1.0] {
        params.lab.share = t;
        let mut scene = Scene::default();
        scene.build(params).unwrap();
        let leg = route
            .at(t)
            .map(|(index, amount)| (route.legs()[index], amount));
        if let Some((leg, _)) = leg {
            let call = format!("experimental::bend::Bend::{:?}", leg.bend);
            assert!(scene.summary.contains(&call), "{}", scene.summary);
        }
        for i in [0_usize, 17, 199] {
            let shares = if let Some(clock) = source.pair() {
                let [a, b, order] = clock.dot(i as u64, params.count);
                vec![carry(a), carry(b), order]
            } else {
                let [a, order] = cover::golden(i as u64, params.count);
                vec![carry(a), order]
            };
            // The current leg's bend, called directly.
            let expected = match leg {
                Some((leg, amount)) => leg.bend.place(&shares, amount),
                None => ends[0].place(&shares),
            };
            let mut frames = vec![expected.unwrap()];
            // The first and last frames are the library's charts.
            if t == 0.0 {
                frames.push(ends[0].place(&shares).unwrap());
            } else if t == 1.0 {
                frames.push(ends[1].place(&shares).unwrap());
            }
            let at = i * super::super::STRIDE;
            let drawn = scene.points[at..at + 3].try_into().unwrap();
            for frame in frames {
                assert!(
                    close(drawn, frame.map(|v| v as f32)),
                    "{from:?} {to:?} {t} {i}"
                );
            }
            let colors = at + 3..at + 6;
            assert_eq!(scene.points[colors.clone()], transported.points[colors]);
        }
    }
}

fn check_route_summary(mut params: Params) {
    let mut summary = |from: Chart, to: Chart, t: f64| {
        params.lab.chart = from;
        params.lab.bends = Bends::Route(to);
        params.lab.share = t;
        let mut scene = Scene::default();
        scene.build(&params).map(|()| scene.summary)
    };
    // The summary names the route, the leg and what the leg holds.
    let capped = summary(Chart::Square, Chart::Sphere, 0.75).unwrap();
    assert!(capped.contains("square → disk → sphere"), "{capped}");
    assert!(
            capped.contains(
                "stage 2 of 2: experimental::bend::Bend::Cap, disk → sphere · amount 0.500 · every share held"
            ),
            "{capped}"
        );
    let back = summary(Chart::Sphere, Chart::Square, 0.25).unwrap();
    assert!(
        back.contains("experimental::bend::Bend::Cap back, sphere → disk · amount 0.500"),
        "{back}"
    );
    // The torus holds every share, a filling says how much it has filled.
    let ring = summary(Chart::Cylinder, Chart::Torus, 0.5).unwrap();
    assert!(
        ring.contains(
            "experimental::bend::Bend::Torus, cylinder → torus · amount 0.500 · every share held"
        ),
        "{ring}"
    );
    let filled = summary(Chart::Sphere, Chart::Ball, 0.5).unwrap();
    assert!(
        filled.contains("experimental::bend::Bend::Fill, sphere → ball"),
        "{filled}"
    );
    assert!(filled.contains("fills 0.875 of the ball"), "{filled}");
    assert!(
        summary(Chart::Disk, Chart::Disk, 0.5)
            .unwrap()
            .contains("no stages")
    );
    // The bowl is a chart like any other: the disk is one leg away.
    let cupped = summary(Chart::Bowl, Chart::Disk, 0.5).unwrap();
    assert!(
        cupped.contains("stage 1 of 1: experimental::bend::Bend::Cup back, bowl → disk"),
        "{cupped}"
    );
}

#[test]
fn direct_sweeps_keep_each_turn_and_its_landmark_in_one_reversible_frame() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = 200;
    params.steps = super::super::parse_steps("2 2f");
    let power = CubicStep::new(2.0, Orientation::Forward).unwrap().scale();
    let carry = |share: f64| {
        let pushed = cut::transport(share, power).unwrap();
        1.0 - cut::transport(1.0 - pushed, power).unwrap()
    };
    params.lab = Lab {
        source: Source::Plastic,
        chart: Chart::Square,
        paint: Paint::Nested,
        transport: 1.0,
        warp: 0.5,
        bends: Bends::Stay,
        fixed_width: false,
        share: 0.0,
        mix: 0.0,
        depth: 3,
    };
    use Chart::*;
    let charts = [
        Line, Square, Cube, Circle, Cylinder, Disk, Bowl, Sphere, Ball, Torus,
    ];
    let mut scene = Scene::default();
    let mut back = Scene::default();
    let mut legged = Scene::default();
    for (j, from) in charts.into_iter().enumerate() {
        for &to in &charts[j..] {
            let mut bounds = None;
            for t in [0., 1. / 65536., 0.125, 0.5, 0.875, 1. - 1. / 65536., 1.] {
                params.lab.chart = from;
                params.lab.share = t;
                params.lab.bends = Bends::Together(to);
                scene.build(&params).unwrap();
                assert_eq!(params.lab.parts(), (1, "sweep"));
                assert_eq!(*bounds.get_or_insert(scene.bounds), scene.bounds);
                params.lab.bends = Bends::Route(to);
                legged.build(&params).unwrap();
                params.lab.chart = to;
                params.lab.share = 1. - t;
                params.lab.bends = Bends::Together(from);
                back.build(&params).unwrap();
                assert_eq!(scene.bounds, back.bounds);
                assert_eq!(scene.points, back.points, "{from:?} → {to:?} at {t}");
                for (i, dot) in scene.points.chunks_exact(STRIDE).enumerate() {
                    let start = i * STRIDE;
                    assert_eq!(dot[3..], legged.points[start + 3..start + STRIDE]);
                    if i == 0 || i + 1 == params.count as usize {
                        assert_eq!(dot[..3], scene.labels[usize::from(i != 0)].at);
                    }
                    if t == 0. || t == 1. || from == to {
                        let [a, b, w] = cover::plastic(i as u64, params.count);
                        let shares = [carry(a), carry(b), w];
                        let expected = if (from, to) == (Cube, Ball) {
                            bend::ShellCube::equal_volume(1. - t)
                                .unwrap()
                                .place(shares)
                                .unwrap()
                        } else {
                            routed(if t == 0. { from } else { to })
                                .place(&shares)
                                .unwrap()
                        };
                        assert!(
                            close(dot[..3].try_into().unwrap(), expected.map(|x| x as f32)),
                            "{from:?} → {to:?} {t} dot {i}"
                        );
                    }
                }
                for p in scene
                    .points
                    .chunks_exact(STRIDE)
                    .chain(scene.labels.iter().map(|l| l.at.as_slice()))
                {
                    for k in 0..3 {
                        assert!(
                            scene.bounds[k] <= p[k] && p[k] <= scene.bounds[k + 3],
                            "{from:?} → {to:?} at {t}: {p:?} outside {:?}",
                            scene.bounds
                        );
                    }
                }
            }
        }
    }
    // Golden's rays, the clocks' cover of its own law, bend this way too.
    params.lab.source = Source::Golden;
    params.lab.chart = Chart::Line;
    params.lab.bends = Bends::Together(Chart::Ball);
    Scene::default().build(&params).unwrap();
}

#[test]
fn a_route_leaves_its_chart_without_a_jump_in_either_schedule() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = 32_768;
    params.lab = Lab {
        source: Source::Crystal,
        chart: Chart::Square,
        bends: Bends::Route(Chart::Sphere),
        transport: 0.0,
        ..Lab::default()
    };
    assert_eq!(params.lab.parts(), (2, "leg"));
    // The largest move of any dot over the first thousandth of Bend.
    let mut moved = |bends| {
        params.lab.bends = bends;
        let [start, next] = [0.0, 0.001].map(|share| {
            params.lab.share = share;
            let mut scene = Scene::default();
            scene.build(&params).unwrap();
            scene.points
        });
        let dots = start
            .chunks_exact(super::super::STRIDE)
            .zip(next.chunks_exact(super::super::STRIDE));
        dots.map(|(a, b)| (0..3).map(|axis| (a[axis] - b[axis]).powi(2)).sum::<f32>())
            .fold(0.0, f32::max)
            .sqrt()
    };
    let turn = moved(Bends::Route(Chart::Sphere));
    let together = moved(Bends::Together(Chart::Sphere));
    // Both schedules leave the square continuously.
    assert!(turn < 0.03 && together < 0.03, "{turn} {together}");
}

#[test]
fn the_circle_grows_a_flat_annulus_and_the_cube_changes_rank_not_labels() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = 64;
    params.lab.source = Source::Plastic;
    params.lab.paint = Paint::Crowded;
    params.lab.transport = 0.;
    params.lab.warp = 0.5;
    params.lab.chart = Chart::Circle;
    params.lab.bends = Bends::Together(Chart::Disk);
    let mut scene = Scene::default();
    for t in [0.125, 0.5, 0.875, 1.] {
        params.lab.share = t;
        scene.build(&params).unwrap();
        let (s, c) = (core::f64::consts::FRAC_PI_2 * t).sin_cos();
        let area = 4. * s * s;
        assert!(scene.material.contains(&format!("area {area:.3}")));
        for (i, p) in scene.points.chunks_exact(STRIDE).enumerate() {
            let v = cover::plastic(i as u64, params.count)[1];
            let expected = (c / core::f64::consts::PI).powi(2) + area * v / core::f64::consts::PI;
            // The annulus turns through a quarter turn about its moving
            // centre. Test distance in its plane, not a camera projection.
            let dy = f64::from(p[1]) - (1. - t) / core::f64::consts::PI;
            assert!((s * dy + c * f64::from(p[2])).abs() < 1e-7);
            let radius2 = f64::from(p[0]).powi(2) + dy * dy + f64::from(p[2]).powi(2);
            assert!((radius2 - expected).abs() < 2e-7);
        }
        assert_eq!(scene.spacing.is_some(), t == 1.);
    }
    params.lab.chart = Chart::Cube;
    for t in [0., 0.25, 0.5, 0.75, 1.] {
        params.lab.share = t;
        params.lab.bends = Bends::Together(Chart::Circle);
        scene.build(&params).unwrap();
        if t < 1. {
            let volume = 8. * (1. - t).powi(2);
            assert!(scene.material.contains(&format!("volume {volume:.3}")));
        }
        params.lab.bends = Bends::Together(Chart::Ball);
        scene.build(&params).unwrap();
        assert!(scene.spacing.is_none() && scene.crowded.is_none());
        assert!(scene.material.contains("volume 8"));
        let radius = (6. / core::f64::consts::PI).cbrt() as f32;
        assert_eq!(
            scene.bounds,
            [-radius, -radius, -radius, radius, radius, radius]
        );
        params.lab.bends = Bends::Route(Chart::Ball);
        scene.build(&params).unwrap();
        assert_eq!(scene.spacing.is_some(), t == 1.);
        assert!(params.lab.parts().0 > 1);
    }
}

#[test]
fn fixing_width_changes_total_volume_not_the_enclosed_fraction_or_camera() {
    use core::f64::consts::FRAC_PI_4;
    let (mut params, _, _) =
        crate::link::lab("chart=cube&to=ball&hold=volume&source=plastic&dots=64").unwrap();
    let (mut reverse, _, _) =
        crate::link::lab("chart=ball&to=cube&hold=width&source=plastic&dots=64").unwrap();
    let (mut normal, mut narrow, mut back) = (Scene::default(), Scene::default(), Scene::default());
    for t in [0., 0.125, 0.5, 0.875, 1.] {
        params.lab.fixed_width = false;
        params.lab.share = t;
        normal.build(&params).unwrap();
        params.lab.fixed_width = true;
        narrow.build(&params).unwrap();
        reverse.lab.share = 1. - t;
        back.build(&reverse).unwrap();
        assert_eq!(back.points, narrow.points);
        assert_eq!(normal.bounds, narrow.bounds);
        assert_eq!(back.bounds, narrow.bounds);
        assert!(narrow.spacing.is_none());
        // Integrate the 48 unit-width wedges, not the rendered dots.
        let volume = if t == 0. {
            8.
        } else {
            16. * ((1. + 2. * t).sqrt().atan() - FRAC_PI_4) / t
        };
        let h = (8. / volume).cbrt();
        assert!(narrow.material.contains(&format!("volume {volume:.3}")));
        assert!(normal.material.contains(&format!("width {:.3}", 2. * h)));
        for (i, (p, q)) in narrow
            .points
            .chunks_exact(STRIDE)
            .zip(normal.points.chunks_exact(STRIDE))
            .enumerate()
        {
            let w = cover::plastic(i as u64, params.count)[2];
            let [x, y, z] = [0, 1, 2].map(|j| f64::from(p[j]));
            let m = x.abs().max(y.abs()).max(z.abs());
            let radius = (t * (x * x + y * y + z * z) + (1. - t) * m * m).sqrt();
            assert!((radius.powi(3) - w).abs() < 2e-7);
            assert!(m <= 1.);
            for j in 0..3 {
                assert!((f64::from(q[j]) - h * f64::from(p[j])).abs() < 2e-7);
            }
            assert_eq!(p[3..], q[3..]);
        }
    }
}

#[test]
fn the_clock_mixer_winds_from_contiguous_cells_to_the_golden_hash() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = 3000;
    params.lab.paint = Paint::Owner;
    params.lab.source = Source::Golden;
    params.lab.bends = Bends::Stay;
    params.lab.chart = Chart::Line;
    let (mut ends, total, cell_count) = (Vec::new(), params.total, params.weights.len());
    let shares = cells(&mut ends, &params.weights, total).unwrap();
    let owner = |key: u64| shares.locate(turn::rank(key, total)).unwrap().0;
    let color = |scene: &Scene, i: u64| {
        let at = i as usize * super::super::STRIDE + 3;
        <[f32; 3]>::try_from(&scene.points[at..at + 3]).unwrap()
    };
    let mut colors = |mix: f64| {
        params.lab.mix = mix;
        let mut scene = Scene::default();
        scene.build(&params).unwrap();
        scene
    };
    let (ordered, hashed) = (colors(0.0), colors(1.0));
    for i in 0..3000 {
        let position = turn::golden(i);
        assert_eq!(color(&ordered, i), PALETTE[owner(position)]);
        assert_eq!(color(&hashed, i), PALETTE[owner(turn::golden(position))]);
    }
    assert!(ordered.summary.contains("rank(t, 6)"));
    assert!(hashed.summary.contains("rank(turn::golden(t), 6)"));
    // At whole winding n, walking the line meets every cell n times in order.
    for n in [2_u32, 3] {
        let mix = f64::from(n).ln() / (turn::golden(1) as f64).ln();
        let wound = colors(mix);
        let mut walk: Vec<(f32, [f32; 3])> = (0..3000)
            .map(|i| {
                (
                    wound.points[i as usize * super::super::STRIDE],
                    color(&wound, i),
                )
            })
            .collect();
        walk.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut stripes: Vec<[f32; 3]> = walk.iter().map(|&(_, c)| c).collect();
        stripes.dedup();
        let expected: Vec<[f32; 3]> = (0..n as usize * cell_count)
            .map(|k| PALETTE[k % cell_count])
            .collect();
        assert_eq!(stripes, expected, "winding {n}");
        assert!(
            wound.summary.contains(&format!("t × {n}.000 mod 1")),
            "{}",
            wound.summary
        );
    }
}

#[test]
fn cells_inside_cells_locate_the_scaled_offset_again_at_every_depth() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    (params.count, params.total) = (300, 6000);
    params.lab.source = Source::Golden;
    params.lab.chart = Chart::Sphere;
    params.lab.bends = Bends::Stay;
    params.lab.paint = Paint::Nested;
    let (mut ends, total) = (Vec::new(), params.total);
    let shares = cells(&mut ends, &params.weights, total).unwrap();
    let path = |position: u64, depth: usize| {
        let mut at = shares.locate(turn::rank(position, total)).unwrap();
        let mut path = vec![at.0];
        for _ in 1..depth {
            let range = shares.range(at.0).unwrap();
            at = shares
                .locate(at.1 * total / (range.end - range.start))
                .unwrap();
            path.push(at.0);
        }
        path
    };
    let build = |params: &Params, depth: u32| {
        let mut params = params.clone();
        params.lab.depth = depth;
        let mut scene = Scene::default();
        scene.build(&params).unwrap();
        scene
    };
    let (shallow, deep) = (build(&params, 1), build(&params, 3));
    let mut third = [false; 3];
    for i in 0..300 {
        let at = i as usize * super::super::STRIDE + 3;
        let position = turn::golden(i);
        let deepest = path(position, 3);
        third[deepest[2]] = true;
        assert_eq!(shallow.points[at..at + 3], PALETTE[deepest[0]]);
        assert_eq!(deep.points[at..at + 3], blend(&deepest));
    }
    assert_eq!(third, [true; 3]);
    assert!(deep.summary.contains("color nested 3"));
}

#[test]
fn the_warp_moves_each_carried_turn_where_the_library_arc_warp_takes_it() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = 200;
    params.steps = super::super::parse_steps("2 2f");
    params.lab = Lab {
        source: Source::Golden,
        chart: Chart::Circle,
        paint: Paint::Owner,
        transport: 1.0,
        warp: 0.0,
        bends: Bends::Stay,
        fixed_width: false,
        share: 0.0,
        mix: 0.0,
        depth: 1,
    };
    let power = CubicStep::new(2.0, Orientation::Forward).unwrap().scale();
    let carry = |share: f64| {
        let pushed = cut::transport(share, power).unwrap();
        1.0 - cut::transport(1.0 - pushed, power).unwrap()
    };
    assert_eq!([0.0, 0.5, 1.0].map(warp_at), [-1.0, 0.0, 1.0]);
    for t in [0.0, 0.3, 0.5, 0.8, 1.0] {
        params.lab.warp = t;
        let mut scene = Scene::default();
        scene.build(&params).unwrap();
        let warp = warp_at(t);
        // Short of an end the pair moves a turn where the library's
        // arc warp does; at an end every turn has gathered.
        let moved = |u: f64| match t {
            0.0 => 0.5,
            1.0 => 0.0,
            _ => arc::warped_fraction(warp, 0.0, u).unwrap(),
        };
        for i in [1_usize, 17, 199] {
            let carried = carry(cover::golden(i as u64, params.count)[0]);
            let placed = bend::Chart::Circle.place(&[moved(carried)]).unwrap();
            let at = i * super::super::STRIDE;
            assert!(close(
                scene.points[at..at + 3].try_into().unwrap(),
                placed.map(|v| v as f32)
            ));
        }
        // The summary states the warp only where there is one.
        assert_eq!(
            scene.summary.contains(&format!("¼ → {:.4}", moved(0.25))),
            warp != 0.0,
            "{}",
            scene.summary
        );
    }
}

#[test]
fn the_warp_and_the_bends_compose_on_the_turns_the_chain_carried() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = 200;
    params.steps = super::super::parse_steps("2 2f");
    params.lab = Lab {
        source: Source::Golden,
        chart: Chart::Disk,
        paint: Paint::Owner,
        transport: 0.6,
        warp: 0.8,
        bends: Bends::Together(Chart::Sphere),
        fixed_width: false,
        share: 0.5,
        mix: 0.0,
        depth: 1,
    };
    let chain = params.lab.transport(&params.steps).unwrap();
    assert!(!chain.is_identity());
    let route = routed(Chart::Disk).route(routed(Chart::Sphere));
    let cap = core::f64::consts::FRAC_1_SQRT_2;
    let form = bend::Form::of(route.from()).bent(bend::Bend::Cap, cap);
    let shift = (0.5 - cap) / core::f64::consts::PI.sqrt();
    // The library's calls in the lab's order: carry, warp, then bend.
    let shares = |i: usize| {
        let carried = chain
            .carry(cover::golden(i as u64, params.count)[0])
            .unwrap();
        let warped = arc::warped_fraction(warp_at(0.8), 0.0, carried).unwrap();
        assert!((warped - carried).abs() > 1e-3);
        [warped, (i as f64 + 0.5) / 200.0]
    };
    let mut together = Scene::default();
    together.build(&params).unwrap();
    params.lab.bends = Bends::Route(Chart::Sphere);
    let mut legged = Scene::default();
    legged.build(&params).unwrap();
    for i in [1_usize, 17, 199] {
        let at = i * super::super::STRIDE;
        let [x, y, z] = form.place(&shares(i)).unwrap();
        assert!(close(
            together.points[at..at + 3].try_into().unwrap(),
            [x as f32, (y + shift) as f32, z as f32]
        ));
        let [x, y, z] = route.place(&shares(i), 0.5).unwrap();
        assert!(close(
            legged.points[at..at + 3].try_into().unwrap(),
            [x as f32, y as f32, z as f32]
        ));
    }
    for summary in [&together.summary, &legged.summary] {
        for text in ["transport: cut::Chain", "warp 0.6000", "Progress 0.500 ·"] {
            assert!(summary.contains(text), "{summary}");
        }
    }
    let sweep = together.summary.lines().next().unwrap();
    assert!(sweep.ends_with("One sweep, disk → sphere"), "{sweep}");
    let stages = legged.summary.lines().next().unwrap();
    assert!(
        stages.contains("In stages: disk → ") && stages.ends_with(" → sphere"),
        "{stages}"
    );
}

#[test]
fn golden_and_plastic_are_the_library_coverings() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = 200;
    params.lab = Lab {
        source: Source::Golden,
        chart: Chart::Sphere,
        transport: 0.0,
        bends: Bends::Stay,
        ..Lab::default()
    };
    let built = |params: &Params| {
        let mut scene = Scene::default();
        scene.build(params).map(|()| scene)
    };
    let at = |scene: &Scene, i: u64| -> [f32; 3] {
        let at = i as usize * super::super::STRIDE;
        scene.points[at..at + 3].try_into().unwrap()
    };
    // The general powers reading must still draw the named golden cover.
    let scene = built(&params).unwrap();
    assert!(scene.summary.contains("cover::powers([-1, -1])"));
    for i in [1, 17, 199] {
        let [a, order] = cover::golden(i, 200);
        let placed = bend::Chart::Sphere.place(&[a, order]).unwrap();
        assert!(close(at(&scene, i), placed.map(|v| v as f32)));
    }
    // Plastic's extra power supplies the solid's third share.
    params.lab.source = Source::Plastic;
    params.lab.chart = Chart::Ball;
    let scene = built(&params).unwrap();
    assert!(scene.summary.contains("cover::powers([-1, -1, 0])"));
    for i in [1, 17, 199] {
        let [a, b, order] = cover::plastic(i, 200);
        let placed = bend::Chart::Ball.place(&[a, b, order]).unwrap();
        assert!(close(at(&scene, i), placed.map(|v| v as f32)));
    }
    // A bend from the disk into the ball reads three shares, so it is
    // laid from plastic's powers, and for golden from cover::rests at its
    // law's rests and −1: rays, many dots to one turn and height.
    params.lab.chart = Chart::Disk;
    params.lab.bends = Bends::Route(Chart::Ball);
    params.lab.share = 1.0;
    let scene = built(&params).unwrap();
    let route = routed(Chart::Disk).route(routed(Chart::Ball));
    for i in [1, 17, 199] {
        let [x, y, z] = route.place(&cover::plastic(i, 200), 1.0).unwrap();
        assert!(close(at(&scene, i), [x as f32, y as f32, z as f32]));
    }
    params.lab.source = Source::Golden;
    let rays: Vec<[f64; 3]> = cover::rests(GOLDEN_RESTS, 200).unwrap().collect();
    let mut spots: Vec<[u64; 2]> = rays
        .iter()
        .map(|dot| [dot[0], dot[1]].map(|share| (share * 1e9).round() as u64))
        .collect();
    spots.sort_unstable();
    spots.dedup();
    assert!(4 * spots.len() < rays.len(), "{}", spots.len());
    let ball = |shares: &[f64; 3]| bend::Chart::Ball.place(shares).unwrap();
    assert!(params.lab.rays());
    let scene = built(&params).unwrap();
    for i in [0, 1, 17, 199] {
        let [x, y, z] = route.place(&rays[i], 1.0).unwrap();
        assert!(close(at(&scene, i as u64), [x as f32, y as f32, z as f32]));
    }
    params.lab.chart = Chart::Ball;
    params.lab.bends = Bends::Stay;
    assert!(params.lab.rays());
    params.lab.source = Source::Plastic;
    assert!(!params.lab.rays());
    params.lab.source = Source::Golden;
    let scene = built(&params).unwrap();
    for i in [0, 1, 17, 199] {
        assert!(close(
            at(&scene, i as u64),
            ball(&rays[i]).map(|v| v as f32)
        ));
    }
    // On a chart that reads two shares golden stays the library's cover.
    params.lab.chart = Chart::Disk;
    assert!(!params.lab.rays());
    let scene = built(&params).unwrap();
    assert!(scene.summary.contains("cover::powers([-1, -1])"));
}

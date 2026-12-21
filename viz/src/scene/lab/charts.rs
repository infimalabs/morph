use super::{tests::close, *};
use core::f64::consts::TAU;
#[test]
fn cylinder_cuts_cover_the_chart_box_and_follow_the_ball_centre() {
    use crate::knife::Knife;

    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = 256;
    let mut scene = Scene::default();
    for chart in [
        Chart::Circle,
        Chart::Cylinder,
        Chart::Disk,
        Chart::Bowl,
        Chart::Sphere,
        Chart::Ball,
        Chart::Torus,
        Chart::Square,
        Chart::Cube,
        Chart::Line,
    ] {
        params.lab = Lab {
            source: Source::Plastic,
            chart,
            bends: Bends::Stay,
            ..Lab::default()
        };
        scene.build(&params).unwrap();
        let bounds = scene.bounds;
        for (axis, ij) in [[1, 2], [0, 2], [0, 1]].into_iter().enumerate() {
            for centre in [[0.5, 0.5], [0.1, 0.75]] {
                for (mode, cut) in [("core", 1.), ("hollow", 0.)] {
                    let knife = Knife::new(mode, cut, axis, centre, &scene).unwrap();
                    for p in scene.points.chunks_exact(super::super::STRIDE) {
                        assert!(!knife.removes([p[0], p[1], p[2]]), "{chart:?} {knife:?}");
                    }
                }
            }
            if chart == Chart::Ball {
                let r = bounds[3];
                assert_eq!(bounds, [-r, 0., -r, r, 2. * r, r]);
                for step in 0..=100 {
                    let cut = step as f32 / 100.;
                    let knife = Knife::new("core", cut, axis, [0.5; 2], &scene).unwrap();
                    let [x, y, tag, radius] = knife.uniform();
                    // At the outer stop the knife adds four relative
                    // steps to reach the rim; allow one for the product.
                    if cut == 1.0 {
                        assert!((r..=r * (1.0 + 5.0 * f32::EPSILON)).contains(&radius));
                    } else {
                        assert_eq!(radius, cut * r);
                    }
                    assert_eq!([x, y], ij.map(|i| [0., r, 0.][i]));
                    assert_eq!(tag, -(axis as f32 + 2.));
                    let mut p = [0., r, 0.];
                    for end in [bounds[axis], bounds[axis + 3]] {
                        p[axis] = end;
                        assert!(!knife.removes(p));
                    }
                }
            }
        }
    }
}

#[test]
fn with_to_none_every_chart_is_the_librarys_placement_inside_the_cameras_box() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = 500;
    params.lab = Lab {
        bends: Bends::Stay,
        transport: 0.0,
        ..Lab::default()
    };
    let charts = [
        Chart::Circle,
        Chart::Cylinder,
        Chart::Disk,
        Chart::Bowl,
        Chart::Sphere,
        Chart::Ball,
        Chart::Torus,
        Chart::Square,
        Chart::Cube,
        Chart::Line,
    ];
    for chart in charts {
        params.lab.chart = chart;
        params.lab.source = if routed(chart).reads() == 3 {
            Source::Plastic
        } else {
            Source::Golden
        };
        let mut scene = Scene::default();
        scene.build(&params).unwrap();
        let own = routed(chart);
        let [x0, y0, z0, x1, y1, z1] = scene.bounds;
        for i in 0..500_u64 {
            // The library's covering by the shares the chart reads.
            let shares = if own.reads() == 3 {
                cover::plastic(i, 500).to_vec()
            } else {
                cover::golden(i, 500).to_vec()
            };
            let placed = own.place(&shares).unwrap().map(|v| v as f32);
            let at = i as usize * super::super::STRIDE;
            let [x, y, z]: [f32; 3] = scene.points[at..at + 3].try_into().unwrap();
            assert!(close([x, y, z], placed), "{chart:?} {i}");
            let inside = |v: f32, lo: f32, hi: f32| v >= lo && v <= hi;
            assert!(
                inside(x, x0, x1) && inside(y, y0, y1) && inside(z, z0, z1),
                "{chart:?}"
            );
        }
    }
    // A solid reads three shares, which one golden turn cannot give:
    // golden is dealt from its law's rests and −1 there.
    params.lab.source = Source::Golden;
    params.lab.chart = Chart::Ball;
    let mut scene = Scene::default();
    scene.build(&params).unwrap();
    let call = "cover::rests([φ, −1/φ, −1], n)";
    assert!(scene.summary.contains(call), "{}", scene.summary);
}

/// A chart that reads two shares names the two its dots were placed
/// by: golden's turn and its order, a cubic's two turns and never its
/// order, a deal at rests' turn and height. Other charts, and frames
/// between charts, name none.
#[test]
fn a_chart_that_reads_two_shares_names_the_two_that_placed_its_dots() {
    for chart in bend::Chart::ALL {
        assert_eq!(inputs(chart).is_some(), chart.reads() == 2, "{chart:?}");
    }
    let count = 200_u64;
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = count;
    params.lab = Lab {
        transport: 0.0,
        share: 0.0,
        ..Lab::default()
    };
    let built = |params: &Params| {
        let mut scene = Scene::default();
        scene.build(params).map(|()| scene).unwrap()
    };
    let lines = [
        (Chart::Square, "square inputs · across: ", " · up: "),
        (Chart::Cylinder, "cylinder inputs · round: ", " · up: "),
        (
            Chart::Torus,
            "torus inputs · round the tube: ",
            " · round the hole: ",
        ),
        (Chart::Disk, "disk inputs · angle: ", " · area: "),
        (Chart::Bowl, "bowl inputs · longitude: ", " · area below: "),
        (
            Chart::Sphere,
            "sphere inputs · longitude: ",
            " · area below: ",
        ),
    ];
    // Each deal's source and destination, its two names, and for each
    // dot the shares that placed it beside two that did not.
    let by_powers = (0..count).map(|i| {
        let [turn, order] = cover::golden(i, count);
        ([turn, order], [order, turn])
    });
    let cubic = (0..count).map(|i| {
        let [first, second, order] = cover::plastic(i, count);
        ([first, second], [first, order])
    });
    let at_rests = (cover::rests(GOLDEN_RESTS, count).unwrap())
        .map(|[turn, height, order]| ([turn, height], [turn, order]));
    let deals = [
        (
            Source::Golden,
            Bends::Stay,
            ["turn", "order"],
            by_powers.collect::<Vec<_>>(),
        ),
        (
            Source::Plastic,
            Bends::Stay,
            ["first turn", "second turn"],
            cubic.collect(),
        ),
        (
            Source::Golden,
            Bends::Together(Chart::Ball),
            ["turn", "height"],
            at_rests.collect(),
        ),
    ];
    for (chart, first, second) in lines {
        params.lab.chart = chart;
        for (source, bends, [turn, other], shares) in &deals {
            params.lab.source = *source;
            params.lab.bends = *bends;
            let scene = built(&params);
            let line = format!("{first}{turn}{second}{other}\n");
            assert!(scene.summary.contains(&line), "{}", scene.summary);
            let placed = |shares: [f64; 2]| routed(chart).place(&shares).unwrap().map(|v| v as f32);
            let mut told = false;
            for (dot, &(read, unread)) in
                scene.points.chunks_exact(super::super::STRIDE).zip(shares)
            {
                let drawn: [f32; 3] = dot[..3].try_into().unwrap();
                assert!(close(drawn, placed(read)), "{chart:?} {turn} {other}");
                told |= !close(drawn, placed(unread));
            }
            assert!(told, "{chart:?} {turn} {other}: other shares would pass");
        }
    }
    params.lab.source = Source::Plastic;
    params.lab.bends = Bends::Stay;
    for chart in [Chart::Line, Chart::Circle, Chart::Cube, Chart::Ball] {
        params.lab.chart = chart;
        let scene = built(&params);
        assert!(!scene.summary.contains(" inputs · "), "{}", scene.summary);
    }
    // Between two charts the dots rest on neither; arrived, they rest
    // on the second.
    params.lab.chart = Chart::Disk;
    params.lab.bends = Bends::Together(Chart::Sphere);
    params.lab.share = 0.5;
    let scene = built(&params);
    assert!(!scene.summary.contains(" inputs · "), "{}", scene.summary);
    params.lab.share = 1.0;
    let scene = built(&params);
    let line = "sphere inputs · longitude: first turn · area below: second turn\n";
    assert!(scene.summary.contains(line), "{}", scene.summary);
}

/// Toward the two mirrors the Lab draws each golden dot where the
/// library's two-mirror disk places it, with the Bend share moving
/// strength `¼(1 − s)` from the first mirror to `¼ s` on the second:
/// neither the plain disk nor the strengths swapped.
#[test]
fn toward_the_mirrors_each_dot_is_the_librarys_two_mirror_placement() {
    let count = 500_u64;
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = count;
    for share in [0.0, 0.5, 1.0] {
        params.lab = Lab {
            bends: Bends::Mirrors,
            chart: Chart::Disk,
            source: Source::Golden,
            transport: 0.0,
            share,
            ..Lab::default()
        };
        let mut scene = Scene::default();
        scene.build(&params).unwrap();
        let law = bend::MirrorDisk::new(0.25 * (1.0 - share), 0.25 * share).unwrap();
        let swapped = bend::MirrorDisk::new(0.25 * share, 0.25 * (1.0 - share)).unwrap();
        let (mut plain, mut turned) = (false, false);
        for i in 0..count {
            let shares = cover::golden(i, count);
            let placed = |law: &bend::MirrorDisk| law.place(shares).unwrap().map(|v| v as f32);
            let at = i as usize * super::super::STRIDE;
            let drawn: [f32; 3] = scene.points[at..at + 3].try_into().unwrap();
            assert_eq!(
                drawn.map(f32::to_bits),
                placed(&law).map(f32::to_bits),
                "share {share}, dot {i}"
            );
            let flat = bend::Chart::Disk.place(&shares).unwrap().map(|v| v as f32);
            plain |= drawn != flat;
            turned |= drawn != placed(&swapped);
        }
        // Every share moves strength onto a mirror, so the plain disk
        // differs somewhere; at the ends the swap does too.
        assert!(plain, "share {share}: the plain disk would pass");
        assert!(
            turned || share == 0.5,
            "share {share}: swapped strengths would pass"
        );
    }
}

/// To the Cantor shells the Lab draws each dot where the library's
/// `bend::cantor` places its three shares, about the origin and inside
/// the camera's box, whatever the Chart: no dot where the ball has it.
#[test]
fn on_the_cantor_shells_each_dot_is_the_librarys_placement() {
    let count = 500_u64;
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = count;
    for chart in [Chart::Disk, Chart::Ball] {
        params.lab = Lab {
            bends: Bends::Cantor,
            chart,
            source: Source::Crystal,
            transport: 0.0,
            ..Lab::default()
        };
        let mut scene = Scene::default();
        scene.build(&params).unwrap();
        assert_eq!(scene.bounds, [-2.0, -2.0, -2.0, 2.0, 2.0, 2.0]);
        let drawn = scene.points.chunks_exact(super::super::STRIDE);
        assert_eq!(drawn.len() as u64, count);
        for (i, (shares, drawn)) in cover::crystal(count).zip(drawn).enumerate() {
            let (at, radius) = bend::cantor(shares).unwrap();
            assert_eq!(
                drawn[..3].iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                at.map(|v| (v as f32).to_bits()),
                "{chart:?}, dot {i}"
            );
            assert!((1.0..=2.0).contains(&radius), "{chart:?}, dot {i}");
            let ball = bend::Chart::Ball.place(&shares).unwrap();
            assert_ne!(drawn[..3], ball.map(|v| v as f32), "{chart:?}, dot {i}");
        }
        assert!(scene.spacing.is_none());
        assert!(scene.summary.contains("experimental::bend::cantor"));
    }
}

#[test]
fn cantor_reports_the_number_of_centres_sampled() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.lab.bends = Bends::Cantor;
    params.lab.source = Source::Crystal;
    let mut scene = Scene::default();
    for (count, centres) in [(65, 33), (1_000, 63), (100_000, 64)] {
        params.count = count;
        scene.build(&params).unwrap();
        assert!(
            scene.summary.contains(&format!("from {centres} centres")),
            "{}",
            scene.summary
        );
    }
}

/// Sixteen dots on the shells are all centres and none has another
/// nearer than ⅛: the summary prints a dash and no number.
#[test]
fn cantor_prints_a_dash_when_no_centre_has_a_near_neighbour() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.lab.bends = Bends::Cantor;
    params.lab.source = Source::Crystal;
    params.count = 16;
    let mut scene = Scene::default();
    scene.build(&params).unwrap();
    assert!(
        scene.summary.contains("estimate — from 16 centres"),
        "{}",
        scene.summary
    );
}

#[test]
fn every_source_opens_colored_by_owner() {
    for source in Source::ALL {
        let mut params = super::super::tests::params(super::super::View::Lab);
        params.lab = Lab {
            source,
            chart: source.chart(),
            bends: Bends::Stay,
            ..Lab::default()
        };
        let mut scene = Scene::default();
        scene.build(&params).unwrap();
        assert!(scene.summary.contains("color owner"), "{source:?}");
    }
}

/// The crystal in `docs/research/phase/twenty-one.md`, and the 7-gon's
/// least crowded turns in `docs/research/phase/turn/pairs.md`, at
/// 100,000 dots: closest pair and largest hole in spacings, and the
/// crowded count. Then the whole sphere of
/// `docs/research/phase/ball-bands.md` at 100,000 dots, printed beside
/// the page's figures.
#[test]
#[ignore = "replay: reads crowded dots and spacing at two counts"]
fn the_crowded_coloring_counts_what_the_research_pages_table() {
    let mut p = super::super::tests::params(super::super::View::Lab);
    p.count = 100_000;
    p.lab.bends = Bends::Stay;
    p.lab.paint = Paint::Crowded;
    let mut scene = Scene::default();
    for (source, pair, hole, crowded) in [
        (Source::Crystal, 0.4043, 1.2244, 33),
        (Source::SevenCombinations, 0.4898, 1.4608, 740),
    ] {
        p.lab.source = source;
        scene.build(&p).unwrap();
        let told = format!("color crowded · {crowded} of 100000 dots");
        assert!(
            scene.summary.contains(&told),
            "{source:?}: {}",
            scene.summary
        );
        let marked = (scene.points.chunks_exact(STRIDE))
            .filter(|dot| dot[3..] == CROWDING[1])
            .count();
        assert_eq!(marked, crowded, "{source:?}");
        // The page gives four places.
        let [closest, largest] = scene.measure_spacing().unwrap();
        assert!((closest - pair).abs() < 5e-5, "{source:?}: {closest}");
        assert!((largest - hole).abs() < 5e-5, "{source:?}: {largest}");
    }
    // `docs/research/phase/ball-bands.md` at the Lab's opening count.
    p.count = 131_072;
    for (source, crowded) in [(Source::Crystal, 42), (Source::Fourteen, 7_913)] {
        p.lab.source = source;
        scene.build(&p).unwrap();
        let told = format!("color crowded · {crowded} of 131072 dots");
        assert!(
            scene.summary.contains(&told),
            "{source:?}: {}",
            scene.summary
        );
    }
    // The page's sphere table gives the closest pair to three places.
    // It is compared first, so that a wrong source is not taken for a
    // wrong count.
    p.count = 100_000;
    p.lab.chart = Chart::Sphere;
    for (source, pair, crowded) in [
        (Source::Crystal, 0.285, 46_584),
        (Source::FourteenRests, 0.315, 60_062),
        (Source::Seven, 0.134, 89_181),
        (Source::Fourteen, 0.139, 69_847),
    ] {
        p.lab.source = source;
        scene.build(&p).unwrap();
        let [closest, _] = scene.measure_spacing().unwrap();
        let marked = (scene.points.chunks_exact(STRIDE))
            .filter(|dot| dot[3..] == CROWDING[1])
            .count();
        println!(
            "sphere {source:?}: closest pair {closest:.3} (page {pair}), \
                 crowded {marked} (page {crowded})"
        );
        assert!((closest - pair).abs() < 5e-4, "{source:?}: {closest}");
        assert_eq!(marked, crowded, "{source:?}");
        let told = format!("color crowded · {crowded} of 100000 dots");
        assert!(
            scene.summary.contains(&told),
            "{source:?}: {}",
            scene.summary
        );
    }
}

#[test]
fn the_crowded_coloring_marks_the_dots_the_library_finds_on_a_resting_chart() {
    let mut p = super::super::tests::params(super::super::View::Lab);
    p.count = 4096;
    p.lab.paint = Paint::Crowded;
    let mut scene = Scene::default();
    // One spacing in radii: a dot's share of the ball's volume, and of
    // the sphere's area.
    let share = 4.0 * core::f64::consts::PI / 4096.0;
    for (chart, spacing) in [
        (Chart::Ball, (share / 3.0).cbrt()),
        (Chart::Sphere, share.sqrt()),
    ] {
        let own = routed(chart);
        let r = own.route(own).bounds()[3];
        for source in [Source::Crystal, Source::Fourteen] {
            (p.lab.source, p.lab.chart, p.lab.bends) = (source, chart, Bends::Stay);
            scene.build(&p).unwrap();
            let centres: Vec<[f64; 3]> = (scene.points.chunks_exact(STRIDE))
                .map(|dot| [dot[0], dot[1], dot[2]].map(|v| f64::from(v) / r))
                .collect();
            let marks = fill::crowded(&centres, spacing::CROWDED * spacing);
            // On the sphere both colors are in play.
            if chart == Chart::Sphere {
                assert!(marks.contains(&true) && marks.contains(&false));
            }
            for (dot, mark) in scene.points.chunks_exact(STRIDE).zip(marks) {
                assert_eq!(
                    dot[3..],
                    CROWDING[usize::from(mark)],
                    "{source:?} {chart:?}"
                );
            }
        }
    }
    let colors = |scene: &Scene| -> Vec<f32> {
        (scene.points.chunks_exact(STRIDE))
            .flat_map(|dot| dot[3..].to_vec())
            .collect()
    };
    let resting = colors(&scene);
    // A frame part way through a bend has no spacing to read.
    (p.lab.source, p.lab.chart) = (Source::Fourteen, Chart::Ball);
    p.lab.bends = Bends::Together(Chart::Sphere);
    p.lab.share = 0.5;
    scene.build(&p).unwrap();
    assert!(scene.summary.contains("color crowded · read on a resting"));
    assert!((scene.points.chunks_exact(STRIDE)).all(|dot| dot[3..] == CROWDING[0]));
    // Arrived, the dots rest on the sphere and are marked as there.
    p.lab.share = 1.0;
    scene.build(&p).unwrap();
    assert_eq!(colors(&scene), resting);
    // The other charts of two shares have no spacing the paint reads.
    p.lab.bends = Bends::Stay;
    for chart in [Chart::Torus, Chart::Bowl] {
        p.lab.chart = chart;
        scene.build(&p).unwrap();
        assert!(
            scene.summary.contains("color crowded · read on a resting"),
            "{chart:?}"
        );
        assert!(
            (scene.points.chunks_exact(STRIDE)).all(|dot| dot[3..] == CROWDING[0]),
            "{chart:?}"
        );
    }
}

#[test]
fn the_fixed_disk_keeps_the_library_places_as_the_count_grows() {
    let mut p = super::super::tests::params(super::super::View::Lab);
    p.lab.source = Source::PlasticDisk;
    p.lab.chart = Chart::Disk;
    p.lab.bends = Bends::Stay;
    let mut scene = Scene::default();
    let mut first = Vec::new();
    let [x, _, z] = bend::Chart::Disk.place(&[0.0, 1.0]).unwrap();
    let rim = x.hypot(z);
    for n in [1024, 4096] {
        p.count = u64::from(n);
        scene.build(&p).unwrap();
        assert!(
            p.lab
                .tooltip()
                .starts_with("experimental::quasicrystal::plastic_disk(n)")
        );
        assert!(scene.summary.contains("plastic_disk(n)"));
        assert!(scene.summary.contains("complex reading places dots"));
        let dots = plastic_disk(n).unwrap();
        assert_eq!(scene.points.len(), dots.len() * STRIDE);
        for (vertex, dot) in scene.points.chunks_exact(STRIDE).zip(dots) {
            let [x, y] = dot.place;
            assert_eq!(vertex[..3], [(x * rim) as f32, 0.0, (-y * rim) as f32]);
        }
        if first.is_empty() {
            first = core::mem::take(&mut scene.points);
        } else {
            let grown = scene.points.chunks_exact(STRIDE);
            for (before, after) in first.chunks_exact(STRIDE).zip(grown) {
                assert_eq!(before[..3], after[..3]);
            }
            assert!(scene.measure_spacing().is_some());
        }
    }
    for (chart, bends) in [
        (Chart::Ball, Bends::Stay),
        (Chart::Disk, Bends::Together(Chart::Sphere)),
        (Chart::Disk, Bends::Mirrors),
    ] {
        p.lab.chart = chart;
        p.lab.bends = bends;
        assert_eq!(scene.build(&p), Err(Refusal::FixedDisk));
        assert!(scene.points.is_empty() && scene.lines.is_empty() && scene.spacing.is_none());
    }
}

#[test]
fn the_two_clock_source_lays_the_librarys_cover_dot_by_dot() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = 500;
    params.lab.transport = 0.0;
    let mut scene = Scene::default();
    let start = params.lab.share;
    let cover: Vec<[f64; 3]> = cover::crystal(500).collect();
    for (share, chart) in [(start, bend::Chart::Ball), (1.0, bend::Chart::Sphere)] {
        params.lab.share = share;
        scene.build(&params).unwrap();
        for i in [0_usize, 17, 499] {
            let [x, y, z] = chart.place(&cover[i]).unwrap();
            let place = [x, -z, y - core::f64::consts::PI.sqrt().recip()];
            let at = i * super::super::STRIDE;
            let drawn = scene.points[at..at + 3].try_into().unwrap();
            assert!(close(drawn, place.map(|v| v as f32)), "{chart:?} dot {i}");
        }
    }
}

#[test]
fn dealing_a_cover_counts_as_the_librarys_time() {
    use std::cell::Cell;
    thread_local! {
        static READS: Cell<f64> = const { Cell::new(0.0) };
    }
    // A clock one unit later at each read: every timed stretch of the
    // library's work then counts one unit.
    fn clock() -> f64 {
        READS.with(|reads| reads.replace(reads.get() + 1.0))
    }
    let mut params = super::super::tests::params(super::super::View::Lab);
    // Few enough dots that the calls made a dot fill one timed chunk.
    params.count = 4096;
    params.lab = Lab {
        source: Source::Crystal,
        chart: Chart::Ball,
        bends: Bends::Stay,
        transport: 0.0,
        ..Lab::default()
    };
    // The crystal's ball: the first build deals the cover, a rebuild at
    // the same count keeps its dots.
    let mut ball = Scene::default();
    ball.watch.clock = Some(clock);
    ball.build(&params).unwrap();
    let first = ball.watch.library;
    ball.build(&params).unwrap();
    assert_eq!(first, ball.watch.library + 1.0);
}

#[test]
fn the_two_clock_law_takes_reciprocal_plastics_square_term_and_goldens_linear_term() {
    use morph::experimental::unified::UnifiedLaw;
    let rest = |a: f64, b: f64| UnifiedLaw::new(a, b).unwrap().rest().unwrap().root;
    // Plastic is (0, −1); its reversal (1, 0) rests at the inverse.
    let plastic = rest(0.0, -1.0);
    assert!((plastic.powi(3) - plastic - 1.0).abs() < 1e-12);
    assert!((rest(1.0, 0.0) * plastic - 1.0).abs() < 1e-12);
    // Golden's cubic (0, −2) rests at the golden ratio.
    assert!((rest(0.0, -2.0) - f64::midpoint(1.0, 5.0_f64.sqrt())).abs() < 1e-12);
    // The two terms together are the clocks' own law, resting at 2 cos(2π/7).
    assert!((rest(1.0, -2.0) - 2.0 * (TAU / 7.0).cos()).abs() < 1e-12);
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = 64;
    params.lab.source = Source::Crystal;
    let mut scene = Scene::default();
    scene.build(&params).unwrap();
    assert!(scene.summary.contains("cover::crystal(n)"));
    assert_eq!(Source::parse("plastic-clocks", ""), None);
}

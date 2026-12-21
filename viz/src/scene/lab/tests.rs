use super::*;
// Compare rounded coordinates, not a single against an unrounded
// double. Two placements agreeing to binary64 rounding can straddle
// a single's midpoint. Below 2 even adjacent singles are at most
// f32::EPSILON apart; use that absolute step even near zero.
pub(super) fn close(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() <= f32::EPSILON)
}

/// The page from just past `name`'s value on the element with this id,
/// whose tag gives its id first.
fn attribute(id: &str, name: &str) -> &'static str {
    let page = ::core::include_str!("../../../index.html");
    let tag = page.split_once(&format!(" id=\"{id}\"")).unwrap().1;
    match name {
        "id" => tag.split_once('>').unwrap().1,
        _ => tag.split_once(&format!(" {name}=\"")).unwrap().1,
    }
}

/// The value and label of each menu option or parked research option.
fn options(id: &str) -> Vec<(&'static str, &'static str)> {
    let end = if id == "research-layouts" {
        "</datalist>"
    } else {
        "</select>"
    };
    let list = attribute(id, "id").split_once(end).unwrap().0;
    list.split("<option value=\"")
        .skip(1)
        .map(|option| {
            let (value, rest) = option.split_once('"').unwrap();
            let label = rest.split_once('>').unwrap().1;
            (value, label.split_once("</option>").unwrap().0)
        })
        .collect()
}

/// A chart carries one name: the page's Chart and To lists offer each
/// chart under the name the summary gives it, the library's. The To
/// choices also offer staying put and reweighting the disk.
#[test]
fn the_page_offers_each_chart_under_its_one_name() {
    for id in ["chart", "to"] {
        let offered = options(id);
        assert!(offered.contains(&("cylinder", "cylinder")), "{id}");
        for (value, label) in offered {
            match Chart::parse(value) {
                Some(chart) => assert_eq!(label, chart.name(), "{id} {value}"),
                None => {
                    assert_eq!(id, "to");
                    assert!(matches!(
                        Bends::parse(value, "0"),
                        Some(Bends::Stay | Bends::Mirrors | Bends::Cantor)
                    ));
                }
            }
        }
    }
    assert_eq!(Chart::parse("cylinder").map(Chart::name), Some("cylinder"));
    assert_eq!(Chart::parse("helix"), None);
}

/// Every saved layout still has its original option key and call.
/// The two ordinary options have short names; Crystal still opens first.
#[test]
fn the_page_opens_its_source_list_as_the_default_lab_names_it() {
    let lab = Lab::default();
    let calls = lab.calls();
    let mut offered = options("source");
    assert_eq!(
        offered,
        [("crystal", "7-gon · roots"), ("seven", "7-gon · powers")]
    );
    offered.extend(options("research-layouts"));
    for value in ["cubic-rests", "cubic"] {
        let custom = Source::parse(value, "1 -2 -1").unwrap();
        assert_eq!(offered.pop(), Some((value, custom.call(false).label)));
    }
    assert_eq!(offered.len(), calls.len());
    for ((value, label), (source, call)) in offered.into_iter().zip(calls) {
        assert_eq!(Source::parse(value, ""), Some(source));
        let shown = match source {
            Source::Crystal => "7-gon · roots",
            Source::Seven => "7-gon · powers",
            _ => call.label,
        };
        assert_eq!(label, shown, "{value}");
    }
    assert_eq!(
        (lab.source, Source::default(), calls[0].0),
        (Source::Crystal, Source::Crystal, Source::Crystal)
    );
    let shown = attribute("source", "title").split_once('"').unwrap().0;
    assert_eq!(shown, calls[0].1.tooltip());
}

#[test]
fn changing_volume_moves_dots_on_the_same_colored_rays() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = 512;
    params.lab.transport = 0.0;
    params.lab.paint = Paint::Pair;
    let mut scene = Scene::default();
    let mut sphere = None;
    for (name, rule) in [
        ("volume-order", Volume::Order),
        ("volume-21", Volume::TwentyOne),
        ("volume-28", Volume::TwentyEight),
        ("volume-sum", Volume::Accumulated),
    ] {
        params.lab.source = Source::parse(name, "").unwrap();
        params.lab.share = 0.0;
        scene.build(&params).unwrap();
        assert_eq!(scene.points.len(), params.count as usize * STRIDE);
        for (i, dot) in (0..params.count).zip(scene.points.chunks_exact(STRIDE)) {
            let shares = rule.dot(i, params.count);
            let [x, y, z] = bend::Chart::Ball.place(&shares).unwrap();
            let at = [x, -z, y - core::f64::consts::PI.sqrt().recip()];
            assert!(close([dot[0], dot[1], dot[2]], at.map(|x| x as f32)));
        }
        params.lab.share = 1.0;
        scene.build(&params).unwrap();
        if let Some(previous) = &sphere {
            assert_eq!(&scene.points, previous, "{name}");
        } else {
            sphere = Some(core::mem::take(&mut scene.points));
        }
    }
}

#[test]
fn a_custom_law_deals_certified_turns_or_clears_the_previous_picture() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = 64;
    params.lab.chart = Chart::Ball;
    params.lab.bends = Bends::Stay;
    params.lab.transport = 0.0;
    let mut scene = Scene::default();
    for (coefficients, law) in [
        ("1 -2 -1", [-1, -2, 1]),
        ("-2 -1 1", [1, -1, -2]),
        ("-1 -2 1", [1, -2, -1]),
    ] {
        params.lab.source = Source::parse("cubic", coefficients).unwrap();
        scene.build(&params).unwrap();
        let call = format!("cover::powers({law:?})");
        assert!(params.lab.tooltip().contains(&call));
        assert!(scene.summary.contains(&call));
        let powers = cover::powers(law).unwrap();
        assert_eq!(scene.points.len(), params.count as usize * STRIDE);
        for (i, dot) in scene.points.chunks_exact(STRIDE).enumerate() {
            let shares = powers.dot(i as u64, params.count);
            let at = bend::Chart::Ball.place(&shares).unwrap();
            assert!(close([dot[0], dot[1], dot[2]], at.map(|x| x as f32)));
        }
    }
    for (coefficients, reason) in [
        ("-2 -4 -1", Refusal::Factored),
        ("1 -1 -1", Refusal::Factored),
        ("1 0 -1", Refusal::Powers),
        ("0 -1 0", Refusal::Cubic),
        ("1.5 -2 1", Refusal::Cubic),
        ("1 -2", Refusal::Cubic),
        ("1 -2 1 3", Refusal::Cubic),
        ("0 9223372036854775808 1", Refusal::Cubic),
        ("0 -9223372036854775808 1", Refusal::Powers),
    ] {
        params.lab.source = Source::parse("cubic", coefficients).unwrap();
        assert_eq!(scene.build(&params), Err(reason), "{coefficients}");
        assert!(scene.points.is_empty() && scene.lines.is_empty());
    }
}

/// The 14-gon's law and the crystal's, each read at its rests: the dots
/// drawn are `cover::rests` of the rests `cover::real_rests` gives, and
/// the tooltip and the summary give that call. The crystal's law so
/// read draws the crystal, dot for dot.
#[test]
fn a_custom_law_read_at_its_rests_draws_the_librarys_dots_there() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = 1024;
    params.lab.chart = Chart::Ball;
    params.lab.bends = Bends::Stay;
    params.lab.transport = 0.0;
    let mut scene = Scene::default();
    for (coefficients, law) in [("-1 -2 1", [1, -2, -1]), ("1 -2 -1", [-1, -2, 1])] {
        params.lab.source = Source::parse("cubic-rests", coefficients).unwrap();
        scene.build(&params).unwrap();
        let call = format!("cover::rests(cover::real_rests({law:?}), n), dot i");
        assert!(params.lab.tooltip().starts_with(&call));
        assert!(scene.summary.contains(&format!("1024 × {call} ")));
        let dealt = cover::rests(cover::real_rests(law).unwrap(), params.count).unwrap();
        assert_eq!(scene.points.len(), params.count as usize * STRIDE);
        for (dot, shares) in scene.points.chunks_exact(STRIDE).zip(dealt) {
            let at = bend::Chart::Ball.place(&shares).unwrap();
            assert_eq!([dot[0], dot[1], dot[2]], at.map(|x| x as f32));
        }
    }
    let read = core::mem::take(&mut scene.points);
    params.lab.source = Source::Crystal;
    scene.build(&params).unwrap();
    assert_eq!(scene.points, read);
}

#[test]
fn switching_laws_and_readings_matches_the_cubics_at_both_ends_of_the_bend() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = 1024;
    params.lab.chart = Chart::Ball;
    params.lab.bends = Bends::Together(Chart::Sphere);
    params.lab.transport = 0.0;
    let mut scene = Scene::default();
    for share in [0., 1.] {
        params.lab.share = share;
        for (preset, custom, law) in [
            ("crystal", "cubic-rests", "1 -2 -1"),
            ("seven", "cubic", "1 -2 -1"),
            ("fourteen-rests", "cubic-rests", "-1 -2 1"),
            ("fourteen", "cubic", "-1 -2 1"),
        ] {
            params.lab.source = Source::parse(custom, law).unwrap();
            scene.build(&params).unwrap();
            let expected = core::mem::take(&mut scene.points);
            params.lab.source = Source::parse(preset, "not a law").unwrap();
            scene.build(&params).unwrap();
            assert_eq!(scene.points, expected, "{preset} at {share}");
        }
    }
}

/// Plastic's law has one real rest, `(x − 1)²(x + 1)` a repeated one,
/// the third a coefficient past the size the library finds rests at.
/// The fourth has three rests apart that `cover::rests` refuses, and
/// the last is not a law the field takes.
#[test]
fn a_law_not_read_at_three_rests_apart_draws_nothing_and_says_why() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = 64;
    let mut scene = Scene::default();
    scene.build(&params).unwrap();
    for (coefficients, reason) in [
        ("0 -1 -1", Refusal::Rests),
        ("-1 -1 1", Refusal::Rests),
        ("0 -8589934592 1", Refusal::Rests),
        ("0 -4294967296 1", Refusal::Clocks),
        ("1 -2", Refusal::Cubic),
    ] {
        params.lab.source = Source::parse("cubic-rests", coefficients).unwrap();
        assert_eq!(scene.build(&params), Err(reason), "{coefficients}");
        assert!(scene.points.is_empty() && scene.lines.is_empty());
    }
}

/// Staying on the disk needs two shares; taking its dots to the ball
/// needs three, whichever direct method moves them.
#[test]
fn the_source_tooltip_names_the_call_that_draws_the_trip() {
    let mut params = super::super::tests::params(super::super::View::Lab);
    params.count = 4;
    for (source, bends, rays) in [
        (Source::Crystal, Bends::Stay, false),
        (Source::Seven, Bends::Stay, false),
        (
            Source::SevenCombinations,
            Bends::Straight(Chart::Ball),
            false,
        ),
        (Source::FourteenRests, Bends::Straight(Chart::Ball), false),
        (Source::Plastic, Bends::Stay, false),
        (Source::Supergolden, Bends::Stay, false),
        (Source::Supersilver, Bends::Straight(Chart::Ball), false),
        (Source::Fourteen, Bends::Straight(Chart::Ball), false),
        (Source::Golden, Bends::Stay, false),
        (Source::Golden, Bends::Straight(Chart::Ball), true),
        (Source::Golden, Bends::Together(Chart::Ball), true),
    ] {
        params.lab = Lab {
            source,
            chart: Chart::Disk,
            bends,
            share: 0.5,
            ..Lab::default()
        };
        let (_, call) = params
            .lab
            .calls()
            .into_iter()
            .find(|&(s, _)| s == source)
            .unwrap();
        assert_eq!(call, source.call(rays), "{source:?} {bends:?}");
        let reading = if rays || matches!(source, Source::Crystal | Source::FourteenRests) {
            "at its rests"
        } else if source == Source::SevenCombinations {
            "by α² and α − 4α²"
        } else {
            "by powers"
        };
        assert_eq!(call.label.rsplit_once(" · ").unwrap().1, reading);
        let mut scene = Scene::default();
        scene
            .build(&params)
            .unwrap_or_else(|e| panic!("{source:?} {bends:?}: {e:?}"));
        let named = format!("{}{}", call.path, call.dot);
        assert!(call.tooltip().starts_with(&named));
        assert!(
            scene.summary.contains(&format!("4 × {named} ")),
            "{}",
            scene.summary
        );
    }
}

/// Each law the Source list shows is the law its call deals, in the
/// list's one shape: the square, the first power and the constant in
/// the same columns on every line, each under its own sign. A line
/// dealt by powers writes the coefficients its call is handed. The
/// crystal's line and the one golden takes for a third share are the
/// laws those calls rest at.
#[test]
fn each_law_the_source_list_shows_is_the_law_its_call_deals() {
    const PAD: char = '\u{a0}';
    // A line's law by its columns, and whether it is a cubic.
    fn columns(call: Call) -> (Vec<char>, bool) {
        let law: Vec<char> = call.label.split_once(" · ").unwrap().0.chars().collect();
        let cubic = law[..2] == ['x', '³'];
        assert!(cubic || law[..6] == [PAD; 6], "{}", call.label);
        assert_eq!(law.len(), 17, "{}", call.label);
        assert_eq!((law[6], law[7], law[12]), ('x', '²', 'x'), "{}", call.label);
        (law, cubic)
    }
    // The coefficients a line writes below its leading term, lowest
    // first.
    fn written(call: Call) -> Vec<i64> {
        let (law, cubic) = columns(call);
        let term = |at: usize| {
            let size = i64::from(law[at + 2].to_digit(10).unwrap());
            match law[at] {
                '+' => size,
                '−' => -size,
                sign => panic!("{sign}"),
            }
        };
        let mut lower = vec![term(14), term(9)];
        lower.extend(cubic.then(|| term(3)));
        lower
    }
    // The monic law of those coefficients at `x`.
    fn law(call: Call, x: f64) -> f64 {
        (written(call).iter().rev()).fold(1.0, |sum, &c| sum * x + c as f64)
    }
    let solid = Lab {
        chart: Chart::Ball,
        bends: Bends::Stay,
        ..Lab::default()
    };
    let flat = Lab {
        chart: Chart::Disk,
        ..solid
    };
    let calls = solid.calls();
    let named = |source| *calls.iter().find(|p| p.0 == source).unwrap();
    let (_, crystal) = named(Source::Crystal);
    let seven = named(Source::Seven);
    let (_, plastic) = named(Source::Plastic);
    let (_, rays) = named(Source::Golden);
    let supergolden = named(Source::Supergolden);
    let supersilver = named(Source::Supersilver);
    let fourteen = named(Source::Fourteen);
    let (_, rests) = named(Source::FourteenRests);
    let (_, golden) = flat
        .calls()
        .into_iter()
        .find(|p| p.0 == Source::Golden)
        .unwrap();
    assert_eq!(written(crystal), [-1, -2, 1]);
    assert_eq!(written(rests), written(fourteen.1));
    for call in [
        plastic,
        golden,
        seven.1,
        supergolden.1,
        supersilver.1,
        fourteen.1,
    ] {
        assert_eq!(call.path, path!(cover::powers));
        let handed = format!("({:?})", written(call));
        assert!(call.dot.to_string().starts_with(&handed), "{handed}");
    }
    // The custom picker names methods. The coefficient field, unlike
    // the printed solver call, starts with the quadratic coefficient.
    let custom = Source::parse("cubic", "1 -2 -1").unwrap();
    let swapped = Source::parse("cubic", "-1 -2 1").unwrap();
    for (source, coefficients) in [(custom, [-1, -2, 1]), (swapped, [1, -2, -1])] {
        let call = source.call(false);
        assert_eq!(call.path, path!(cover::powers));
        assert_eq!(
            call.dot.to_string(),
            format!("({coefficients:?}), dot(i, n)")
        );
        assert_eq!(source.pair().unwrap(), cover::powers(coefficients).unwrap());
    }
    assert_ne!(custom.turns(1), swapped.turns(1));
    for (source, call) in [seven, supergolden, supersilver, fourteen] {
        let coefficients: [i64; 3] = written(call).try_into().unwrap();
        assert_eq!(source.pair(), cover::powers(coefficients));
        let rest = WHOLE / source.turns(1)[0] as f64;
        assert!(law(call, rest).abs() < 1e-12, "{source:?}");
    }
    // The line dealt by two turns of its own writes the law and the
    // turns its call is handed, and names those turns: longitude first.
    let (source, call) = named(Source::SevenCombinations);
    let coefficients: [i64; 3] = written(call).try_into().unwrap();
    assert_eq!(call.path, path!(cover::combinations));
    assert_eq!(
        call.dot.to_string(),
        format!("({coefficients:?}, {LEAST_CROWDED:?}), dot(i, n)")
    );
    assert_eq!(
        source.pair(),
        cover::combinations(coefficients, LEAST_CROWDED)
    );
    let alpha = seven.0.turns(1)[0] as f64 / WHOLE;
    let told = [alpha * alpha, (alpha - 4.0 * alpha * alpha).rem_euclid(1.0)];
    for (turn, told) in source.turns(1).into_iter().zip(told) {
        assert!((turn as f64 / WHOLE - told).abs() < 1e-12, "{told}");
    }
    let heptagon = morph::experimental::unified::UnifiedLaw::new(1.0, -2.0).unwrap();
    for x in [-2.0, -0.5, 0.0, 1.0, 3.0] {
        assert_eq!(law(crystal, x), heptagon.at(x), "{x}");
    }
    for (index, rest) in GOLDEN_RESTS.into_iter().enumerate() {
        assert!(law(rays, rest).abs() < 1e-12, "{rest}");
        assert_eq!(law(golden, rest).abs() < 1e-12, index < 2, "{rest}");
    }
    let [first, _]: [u64; 2] = turn::plastic(1).into();
    assert!(law(plastic, WHOLE / first as f64).abs() < 1e-12);
    assert!((WHOLE / turn::golden(1) as f64 - GOLDEN_RESTS[0]).abs() < 1e-12);
    assert_ne!(golden, rays);
}

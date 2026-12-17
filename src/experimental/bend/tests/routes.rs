/// The least crossing over every frame at `k/64` of a route and nine
/// shares a side, a [`PINCH_STEP`] in from either end: the fine search
/// [`Lean`]'s docs measure against.
fn finely(route: &Route, frame: impl Fn(f64) -> Option<Form>) -> f64 {
    let levels = [
        PINCH_STEP,
        0.125,
        0.25,
        0.375,
        0.5,
        0.625,
        0.75,
        0.875,
        1.0 - PINCH_STEP,
    ];
    let reads = route.reads();
    let mut least = f64::INFINITY;
    for k in 0..=64 {
        let form = frame(f64::from(k) / 64.0).unwrap().prepare().unwrap();
        for code in 0..levels.len().pow(reads as u32) {
            let shares = [0, 1, 2].map(|axis| {
                if axis < reads {
                    levels[code / levels.len().pow(axis as u32) % levels.len()]
                } else {
                    0.5
                }
            });
            least = least.min(form.lean(&shares).unwrap());
        }
    }
    least
}

/// [`Lean`]'s docs: on every route between two charts, both ways, the
/// search reads below, or within `10⁻⁷` of, the least of [`finely`],
/// and the legs run in turn read 1 to within `10⁻⁶`. Prints how long
/// the slowest pair of readings took.
#[test]
#[ignore = "a fine search of every route both ways; run in release"]
fn every_route_leans_no_further_than_a_fine_search_finds() {
    let mut slowest = std::time::Duration::ZERO;
    for from in Chart::ALL {
        for to in Chart::ALL {
            let route = from.route(to);
            let clock = std::time::Instant::now();
            let (turn, together) = (route.lean_in_turn(), route.lean_together());
            let took = clock.elapsed();
            slowest = slowest.max(took);
            let fine = [
                finely(&route, |p| route.in_turn(p)),
                finely(&route, |p| route.together(p)),
            ];
            std::println!(
                "{from:?} to {to:?} in {took:?}: short of 1 in turn {:.3e} (fine {:.3e}), together {:.3e} (fine {:.3e}) at {:.4} of the way, {:?}",
                1.0 - turn.crossing,
                1.0 - fine[0],
                1.0 - together.crossing,
                1.0 - fine[1],
                together.progress,
                together.shares
            );
            assert!(
                turn.crossing <= fine[0] + 1e-7 && together.crossing <= fine[1] + 1e-7,
                "{turn:?} {together:?} {fine:?}"
            );
            assert!(turn.crossing > 1.0 - 1e-6, "{from:?} to {to:?}");
        }
    }
    std::println!("the slowest pair of readings took {slowest:?}");
}

/// The least crossings together that are not 1, as
/// `docs/research/phase/cover-readings.md` tables them: each read alike
/// both ways, and every other route of two or more legs crosses
/// squarely. A route of one leg runs its bend, as in turn.
#[test]
#[ignore = "reads every route together both ways, a second in release"]
fn every_route_together_reads_its_table() {
    let leaning = [
        (Chart::Torus, Chart::Disk, 0.8649),
        (Chart::Torus, Chart::Bowl, 0.8649),
        (Chart::Torus, Chart::Sphere, 0.8649),
        (Chart::Torus, Chart::Ball, 0.8649),
        (Chart::Torus, Chart::Shadow, 0.8649),
        (Chart::Cylinder, Chart::Bowl, 0.9684),
        (Chart::Cylinder, Chart::Sphere, 0.9563),
        (Chart::Cylinder, Chart::Ball, 0.9563),
        (Chart::Cylinder, Chart::Shadow, 0.9563),
    ];
    let mut leans = 0;
    for from in Chart::ALL {
        for to in Chart::ALL {
            let route = from.route(to);
            let together = route.lean_together().crossing;
            let back = to.route(from).lean_together().crossing;
            assert!((back - together).abs() < 1e-7, "{from:?} to {to:?}");
            if route.legs().len() == 1 {
                assert_eq!(together, route.lean_in_turn().crossing);
                continue;
            }
            let table = leaning
                .iter()
                .find(|(a, b, _)| [*a, *b] == [from, to] || [*b, *a] == [from, to]);
            match table {
                Some((.., value)) => {
                    assert!(
                        (together - value).abs() < 1e-4,
                        "{from:?} to {to:?}: {together}"
                    );
                    leans += 1;
                }
                None => assert!(together > 1.0 - 1e-6, "{from:?} to {to:?}: {together}"),
            }
        }
    }
    assert_eq!(leans, 2 * leaning.len());
}

/// The measure a frame lays per unit of its shares at `shares`: the
/// Jacobian's determinant in three reads, its area in two.
fn laid_measure(form: &Prepared, shares: &[f64]) -> f64 {
    let [a, b, c] = form.jacobian(shares).unwrap();
    let across = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    if form.reads() == 3 {
        across[0] * c[0] + across[1] * c[1] + across[2] * c[2]
    } else {
        across[0].hypot(across[1]).hypot(across[2])
    }
}

/// Every motion of a route at `progress` of its way at once: the
/// straight path between the two charts' forms.
fn straight(from: Chart, to: Chart, progress: f64) -> Option<Form> {
    let (a, b) = (Form::of(from), Form::of(to));
    let mix = |x: f64, y: f64| (y - x).mul_add(progress, x);
    (0.0..=1.0).contains(&progress).then(|| Form {
        roll: mix(a.roll, b.roll),
        ring: mix(a.ring, b.ring),
        height: mix(a.height, b.height),
        fan: mix(a.fan, b.fan),
        cap: mix(a.cap, b.cap),
        slab: mix(a.slab, b.slab),
        fill: mix(a.fill, b.fill),
        shadow: mix(a.shadow, b.shadow),
    })
}

/// A route with no legs reads its chart. Every motion run at once from
/// the circle leans to 0.70 into the sphere and folds into the ball,
/// where the Jacobian's determinant changes sign; staggered, both
/// routes cross squarely, and the torus to the disk, the deepest
/// staggered lean, reads 0.865.
#[test]
fn a_route_reads_where_it_leans_most() {
    let still = Chart::Sphere.route(Chart::Sphere);
    assert!((still.lean_together().crossing - 1.0).abs() < 1e-6);
    let route = Chart::Circle.route(Chart::Sphere);
    assert!(route.lean_in_turn().crossing > 1.0 - 1e-6);
    assert!(route.lean_together().crossing > 1.0 - 1e-6);
    let lean = route.lean(|p| straight(Chart::Circle, Chart::Sphere, p));
    assert!((lean.crossing - 0.7003).abs() < 1e-4, "{lean:?}");
    assert!(
        (lean.progress - 0.170).abs() < 1e-3 && lean.shares[1] > 0.9999,
        "{lean:?}"
    );
    let route = Chart::Circle.route(Chart::Ball);
    assert!(route.lean_together().crossing > 1.0 - 1e-6);
    let lean = route.lean(|p| straight(Chart::Circle, Chart::Ball, p));
    assert!(lean.crossing < 1e-6, "{lean:?}");
    let form = straight(Chart::Circle, Chart::Ball, lean.progress)
        .unwrap()
        .prepare()
        .unwrap();
    let side = |third: f64| laid_measure(&form, &[lean.shares[0], lean.shares[1], third]);
    let third = lean.shares[2];
    assert!(side(third - 1e-3) * side(third + 1e-3) < 0.0, "{lean:?}");
    let lean = Chart::Torus.route(Chart::Disk).lean_together();
    assert!((lean.crossing - 0.8649).abs() < 1e-4, "{lean:?}");
    // Cylinder to disk: both bends locally preserve lengths on the flat
    // fan. Yet a roll can take two interior points a full turn apart to
    // the same point. Check contact, not just the local Jacobian.
    let f = 0.25;
    let k = PI * f;
    let second = 0.875;
    let radius = ((1.0 - f).powi(2) + 4.0 * k * second).sqrt();
    let across = (k / ((1.0 - f) * radius)).asin() / k;
    let gap = |form: Form| {
        let [a, b] = [-across, across].map(|s| form.place(&[(1.0 + s) / 2.0, second]).unwrap());
        (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
    };
    for (from, to, progress) in [
        (Chart::Cylinder, Chart::Disk, f),
        (Chart::Disk, Chart::Cylinder, 1.0 - f),
    ] {
        assert!(gap(straight(from, to, progress).unwrap()) < 1e-12);
        assert!(gap(from.route(to).together(progress).unwrap()) > 0.9);
    }
    // Near dimension 1 the sphere's projection moves no point along its
    // third share: the crossing reads 0 and the lean leaves the share
    // out.
    let form = Form::of(Chart::Sphere)
        .bent(Bend::Project, 1.0 / 32.0)
        .prepare()
        .unwrap();
    assert_eq!(form.crossing(&[0.375, 0.375, 0.875]), Some(0.0));
    assert!(form.lean(&[0.375, 0.375, 0.875]).unwrap() > 1.0 - 1e-6);
    let lean = Chart::Sphere.route(Chart::Shadow).lean_together();
    assert!(lean.crossing > 1.0 - 1e-6, "{lean:?}");
}

/// The 32,768 dots of the two-clock cover, or of the golden cover on a
/// frame of two reads, laid on the worst frame of the straight path
/// and of the staggered legs between the charts it folds. A dot is
/// crowded nearer a neighbour than 0.7 spacings: the spacing of dots
/// spread evenly over the frame's measure, folded layers counted again,
/// or its own, as [`Prepared::reach`] takes it. Folded, thousands
/// crowd; staggered, none. The circle's staggered routes cross squarely
/// throughout, within `10⁻⁶` of 1, so no frame of theirs is the worst:
/// they are read where they end, on the ball or the shadow itself,
/// whose axis and center crowd as they do on their own.
#[test]
#[ignore = "lays 32,768 dots on fourteen frames and searches their neighbours; run in release"]
fn staggered_legs_keep_dots_apart_where_the_straight_path_folds() {
    use crate::cover;
    let count = 32_768;
    let crowded = |form: Form| {
        let form = form.prepare().unwrap();
        let shares: Vec<[f64; 3]> = if form.reads() == 3 {
            cover::crystal(count).collect()
        } else {
            (0..count)
                .map(|dot| {
                    let [turn, order] = crate::cover::golden(dot, count);
                    [turn, order, 0.5]
                })
                .collect()
        };
        let reads = form.reads();
        let measures: Vec<f64> = shares
            .iter()
            .map(|s| laid_measure(&form, &s[..reads]).abs())
            .collect();
        let root = |x: f64| x.powf(1.0 / reads as f64);
        let spacing = root(measures.iter().sum::<f64>() / count as f64 / count as f64);
        // Cells four spacings wide find every neighbour within four.
        let laid = Laid {
            points: shares
                .iter()
                .map(|s| form.lay(&s[..reads]).unwrap().0)
                .collect(),
            spacing: 4.0 * spacing,
            rooms: Vec::new(),
            reaches: Vec::new(),
        };
        let gaps: Vec<f64> = laid.gaps(|_| true).iter().map(|gap| 4.0 * gap).collect();
        let own = |n: usize| root(measures[n] / count as f64) / spacing;
        let even = gaps.iter().filter(|&&gap| gap < 0.7).count();
        let mine = (0..gaps.len()).filter(|&n| gaps[n] < 0.7 * own(n)).count();
        assert!((0..gaps.len()).all(|n| 0.7 * own(n) < 4.0));
        [even, mine]
    };
    for (from, to, counts) in [
        (Chart::Circle, Chart::Ball, [[7_839, 3_722], [15, 15]]),
        (Chart::Circle, Chart::Shadow, [[15_320, 10_660], [33, 41]]),
        (Chart::Cylinder, Chart::Ball, [[11_916, 5_821], [0, 0]]),
        (Chart::Cylinder, Chart::Shadow, [[11_603, 6_846], [0, 0]]),
        (Chart::Torus, Chart::Ball, [[12_563, 2_624], [0, 0]]),
        (Chart::Torus, Chart::Shadow, [[13_671, 2_628], [0, 0]]),
        (Chart::Torus, Chart::Disk, [[8_111, 4_267], [0, 0]]),
    ] {
        let route = from.route(to);
        let folded = route.lean(|p| straight(from, to, p));
        let staggered = route.lean_together();
        assert!(folded.crossing < 1e-4 && staggered.crossing > 0.86);
        let worst = if staggered.crossing > 1.0 - 1e-6 {
            1.0
        } else {
            staggered.progress
        };
        let found = [
            crowded(straight(from, to, folded.progress).unwrap()),
            crowded(route.together(worst).unwrap()),
        ];
        assert_eq!(found, counts, "{from:?} to {to:?}");
    }
}

/// [`Route::together`] has no jump where its schedule turns. At each
/// end of every route and either side of every progress where a leg
/// starts or stops, a step of `10⁻⁹` moves no share more than `10⁻⁶`,
/// or a step a thousand times shorter moves it at least ten times
/// less: a cap closing onto the sphere moves as the root of its step,
/// 5·10⁻⁵ at `10⁻⁹`, on its own bend as on every route through it. A
/// jump would not shrink. The projection's center share is the one
/// exception, and only on its own bend: at every dimension above 1 it
/// lays the center.
#[test]
fn legs_run_together_never_jump_where_they_start_or_stop() {
    let near = |a: Form, b: Form, reads: usize, alone: bool| {
        let mut most = 0.0_f64;
        for a_share in SHARES {
            for b_share in SHARES {
                for c_share in SHARES {
                    let shares = [a_share, b_share, c_share];
                    let projected = alone && c_share == 0.0;
                    if let (Some(p), Some(q), false) = (
                        a.place(&shares[..reads]),
                        b.place(&shares[..reads]),
                        projected,
                    ) {
                        most = most.max(distance(p, q));
                    }
                }
            }
        }
        most
    };
    for from in Chart::ALL {
        for to in Chart::ALL {
            let route = from.route(to);
            let reads = route.reads();
            let alone = matches!(
                route.legs(),
                [Leg {
                    bend: Bend::Project,
                    ..
                }]
            );
            let ends = [(0.0, from), (1.0, to)].map(|(end, chart)| {
                assert_eq!(route.together(end), Some(Form::of(chart)));
                end
            });
            for turn in ends.into_iter().chain(route.turns()) {
                let [far, close] = [1e-9, 1e-12].map(|step| {
                    let [before, after] = [(turn - step).max(0.0), (turn + step).min(1.0)]
                        .map(|progress| route.together(progress).unwrap());
                    near(before, after, reads, alone)
                });
                assert!(
                    far < 1e-6 || close < far / 10.0,
                    "{from:?} to {to:?} at {turn}: {far} then {close}"
                );
            }
        }
    }
}

const FAN_CHARTS: [Chart; 6] = [
    Chart::Square,
    Chart::Disk,
    Chart::Bowl,
    Chart::Sphere,
    Chart::Cube,
    Chart::Ball,
];

fn inclusive_shares() -> impl Iterator<Item = [f64; 3]> {
    (0..125).map(|i| [i % 5, i / 5 % 5, i / 25].map(|j| f64::from(j) / 4.0))
}

#[test]
fn compatible_routes_leave_each_end_without_a_jump() {
    for from in FAN_CHARTS {
        for to in FAN_CHARTS.into_iter().filter(|&to| to != from) {
            let route = from.route(to);
            for p in [1e-3, 1e-6, 1e-9] {
                let frame = route.together(p).unwrap().prepare().unwrap();
                for shares in inclusive_shares() {
                    let gap = distance(frame.lay(&shares).unwrap().0, from.place(&shares).unwrap());
                    assert!(gap <= 2.5 * p.sqrt(), "{from:?} → {to:?} at {p}: {gap}");
                }
            }
        }
    }
}

#[test]
#[ignore = "dense replay: cargo test --release --features experimental --lib compatible_frames -- --ignored"]
fn compatible_frames_keep_every_share_without_a_pause() {
    for from in FAN_CHARTS {
        for to in FAN_CHARTS.into_iter().filter(|&to| to != from) {
            let route = from.route(to);
            let mut last = Form::of(from);
            for i in 1..=2000 {
                let form = route.together(f64::from(i) / 2000.0).unwrap();
                assert_ne!(form, last, "{from:?} → {to:?} paused at {i}");
                let frame = form.prepare().unwrap();
                for shares in inclusive_shares() {
                    let (p, stretch) = frame.lay(&shares).unwrap();
                    assert!(p.into_iter().all(f64::is_finite) && stretch == 1.0);
                }
                last = form;
            }
        }
    }
}

/// A route of one leg runs together as its bend, bit for bit.
#[test]
fn one_leg_runs_together_as_its_bend() {
    for bend in Bend::ALL {
        let [from, to] = bend.ends();
        let route = from.route(to);
        if route.legs().len() != 1 {
            continue;
        }
        for step in 0..=64 {
            let progress = f64::from(step) / 64.0;
            assert_eq!(
                route.together(progress),
                Some(Form::of(from).bent(bend, progress))
            );
        }
    }
}

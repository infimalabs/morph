use super::*;
use crate::scene::{Bends, Chart, Scene, View, tests::params};
use core::f64::consts::{FRAC_2_SQRT_PI, PI};

/// Around a ring of 4096 evenly spaced dots every centre counts alike:
/// 329 dots each way within a chord of half the radius, 81 within an
/// eighth.
#[test]
fn a_ring_of_dots_reads_the_ratio_of_its_two_counts() {
    let vertices: Vec<f32> = (0..4096)
        .flat_map(|i| {
            let (z, x) = (2.0 * PI * f64::from(i) / 4096.0).sin_cos();
            let mut dot = [0.0; STRIDE];
            (dot[0], dot[2]) = (x as f32, z as f32);
            dot
        })
        .collect();
    let read = (658.0_f64 / 162.0).ln() / 4_f64.ln();
    assert_eq!(dimension(&vertices, 0.5), (64, Some(read)));
    assert_eq!(dimension(&vertices[..STRIDE], 0.5), (1, None));
}

/// 65 dots two apart along a line, so every other one is a centre:
/// 33. Six are moved to where a strict length, the choice of centres
/// or a dot's own place changes a total. Counted by hand:
///
/// | Centre | Other dots nearer than ½ | Nearer than ⅛ |
/// |---|---|---|
/// | 0, at the origin | 1 at 1/16, 3 at ⅛, 7 at 0 | 1 and 7 |
/// | 2, at x = 4 | 4 at ¼ | |
/// | 4, ¼ beside 2 | 2 at ¼ | |
/// | 64, at x = 128 | 63 at ¼ | |
///
/// Dot 5 is exactly ½ from centre 0 and dot 3 exactly ⅛, so neither
/// counts at that length. Dot 7 lies on centre 0 and counts at both,
/// as centre 0 itself does not. Six over two reads log₄ 3. Every dot
/// as a centre would total 20 and 8, and the odd dots 14 and 6.
#[test]
fn uneven_dots_read_the_two_totals_counted_by_hand() {
    let drawn = |dots: &[[f32; 3]]| -> Vec<f32> {
        dots.iter()
            .flat_map(|place| {
                let mut dot = [0.0; STRIDE];
                dot[..3].copy_from_slice(place);
                dot
            })
            .collect()
    };
    let mut dots: Vec<[f32; 3]> = (0..65_u8).map(|i| [f32::from(2 * i), 0.0, 0.0]).collect();
    for (dot, x) in [(1, 0.0625), (3, 0.125), (5, 0.5), (7, 0.0)] {
        dots[dot][0] = x;
    }
    dots[4] = [4.0, 0.25, 0.0];
    dots[63] = [128.0, 0.0, 0.25];
    let read = 3_f64.ln() / 4_f64.ln();
    assert_eq!(dimension(&drawn(&dots), 0.5), (33, Some(read)));
    // Two dots exactly ⅛ apart see each other at the longer length
    // only.
    let pair = drawn(&[[0.0; 3], [0.125, 0.0, 0.0]]);
    assert_eq!(dimension(&pair, 0.5), (2, None));
}

/// Bounds on what two independent points of the infinite shells read
/// at the lengths ½ and ⅛: log₄ of the ratio of the two chances that
/// they lie that near.
///
/// Radii whose first digit differs are at least ½ apart and radii
/// whose first two digits differ at least ⅛, so only pairs inside one
/// of the two intervals, or one of the four, count; there no pair is
/// farther apart than the length. A shell of radius v holds the share
/// (s² − (u − v)²)/(4uv) of its directions within s of a point at
/// radius u, which over independent u and v in one interval averages
/// to (s²ρ² − 2μρ + 2)/4: μ is the mean radius, the interval's
/// midpoint, and ρ the mean of 1/radius. That falls as ρ rises.
///
/// ρ is bracketed over the intervals of width w = 4⁻¹⁰ that ten digits
/// leave. About a midpoint m, 1/(m + t) = 1/m − t/m² + t²/(m²(m + t)).
/// The middle term averages to zero because each interval's radii are
/// symmetric about m, and the last lies between 0 and w²/4 because
/// |t| ≤ w/2 and no radius is below 1. `ROUNDING` pads each ρ for the
/// binary64 sums, whose error here stays below 10⁻¹³.
fn two_shell_points_read() -> [f64; 2] {
    const DIGITS: i32 = 10;
    const ROUNDING: f64 = 1e-12;
    let width = 0.25_f64.powi(DIGITS);
    let middles: Vec<f64> = (0..1 << DIGITS)
        .map(|i| f64::from(i) / f64::from(1 << DIGITS))
        .map(|choice| bend::cantor([0.0, 0.0, choice]).unwrap().1 + width / 2.0)
        .collect();
    // The chance, between its bounds, that two points whose radii
    // share `digits` digits lie within `reach`.
    let within = |reach: f64, digits: u32| -> [f64; 2] {
        let run = middles.len() >> digits;
        let mut held = [0.0; 2];
        for radii in middles.chunks_exact(run) {
            let mean = f64::midpoint(radii[0], radii[run - 1]);
            let least = radii.iter().map(|m| 1.0 / m).sum::<f64>() / run as f64;
            let share = |rho: f64| (reach * reach * rho * rho - 2.0 * mean * rho + 2.0) / 4.0;
            held[0] += share(least + width * width / 4.0 + ROUNDING);
            held[1] += share(least - ROUNDING);
        }
        // Two radii fall in the same one of 2^digits intervals with
        // chance 4^-digits each.
        held.map(|sum| sum / f64::from(1_u32 << (2 * digits)))
    };
    let (far, near) = (within(0.5, 1), within(0.125, 2));
    [far[0] / near[1], far[1] / near[0]].map(|ratio| ratio.ln() / 4_f64.ln())
}

/// To four places the two bounds agree.
#[test]
fn two_points_of_the_shells_read_2_4961_at_a_half_and_an_eighth() {
    let [low, high] = two_shell_points_read();
    assert!(low < high, "{low} {high}");
    assert_eq!([low, high].map(|read| (read * 1e4).round()), [24961.0; 2]);
}

/// Replay: what [`dimension`] reads from the drawn shells, and from
/// the sphere and the ball at the same shares of their radius.
/// `cargo test --release -p morph-viz --lib
/// the_shells_the_sphere_and_the_ball_read_back -- --ignored --nocapture`
#[test]
#[ignore = "prints a table; judges nothing"]
fn the_shells_the_sphere_and_the_ball_read_back() {
    let mut p = params(View::Lab);
    p.lab.source = Source::Crystal;
    p.lab.transport = 0.0;
    for (name, chart, bends) in [
        ("shells", Chart::Ball, Bends::Cantor),
        ("sphere", Chart::Sphere, Bends::Stay),
        ("ball", Chart::Ball, Bends::Stay),
    ] {
        (p.lab.chart, p.lab.bends) = (chart, bends);
        for count in [3125, 100_000, 3_200_000] {
            p.count = count;
            let mut scene = Scene::default();
            scene.build(&p).unwrap();
            let outer = scene.bounds[3];
            let (_, read) = dimension(&scene.points, outer / 4.0);
            println!("{name}, {count} dots, outer radius {outer}: {read:.3?}");
        }
    }
    let [low, high] = two_shell_points_read();
    println!("two points of the shells themselves: {low:.9} to {high:.9}");
    let ball = |s: f64| s.powi(3) - 9.0 / 16.0 * s.powi(4) + s.powi(6) / 32.0;
    let read = (ball(0.25) / ball(0.0625)).ln() / 4_f64.ln();
    println!("a solid ball by its law of distances: {read:.4}");
}

/// Change the first centre, not the dots or the distance cuts.
#[test]
#[ignore = "compares all sampling phases on two pictures and four on a larger one"]
fn cantor_sampling_phase() {
    let estimate = |[_, far, near]: [usize; 3]| {
        (near > 0).then(|| (far as f64 / near as f64).ln() / 4_f64.ln())
    };
    let mut p = params(View::Lab);
    p.lab.source = Source::Crystal;
    p.lab.bends = Bends::Cantor;
    p.lab.transport = 0.0;
    p.lab.warp = 0.5;
    for count in [8192, 8193, 100_000] {
        p.count = count;
        let mut scene = Scene::default();
        scene.build(&p).unwrap();
        let (dots, _) = scene.points.as_chunks::<STRIDE>();
        assert_eq!(dots.len() as u64, count);
        let step = dots.len().div_ceil(CENTRES);
        let all = count != 100_000;
        let phases = if all { step } else { 4 };
        // Each bin holds centres, longer neighbours, shorter neighbours.
        let mut bins = vec![[0; 3]; phases];
        for k in 0..phases {
            for i in (k * step / phases..dots.len()).step_by(step) {
                bins[k][0] += 1;
                let a = &dots[i];
                // With all centres, visit each pair once and credit both
                // ends. Otherwise visit just the sampled rows in full.
                let start = if all { i + 1 } else { 0 };
                for (j, b) in dots.iter().enumerate().skip(start) {
                    let (x, y, z) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
                    let d = x * x + y * y + z * z;
                    if i != j && d < 0.25 {
                        let near = usize::from(d < 1.0 / 64.0);
                        bins[k][1] += 1;
                        bins[k][2] += near;
                        if all {
                            bins[j % step][1] += 1;
                            bins[j % step][2] += near;
                        }
                    }
                }
            }
        }
        let live = dimension(&scene.points, 0.5);
        assert_eq!((bins[0][0], estimate(bins[0])), live);
        let reads = bins.iter().copied().filter_map(estimate);
        let missing = phases - reads.clone().count();
        let low = reads.clone().reduce(f64::min);
        let high = reads.reduce(f64::max);
        println!(
            "{count} dots, step {step}, live {live:.6?}, {phases} phases: {low:.6?} to {high:.6?}, {missing} missing"
        );
        if all {
            let pooled = bins
                .iter()
                .fold([0; 3], |sum, bin| core::array::from_fn(|i| sum[i] + bin[i]));
            assert_eq!(pooled[0], dots.len());
            println!("all centres {pooled:?}: {:.6?}", estimate(pooled));
        } else {
            for (k, bin) in bins.into_iter().enumerate() {
                let offset = k * step / phases;
                println!("sampled offset {offset}: {bin:?} {:.6?}", estimate(bin));
            }
        }
    }
}

/// Compare the binary64 ball with the centres used for the Lab's colors.
/// Find the nearest site independently only where a mark changes.
#[test]
#[ignore = "measures the effect of drawing precision at 100,000 dots"]
fn crowding_before_and_after_drawing() {
    let mut p = params(View::Lab);
    p.count = 100_000;
    p.lab.source = Source::Seven;
    p.lab.chart = Chart::Ball;
    p.lab.bends = Bends::Stay;
    p.lab.paint = super::super::Paint::Crowded;
    p.lab.transport = 0.0;
    let mut scene = Scene::default();
    scene.build(&p).unwrap();

    let chart = bend::Chart::Ball;
    let (Centres::Ball(drawn), spacing) =
        super::centres(chart, false, scene.points.chunks_exact(STRIDE)).unwrap()
    else {
        unreachable!()
    };
    let [x, center, z] = chart.place(&[0., 0.5, 1.]).unwrap();
    let radius = x.hypot(z);
    let powers = Source::Seven.pair().unwrap();
    let sites: Vec<_> = (0..p.count)
        .zip(scene.points.chunks_exact(STRIDE))
        .map(|(i, dot)| {
            let at = chart.place(&powers.dot(i, p.count)).unwrap();
            assert_eq!(at.map(|v| v as f32), dot[..3], "dot {i}");
            [at[0] / radius, (at[1] - center) / radius, at[2] / radius]
        })
        .collect();
    let marks = fill::crowded(&sites, CROWDED * spacing);
    let drawn_marks = scene
        .points
        .chunks_exact(STRIDE)
        .map(|dot| dot[3..] == super::super::CROWDING[1]);
    let nearest = |points: &[[f64; 3]], i: usize| {
        let (squared, j) = (0..points.len())
            .filter(|&j| j != i)
            .map(|j| {
                let d2: f64 = (0..3).map(|k| (points[i][k] - points[j][k]).powi(2)).sum();
                (d2, j)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap();
        (j, squared.sqrt() / spacing)
    };
    let mut colored = 0;
    for (i, (&before, after)) in marks.iter().zip(drawn_marks).enumerate() {
        colored += usize::from(after);
        if before != after {
            let (j, a) = nearest(&sites, i);
            let (k, b) = nearest(&drawn, i);
            assert_eq!((a < CROWDED, b < CROWDED), (before, after));
            println!("dot {i}: before {j} at {a:.10}, drawn {k} at {b:.10}");
            let (l, c) = nearest(&drawn, j);
            println!("drawn neighbour of {j}: {l} at {c:.10}");
        }
    }
    let before = marks.iter().filter(|&&marked| marked).count();
    println!("crowded: before {before}, drawn {colored}");
}

/// Replay: each source's closest pair and largest hole, in spacings, on
/// the still ball, the still disk and the still sphere; a dash where
/// the Lab reads none.
/// `cargo test --release -p morph-viz --lib
/// each_source_prints_its_closest_pair_and_largest_hole -- --ignored
/// --nocapture`
#[test]
#[ignore = "prints a table; judges nothing"]
fn each_source_prints_its_closest_pair_and_largest_hole() {
    print_spacing(&[Chart::Ball, Chart::Disk, Chart::Sphere], &Source::ALL);
}

#[test]
#[ignore = "compares fixed places with golden on the still disk"]
fn plastic_disk_beside_golden() {
    print_spacing(&[Chart::Disk], &[Source::PlasticDisk, Source::Golden]);
}

fn print_spacing(charts: &[Chart], sources: &[Source]) {
    let mut p = params(View::Lab);
    p.lab.bends = Bends::Stay;
    p.lab.transport = 0.0;
    for &chart in charts {
        p.lab.chart = chart;
        println!("{chart:?}: dots, then closest pair / largest hole for");
        println!("{sources:?}");
        for count in [1024, 4096, 16384, 65536, 262_144] {
            p.count = count;
            let row: Vec<_> = sources
                .iter()
                .map(|&source| {
                    if source == Source::PlasticDisk && chart != source.chart() {
                        return "-".to_owned();
                    }
                    p.lab.source = source;
                    let mut scene = Scene::default();
                    scene.build(&p).unwrap();
                    scene
                        .measure_spacing()
                        .map_or("-".to_owned(), |[pair, hole]| {
                            format!("{pair:.3}/{hole:.3}")
                        })
                })
                .collect();
            println!("{count: >7} {}", row.join("  "));
        }
    }
}

/// The pairs of `dots` whose distance is the closest pair's `least`.
fn attaining<const D: usize>(dots: &[[f64; D]], least: f64) -> Vec<(usize, usize)> {
    let mut order: Vec<usize> = (0..dots.len()).collect();
    order.sort_by(|&a, &b| dots[a][0].total_cmp(&dots[b][0]));
    // Same sum of squares as closest_pair on these unit-scale sites.
    // Prune by the first squared term, not by a padded tie distance.
    let mut pairs = Vec::new();
    for (at, &a) in order.iter().enumerate() {
        for &b in &order[at + 1..] {
            if (dots[b][0] - dots[a][0]).powi(2).sqrt() > least {
                break;
            }
            let apart = (0..D)
                .map(|k| (dots[a][k] - dots[b][k]).powi(2))
                .sum::<f64>();
            if apart.sqrt() == least {
                pairs.push((a.min(b), a.max(b)));
            }
        }
    }
    pairs.sort_unstable();
    pairs
}

/// Compare a chord in spacings to its polar form. Here r,s are
/// the two radii in spacings. Budget binary64 rounding in units of
/// ε(r+s), assuming elementary functions within one ulp:
/// each turn loses at most ε/2, and forming the angle with 2π
/// costs at most another ε of a turn, under 10ε radians in all.
/// Allow 16 for angle and trig on each side of the comparison
/// (32 in all). In either form fewer than eight rounded operations
/// form a coordinate or chord component from the radii, then fewer
/// than eight take the norm and scale it. Budget eight per stage
/// per side, another 32. This is not a libm guarantee.
fn chord_allowance(r: f64, s: f64) -> f64 {
    64.0 * f64::EPSILON * (r + s)
}

/// Compare one turn of each law using the same radial share as golden.
/// `cargo test --release -p morph-viz --lib one_turn_and_order_on_the_disk -- --ignored --nocapture`
#[test]
#[ignore = "measures closest pairs through 262,144 sites per disk"]
fn one_turn_and_order_on_the_disk() {
    use morph::cover;

    for source in [
        Source::Golden,
        Source::Plastic,
        Source::Supergolden,
        Source::Supersilver,
    ] {
        let clock = source.pair();
        for axis in 0..source.width() {
            let shares = |i, n| match clock {
                Some(clock) => {
                    let dot = clock.dot(i, n);
                    [dot[axis], dot[2]]
                }
                None => cover::golden(i, n),
            };
            for count in [1024, 4096, 16_384, 65_536, 262_144] {
                let dots: Vec<_> = (0..count)
                    .map(|i| {
                        let [x, _, z] = bend::Chart::Disk.place(&shares(i, count)).unwrap();
                        [x / FRAC_2_SQRT_PI, z / FRAC_2_SQRT_PI]
                    })
                    .collect();
                let least = fill::closest_pair(&dots);
                let pairs = attaining(&dots, least);
                let spacing = (PI / count as f64).sqrt();
                println!(
                    "{source:?} turn {} at {count}: {:.8} {pairs:?}",
                    axis + 1,
                    least / spacing
                );
                assert_eq!(pairs.len(), 1, "expected a unique measured pair");
                let (i, j) = pairs[0];
                let (a, b) = (i as f64 + 0.5, j as f64 + 0.5);
                let theta = shares((j - i) as u64, count)[0];
                // Avoid subtracting almost equal squared lengths.
                let [r, s] = [a, b].map(|slot| (slot / PI).sqrt());
                let chord = (s - r).hypot(2.0 * (r * s).sqrt() * (PI * theta).sin());
                assert!((chord - least / spacing).abs() <= chord_allowance(r, s));
            }
        }
    }
}

/// The drawn centres of a still disk or ball in the unit chart, and one
/// spacing there.
fn centres(scene: &Scene, chart: Chart, count: u64) -> (Vec<[f64; 3]>, f64) {
    let vertices = scene.points.chunks_exact(STRIDE);
    if chart == Chart::Disk {
        let dots = vertices
            .map(|v| {
                [
                    f64::from(v[0]) / FRAC_2_SQRT_PI,
                    f64::from(v[2]) / FRAC_2_SQRT_PI,
                    0.0,
                ]
            })
            .collect();
        (dots, (PI / count as f64).sqrt())
    } else {
        let radius = FRAC_2_SQRT_PI / 2.0;
        let dots = vertices
            .map(|v| [0, 1, 2].map(|k| f64::from(v[k]) / radius - f64::from(u8::from(k == 1))))
            .collect();
        (dots, (4.0 * PI / (3.0 * count as f64)).cbrt())
    }
}

/// The discriminant of a monic law of degree two or three, from its
/// coefficients below the leading one, lowest first; `None` for none.
fn discriminant(law: &[i64]) -> Option<i128> {
    match *law {
        [c, b] => Some(i128::from(b).pow(2) - 4 * i128::from(c)),
        [c, b, a] => morph::cubic::discriminant([c, b, a]),
        _ => None,
    }
}

/// Replay: for covers that keep their closest pair and covers that lose
/// it, the dots that attain it at each count, and the first count's pair
/// read again at every later count. A cover dealt by index, with its
/// order as the radial share, is the first `n` of one endless pattern
/// shrunk by `n^(−1/D)`, so a pair's distance in spacings does not
/// depend on the count.
/// `cargo test --release -p morph-viz --lib
/// each_kept_closest_pair_is_one_pair_of_dots -- --ignored --nocapture`
#[test]
#[ignore = "prints which dots attain the closest pair; judges the golden pair's closed form"]
fn each_kept_closest_pair_is_one_pair_of_dots() {
    let mut p = params(View::Lab);
    p.lab.bends = Bends::Stay;
    p.lab.transport = 0.0;
    // Each law's coefficients below its leading one, lowest first.
    for (chart, source, law) in [
        (Chart::Disk, Source::Golden, &[-1, -1][..]),
        (Chart::Ball, Source::Plastic, &[-1, -1, 0]),
        (Chart::Ball, Source::Supergolden, &[-1, 0, -1]),
        (Chart::Ball, Source::Supersilver, &[-1, 0, -2]),
        (Chart::Ball, Source::Crystal, &[-1, -2, 1]),
    ] {
        p.lab.chart = chart;
        p.lab.source = source;
        println!(
            "{source:?} on the {chart:?}, law {law:?}, discriminant {:?}: count, closest \
                 in spacings, the pairs attaining it, then the first count's pair read again",
            discriminant(law)
        );
        let mut first: Option<(usize, usize)> = None;
        for count in [1024, 4096, 16384, 65536, 262_144] {
            p.count = count;
            let mut scene = Scene::default();
            scene.build(&p).unwrap();
            let (dots, spacing) = centres(&scene, chart, count);
            let least = fill::closest_pair(&dots);
            let pairs = attaining(&dots, least);
            let (i, j) = *first.get_or_insert(pairs[0]);
            let again = (0..3)
                .map(|k| (dots[i][k] - dots[j][k]).powi(2))
                .sum::<f64>();
            // A difference's two turns, each to its nearest whole turn,
            // and where the pair sits: radius, and height over radius.
            let named: Vec<_> = pairs
                .iter()
                .map(|&(a, b)| {
                    let turns = source
                        .turns((b - a) as u64)
                        .map(|t| t as i64 as f64 / 2f64.powi(64));
                    let radius = dots[a].iter().map(|x| x * x).sum::<f64>().sqrt();
                    format!(
                        "({a}, {b}) by {}, turns off {:+.4} {:+.4}, radius {radius:.3}, \
                             height {:+.3}",
                        b - a,
                        turns[0],
                        turns[1],
                        dots[a][1] / radius
                    )
                })
                .collect();
            println!(
                "{count: >7}: {:.4} at {}; ({i}, {j}) reads {:.4}",
                least / spacing,
                named.join(", "),
                again.sqrt() / spacing
            );
        }
    }
    // Golden's dots 0 and 3, from the library in binary64: radii
    // √(½/n) and √(3½/n), three golden turns apart.
    let powers = morph::cover::powers([-1, -1]).unwrap();
    let turn = powers.dot(3, 1)[0] - powers.dot(0, 1)[0];
    let closed = ((4.0 - 7.0_f64.sqrt() * (2.0 * PI * turn).cos()) / PI).sqrt();
    for count in [1024_u64, 262_144] {
        let [a, b] = [0, 3].map(|i| {
            bend::Chart::Disk
                .place(&powers.dot(i, count))
                .unwrap()
                .map(|x| x / FRAC_2_SQRT_PI)
        });
        let apart = (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt();
        let spacing = (PI / count as f64).sqrt();
        assert!(
            (apart / spacing - closed).abs()
                <= chord_allowance((0.5 / PI).sqrt(), (3.5 / PI).sqrt()),
            "{count}: {} vs {closed}",
            apart / spacing
        );
    }
    println!("golden's dots 0 and 3 in closed form: {closed:.6}");
}

/// Place the deal named by the source, not the vertices the Lab drew.
fn library_places(source: Source, chart: bend::Chart, count: u64, mut take: impl FnMut([f64; 3])) {
    use super::super::{Dot, GOLDEN_RESTS, plastic_disk};
    use morph::cover;

    let mut place = |shares: &[f64]| take(chart.place(shares).unwrap());
    match source {
        Source::Golden if chart == bend::Chart::Ball => {
            for dot in cover::rests(GOLDEN_RESTS, count).unwrap() {
                place(&dot);
            }
        }
        Source::Golden => (0..count).for_each(|i| place(&cover::golden(i, count))),
        Source::Plastic => (0..count).for_each(|i| place(&cover::plastic(i, count))),
        Source::Crystal => cover::crystal(count).for_each(|dot| place(&dot)),
        Source::Volume(rule) => (0..count).for_each(|i| place(&rule.dot(i, count))),
        Source::PlasticDisk => {
            // Already in the unit disk; the chart faces down the z axis.
            for dot in plastic_disk(count.try_into().unwrap()).unwrap() {
                let [x, y] = dot.place;
                take([x * FRAC_2_SQRT_PI, 0.0, -y * FRAC_2_SQRT_PI]);
            }
        }
        _ => {
            let deal = match source.call(false).dot {
                Dot::Powers(law) => cover::powers(law).unwrap(),
                Dot::Combinations(law, turns) => cover::combinations(law, turns).unwrap(),
                Dot::Rests(law) => {
                    let rests = cover::real_rests(law).unwrap();
                    for dot in cover::rests(rests, count).unwrap() {
                        place(&dot);
                    }
                    return;
                }
                Dot::Named(_) | Dot::Steps(_) => unreachable!(),
            };
            (0..count).for_each(|i| place(&deal.dot(i, count)));
        }
    }
}

/// Below 2 a single rounds by at most 2⁻²⁴ per coordinate. The disk
/// has radius 2/√π in x,z; the sphere and ball have radius 1/√π about
/// a centre that far up. At least one disk coordinate and both x,z
/// on the other two charts are below 1 in magnitude, so using the
/// full half-step on every axis leaves room for binary64 placement.
fn sites<const D: usize>(
    scene: &Scene,
    source: Source,
    chart: bend::Chart,
    count: u64,
    axes: [usize; D],
    radius: f64,
) -> (Vec<[f64; D]>, f64) {
    let movement = (D as f64).sqrt() * f64::from(f32::EPSILON) / 2.0;
    let mut vertices = scene.points.chunks_exact(STRIDE);
    assert_eq!(vertices.len() as u64, count);
    let mut dots = Vec::with_capacity(vertices.len());
    library_places(source, chart, count, |at| {
        let dot = vertices.next().unwrap();
        let moved = (0..3)
            .map(|k| (f64::from(dot[k]) - at[k]).powi(2))
            .sum::<f64>();
        assert!(moved <= movement * movement, "{source:?} {chart:?} {at:?}");
        dots.push(axes.map(|k| at[k] / radius - f64::from(u8::from(k == 1))));
    });
    assert_eq!(vertices.len(), 0);
    (dots, movement / radius)
}

/// A pair can move by twice a centre's move. A hole is the maximum
/// over the fixed region of the distance to the nearest site. Each
/// distance, hence both extrema, moves by at most one site's move.
/// Disk and ball readers take the sites as given, even just outside;
/// on the sphere the reader projects back to the nearest direction,
/// adding at most another centre's move. These are geometric bounds,
/// not error bounds for the readers' binary64 arithmetic. As in the
/// cylinder checks (fill/tests/cylinder.rs), no such bound is assumed;
/// here we test against the drawing allowance alone.
#[test]
fn read_the_drawn_centres_in_the_closed_chart() {
    let mut p = params(View::Lab);
    let mut scene = Scene::default();
    p.lab.bends = Bends::Stay;
    p.lab.transport = 0.0;
    for source in Source::ALL {
        p.lab.source = source;
        p.count = match source {
            Source::Golden | Source::Plastic | Source::Crystal => 1024,
            _ => 128,
        };
        let count = p.count;
        let n = count as f64;
        for chart in [Chart::Disk, Chart::Sphere, Chart::Ball] {
            if source == Source::PlasticDisk && chart != Chart::Disk {
                continue;
            }
            p.lab.chart = chart;
            scene.build(&p).unwrap();
            if chart == Chart::Disk && source == Source::Plastic {
                assert!(
                    scene
                        .summary
                        .contains("angle: first turn · area: second turn")
                );
            }
            let own = super::super::routed(chart);
            let (pair, radii, spacing, movement) = if chart == Chart::Disk {
                let (dots, movement) = sites(&scene, source, own, count, [0, 2], FRAC_2_SQRT_PI);
                (
                    fill::closest_pair(&dots),
                    fill::radii(&dots).unwrap(),
                    (PI / n).sqrt(),
                    movement,
                )
            } else {
                let radius = FRAC_2_SQRT_PI / 2.0;
                let (dots, movement) = sites(&scene, source, own, count, [0, 1, 2], radius);
                let (radii, spacing) = if chart == Chart::Sphere {
                    (fill::sphere_radii(&dots), (4.0 * PI / n).sqrt())
                } else {
                    (fill::ball_radii(&dots), (4.0 * PI / (3.0 * n)).cbrt())
                };
                (fill::closest_pair(&dots), radii.unwrap(), spacing, movement)
            };
            let [read_pair, read_hole] = scene.measure_spacing().unwrap();
            let hole = radii.into_iter().fold(0.0, f64::max);
            let site = if chart == Chart::Sphere {
                2.0 * movement
            } else {
                movement
            };
            assert!(
                (read_pair * spacing - pair).abs() <= 2.0 * movement,
                "{source:?} {chart:?}: pair {read_pair} vs {}",
                pair / spacing
            );
            assert!(
                (read_hole * spacing - hole).abs() <= site,
                "{source:?} {chart:?}: hole {read_hole} vs {}",
                hole / spacing
            );
            assert_eq!(
                scene.spacing.as_ref().unwrap().to_string(),
                format!("closest pair {read_pair: >5.3} · largest hole {read_hole: >8.3} spacings")
            );
        }
    }
    p.lab.source = Source::Crystal;
    p.lab.chart = Chart::Ball;
    p.count = 1024;
    // Between the ball and the sphere the dots rest on neither;
    // arrived, they rest on the sphere and read as dots dealt there.
    p.lab.bends = Bends::Together(Chart::Sphere);
    p.lab.share = 0.5;
    scene.build(&p).unwrap();
    assert_eq!(scene.measure_spacing(), None);
    p.lab.share = 1.0;
    scene.build(&p).unwrap();
    let arrived = scene.measure_spacing();
    assert!(arrived.is_some());
    (p.lab.chart, p.lab.bends) = (Chart::Sphere, Bends::Stay);
    scene.build(&p).unwrap();
    assert_eq!(arrived, scene.measure_spacing());
    // The torus and the bowl read neither distance.
    for chart in [Chart::Torus, Chart::Bowl] {
        p.lab.chart = chart;
        scene.build(&p).unwrap();
        assert_eq!(scene.measure_spacing(), None, "{chart:?}");
    }
}

#[test]
fn changing_the_golden_deal_at_the_disk_invalidates_its_spacing() {
    let mut p = params(View::Lab);
    p.lab.chart = Chart::Disk;
    p.lab.source = Source::Golden;
    p.lab.share = 0.;
    p.lab.bends = Bends::Stay;
    p.count = 128;
    let mut scene = Scene::default();
    scene.build(&p).unwrap();
    let by_powers = scene.measure_spacing().unwrap();
    assert!(by_powers[0] > 0.0);
    assert_eq!(scene.points.len(), 128 * STRIDE);
    assert!(scene.summary.contains("angle: turn · area: order"));

    p.lab.bends = Bends::Together(Chart::Ball);
    scene.build(&p).unwrap();
    let by_rests = scene.measure_spacing().unwrap();
    assert!(scene.summary.contains("angle: turn · area: height"));
    let mut fresh = Scene::default();
    fresh.build(&p).unwrap();
    assert_eq!(Some(by_rests), fresh.measure_spacing());
    assert_ne!(by_powers, by_rests);

    // Returning from the ball still deals golden on rays at the disk.
    p.lab.chart = Chart::Ball;
    p.lab.bends = Bends::Together(Chart::Disk);
    p.lab.share = 1.;
    scene.build(&p).unwrap();
    assert!(scene.summary.contains("angle: turn · area: height"));
    assert_eq!(scene.measure_spacing(), Some(by_rests));
    assert_eq!(by_rests[0], 0.0);
}

/// docs/research/phase/ball-bands.md: the ninth ray enters between
/// 151 and 152 dots. A partial last group starts on the same ray.
#[test]
fn golden_rays_on_return_to_the_disk() {
    let mut p = params(View::Lab);
    p.lab.source = Source::Golden;
    p.lab.chart = Chart::Ball;
    p.lab.bends = Bends::Together(Chart::Disk);
    p.lab.share = 1.;
    let mut scene = Scene::default();
    for count in 128_u64..=152 {
        let rays = if count < 152 { 8 } else { 9 };
        // j√5 + 1/2 < √(n√5), squared twice for 0 ≤ j < n.
        let inside = |j: u64| (20 * j * j + 1).pow(2) < 80 * (count - j).pow(2);
        assert!(inside(rays - 1) && !inside(rays));
        p.count = count;
        scene.build(&p).unwrap();
        let sites = |i: usize| &scene.points[i * STRIDE..][..3];
        assert_eq!(scene.points.len(), count as usize * STRIDE);

        // Compare the first two shares before drawing and the drawn
        // centres without their colors. Only the order keeps advancing.
        let deal = morph::cover::rests(super::super::GOLDEN_RESTS, count).unwrap();
        let mut first = [[0.0; 3]; 9];
        let mut sizes = [0; 9];
        let mut previous = [None; 9];
        for (i, dot) in deal.enumerate() {
            let k = i % rays as usize;
            if i == k {
                for (j, other) in first[..k].iter().enumerate() {
                    assert_ne!(dot[..2], other[..2]);
                    assert_ne!(sites(i), sites(j));
                }
                first[k] = dot;
            } else {
                assert_eq!(dot[..2], first[k][..2]);
                assert!(dot[2] > first[k][2]);
                assert_eq!(sites(i), sites(k));
            }

            // Group by drawn centre alone. The fixed label must increase
            // within each group even when the number of rays changes.
            let group = (0..rays as usize).find(|&j| sites(j) == sites(i)).unwrap();
            assert_eq!(sizes[group], i / rays as usize);
            if let Some(j) = previous[group] {
                assert!(j / 8 < i / 8);
            }
            if count == 152 && i == 17 {
                // Arrival 8's former local rank 1 now selects 17.
                assert_eq!(previous[group], Some(8));
                assert_eq!(sizes[group], 1);
            }
            previous[group] = Some(i);
            sizes[group] += 1;
        }
        let largest = sizes.into_iter().max().unwrap();
        assert_eq!(largest, count.div_ceil(rays) as usize);
        assert_eq!(largest <= 16, count == 128);
    }
}

#[test]
fn packing_the_drawn_sites_keeps_both_distances() {
    for chart in [
        Chart::Disk,
        Chart::Sphere,
        Chart::Ball,
        Chart::Square,
        Chart::Cylinder,
    ] {
        let mut p = params(View::Lab);
        p.lab.source = Source::Plastic;
        p.lab.chart = chart;
        p.lab.bends = Bends::Straight(Chart::Line);
        p.count = 1000;
        let mut scene = Scene::default();
        scene.build(&p).unwrap();
        let xyz: Vec<_> = scene
            .points
            .chunks_exact(STRIDE)
            .flat_map(|p| p[..3].iter().copied())
            .collect();
        let mut pair = None;
        let placement = &scene.spacing.as_ref().unwrap().placement;
        let result = packed(placement.chart, placement.aligned, &xyz, |d| pair = Some(d));
        let expected = scene.measure_spacing().unwrap();
        assert_eq!(pair, Some(expected[0]));
        assert_eq!(result, Some(expected));
        // The placement is rigid. In particular the worker must not
        // read a disk edge-on or offset the axis of a cylinder.
        p.lab.bends = Bends::Stay;
        scene.build(&p).unwrap();
        let canonical = scene.measure_spacing().unwrap();
        for (a, b) in expected.into_iter().zip(canonical) {
            assert!((a - b).abs() < 1e-4, "{chart:?}: {a} vs {b}");
        }
    }
}

#[test]
fn crowded_on_arrival_at_the_square_keeps_the_three_coordinate_marks() {
    let mut p = params(View::Lab);
    p.count = 4096;
    p.lab.source = Source::Plastic;
    p.lab.chart = Chart::Cylinder;
    p.lab.paint = super::super::Paint::Crowded;
    p.lab.share = 1.0;
    p.lab.warp = 0.8;
    p.steps = crate::scene::parse_steps("2 2f");
    p.lab.transport = 0.6;
    let mut scene = Scene::default();
    for bends in [
        Bends::Straight(Chart::Square),
        Bends::Together(Chart::Square),
    ] {
        p.lab.bends = bends;
        scene.build(&p).unwrap();
        let dots = scene.points.chunks_exact(STRIDE);
        let drawn: Vec<_> = dots
            .clone()
            .map(|p| [p[0], p[1], p[2]].map(f64::from))
            .collect();
        assert!(drawn.iter().all(|p| p[1] == 0.0));
        let marks = fill::crowded(&drawn, 0.75 * (4.0 / p.count as f64).sqrt());
        assert!(marks.contains(&true) && marks.contains(&false));
        for (dot, mark) in dots.zip(marks) {
            assert_eq!(dot[3..], super::super::CROWDING[usize::from(mark)]);
        }
    }
}

fn plastic_marks(chart: Chart, count: u64) -> Vec<bool> {
    let mut original = Vec::with_capacity(count as usize);
    library_places(Source::Plastic, super::super::routed(chart), count, |at| {
        original.push(at);
    });
    fill::crowded(&original, 0.75 * (4.0 / count as f64).sqrt())
}

#[test]
#[ignore = "replay; compares paint by index up to the Lab limit, without measuring holes"]
fn the_seam_in_the_labs_crowded_paint() {
    let mut p = params(View::Lab);
    (p.lab.source, p.lab.bends) = (Source::Plastic, Bends::Stay);
    p.lab.paint = super::super::Paint::Crowded;
    p.lab.transport = 0.0;
    for (count, gain) in [(100_000, 58), (4_194_304, 2)] {
        p.count = count;
        let [square, cylinder] = [Chart::Square, Chart::Cylinder].map(|chart| {
            let marks = plastic_marks(chart, count);
            p.lab.chart = chart;
            let mut scene = Scene::default();
            scene.build(&p).unwrap();
            let dots = scene.points.chunks_exact(STRIDE);
            assert_eq!(marks.len(), dots.len());
            for (i, (dot, &mark)) in dots.zip(&marks).enumerate() {
                assert_eq!(
                    dot[3..],
                    super::super::CROWDING[usize::from(mark)],
                    "{chart:?} {count} dot {i}"
                );
            }
            marks
        });
        let mut added = 0;
        for (i, (&before, &after)) in square.iter().zip(&cylinder).enumerate() {
            assert!(!before || after, "{count} lost dot {i}");
            if !before && after {
                added += 1;
                println!("{count} gained dot {i}");
            }
        }
        assert_eq!(added, gain);
    }
}

/// Plastic by powers on the resting square and cylinder at `count`
/// dots. Both figures are the library's on the drawn dots, with each
/// chart written out: the square is 2 by 2 about the origin, the
/// cylinder 2 round and 2 high, standing on the origin. To four
/// places they are `pairs` and `holes`, the square's then the
/// cylinder's.
fn flat_charts_read(count: u64, pairs: [f64; 2], holes: [f64; 2]) {
    let mut p = params(View::Lab);
    (p.lab.source, p.lab.bends) = (Source::Plastic, Bends::Stay);
    p.lab.paint = super::super::Paint::Crowded;
    p.lab.transport = 0.0;
    p.count = count;
    let spacing = (4.0 / count as f64).sqrt();
    let mut scene = Scene::default();
    for (chart, pair, hole, tail) in [
        (Chart::Square, pairs[0], holes[0], ""),
        (
            Chart::Cylinder,
            pairs[1],
            holes[1],
            " · pair by chord, hole along the surface",
        ),
    ] {
        p.lab.chart = chart;
        scene.build(&p).unwrap();
        let drawn: Vec<[f64; 3]> = (scene.points.chunks_exact(STRIDE))
            .map(|v| [v[0], v[1], v[2]].map(f64::from))
            .collect();
        let marks = fill::crowded(&drawn, 0.75 * spacing);
        for (dot, &mark) in scene.points.chunks_exact(STRIDE).zip(&marks) {
            assert_eq!(dot[3..], super::super::CROWDING[usize::from(mark)]);
        }
        let marked = marks.iter().filter(|&&mark| mark).count();
        let metric = if chart == Chart::Cylinder {
            " by chord"
        } else {
            ""
        };
        assert!(scene.summary.contains(&format!(
            "{marked} of {count} dots have another nearer than 0.75 spacings{metric}"
        )));
        println!("{chart:?} {count}: {marked} crowded");
        if count == 100_000 {
            // Equal totals could hide one mark lost and another gained.
            assert!(plastic_marks(chart, count) == marks, "{chart:?}");
            if chart == Chart::Square {
                assert_eq!(marked, 53_052);
                assert!(!marks[26_604..=73_396].contains(&true));
            } else {
                assert_eq!(marked, 53_110);
            }
        }
        let closest = fill::closest_pair(&drawn) / spacing;
        let reach = if chart == Chart::Square {
            let shares: Vec<_> = (drawn.iter())
                .map(|&[x, _, z]| [(x + 1.0) / 2.0, (z + 1.0) / 2.0])
                .collect();
            let sheet = bend::Form::of(bend::Chart::Square).prepare().unwrap();
            let found = fill::cells(&sheet, &shares).unwrap();
            (shares.iter().zip(found.iter()))
                .flat_map(|(&[a, b], cell)| {
                    let dot = [2.0 * a - 1.0, 0.0, 2.0 * b - 1.0];
                    cell.iter().map(move |corner| {
                        (0..3).map(|k| (corner.at[k] - dot[k]).powi(2)).sum::<f64>()
                    })
                })
                .fold(0.0, f64::max)
                .sqrt()
        } else {
            let shares: Vec<_> = (drawn.iter())
                .map(|&[x, y, z]| [0.5 + x.atan2(1.0 / PI - y) / TAU, (z + 1.0) / 2.0])
                .collect();
            let reaches = fill::cylinder_radii(&shares).unwrap();
            reaches.into_iter().fold(0.0, f64::max)
        } / spacing;
        assert_eq!(scene.measure_spacing(), Some([closest, reach]), "{chart:?}");
        let places = |figure: f64| (figure * 1e4).round();
        assert_eq!(
            [places(closest), places(reach)],
            [places(pair), places(hole)],
            "{chart:?} {count}: {closest} {reach}"
        );
        assert_eq!(
            scene.spacing.as_ref().unwrap().to_string(),
            format!("closest pair {closest: >5.3} · largest hole {reach: >8.3} spacings{tail}")
        );
    }
}

/// The closest pair and the largest hole are those of
/// `docs/research/phase/flat/turns.md`.
#[test]
fn the_square_and_the_cylinder_read_the_librarys_figures_for_their_dots() {
    flat_charts_read(100_000, [0.5575; 2], [1.2385; 2]);
}

/// As above, but for the closest pair at 1,048,576 dots: that page
/// deals in binary64 and prints .6617, and the drawn binary32 dots
/// read one less in the last place.
///
/// `cargo test --release -p morph-viz --lib
/// the_square_and_the_cylinder_read_the_pages_larger_counts -- --ignored`
#[test]
#[ignore = "reads the square and the cylinder at 256,000 and 1,048,576 dots"]
fn the_square_and_the_cylinder_read_the_pages_larger_counts() {
    flat_charts_read(256_000, [0.7428; 2], [1.2815, 1.1699]);
    flat_charts_read(1_048_576, [0.6616; 2], [1.2569; 2]);
}

/// A hole read a sitting at a time shows the closest pair while the
/// hole is read and ends at the reading made at once; a placement
/// changed part way is read afresh. The sphere is asked to pause once
/// in [`ASKED`] shares, so it takes more dots than that to sit twice.
#[test]
fn a_hole_read_in_sittings_ends_at_the_reading_made_at_once() {
    for (chart, count) in [(Chart::Ball, 256), (Chart::Sphere, 1000)] {
        let mut p = params(View::Lab);
        p.lab.source = Source::Crystal;
        p.lab.chart = chart;
        p.lab.bends = Bends::Stay;
        p.count = count;
        let whole = |p: &crate::scene::Params| {
            let mut scene = Scene::default();
            scene.build(p).unwrap();
            scene.measure_spacing().unwrap()
        };
        let mut scene = Scene::default();
        scene.build(&p).unwrap();
        let unread = scene.spacing.as_ref().unwrap().to_string();
        // A sitting ends at the first asking; `stop` sittings, or all.
        let sit = |scene: &mut Scene, stop: usize| {
            let mut shown = Vec::new();
            while shown.len() < stop && !scene.read_spacing(|| true) {
                shown.push(scene.spacing.as_ref().unwrap().to_string());
            }
            shown
        };
        let shown = sit(&mut scene, usize::MAX);
        let pair = whole(&p)[0];
        let part = format!(
            "closest pair {pair: >5.3} · largest hole {: >8} spacings",
            "—"
        );
        assert!(!shown.is_empty(), "{chart:?}");
        assert!(shown.iter().all(|line| *line == part), "{shown:?}");
        assert_eq!(scene.measure_spacing(), Some(whole(&p)), "{chart:?}");
        // Unread, part read and read, the line pads with spaces alone
        // and keeps its length, so each figure holds its column.
        let read = scene.spacing.as_ref().unwrap().to_string();
        for line in [&unread, &part, &read] {
            assert_eq!(line.chars().count(), part.chars().count(), "{line}");
            assert!(
                line.chars().all(|c| c == ' ' || !c.is_whitespace()),
                "{line:?}"
            );
        }

        p.lab.warp = 0.4;
        scene.build(&p).unwrap();
        assert_eq!(sit(&mut scene, 1).len(), 1, "{chart:?}");
        p.lab.warp = 0.3;
        scene.build(&p).unwrap();
        sit(&mut scene, usize::MAX);
        assert_eq!(scene.measure_spacing(), Some(whole(&p)), "{chart:?}");
        assert_ne!(
            whole(&p),
            {
                p.lab.warp = 0.4;
                whole(&p)
            },
            "{chart:?}"
        );
    }
}

/// A chart, source or count changed while a hole is part read leaves
/// nothing of the old reading: the line shows no figure until the new
/// dots are read, and then shows a fresh scene's. On the Cantor shells
/// there is no line, and coming back reads the chart's own dots.
#[test]
fn a_picture_changed_part_way_shows_only_the_new_dots() {
    let fresh = |p: &crate::scene::Params| {
        let mut scene = Scene::default();
        scene.build(p).unwrap();
        let read = scene.measure_spacing();
        (read, scene.spacing.as_ref().map(ToString::to_string))
    };
    let unread = format!(
        "closest pair {: >5} · largest hole {: >8} spacings",
        "—", "—"
    );
    for (chart, count, others, more) in [
        (Chart::Ball, 256, [Chart::Sphere, Chart::Disk], 300),
        (Chart::Sphere, 1000, [Chart::Ball, Chart::Disk], 1100),
    ] {
        let mut start = params(View::Lab);
        start.lab.source = Source::Crystal;
        start.lab.chart = chart;
        start.lab.bends = Bends::Stay;
        start.count = count;
        let (old, old_line) = fresh(&start);
        let mut changes = Vec::new();
        for other in others {
            let mut p = start.clone();
            p.lab.chart = other;
            changes.push((format!("to {other:?}"), p));
        }
        let mut p = start.clone();
        p.lab.source = Source::Plastic;
        changes.push(("to plastic".into(), p));
        let mut p = start.clone();
        p.count = more;
        changes.push((format!("to {more} dots"), p));

        // One sitting: the pair is shown and the hole is still pending.
        let part_read = || {
            let mut scene = Scene::default();
            scene.build(&start).unwrap();
            assert!(!scene.read_spacing(|| true), "{chart:?}");
            let held = scene.spacing.as_ref().unwrap();
            assert!(matches!(held.status, Status::Local(_)), "{chart:?}");
            let line = held.to_string();
            assert_ne!(line, unread, "{chart:?}");
            assert_ne!(Some(&line), old_line.as_ref(), "{chart:?}");
            scene
        };
        for (what, p) in &changes {
            let mut scene = part_read();
            scene.build(p).unwrap();
            let held = scene.spacing.as_ref().unwrap();
            assert!(matches!(held.status, Status::Unread), "{chart:?} {what}");
            assert_eq!(held.to_string(), unread, "{chart:?} {what}");
            let read = scene.measure_spacing();
            let line = scene.spacing.as_ref().map(ToString::to_string);
            assert_eq!((read, line), fresh(p), "{chart:?} {what}");
            // The old dots' figures would not pass for the new ones.
            assert_ne!(read, old, "{chart:?} {what}");
        }

        // To the shells part way, and back.
        let mut scene = part_read();
        let mut shells = start.clone();
        shells.lab.bends = Bends::Cantor;
        scene.build(&shells).unwrap();
        assert!(scene.spacing.is_none(), "{chart:?}");
        assert!(scene.read_spacing(|| true), "{chart:?}");
        assert_eq!(scene.measure_spacing(), None, "{chart:?}");
        scene.build(&start).unwrap();
        let held = scene.spacing.as_ref().unwrap();
        assert_eq!(held.to_string(), unread, "{chart:?}");
        let read = scene.measure_spacing();
        let line = scene.spacing.as_ref().map(ToString::to_string);
        assert_eq!((read, line), (old, old_line.clone()), "{chart:?}");
    }
}

/// The disk and the sphere are read up to the hull's bound and not one
/// dot past it, the square and the cylinder each up to its own; the
/// ball, which needs no hull, is read past them. The torus and the bowl
/// are read at no count. One dot has no pair to read.
#[test]
fn each_charts_bound_is_the_last_count_read_there() {
    use super::super::{CYLINDER_AT_MOST, HULL_AT_MOST, SQUARE_AT_MOST, spacing_fits};
    for (chart, most) in [
        (bend::Chart::Disk, HULL_AT_MOST),
        (bend::Chart::Sphere, HULL_AT_MOST),
        (bend::Chart::Square, SQUARE_AT_MOST),
        (bend::Chart::Cylinder, CYLINDER_AT_MOST),
    ] {
        assert!(spacing_fits(chart, most), "{chart:?}");
        assert!(!spacing_fits(chart, most + 1), "{chart:?}");
    }
    for count in [2, HULL_AT_MOST, SQUARE_AT_MOST + 1, u64::MAX] {
        assert!(spacing_fits(bend::Chart::Ball, count), "{count}");
        assert!(!spacing_fits(bend::Chart::Torus, count), "{count}");
        assert!(!spacing_fits(bend::Chart::Bowl, count), "{count}");
    }
    // The scene asks the same rule: its low end is cheap to build.
    let mut p = params(View::Lab);
    p.lab.source = Source::Crystal;
    p.lab.bends = Bends::Stay;
    for chart in [Chart::Disk, Chart::Sphere, Chart::Ball] {
        p.lab.chart = chart;
        let mut scene = Scene::default();
        p.count = 1;
        scene.build(&p).unwrap();
        assert!(scene.spacing.is_none(), "{chart:?}");
        p.count = 2;
        scene.build(&p).unwrap();
        assert!(scene.spacing.is_some(), "{chart:?}");
    }
}

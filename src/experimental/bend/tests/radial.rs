/// The integral of `t^(a − 1) (1 − t)^(b − 1)` from 0 to `x`, for `x`
/// no more than ½: `x^a (1 − x)^b / a` times a series whose terms then
/// at least halve.
fn beta_below(x: f64, a: f64, b: f64) -> f64 {
    let (mut term, mut sum, mut n) = (1.0, 1.0, 0.0);
    while term > f64::EPSILON * sum {
        term *= (a + b + n) / (a + 1.0 + n) * x;
        sum += term;
        n += 1.0;
    }
    x.powf(a) * (1.0 - x).powf(b) / a * sum
}

/// A beta law of parameters `a` and `b`.
#[derive(Clone, Copy)]
struct Beta {
    a: f64,
    b: f64,
    whole: f64,
}

impl Beta {
    fn new(a: f64, b: f64) -> Self {
        let whole = beta_below(0.5, a, b) + beta_below(0.5, b, a);
        Self { a, b, whole }
    }

    /// The law's share below `x`.
    fn below(self, x: f64) -> f64 {
        if x <= 0.5 {
            beta_below(x, self.a, self.b) / self.whole
        } else {
            1.0 - beta_below(1.0 - x, self.b, self.a) / self.whole
        }
    }
}

/// The share of `dots` within each mark of the whole radius, and the
/// mean of each reading: a dot is its radius, in radii of the whole,
/// and its readings.
fn centred<const N: usize>(
    marks: [f64; 3],
    dots: impl Iterator<Item = (f64, [f64; N])>,
) -> ([f64; 3], [f64; N]) {
    let (mut inside, mut sums, mut count) = ([0.0; 3], [0.0; N], 0.0);
    for (radius, readings) in dots {
        for (slot, mark) in inside.iter_mut().zip(marks) {
            *slot += f64::from(u8::from(radius < mark));
        }
        for (sum, reading) in sums.iter_mut().zip(readings) {
            *sum += reading;
        }
        count += 1.0;
    }
    (inside.map(|n| n / count), sums.map(|sum| sum / count))
}

/// Replay for `docs/research/recursive/gamma-and-places.md`: a disk
/// with two mirrors, of density `|x|^(2a) |y|^(2b)`, read two ways
/// (the share of its dots inside centred disks, and the mean of
/// `x² / (x² + y²)`) beside `r^(2 + 2a + 2b)` and
/// `(a + ½) / (1 + a + b)`.
///
/// At `a + b = ½` the ends are the crate's dealt ball with the turn
/// about one axis forgotten: `y` is the part along that axis and `x`
/// the distance from it, so the ball is read along each of its three
/// axes. The settings between, and those at `a + b = ¼`, are placed
/// by [`MirrorDisk`] from the golden cover's two shares. These readings
/// test its placement, not the law. The ball's readings are then taken on
/// [`Form::projected`] at 2.5, beside `r^2.5` and beside that frame's
/// own radial law.
#[test]
#[ignore = "replay: prints the two-mirror readings for the note"]
fn two_mirrors_keep_their_centred_mass_and_tell_their_split() {
    use std::println;
    const MARKS: [f64; 3] = [0.25, 0.5, 0.75];
    let powers = |exponent: f64| MARKS.map(|mark: f64| mark.powf(exponent));
    // A laid frame's dots about the chart's centre: each one's radius
    // and the share of its squared radius along each axis.
    let laid = |form: &Prepared, count: u64| {
        centred(
            MARKS,
            crate::cover::crystal(count).map(|shares| {
                let mut p = form.lay(&shares).unwrap().0;
                p[1] -= DISK / 2.0;
                let square = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
                (
                    square.sqrt() / (DISK / 2.0),
                    p.map(|part| part * part / square),
                )
            }),
        )
    };
    let ball = Form::of(Chart::Ball).prepare().unwrap();
    let frame = Form::projected(2.5).unwrap().prepare().unwrap();
    let own = MARKS.map(|mark| Beta::new(1.5, 0.75).below(mark * mark));
    for count in [4_096_u64, 65_536] {
        println!("{count} dots, shares inside {MARKS:?} of the radius");
        let (inside, along) = laid(&ball, count);
        println!(
            "  ball: inside {inside:.5?} beside r^3 {:.5?}; along each axis {along:.5?} beside 1/3",
            powers(3.0)
        );
        println!(
            "  folded about axis 1: (a,b)=(1/2,0) perpendicular {:.5} beside 2/3; (0,1/2) axial {:.5} beside 1/3",
            along[1] + along[2],
            along[0]
        );
        for (a, b) in [
            (0.375, 0.125),
            (0.25, 0.25),
            (0.125, 0.375),
            (0.25, 0.0),
            (0.125, 0.125),
            (0.0, 0.25),
        ] {
            let mass = 2.0 + 2.0 * (a + b);
            let disk = MirrorDisk::new(a, b).unwrap();
            let (inside, [split]) = centred(
                MARKS,
                (0..count).map(|i| {
                    let [x, _, z] = disk.place(crate::cover::golden(i, count)).unwrap();
                    let r = x.hypot(z);
                    (r / DISK, [(x / r).powi(2)])
                }),
            );
            println!(
                "  dealt a = {a}, b = {b}: inside {inside:.5?} beside r^{mass} {:.5?}; x² share {split:.5} beside {:.5}",
                powers(mass),
                (a + 0.5) / (1.0 + a + b)
            );
        }
        let (inside, along) = laid(&frame, count);
        println!(
            "  dimension 2.5: inside {inside:.5?} beside r^2.5 {:.5?} and its own law {own:.5?}; along each axis {along:.5?} beside 1/3",
            powers(2.5)
        );
    }
}

/// Dots laid in the ball: each dot's room `∛n · pinch` and reach at
/// its count, and the ideal spacing `∛(V/n)` of the layout's ball, of
/// radius `1/√π` and so volume `V = 4/(3√π)`.
struct Laid {
    points: std::vec::Vec<[f64; 3]>,
    spacing: f64,
    rooms: std::vec::Vec<f64>,
    reaches: std::vec::Vec<f64>,
}

fn laid_in_ball(shares: impl Iterator<Item = [f64; 3]>, count: u64) -> Laid {
    use std::vec::Vec;
    let form = Form::of(Chart::Ball).prepare().unwrap();
    let (mut rooms, mut reaches, mut points) = (Vec::new(), Vec::new(), Vec::new());
    for shares in shares {
        rooms.push((count as f64).cbrt() * form.pinch(&shares).unwrap());
        reaches.push(form.reach(&shares, count).unwrap());
        points.push(form.lay(&shares).unwrap().0);
    }
    assert_eq!(points.len() as u64, count);
    for p in &mut points {
        p[1] -= DISK / 2.0; // Actual chart centre, not the sample centroid.
    }
    let spacing = (4.0 / (3.0 * PI.sqrt()) / count as f64).cbrt();
    Laid {
        points,
        spacing,
        rooms,
        reaches,
    }
}

impl Laid {
    /// Each dot's distance in spacings to its nearest neighbour among
    /// the dots `keep` admits: exact below one spacing, else 1.
    fn gaps(&self, keep: impl Fn(usize) -> bool) -> std::vec::Vec<f64> {
        use std::{vec, vec::Vec};
        let Self {
            points, spacing, ..
        } = self;
        let radius = points.iter().map(|&p| norm(p)).fold(0.0, f64::max);
        let side = (2.0 * radius / spacing) as usize + 1;
        let key = |p: &[f64; 3]| p.map(|x| (((x + radius) / spacing) as usize).min(side - 1));
        let mut cells = vec![Vec::new(); side * side * side];
        for (n, p) in points.iter().enumerate().filter(|&(n, _)| keep(n)) {
            let [i, j, k] = key(p);
            cells[(i * side + j) * side + k].push(n);
        }
        let nearest = |n: usize| {
            let [i, j, k] = key(&points[n]);
            let mut best = f64::INFINITY;
            for a in i.saturating_sub(1)..=(i + 1).min(side - 1) {
                for b in j.saturating_sub(1)..=(j + 1).min(side - 1) {
                    for c in k.saturating_sub(1)..=(k + 1).min(side - 1) {
                        for &m in &cells[(a * side + b) * side + c] {
                            if m != n {
                                best = best.min(distance(points[n], points[m]));
                            }
                        }
                    }
                }
            }
            (best / spacing).min(1.0)
        };
        (0..points.len()).map(nearest).collect()
    }
}

#[test]
fn two_clock_ball_floor_accounts_for_curvature_and_rank() {
    use crate::cover;
    for count in [1024, 4096, 32_768, 131_072] {
        let clocks = cover::crystal(count);
        let error = clocks.clone().heptagon_rank_error_span();
        let laid = laid_in_ball(clocks.clone(), count);
        let gaps = laid.gaps(|_| true);
        let n = count as f64;
        let width = (7.0 * n).sqrt();
        let s = laid.spacing;
        let radius = 1.0 / PI.sqrt();
        let mut useful = 0;
        for ([_, height, volume], gap) in clocks.zip(gaps) {
            let r = radius * volume.cbrt();
            let sine = 2.0 * (height * (1.0 - height)).sqrt();
            let h = r * sine;
            // Distinct ranks also separate radii, even at the axis.
            let radial = radius * ((volume + 1.0 / n).cbrt() - volume.cbrt()) / s;
            let mut floor = radial;
            if h > 0.0 {
                let b = 2.0 * r / (sine * width * s);
                let c = r / (3.0 * volume * width * s);
                let budget = 3.0_f64.sqrt() / 7.0_f64.cbrt() - (0.5 * b).hypot((0.5 + error) * c);
                let (mut lo, mut hi) = (0.0, (h / s).min(1.0));
                for _ in 0..24 {
                    let d = (lo + hi) / 2.0;
                    let t = d * s;
                    let distortion = (h / (h - t))
                        .max((1.0 + t / h) / (1.0 - t / r).powi(2))
                        .max((1.0 + t / r).powi(2));
                    if d * distortion <= budget {
                        lo = d;
                    } else {
                        hi = d;
                    }
                }
                floor = floor.max(lo);
            }
            assert!(gap + 1e-10 >= floor, "{count}: {gap} < {floor}");
            useful += usize::from(floor > 0.5);
        }
        // The bound does more than separate radii on these covers.
        assert!(
            useful > 0,
            "{count}: curvature bound never cleared half a spacing"
        );
        std::println!("{count}: {useful} certified above half a spacing");
    }
}

/// The room reading at one count, on two clocks at 32,768 dots: 15 dots
/// sit closer than 0.7 spacings to a neighbour, each with room below
/// 3.95; 61 dots have room below 4; dots with room 4 or more keep 0.78.
/// At 1,024 and 4,096 dots room below 4 marks far more dots than reach
/// under 0.8; see `the_reach_separates_crowded_clock_dots_at_every_count`.
#[test]
fn crowded_clock_dots_sit_where_the_ball_pinches() {
    let laid = laid_in_ball(crate::cover::crystal(32_768), 32_768);
    let (gaps, rooms) = (laid.gaps(|_| true), &laid.rooms);
    let crowded = || (0..gaps.len()).filter(|&n| gaps[n] < 0.7);
    assert_eq!(crowded().count(), 15);
    assert!(crowded().all(|n| rooms[n] < 3.95));
    assert_eq!(rooms.iter().filter(|&&room| room < 4.0).count(), 61);
    let roomy = (0..gaps.len()).filter(|&n| rooms[n] >= 4.0);
    assert!(roomy.map(|n| gaps[n]).fold(f64::INFINITY, f64::min) > 0.78);
}

/// The reach is 1 where a layout runs straight over a spacing. It falls
/// where a turn's half circle is under a spacing, as on the circle of
/// two points, whose half turn moves a diameter `2/π` against a spacing
/// of 1, and near the sphere's poles.
#[test]
fn the_reach_is_one_on_straight_layouts_and_falls_where_a_share_curls() {
    let square = Form::of(Chart::Square).prepare().unwrap();
    for shares in [[0.0, 0.0], [0.3, 0.7], [0.99, 0.5]] {
        let reach = square.reach(&shares, 4096).unwrap();
        assert!((reach - 1.0).abs() < 1e-9, "{shares:?}: {reach}");
    }
    let circle = Form::of(Chart::Circle).prepare().unwrap();
    let reach = circle.reach(&[0.25], 2).unwrap();
    assert!((reach - 2.0 / PI).abs() < 1e-9, "{reach}");
    assert!((circle.reach(&[0.25], 4096).unwrap() - 1.0).abs() < 1e-6);
    let sphere = Form::of(Chart::Sphere).prepare().unwrap();
    let equator = sphere.reach(&[0.3, 0.5], 4096).unwrap();
    assert!(equator > 0.999, "{equator}");
    let mut last = equator;
    for v in [1e-3, 1e-5, 1e-7, 1e-9, 1e-11] {
        let reach = sphere.reach(&[0.3, v], 4096).unwrap();
        assert!(reach < last, "{v}: {reach} {last}");
        last = reach;
    }
    assert!(last < 0.01, "{last}");
    assert_eq!(circle.reach(&[0.25], 0), None);
}

/// A square opened by a slab of half-thickness `a` has spacing
/// `s = (8a/n)^(1/3)` at `n` points, and its thickness share steps at
/// most half way, a distance `a`: the reach is `min(1, a/s)`, falling as
/// the sheet thins and 1 once its half-thickness is a spacing.
#[test]
fn the_reach_falls_as_a_sheet_thinner_than_a_spacing_opens() {
    let count = 4096;
    let mut last = 0.0;
    for amount in [0.001, 0.01, 0.03, 0.05, 0.5] {
        let form = Form::of(Chart::Square)
            .bent(Bend::Slab, amount)
            .prepare()
            .unwrap();
        let spacing = (8.0 * amount / count as f64).cbrt();
        let want = (amount / spacing).min(1.0);
        let reach = form.reach(&[0.3, 0.6, 0.5], count).unwrap();
        assert!((reach - want).abs() < 1e-6, "{amount}: {reach} {want}");
        assert!(reach >= last);
        last = reach;
    }
    assert!((last - 1.0).abs() < 1e-9);
}

/// The reach on two clocks in the ball at several
/// counts: every dot nearer than 0.7 spacings to a neighbour reaches
/// 0.66 or less, and no two dots reaching 0.8 or more are nearer than
/// 0.88 spacings. The pinch's room below 4 is no such threshold: its
/// count of marked dots does not follow the crowded ones from count to
/// count, 665 of 1,024, 1,057 of 4,096 and 61 of 32,768. Each row is
/// the count, the dots reaching under 0.8, and the dots with room under
/// 4, as measured.
#[test]
fn the_reach_separates_crowded_clock_dots_at_every_count() {
    for (count, short, pinched) in [(1024, 216, 665), (4096, 272, 1057), (32_768, 427, 61)] {
        let laid = laid_in_ball(crate::cover::crystal(count), count);
        let reaches = &laid.reaches;
        let gaps = laid.gaps(|_| true);
        let crowded = (0..gaps.len()).filter(|&n| gaps[n] < 0.7);
        assert!(crowded.clone().count() > 0);
        assert!(crowded.map(|n| reaches[n]).fold(0.0, f64::max) <= 0.66);
        let far = laid.gaps(|n| reaches[n] >= 0.8);
        let apart = (0..far.len())
            .filter(|&n| reaches[n] >= 0.8)
            .map(|n| far[n])
            .fold(f64::INFINITY, f64::min);
        assert!(apart >= 0.88, "{count}: {apart}");
        assert_eq!(reaches.iter().filter(|&&reach| reach < 0.8).count(), short);
        assert_eq!(
            laid.rooms.iter().filter(|&&room| room < 4.0).count(),
            pinched
        );
    }
}

/// Covering radius over the closed ball, in spacing units, to 0.01.
/// Each cube retains all sites that could be nearest anywhere in it.
fn largest_ball_hole(points: &mut [[f64; 3]], radius: f64) -> f64 {
    fn visit(points: &mut [[f64; 3]], c: [f64; 3], h: f64, radius: f64, best: &mut f64) {
        if norm(c.map(|x| (x.abs() - h).max(0.0))) > radius {
            return;
        }
        let d = points
            .iter()
            .map(|&p| distance(p, c))
            .fold(f64::INFINITY, f64::min);
        // Nearest-site distance is 1-Lipschitz. Projecting c onto the
        // ball costs at most its radial excess, including at the rim.
        *best = best.max(d - (norm(c) - radius).max(0.0));
        let diagonal = 3.0_f64.sqrt() * h;
        if d + diagonal <= *best + 0.01 {
            return;
        }
        let mut kept = 0;
        for i in 0..points.len() {
            if distance(points[i], c) <= d + 2.0 * diagonal {
                points.swap(i, kept);
                kept += 1;
            }
        }
        let h = h / 2.0;
        for x in [-h, h] {
            for y in [-h, h] {
                for z in [-h, h] {
                    visit(
                        &mut points[..kept],
                        [c[0] + x, c[1] + y, c[2] + z],
                        h,
                        radius,
                        best,
                    );
                }
            }
        }
    }
    let mut best = 0.0;
    visit(points, [0.0; 3], radius, radius, &mut best);
    best
}

#[test]
fn holding_back_short_reach_dots_trades_spacing_for_holes() {
    for n in [4096, 32_768] {
        let laid = laid_in_ball(crate::cover::crystal(n), n);
        let count = laid.points.len();
        let drop = laid.reaches.iter().filter(|&&r| r < 0.8).count();
        let [full, reach, control] = [0, 1, 2].map(|which| {
            let mut dots: std::vec::Vec<_> = laid
                .points
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    let keep = match which {
                        0 => true,
                        1 => laid.reaches[i] >= 0.8,
                        _ => (i + 1) * drop / count == i * drop / count,
                    };
                    keep.then(|| p.map(|x| x / laid.spacing))
                })
                .collect();
            let gap = crate::closest::closest_pair(&dots);
            let hole = largest_ball_hole(&mut dots, DISK / (2.0 * laid.spacing));
            (dots.len(), gap, hole)
        });
        std::println!("{n}: (kept, gap, hole lower bound) {full:?} {reach:?} {control:?}");
        assert_eq!(reach.0, control.0);
        assert!(reach.1 > control.1 && reach.1 > full.1);
        assert!(reach.2 > 2.0 * (control.2 + 0.01) && control.2 > full.2 + 0.01);
    }
}

/// Laid in the ball at 32,768 dots, every law and its reversed law crowd
/// some dots below 0.7 spacings. Under two clocks all of those are dots
/// whose reach is below 0.8, where the chart runs short within a
/// spacing. Under every other law nearly all of them reach 0.8 or more.
/// This is co-location, not a cause. Golden's cubic is reducible,
/// `(x + 1)(x² − x − 1)`, and almost every dot crowds. Each row is the
/// coefficients `[a, b]`, the crowded dots, and how many of those reach 0.8
/// or more, as measured.
#[test]
fn only_two_clocks_crowd_only_where_the_ball_runs_short() {
    use crate::experimental::unified::{UnifiedLaw, covers};
    for ([a, b], crowded, far) in [
        ([1.0, -2.0], 15, 0),
        ([2.0, -1.0], 15, 0),
        ([0.0, -1.0], 16_773, 16_617),
        ([1.0, 0.0], 16_796, 16_640),
        ([-1.0, 0.0], 6_323, 6_125),
        ([0.0, 1.0], 6_308, 6_109),
        ([-2.0, 0.0], 1_860, 1_772),
        ([0.0, 2.0], 1_860, 1_777),
        ([0.0, -2.0], 32_661, 32_313),
        ([2.0, 0.0], 32_494, 32_142),
    ] {
        let cover = covers::cubic(UnifiedLaw::new(a, b).unwrap(), 32_768).unwrap();
        let laid = laid_in_ball(cover, 32_768);
        let (gaps, reaches) = (laid.gaps(|_| true), &laid.reaches);
        let near = (0..gaps.len()).filter(|&n| gaps[n] < 0.7);
        let (count, reached) = near.fold((0, 0), |(c, f), n| {
            (c + 1, f + usize::from(reaches[n] >= 0.8))
        });
        assert_eq!((count, reached), (crowded, far), "[{a}, {b}]");
    }
}

#[test]
fn projection_sweeps_the_clock_cover_through_the_ball() {
    let route = Chart::Sphere.route(Chart::Shadow);
    assert_eq!(
        route.legs(),
        &[Leg {
            bend: Bend::Project,
            back: false
        }]
    );
    assert_eq!(Chart::Sphere.route(Chart::Ball).legs()[0].bend, Bend::Fill);
    let bounds = route.bounds();
    assert_eq!(bounds, route.together_bounds());
    let centered = |[x, y, z]: [f64; 3]| [x, y - DISK / 2.0, z];
    for t in [
        0.0,
        1e-7,
        0.0625,
        0.25,
        1.0 / 3.0,
        0.5,
        2.0 / 3.0,
        0.875,
        1.0,
    ] {
        let d = 1.0 + 3.0 * t;
        let form = route.together(t).unwrap();
        assert_eq!(Some(form), Form::projected(d));
        let frame = form.prepare().unwrap();
        for shares @ [u, v, s] in crate::cover::crystal(32768) {
            let p = frame.lay(&shares).unwrap().0;
            let sphere = Chart::Sphere.place(&shares).unwrap();
            let reference = match d {
                1.0 => sphere,
                3.0 => Chart::Ball.place(&shares).unwrap(),
                4.0 => Chart::Shadow.place(&shares).unwrap(),
                _ => Chart::Ball.place(&[u, v, shadow(d, s).unwrap()]).unwrap(),
            };
            assert_eq!(p.map(f64::to_bits), reference.map(f64::to_bits));
            if t == 1e-7 {
                assert!(distance(p, sphere) < 1e-12);
            }
            let r = centered(p);
            let error = distance(
                r.map(|v| v / norm(r)),
                centered(sphere).map(|v| v / (DISK / 2.0)),
            );
            assert!(error < 2e-13);
            assert!((0..3).all(|k| p[k] >= bounds[k] - 1e-14 && p[k] <= bounds[k + 3] + 1e-14));
        }
    }
    for d in [f64::NAN, 0.99, 4.01] {
        assert!(Form::projected(d).is_none());
    }
    let q0 = [0.3, 0.4, 0.0];
    assert!(
        norm(centered(
            Form::projected(1.0_f64.next_up())
                .unwrap()
                .place(&q0)
                .unwrap()
        )) < 1e-15
    );
    assert!(
        (norm(centered(Form::projected(1.0).unwrap().place(&q0).unwrap())) - DISK / 2.0).abs()
            < 1e-15
    );
}

#[test]
fn projection_stretch_and_reach_follow_the_measured_radial_map() {
    let shares = [0.37, 0.42, 0.52];
    let volume_unit = 4.0 / (3.0 * PI.sqrt());
    for t in [1.0 / 3.0, 0.5, 2.0 / 3.0, 0.85, 1.0] {
        let bend = Bend::Project;
        let frame = Form::of(Chart::Sphere).bent(bend, t).prepare().unwrap();
        let (at, stretch) = frame.lay(&shares).unwrap();
        let measured = volume(bend, shares, t);
        assert!((measured / volume_unit - stretch).abs() < 1e-8);
        let spacing = (measured / 32768.0).cbrt();
        let mut least = f64::INFINITY;
        for k in 0..3 {
            let mut moved = shares;
            moved[k] += spacing / norm(partial(bend, shares, k, t));
            least = least.min(distance(at, bend.place(&moved, t).unwrap()) / spacing);
        }
        assert!((least - frame.reach(&shares, 32768).unwrap()).abs() < 1e-8);
    }
}

#[test]
fn projection_leaves_the_earlier_shell_and_shadow_placements_unchanged() {
    let sphere = Form::of(Chart::Sphere);
    for i in 0..=20 {
        let t = f64::from(i) / 20.0;
        let shell = Form { fill: t, ..sphere };
        for q in [0.0, 0.125, 0.5, 1.0] {
            let s = [0.31, 0.57, q];
            assert_eq!(
                Bend::Fill.place(&s, t).unwrap().map(f64::to_bits),
                shell.place(&s).unwrap().map(f64::to_bits)
            );
            let v = shadow(3.0 + t, q).unwrap();
            assert_eq!(
                Bend::Shadow.place(&s, t).unwrap().map(f64::to_bits),
                Chart::Ball
                    .place(&[s[0], s[1], v])
                    .unwrap()
                    .map(f64::to_bits)
            );
        }
    }
}

#[test]
fn shadow_route_moves_each_clock_only_along_its_radius() {
    let route = Chart::Ball.route(Chart::Shadow);
    assert_eq!(
        route.legs(),
        &[Leg {
            bend: Bend::Shadow,
            back: false
        }]
    );
    let centered = |[x, y, z]: [f64; 3]| [x, y - DISK / 2.0, z];
    for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let frame = route.together(t).unwrap().prepare().unwrap();
        for [u, v, s] in crate::cover::crystal(32_768) {
            let p = frame.lay(&[u, v, s]).unwrap().0;
            let expected = Chart::Ball
                .place(&[u, v, shadow(3.0 + t, s).unwrap()])
                .unwrap();
            assert_eq!(p.map(f64::to_bits), expected.map(f64::to_bits));
            let before = centered(Chart::Ball.place(&[u, v, s]).unwrap());
            let after = centered(p);
            assert!(
                distance(
                    before.map(|x| x / norm(before)),
                    after.map(|x| x / norm(after))
                ) < 2e-13
            );
        }
        let shares = [0.37, 0.42, 0.62];
        let form = route.together(t).unwrap();
        let ball_volume = 4.0 / (3.0 * PI.sqrt());
        let measured = volume(Bend::Shadow, shares, t);
        assert!((measured / ball_volume - form.stretch(&shares).unwrap()).abs() < 1e-8);
        let spacing = (measured / 32_768.0).cbrt();
        let at = route.place(&shares, t).unwrap();
        let mut least = f64::INFINITY;
        for k in 0..3 {
            let mut moved = shares;
            moved[k] += spacing / norm(partial(Bend::Shadow, shares, k, t));
            least = least.min(distance(at, route.place(&moved, t).unwrap()) / spacing);
        }
        assert!((least - form.reach(&shares, 32_768).unwrap()).abs() < 1e-8);
    }
    assert_eq!(route.bounds(), Chart::Ball.route(Chart::Ball).bounds());
}

#[test]
fn a_ball_of_three_dimensions_is_the_ball_chart() {
    let grid = (0..=100_000).map(|k| f64::from(k) / 100_000.0);
    let clocks = crate::cover::crystal(32_768).map(|[_, _, s]| s);
    for share in grid.chain(clocks).chain([1e-307, f64::from_bits(1), -0.0]) {
        assert_eq!(
            shadow(3.0, share).unwrap().to_bits(),
            share.to_bits(),
            "{share}"
        );
    }
}

#[test]
fn concentrated_shadow_resolves_both_tails_in_radius_units() {
    // sqrt(d) r tends to chi(3); reference quantiles from the closed
    // Maxwell CDF erf(z/sqrt(2)) - sqrt(2/pi) z exp(-z²/2).
    for dimension in [1e20_f64, 1e100, 1e200] {
        for (share, chi) in [
            (0.01, 0.338_868_413_841_002_7),
            (0.5, 1.538_172_254_455_052_2),
            (0.99, 3.368_214_175_218_727_6),
        ] {
            let scaled = shadow(dimension, share).unwrap().cbrt() * dimension.sqrt();
            assert!(
                (scaled - chi).abs() < 1e-12,
                "{dimension:e} {share}: {scaled}"
            );
        }
    }
    assert_eq!(shadow(f64::MAX, 0.5), Some(0.0));
}

#[test]
fn the_shadow_matches_its_closed_forms_and_keeps_its_ends() {
    // d = 5: the mass inside r is (5/2)r³ − (3/2)r⁵. d = 2: it is
    // (2/π)(asin r − r√(1 − r²)).
    // Include both ends in the 1,001 radii checked below.
    let five = |r: f64| 2.5 * r.powi(3) - 1.5 * r.powi(5);
    let two = |r: f64| (r.asin() - r * (1.0 - r * r).sqrt()) * 2.0 / PI;
    for k in 0..=1_000 {
        let r = f64::from(k) / 1_000.0;
        for (dimension, mass) in [(5.0, five(r)), (2.0, two(r))] {
            let volume = shadow(dimension, mass).unwrap();
            assert!((volume.cbrt() - r).abs() < 1e-12, "d {dimension}, r {r}");
        }
    }
    for dimension in [1.01, 1.5, 2.5, 3.5, 4.0, 40.0] {
        assert_eq!(shadow(dimension, 0.0), Some(0.0));
        assert_eq!(shadow(dimension, 1.0), Some(1.0));
    }
    // Near d = 1 the middle share lies at the rim; at large d, at the centre.
    assert!(shadow(1.01, 0.5).unwrap() > 0.99);
    assert!(shadow(400.0, 0.5).unwrap() < 1e-3);
    for dimension in [1.0, 0.5, f64::INFINITY, f64::NAN] {
        assert_eq!(shadow(dimension, 0.5), None);
    }
    assert_eq!(shadow(3.0, -0.1), None);
    assert_eq!(shadow(3.0, 1.1), None);
}

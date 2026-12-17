//! Compare each picture dot with four separate calls. Check position
//! and stretch bit for bit, or the exact refusal.
//!
//! A picture can take another picture or the caller's covering as its source.

use morph::cut::Chain;
use morph::experimental::arc::Warp;
use morph::experimental::bend::{Bend, Chart, Form, Route};
use morph::experimental::picture::{Cover, Layout, Picture, Refusal, Source};
use morph::{LogScale, cover};

const COUNT: u64 = 24;

fn scale(factor: f64) -> LogScale {
    LogScale::from_factor(factor).unwrap()
}

/// No transport; three runs on alternating sides, part way; and a run
/// whose factor binary64 cannot hold.
fn chains() -> [Chain; 3] {
    let steps = [(scale(2.0), false), (scale(3.0), true), (scale(0.4), false)];
    [
        Chain::new([], 1.0).unwrap(),
        Chain::new(steps, 0.375).unwrap(),
        Chain::new([(LogScale::from_ln(f64::MAX).unwrap(), false)], 1.0).unwrap(),
    ]
}

/// No warp, one from an axis, one from off it, and one so strong that
/// arcs round to the whole circle.
fn warps() -> [Warp; 4] {
    [(0.0, 0.0), (0.6, 0.0), (-0.4, 0.3), (1.0 - 1e-15, 0.0)]
        .map(|(warp, start)| Warp::new(warp, start).unwrap())
}

/// The form [`Route::place`] lays shares on at `progress`.
fn running(route: &Route, progress: f64) -> Form {
    match route.at(progress) {
        Some((index, amount)) => {
            let bend = route.legs()[index].bend;
            Form::of(bend.ends()[0]).bent(bend, amount)
        }
        None => Form::of(route.from()),
    }
}

/// The four calls in the order a caller makes them, the last
/// being `bend` on the shares dealt. Each `None` becomes the refusal
/// of the call that returned it.
fn sequence(
    cover: Cover,
    chain: &Chain,
    warp: &Warp,
    dot: u64,
    bend: impl Fn(&[f64]) -> Option<([f64; 3], f64)>,
) -> Result<([f64; 3], f64), Refusal> {
    let (mut shares, turns) = match cover {
        Cover::Two(count) => {
            let [turn, order] = cover::golden(dot, count);
            ([turn, order, 0.0], 1)
        }
        Cover::Three(count) => (cover::plastic(dot, count), 2),
    };
    for share in &mut shares[..turns] {
        *share = chain.carry(*share).ok_or(Refusal::Carry)?;
    }
    if shares[0] > 0.0 {
        shares[0] = warp.fraction(shares[0]).ok_or(Refusal::Warp)?;
    }
    bend(&shares[..=turns]).ok_or(Refusal::Bend)
}

fn bits(laid: Result<([f64; 3], f64), Refusal>) -> Result<[u64; 4], Refusal> {
    laid.map(|([x, y, z], stretch)| [x, y, z, stretch].map(f64::to_bits))
}

#[test]
fn a_picture_lays_each_dot_where_the_four_calls_in_sequence_do() {
    let (chains, warps) = (chains(), warps());
    // Nothing moving, both moving, and each refusing in turn.
    let moves = [(0, 0), (1, 1), (1, 2), (2, 1), (1, 3)];
    let mut refused = Vec::new();
    let mut laid = 0;
    let mut compare = |cover: Cover, layout: Layout| {
        let together = match layout {
            Layout::Together(route, progress) => {
                route.together(progress).and_then(|form| form.prepare())
            }
            _ => None,
        };
        let bend = |shares: &[f64]| match layout {
            Layout::On(chart) => Some((chart.place(shares)?, Form::of(chart).stretch(shares)?)),
            Layout::Along(route, progress) => {
                let stretch = running(&route, progress).stretch(shares)?;
                Some((route.place(shares, progress)?, stretch))
            }
            Layout::Together(..) => together.as_ref()?.lay(shares),
        };
        for (chain, warp) in moves.map(|(chain, warp)| (&chains[chain], &warps[warp])) {
            let picture = match Picture::new(cover, chain.clone(), *warp, layout) {
                Ok(picture) => picture,
                Err(refusal) => {
                    // Too few shares: the separate calls refuse every
                    // dot on a chart or a route run in turn.
                    assert_eq!(refusal, Refusal::Shares);
                    assert!(layout.reads() > cover.deals());
                    if !matches!(layout, Layout::Together(..)) {
                        assert_eq!(bend(&[0.5; 2]), None);
                    }
                    continue;
                }
            };
            // One dot past the count has an order above 1.
            for dot in 0..=COUNT {
                let once = picture.lay(dot);
                let apart = sequence(cover, chain, warp, dot, bend);
                assert_eq!(bits(once), bits(apart), "{cover:?} {layout:?} dot {dot}");
                match once {
                    Ok(_) => laid += 1,
                    Err(refusal) if !refused.contains(&refusal) => refused.push(refusal),
                    Err(_) => {}
                }
            }
        }
    };
    for from in Chart::ALL {
        for cover in [Cover::Two(COUNT), Cover::Three(COUNT)] {
            compare(cover, Layout::On(from));
            for to in Chart::ALL {
                let route = from.route(to);
                for progress in [0.0, 0.3, 0.875, 1.0] {
                    compare(cover, Layout::Along(route, progress));
                    compare(cover, Layout::Together(route, progress));
                }
            }
        }
    }
    // Every piece refused some dot for its own reason, and most were laid.
    for refusal in [Refusal::Carry, Refusal::Warp, Refusal::Bend] {
        assert!(refused.contains(&refusal), "{refusal:?}");
    }
    assert!(laid > 50_000, "{laid}");
}

#[test]
fn building_refuses_what_the_separate_calls_refuse_and_says_which() {
    fn build(source: impl Source, layout: Layout) -> Option<Refusal> {
        let ([still, ..], [unwarped, ..]) = (chains(), warps());
        Picture::new(source, still, unwarped, layout).err()
    }
    let (two, three) = (Cover::Two(COUNT), Cover::Three(COUNT));
    let modes: [fn(Route, f64) -> Layout; 2] = [Layout::Along, Layout::Together];
    let dealt = [0.25, 0.5];

    // Fewer shares than a chart or any chart on a route lays out.
    assert_eq!(Chart::Cube.place(&dealt), None);
    assert_eq!(build(two, Layout::On(Chart::Cube)), Some(Refusal::Shares));
    let fills = Chart::Disk.route(Chart::Ball);
    for progress in [0.0, 0.4, 1.0, f64::NAN] {
        assert_eq!(fills.place(&dealt, progress), None);
        let wide_refusal = progress.is_nan().then_some(Refusal::Bend);
        for mode in modes {
            let layout = mode(fills, progress);
            assert_eq!(build(two, layout), Some(Refusal::Shares));
            assert_eq!(build(three, layout), wide_refusal);
        }
    }
    // More shares than a layout reads are not refused.
    assert_eq!(build(three, Layout::On(Chart::Line)), None);

    // A progress off the route.
    let caps = Chart::Disk.route(Chart::Sphere);
    let stays = Chart::Disk.route(Chart::Disk);
    for progress in [-0.125, 1.125, f64::NAN] {
        for route in [caps, stays] {
            assert_eq!(route.place(&dealt, progress), None);
            assert_eq!(route.together(progress), None);
            for mode in modes {
                assert_eq!(build(two, mode(route, progress)), Some(Refusal::Bend));
            }
        }
    }
    // A route with no legs has every progress on `[0, 1]`.
    assert_eq!(build(two, Layout::Along(stays, 0.7)), None);

    // A source picture deals what its own source does.
    let flat = Picture::even(
        COUNT,
        chains()[0].clone(),
        warps()[0],
        Layout::On(Chart::Disk),
    );
    let flat = flat.unwrap();
    assert_eq!(build(&flat, Layout::On(Chart::Sphere)), None);
    assert_eq!(build(&flat, Layout::On(Chart::Ball)), Some(Refusal::Shares));
}

/// A caller's own source: the order alone, or a claim to deal `self.1`.
struct Orders(u64, usize);

impl Source for Orders {
    fn deals(&self) -> usize {
        self.1
    }

    fn shares(&self, dot: u64) -> Result<[f64; 3], Refusal> {
        Ok([(dot as f64 + 0.5) / self.0 as f64, 0.0, 0.0])
    }
}

#[test]
fn a_callers_own_source_is_laid_and_one_share_alone_is_neither_carried_nor_warped() {
    let [_, mixed, _] = chains();
    let [_, axis, ..] = warps();
    let build =
        |deals, chart| Picture::new(Orders(COUNT, deals), mixed.clone(), axis, Layout::On(chart));
    let line = build(1, Chart::Line).unwrap();
    for dot in 0..COUNT {
        let order = (dot as f64 + 0.5) / COUNT as f64;
        assert_eq!(line.shares(dot), Ok([order, 0.0, 0.0]));
        assert_eq!(
            line.lay(dot).map(|(place, _)| place),
            Ok(Chart::Line.place(&[order]).unwrap())
        );
    }
    assert_eq!(build(1, Chart::Square).err(), Some(Refusal::Shares));
    // No share to lay, or more than a layout takes.
    for deals in [0, 4] {
        assert_eq!(build(deals, Chart::Line).err(), Some(Refusal::Shares));
    }
}

#[test]
fn a_picture_with_a_picture_for_its_source_moves_that_pictures_shares_further() {
    let [still, mixed, _] = chains();
    let [unwarped, axis, off, _] = warps();
    let route = Chart::Square.route(Chart::Ball);
    let layout = Layout::Together(route, 0.25);
    let first = Picture::even(COUNT, mixed.clone(), axis, layout).unwrap();
    assert_eq!(first.deals(), 3);

    // Nothing moved further: the same shares, so the same places.
    let same = Picture::new(&first, still, unwarped, layout).unwrap();
    // Moved again and laid out further along.
    let further = Chart::Ball.route(Chart::Torus);
    let layout = Layout::Along(further, 0.6);
    let second = Picture::new(&first, mixed.clone(), off, layout).unwrap();
    for dot in 0..COUNT {
        assert_eq!(bits(same.lay(dot)), bits(first.lay(dot)));
        let [a, b, order] = first.shares(dot).unwrap();
        let carried = [mixed.carry(a).unwrap(), mixed.carry(b).unwrap()];
        let moved = if carried[0] > 0.0 {
            off.fraction(carried[0]).unwrap()
        } else {
            carried[0]
        };
        let shares = [moved, carried[1], order];
        assert_eq!(second.shares(dot), Ok(shares));
        assert_eq!(
            second.lay(dot).map(|(place, _)| place),
            Ok(further.place(&shares, 0.6).unwrap())
        );
    }
}

#[test]
fn a_half_open_cap_continues_to_a_ball_without_restarting_on_a_chart() {
    let cap = Layout::Together(Chart::Disk.route(Chart::Sphere), 0.5);
    let ball = Layout::On(Chart::Ball);
    let cover = Cover::Three(COUNT);
    let [still, chain, _] = chains();
    let [identity, warp, ..] = warps();
    let source = Picture::new(cover, chain.clone(), warp, cap).unwrap();
    let target = Picture::new(cover, chain, warp, ball).unwrap();
    let route = Chart::Disk.route(Chart::Ball);
    for step in 0..=64 {
        let t = f64::from(step) / 64.0;
        let picture = source.clone().toward(ball, t).unwrap();
        // Same labels and time remaining, but restart on the flat disk
        // without transporting or warping the source shares a second time.
        let layout = Layout::Together(route, t);
        let restart = Picture::new(&source, still.clone(), identity, layout).unwrap();
        let shell = |cap| {
            Form::of(Chart::Disk)
                .bent(Bend::Cap, cap)
                .bent(Bend::Fill, t)
                .prepare()
                .unwrap()
        };
        let continued = shell(0.5 + t / 2.0);
        let fresh = shell(t);
        for dot in 0..COUNT {
            let shares = source.shares(dot).unwrap();
            let expected = continued.lay(&shares).unwrap();
            let restarted = restart.lay(dot).unwrap();
            assert_eq!(bits(Ok(restarted)), bits(Ok(fresh.lay(&shares).unwrap())));
            if dot == 7 && step <= 1 {
                assert_ne!(restarted.0, expected.0, "step {step}");
            }
            let actual = bits(picture.lay(dot));
            assert_eq!(actual, bits(Ok(expected)), "step {step}, dot {dot}");
            if step == 0 {
                assert_eq!(actual, bits(source.lay(dot)));
            } else if step == 64 {
                assert_eq!(actual, bits(target.lay(dot)));
                assert_eq!(actual, bits(Ok(restarted)));
            }
        }
    }
}

fn cubed_radius([x, y, z]: [f64; 3]) -> f64 {
    let radius = std::f64::consts::FRAC_2_SQRT_PI / 2.0;
    (x.hypot(y - radius).hypot(z) / radius).powi(3)
}

#[test]
fn fill_clock_from_one_mark_predicts_the_others_in_either_direction() {
    use morph::ring::Plastic;

    let amount = |clock| 1.0 - morph::split::shares(clock)[1].cbrt();
    let place = |dot, t| Bend::Fill.place(&cover::plastic(dot, 4), t).unwrap();
    let odds = |dot, s: f64| {
        let clock = LogScale::from_ln(s * Plastic::RHO.ln()).unwrap();
        let x = cubed_radius(place(dot, amount(clock)));
        (1.0 - x) / (x - cover::plastic(dot, 4)[2])
    };
    let half = scale(Plastic::RHO).fraction(0.5).unwrap();
    for s in [-2.5, 0.0, 2.5] {
        let read = odds(0, s);
        assert!((read - Plastic::RHO.powf(s)).abs() < 1e-12);
        for dot in 1..4 {
            assert!((read - odds(dot, s)).abs() < 1e-12);
            for (dt, step) in [(0.5, half), (-0.5, half.inverse())] {
                let next = scale(read).compose(step).unwrap();
                let predicted = cubed_radius(place(dot, amount(next)));
                let actual = odds(dot, s + dt);
                let v = cover::plastic(dot, 4)[2];
                assert!((predicted - (1.0 + v * actual) / (1.0 + actual)).abs() < 1e-13);
            }
        }
        let past = odds(1, s - 2.0) + odds(2, s - 3.0);
        let future = odds(1, s + 2.0).recip() + odds(2, s + 3.0).recip();
        assert!((past - read).abs() < 1e-12);
        assert!((future - read.recip()).abs() < 1e-12);
    }

    let [start, end] = [0.0, 1.0].map(|t| place(0, t));
    let linear = std::array::from_fn(|i| (start[i] + end[i]) / 2.0);
    let middle = cubed_radius(place(0, amount(LogScale::IDENTITY)));
    assert!((middle - 9.0 / 16.0).abs() < 1e-14);
    assert!((cubed_radius(linear) - 27.0 / 64.0).abs() < 1e-14);

    // Positions coincide at both extremes; the retained clocks can still return.
    for sign in [-1.0, 1.0] {
        let far = LogScale::from_ln(sign * 128.0).unwrap();
        let later = far.compose(half).unwrap();
        assert_eq!(place(0, amount(far)), place(0, amount(later)));
        let back = |s: LogScale| cubed_radius(place(0, amount(s.compose(far.inverse()).unwrap())));
        assert!(back(later) < back(far));
    }
}

#[test]
fn fill_clock_preserves_depth_cuts_until_the_skin_collapses_them() {
    use morph::partition::Partition;
    use morph::ring::Plastic;

    let face = |v, t| cubed_radius(Bend::Fill.place(&[0.375, 0.25, v], t).unwrap());
    let middle = 1.0 - 0.5_f64.cbrt();
    // Eighths of depth become sixteenths of ball volume at half occupancy.
    let cells = Partition::from_ends(&[1, 1, 2, 8]).unwrap();
    let image = |cell: std::ops::Range<u64>, t| {
        (!cell.is_empty()).then(|| [cell.start, cell.end].map(|i| face(i as f64 / 8.0, t)))
    };
    let [Some(left), None, Some(right), Some(last)] =
        [0, 1, 2, 3].map(|i| image(cells.range(i).unwrap(), middle))
    else {
        panic!("only the repeated cut has no image");
    };
    assert_eq!(cells.locate(1), Some((2, 0)));
    assert_eq!(left[1], right[0]);
    assert!((left[1] - 9.0 / 16.0).abs() < 1e-14);
    assert!((last[1] - 1.0).abs() < 1e-14);
    let [lo, hi] = image(0..2, middle).unwrap();
    assert!(lo < left[1] && left[1] < hi);
    let [other_lo, other_hi] = image(1..3, middle).unwrap();
    assert!(lo < other_lo && other_lo < hi && hi < other_hi);
    assert_eq!(image(0..2, 0.0), image(1..3, 0.0));
    assert_ne!(image(0..2, 1.0), image(1..3, 1.0));

    for angle in [0.0, 0.25, 0.75] {
        let skin = |v| Bend::Fill.place(&[angle, 0.25, v], 0.0).unwrap();
        assert_eq!(skin(0.0), skin(0.625));
    }

    // Refine the cell containing the mark, once on each side of the layout.
    for t in [0.0, middle, 0.5, 1.0] {
        let mut depth = [0.0, 1.0];
        let mut volume = depth.map(|v| face(v, t));
        assert!((volume[1] - 1.0).abs() < 1e-14);
        let occupied = 1.0 - (1.0 - t).powi(3);
        for n in 1..=16 {
            let q = Plastic::RHO.powi(-1 - n % 2);
            let cut = depth[0] + q * (depth[1] - depth[0]);
            let mapped = volume[0] + q * (volume[1] - volume[0]);
            assert!((face(cut, t) - mapped).abs() < 1e-14);
            let side = usize::from(cut > 0.125);
            depth[side] = cut;
            volume[side] = mapped;
            // Read the clock on this child in a shifted volume coordinate.
            let [lo, hi] = depth.map(|v| 3.0 * face(v, t) - 2.0);
            let width = hi - lo;
            let full = 3.0 * (depth[1] - depth[0]);
            if t > 0.0 && t < 1.0 {
                let odds = width / (full - width);
                assert!((odds - occupied / (1.0 - occupied)).abs() < 1e-8);
            }
            let span = volume[1].cbrt() - volume[0].cbrt();
            assert!(span <= (occupied * Plastic::RHO.powi(-n)).cbrt() + 1e-14);
        }
    }
}

fn fill_gains() -> [LogScale; 9] {
    use morph::cubic::{CubicStep, Orientation};

    let [a, b, unity, c, d] = [-2.0, -1.0, 0.0, 1.0, 2.0]
        .map(|q| CubicStep::new(q, Orientation::Forward).unwrap().scale());
    [
        a,
        b,
        unity,
        c,
        d,
        a.inverse(),
        b.inverse(),
        c.inverse(),
        d.inverse(),
    ]
}

#[test]
fn fill_clock_separate_gains_need_one_shared_cut() {
    let gains = fill_gains();
    let face = |v, clock| {
        let t = 1.0 - morph::split::shares(clock)[1].cbrt();
        cubed_radius(Bend::Fill.place(&[0.25, 0.75, v], t).unwrap())
    };
    let p = morph::ring::Plastic::RHO.powi(-2);
    let split = scale(p / (1.0 - p));
    for f in gains {
        for g in gains {
            let relative = f.compose(g.inverse()).unwrap();
            let edited = split.compose(relative).unwrap();
            let [left, right] = morph::split::shares(edited);
            let a = f.apply(p).unwrap();
            let b = g.apply(1.0 - p).unwrap();
            assert!((left - a / (a + b)).abs() < 1e-14);
            let original = edited.compose(relative.inverse()).unwrap();
            assert!((morph::split::shares(original)[0] - p).abs() < 1e-14);

            // Two independent global clocks disagree at the old common face.
            assert_eq!(face(p, f) == face(p, g), f == g);
            let [lo, cut, hi] = [0.0, left, 1.0].map(|v| face(v, relative));
            assert!((cut - lo - left * (hi - lo)).abs() < 1e-14);
            assert!((hi - cut - right * (hi - lo)).abs() < 1e-14);
        }
    }
}

#[test]
fn fill_clock_two_widths_predict_a_changed_step_without_the_original_depths() {
    let separate = |before: f64, now: f64, k: f64| {
        if before == 0.0 || now == 0.0 || k == 1.0 {
            return None;
        }
        let moving = (before.recip() - now.recip()) / (k - 1.0);
        Some((now.recip() - moving, moving))
    };
    let gains = fill_gains().map(|s| s.factor().unwrap());
    for (odds, [lo, hi]) in [(1.0, [0.0, 0.5]), (2.0, [0.25, 0.625])] {
        let width = |t| {
            let face = |v| cubed_radius(Bend::Fill.place(&[0.25, 0.75, v], t).unwrap());
            face(hi) - face(lo)
        };
        let read = |o: f64| width(1.0 - (1.0 + o).recip().cbrt());
        let before = read(odds);
        assert!((before - 0.25).abs() < 1e-14);
        assert_eq!(separate(before, before, 1.0), None);
        assert_eq!(separate(width(0.0), width(0.0), 2.0), None);
        let (_, stopped) = separate(width(1.0), width(1.0), 2.0).unwrap();
        assert_eq!(stopped, 0.0);
        // Exchange occupied and hollow roles. A second exchange cancels
        // the first only if their extra odds multipliers match.
        let exchange = |clock: LogScale, k| clock.inverse().compose(scale(k)).unwrap();
        let other = exchange(scale(odds), 1.0);
        let reflected = read(other.factor().unwrap());
        assert!((before + reflected - (hi - lo)).abs() < 1e-14);
        if odds == 1.0 {
            assert_eq!(before, reflected);
        } else {
            assert!(before > (hi - lo) / 2.0 && reflected < (hi - lo) / 2.0);
        }
        let first = exchange(scale(odds), 2.0);
        for m in [1.0, 2.0] {
            let second = exchange(first, m).factor().unwrap();
            assert!((read(second) - read(odds * m / 2.0)).abs() < 1e-14);
        }
        for k in gains {
            let now = read(odds * k);
            if k == 1.0 {
                assert_eq!(separate(before, now, k), None);
                continue;
            }
            let (fixed, moving) = separate(before, now, k).unwrap();
            assert!((fixed.recip() - (hi - lo)).abs() < 1e-13);
            assert!((fixed / moving - odds * k).abs() < 1e-12);
            let repeated = now.recip() + (now.recip() - before.recip()) / k;
            assert!((repeated.recip() - read(odds * k * k)).abs() < 1e-13);
            assert!((now - before) * (repeated.recip() - now) > 0.0);
            for m in gains.into_iter().chain([k.recip(), k.sqrt()]) {
                let predicted = (fixed + moving / m).recip();
                assert!((predicted - read(odds * k * m)).abs() < 1e-13);
            }
        }
    }
}

#[test]
fn fill_clock_equal_pixel_gaps_can_decide_opposite_volume_alarms() {
    let pixels = |v| {
        let dot = Bend::Fill.place(&[0.25, 0.75, v], 1.0).unwrap();
        (40.0 * cubed_radius(dot).cbrt()).round() as i32
    };
    // Include one pixel on either side of each measured face.
    for (depths, clears) in [([1, 8], false), ([27, 64], true)] {
        let [i, o] = depths.map(|v| pixels(f64::from(v) / 64.0));
        assert_eq!(o - i, 10);
        let least = (o - 1).pow(3) - (i + 1).pow(3);
        let most = (o + 1).min(40).pow(3) - (i - 1).pow(3);
        assert_eq!(4 * least >= 40_i32.pow(3), clears);
        assert_eq!(4 * most >= 40_i32.pow(3), clears);
    }
}

// Tighten each reading once. Select extremal histories by net odds gain.
fn fill_histories(
    k: f64,
    [p, q]: [f64; 2],
    [a, b]: [f64; 2],
) -> Option<impl Fn(f64) -> [(f64, f64); 2]> {
    let f = move |y| 1.0 + k * (y - 1.0);
    let inverse = move |z| 1.0 + (z - 1.0) / k;
    let a = a.max(inverse(p));
    let b = b.min(q);
    if a > b {
        return None;
    }
    let p = p.max(a);
    let q = q.min(f(b));
    Some(move |m: f64| {
        let pairs = if m > 1.0 {
            [(q.min(f(a)), a), (p.max(b), b)]
        } else if m >= k.recip() {
            [(p, a), (q, b)]
        } else {
            [(p, b.min(p)), (q, a.max(inverse(q)))]
        };
        pairs.map(|(z, y)| {
            let h = (z - y) / (k - 1.0);
            (y - h, h)
        })
    })
}

fn check_fill_history_extrema() {
    // Independently enumerate physical states in sixths. For integer bounds
    // and k = 2 or 3, every intersection lies on this grid.
    let ranges = || (1..=5).flat_map(|p| (p..=5).map(move |q| [p, q]));
    for k in [2, 3] {
        // m = 2/d: forward, now, interior, earlier, before both.
        let denominators = [1, 2, 1 + k, 2 * k, 4 * k];
        for [p, q] in ranges() {
            for [l, r] in ranges() {
                let mut extrema = [[i32::MAX, 0]; 5];
                for x in 6..=6 * r {
                    for h in 0..=6 * r - x {
                        if x + h >= 6 * l && (6 * p..=6 * q).contains(&(x + k * h)) {
                            for ([min, max], d) in extrema.iter_mut().zip(denominators) {
                                let next = 2 * x + d * h;
                                *min = (*min).min(next);
                                *max = (*max).max(next);
                            }
                        }
                    }
                }
                let earlier = [p, q].map(f64::from);
                let now = [l, r].map(f64::from);
                let Some(at) = fill_histories(f64::from(k), earlier, now) else {
                    assert_eq!(extrema[0][1], 0);
                    continue;
                };
                for (bounds, d) in extrema.into_iter().zip(denominators) {
                    let m = 2.0 / f64::from(d);
                    for ((c, h), n) in at(m).into_iter().zip(bounds) {
                        assert!((12.0 * (c + h / m) - f64::from(n)).abs() < 1e-12);
                    }
                }
            }
        }
    }
}

#[test]
fn fill_clock_two_histories_bound_forward_commands_but_not_a_reversal() {
    use morph::cubic::{CubicStep, Orientation};

    check_fill_history_extrema();
    let at = fill_histories(2.0, [4.0, 5.0], [2.5, 3.0]).unwrap();
    let [wide, narrow] = at(2.0);
    let placed = |(x, h): (f64, f64), m: f64| {
        let t = 1.0 - (h / (m * x + h)).cbrt();
        let face = |v| cubed_radius(Bend::Fill.place(&[0.25, 0.75, v], t).unwrap());
        face(1.0 / x) - face(0.0)
    };
    // Compare at equality in reciprocal units, not rounded Cartesian radii.
    let y = |(x, h): (f64, f64), m: f64| x + h / m;
    assert!(y(wide, 1.0) <= 2.5 && y(narrow, 1.0) > 2.5);
    assert!(y(wide, 1.0) > 2.0);
    let guarantee = |target: f64| {
        let (fixed, moving) = narrow;
        let margin = target.recip() - fixed;
        if margin >= moving {
            Some(1.0)
        } else if margin > 0.0 {
            Some(moving / margin)
        } else {
            None
        }
    };
    assert_eq!(guarantee(1.0 / 3.0), Some(1.0));
    assert_eq!(guarantee(0.4), Some(2.0));
    assert_eq!(guarantee(0.5), None);
    assert_eq!(y(narrow, 2.0), 2.5);
    let double = CubicStep::new(-1.75, Orientation::Reciprocal).unwrap();
    assert!((double.scale().factor().unwrap() - 2.0).abs() < 1e-14);
    let mut sufficient = fill_gains().into_iter().filter_map(|gain| {
        let m = gain.factor().unwrap();
        (m >= 1.0 && y(narrow, m) <= 2.5).then_some(m)
    });
    let only = sufficient.next().unwrap();
    assert!((only * only * (only - 2.0) - 1.0).abs() < 1e-13);
    assert_eq!(sufficient.next(), None);
    for m in [0.5, 1.0, 2.0, only] {
        for state in [wide, narrow] {
            assert!((placed(state, m) - y(state, m).recip()).abs() < 1e-14);
        }
    }
    // Undoing only the advance keeps the original extrema valid. Rewinding
    // to the first reading, both would give 1/4 and miss a possible 1/5.
    for state in [wide, narrow] {
        assert!((placed(state, 0.5) - 0.25).abs() < 1e-14);
    }
    for (m, limits) in [
        (2.0 / 3.0, [3.25, 4.0]),
        (0.5, [4.0, 5.0]),
        (1.0 / 3.0, [5.0, 7.0]),
    ] {
        for (state, limit) in at(m).into_iter().zip(limits) {
            assert_eq!(y(state, m), limit);
            assert!((placed(state, m) - limit.recip()).abs() < 1e-14);
        }
    }
}

#[test]
fn fill_clock_a_frozen_pattern_reads_a_whole_load_until_clocks_separate() {
    // Three rays, including one with a gap. Take the same volume reading
    // from the measured radial spans in different dimensions.
    for d in [1, 2, 3, 8, 16] {
        let image = |clock| {
            let [a, b] = morph::split::shares(clock);
            let radius = |v: f64| (b + a * v).powf(1.0 / f64::from(d));
            let span = |l, r| radius(r).powi(d) - radius(l).powi(d);
            [
                span(0.125, 0.375) + span(0.625, 0.875),
                span(0.0, 0.25),
                span(0.25, 1.0),
            ]
        };
        let first = image(LogScale::IDENTITY);
        let sum = first.iter().sum::<f64>();
        let probe = first.map(|v| v / sum);
        for clock in fill_gains() {
            let moved = image(clock);
            let total = moved.iter().sum::<f64>();
            let mut score = 0.0;
            for (p, width) in probe.into_iter().zip(moved) {
                assert!((p - width / total).abs() < 1e-13);
                score += p * width;
            }
            // Full widths 1/2, 1/4, 3/4 weighted by 1/3, 1/6, 1/2.
            assert!((score - 7.0 / 12.0 * morph::split::shares(clock)[0]).abs() < 1e-13);
        }
    }
}

#[test]
fn fill_clock_mixed_rays_reverse_the_guarantee_between_measurements() {
    let image = |rays: [(f64, f64); 2], gain: f64| {
        rays.map(|(depth, odds)| {
            let t = 1.0 - morph::split::shares(scale(odds * gain))[1].cbrt();
            let face = |v| cubed_radius(Bend::Fill.place(&[0.25, 0.75, v], t).unwrap());
            face(depth) - face(0.0)
        })
    };
    let mixed = [(1.0, 0.5), (0.5, 2.0)];
    let common = [(9.0 / 13.0, 13.0 / 14.0); 2];
    let score = |[x, y]: [f64; 2]| (x + y) / 2.0;
    for load in [common, mixed] {
        for width in image(load, 1.0) {
            assert!((width - 1.0 / 3.0).abs() < 1e-14);
        }
        assert!((score(image(load, 2.0)) - 9.0 / 20.0).abs() < 1e-14);
    }
    let [x, y] = image(mixed, 2.0);
    assert!((x - 0.5).abs() < 1e-14 && (y - 0.4).abs() < 1e-14);
    let now = score([x, y]).recip();
    let change = score(image(mixed, 1.0)).recip() - now;
    for (m, expected, actual) in [
        (2.0, 6.0 / 11.0, 5.0 / 9.0),
        (2.0 / 3.0, 18.0 / 47.0, 21.0 / 55.0),
        (1.0 / 3.0, 9.0 / 34.0, 15.0 / 56.0),
    ] {
        let forecast = (now + change * (1.0 / m - 1.0)).recip();
        let observed = score(image(mixed, 2.0 * m));
        assert!((forecast - expected).abs() < 1e-14);
        assert!((forecast - score(image(common, 2.0 * m))).abs() < 1e-14);
        assert!((observed - actual).abs() < 1e-14);
        if m > 0.5 && m < 1.0 {
            let target = 13.0 / 34.0;
            assert!(forecast > target && observed < target);
        } else {
            assert!(forecast < observed);
        }
    }
}

#[test]
fn fill_clock_needs_more_than_both_visible_faces_to_continue() {
    let cells = [(1.0, [0.0, 0.5]), (2.0, [0.25, 0.625])];
    let lift = |a: f64, [x, y]: [f64; 2]| {
        let b = 1.0 - a;
        [b, a, x - b, y - b]
    };
    let lifted = cells.map(|(odds, _)| lift(odds / (1.0 + odds), [0.5, 0.75]));
    let advance = |[b, a, p, q]: [f64; 4], k: f64| [b, k * a, k * p, k * q];
    let faces = |[b, a, p, q]: [f64; 4]| [(b + p) / (b + a), (b + q) / (b + a)];
    let fraction = morph::ring::Plastic::RHO.powi(-2);
    for ((odds, [lo, hi]), line) in cells.into_iter().zip(lifted) {
        let cut = lo + fraction * (hi - lo);
        for gain in fill_gains() {
            let m = gain.factor().unwrap();
            let [occupied, hollow] = morph::split::shares(scale(odds).compose(gain).unwrap());
            let t = 1.0 - hollow.cbrt();
            let face = |v| cubed_radius(Bend::Fill.place(&[0.25, 0.75, v], t).unwrap());
            let placed = [lo, cut, hi].map(face);
            for s in [1.0, -3.0] {
                let moved = advance(line.map(|v| s * v), m);
                let [b, a, p, q] = moved;
                let [x, y] = faces(moved);
                assert!((a / (b + a) - occupied).abs() < 1e-14);
                assert!((p / a - lo).abs() < 1e-14);
                assert!((q / a - hi).abs() < 1e-14);
                for (actual, predicted) in placed.into_iter().zip([x, x + fraction * (y - x), y]) {
                    assert!((actual - predicted).abs() < 1e-14);
                }
                // Switch to width units without recovering either address.
                let fixed = a / (q - p);
                let moving = b / (q - p);
                assert!(((fixed + moving).recip() - (placed[2] - placed[0])).abs() < 1e-14);
                let restored = advance(lift(occupied, [x, y]), 1.0 / m);
                for (actual, original) in faces(restored).into_iter().zip([0.5, 0.75]) {
                    assert!((actual - original).abs() < 1e-14);
                }
            }
        }
    }
    // Collapse destroys the layer addresses. A full ball retains them.
    for a in [0.0, 1.0] {
        let images = cells.map(|(_, bounds)| lift(a, bounds.map(|v| 1.0 - a + a * v)));
        assert_eq!(images[0] == images[1], a == 0.0);
        for image in images {
            assert_eq!(faces(advance(image, 2.0)), faces(image));
        }
    }
    let moved = lifted.map(|cell| advance(cell, 2.0));
    let inside = moved.map(|[b, a, p, _]| 8.0 * (b + p) < 3.0 * (b + a));
    assert_eq!(inside, [true, false]);
    for ((odds, bounds), cell) in cells.into_iter().zip(moved) {
        let t = 1.0 - (1.0 + 2.0 * odds).recip().cbrt();
        for (v, expected) in bounds.into_iter().zip(faces(cell)) {
            let x = cubed_radius(Bend::Fill.place(&[0.25, 0.75, v], t).unwrap());
            assert!((x - expected).abs() < 1e-14);
        }
        assert_eq!(faces(advance(cell, 0.5)), [0.5, 0.75]);
    }
}

#[test]
fn the_core_alarm_needs_depth_even_when_both_endpoints_agree() {
    // Two equal-mass pairs on one ray, with the same mean volume share.
    const DEPTHS: [f64; 4] = [0.125, 0.875, 0.625, 0.375];
    #[derive(Clone)]
    struct Ray;
    impl Source for Ray {
        fn deals(&self) -> usize {
            3
        }

        fn shares(&self, dot: u64) -> Result<[f64; 3], Refusal> {
            Ok([0.375, 0.25, DEPTHS[dot as usize]])
        }
    }

    let sphere = Layout::On(Chart::Sphere);
    let ball = Layout::On(Chart::Ball);
    let [_, chain, _] = chains();
    let warp = warps()[2];
    let full = Picture::new(Ray, chain.clone(), warp, ball).unwrap();
    let skin = full.clone().toward(sphere, 1.0).unwrap();
    let back = skin.clone().toward(ball, 1.0).unwrap();
    for dot in 0..4 {
        assert_eq!(skin.lay(dot).unwrap(), skin.lay(0).unwrap());
        assert_eq!(back.lay(dot).unwrap(), full.lay(dot).unwrap());
    }
    // A new sphere picture deals only two shares. It cannot resume this fill.
    let fresh = Picture::even(4, chain, warp, sphere).unwrap();
    assert_eq!(fresh.toward(ball, 1.0).err(), Some(Refusal::Shares));

    for (t, alarms) in [
        (0.0_f64, [false, false]),
        (1.0 / 3.0, [true, false]),
        (0.5, [true, true]),
        (1.0, [true, true]),
    ] {
        let h = (1.0 - t).powi(3);
        for frame in [
            full.clone().toward(sphere, 1.0 - t).unwrap(),
            skin.clone().toward(ball, t).unwrap(),
        ] {
            // Read the actual positions, not the shares used to predict them.
            let u = [0, 1, 2, 3].map(|dot| cubed_radius(frame.lay(dot).unwrap().0));
            for (actual, v) in u.into_iter().zip(DEPTHS) {
                assert!((actual - (h + (1.0 - h) * v)).abs() < 1e-14);
            }
            assert!((u[0] + u[1] - (u[2] + u[3])).abs() < 1e-14);
            let inside = |a: f64, b: f64| a.min(b) < 0.5;
            assert_eq!([inside(u[0], u[1]), inside(u[2], u[3])], alarms);
        }
    }
}

#[test]
fn the_core_alarm_can_change_size_but_a_new_quota_can_need_a_new_depth() {
    use morph::partition::Partition;
    use morph::ring::Plastic;

    let ball = Layout::On(Chart::Ball);
    let sphere = Layout::On(Chart::Sphere);
    let [_, chain, _] = chains();
    let full = Picture::even(4, chain, warps()[2], ball).unwrap();
    let skin = full.clone().toward(sphere, 1.0).unwrap();
    let loads = [[2, 0, 3, 2], [2, 0, 0, 5]];
    // One lookup per requested quota, outside the frame loop.
    let depths = loads.map(|units| {
        let mut total = 0;
        let ends = units.map(|n| {
            total += n;
            total
        });
        let mass = Partition::from_ends(&ends).unwrap();
        [1, 2, 3, 4, 5, 6, 7, 8].map(|k| {
            let (dot, _) = mass.locate(k - 1)?;
            Some(skin.shares(dot as u64).unwrap()[2])
        })
    });
    let enough = |depth: Option<f64>, occupied: f64, core: f64| {
        depth.is_some_and(|v| occupied * (1.0 - v) > 1.0 - core)
    };
    // At the exact cut, decide from the share, not rounded Cartesian radii.
    let cut = 43.0_f64 / 64.0;
    assert!(!enough(depths[0][4], 0.875, cut));
    assert!(enough(depths[0][4], 0.875, cut.next_up()));
    assert_eq!(
        depths[0][4].unwrap().min(0.5),
        depths[1][4].unwrap().min(0.5)
    );

    // The conjugate has real part −ρ/2 and modulus 1/√ρ.
    let rho = Plastic::RHO;
    let turn = std::f64::consts::TAU / (-rho * rho.sqrt() / 2.0).acos();
    let area = rho.powf(-turn);
    assert!(area < 0.5);
    let after_turn = 1.0 - (1.0 - area).cbrt();
    for (t, core, expected) in [
        (1.0, 0.5, [2, 2]),
        (after_turn, 0.5, [0, 0]),
        (0.0, 0.75, [0, 0]),
        (0.5, 0.5, [2, 2]),
        (0.5, 0.75, [5, 2]),
        (1.0, 0.9, [7, 7]),
    ] {
        let occupied = Bend::Fill.stretch(&[0.5; 3], t).unwrap();
        for frame in [
            full.clone().toward(sphere, 1.0 - t).unwrap(),
            skin.clone().toward(ball, t).unwrap(),
        ] {
            let inside = [0, 1, 2, 3].map(|dot| cubed_radius(frame.lay(dot).unwrap().0) < core);
            let counts = loads.map(|units| {
                units
                    .into_iter()
                    .zip(inside)
                    .filter_map(|(n, yes)| yes.then_some(n))
                    .sum::<u64>()
            });
            assert_eq!(counts, expected);
            for (saved, count) in depths.iter().zip(counts) {
                for (rank, &depth) in saved.iter().enumerate() {
                    assert_eq!(enough(depth, occupied, core), (rank as u64) < count);
                }
            }
        }
    }
}

// The instrument retains the depths. Its caller sees only the volume
// outside the fifth unit's radius for each of the two loads above.
fn fifth_unit_readings() -> impl Fn(f64) -> [f64; 2] {
    let ball = Layout::On(Chart::Ball);
    let [_, chain, _] = chains();
    let full = Picture::even(4, chain, warps()[2], ball).unwrap();
    let skin = full.toward(Layout::On(Chart::Sphere), 1.0).unwrap();
    move |occupied: f64| {
        let t = 1.0 - (1.0 - occupied).cbrt();
        let frame = skin.clone().toward(ball, t).unwrap();
        [2, 3].map(|dot| 1.0 - cubed_radius(frame.lay(dot).unwrap().0))
    }
}

#[test]
fn plastic_delays_recover_the_core_alarm_from_readings_but_not_from_alarm_bits() {
    let read = fifth_unit_readings();
    let occupied = 7.0 / 8.0; // Half fill, between whole plastic ticks.
    let earlier = read(occupied);
    assert_eq!(earlier.map(|d| d > 0.25), [true, false]);
    for (d, start) in earlier.into_iter().zip(read(1.0)) {
        assert!((d - occupied * start).abs() < 1e-14);
    }
    for delays in [[2, 3], [1, 5]] {
        let [left, right] = delays.map(|j| read(occupied * morph::ring::Plastic::RHO.powi(-j)));
        for ((a, b), d) in left.into_iter().zip(right).zip(earlier) {
            assert!(a < 0.25 && b < 0.25);
            assert!((a + b - d).abs() < 1e-14);
            assert_eq!(a + b > 0.25, d > 0.25);
        }
    }
}

#[test]
fn a_safe_probe_identifies_both_loads_but_only_one_core_alarm_is_reachable() {
    let p = 1.0 - 0.75;
    // At depth zero the probe touches the cut. Move slightly beyond it,
    // far enough to distinguish the two radii after Cartesian rounding.
    let innermost = |a: f64| {
        let t = 1.0 - (1.0 - a).cbrt();
        1.0 - cubed_radius(Bend::Fill.place(&[0.5, 0.5, 0.0], t).unwrap())
    };
    assert!((innermost(p) - p).abs() < 1e-14);
    assert!(innermost(p + 1e-8) > p);

    let read = fifth_unit_readings();
    let measured = read(p);
    assert!(measured.iter().all(|&d| d < p));
    for (d, expected) in measured.into_iter().zip([3.0 / 32.0, 1.0 / 32.0]) {
        assert!((d - expected).abs() < 1e-14);
    }
    // Only quarter-volume stops are allowed. Equality never fires.
    let steer = |d: f64| [0.5, 0.75, 1.0].into_iter().find(|&b| b * d > p * p);
    assert_eq!(steer(p * p), None);
    let [Some(command), None] = measured.map(steer) else {
        panic!("expected one reachable alarm, measured {measured:?}");
    };
    assert!(read(command - 0.25)[0] < p);
    assert!(read(command)[0] > p);
    assert!(read(1.0)[1] < p);

    // Squared flow integrated over constant-speed legs to and from the probe.
    let costs = |time: f64| {
        let first = p * p / time;
        [first + (command - p).powi(2) / (1.0 - time), first]
    };
    let on_path = costs(p / command);
    assert!((on_path[0] - 9.0 / 16.0).abs() < 1e-14);
    assert!((on_path[1] - 3.0 / 16.0).abs() < 1e-14);
    assert_eq!(costs(0.5), [5.0 / 8.0, 1.0 / 8.0]);
}

#[test]
fn continuing_checks_the_target_width_and_both_progress_values() {
    let flat = Picture::even(
        COUNT,
        chains()[0].clone(),
        warps()[0],
        Layout::On(Chart::Disk),
    )
    .unwrap();
    let short = flat.clone().toward(Layout::On(Chart::Ball), 0.0);
    assert_eq!(short.err(), Some(Refusal::Shares));
    let fills = Chart::Disk.route(Chart::Ball);
    for mode in [Layout::Along, Layout::Together] {
        for bad in [f64::NAN, -0.5, 1.5] {
            let bad_frame = flat.clone().toward(mode(fills, bad), 0.0);
            assert_eq!(bad_frame.err(), Some(Refusal::Shares));
            let bad_motion = flat.clone().toward(mode(fills, 0.0), bad);
            assert_eq!(bad_motion.err(), Some(Refusal::Shares));
        }
    }
    let route = Chart::Disk.route(Chart::Sphere);
    for bad in [f64::NAN, -0.5, 1.5] {
        let frame = flat.clone().toward(Layout::Together(route, bad), 0.0);
        assert_eq!(frame.err(), Some(Refusal::Bend));
        let motion = flat.clone().toward(Layout::Together(route, 0.5), bad);
        assert_eq!(motion.err(), Some(Refusal::Bend));
    }
}

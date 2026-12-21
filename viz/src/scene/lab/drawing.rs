use super::*;
use crate::scene::{direct, spin};
use morph::partition::Partition;

mod report;

struct Layout {
    lab: Lab,
    route: bend::Route,
    leg: usize,
    amount: f64,
    frame: Frame,
    bounds: [f64; 6],
    chart: Chart,
    aligned: bool,
    mirrors: Option<bend::MirrorDisk>,
    strengths: [f64; 2],
}

impl Layout {
    fn new(lab: Lab, route: bend::Route, leg: usize, amount: f64) -> Result<Self, Refusal> {
        let share = lab.share.clamp(0.0, 1.0);
        let strengths = [0.25 * (1.0 - share), 0.25 * share];
        let mirrors = match lab.bends {
            Bends::Mirrors => {
                Some(bend::MirrorDisk::new(strengths[0], strengths[1]).ok_or(Refusal::Bend)?)
            }
            _ => None,
        };
        let chart = if mirrors.is_some() {
            Chart::Disk
        } else {
            lab.chart
        };
        let aligned = match lab.bends {
            Bends::Straight(_) => true,
            Bends::Via(path) => !path.sweep,
            _ => false,
        };
        let (frame, bounds) = match lab.bends {
            Bends::Via(path) if path.sweep => {
                let mut from = routed(chart);
                let mut bounds = [f64::INFINITY; 6];
                bounds[3..].fill(f64::NEG_INFINITY);
                let mut frame = None;
                for (index, &stop) in path.ends().iter().enumerate() {
                    let to = routed(stop);
                    let (extent, prepare) = Frame::leg(from, to);
                    for i in 0..3 {
                        bounds[i] = bounds[i].min(extent[i]);
                        bounds[i + 3] = bounds[i + 3].max(extent[i + 3]);
                    }
                    if index == leg {
                        frame = prepare(amount);
                    }
                    from = to;
                }
                (frame.ok_or(Refusal::Bend)?, bounds)
            }
            Bends::Straight(_) | Bends::Via(_) => {
                let (frame, mut bounds) = Frame::straight(&route, amount);
                if let Bends::Via(path) = lab.bends {
                    for end in path.charts(chart) {
                        for (i, r) in direct::extent(end).into_iter().enumerate() {
                            bounds[i] = bounds[i].min(-r);
                            bounds[i + 3] = bounds[i + 3].max(r);
                        }
                    }
                }
                (frame, bounds)
            }
            Bends::Together(_) => {
                Frame::sweep(&route, amount, lab.fixed_width).ok_or(Refusal::Bend)?
            }
            _ => (
                Frame::Standard(
                    bend::Form::of(route.from())
                        .prepare()
                        .ok_or(Refusal::Bend)?,
                ),
                route.bounds(),
            ),
        };
        Ok(Self {
            lab,
            route,
            leg,
            amount,
            frame,
            bounds,
            chart,
            aligned,
            mirrors,
            strengths,
        })
    }

    // Only a resting chart, or an unmodified endpoint, has canonical spacing.
    fn stands(&self) -> Option<bend::Chart> {
        if self.lab.bends == Bends::Cantor || self.lab.shell_pair() {
            None
        } else if self.route.legs().is_empty() || self.amount == 0.0 {
            Some(self.route.from())
        } else if self.amount == 1.0 {
            Some(self.route.to())
        } else {
            None
        }
    }

    fn round_axes(&self) -> [bool; 3] {
        use bend::Chart::{Ball, Bowl, Circle, Cylinder, Disk, Sphere};
        if matches!(self.lab.bends, Bends::Via(_)) {
            return [false; 3];
        }
        match (self.route.from(), self.route.to()) {
            (Ball | Sphere, Ball | Sphere) => [true; 3],
            (Disk, Disk) | (Bowl, Bowl) => [false, !self.aligned, self.aligned],
            (Circle, Circle) | (Cylinder, Cylinder) => [false, false, true],
            _ => [false; 3],
        }
    }
}

struct Deal {
    source: Source,
    count: u64,
    rays: bool,
    own: bool,
    disk: bool,
    golden: Option<&'static cover::Powers<2>>,
    pair: Option<cover::Powers<3>>,
    stepped: Option<[u64; 2]>,
}

impl Deal {
    fn shares(&self, walked: &[[f64; 3]], i: u64) -> ([f64; 3], f64) {
        let Self {
            source,
            count,
            golden,
            pair,
            stepped,
            ..
        } = self;
        if let Some(powers) = golden {
            let [a, order] = powers.dot(i, *count);
            ([a, 0.0, 0.0], order)
        } else if let Some(powers) = pair {
            let [a, b, order] = powers.dot(i, *count);
            ([a, b, 0.0], order)
        } else if let Some(steps) = stepped {
            let [_, order] = GOLDEN_POWERS.dot(i, *count);
            let [a, b] = steps.map(|step| top_bits(i.wrapping_mul(step)));
            ([a, b, 0.0], order)
        } else if let Source::Volume(rule) = source {
            let [a, b, volume] = rule.dot(i, *count);
            ([a, b, 0.0], volume)
        } else {
            let [around, height, order] = walked_dot(walked, i);
            ([around, height, 0.0], order)
        }
    }
}

// An index past the count sits at the equator's seam.
fn walked_dot(walked: &[[f64; 3]], i: u64) -> [f64; 3] {
    usize::try_from(i)
        .ok()
        .and_then(|i| walked.get(i))
        .copied()
        .unwrap_or([0.0, 0.5, 0.5])
}

struct Transform {
    chain: Chain,
    warp: arc::ProjectiveWarp,
    strength: f64,
    width: usize,
}

impl Transform {
    fn warped(&self, u: f64) -> f64 {
        // At a gathering's end, the turn facing it has no image: keep its place.
        self.warp
            .turn(u)
            .map_or(u, |turn| turn.rem_euclid(1.0).abs())
    }

    fn carry(&self, mut u: [f64; 3]) -> Result<[f64; 3], Refusal> {
        for share in &mut u[..self.width] {
            *share = self.chain.carry(*share).ok_or(Refusal::Steps)?;
        }
        u[0] = self.warped(u[0]);
        Ok(u)
    }

    fn place(&self, layout: &Layout, u: [f64; 3], arrival: f64) -> Result<[f32; 3], Refusal> {
        let disk = [u[0], if self.width == 1 { arrival } else { u[1] }];
        let [a, b] = match &layout.mirrors {
            Some(law) => law.shares(disk).ok_or(Refusal::Bend)?,
            None => disk,
        };
        let coords = [a, b, arrival];
        let at = if layout.lab.bends == Bends::Cantor {
            bend::cantor(coords).ok_or(Refusal::Bend)?.0
        } else {
            layout.frame.place(coords).ok_or(Refusal::Bend)?
        };
        Ok(at.map(|v| v as f32))
    }
}

struct Coloring<'a> {
    shares: Option<Partition<'a>>,
    paint: Paint,
    winding: Winding,
    total: u64,
    levels: usize,
    cells: usize,
}

impl<'a> Coloring<'a> {
    fn new(shares: Option<Partition<'a>>, params: &Params, paint: Paint, depth: usize) -> Self {
        let levels = match paint {
            Paint::Arrival | Paint::Crowded | Paint::Spin => 0,
            Paint::Owner => 1,
            Paint::Pair => 2,
            Paint::Nested => depth,
        };
        Self {
            shares,
            paint,
            winding: Winding::at(params.lab.mix),
            total: params.total,
            levels,
            cells: if shares.is_some() {
                params.weights.len()
            } else {
                0
            },
        }
    }

    fn address(&self, position: u64) -> (usize, u64) {
        let key = self.winding.wind(position);
        self.shares.map_or((0, 0), |shares| {
            shares
                .locate(turn::rank(key, self.total))
                .expect("rank lies below a nonzero total, the last end")
        })
    }

    // The cell's own stretch is recut by the same weights.
    fn within(&self, (cell, offset): (usize, u64)) -> (usize, u64) {
        let Some(shares) = self.shares else {
            return (0, 0);
        };
        let span = shares
            .range(cell)
            .map_or(1, |range| range.end - range.start);
        let rank = (u128::from(offset) * u128::from(self.total) / u128::from(span)) as u64;
        shares
            .locate(rank)
            .expect("an offset's rank lies below the total")
    }

    fn owners(&self, turns: [u64; 2]) -> [usize; DEEPEST] {
        let mut path = [0; DEEPEST];
        match self.paint {
            Paint::Arrival | Paint::Crowded | Paint::Spin => {}
            Paint::Owner => path[0] = self.address(turns[0]).0,
            Paint::Pair => [path[0], path[1]] = turns.map(|turn| self.address(turn).0),
            Paint::Nested => {
                let mut at = self.address(turns[0]);
                path[0] = at.0;
                for cell in &mut path[1..self.levels] {
                    at = self.within(at);
                    *cell = at.0;
                }
            }
        }
        path
    }

    fn products(&self) -> Vec<f64> {
        let widths = self.shares.map(fractions).unwrap_or_default();
        (0..self.levels).fold(vec![1.0], |above, _| {
            (0..above.len() * self.cells)
                .map(|path| above[path % above.len()] * widths[path / above.len()])
                .collect()
        })
    }
}

fn paint_dots(
    scene: &mut Scene,
    params: &Params,
    layout: &Layout,
    transform: &Transform,
    deal: &Deal,
    started: Option<f64>,
) -> Result<(spin::Sums, usize, Winding), Refusal> {
    let paint = params.lab.painted();
    let shares = match paint {
        Paint::Arrival | Paint::Crowded | Paint::Spin => None,
        Paint::Owner | Paint::Pair | Paint::Nested => {
            Some(cells(&mut scene.ends, &params.weights, params.total)?)
        }
    };
    scene.watch.stop(started);
    let depth = layout.lab.depth.clamp(1, DEEPEST as u32) as usize;
    let coloring = Coloring::new(shares, params, paint, depth);
    scene
        .drift
        .reset(&coloring.products())
        .ok_or(Refusal::Weights)?;
    scene.points.reserve(len(deal.count));
    let points = &mut scene.points;
    let drift = &mut scene.drift;
    let walked = &scene.walked.dots;
    // Use the chart's rim without reflecting the complex plane. Ranks only color.
    let rim = deal.disk.then(|| layout.route.bounds()[3]);
    let mut spin = spin::Sums::default();
    scene.watch.chunked(
        deal.count,
        |i| {
            if let Some(r) = rim {
                let [x, y, _] = walked_dot(walked, i);
                let ranks = [x, y].map(|v| ((v + 1.0) * (WHOLE / 2.0)) as u64);
                return Ok((
                    coloring.owners(ranks),
                    [(x * r) as f32, 0.0, (-y * r) as f32],
                ));
            }
            let (u, order) = deal.shares(walked, i);
            let turns = if deal.own {
                [u[0], u[1]].map(|share| (share * WHOLE) as u64)
            } else {
                deal.source.turns(i)
            };
            let u = transform.carry(u)?;
            Ok((coloring.owners(turns), transform.place(layout, u, order)?))
        },
        |i, called| {
            let (path, [x, y, z]) = called?;
            let color = match coloring.paint {
                Paint::Arrival => ramp(i, deal.count),
                Paint::Crowded => CROWDING[0],
                Paint::Spin => spin.paint(x, y, z),
                paint => {
                    let path = &path[..coloring.levels];
                    let n = coloring.cells;
                    let index = path.iter().rev().fold(0, |index, &cell| index * n + cell);
                    drift.receive(index).ok_or(Refusal::Cells)?;
                    match paint {
                        Paint::Pair => shade(path[0], path[1], n),
                        _ => blend(path),
                    }
                }
            };
            push(points, x, y, z, color);
            Ok(())
        },
    )?;
    Ok((spin, coloring.cells, coloring.winding))
}

fn walk(
    scene: &mut Scene,
    source: Source,
    count: u64,
    rays: bool,
    needed: bool,
) -> Result<(), Refusal> {
    let walked = &mut scene.walked;
    let walk = needed.then_some((source, count));
    if walked.of == walk {
        return Ok(());
    }
    // The clock cover deals sequentially, so retain it until its source or count changes.
    walked.of = None;
    walked.dots.clear();
    let dots = &mut walked.dots;
    match source {
        _ if walk.is_none() => *dots = Vec::new(),
        Source::PlasticDisk => {
            let n = u32::try_from(count).map_err(|_| Refusal::Window)?;
            let places = scene
                .watch
                .time(|| plastic_disk(n))
                .ok_or(Refusal::Window)?;
            dots.extend(places.into_iter().map(|dot| {
                let [x, y] = dot.place;
                [x, y, 0.0]
            }));
        }
        _ if let Some(rests) = source.rests(rays) => {
            let cover = cover::rests(rests?, count).ok_or(Refusal::Clocks)?;
            scene.watch.time(|| dots.extend(cover));
        }
        _ => scene.watch.time(|| dots.extend(cover::crystal(count))),
    }
    walked.of = walk;
    Ok(())
}

fn landmarks(
    scene: &mut Scene,
    layout: &Layout,
    transform: &Transform,
    deal: &Deal,
) -> Result<(), Refusal> {
    let count = deal.count;
    for i in [0, count.saturating_sub(1)] {
        if deal.disk {
            if i < count {
                let at = i as usize * STRIDE;
                let xyz = scene.points[at..at + 3].try_into().unwrap();
                put(&mut scene.labels, xyz, format!("dot {i}"));
            }
            continue;
        }
        let (u, order) = deal.shares(&scene.walked.dots, i);
        put(
            &mut scene.labels,
            transform.place(layout, transform.carry(u)?, order)?,
            format!("turn {i}"),
        );
    }
    // Halfway along the other channels keeps the seam clear of the first turn.
    let seams = [(0.0, "| 0", Side::Right), (1.0, "1", Side::Left)];
    for (seam, text, side) in seams.into_iter().filter(|_| !deal.disk) {
        scene.labels.push(Label {
            at: transform.place(layout, [seam, 0.5, 0.5], 0.5)?,
            text: text.to_string(),
            side,
        });
    }
    Ok(())
}

fn crowd(scene: &mut Scene, paint: Paint, aligned: bool, stands: Option<bend::Chart>) {
    let points = &mut scene.points;
    scene.crowded = stands
        .filter(|&chart| paint == Paint::Crowded && spacing_limit(chart).is_some())
        .and_then(|chart| {
            scene
                .watch
                .time(|| spacing::crowded(chart, aligned, points))
        })
        .map(|marks| {
            let mut total = 0;
            for (dot, mark) in points.chunks_exact_mut(STRIDE).zip(marks) {
                if mark {
                    dot[3..].copy_from_slice(&CROWDING[1]);
                    total += 1;
                }
            }
            total
        });
}

fn set_spacing(
    scene: &mut Scene,
    layout: &Layout,
    deal: &Deal,
    transform: Transform,
    stands: Option<bend::Chart>,
) {
    let Some(chart) = stands.filter(|&chart| spacing_fits(chart, deal.count)) else {
        scene.spacing = None;
        return;
    };
    let placement = Placement {
        chart,
        aligned: layout.aligned,
        source: deal.source,
        rays: deal.rays,
        count: deal.count,
        chain: transform.chain,
        warp: transform.strength,
    };
    if scene
        .spacing
        .as_ref()
        .is_none_or(|s| s.placement != placement)
    {
        scene.spacing = Some(Spacing {
            placement,
            status: Status::Unread,
        });
    }
}

pub(super) fn draw(scene: &mut Scene, params: &Params) -> Result<(), Refusal> {
    let mut lab = params.lab;
    let source = lab.source;
    let disk = source == Source::PlasticDisk;
    if disk {
        if lab.chart != Chart::Disk || lab.bends != Bends::Stay {
            return Err(Refusal::FixedDisk);
        }
        lab.warp = 0.5;
    }
    if let Source::Cubic(Err(reason)) | Source::Rests(Err(reason)) = source {
        return Err(reason);
    }
    let (route, leg, amount) = lab.active();
    let rays = match lab.bends {
        Bends::Via(_) => lab.rays(),
        _ => source.lacks(route.reads()),
    };
    let own = rays
        || matches!(
            source,
            Source::Crystal | Source::FourteenRests | Source::Rests(_)
        );
    walk(scene, source, params.count, rays, own || disk)?;
    let layout = Layout::new(lab, route, leg, amount)?;
    let started = scene.watch.start();
    let chain = if disk {
        Chain::new([], 0.0).ok_or(Refusal::Steps)?
    } else {
        lab.transport(&params.steps)?
    };
    let strength = warp_at(lab.warp);
    let warp = arc::ProjectiveWarp::new(1.0 + strength, 1.0 - strength).ok_or(Refusal::Warp)?;
    let transform = Transform {
        chain,
        warp,
        strength,
        width: if own { 2 } else { source.width() },
    };
    let deal = Deal {
        source,
        count: params.count,
        rays,
        own,
        disk,
        golden: (source == Source::Golden && !rays).then(|| LazyLock::force(&GOLDEN_POWERS)),
        pair: source.pair(),
        stepped: match source {
            Source::Steps(steps) => Some(steps),
            _ => None,
        },
    };
    let (spin, cells, winding) = paint_dots(scene, params, &layout, &transform, &deal, started)?;
    let stands = layout.stands();
    let paint = params.lab.painted();
    crowd(scene, paint, layout.aligned, stands);
    // The shells' outer radius is the library's radius for the last share.
    let outer = bend::cantor([0.0, 0.0, 1.0]).ok_or(Refusal::Bend)?.1;
    scene.bounds = if lab.bends == Bends::Cantor {
        [-outer, -outer, -outer, outer, outer, outer]
    } else {
        layout.bounds
    }
    .map(|v| v as f32);
    scene.round_axes = layout.round_axes();
    landmarks(scene, &layout, &transform, &deal)?;
    report::chart(scene, &layout, &deal, outer);
    report::transport(scene, &layout, &deal, &transform, stands)?;
    report::bends(scene, &layout, &transform);
    report::paint(
        scene,
        params,
        &layout,
        &transform,
        report::Color {
            spin,
            cells,
            winding,
            stands,
            rays,
            golden: deal.golden.is_some(),
        },
    );
    set_spacing(scene, &layout, &deal, transform, stands);
    Ok(())
}

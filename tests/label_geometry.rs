//! Reproduce the own-clock thinning measurements, in each retained set's spacings.
use morph::{cover, ring::Plastic};
use std::f64::consts::{PI, TAU};

type Point = [f64; 2];

/// Two-spacing buckets. If the closest local site is farther than the searched
/// halo, fall back to all sites; the grid does not approximate the distance.
struct Sites {
    origin: Point,
    width: usize,
    height: usize,
    buckets: Vec<Vec<(usize, Point)>>,
}

impl Sites {
    fn new(points: &[Point]) -> Self {
        let extrema = |d: usize| {
            points
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| {
                    (a.min(p[d]), b.max(p[d]))
                })
        };
        let (x, xmax) = extrema(0);
        let (y, ymax) = extrema(1);
        let width = ((xmax - x) / 2.) as usize + 1;
        let height = ((ymax - y) / 2.) as usize + 1;
        let mut grid = Self {
            origin: [x, y],
            width,
            height,
            buckets: vec![vec![]; width * height],
        };
        for (i, &p) in points.iter().enumerate() {
            let [a, b] = grid.cell(p);
            grid.buckets[b as usize * width + a as usize].push((i, p));
        }
        grid
    }

    fn cell(&self, p: Point) -> [isize; 2] {
        std::array::from_fn(|d| ((p[d] - self.origin[d]) / 2.).floor() as isize)
    }

    fn nearest(&self, p: Point, skip: Option<usize>) -> f64 {
        let [a, b] = self.cell(p);
        let distance = |&(i, q): &(usize, Point)| {
            if Some(i) == skip {
                f64::INFINITY
            } else {
                (q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2)
            }
        };
        let mut best = f64::INFINITY;
        for j in (b - 1).max(0)..=(b + 1).min(self.height as isize - 1) {
            for i in (a - 1).max(0)..=(a + 1).min(self.width as isize - 1) {
                best = self.buckets[j as usize * self.width + i as usize]
                    .iter()
                    .map(distance)
                    .fold(best, f64::min);
            }
        }
        if best > 4. {
            best = self
                .buckets
                .iter()
                .flatten()
                .map(distance)
                .fold(best, f64::min);
        }
        best.sqrt()
    }
}

/// Probe subrectangle centres. Nearest-site distance is 1-Lipschitz;
/// `probe` bounds the path length from the centre to any point in the cell.
fn hole(
    grid: &Sites,
    centre: Point,
    mut half: Point,
    probe: impl Fn(Point, Point) -> (Point, f64),
) -> f64 {
    const TOL: f64 = 0.00001;
    let mut best = 0.0_f64;
    let mut cells = vec![centre];
    let mut next = Vec::new();
    while !cells.is_empty() {
        let [dx, dy] = half.map(|h| h / 2.);
        for c in cells.drain(..) {
            let (p, reach) = probe(c, half);
            let d = grid.nearest(p, None);
            best = best.max(d);
            if d + reach > best + TOL {
                for x in [c[0] - dx, c[0] + dx] {
                    for y in [c[1] - dy, c[1] + dy] {
                        next.push([x, y]);
                    }
                }
            }
        }
        half = [dx, dy];
        std::mem::swap(&mut next, &mut cells);
    }
    best
}

fn median(xs: &mut [f64]) -> f64 {
    xs.sort_unstable_by(f64::total_cmp);
    xs[xs.len() / 2].midpoint(xs[(xs.len() - 1) / 2])
}

const CUT: f64 = 15. * PI / 16.;
#[derive(Clone, Copy, Debug)]
struct Sector {
    min: f64,
    median: f64,
    hole: f64,
}
fn disk(points: &[Point]) -> [Sector; 2] {
    let radius = (points.len() as f64 / PI).sqrt();
    let points: Vec<_> = points.iter().map(|p| p.map(|x| x * radius)).collect();
    let grid = Sites::new(&points);
    let mut gaps = [vec![], vec![]];
    for (i, &p) in points.iter().enumerate() {
        gaps[usize::from(p[1].atan2(p[0]).abs() < CUT)].push(grid.nearest(p, Some(i)));
    }
    let sectors = [(PI, PI - CUT), (0., CUT)];
    std::array::from_fn(|i| {
        let median = median(&mut gaps[i]);
        let (angle, da) = sectors[i];
        let hole = hole(
            &grid,
            [radius / 2., angle],
            [radius / 2., da],
            |[r, a], [dr, da]| {
                let (s, c) = a.sin_cos();
                ([r * c, r * s], dr + (r + dr) * da)
            },
        );
        Sector {
            min: gaps[i][0],
            median,
            hole,
        }
    })
}

fn golden_round(i: usize) -> usize {
    (i + (5 * i * i).isqrt()).div_ceil(2)
}

fn golden_label(i: usize) -> usize {
    (2 * golden_round(i) - i) % 5
}

fn golden_center(i: usize, n: usize) -> Point {
    let [turn, area] = cover::golden(i as u64, n as u64);
    let (s, c) = (TAU * turn).sin_cos();
    [c * area.sqrt(), s * area.sqrt()]
}

fn rounded(x: f64) -> i32 {
    (1000. * x).round() as i32
}

#[test]
fn labels_strides_and_fresh_disks_keep_distinct_seam_and_away_readings() {
    for (n, med, fresh_med, stride_med, seam_hole) in [
        (1000, [945, 954], 951, [438, 440], [1.055, 1.057]),
        (5000, [950, 951], 956, [662, 665], [1.284, 1.286]),
        (20000, [962, 962], 953, [687, 688], [1.140, 1.142]),
    ] {
        let mut labels: [Vec<Point>; 5] = Default::default();
        let mut strides: [Vec<Point>; 5] = Default::default();
        for i in 0..n {
            let p = golden_center(i, n);
            labels[golden_label(i)].push(p);
            strides[i % 5].push(p);
        }
        let fresh: Vec<_> = (0..n / 5).map(|i| golden_center(i, n / 5)).collect();
        if n == 20000 {
            assert!(labels.iter().all(|l| (3999..=4001).contains(&l.len())));
        }
        let labels = labels.map(|l| disk(&l));
        let strides = strides.map(|l| disk(&l));
        let fresh = disk(&fresh);
        println!("N={n} [seam, away]: labels {labels:?}; strides {strides:?}; fresh {fresh:?}");
        let extremes = |rows: &[[Sector; 2]; 5]| {
            let m = rows.each_ref().map(|r| rounded(r[1].median));
            [*m.iter().min().unwrap(), *m.iter().max().unwrap()]
        };
        assert_eq!(extremes(&labels), med);
        assert_eq!(extremes(&strides), stride_med);
        assert_eq!(rounded(fresh[1].median), fresh_med);
        let worst =
            |rows: &[[Sector; 2]; 5], i: usize| rows.iter().map(|r| r[i].hole).fold(0., f64::max);
        let h = worst(&labels, 0);
        assert!(h >= seam_hole[0] - 0.00051 && h <= seam_hole[1] + 0.0005);
        if n == 20000 {
            assert!(
                labels
                    .iter()
                    .all(|r| (423..=425).contains(&rounded(r[0].min)))
            );
            assert_eq!(rounded(labels[3][1].min), 425);
            assert_eq!(rounded(fresh[0].min), 940);
            for (hole, reported) in [
                (worst(&labels, 1), 1.04),
                (fresh[1].hole, 1.05),
                (worst(&strides, 1), 1.19),
            ] {
                assert!((hole - reported).abs() < 0.00501);
            }
        }
    }
}

fn torus(points: &[Point]) -> Sector {
    let side = (points.len() as f64).sqrt();
    let mut copies = Vec::with_capacity(points.len() * 9);
    for x in -1..=1 {
        for y in -1..=1 {
            copies.extend(
                points
                    .iter()
                    .map(|[a, b]| [(a + f64::from(x)) * side, (b + f64::from(y)) * side]),
            );
        }
    }
    let grid = Sites::new(&copies);
    let start = 4 * points.len();
    let mut gaps: Vec<_> = (start..start + points.len())
        .map(|i| grid.nearest(copies[i], Some(i)))
        .collect();
    let median = median(&mut gaps);
    let hole = hole(&grid, [side / 2.; 2], [side / 2.; 2], |c, h| {
        (c, h[0].hypot(h[1]))
    });
    Sector {
        min: gaps[0],
        median,
        hole,
    }
}

#[test]
fn plastic_label_and_fresh_torus_include_periodic_holes() {
    let rho = Plastic::RHO;
    for n in [1000, 5000, 20000] {
        let mut labels = Vec::new();
        let mut all = Vec::with_capacity(n);
        for i in 0..n as i64 {
            let turns = [i as f64 * rho, i as f64 * (rho * rho)];
            let [m, k] = turns.map(|x| x.round() as i64);
            let p = turns.map(f64::fract);
            all.push(p);
            if (4 * i + 9 * m - 6 * k) % 23 == 0 {
                labels.push(p);
            }
        }
        let native = torus(&labels);
        let fresh = torus(&all[..labels.len()]);
        println!(
            "N={n} m={}: plastic {native:?}; fresh {fresh:?}",
            labels.len()
        );
        if n == 20000 {
            assert_eq!(labels.len(), 870);
            assert_eq!(
                [native.min, native.hole, fresh.min, fresh.hole].map(rounded),
                [307, 1250, 564, 930]
            );
        }
    }
}

#[test]
fn short_seam_pairs_are_selected_by_the_carry_not_the_stride() {
    for n in [5000, 20000] {
        let points: Vec<_> = (0..n).map(|i| golden_center(i, n)).collect();
        let labels: Vec<_> = (0..n).map(golden_label).collect();
        let mut count = [0; 5];
        for &l in &labels {
            count[l] += 1;
        }
        let seam: Vec<_> = points
            .iter()
            .map(|p| p[1].atan2(p[0]).abs() >= CUT)
            .collect();
        // All the claimed minima are < .44 of their group's spacing. The
        // radial separation alone is >= g/(2N), so larger offsets cannot win.
        let cap = 0.44 * (PI / (*count.iter().min().unwrap()).min(n / 5) as f64).sqrt();
        let mut best = [(f64::INFINITY, 0, 0); 5];
        let mut stride = best;
        let mut away = best[3];
        for g in 1..=(2. * n as f64 * cap).ceil() as usize {
            for i in 0..n - g {
                let j = i + g;
                let l = labels[i];
                if labels[j] != l && !g.is_multiple_of(5) {
                    continue;
                }
                let dx = points[j][0] - points[i][0];
                let dy = points[j][1] - points[i][1];
                let ds = dx * dx + dy * dy;
                let entry = (ds, i, g);
                if labels[j] == l {
                    if (seam[i] || seam[j]) && ds < best[l].0 {
                        best[l] = entry;
                    }
                    if l == 3 && (!seam[i] || !seam[j]) && ds < away.0 {
                        away = entry;
                    }
                }
                if g.is_multiple_of(5) && ds < stride[i % 5].0 {
                    stride[i % 5] = entry;
                }
            }
        }
        let expected = if n == 5000 {
            [422834, 423032, 424918, 425303, 424798]
        } else {
            [423046, 422979, 425078, 425144, 424638]
        };
        for (l, (ds, i, g)) in best.into_iter().enumerate() {
            assert_eq!(i, [3499, 3732, 3122, 1, 4109][l]);
            assert_eq!(g, if l == 3 { 3 } else { 144 });
            assert_eq!(golden_round(i + g) + 1, golden_round(i) + golden_round(g));
            assert_eq!(golden_label(g), 2);
            let relative = (ds * count[l] as f64 / PI).sqrt();
            assert!(relative < 0.44);
            assert_eq!((relative * 1e6).round() as i32, expected[l]);
            // Chord identity using the radial difference and wrapped turn.
            let u = (i as f64 + 0.5).sqrt();
            let v = ((i + g) as f64 + 0.5).sqrt();
            let alpha = PI * cover::golden(g as u64, n as u64)[0];
            let chord = (v - u).powi(2) + 4. * u * v * alpha.sin().powi(2);
            assert!((ds * n as f64 - chord).abs() < 1e-10);
        }
        assert_eq!(away, best[3]);
        assert!(!seam[1] && seam[4]);
        for ((ds, _, g), target) in stride.into_iter().zip([55, 5, 5, 5, 55]) {
            assert_eq!(g, target);
            assert!((ds * (n / 5) as f64 / PI).sqrt() < 0.424);
        }
    }
}

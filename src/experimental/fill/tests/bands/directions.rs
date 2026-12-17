//! Directions of a ball dot's neighbours at three scales in its own frame.

use super::{Cover, Point, body, cross, deal, dot, squared};
use crate::cover;
use std::{println, vec::Vec};

mod span;

const SCALES: [usize; 3] = [3, 6, 12];
const MAX: usize = SCALES[2];

/// The last accepted distance certifies that no omitted box can matter.
/// Break distance ties by deal order, unchanged by reflection.
pub(super) fn nearest<const N: usize>(cover: &Cover<'_>, at: usize) -> [usize; N] {
    let mut links = [(f64::INFINITY, usize::MAX); N];
    for other in cover.round(at) {
        let link = (squared(cover.points[at], cover.points[other]), other);
        if link >= links[N - 1] {
            continue;
        }
        let mut i = N - 1;
        while i > 0 && link < links[i - 1] {
            links[i] = links[i - 1];
            i -= 1;
        }
        links[i] = link;
    }
    assert!(links[N - 1].0 < 9. * cover.spacing.powi(2));
    links.map(|(_, i)| i)
}

#[derive(Default, Clone, Copy)]
struct Directions {
    links: usize,
    squares: Point,
    products: Point,
    east: f64,
}

impl Directions {
    fn add(&mut self, [r, e, n]: Point) {
        self.links += 1;
        for (sum, x) in self.squares.iter_mut().zip([r, e, n]) {
            *sum += x * x;
        }
        for (sum, x) in self.products.iter_mut().zip([r * e, e * n, n * r]) {
            *sum += x;
        }
        self.east += e;
    }

    /// Distance of the mean outer product from I/3, scaled to one for
    /// parallel links; the radial diagonal; mean east towards later dots.
    fn figures(self) -> Point {
        let count = self.links as f64;
        let diagonal = self.squares.map(|s| s / count - 1. / 3.);
        let off = self.products.map(|s| s / count);
        let uneven = (1.5 * (dot(diagonal, diagonal) + 2. * dot(off, off))).sqrt();
        [uneven, self.squares[0] / count, self.east / count]
    }

    /// Centre the sum of outer products to trace zero. Dividing by
    /// scale gives squared norm six, hence x³ - 3x = det. The largest
    /// root is 2 cos(θ), the least is -2 cos(π/3 - θ).
    fn spectrum(self) -> ([Point; 3], f64, f64, f64) {
        let mean = self.squares.iter().sum::<f64>() / 3.;
        let [r, e, n] = self.squares.map(|x| x - mean);
        let [a, b, c] = self.products;
        let rows = [[r, a, c], [a, e, b], [c, b, n]];
        let scale = (rows.iter().map(|&v| dot(v, v)).sum::<f64>() / 6.).sqrt();
        if scale == 0. {
            return (rows, mean, scale, 0.);
        }
        let rows = rows.map(|row| row.map(|v| v / scale));
        let det = dot(rows[0], cross(rows[1], rows[2]));
        let theta = (det / 2.).clamp(-1., 1.).acos() / 3.;
        (rows, mean, scale, theta)
    }

    /// The most used line, signed outwards.
    fn axis(self) -> Point {
        let (mut rows, _, _, theta) = self.spectrum();
        let top = 2. * theta.cos();
        for (i, row) in rows.iter_mut().enumerate() {
            row[i] -= top;
        }
        // Take the best separated pair of rows of M - λI.
        let [x, y, z] = rows;
        let v = [cross(x, y), cross(y, z), cross(z, x)]
            .into_iter()
            .max_by(|&u, &v| dot(u, u).total_cmp(&dot(v, v)))
            .unwrap();
        let axis = unit(v);
        assert!(rows.iter().all(|&row| dot(row, axis).abs() < 1e-9));
        axis.map(|value| value * axis[0].signum())
    }
}

fn unit(v: Point) -> Point {
    let length = dot(v, v).sqrt();
    v.map(|x| x / length)
}

/// Reflection in z keeps all distances. Reuse the same indices, but
/// recompute the frame and directions from the reflected places.
fn read(cover: &Cover<'_>, mirror: bool) -> [[Directions; 3]; 3] {
    let mut scales = [[Directions::default(); 3]; 3];
    let place = |i: usize| {
        let [x, y, z] = cover.points[i];
        [x, y, if mirror { -z } else { z }]
    };
    for &at in &cover.boxed {
        let p = place(at);
        if p[0] == 0. && p[2] == 0. {
            continue;
        }
        let radial = unit(p);
        let east = unit([p[2], 0., -p[0]]);
        let north = cross(radial, east);
        let band = if body(&cover.shares[at]) { 1 } else { 2 };
        for (rank, other) in nearest::<MAX>(cover, at).into_iter().enumerate() {
            let q = place(other);
            let step = unit(core::array::from_fn(|k| {
                if other > at { q[k] - p[k] } else { p[k] - q[k] }
            }));
            let local = [radial, east, north].map(|axis| dot(axis, step));
            for (bands, k) in scales.iter_mut().zip(SCALES).rev() {
                if rank >= k {
                    break;
                }
                bands[0].add(local);
                bands[band].add(local);
            }
        }
    }
    scales
}

fn show(name: &str, cover: &Cover<'_>, mirror: bool) -> [[Point; 3]; 3] {
    let scales = read(cover, mirror);
    for (k, bands) in SCALES.into_iter().zip(scales) {
        for (band, directions) in ["whole", "body", "caps"].into_iter().zip(bands) {
            let [uneven, radial, hand] = directions.figures();
            let dots = directions.links / k;
            let axis = directions.axis();
            println!(
                "{name:10} {k:2} {band:5} {dots:6} {uneven:.5} {radial:.5} {hand:+.5} {axis:+.5?}"
            );
        }
    }
    scales.map(|bands| bands.map(Directions::figures))
}

fn random_word(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

/// Uniform volume shares in increasing order of radius, so that later
/// indices mean farther out here as they do for the laws.
fn random(count: u64, mut state: u64) -> Vec<Point> {
    let mut dots: Vec<Point> = (0..count)
        .map(|_| core::array::from_fn(|_| crate::turn::share(random_word(&mut state))))
        .collect();
    dots.sort_unstable_by(|a, b| a[2].total_cmp(&b[2]));
    dots
}

#[test]
#[ignore = "prints the directional readings for the ball survey"]
fn neighbour_directions_by_height() {
    let [greatest, middle, least] = crate::clocks::HEPTAGON;
    let reversed = [least, middle, greatest];
    for count in [4096, 16384, 65536, 262144] {
        println!("{count}: cover k band dots uneven radial hand axis [out, east, north]");
        let shares = deal(None, count);
        let crystal = Cover::new(&shares);
        let direct = show("crystal", &crystal, false);
        let mirror = show("mirror", &crystal, true);
        for (reflected, original) in mirror.into_iter().zip(direct) {
            assert_eq!(reflected, original.map(|[u, r, h]| [u, r, -h]));
        }
        let measure = |name, dots: Vec<Point>| {
            show(name, &Cover::new(&dots), false);
        };
        let other = cover::rests(reversed, count).expect("three rests");
        measure("reversed", other.collect());
        measure("fourteen", deal(Some([1, -2, -1]), count));
        measure("plastic", deal(Some([-1, -1, 0]), count));
        for seed in [0x76ef74c7, 0x13ba0d57, 0x93bfe849, 0x3ade1943] {
            measure("random", random(count, seed));
        }
    }
}

#[test]
#[ignore = "compares order, a dependent sum and independent volume turns on one ball"]
fn a_third_turn_instead_of_order() {
    use crate::{experimental::concentric, turn};

    let fourteen = cover::powers([1, -2, -1]).unwrap();
    let steps = fourteen.steps();
    let sum = steps[0].wrapping_add(steps[1]);
    for count in [4096, 100_000] {
        println!("{count}: pair, crowded, median, hole, sheet; k, uneven, radial, hand, axis");
        let measure = |name, shares: &[Point]| {
            let cover = Cover::new(shares);
            super::print_bands(name, cover.read());
            show(name, &cover, false);
        };
        measure("crystal", &deal(None, count));
        let mut shares: Vec<_> = (0..count).map(|i| fourteen.dot(i, count)).collect();
        measure("order", &shares);
        for (name, step) in [("sum", sum), ("golden", turn::golden(1))] {
            for (i, point) in shares.iter_mut().enumerate() {
                point[2] = turn::share((i as u64).wrapping_mul(step));
            }
            measure(name, &shares);
        }
        for (i, point) in shares.iter_mut().enumerate() {
            *point = concentric::shares(i as u64);
        }
        measure("quartic", &shares);
    }
}

#[test]
#[ignore = "compares spacing and local directions after a turn per doubling of radius"]
fn a_sixth_turn_per_doubling() {
    for count in [4096, 100_000] {
        for (name, law) in [("crystal", None), ("fourteen", Some([1, -2, -1]))] {
            let mut shares = deal(law, count);
            let measure = |shares: &[Point], sixths: i32| {
                let cover = Cover::new(shares);
                println!("{count} {name} {sixths:+} sixths per doubling");
                super::print_bands(name, cover.read());
                show(name, &cover, false);
            };
            measure(&shares, 0);
            // Volume is r³. Form both signs from the original angle.
            let positive: Vec<_> = shares
                .iter_mut()
                .map(|[turn, _, volume]| {
                    if *volume == 0. {
                        return *turn;
                    }
                    let offset = volume.log2() / 18.;
                    let other = (*turn + offset).rem_euclid(1.);
                    *turn = (*turn - offset).rem_euclid(1.);
                    other
                })
                .collect();
            measure(&shares, -1);
            for (point, turn) in shares.iter_mut().zip(positive) {
                point[0] = turn;
            }
            measure(&shares, 1);
        }
    }
}

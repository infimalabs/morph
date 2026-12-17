//! A cubic deals a fixed disk or square in the order of its hidden reading,
//! so no dealt dot moves. See `docs/research/phase/nested-centres.md`.

use super::split::square;
use super::{cover, cross, dot};
use crate::experimental::fill::{Radii, closest_pair};
use crate::experimental::quasicrystal;
use crate::ring::{Heptagon, Plastic};
use core::f64::consts::{PI, SQRT_2, TAU};
use std::{println, vec, vec::Vec};

/// Coefficients of 1, t and t².
type Address = [i128; 3];
/// The two placed readings, then the hidden one.
type Readings = [f64; 3];

/// The heptagon's rests in the order t ↦ t² − 2 carries them, starting
/// after the hidden one, so every choice of hidden rest is the same deal.
fn heptagon(hidden: usize) -> impl Fn(Address) -> Readings {
    let rests = cover::real_rests([-1, -2, 1]).unwrap();
    move |e| [1, 2, 0].map(|k| Heptagon(e).at(rests[(hidden + k) % 3]))
}

/// The upper complex rest `z` as a point of the plane, then the real rest.
/// `z` has real part `−ρ/2` and squared size `1/ρ`.
fn plastic(e: Address) -> Readings {
    let [_, b, c] = e.map(|k| k as f64);
    let re = -Plastic::RHO / 2.;
    let im = (1. / Plastic::RHO - re * re).sqrt();
    [
        e[0] as f64 + b * re + c * (re * re - im * im),
        b * im + c * 2. * re * im,
        Plastic(e).value(),
    ]
}

#[derive(Clone, Copy)]
enum Region {
    /// The closed unit disk about zero.
    Disk,
    /// Both placed readings in `[0, 1)`.
    Square,
}

impl Region {
    fn area(self) -> f64 {
        match self {
            Self::Disk => PI,
            Self::Square => 1.,
        }
    }

    fn holds(self, x: f64, y: f64) -> bool {
        match self {
            Self::Disk => x * x + y * y <= 1.,
            Self::Square => (0. ..1.).contains(&x) && (0. ..1.).contains(&y),
        }
    }
}

/// The first `count` whole numbers placed in `region`, in increasing hidden
/// reading from zero, each with that reading. Two dealt numbers differ by a
/// whole number whose placed product is below `1 / gap` in size, so its
/// hidden reading exceeds `gap`: the order needs no second key.
fn deal(
    read: impl Fn(Address) -> Readings,
    region: Region,
    gap: f64,
    count: usize,
) -> (Vec<[f64; 2]>, Vec<f64>) {
    // The readings are linear: their rows on (a, b, c) come from 1, t, t².
    let basis = [[1, 0, 0], [0, 1, 0], [0, 0, 1]].map(&read);
    let [p, q, h]: [Readings; 3] = core::array::from_fn(|r| basis.map(|column| column[r]));
    assert_eq!(p[0], 1.);
    let room = dot(p, cross(q, h));
    // c as a combination of the three readings; b from the placed pair at a
    // given c. Each range is widened by one against rounding at its ends.
    let c_of = [cross(q, h)[2], cross(h, p)[2], cross(p, q)[2]].map(|x| x / room);
    let flat = p[0] * q[1] - p[1] * q[0];
    let centre = (q[0] * p[2] - p[0] * q[2]) / flat;
    let half = (q[0].abs() + p[0].abs()) / flat.abs() + 1.;
    let mut window = 1.1 * count as f64 * room.abs() / region.area() + 8.;
    let mut found = Vec::new();
    loop {
        let pad = c_of[0].abs() + c_of[1].abs() + 1.;
        let far = c_of[2] * window;
        for c in (far.min(0.) - pad).floor() as i128..=(far.max(0.) + pad).ceil() as i128 {
            let mid = centre * c as f64;
            for b in (mid - half).floor() as i128..=(mid + half).ceil() as i128 {
                let rest = p[1] * b as f64 + p[2] * c as f64;
                for a in (-2. - rest).floor() as i128..=(2. - rest).ceil() as i128 {
                    let [x, y, hidden] = read([a, b, c]);
                    if region.holds(x, y) && (0. ..window).contains(&hidden) {
                        found.push((hidden, [x, y]));
                    }
                }
            }
        }
        if found.len() >= count {
            break;
        }
        found.clear();
        window *= 1.25;
    }
    found.sort_unstable_by(|u, v| u.0.total_cmp(&v.0));
    found.truncate(count);
    assert!(found.windows(2).all(|pair| pair[1].0 - pair[0].0 > gap));
    found
        .into_iter()
        .map(|(hidden, place)| (place, hidden))
        .unzip()
}

/// Closest pair and largest hole in the closed unit disk, in spacings.
fn disk(dots: &[[f64; 2]]) -> [f64; 2] {
    let hole = Radii::new(dots).unwrap().largest(|| false).unwrap();
    [closest_pair(dots), hole].map(|d| d * (dots.len() as f64 / PI).sqrt())
}

/// The least and the greatest closest pair in spacings over every count
/// from `from` to all of `dots`, then the least squared distance times the
/// window over `floor`, each with a count that has it. That last is at
/// least one, with equality when the dot just dealt is a unit as close to
/// zero as any pair, so rounding may print it a hair under. No later pair
/// can be closer than the first `from` dots' pair without lying in touching
/// cells of that width.
fn every_count(
    (dots, hidden): &(Vec<[f64; 2]>, Vec<f64>),
    from: usize,
    area: f64,
    floor: f64,
) -> [(f64, usize); 3] {
    let width = closest_pair(&dots[..from]);
    let mut best = width;
    let side = (2. / width).floor() as usize + 1;
    let cell = |v: f64| ((v + 1.) / width) as usize;
    let mut grid = vec![Vec::new(); side * side];
    let (mut least, mut most) = ((f64::INFINITY, 0), (0., 0));
    let mut slack = (f64::INFINITY, 0);
    for (i, &[x, y]) in dots.iter().enumerate() {
        let (u, v) = (cell(x).min(side - 1), cell(y).min(side - 1));
        if i >= from {
            for near in grid[u.saturating_sub(1) * side..(u + 2).min(side) * side]
                .chunks(side)
                .flat_map(|row| &row[v.saturating_sub(1)..(v + 2).min(side)])
                .flatten()
            {
                let [s, t]: [f64; 2] = *near;
                best = best.min((x - s).hypot(y - t));
            }
        }
        grid[u * side + v].push([x, y]);
        let n = i + 1;
        if n >= from {
            // Every hidden difference so far is at most the last reading.
            let ratio = best * best * hidden[i] / floor;
            if ratio < slack.0 {
                slack = (ratio, n);
            }
            let pair = best * (n as f64 / area).sqrt();
            if pair < least.0 {
                least = (pair, n);
            }
            if pair > most.0 {
                most = (pair, n);
            }
        }
    }
    [least, most, slack]
}

fn golden_disk(n: usize) -> Vec<[f64; 2]> {
    (0..n)
        .map(|i| {
            let [turn, area] = cover::golden(i as u64, n as u64);
            let (sin, cos) = (TAU * turn).sin_cos();
            [area.sqrt() * cos, area.sqrt() * sin]
        })
        .collect()
}

#[test]
#[ignore = "measures a disk and a square dealt in the order of a cubic's hidden reading"]
fn a_hidden_reading_deals_a_disk_without_moving_a_dot() {
    const COUNTS: [usize; 11] = [
        1_000, 2_000, 3_000, 5_000, 7_000, 10_000, 20_000, 30_000, 50_000, 70_000, 100_000,
    ];
    let last = COUNTS[10];
    // A whole number's readings multiply to a whole number, so two dealt
    // dots' hidden readings differ by more than one over the largest
    // product their placed differences can have in the region: the gap.
    // Their squared distance times the window is at least the floor: twice
    // a real pair's product, a complex reading's squared size, or
    // 2(√2 − 1) times the product when the height counts less the turn.
    type Row<'a> = (Region, &'a str, &'a dyn Fn(Address) -> Readings, f64, f64);
    let (seven, cycled, again) = (heptagon(0), heptagon(1), heptagon(2));
    let less = |e| {
        let [turn, reach, climb] = seven(e);
        [turn, reach - turn, climb]
    };
    let rows: [Row; 6] = [
        (Region::Disk, "heptagon", &seven, 0.5, 2.),
        (Region::Disk, "heptagon, next rest hidden", &cycled, 0.5, 2.),
        (Region::Disk, "heptagon, last rest hidden", &again, 0.5, 2.),
        (Region::Square, "heptagon", &seven, 1., 2.),
        (
            Region::Square,
            "heptagon, height less the turn",
            &less,
            0.5,
            2. * (SQRT_2 - 1.),
        ),
        (Region::Square, "plastic", &plastic, 0.5, 1.),
    ];
    type Deal = (Vec<[f64; 2]>, Vec<f64>);
    let measure = |region: Region, name: &str, floor: f64, make: &dyn Fn(usize) -> Deal| {
        let shape = match region {
            Region::Disk => "disk",
            Region::Square => "square",
        };
        let dealt = make(last);
        // Dealing fewer deals the same dots: a prefix is a narrower window.
        let first = make(COUNTS[0]).0;
        let bits =
            |dots: &[[f64; 2]]| -> Vec<_> { dots.iter().map(|p| p.map(f64::to_bits)).collect() };
        assert_eq!(bits(&first), bits(&dealt.0[..COUNTS[0]]));
        for n in COUNTS {
            let [pair, hole] = match region {
                Region::Disk => disk(&dealt.0[..n]),
                Region::Square => square(&dealt.0[..n]),
            };
            println!("{shape} {n} {name}: pair {pair:.4}, hole {hole:.4}");
        }
        let [least, most, slack] = every_count(&dealt, COUNTS[0], region.area(), floor);
        println!(
            "{shape} every count, {name}: pair from {least:.4?} to {most:.4?}, \
             least over the floor {slack:.6?}"
        );
    };
    for (region, name, read, gap, floor) in rows {
        measure(region, name, floor, &|n| deal(read, region, gap, n));
    }
    measure(Region::Disk, "plastic", 1., &|n| {
        let dots = quasicrystal::plastic_disk(n as u32).unwrap();
        let (places, hidden): (Vec<_>, Vec<_>) = dots
            .into_iter()
            .map(|dot| {
                let [a, b, c, _] = dot.coefficients.map(i128::from);
                (dot.place, Plastic([a, b, c]).value())
            })
            .unzip();
        assert!(hidden.windows(2).all(|pair| pair[1] - pair[0] > 0.25));
        (places, hidden)
    });
    for n in COUNTS {
        let [pair, hole] = disk(&golden_disk(n));
        println!("disk {n} golden: pair {pair:.4}, hole {hole:.4}");
        let direct: Vec<_> = quasicrystal::cover::<2>(n as u32)
            .unwrap()
            .into_iter()
            .map(|d| d.place)
            .collect();
        let [pair, hole] = disk(&direct);
        println!("disk {n} plastic, window fixed: pair {pair:.4}, hole {hole:.4}");
        let golden: Vec<_> = (0..n as u64).map(|i| cover::golden(i, n as u64)).collect();
        let [pair, hole] = square(&golden);
        println!("square {n} golden: pair {pair:.4}, hole {hole:.4}");
        let rests: Vec<_> = cover::crystal(n as u64).map(|[t, h, _]| [t, h]).collect();
        let [pair, hole] = square(&rests);
        println!("square {n} heptagon at rests: pair {pair:.4}, hole {hole:.4}");
    }
}

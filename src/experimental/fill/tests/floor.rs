//! The floor under every reading: the cells cover the surface and each lies
//! inside the round patch of its own fill radius, so the patches together
//! are at least as large as the surface.

use super::sphere::golden as sphere;
use super::{centers, radii};
use crate::cover;
use crate::experimental::fill::{ball_radii, curved_radii, sphere_radii};
use crate::ring::Golden;
use core::f64::consts::{PI, TAU};
use std::{print, println, vec::Vec};

/// Curvatures either side of flat, the hemisphere and the closed sphere.
const BENDS: [f64; 6] = [-100.0, -1.0, 0.0, 1.0, 2.0, 4.0];

/// Plastic dots in the unit ball: a turn of longitude, an equal-area height
/// and an equal-volume radius.
fn ball(count: u64) -> Vec<[f64; 3]> {
    (0..count)
        .map(|i| {
            let [turn, height, volume] = cover::plastic(i, count);
            let (z, radius) = (2.0 * height - 1.0, volume.cbrt());
            let (sin, cos) = (TAU * turn).sin_cos();
            let ring = radius * (1.0 - z * z).sqrt();
            [ring * cos, ring * sin, radius * z]
        })
        .collect()
}

/// The radii summed, each raised to the dimension of what it covers.
fn patches(radii: &[f64], dimension: i32) -> f64 {
    radii.iter().map(|c| c.powi(dimension)).sum()
}

/// Counts across one return of the golden dots' pattern: from 100,000 to
/// `φ²` times as many, each the same factor above the last.
const STEPS: u32 = 16;

fn returning() -> impl Iterator<Item = u64> {
    (0..=STEPS).map(|step| {
        let grown = Golden::PHI.powf(2.0 * f64::from(step) / f64::from(STEPS));
        (100_000.0 * grown).round() as u64
    })
}

/// The sum to first order in the dots' spacing, sharing nothing with the
/// readers. Near a dot the dots are a lattice: one step is a golden turn
/// round the dot's circle and out by one ring, another the whole circle.
/// A lattice's patch reaches the corner its two shortest steps enclose at
/// an acute angle, the centre of the circle through both and the dot.
fn lattice(k: f64, count: u64) -> f64 {
    let dot = |a: [f64; 2], b: [f64; 2]| a[0] * b[0] + a[1] * b[1];
    (0..count)
        .map(|i| {
            let inside = cover::golden(i, count)[1];
            let round = PI * (inside * (4.0 - k * inside)).sqrt();
            let out = PI / count as f64 / round;
            let (mut short, mut long) = ([round / Golden::PHI, out], [round, 0.0]);
            loop {
                if dot(short, short) > dot(long, long) {
                    (short, long) = (long, short);
                }
                let whole = (dot(short, long) / dot(short, short)).round();
                if whole == 0.0 {
                    break;
                }
                long = [long[0] - whole * short[0], long[1] - whole * short[1]];
            }
            if dot(short, long) < 0.0 {
                long = long.map(|x| -x);
            }
            let third = [short[0] - long[0], short[1] - long[1]];
            let cell = short[0] * long[1] - short[1] * long[0];
            dot(short, short) * dot(long, long) * dot(third, third) / (4.0 * cell * cell)
        })
        .sum()
}

#[test]
fn every_reading_sums_past_the_surface_it_covers() {
    let disk = centers(1_000);
    assert!(patches(&radii(&disk).unwrap(), 2) >= 1.0);
    assert!(patches(&sphere_radii(&sphere(1_000)).unwrap(), 2) >= 4.0);
    assert!(patches(&ball_radii(&ball(1_000)).unwrap(), 3) >= 1.0);
    // A lone dot at the pole owns the whole surface, which is its own patch.
    assert_eq!(radii(&[[0.0; 2]]).unwrap(), [1.0]);
    assert_eq!(sphere_radii(&[[0.0, 0.0, 1.0]]).unwrap(), [2.0]);
    assert_eq!(ball_radii(&[[0.0; 3]]).unwrap(), [1.0]);
    for k in BENDS {
        assert!(patches(&curved_radii(k, &disk).unwrap(), 2) >= 1.0, "{k}");
        assert_eq!(curved_radii(k, &[[0.0; 2]]).unwrap(), [1.0], "{k}");
    }
}

#[test]
fn every_cell_reaches_halfway_to_its_nearest_other_site() {
    // The third lifted coordinate has weight K; on the unit sphere all three
    // Cartesian coordinates have weight one. Search all rivals, not hull edges.
    fn check(k: f64, sites: &[[f64; 3]], radii: &[f64]) {
        for (i, &[x, y, z]) in sites.iter().enumerate() {
            let nearest2 = sites
                .iter()
                .enumerate()
                .filter(|(j, _)| i != *j)
                .map(|(_, &[u, v, w])| (x - u).powi(2) + (y - v).powi(2) + k * (z - w).powi(2))
                .fold(f64::INFINITY, f64::min);
            let floor2 = nearest2 / (2.0 * (1.0 + (1.0 - k * nearest2 / 4.0).sqrt()));
            assert!(
                floor2 > 0.0 && radii[i].powi(2) >= floor2,
                "k={k}, site {i}: radius {}, squared floor {floor2}",
                radii[i]
            );
        }
    }

    fn lifted(k: f64, sites: &[[f64; 2]]) -> Vec<[f64; 3]> {
        sites
            .iter()
            .map(|&[x, y]| {
                let h = (x * x + y * y) / 2.0;
                let scale = (1.0 - k * h / 2.0).sqrt();
                [scale * x, scale * y, h]
            })
            .collect()
    }

    let disk = centers(64);
    check(0.0, &lifted(0.0, &disk), &radii(&disk).unwrap());
    for k in BENDS {
        check(k, &lifted(k, &disk), &curved_radii(k, &disk).unwrap());
    }
    let globe = sphere(64);
    check(1.0, &globe, &sphere_radii(&globe).unwrap());

    // Each flat clipping counterexample lost an entire nonempty cell while
    // passing the sum-of-squares floor. Check the bent reader at the flat limit.
    let d = 2.0_f64.powi(-56);
    for sites in [
        [[0.0, 0.0], [0.0, d], [19.0 / 32.0, 21.0 / 32.0], [0.0, -d]],
        [
            [9.999999999999998e-101, 9.999999999999997e-201],
            [1.0000000000000005e-100, 1.0000000000000003e-200],
            [9.999999999999999e-101, 1.0000000000000006e-200],
            [0.5935682130739446, 0.6765181271985284],
        ],
    ] {
        check(
            0.0,
            &lifted(0.0, &sites),
            &curved_radii(0.0, &sites).unwrap(),
        );
    }
}

#[test]
#[ignore = "measured: cargo test --release --features experimental --lib dealt_dots_sum_this_far_past_the_floor -- --ignored --nocapture"]
fn dealt_dots_sum_this_far_past_the_floor() {
    for count in [1_000, 100_000] {
        let disk = centers(count);
        println!("{count} dots");
        println!("  flat {:.4}", patches(&radii(&disk).unwrap(), 2));
        for k in BENDS {
            let sum = patches(&curved_radii(k, &disk).unwrap(), 2);
            println!("  bent {k} {sum:.4}");
        }
        let sum = patches(&sphere_radii(&sphere(count)).unwrap(), 2);
        println!("  sphere {sum:.4}");
        let sum = patches(&ball_radii(&ball(count)).unwrap(), 3);
        println!("  ball, cubed {sum:.4}");
    }
    println!("across one return of the pattern: flat, bent at {BENDS:?}, sphere");
    let mut ends = [[f64::INFINITY, 0.0]; BENDS.len() + 2];
    for count in returning() {
        let disk = centers(count);
        let bent = BENDS.map(|k| patches(&curved_radii(k, &disk).unwrap(), 2));
        let flat = patches(&radii(&disk).unwrap(), 2);
        let round = patches(&sphere_radii(&sphere(count)).unwrap(), 2);
        print!("{count:7}");
        for (sum, [least, most]) in [flat].iter().chain(&bent).chain(&[round]).zip(&mut ends) {
            print!(" {sum:.4}");
            (*least, *most) = (least.min(*sum), most.max(*sum));
        }
        println!();
    }
    for (name, end) in ["  least", "   most"].into_iter().enumerate() {
        print!("{end}");
        for pair in ends {
            print!(" {:.4}", pair[name]);
        }
        println!();
    }
    println!("to first order, from the dots' lattices: bent at {BENDS:?}");
    for count in returning() {
        print!("{count:7}");
        for k in BENDS {
            print!(" {:.4}", lattice(k, count));
        }
        println!();
    }
}

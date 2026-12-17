//! Test-side disk comparison. Christensen, Kensler & Kilpatrick, §6 and
//! supplement §1.3: https://doi.org/10.1111/cgf.13472. No best-candidate pass.

use super::{bend::Chart, cover, fill, plastic_disk, spacing::CROWDED};
use crate::scene::splitmix64;
use core::f64::consts::{FRAC_2_SQRT_PI, PI};

type Sample = [u32; 2];
type Point = [f64; 2];

// For each shape of area 2^-m, concatenate the high bits of x and y.
fn cells([x, y]: Sample, m: usize) -> impl Iterator<Item = usize> {
    (0..=m).map(move |j| {
        let col = u64::from(x) >> (32 - (m - j));
        let row = u64::from(y) >> (32 - j);
        (j << m) + ((col << j) | row) as usize
    })
}

fn sequence(mut seed: u64, count: usize) -> Vec<Sample> {
    let mut jitter = || {
        let word = splitmix64::draw(&mut seed);
        [word as u32, (word >> 32) as u32]
    };
    let mut points = Vec::with_capacity(count);
    points.push(jitter());
    let mut draws = 1;
    while points.len() < count {
        let n = points.len();
        let m = n.ilog2() as usize + 1;
        let half = 1 << (32 - m.div_ceil(2));
        let mut occupied = vec![false; (m + 1) * 2 * n];
        for &p in &points {
            for cell in cells(p, m) {
                assert!(!occupied[cell]);
                occupied[cell] = true;
            }
        }
        for i in 0..n.min(count - n) {
            // Opposite quadrant, then a random side, then its opposite.
            let quadrant = if m % 2 == 1 {
                points[i].map(|v| v ^ half)
            } else if i < n / 2 {
                let mut p = points[i];
                p[(jitter()[0] & 1) as usize] ^= half;
                p
            } else {
                points[i + n / 2].map(|v| v ^ half)
            };
            loop {
                let noise = jitter();
                draws += 1;
                let p =
                    std::array::from_fn(|j| (quadrant[j] & !(half - 1)) | (noise[j] & (half - 1)));
                if cells(p, m).all(|k| !occupied[k]) {
                    for k in cells(p, m) {
                        occupied[k] = true;
                    }
                    points.push(p);
                    break;
                }
            }
        }
        if points.len() == 2 * n {
            assert!(occupied.iter().all(|&v| v));
        }
    }
    println!("{count} samples: {draws} candidate pairs");
    points
}

// Match the Lab: round each chart position to binary32 before measuring it.
fn drawn([x, _, z]: [f64; 3]) -> Point {
    [x, z].map(|v| f64::from(v as f32) / FRAC_2_SQRT_PI)
}

fn disk(uv: [f64; 2]) -> Point {
    drawn(Chart::Disk.place(&uv).unwrap())
}

fn measure(name: &str, points: &[Point]) -> f64 {
    let spacing = (PI / points.len() as f64).sqrt();
    let pair = fill::closest_pair(points) / spacing;
    let hole = fill::Radii::new(points).unwrap().largest(|| false).unwrap() / spacing;
    let crowded = fill::crowded(points, CROWDED * spacing);
    let count = crowded.iter().filter(|&&near| near).count();
    println!(
        "{} {name}: pair {pair:.6}, hole {hole:.6}, crowded {count}",
        points.len()
    );
    pair
}

#[test]
#[ignore = "replays two seeded progressive disk deals against golden and fixed plastic"]
fn progressive_disk_spacing() {
    for pole in [0., 1.] {
        let [a, b] = [0.25, 0.75].map(|u| Chart::Sphere.place(&[u, pole]).unwrap());
        assert!((0..3).all(|j| (a[j] - b[j]).abs() < 1e-12));
    }
    let seam = [0.001, 0.999, 0.5].map(|u| disk([u, 0.9]));
    assert_eq!(fill::crowded(&seam, 0.1), [true, true, false]);
    let golden = |n: usize| {
        (0..n)
            .map(|i| disk(cover::golden(i as u64, n as u64)))
            .collect::<Vec<_>>()
    };
    let fixed = |n: usize| {
        plastic_disk(n.try_into().unwrap())
            .unwrap()
            .into_iter()
            .map(|p| {
                let [x, y] = p.place;
                drawn([x * FRAC_2_SQRT_PI, 0., -y * FRAC_2_SQRT_PI])
            })
            .collect::<Vec<_>>()
    };
    assert_ne!(golden(1)[0], golden(2)[0]);
    assert_eq!(fixed(1)[0], fixed(2)[0]);
    let seeds = [1, 2];
    let challengers = seeds.map(|seed| {
        let samples = sequence(seed, 4097);
        samples
            .iter()
            .map(|p| disk(p.map(|v| f64::from(v) / 4294967296.)))
            .collect::<Vec<_>>()
    });
    let last = fixed(4097);
    for n in 4095..=4097 {
        let plastic = fixed(n);
        assert_eq!(plastic, last[..n]);
        let moving = measure("golden", &golden(n));
        let stationary = measure("plastic", &plastic);
        for (seed, points) in seeds.into_iter().zip(&challengers) {
            let pair = measure(&format!("pmj02 {seed}"), &points[..n]);
            assert!(pair < stationary && stationary < moving);
        }
    }
}

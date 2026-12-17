//! Compare complete prefix reconstructions. Flat snapshots may replace all colors.
use super::{
    METHODS, Rgb, Rng, TreeKind, axis, centroid, distance, kmeans_stream, octree_stream,
    tree_stream,
};

const N: usize = 128;
const SIDE: usize = 32;
const PIXELS: usize = SIDE * SIDE;
const PREFIX: [usize; 6] = [2, 4, 8, 16, 32, 64];
const FLAT: usize = METHODS.len();

fn image(seed: u64, clusters: bool) -> Vec<Rgb> {
    let mut r = Rng(seed);
    let colors: [[i32; 3]; 6] =
        std::array::from_fn(|_| std::array::from_fn(|_| (r.next() % 256) as i32));
    (0..PIXELS)
        .map(|i| {
            let x = i % SIDE;
            let y = i / SIDE;
            let center = if clusters {
                colors[(r.next() % 6) as usize]
            } else {
                let (a, b, along) = if x < y { (0, 1, x) } else { (2, 3, y) };
                std::array::from_fn(|ch| {
                    colors[a][ch]
                        + (colors[b][ch] - colors[a][ch]) * along as i32 / (SIDE as i32 - 1)
                })
            };
            Rgb(center.map(|v| (v + (r.next() % 17) as i32 - 8).clamp(0, 255) as u8))
        })
        .collect()
}

fn progressive_errors(pixels: &[Rgb], colors: &[Rgb]) -> [u64; 6] {
    let mut sums = [0; 6];
    for &pixel in pixels {
        let mut nearest = u64::MAX;
        let mut start = 0;
        for (j, k) in PREFIX.into_iter().enumerate() {
            for &color in &colors[start..k] {
                nearest = nearest.min(distance(pixel, color));
            }
            sums[j] += nearest;
            start = k;
        }
    }
    sums
}

fn flat_errors(pixels: &[Rgb]) -> [u64; 6] {
    let mut indices: Vec<_> = (0..pixels.len()).collect();
    let mut reads = 0;
    let ch = axis(pixels, &indices, &mut reads);
    indices.sort_by_key(|&i| pixels[i].0[ch]);
    PREFIX.map(|k| {
        let mut palette = [Rgb([0; 3]); 64];
        for (color, points) in palette[..k]
            .iter_mut()
            .zip(indices.chunks_exact(PIXELS / k))
        {
            *color = centroid(pixels, points, &mut reads);
        }
        pixels
            .iter()
            .map(|&p| palette[..k].iter().map(|&c| distance(p, c)).min().unwrap())
            .sum()
    })
}

pub(super) fn run() {
    for (f, family) in ["clusters", "crossing-ramps"].into_iter().enumerate() {
        let mut totals = [[0u64; 6]; FLAT + 1];
        let mut tails = [[0.0_f64; N]; FLAT + 1];
        let mut within = [0; FLAT + 1];
        let mut peak = [0; FLAT + 1];
        let first_seed = 0x58a200 + (N * f) as u64;
        for (i, seed) in (first_seed..first_seed + N as u64).enumerate() {
            let pixels = image(seed, f == 0);
            let mut errors = [[0; 6]; FLAT + 1];
            for (j, row) in errors[..FLAT].iter_mut().enumerate() {
                let stream = match j {
                    0 => tree_stream(&pixels, TreeKind::Morph),
                    1 => tree_stream(&pixels, TreeKind::Median),
                    2 => octree_stream(&pixels),
                    3 => kmeans_stream(&pixels, seed ^ 0x9948ef),
                    4 => tree_stream(&pixels, TreeKind::Dyadic),
                    _ => unreachable!(),
                };
                *row = progressive_errors(&pixels, &stream.colors);
            }
            errors[FLAT] = flat_errors(&pixels);
            let best: [u64; 6] =
                std::array::from_fn(|j| errors[..FLAT].iter().map(|row| row[j]).min().unwrap());
            for (a, row) in errors.iter().enumerate() {
                let mut good = true;
                let mut worst = f64::NEG_INFINITY;
                for (j, &sse) in row.iter().enumerate() {
                    totals[a][j] += sse;
                    peak[a] = peak[a].max(sse);
                    good &= 100 * sse <= 110 * best[j];
                    // Nonzero distortion is required for a fractional excess on this cohort.
                    assert!(best[j] > 0);
                    worst = worst.max(sse as f64 / best[j] as f64 - 1.0);
                }
                within[a] += usize::from(good);
                tails[a][i] = worst;
            }
        }
        println!(
            "{family}, {N} images; per-channel MSE at {PREFIX:?}, worst mean gap vs progressive, within 10% throughout, P90/max object gap, max absolute MSE"
        );
        for (a, name) in METHODS.into_iter().chain(["flat snapshot"]).enumerate() {
            let mse = totals[a].map(|s| s as f64 / (3 * PIXELS * N) as f64);
            let worst = (0..6)
                .map(|j| {
                    totals[a][j] as f64
                        / totals[..FLAT].iter().map(|row| row[j]).min().unwrap() as f64
                        - 1.0
                })
                .fold(f64::NEG_INFINITY, f64::max);
            tails[a].sort_by(f64::total_cmp);
            println!(
                "{name}: {mse:.2?} {:.2}% {}/{} {:.2}%/{:.2}% {:.2}",
                100. * worst,
                within[a],
                N,
                100. * tails[a][(9 * N).div_ceil(10) - 1],
                100. * tails[a][N - 1],
                peak[a] as f64 / (3 * PIXELS) as f64
            );
        }
    }
}

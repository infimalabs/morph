//! A sheet with fixed identities and equal weights, not a generator for a cover.
//! Replay: `cargo test --test sheet_reading -- --nocapture`.
use std::f64::consts::TAU;

type Point = [f64; 3];

fn mix(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

fn sample(seed: u64, height: f64) -> Vec<Point> {
    (0..512)
        .map(|i| {
            std::array::from_fn(|j| {
                let u = (mix(seed + 3 * i + j as u64) >> 11) as f64 / (1_u64 << 53) as f64;
                (u - 0.5) * if j == 2 { height } else { 1. }
            })
        })
        .collect()
}

fn dot(a: Point, b: Point) -> f64 {
    (0..3).map(|j| a[j] * b[j]).sum()
}

// Eigenvalues of a real symmetric 3x3 matrix, sorted, in units of its trace.
fn spectrum(rows: &[(f64, Point)]) -> Point {
    let n = rows.len() as f64;
    let mean: Point = std::array::from_fn(|j| rows.iter().map(|r| r.1[j]).sum::<f64>() / n);
    let m: [Point; 3] = std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            rows.iter()
                .map(|r| (r.1[i] - mean[i]) * (r.1[j] - mean[j]))
                .sum::<f64>()
                / n
        })
    });
    let tr = m[0][0] + m[1][1] + m[2][2];
    assert!(tr > 0.);
    let b: [Point; 3] = std::array::from_fn(|i| {
        std::array::from_fn(|j| m[i][j] / tr - if i == j { 1. / 3. } else { 0. })
    });
    let p = (b.iter().map(|&r| dot(r, r)).sum::<f64>() / 6.).sqrt();
    if p < 1e-14 {
        return [1. / 3.; 3];
    }
    let [a, c, d] = b;
    let det = a[0] * (c[1] * d[2] - c[2] * d[1]) - a[1] * (c[0] * d[2] - c[2] * d[0])
        + a[2] * (c[0] * d[1] - c[1] * d[0]);
    let angle = (det / (2. * p * p * p)).clamp(-1., 1.).acos() / 3.;
    let hi = 1. / 3. + 2. * p * angle.cos();
    let lo = 1. / 3. + 2. * p * (angle + TAU / 3.).cos();
    [lo, 1. - hi - lo, hi]
}

// The read sees points only. No latent coordinates, thickness, or planted phases.
fn read(points: &[Point]) -> ([Point; 2], Vec<f64>) {
    let mut spectra = [Vec::new(), Vec::new()];
    let mut gaps = Vec::new();
    let mut neighbors = Vec::with_capacity(points.len() - 1);
    for (i, p) in points.iter().enumerate() {
        neighbors.clear();
        neighbors.extend(
            points
                .iter()
                .enumerate()
                .filter(|&(j, _)| i != j)
                .map(|(_, q)| {
                    let d = std::array::from_fn(|a| q[a] - p[a]);
                    (dot(d, d), d)
                }),
        );
        neighbors.select_nth_unstable_by(48, |a, b| a.0.total_cmp(&b.0));
        let local = &mut neighbors[..48];
        local.select_nth_unstable_by(16, |a, b| a.0.total_cmp(&b.0));
        gaps.push(
            local[..16]
                .iter()
                .map(|r| r.0)
                .fold(f64::INFINITY, f64::min)
                .sqrt(),
        );
        spectra[0].push(spectrum(&local[..16]));
        spectra[1].push(spectrum(local));
    }
    (
        spectra.map(|s| {
            std::array::from_fn(|j| {
                let mut col: Vec<_> = s.iter().map(|r| r[j]).collect();
                let half = col.len() / 2;
                *col.select_nth_unstable_by(half, f64::total_cmp).1
            })
        }),
        gaps,
    )
}

// Predeclared predictor: fit mean nearest-neighbor length in eight bins of the
// address phase; predict the disjoint second half. MSE relative to training mean.
fn losses(gaps: &[f64], step: f64, seed: u64) -> [f64; 2] {
    let half = gaps.len() / 2;
    let mean = gaps[..half].iter().sum::<f64>() / half as f64;
    let baseline: f64 = gaps[half..].iter().map(|&d| (d - mean).powi(2)).sum();
    let mut order: Vec<_> = (0..gaps.len()).collect();
    let mut score = |shuffle| {
        if shuffle {
            order.sort_unstable_by_key(|&i| mix(seed ^ i as u64));
        }
        let bin = |i: usize| (8. * (order[i] as f64 * step).fract()) as usize;
        let mut sum = [0.; 8];
        let mut count = [0; 8];
        for (i, &d) in gaps[..half].iter().enumerate() {
            sum[bin(i)] += d;
            count[bin(i)] += 1;
        }
        gaps[half..]
            .iter()
            .enumerate()
            .map(|(j, &d)| {
                let k = bin(half + j);
                (d - sum[k] / f64::from(count[k])).powi(2)
            })
            .sum::<f64>()
            / baseline
    };
    [score(false), score(true)]
}

#[test]
fn thickness_and_phase_are_different_observations() {
    // Resolve if the median minor direction carries >= 5% of local variance
    // at both scales. Prefer a clock only with >= 5% less error than BOTH
    // controls on every independent realization of the same thickness.
    for height in [0., 0.01, 0.05, 0.2, 1.] {
        let mut wins = [true; 2];
        for seed in [2347, 91829] {
            let points = sample(seed, height);
            let (s, gaps) = read(&points);
            let rotated: Vec<_> = points
                .iter()
                .map(|&[x, y, z]| {
                    [
                        3. * (x + 2. * y + 2. * z),
                        3. * (2. * x + y - 2. * z),
                        3. * (-2. * x + 2. * y - z),
                    ]
                })
                .collect(); // uniform scale 9 and a proper rotation
            let (other, _) = read(&rotated);
            for (a, b) in s.iter().flatten().zip(other.iter().flatten()) {
                assert!((a - b).abs() < 1e-8);
            }
            let scores = [
                losses(&gaps, 2. / (1. + 5_f64.sqrt()), seed),
                losses(&gaps, 1. / morph::ring::Plastic::RHO, seed),
            ];
            for (w, [actual, shuffled]) in wins.iter_mut().zip(scores) {
                *w &= actual < 0.95 * shuffled.min(1.);
            }
            let resolved = s.iter().all(|r| r[0] >= 0.05);
            println!(
                "h={height} seed={seed} k=16,48 median spectra={s:.3?}; third={resolved}; golden/plastic [phase,shuffle] relative MSE={scores:.3?}"
            );
            if height <= 0.01 {
                assert!(!resolved);
            }
            if height >= 0.2 {
                assert!(resolved);
            }
            if height == 1. {
                let projected: Vec<_> = points.iter().map(|&[x, y, _]| [x, y, 0.]).collect();
                // Identical two-coordinate input, different true third direction.
                assert_eq!(projected, sample(seed, 0.));
                assert!(read(&projected).0.iter().all(|r| r[0].abs() < 1e-8));
            }
        }
        assert_eq!(
            wins,
            [false, false],
            "no reproducible phase advantage in this unclocked calibration"
        );
    }
}

use super::inputs::{beat_weights, centers, shuffle};
use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy)]
struct Circle {
    x: f64,
    y: f64,
    r: f64,
}

type Arc = (f64, f64);

impl Circle {
    /// Append the angles on this circumference inside `q` (or outside for clipping).
    fn mask(self, q: Self, outside: bool, arcs: &mut Vec<Arc>) {
        let (dx, dy) = (q.x - self.x, q.y - self.y);
        let d = dx.hypot(dy);
        if d + self.r <= q.r || d + q.r <= self.r || d >= self.r + q.r {
            if (d + self.r <= q.r) != outside {
                arcs.push((0.0, TAU));
            }
            return;
        }
        let half = ((d * d + self.r * self.r - q.r * q.r) / (2.0 * d * self.r))
            .clamp(-1.0, 1.0)
            .acos();
        let (angle, half) = if outside {
            (dy.atan2(dx) + PI, PI - half)
        } else {
            (dy.atan2(dx), half)
        };
        let start = (angle - half).rem_euclid(TAU);
        let end = start + 2.0 * half;
        arcs.push((start, end.min(TAU)));
        if end > TAU {
            arcs.push((0.0, end - TAU));
        }
    }

    /// Green's area integral (x dy - y dx)/2 along each unmasked arc.
    fn exposed(self, masks: &mut [Arc]) -> f64 {
        masks.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let integral = |lo: f64, hi: f64| {
            0.5 * self.r
                * (self.r * (hi - lo)
                    + self.x * (hi.sin() - lo.sin())
                    + self.y * (lo.cos() - hi.cos()))
        };
        let mut from = 0.0_f64;
        let mut sum = 0.0;
        for &(lo, hi) in masks.iter() {
            if from < lo {
                sum += integral(from, lo);
            }
            from = from.max(hi);
        }
        sum + integral(from, TAU)
    }
}

/// The clipped union boundary is the exposed part of each dot inside the
/// target plus the painted part of the target rim. Dots are sorted by x.
fn clipped(dots: &[Circle], radius: f64) -> f64 {
    let rim = Circle {
        x: 0.0,
        y: 0.0,
        r: radius,
    };
    let max_r = dots.iter().map(|p| p.r).fold(0.0, f64::max);
    let mut sum = 0.0;
    let mut masks = Vec::new();
    let mut painted = Vec::new();
    for (i, &p) in dots.iter().enumerate() {
        if p.x.hypot(p.y) + radius <= p.r {
            return PI * radius * radius;
        }
        masks.clear();
        p.mask(rim, true, &mut masks);
        if masks.as_slice() == [(0.0, TAU)] {
            continue;
        }
        rim.mask(p, false, &mut painted);
        let reach = p.r + max_r;
        let lo = dots.partition_point(|q| q.x < p.x - reach);
        for (j, &q) in dots[lo..].iter().enumerate() {
            if q.x > p.x + reach {
                break;
            }
            if (q.y - p.y).abs() >= p.r + q.r || j + lo == i {
                continue;
            }
            // Count coincident boundaries only on their first owner.
            if j + lo < i || (q.x, q.y, q.r) != (p.x, p.y, p.r) {
                p.mask(q, false, &mut masks);
            }
        }
        sum += p.exposed(&mut masks);
    }
    sum + (PI * radius * radius - rim.exposed(&mut painted))
}

#[test]
fn disjoint_coincident_and_clipped_lens_areas() {
    let c = |x, r| Circle { x, y: 0.0, r };
    for (dots, exact) in [
        (vec![c(-0.4, 0.2), c(0.4, 0.2)], 0.08 * PI),
        (vec![c(0.0, 0.3); 2], 0.09 * PI),
        (vec![c(1.0, 1.0)], 2.0 * PI / 3.0 - 3_f64.sqrt() / 2.0),
    ] {
        assert!((clipped(&dots, 1.0) - exact).abs() < 1e-13);
    }
}

#[test]
fn fixed_ink_covers_the_reported_disk_core_and_annulus_fractions() {
    const N: usize = 20_000;
    let points = centers(N);
    let mut order: Vec<_> = (0..N).collect();
    order.sort_unstable_by(|&i, &j| points[i][0].total_cmp(&points[j][0]));
    let beat = beat_weights(N);
    let mut shuffled = beat.clone();
    shuffle(&mut shuffled);
    // Published percentages, rounded to 0.001 percentage point.
    let cases = [
        (
            0.8,
            [
                [63.846, 64.000, 63.191],
                [61.418, 61.398, 61.502],
                [61.663, 61.770, 61.207],
            ],
        ),
        (
            1.0,
            [
                [91.355, 91.655, 90.074],
                [82.804, 82.568, 83.810],
                [82.943, 83.058, 82.452],
            ],
        ),
        (
            1.2,
            [
                [99.786, 99.934, 99.156],
                [94.456, 94.032, 96.266],
                [93.987, 94.084, 93.570],
            ],
        ),
    ];
    for (scale, rows) in cases {
        for (mark, row) in rows.into_iter().enumerate() {
            let dots: Vec<_> = order
                .iter()
                .map(|&i| {
                    let [x, y] = points[i];
                    let weight = match mark {
                        0 => 1.0,
                        1 => beat[i],
                        _ => shuffled[i],
                    };
                    Circle {
                        x,
                        y,
                        r: weight * scale / (N as f64).sqrt(),
                    }
                })
                .collect();
            let disk = clipped(&dots, 1.0) / PI;
            let core = clipped(&dots, 0.9) / PI;
            let shares = [disk, core / 0.81, (disk - core) / 0.19].map(|f| 100.0 * f);
            println!("scale {scale} mark {mark}, whole/core/annulus (%): {shares:.6?}");
            assert_eq!(shares.map(|p| (p * 1000.).round() / 1000.), row);
        }
    }
}

#[test]
fn shuffle_matches_the_published_twenty_thousand_dot_control() {
    let mut sites: Vec<_> = (0..20_000_u64).collect();
    shuffle(&mut sites);
    // Fingerprint of NumPy default_rng(0).permutation(20000), in output order.
    let hash = sites.iter().fold(0xcbf29ce484222325_u64, |h, i| {
        (h ^ i).wrapping_mul(0x100000001b3)
    });
    assert_eq!(hash, 0x93cd2a3c1c95b319);
}

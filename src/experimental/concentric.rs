//! A prefix of turns in a ball, without assigning dots to shells. Map a
//! cube to a ball concentrically: the largest absolute cube coordinate is
//! the radius. The change of direction preserves normalized volume, not
//! distances. Count only truncates the prefix; growing it moves no dot.

use core::f64::consts::{FRAC_PI_2, FRAC_PI_4};

/// The shell-free clock before the concentric map, in unit shares.
pub(super) fn shares<const D: usize>(dot: u64) -> [f64; D] {
    let steps = const { steps::<D>() };
    // Different phases by coordinate: a half-step along the orbit itself
    // left some different-radius points on the same ray at the surface.
    core::array::from_fn(|j| {
        let turn = dot
            .wrapping_mul(steps[j])
            .wrapping_add(crate::turn::golden(j as u64 + 1));
        crate::turn::share(turn)
    })
}

/// Dot `dot` of `count` in the unit `D`-ball (`D >= 1`), or `None` past
/// the prefix. The turn steps approximate the first `D` powers of the
/// positive root of `x^D (1+x) = 1` on the `u64` grid. These are measured
/// spacings for finite prefixes, not a packing theorem about the turns.
/// See `docs/proofs/turn.md` for the change of measure and the fill control.
pub fn cover_concentric<const D: usize>(dot: u64, count: u64) -> Option<[f64; D]> {
    const { assert!(D >= 1) };
    if dot >= count {
        return None;
    }
    let mut p = shares::<D>(dot).map(|x| 2. * x - 1.);
    let mut k = D % 2;
    let mut a = if k == 1 { p[0].abs() } else { 0.0 };
    while k < D {
        let (x, y) = (p[k], p[k + 1]);
        // On each side of a square, its perimeter coordinate becomes an
        // angle varying linearly along that side. Its radius is unchanged.
        let (signed, angle) = if x == 0.0 && y == 0.0 {
            (0.0, 0.0)
        } else if x.abs() >= y.abs() {
            (x, FRAC_PI_4 * (y / x))
        } else {
            (y, FRAC_PI_2 - FRAC_PI_4 * (x / y))
        };
        let b = signed.abs();
        let (sin, cos) = angle.sin_cos();
        let mut disk = signed;
        if k > 0 && b > 0.0 {
            let d = k as f64;
            let (old_scale, disk_radius) = if b >= a {
                let scale = (2.0 / (d + 2.0)).powf(1.0 / d);
                let q = scale * (a / b);
                (scale, b * ((1.0 - q) * (1.0 + q)).sqrt())
            } else {
                // q^k = 1 - k/(k+2) (b/a)^2. Keep the small disk
                // component even when q rounds to one near its axis.
                let log_q = (-(d / (d + 2.0)) * (b / a).powi(2)).ln_1p() / d;
                (log_q.exp(), a * (-(2.0 * log_q).exp_m1()).sqrt())
            };
            for c in &mut p[..k] {
                *c *= old_scale;
            }
            disk = disk_radius.copysign(signed);
        }
        p[k] = disk * cos;
        p[k + 1] = disk * sin;
        a = a.max(b);
        k += 2;
    }
    Some(p)
}

const fn steps<const D: usize>() -> [u64; D] {
    let (mut lo, mut hi) = (0.5, 1.0);
    loop {
        let x = (lo + hi) * 0.5;
        if x == lo || x == hi {
            break;
        }
        let mut product = 1.0 + x;
        let mut i = 0;
        while i < D {
            product *= x;
            i += 1;
        }
        if product > 1.0 { hi = x } else { lo = x }
    }
    let mut power = lo;
    let mut steps = [0; D];
    let mut i = 0;
    while i < D {
        steps[i] = (power * (1_u128 << 64) as f64) as u64 | 1;
        power *= lo;
        i += 1;
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::cover_concentric;
    use crate::{cover, experimental::layered};
    use core::f64::consts::{PI, TAU};
    use std::vec::Vec;

    fn distance2<const D: usize>(p: &[f64; D], q: &[f64; D]) -> f64 {
        p.iter().zip(q).map(|(x, y)| (x - y).powi(2)).sum()
    }

    #[test]
    fn every_prefix_keeps_its_previous_dots_and_spacing() {
        let mut points = Vec::new();
        let mut least = f64::INFINITY;
        for n in 1..=1024 {
            let p = cover_concentric::<3>(n - 1, n).unwrap();
            assert_eq!(Some(p), cover_concentric(n - 1, u64::MAX));
            for q in &points {
                least = least.min(distance2(&p, q));
            }
            points.push(p);
            if n >= 8 {
                assert!(
                    least.sqrt() > 0.43 * (4.0 * PI / (3 * n) as f64).cbrt(),
                    "{n}"
                );
            }
        }
        assert_eq!(cover_concentric::<3>(0, 0), None);
        assert_eq!(cover_concentric::<3>(2, 2), None);
    }

    fn measure<const D: usize>() {
        let mut inner = 0;
        let mut moments = [0.0; D];
        let n = 4096;
        for i in 0..n {
            let p = cover_concentric::<D>(i, n).unwrap();
            let squared = distance2(&p, &[0.0; D]);
            assert!(squared <= 1.0 + 1e-14);
            inner += usize::from(squared <= 0.5_f64.powf(2.0 / D as f64));
            for (m, x) in moments.iter_mut().zip(p) {
                *m += x * x;
            }
        }
        assert!((inner as f64 / n as f64 - 0.5).abs() < 0.02);
        for m in moments {
            assert!((m / n as f64 - 1.0 / (D + 2) as f64).abs() < 0.01);
        }
    }

    #[test]
    fn radial_volume_and_axis_moments_survive_each_join() {
        measure::<1>();
        measure::<2>();
        measure::<3>();
        measure::<4>();
        measure::<5>();
    }

    #[test]
    fn which_turn_explains_each_radial_band() {
        // Supplied candidate frequencies, independent of the placement routine.
        // The powers are coordinates of a Roberts rotation, not extra clocks.
        let g = 1.0 / crate::ring::Golden::PHI;
        let p = 1.0 / crate::ring::Plastic::RHO;
        let q = 1.0 / 1.220_744_084_605_759_6_f64;
        let turns = [g, p, p * p, q, q * q, q * q * q];
        fn measure<const D: usize>(turns: [f64; 6], expected: core::ops::Range<usize>) {
            for planted in [false, true] {
                let mut sums = [[[[0.0; 2]; 2]; 6]; 4];
                let mut counts = [0; 4];
                for i in 0..16384 {
                    let dot = cover_concentric::<D>(i, 16384).unwrap();
                    let r = dot.iter().map(|x| x * x).sum::<f64>().sqrt();
                    let band = [0.5, 0.8, 0.95].partition_point(|&edge| r >= edge);
                    let xy = [dot[D - 2], dot[D - 1]];
                    let azimuth = if planted {
                        // Positive control under identical radial subsampling.
                        TAU * i as f64 * turns[usize::from(band != 3)]
                    } else {
                        if xy == [0.0; 2] {
                            continue;
                        }
                        xy[1].atan2(xy[0])
                    };
                    counts[band] += 1;
                    for (j, turn) in turns.iter().enumerate() {
                        for (k, sign) in [-1.0, 1.0].into_iter().enumerate() {
                            let (s, c) = (azimuth - sign * TAU * i as f64 * turn).sin_cos();
                            sums[band][j][k][0] += c;
                            sums[band][j][k][1] += s;
                        }
                    }
                }
                for (band, totals) in sums.iter().enumerate() {
                    let scores = totals.map(|v| {
                        v.into_iter().map(|[c, s]| c.hypot(s)).fold(0.0, f64::max)
                            / counts[band] as f64
                    });
                    let winner = (0..turns.len())
                        .max_by(|&a, &b| scores[a].total_cmp(&scores[b]))
                        .unwrap();
                    if planted {
                        assert_eq!(winner, usize::from(band != 3));
                        assert!(scores[winner] > 0.999999);
                    } else {
                        std::println!(
                            "D={D} band={band} count={} turn={:.6} scores={scores:.3?}",
                            counts[band],
                            turns[winner]
                        );
                        let rival = (0..scores.len())
                            .filter(|j| !expected.contains(j))
                            .map(|j| scores[j])
                            .fold(0.0, f64::max);
                        assert!(expected.contains(&winner) && scores[winner] > 2.0 * rival);
                    }
                }
            }
        }
        measure::<2>(turns, 1..3);
        measure::<3>(turns, 3..6);
    }

    /// Each trajectory is linear from its own unit direction to its ball
    /// point. Pair distance squared is quadratic: also check its interior
    /// minimum instead of missing a near crossing between sampled frames.
    fn closest_during_fill(ball: &[[f64; 3]]) -> [f64; 3] {
        let rays: Vec<_> = ball
            .iter()
            .map(|p| {
                let r = distance2(p, &[0.0; 3]).sqrt();
                p.map(|c| c / r)
            })
            .collect();
        let mut least = [f64::INFINITY; 3];
        for i in 0..ball.len() {
            for j in 0..i {
                let start: [f64; 3] = core::array::from_fn(|k| rays[i][k] - rays[j][k]);
                let end: [f64; 3] = core::array::from_fn(|k| ball[i][k] - ball[j][k]);
                let v: [f64; 3] = core::array::from_fn(|k| end[k] - start[k]);
                let speed = distance2(&v, &[0.0; 3]);
                let t = if speed > 0.0 {
                    (-start.iter().zip(v).map(|(s, v)| s * v).sum::<f64>() / speed).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let between: [f64; 3] = core::array::from_fn(|k| start[k] + t * v[k]);
                for (best, delta) in least.iter_mut().zip([start, between, end]) {
                    *best = best.min(distance2(&delta, &[0.0; 3]));
                }
            }
        }
        least.map(f64::sqrt)
    }

    #[test]
    fn fixed_identity_fill_against_layered_and_plastic() {
        let n = 256;
        let points = |f: fn(u64, u64) -> Option<[f64; 3]>| {
            (0..n).map(|i| f(i, n).unwrap()).collect::<Vec<_>>()
        };
        let fluid = closest_during_fill(&points(cover_concentric));
        let layers = closest_during_fill(&points(layered::cover_ball));
        let plastic = closest_during_fill(&points(|i, n| {
            let [turn, h, u] = cover::plastic(i, n);
            let (s, c) = (TAU * turn).sin_cos();
            let ring = 2.0 * (h * (1.0 - h)).sqrt();
            Some([c * ring, s * ring, 1.0 - 2.0 * h].map(|v| u.cbrt() * v))
        }));
        let volume_spacing = (4.0 * PI / (3 * n) as f64).cbrt();
        let area_spacing = (4.0 * PI / n as f64).sqrt();
        for (name, [start, path, end]) in [
            ("concentric", fluid),
            ("layered", layers),
            ("cover::plastic", plastic),
        ] {
            std::println!(
                "{name}: surface/area {}, path chord {}, ball/volume {}",
                start / area_spacing,
                path,
                end / volume_spacing
            );
        }
        assert!(fluid[0] > 0.05 * area_spacing && fluid[1] > 0.012);
        assert!(fluid[2] > 0.53 * volume_spacing);
        assert!(layers[1] < fluid[1] && fluid[1] < plastic[1]);
    }
}

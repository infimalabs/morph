//! Lift a golden disk's pinched edge into a ball without renumbering its material.
//! The lift coordinate is measured on the address, not assigned from the radius.
//! See `docs/proofs/turn.md` for the change of variables and its spacing limits.

use core::f64::consts::TAU;

/// One material sample in the two charts. Use `address` for ownership, not a
/// rounded position, radial band, or the rank of a selected neighbor.
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    /// Square-prefix lattice address, independent of the requested count.
    pub address: [u32; 2],
    /// A unit interval reading of the same address in the heptagonal field.
    pub gate: f64,
    /// Equal-area Lambert image of the original Vogel disk sample (rim north).
    pub surface: [f64; 3],
    /// Equal-volume lift of the same material.
    pub ball: [f64; 3],
}

fn place(sin: f64, cos: f64, cap: f64, volume: f64) -> [f64; 3] {
    let r = volume.cbrt();
    let ring = 2.0 * r * (cap * (1.0 - cap)).sqrt();
    [ring * cos, ring * sin, r * (1.0 - 2.0 * cap)]
}

/// Dot `i` of `count`, or `None` outside the prefix. A new address enters at
/// the pinched disk edge in the continuous-count limit `count → i + 1/2`.
/// Extending the prefix changes only the old sample's continuous area share.
/// The two branches meet at the diagonal of an equal-area square; they are
/// not shells. This is an experimental mixed-law lift, not a packing bound.
#[must_use]
pub fn sample(i: u64, count: u64) -> Option<Sample> {
    if i >= count {
        return None;
    }
    let k = i.isqrt();
    let j = i - k * k;
    let address = if j < k {
        [j as u32, k as u32]
    } else {
        [k as u32, (j - k) as u32]
    };
    // t = 2 cos(2π/7). Fix the two fractional turns on the word grid before
    // multiplying, so large addresses never lose their low bits in a float sum.
    const GRID: f64 = (1_u128 << 64) as f64;
    const T: f64 = 1.246_979_603_717_467;
    let gate_word = ((T - 1.0) * GRID) as u64;
    let second = ((T * T - 1.0) * GRID) as u64;
    let gate = (gate_word
        .wrapping_mul(address[0] as u64)
        .wrapping_add(second.wrapping_mul(address[1] as u64))
        .wrapping_add(1 << 63)
        >> 11) as f64
        / (1_u64 << 53) as f64;
    let [turn, _] = crate::cover::golden(i, count);
    let (sin, cos) = (TAU * turn).sin_cos();
    let age = ((count - i) as f64 - 0.5) / count as f64;
    let side = age.sqrt();
    let depth = side * (2.0 * gate).min(1.0);
    let cap = side * (2.0 * (1.0 - gate)).min(1.0);
    Some(Sample {
        address,
        gate,
        surface: place(sin, cos, age, 1.0),
        ball: place(sin, cos, cap, 1.0 - depth),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::HashSet, vec::Vec};

    fn squared(a: [f64; 3], b: [f64; 3]) -> f64 {
        (0..3).map(|j| (a[j] - b[j]).powi(2)).sum()
    }

    #[test]
    fn golden_lift_preserves_material_as_counts_cross_square_corners() {
        for n in [1, 63, 64, 65, 1023, 1024, 1025] {
            let mut seen = HashSet::new();
            for i in 0..n {
                let a = sample(i, n).unwrap();
                let b = sample(i, n + 1).unwrap();
                assert!(seen.insert(a.address));
                assert_eq!(a.address, b.address);
                assert_eq!(a.gate, b.gate);
                assert!((squared(a.surface, [0.0; 3]) - 1.0).abs() < 1e-14);
                // An old address can slide in radius and latitude but not in longitude.
                let longitude = |[x, y, _]: [f64; 3]| {
                    let ring = x.hypot(y);
                    [x / ring, y / ring]
                };
                let [ax, ay] = longitude(a.ball);
                let [bx, by] = longitude(b.ball);
                assert!((ax - bx).hypot(ay - by) < 1e-13, "i={i}, n={n}");
                // Recover the age independently from the lifted point.
                for (s, count) in [(a, n), (b, n + 1)] {
                    let r = squared(s.ball, [0.0; 3]).sqrt();
                    let depth = 1.0 - r.powi(3);
                    let cap = (1.0 - s.ball[2] / r) * 0.5;
                    let age = ((count - i) as f64 - 0.5) / count as f64;
                    assert!((cap.max(depth).powi(2) - age).abs() < 1e-13);
                    assert!((s.surface[2] - (1.0 - 2.0 * age)).abs() < 1e-14);
                }
            }
        }
        assert!(sample(0, 0).is_none() && sample(3, 3).is_none());
        assert_eq!(
            sample(u64::MAX - 1, u64::MAX).unwrap().address,
            [u32::MAX, u32::MAX - 1]
        );
    }

    #[test]
    fn fibonacci_zones_shortlist_but_do_not_choose_the_nearest_site() {
        let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
        let fib = [0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89];
        for (n, expected_misses) in [(301, 16), (3001, 26)] {
            let sites: Vec<_> = (0..n).map(|i| sample(i, n).unwrap().surface).collect();
            let mut misses = 0;
            for (i, &site) in sites.iter().enumerate() {
                let ring = site[0].hypot(site[1]);
                let zone =
                    (n as f64 * (TAU / 2.0) * 5.0_f64.sqrt() * ring * ring).ln() / (2.0 * phi.ln());
                let k = zone.round() as usize;
                // Compare the zone approximation with the unapproximated
                // Fibonacci numbers in the tangent estimate (7).
                let tangent = |j: usize| {
                    (TAU * ring / phi.powi(j as i32)).powi(2)
                        + (2.0 * fib[j] as f64 / (n as f64 * ring)).powi(2)
                };
                let best = (2..fib.len()).min_by(|&a, &b| tangent(a).total_cmp(&tangent(b)));
                assert_eq!(best, Some(k));

                // Full chord search: do not assume the answer is Fibonacci.
                let mut nearest = f64::INFINITY;
                let mut gap = 0;
                for (j, &other) in sites.iter().enumerate() {
                    if j != i {
                        let d = squared(site, other);
                        if d < nearest {
                            nearest = d;
                            gap = i.abs_diff(j);
                        }
                    }
                }
                assert!(fib[k - 1..=k + 1].contains(&gap), "n={n} i={i} gap={gap}");
                misses += usize::from(gap != fib[k]);
                if i == 0 {
                    assert_eq!((fib[k], gap), (2, 3));
                }
                if n == 3001 && (376..=381).contains(&i) {
                    assert_eq!(fib[k], if i < 381 { 34 } else { 55 });
                    assert_eq!(gap, if i < 377 { 34 } else { 55 });
                }
            }
            assert_eq!(misses, expected_misses);
        }
    }

    // Four corners of a local longitude/height lattice cell, in the Lambert
    // frame (index zero at the south, and longitude zero on the +x ray).
    fn fibonacci_corners([x, y, z]: [f64; 3], count: u64) -> [i64; 4] {
        let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
        let scale = count as f64 * (TAU / 2.0) * 5.0_f64.sqrt() * (x * x + y * y);
        let k = (scale.max(1.0).ln() / (2.0 * phi.ln())).floor().max(2.0) as i32;
        let power = phi.powi(k);
        let [f, g] = [power, power * phi].map(|v| (v / 5.0_f64.sqrt()).round() as i64);
        // Signed turns of F_k and F_(k+1); do not subtract two large angles.
        let a = if k % 2 == 0 { -1.0 } else { 1.0 } / power;
        let b = -a / phi;
        let h = 2.0 * f as f64 / count as f64;
        let j = 2.0 * g as f64 / count as f64;
        let t = y.atan2(x) / TAU;
        let dz = z + 1.0 - 1.0 / count as f64;
        let det = a * j - b * h;
        let u = ((j * t - b * dz) / det).floor() as i64;
        let v = ((a * dz - h * t) / det).floor() as i64;
        let base = f * u + g * v;
        [base, base + f, base + g, base + f + g]
    }

    #[test]
    fn inverse_fibonacci_contains_the_nearest_sites_at_poles_and_seam() {
        fn direction(turn: f64, z: f64) -> [f64; 3] {
            let (sin, cos) = (TAU * turn).sin_cos();
            let r = ((1.0 - z) * (1.0 + z)).sqrt();
            [r * cos, r * sin, z]
        }
        fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
            a.into_iter().zip(b).map(|(x, y)| x * y).sum()
        }
        const TIE: f64 = 64.0 * f64::EPSILON;
        for count in [2, 3, 17, 301, 3001] {
            let sites: Vec<_> = (0..count)
                .map(|i| sample(i, count).unwrap().surface)
                .collect();
            let check = |p| {
                let chords = || sites.iter().map(|&q| squared(p, q));
                let min = chords().min_by(f64::total_cmp).unwrap();
                let corners = fibonacci_corners(p, count);
                // Keep all indistinguishable answers at this comparison
                // precision. The constructed bisectors need not round to ties.
                let mut near = 0;
                for (i, d) in chords().enumerate() {
                    if d - min <= TIE {
                        assert!(corners.contains(&(i as i64)), "n={count}, p={p:?}, i={i}");
                        near += 1;
                    }
                }
                (min, near)
            };
            let cap = 0.5 / count as f64;
            for z in [
                -1.0,
                cap - 1.0,
                4.0 * cap - 1.0,
                -0.5,
                0.0,
                0.5,
                1.0 - 4.0 * cap,
                1.0 - cap,
                1.0,
            ] {
                for t in [-0.5 - 1e-9, -0.5, -0.5 + 1e-9, -1e-9, 0.0, 1e-9, 0.13, 0.25] {
                    check(direction(t, z));
                }
            }
            if count == 301 {
                // In the south-first chart these are the pairs on three
                // bisectors near the south pole, north pole and ±π seam.
                for (p, i, j) in [
                    (direction(0.0, cap - 1.0), 0, 2),
                    (direction(0.0, 1.0 - cap), 299, 300),
                    (direction(0.5, 0.0), 127, 161),
                ] {
                    let a = sites[i];
                    let b = sites[j];
                    let normal = core::array::from_fn(|k| a[k] - b[k]);
                    let project = |step: f64| {
                        let height = dot(p, normal) / dot(normal, normal) + step;
                        let q = core::array::from_fn(|k| p[k] - height * normal[k]);
                        let length = dot(q, q).sqrt();
                        q.map(|x| x / length)
                    };
                    let q = project(0.0);
                    let (min, near) = check(q);
                    assert_eq!(near, 2);
                    assert!(squared(q, a) - min <= TIE && squared(q, b) - min <= TIE);
                    for (step, winner) in [(-1e-7, a), (1e-7, b)] {
                        let q = project(step);
                        let (min, near) = check(q);
                        assert_eq!(near, 1);
                        assert!(squared(q, winner) - min <= TIE);
                    }
                }
                assert!(!fibonacci_corners([0.0, 0.0, 1.0], count).contains(&0));
                assert!(fibonacci_corners([0.0, 0.0, -1.0], count).contains(&0));
            }
        }
    }

    #[test]
    fn lambert_cap_counts_separate_the_height_shift_from_the_turn() {
        // Paper coordinates (j/55, {34j/55}). Reverse longitude and
        // subtract 34/55 turns to align the southernmost site with zero.
        let mut counts = [[0; 3]; 3];
        for j in 0..55 {
            let rank = 34 * j % 55;
            let i = 54 - rank;
            let cos = (TAU * ((j + 34) % 55) as f64 / 55.0).cos();
            let rational = |shift: f64| {
                let h = (rank as f64 + shift) / 55.0;
                (2.0 * (h * (1.0 - h)).sqrt() * cos, 1.0 - 2.0 * h)
            };
            let [x, _, z] = sample(i, 55).unwrap().surface;
            let paper = rational(0.0);
            let shifted = rational(0.5);
            assert_eq!(paper.1 > 0.0 && shifted.1 <= 0.0, i == 27);
            assert_eq!(shifted.0 > 0.5 && x <= 0.5, i == 24);
            for (row, (u, v)) in counts.iter_mut().zip([paper, shifted, (x, z)]) {
                row[0] += i32::from(v > 0.0);
                row[1] += i32::from(u > 0.5);
                row[2] += i32::from(3.0 * u + 4.0 * v > 0.0);
            }
        }
        assert_eq!(counts, [[28, 15, 29], [27, 15, 29], [27, 14, 29]]);
    }

    // k is an angular wave vector (radians per unit length).
    fn row_strength(points: &[[f64; 3]], k: [f64; 3]) -> f64 {
        let (mut real, mut imag) = (0., 0.);
        for p in points {
            let (s, c) = (k[0] * p[0] + k[1] * p[1] + k[2] * p[2]).sin_cos();
            real += c;
            imag += s;
        }
        (real * real + imag * imag) / (points.len() as f64).powi(2)
    }

    /// Exact closest pair over the entire ball's spacing. Fourier statistic uses the same local
    /// aperture, directions and frequencies in all samples; not a continuum maximum.
    fn score(mut points: Vec<[f64; 3]>, spacing: f64) -> (f64, f64, usize) {
        let least = crate::closest::closest_pair(&points);
        points.sort_unstable_by(|a, b| {
            squared(*a, [0.65, 0., 0.]).total_cmp(&squared(*b, [0.65, 0., 0.]))
        });
        points.truncate(1024);
        let mut peak: f64 = 0.;
        for i in 0..384 {
            let [turn, height] = crate::cover::golden(i, 384);
            let (s, c) = (TAU * turn).sin_cos();
            let direction = place(s, c, height, 1.);
            for factor in [0.75, 1., 1.25] {
                let k = direction.map(|x| x * TAU * factor / spacing);
                peak = peak.max(row_strength(&points, k));
            }
        }
        (least / spacing, peak, points.len())
    }

    fn turn_about_z([x, y, z]: [f64; 3], (s, c): (f64, f64)) -> [f64; 3] {
        [c * x - s * y, s * x + c * y, z]
    }

    #[test]
    fn row_probe_turning_with_the_sites_keeps_both_a_sheet_and_a_partial_wave() {
        let sites = [[0., 0., 0.], [1., 1., 0.], [1., 0., 1.], [0., 1., 1.]];
        let angle = 0.37_f64.sin_cos();
        let turned = sites.map(|p| turn_about_z(p, angle));
        for (wave, expected) in [([0.5; 3], 1.), ([0.25, 0., 0.], 0.5)] {
            let k = wave.map(|x| TAU * x);
            assert!((row_strength(&sites, k) - expected).abs() < 1e-14);
            assert!((row_strength(&turned, turn_about_z(k, angle)) - expected).abs() < 1e-14);
        }
    }

    /// The two fixed unit balls of 1,061 sites, in the order they are made:
    /// the face-centred cubic lattice of step 1/8, and as many crystal dots
    /// read by longitude, equal-area height and equal-volume radius.
    fn fixed_balls() -> [(&'static str, Vec<[f64; 3]>); 2] {
        let mut lattice = Vec::new();
        for x in -8..=8 {
            for y in -8..=8 {
                for z in -8..=8 {
                    if (x + y + z) % 2 == 0 && x * x + y * y + z * z <= 64 {
                        lattice.push([x, y, z].map(|v| f64::from(v) / 8.));
                    }
                }
            }
        }
        let crystal = crate::cover::crystal(lattice.len() as u64)
            .map(|[turn, height, volume]| {
                let (s, c) = (TAU * turn).sin_cos();
                place(s, c, 1. - height, volume)
            })
            .collect();
        [("fcc", lattice), ("crystal", crystal)]
    }

    #[test]
    #[ignore = "prints the fixed-aperture row comparison in cover-readings.md"]
    fn row_probe_turning_over_fixed_sites() {
        let balls = fixed_balls();
        let n = balls[0].1.len() as u64;
        let spacing = (2. * TAU / (3 * n) as f64).cbrt();
        let reciprocal = 48_f64.sqrt() * spacing; // (4,4,4) cycles per unit
        assert!((0.75..1.25).contains(&reciprocal));
        for (name, mut sites) in balls {
            // Stable sort: points tied at the cut keep generation order.
            sites.sort_by(|a, b| {
                squared(*a, [0.65, 0., 0.]).total_cmp(&squared(*b, [0.65, 0., 0.]))
            });
            let aperture = &sites[..128];
            let exact_wave = row_strength(aperture, [4. * TAU; 3]);
            if name == "fcc" {
                assert!((exact_wave - 1.).abs() < 1e-14);
            }
            for degrees in [0_f64, 15., 37., 71.] {
                let angle = degrees.to_radians().sin_cos();
                let mut peak = 0_f64;
                for i in 0..64 {
                    let [turn, height] = crate::cover::golden(i, 64);
                    let (s, c) = (TAU * turn).sin_cos();
                    let dir = turn_about_z(place(s, c, height, 1.), angle);
                    for f in [0.75, 1., reciprocal, 1.25] {
                        peak = peak.max(row_strength(aperture, dir.map(|v| v * TAU * f / spacing)));
                    }
                }
                std::println!(
                    "{name} n={n} degrees={degrees} peak={peak:.5} witness={exact_wave:.5} f={reciprocal:.5}"
                );
            }
        }
    }

    /// Each site's place on the plane of two perpendicular whole-number
    /// axes, both across the view: the ball's flat shadow, in the unit disk
    /// and to the ball's own scale. A lattice site's products with the axes
    /// are exact, so sites one behind another land on one place exactly.
    fn shadow(sites: &[[f64; 3]], across: [[i32; 3]; 2]) -> Vec<[f64; 2]> {
        assert_eq!((0..3).map(|j| across[0][j] * across[1][j]).sum::<i32>(), 0);
        let place = |p: &[f64; 3]| {
            across.map(|axis| {
                let along: f64 = (0..3).map(|j| p[j] * f64::from(axis[j])).sum();
                along / f64::from(axis.iter().map(|v| v * v).sum::<i32>()).sqrt()
            })
        };
        sites.iter().map(place).collect()
    }

    /// Radius of a widest hole and distance of its centre from the origin.
    /// Dots outside the search disk still count as near.
    fn widest_hole(dots: &[[f64; 2]], within: f64) -> (f64, f64) {
        let scaled: Vec<[f64; 2]> = dots.iter().map(|p| p.map(|v| v / within)).collect();
        let reach = crate::experimental::fill::radii(&scaled).unwrap();
        let (owner, h) = reach
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .unwrap();
        let [x, y] = crate::experimental::fill::cell_witness(&scaled, owner);
        let nearest = |x: f64, y: f64| {
            scaled
                .iter()
                .map(|q| (q[0] - x).hypot(q[1] - y))
                .fold(f64::INFINITY, f64::min)
        };
        let r = x.hypot(y);
        assert!((nearest(x, y) - h).abs() <= 1e-12 && r <= 1. + 1e-12);
        // A rounded rim intersection can fall one ulp inside the disk.
        // Use the rim itself only if it witnesses the measured maximum.
        let at = if r > 0. && (nearest(x / r, y / r) - h).abs() <= 1e-12 {
            1.
        } else {
            r
        };
        (within * h, within * at)
    }

    // Uniform ball mass projected into a hole of radius h, centre at a.
    // Bound the covered fraction of each annulus by its angular extrema.
    fn shadow_mass(a: f64, h: f64) -> [f64; 2] {
        let tail = |t: f64| (1. - t * t).max(0.).powf(1.5);
        if a == 0. {
            return [1. - tail(h); 2];
        }
        let fraction = |t: f64| {
            if t == 0. && a == h {
                0.5
            } else if t + a <= h {
                1.
            } else if (t - a).abs() >= h {
                0.
            } else {
                ((t * t + a * a - h * h) / (2. * t * a))
                    .clamp(-1., 1.)
                    .acos()
                    / (TAU / 2.)
            }
        };
        let (start, end) = ((a - h).max(0.), (a + h).min(1.));
        let tangent = (a * a - h * h).max(0.).sqrt();
        let (mut mass, mut t, mut f) = ([0., 0.], start, fraction(start));
        for i in 1..=2048 {
            let next = start + (end - start) * f64::from(i) / 2048.;
            let g = fraction(next);
            let mut high = f.max(g);
            if t < tangent && tangent < next {
                high = high.max(fraction(tangent));
            }
            let shell = tail(t) - tail(next);
            mass[0] += f.min(g) * shell;
            mass[1] += high * shell;
            (t, f) = (next, g);
        }
        mass
    }

    #[test]
    fn shadow_hole_with_a_diameter_from_origin_to_rim() {
        // Radial extent cos(theta) on the forward half of the disk.
        let exact = 0.5 - 4. / (3. * TAU);
        let [lo, hi] = shadow_mass(0.5, 0.5);
        assert!(lo < exact && exact < hi && hi - lo < 1e-3);
    }

    fn places(dots: &[[f64; 2]]) -> usize {
        // Adding zero gives both signed zeros one bit pattern.
        let bits = |p: &[f64; 2]| p.map(|v| (v + 0.).to_bits());
        dots.iter().map(bits).collect::<HashSet<_>>().len()
    }

    /// The four views of the fixed balls, each by the two axes across it:
    /// down a cube axis, down the fixed wave (4,4,4), and across that wave
    /// down the lattice's closest rows and its next closest. In the last
    /// two the second axis runs along the wave.
    const VIEWS: [(&str, [[i32; 3]; 2]); 4] = [
        ("[0,0,1]", [[1, 0, 0], [0, 1, 0]]),
        ("[1,1,1]", [[1, -1, 0], [1, 1, -2]]),
        ("[1,-1,0]", [[1, 1, -2], [1, 1, 1]]),
        ("[1,1,-2]", [[1, -1, 0], [1, 1, 1]]),
    ];

    #[test]
    fn a_pile_up_leaves_the_shadow_hole_unchanged() {
        // A dot at the centre and four half way out on the axes leave the
        // rim's diagonal points farthest from any dot, by the law of cosines.
        let known = (1.25 - 0.5_f64.sqrt()).sqrt();
        let flat = [[0., 0.], [0.5, 0.], [-0.5, 0.], [0., 0.5], [0., -0.5]];
        let (alone, at) = widest_hole(&flat, 1.);
        assert!((alone - known).abs() <= 1e-15, "{alone} {known}");
        assert!((at - 1.).abs() <= 1e-15);
        // The same figure is the shadow of seven sites from two sides: down
        // one axis three stand over the centre, and down another the outer
        // two do, with the centre's column spread along the third.
        let sites = [
            [0., 0., -0.5],
            [0., 0., 0.],
            [0., 0., 0.5],
            [0.5, 0., 0.],
            [-0.5, 0., 0.],
            [0., 0.5, 0.],
            [0., -0.5, 0.],
        ];
        for across in [[[1, 0, 0], [0, 1, 0]], [[0, 1, 0], [0, 0, 1]]] {
            let dots = shadow(&sites, across);
            assert_eq!((dots.len(), places(&dots)), (7, 5));
            assert_eq!(widest_hole(&dots, 1.).0, alone);
        }
    }

    #[test]
    fn the_lattice_balls_shadow_holes_are_those_of_their_plane_lattices() {
        let [(_, lattice), _] = fixed_balls();
        // Each shadow is a plane lattice: squares of side 1/8; triangles of
        // side 1/(4 sqrt 6); rectangles 1/(4 sqrt 2) by 1/4 with a site at
        // each centre; and rectangles 1/(8 sqrt 2) by 1/(4 sqrt 3). Clear of
        // the rim the widest hole is the circle through a cell's nearest
        // corners.
        let holes = [
            0.125 * 0.5_f64.sqrt(),
            2_f64.sqrt() / 24.,
            3. / 32.,
            0.5 * (1. / 128. + 1. / 48_f64).sqrt(),
        ];
        for ((view, across), hole) in VIEWS.into_iter().zip(holes) {
            let dots = shadow(&lattice, across);
            let (inner, _) = widest_hole(&dots, 0.5);
            assert!((inner - hole).abs() <= 1e-12, "{view}: {inner} {hole}");
            assert!(places(&dots) < lattice.len(), "{view}");
        }
        // A wave of the ball is a wave of the shadow exactly when it lies
        // across the view, and then at the same strength: the two views
        // across (4,4,4) show its sheets as rows of strength one.
        for (_, across) in &VIEWS[2..] {
            let rows: Vec<[f64; 3]> = shadow(&lattice, *across)
                .into_iter()
                .map(|[u, v]| [u, v, 0.])
                .collect();
            let wave = [0., TAU * 48_f64.sqrt(), 0.];
            assert!((row_strength(&rows, wave) - 1.).abs() < 1e-12);
        }
    }

    #[test]
    #[ignore = "prints the shadow hole comparison in cover-readings.md"]
    fn shadow_holes_over_fixed_sites() {
        for (name, sites) in fixed_balls() {
            let wave = row_strength(&sites, [4. * TAU; 3]);
            std::println!(
                "{name} n={} wave (4,4,4) over every site={wave:.5}",
                sites.len()
            );
            for (view, across) in VIEWS {
                let dots = shadow(&sites, across);
                let (h, at) = widest_hole(&dots, 1.);
                let (inner, inner_at) = widest_hole(&dots, 0.5);
                let n = sites.len() as f64;
                let local = h * (3. * n / TAU).sqrt() * (1. - at * at).powf(0.25);
                let [lo, hi] = shadow_mass(at, h).map(|p| n * p);
                let [ilo, ihi] = shadow_mass(inner_at, inner).map(|p| n * p);
                std::println!(
                    "{name} view={view} places={} hole={h:.5} inner={inner:.5} at={at:.8} local={local:.5} mass={lo:.4}..{hi:.4} inner_at={inner_at:.8} inner_mass={ilo:.4}..{ihi:.4}",
                    places(&dots)
                );
            }
        }
    }

    #[test]
    fn golden_lift_gate_against_two_clock_ball() {
        let n = 16384;
        let spacing = (2.0 * TAU / (3 * n) as f64).cbrt();
        let width = (n as f64).cbrt().recip();
        let mut clocks = crate::cover::crystal(n);
        let mut lift = [(0., 0.); 2];
        for native in [true, false] {
            let mut groups = [Vec::new(), Vec::new()];
            let mut golden = [[0.; 2]; 2];
            for i in 0..n {
                let (p, w) = if native {
                    let s = sample(i, n).unwrap();
                    (s.ball, s.gate)
                } else {
                    let [turn, h, v] = clocks.next().unwrap();
                    let (s, c) = (turn * TAU).sin_cos();
                    let (cap, depth) = (1. - h, 1. - v);
                    let gate = if depth <= cap {
                        0.5 * depth / cap
                    } else {
                        1. - 0.5 * cap / depth
                    };
                    (place(s, c, cap, v), gate)
                };
                let j = usize::from(w < width);
                groups[j].push(p);
                let (s, c) = (p[1].atan2(p[0]) - TAU * crate::cover::golden(i, n)[0]).sin_cos();
                golden[j][0] += c;
                golden[j][1] += s;
            }
            for (j, points) in groups.into_iter().enumerate() {
                let m = points.len();
                let lock = golden[j][0].hypot(golden[j][1]) / m as f64;
                let (min, peak, local) = score(points, spacing);
                std::println!(
                    "lift={native} skin={} dots={m} local={local} closest={min:.4} peak={peak:.4} golden={lock:.4}",
                    j == 1
                );
                assert_eq!(lock > 0.99, native);
                if native {
                    lift[j] = (min, peak);
                } else {
                    // The relative result matters: the weaker sampled row
                    // peak is bought at a cost in closest-pair separation.
                    assert!(lift[j].0 < min && lift[j].1 < peak);
                }
            }
        }
    }

    /// Whole-ball samples at one count: the four constructions, then
    /// `cover::plastic` as the reference. The share-valued covers are read
    /// by longitude, equal-area height and equal-volume radius.
    fn balls(n: u64) -> [(&'static str, Vec<[f64; 3]>); 5] {
        use crate::{
            cover,
            experimental::{concentric, layered},
        };
        let chart = |[turn, height, volume]: [f64; 3]| {
            let (s, c) = (TAU * turn).sin_cos();
            place(s, c, 1.0 - height, volume)
        };
        [
            (
                "layered",
                (0..n)
                    .filter_map(|i| layered::cover_ball::<3>(i, n))
                    .collect(),
            ),
            (
                "concentric",
                (0..n)
                    .filter_map(|i| concentric::cover_concentric::<3>(i, n))
                    .collect(),
            ),
            ("two clocks", cover::crystal(n).map(chart).collect()),
            (
                "golden lift",
                (0..n)
                    .filter_map(|i| sample(i, n))
                    .map(|s| s.ball)
                    .collect(),
            ),
            (
                "cover::plastic",
                (0..n).map(|i| chart(crate::cover::plastic(i, n))).collect(),
            ),
        ]
    }

    /// Compare one changed turn; time only the deal and unit-ball placement.
    /// The independent overlay holds the same second coordinate and rank.
    #[test]
    #[ignore = "reports coupled, overlay and crystal spacing, waves and placement cost"]
    fn coupled_ball_comparison() {
        use crate::cover;
        use std::time::Instant;

        let chart = |[turn, height, volume]: [f64; 3]| {
            let (sin, cos) = (TAU * turn).sin_cos();
            place(sin, cos, 1.0 - height, volume)
        };
        let clock = cover::coupled();
        for n in [4_181, 100_000] {
            for name in ["crystal", "overlay", "coupled"] {
                let mut sites = Vec::with_capacity(n as usize);
                let start = Instant::now();
                match name {
                    "crystal" => sites.extend(cover::crystal(n).map(chart)),
                    "overlay" => sites.extend((0..n).map(|i| {
                        let [gold, rank] = cover::golden(i, n);
                        chart([gold, cover::plastic(i, n)[0], rank])
                    })),
                    _ => sites.extend((0..n).map(|i| chart(clock.dot(i, n)))),
                }
                let ms = start.elapsed().as_secs_f64() * 1000.0;
                let spacing = (2.0 * TAU / (3 * n) as f64).cbrt();
                let fixed = row_strength(&sites, [4.0 * TAU; 3]);
                let (least, row, _) = score(sites, spacing);
                std::println!(
                    "{name} n={n} least={least:.5} row={row:.5} fixed444={fixed:.6} placement_ms={ms:.3}"
                );
            }
        }
    }

    /// Measured, one instrument for every row: the closest pair of the whole
    /// ball in ideal spacings, and the row peak of [`score`]. The table is
    /// in `docs/research/phase/cover-readings.md`.
    #[test]
    fn ball_constructions_side_by_side() {
        // Per count: closest pairs, then row peaks, in the order of `balls`.
        let measured = [
            (
                4_181,
                [0.8680, 0.5237, 0.4660, 0.1776, 0.5323],
                [0.02774, 0.01631, 0.01648, 0.00842, 0.01128],
            ),
            (
                16_384,
                [0.8553, 0.5266, 0.3651, 0.0868, 0.5323],
                [0.03321, 0.02938, 0.02632, 0.00866, 0.03658],
            ),
            (
                131_072,
                [0.8553, 0.4291, 0.4176, 0.0442, 0.5323],
                [0.07357, 0.04667, 0.03862, 0.00633, 0.08133],
            ),
        ];
        for (n, pairs, peaks) in measured {
            for (((name, points), pair), peak) in balls(n).into_iter().zip(pairs).zip(peaks) {
                // The spacing is that of the dots produced, here the count asked.
                let dots = points.len();
                assert_eq!(dots as u64, n, "{name}");
                assert!(points.iter().flatten().all(|x| x.is_finite()), "{n} {name}");
                let spacing = (2.0 * TAU / 3.0 / dots as f64).cbrt();
                let (least, row, local) = score(points, spacing);
                std::println!("{n} {name}: closest={least:.4} peak={row:.5}");
                assert_eq!(local, 1024);
                assert!((least - pair).abs() <= 0.005, "{n} {name}: closest={least}");
                assert!((row / peak - 1.0).abs() <= 0.05, "{n} {name}: peak={row}");
            }
        }
    }
}

use super::{Near, PI, Pair, ball};
use crate::clocks::{prepare, read};
use crate::experimental::unified::{
    UnifiedLaw,
    covers::{self, law_forms},
};
use std::{println, vec::Vec};

/// Determinant of multiplication by u + vx + wx², where x³ = 1 − bx − ax².
/// The three columns are the element and its products by x and x².
fn norm([u, v, w]: [i128; 3], a: i128, b: i128) -> i128 {
    let (d, e) = (u - b * w, v - a * w);
    let (f, g) = (w - b * e, d - a * e);
    u * (d * g - e * f) - w * (v * g - w * f) + e * (v * e - w * d)
}

/// The squared chord splits exactly into radial, latitude and longitude parts.
fn balanced(a: [f64; 3], b: [f64; 3], distance: f64) -> bool {
    let (h, k) = (a[0].hypot(a[1]), b[0].hypot(b[1]));
    let radial = (h.hypot(a[2]) - k.hypot(b[2])).powi(2);
    let longitude = 2.0 * (h * k - a[0] * b[0] - a[1] * b[1]);
    let latitude = distance * distance - longitude - radial;
    radial.min(latitude).min(longitude) >= 0.49 * radial.max(latitude).max(longitude)
}

#[test]
fn spacing_by_discriminant() {
    const N: usize = 32_768;
    let spacing = (4.0 * PI / (3 * N) as f64).cbrt();
    for (a, b, disc, percentiles, crowded) in [
        (1, -2, 49, [904, 905], [15, 30]),
        (0, -3, 81, [832, 833], [10, 59]),
        (1, -3, 148, [754, 753], [27, 6567]),
        (-1, -4, 169, [738, 737], [22, 10718]),
        (0, -4, 229, [709, 701], [57, 5640]),
        (2, -3, 257, [688, 688], [1721, 19722]),
        (1, -4, 321, [673, 664], [1112, 10447]),
    ] {
        // The discriminant of x³ + ax² + bx − 1.
        assert_eq!(crate::cubic::discriminant([-1, b, a]), Some(disc));
        let law = UnifiedLaw::new(a as f64, b as f64).unwrap();
        let [turn, reach, climb] = law_forms(law).unwrap();
        let floor = 3.0_f64.sqrt() / (disc as f64).powf(1.0 / 6.0);
        for (hand, expected) in percentiles.into_iter().enumerate() {
            let mut cover = if hand == 0 {
                covers::cubic(law, N as u64).unwrap()
            } else {
                prepare([turn, climb, reach], N as u64, None).unwrap().0
            };
            let mut addresses = Vec::with_capacity(N);
            let points: Vec<_> = (0..N)
                .map(|_| {
                    addresses.push(cover.pair);
                    ball(cover.next().unwrap())
                })
                .collect();
            let tree = Near::new(&points, 1.25 * spacing);
            let mut gaps = Vec::with_capacity(N);
            let (mut band, mut clear_band, mut units, mut even, mut clear_short) = (0, 0, 0, 0, 0);
            for (i, &point) in points.iter().enumerate() {
                let (distance, j) = tree.nearest_where(&point, i, |_| true);
                let gap = distance / spacing;
                gaps.push(gap);
                let clear = point[0].hypot(point[1]) >= 3.0 * spacing;
                clear_short += usize::from(clear && gap < 0.7);
                if (gap - floor).abs() <= 0.01 {
                    band += 1;
                    clear_band += usize::from(clear);
                    even += usize::from(balanced(point, points[j], distance));
                    let delta: Pair = core::array::from_fn(|k| addresses[j][k] - addresses[i][k]);
                    let whole = -read(turn, delta).round() as i128;
                    units += usize::from(
                        norm([whole, delta[0].into(), delta[1].into()], a, b).abs() == 1,
                    );
                }
            }
            gaps.sort_unstable_by(f64::total_cmp);
            let cuts = [0.7, 0.8].map(|cut| gaps.partition_point(|&x| x < cut));
            let first = gaps[N / 100];
            println!(
                "D={disc} hand={hand} floor={floor:.4} first={first:.6} min={:.4} below={cuts:?} clear_short={clear_short} band={band} clear={clear_band} units={units} balanced={even}",
                gaps[0]
            );
            assert_eq!((1000.0 * first).round() as i32, expected);
            // The worst pair sits further from the floor than the first percentile.
            assert!((first - floor).abs() < (gaps[0] - floor).abs());
            if disc <= 169 {
                assert!((first - floor).abs() < 0.01);
            }
            if hand == 0 {
                assert_eq!(cuts, crowded);
                if disc <= 169 {
                    assert_eq!(units, band);
                    assert!(clear_band * 10 > band * 9 && even * 20 > band * 19);
                }
                // The band's share of the whole cover, in whole percent.
                match disc {
                    81 => assert_eq!((100 * band + N / 2) / N, 16),
                    169 => assert_eq!((100 * band + N / 2) / N, 4),
                    _ => {}
                }
                if disc == 257 {
                    assert!(clear_short * 10 > cuts[0] * 9);
                }
            }
        }
    }
}

#[test]
fn swapping_cubic_axes_changes_placed_neighbours() {
    const N: usize = 512;
    let law = UnifiedLaw::new(1., -2.).unwrap();
    let [turn, reach, climb] = law_forms(law).unwrap();
    let lattice_spacing = 7.0_f64.cbrt();
    let ball_spacing = (4.0 * PI / (3 * N) as f64).cbrt();
    let wrap = |x: f64| x - x.round();
    let edge = 1.0 / 16.0;
    let polar = |a: f64| a.min(1.0 - a) < edge;
    for (r, c, expected, centre_pair) in [
        (reach, climb, [0.769, 0.908, 0.728], [[-5, -9], [0, 0]]),
        (climb, reach, [0.791, 0.919, 0.641], [[-1, 1], [0, 0]]),
    ] {
        let (mut cover, _, _) = prepare([turn, r, c], N as u64, None).unwrap();
        let width = (7.0 * N as f64).sqrt();
        let mut points = Vec::with_capacity(N);
        let mut previous = f64::NEG_INFINITY;
        for k in 0..N {
            let pair = cover.pair;
            let shares = cover.next().unwrap();
            assert!(wrap(shares[0] - read(turn, pair)).abs() < 2e-13);
            assert!((shares[1] - (read(r, pair) + 0.5) / width).abs() < 2e-13);
            assert_eq!(shares[2], (k as f64 + 0.5) / N as f64);
            let height = read(c, pair);
            assert!(height > previous);
            previous = height;
            points.push((pair, shares, ball(shares)));
        }
        let mut nearest = [(f64::INFINITY, [[0; 2]; 2]); 3];
        let mut flat = [f64::INFINITY; 3];
        for (i, &(a, u, p)) in points.iter().enumerate() {
            for &(b, v, q) in &points[..i] {
                let band = if v[2] < edge {
                    2
                } else if polar(u[1]) || polar(v[1]) {
                    0
                } else if u[0].min(v[0]) < edge && u[0].max(v[0]) > 1.0 - edge {
                    1
                } else {
                    continue;
                };
                let delta = [b[0] - a[0], b[1] - a[1]];
                let angle = wrap(read(turn, delta));
                let [x, y] = [angle + read(r, delta), angle + read(c, delta)];
                flat[band] = flat[band].min(angle.hypot(x).hypot(y) / lattice_spacing);
                let chord = (p[0] - q[0]).hypot(p[1] - q[1]).hypot(p[2] - q[2]) / ball_spacing;
                if chord < nearest[band].0 {
                    nearest[band] = (chord, [a, b]);
                }
            }
        }
        for (actual, reference) in flat.into_iter().zip([1.169, 2.279, 1.169]) {
            assert!((actual - reference).abs() < 0.0006, "{actual}");
        }
        for ((distance, [a, b]), reference) in nearest.into_iter().zip(expected) {
            assert!((distance - reference).abs() < 0.0006, "{distance}");
            let delta = [b[0] - a[0], b[1] - a[1]];
            let raw_turn = read(turn, delta);
            let whole = -raw_turn.round();
            let angle = raw_turn + whole;
            let [x, y] = [angle + read(r, delta), angle + read(c, delta)];
            let element = [whole as i128, delta[0].into(), delta[1].into()];
            let exact = norm(element, 1, -2);
            assert_eq!(exact.abs(), 1);
            assert_eq!(crate::ring::Heptagon(element).norm(), Some(exact));
            assert!((angle * x * y - exact as f64).abs() < 2e-12);
        }
        assert_eq!(nearest[2].1, centre_pair);
    }
}

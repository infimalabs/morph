use super::super::cover_two_turns as two_turns;
use super::{Near, PI, TAU, Vec, ball_four, four_rests, golden_four};
use crate::cover;
use crate::{closest::closest_pair, turn};

#[test]
fn two_turns_enumerate_the_quotient_strip() {
    for roots in [
        [2., 2., 0., -1.],
        [2., 1., 2., -1.],
        [2., 1., 0., 0.],
        [f64::NAN; 4],
    ] {
        assert!(two_turns(roots, 16).is_none());
    }
    for rests @ [a, b, c, d] in [four_rests(), golden_four()] {
        // Independent construction: evaluate the polynomial at four roots,
        // interpolate from the first two values, then subtract that line.
        let readings = |i: f64, j: f64| {
            let f = |x: f64| x * x * (i + j * x);
            let m = (f(b) - f(a)) / (b - a);
            let k = f(a) - m * a;
            [k, m, f(c) - (k + m * c), f(d) - (k + m * d)]
        };
        let [_, _, x, y] = readings(1., 0.);
        let [_, _, u, v] = readings(0., 1.);
        let det = (x * v - u * y).abs();
        for n in [0, 1, 7, 63, 512, 1000] {
            let w = (det * n.max(1) as f64).sqrt();
            let inset = 0.5_f64.min(det.sqrt() / 2.);
            let top = 2. * w;
            // Invert the residual map on the enclosing rectangle.
            let ni = ((v.abs() * w + u.abs() * top) / det).ceil() as i64 + 1;
            let nj = ((y.abs() * w + x.abs() * top) / det).ceil() as i64 + 1;
            let mut expected = Vec::new();
            for i in -ni..=ni {
                for j in -nj..=nj {
                    let r = readings(i as f64, j as f64);
                    if (0.0..w).contains(&(r[2] + inset)) && (0.0..top).contains(&r[3]) {
                        expected.push(r);
                    }
                }
            }
            expected.sort_by(|a, b| a[3].total_cmp(&b[3]));
            assert!(expected.len() >= n as usize);
            let mut walk = two_turns(rests, n).unwrap();
            for (index, &[k, m, r, _]) in expected.iter().take(n as usize).enumerate() {
                let [s, t, h, o] = walk.next().unwrap();
                for diff in [k - s, m - t] {
                    assert!((diff - diff.round()).abs() < 1e-10);
                }
                assert!((h - (r + inset) / w).abs() < 1e-10);
                assert_eq!(o, turn::order(index as u64, n));
            }
            assert!(walk.next().is_none());
        }
    }
}

fn chart([a, b, h, v]: [f64; 4]) -> [f64; 4] {
    let (sa, ca) = (TAU * a).sin_cos();
    let (sb, cb) = (TAU * b).sin_cos();
    let r = v.sqrt().sqrt();
    let (x, y) = (r * (1. - h).sqrt(), r * h.sqrt());
    [x * ca, x * sa, y * cb, y * sb]
}

// Common physical probes, independent of either placement. Parameters are
// periodic in the two angles, clipped in the other coordinates. On a rim
// circle the unused angle and radial variables disappear.
fn hole(near: &Near<'_, 4>, spacing: f64, region: usize) -> f64 {
    let probe = |[a, b, h, v]: [f64; 4]| {
        let (h, v) = match region {
            0 => {
                let lo = (3. * spacing * 2_f64.sqrt()).powi(4);
                let hi = (1. - spacing).powi(4);
                let v = lo + (hi - lo) * v;
                let min = (3. * spacing).powi(2) / v.sqrt();
                (min + (1. - 2. * min) * h, v)
            }
            1 => (h, 1.),
            2 => (0., 1.),
            _ => (1., 1.),
        };
        near.nearest(&chart([a, b, h, v]), usize::MAX)
    };
    // Halton starts; ascend from the 16 most empty, including circle starts
    // on the full rim. All reported radii are witnessed lower bounds.
    let radical = |mut n: u32, base: u32| {
        let mut x = 0.;
        let mut w = 1.;
        while n > 0 {
            w /= f64::from(base);
            x += f64::from(n % base) * w;
            n /= base;
        }
        x
    };
    let mut best = [(0., [0.; 4]); 16];
    for i in 1..=8192 {
        let mut p = [2, 3, 5, 7].map(|b| radical(i, b));
        if region == 1 && i % 8 < 2 {
            p[2] = f64::from(i % 8);
        }
        let d = probe(p);
        if d > best[0].0 {
            best[0] = (d, p);
            best.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
    }
    let mut largest = 0.0_f64;
    for (mut d, mut p) in best {
        let mut step = 0.08;
        while step > 1e-6 {
            let mut moved = false;
            for k in 0..4 {
                for s in [-step, step] {
                    let mut q = p;
                    q[k] = if k < 2 {
                        (q[k] + s).rem_euclid(1.)
                    } else {
                        (q[k] + s).clamp(0., 1.)
                    };
                    let next = probe(q);
                    if next > d {
                        d = next;
                        p = q;
                        moved = true;
                    }
                }
            }
            if !moved {
                step *= 0.5;
            }
        }
        largest = largest.max(d);
    }
    largest / spacing
}

/// Closest pair and largest hole, in thousandths of a spacing, clear of the
/// rim, on it, and on the rim circle of each plane, for one turn and then
/// two under each law at `count` dots, with the dots in two slabs of the
/// last coordinate when `slabs` names them.
fn planes(count: u64, expected: [[i32; 8]; 4], slabs: Option<[[usize; 2]; 4]>) {
    let mut expected = expected.into_iter();
    let mut slabs = slabs.map(<[_; 4]>::into_iter);
    for (disc, rests) in [(1957, four_rests()), (725, golden_four())] {
        let spacing = (PI * PI / (2. * count as f64)).sqrt().sqrt();
        for turns in [1, 2] {
            let points: Vec<_> = if turns == 1 {
                cover::rests(rests, count).unwrap().map(ball_four).collect()
            } else {
                two_turns(rests, count).unwrap().map(chart).collect()
            };
            if let Some(slabs) = &mut slabs {
                let kept =
                    [0.0, -0.8].map(|w| points.iter().filter(|p| (p[3] - w).abs() <= 0.05).count());
                assert_eq!(kept, slabs.next().unwrap(), "{disc} {turns}");
            }
            let near = Near::new(&points, spacing * 1.25);
            let row: [[f64; 2]; 4] = core::array::from_fn(|region| {
                let subset: Vec<_> = points
                    .iter()
                    .copied()
                    .filter(|p| {
                        let (a, b) = (p[0].hypot(p[1]), p[2].hypot(p[3]));
                        let rim = a.hypot(b) >= 1. - spacing;
                        match region {
                            0 => !rim && a.min(b) >= 3. * spacing,
                            1 => rim,
                            2 => rim && b <= spacing,
                            _ => rim && a <= spacing,
                        }
                    })
                    .collect();
                [
                    closest_pair(&subset) / spacing,
                    hole(&near, spacing, region),
                ]
            });
            std::println!("{disc} {count} {turns}: {row:.3?}");
            for (got, want) in row.into_iter().flatten().zip(expected.next().unwrap()) {
                assert!(
                    (got * 1000. - f64::from(want)).abs() <= 0.51,
                    "{disc} {count} {turns}: {got} vs {want}/1000"
                );
            }
        }
    }
}

#[test]
fn two_turns_compare_both_rotation_planes() {
    planes(
        4096,
        [
            [1939, 933, 647, 1141, 829, 995, 647, 1063],
            [3563, 913, 398, 1439, 484, 1233, 398, 1439],
            [1859, 871, 565, 1260, 953, 1024, 565, 1260],
            [2244, 961, 618, 1281, 766, 1016, 618, 1195],
        ],
        None,
    );
}

#[test]
fn at_32768_dots_two_turns_compare_both_rotation_planes() {
    planes(
        32768,
        [
            [773, 907, 606, 1162, 875, 1030, 606, 1050],
            [779, 947, 252, 1704, 347, 1515, 252, 1686],
            [874, 907, 497, 1807, 912, 973, 497, 1807],
            [666, 1015, 581, 1222, 639, 1059, 663, 1111],
        ],
        Some([[2779, 598], [2788, 599], [2780, 605], [2771, 610]]),
    );
}

//! Even coverings of a region of any rank by one step applied to itself:
//! rank the order into slabs by the region's measure, then cover each slab
//! one rank lower, down to [`cover::golden`].
//!
//! The region is the caller's, described axis by axis through [`Slabs`];
//! [`Round`] names the ball's radius and the sphere's polar angle, and
//! [`cover_ball`] and [`cover_sphere`] lay points with them. In the tests no
//! two dots fall closer than 0.8 of the ideal spacing, the `D`th root of the
//! volume per dot, in the 3-ball at every count from 1,000 to 131,072 (0.814
//! at worst, at 4,500), nor than 0.7 at five 4-ball counts from 20,000 to 500,000;
//! a caller's cube read as square sheets holds 0.9. Hard slabs to the
//! centre are a measured reference, not the wanted form: they keep dots
//! apart, but read as layers. Open: the slab count is rounded, so the
//! layout re-forms when the count crosses a threshold; whether a fractional
//! rank deserves a name; whether the base should stay [`cover::golden`].

use crate::cover;
use crate::split::whole_units;

/// One axis of a region, read as slabs one dot spacing thick across it: how
/// the region's measure lies along the axis. [`cover_layered`] ranks the
/// order into slabs by this measure and covers each slab one rank lower.
pub trait Slabs {
    /// How many slabs a region of `dots` dots takes, each about one dot
    /// spacing thick. Zero is read as one.
    fn count(&self, dots: u64) -> u64;
    /// The share of the region's measure in its first `end` of `slabs`
    /// slabs: nondecreasing in `end`, zero at zero and one at `slabs`.
    fn below(&self, end: u64, slabs: u64) -> f64;
    /// Where slab `slab` of `slabs` sits on the axis, as the share the chart
    /// reads.
    fn at(&self, slab: u64, slabs: u64) -> f64;
}

/// The shares of dot `dot` of `count` for a region read as nested slabs,
/// the outermost axis first in `axes`. The order is cut into whole-dot
/// slabs at the shares [`Slabs::below`] gives, rounded as
/// [`Weights::ends`](crate::split::Weights::ends) rounds; the dot's slab and
/// its offset there are found as
/// [`Partition::locate`](crate::partition::Partition::locate) finds them;
/// the slab's own dots are then covered one rank lower the same way, down to
/// [`cover::golden`] of the offset in the innermost slab. Turns add, so that
/// covering turned by the golden turn of the slab's start is
/// [`golden`](crate::turn::golden)`(dot)`,
/// and nothing is kept between dots. The shares are `cover::golden`'s pair, then
/// each slab's [`Slabs::at`] from the innermost axis out, so the outermost
/// is last, as the order is in [`cover::golden`]. With no axes this is
/// [`cover::golden`]. `None` for `dot` not below `count`, for `D` other than two
/// more than the axes, or where an axis's measure decreases.
pub fn cover_layered<const D: usize>(
    dot: u64,
    count: u64,
    axes: &[&dyn Slabs],
) -> Option<[f64; D]> {
    let mut shares = [0.0; D];
    layered(dot, count, axes, &mut shares)?;
    Some(shares)
}

fn layered(dot: u64, count: u64, axes: &[&dyn Slabs], shares: &mut [f64]) -> Option<()> {
    if dot >= count || shares.len() != axes.len() + 2 {
        return None;
    }
    let (mut offset, mut span) = (dot, count);
    for (axis, slot) in axes.iter().zip(shares[2..].iter_mut().rev()) {
        let slabs = axis.count(span).max(1);
        let end = |slab: u64| {
            if slab + 1 >= slabs {
                return span;
            }
            let cut = axis.below(slab + 1, slabs);
            whole_units(if cut > 0.0 { cut.min(1.0) } else { 0.0 }, span)
        };
        // The first slab whose end lies past the offset.
        let (mut slab, mut last) = (0, slabs - 1);
        while slab < last {
            let middle = slab + (last - slab) / 2;
            if end(middle) > offset {
                last = middle;
            } else {
                slab = middle + 1;
            }
        }
        let start = if slab == 0 { 0 } else { end(slab - 1) };
        offset = offset.checked_sub(start)?;
        span = end(slab).checked_sub(start)?;
        *slot = axis.at(slab, slabs);
    }
    let [around, _] = cover::golden(dot, count);
    let [_, along] = cover::golden(offset, span);
    shares[0] = around;
    shares[1] = along;
    Some(())
}

/// The two round axes the library names. Each is read in `d` dimensions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Round {
    /// The radius of the unit ball in `d` dimensions, a share of one. Its
    /// slabs are shells a dot spacing thick, shell `k` of `K` weighing
    /// `(k+1)^d - k^d`, each sitting where its sphere's area times the
    /// thickness is its measure.
    Ball(u32),
    /// The polar angle of the unit sphere in `d` dimensions, a share of a
    /// half turn. Its slabs are spheres one rank lower, weighing the
    /// integral of `sin^(d-2)` across them, each sitting at the angle of its
    /// mean density.
    Sphere(u32),
}

impl Slabs for Round {
    fn count(&self, dots: u64) -> u64 {
        let dots = dots as f64;
        let slabs = match *self {
            Self::Ball(d) => (dots / ball_volume(d)).powf(1.0 / f64::from(d)),
            Self::Sphere(d) => {
                let area = f64::from(d) * ball_volume(d);
                core::f64::consts::PI * (dots / area).powf(1.0 / f64::from(d - 1))
            }
        };
        slabs.round() as u64
    }

    fn below(&self, end: u64, slabs: u64) -> f64 {
        match *self {
            // Whole numbers while K^d stays below 2^53, so one rounding: the
            // cut split::Weights makes of the weights (k+1)^d - k^d.
            Self::Ball(d) => (end as f64).powi(d as i32) / (slabs as f64).powi(d as i32),
            Self::Sphere(d) => {
                let angle = core::f64::consts::PI * end as f64 / slabs as f64;
                sine_integral(d - 2, angle) / sine_integral(d - 2, core::f64::consts::PI)
            }
        }
    }

    fn at(&self, slab: u64, slabs: u64) -> f64 {
        let (k, total) = (slab as f64, slabs as f64);
        match *self {
            Self::Ball(d) => {
                let d = d as i32;
                let weight = (k + 1.0).powi(d) - k.powi(d);
                (weight / f64::from(d)).powf(1.0 / f64::from(d - 1)) / total
            }
            Self::Sphere(d) => {
                let power = d - 2;
                if power == 0 || 2 * slab + 1 == slabs {
                    return (k + 0.5) / total;
                }
                let pi = core::f64::consts::PI;
                let (low, high) = (pi * k / total, pi * (k + 1.0) / total);
                let mean = (sine_integral(power, high) - sine_integral(power, low)) / (high - low);
                let angle = mean.powf(1.0 / f64::from(power)).min(1.0).asin();
                if 2 * slab + 1 < slabs {
                    angle / pi
                } else {
                    1.0 - angle / pi
                }
            }
        }
    }
}

/// The volume of the unit ball in `d` dimensions.
fn ball_volume(d: u32) -> f64 {
    let mut volume = if d.is_multiple_of(2) { 1.0 } else { 2.0 };
    for n in (2 + d % 2..=d).step_by(2) {
        volume *= core::f64::consts::TAU / f64::from(n);
    }
    volume
}

/// The integral of `sin^power` from zero to `angle`.
fn sine_integral(power: u32, angle: f64) -> f64 {
    let (sine, cosine) = angle.sin_cos();
    let half = (0.5 * angle).sin();
    let mut integral = if power.is_multiple_of(2) {
        angle
    } else {
        2.0 * half * half
    };
    for n in (2 + power % 2..=power).step_by(2) {
        let n = f64::from(n);
        integral = (n - 1.0) / n * integral - sine.powi(n as i32 - 1) * cosine / n;
    }
    integral
}

/// Dot `dot` of `count` in the unit ball of `D` dimensions, `D` at least
/// three: shells by [`Round::Ball`], each a sphere covered by
/// [`cover_sphere`]'s step. `None` for `dot` not below `count`.
pub fn cover_ball<const D: usize>(dot: u64, count: u64) -> Option<[f64; D]> {
    const { assert!(D >= 3) };
    let rounds: [Round; D] = core::array::from_fn(|i| match i {
        0 => Round::Ball(D as u32),
        _ => Round::Sphere((D + 1 - i) as u32),
    });
    let axes: [&dyn Slabs; D] = core::array::from_fn(|i| &rounds[i] as &dyn Slabs);
    let mut shares = [0.0; D];
    layered(dot, count, &axes[..D - 2], &mut shares)?;
    let mut point = sphere_point(&shares);
    let radius = shares[D - 1];
    point.iter_mut().for_each(|x| *x *= radius);
    Some(point)
}

/// Dot `dot` of `count` on the unit sphere in `D` dimensions, `D` at least
/// three: slabs by [`Round::Sphere`] down to the 2-sphere, which reads
/// [`cover::golden`] by height, equal in area. `None` for `dot` not below
/// `count`.
pub fn cover_sphere<const D: usize>(dot: u64, count: u64) -> Option<[f64; D]> {
    const { assert!(D >= 3) };
    let rounds: [Round; D] = core::array::from_fn(|i| Round::Sphere((D - i) as u32));
    let axes: [&dyn Slabs; D] = core::array::from_fn(|i| &rounds[i] as &dyn Slabs);
    let mut shares = [0.0; D];
    layered(dot, count, &axes[..D - 3], &mut shares[..D - 1])?;
    Some(sphere_point(&shares))
}

/// The point on the unit sphere in `D` dimensions with these shares: the
/// 2-sphere's turn and height, then each polar angle from the innermost
/// out. A share past the sphere's (the ball's radius) is not read.
fn sphere_point<const D: usize>(shares: &[f64; D]) -> [f64; D] {
    let mut point = [0.0; D];
    let (around, along) = (core::f64::consts::TAU * shares[0], shares[1]);
    let ring = 2.0 * (along * (1.0 - along)).sqrt();
    point[0] = ring * around.cos();
    point[1] = ring * around.sin();
    point[2] = 1.0 - 2.0 * along;
    for n in 3..D {
        let (sine, cosine) = (core::f64::consts::PI * shares[n - 1]).sin_cos();
        point[..n].iter_mut().for_each(|x| *x *= sine);
        point[n] = cosine;
    }
    point
}

#[cfg(test)]
mod tests {
    use super::{Round, Slabs, ball_volume, cover_ball, cover_layered, cover_sphere};
    use crate::closest::closest_pair;
    use crate::cover;
    use crate::split::Weights;
    use std::{thread, vec, vec::Vec};

    /// The closest pair over the ideal spacing `(volume / count)^(1/D)`.
    fn apart<const D: usize>(points: &[[f64; D]], volume: f64) -> f64 {
        closest_pair(points) / (volume / points.len() as f64).powf(1.0 / D as f64)
    }

    fn ball<const D: usize>(count: u64) -> f64 {
        let points: Vec<_> = (0..count)
            .map(|dot| cover_ball::<D>(dot, count).unwrap())
            .collect();
        apart(&points, ball_volume(D as u32))
    }

    /// A region the library does not name: the unit cube read as square
    /// sheets one spacing apart, each sheet `cover::golden` on the square.
    struct Height;

    impl Slabs for Height {
        fn count(&self, dots: u64) -> u64 {
            (dots as f64).cbrt().round() as u64
        }
        fn below(&self, end: u64, slabs: u64) -> f64 {
            end as f64 / slabs as f64
        }
        fn at(&self, slab: u64, slabs: u64) -> f64 {
            (slab as f64 + 0.5) / slabs as f64
        }
    }

    #[test]
    fn without_axes_the_layered_cover_is_golden() {
        for count in [1, 7, 1_000] {
            for dot in 0..count {
                assert_eq!(
                    cover_layered::<2>(dot, count, &[]),
                    Some(cover::golden(dot, count))
                );
            }
            assert_eq!(cover_layered::<2>(count, count, &[]), None);
            assert_eq!(cover_layered::<3>(0, count, &[]), None);
        }
    }

    /// The ball's shells are the order cut by `split::Weights` of the shell
    /// volumes, and the outer shell's dots are the sphere's covering of its
    /// own dots, scaled to the shell and turned by its start's golden turn.
    fn shells_cut_by_weights_and_the_outer_is_the_sphere<const D: usize>(count: u64) {
        let axis = Round::Ball(D as u32);
        let slabs = axis.count(count);
        let power = |k: u64| (k as f64).powi(D as i32);
        let weights: Vec<f64> = (0..slabs).map(|k| power(k + 1) - power(k)).collect();
        let mut ends = vec![0; slabs as usize];
        let shells = Weights::of(&weights)
            .unwrap()
            .partition(count, &mut ends)
            .unwrap();
        let outer = shells.range(slabs as usize - 1).unwrap();
        let radius = axis.at(slabs - 1, slabs);
        let turn = core::f64::consts::TAU * cover::golden(outer.start, 1)[0];
        let (sine, cosine) = turn.sin_cos();
        let mut held = 0;
        for dot in 0..count {
            let point = cover_ball::<D>(dot, count).unwrap();
            let (shell, offset) = shells.locate(dot).unwrap();
            let length = point.iter().map(|x| x * x).sum::<f64>().sqrt();
            assert!(
                (length - axis.at(shell as u64, slabs)).abs() < 1e-12,
                "{dot}"
            );
            if outer.contains(&dot) {
                let lower = cover_sphere::<D>(offset, outer.end - outer.start).unwrap();
                let mut expected = lower.map(|x| radius * x);
                expected[0] = radius * (cosine * lower[0] - sine * lower[1]);
                expected[1] = radius * (sine * lower[0] + cosine * lower[1]);
                assert!(
                    point
                        .iter()
                        .zip(expected)
                        .all(|(p, e)| (p - e).abs() < 1e-12)
                );
                held += 1;
            }
        }
        // The outer shell holds about D/K of the dots.
        let share = held as f64 / count as f64 * slabs as f64 / D as f64;
        assert!((0.8..1.0).contains(&share), "{share}");
        assert_eq!(cover_ball::<D>(count, count), None);
    }

    #[test]
    fn ball_shells_are_weights_and_the_outer_shell_is_the_sphere_covering() {
        shells_cut_by_weights_and_the_outer_is_the_sphere::<3>(10_000);
        shells_cut_by_weights_and_the_outer_is_the_sphere::<4>(20_000);
    }

    /// The closest pair over the ideal spacing bounds it everywhere in the
    /// region, centre, poles and rim alike.
    #[test]
    fn the_step_keeps_dots_apart_in_balls_and_a_callers_cube() {
        for count in [1_000, 4_181, 10_000, 32_768] {
            let three = ball::<3>(count);
            assert!(three >= 0.8, "{count}: {three}");
        }
        let four = ball::<4>(20_000);
        assert!(four >= 0.7, "{four}");
        for count in [1_000, 10_000, 32_768] {
            let cube: Vec<[f64; 3]> = (0..count)
                .map(|dot| cover_layered(dot, count, &[&Height]).unwrap())
                .collect();
            let sheets = apart(&cube, 1.0);
            assert!(sheets >= 0.9, "{count}: {sheets}");
        }
    }

    /// Every count from 1,000 to 131,072 in the 3-ball, and the 4-ball from
    /// 20,000 to 500,000: `cargo test --release --features experimental
    /// layered -- --ignored`.
    #[test]
    #[ignore = "every count to 131,072; minutes in release"]
    fn every_ball_count_keeps_dots_apart() {
        let threads = thread::available_parallelism().map_or(1, |n| n.get() as u64);
        let worst = thread::scope(|scope| {
            let workers: Vec<_> = (0..threads)
                .map(|first| {
                    scope.spawn(move || {
                        (1_000 + first..=131_072)
                            .step_by(threads as usize)
                            .map(|count| (ball::<3>(count), count))
                            .min_by(|a, b| a.0.total_cmp(&b.0))
                            .unwrap()
                    })
                })
                .collect();
            workers
                .into_iter()
                .map(|worker| worker.join().unwrap())
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .unwrap()
        });
        assert!(worst.0 >= 0.8, "{worst:?}");
        for count in [20_000, 50_000, 100_000, 200_000, 500_000] {
            let apart = ball::<4>(count);
            assert!(apart >= 0.7, "{count}: {apart}");
        }
    }
}

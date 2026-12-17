use super::{Chart, DISK};
use core::f64::consts::{FRAC_PI_6, PI};

/// A prepared ball-to-cube frame with the ball's shell addresses. This is
/// not the depth address of [`Chart::Cube`], and changes no chart route.
/// The centered solid is `(1-t)|p|₂² + t|p|∞² ≤ h²`, with `h` its half-width.
/// [`Self::at`] matches the chart ball's scale and position. [`Self::equal_volume`]
/// holds the cube's volume and center instead. Both carry normalized cone
/// volume, not solid angle. See `docs/research/phase/shell/cube.md`.
#[derive(Clone, Copy, Debug)]
pub struct ShellCube {
    round: f64,
    width: f64,
    angle: f64,
    center: f64,
    ball: bool,
}

// atan(sqrt(1+2a)) - π/4, without subtraction near the cube.
fn wedge_angle(a: f64) -> f64 {
    (2.0 * a / (1.0 + (1.0 + 2.0 * a).sqrt()).powi(2)).atan()
}

impl ShellCube {
    /// Prepare the ball at 0, the shell-read cube at 1, or a rounded cube
    /// between them. Read the same frames in reverse to return to the ball.
    #[must_use]
    pub fn at(amount: f64) -> Option<Self> {
        if !(0.0..=1.0).contains(&amount) {
            return None;
        }
        let round = 1.0 - amount;
        let center = round * (DISK / 2.0);
        Some(Self {
            round,
            width: center + amount,
            angle: wedge_angle(round),
            center,
            ball: amount == 0.0,
        })
    }

    /// Round out the same shells about the origin at constant volume 8.
    /// At 0 the ball has radius `cbrt(6/π)`, at 1 the cube has side 2.
    /// Every coordinate stays between ± the ball radius throughout.
    ///
    /// In each of 48 wedges the cone volume at unit half-width is
    /// `∫∫ (1 + a(x² + y²))^(-3/2) dy dx / 3 = angle / (3a)` for
    /// `0 ≤ y ≤ x ≤ 1`, `a = 1 − amount`. It decreases with `a`, so
    /// the required half-width is greatest at the ball. At the cube
    /// the integral is `1/6`, already giving volume 8.
    #[must_use]
    pub fn equal_volume(amount: f64) -> Option<Self> {
        let mut frame = Self::at(amount)?;
        frame.center = 0.0;
        if frame.round != 0.0 {
            frame.width = (frame.round / (2.0 * frame.angle)).cbrt();
        }
        Some(frame)
    }

    /// Place the ball's longitude, equal-area height and enclosed-volume
    /// shares. At volume 1 the directions cover the entire boundary; at 0
    /// they meet at its center. Refuses a share outside `[0,1]`.
    #[must_use]
    pub fn place(&self, shares: [f64; 3]) -> Option<[f64; 3]> {
        // Only the chart-scale ball needs the chart's exact rounding.
        if self.ball && self.center != 0.0 {
            return Chart::Ball.place(&shares);
        }
        if !shares.iter().all(|s| (0.0..=1.0).contains(s)) {
            return None;
        }
        let [u, v, w] = shares;
        let (sin, cos) = (PI * (2.0 * u - 1.0)).sin_cos();
        let ring = 2.0 * (v * (1.0 - v)).sqrt();
        let ray = [ring * sin, 2.0 * v - 1.0, ring * cos];
        if self.ball {
            let radius = self.width * w.cbrt();
            return Some(ray.map(|x| x * radius));
        }
        // One of 48 congruent wedges, (1,x,y) with 0 ≤ y ≤ x ≤ 1.
        let mut axes = [0, 1, 2];
        axes.sort_unstable_by(|&i, &j| ray[j].abs().total_cmp(&ray[i].abs()));
        let [i, j, k] = axes;
        let x = (ray[j] / ray[i]).abs();
        let y = (ray[k] / ray[i]).abs();
        let a = self.round;
        // Marginal quantile of x and conditional quantile of y at x.
        let f = wedge_angle(x * x) / (FRAC_PI_6 * 0.5);
        let g = if x == 0.0 {
            0.0
        } else {
            y / x * ((1.0 + 2.0 * x * x) / (1.0 + x * x + y * y)).sqrt()
        };
        let x = if x == 1.0 {
            1.0
        } else if a == 0.0 {
            f.sqrt()
        } else {
            let q = (f * self.angle).tan();
            (2.0 * q / a).sqrt() / (1.0 - q)
        };
        let ax = a * x * x;
        let y = x * g * ((1.0 + ax) / (1.0 + ax * (2.0 - g * g))).sqrt();
        let scale = w.cbrt() * self.width / (1.0 + a * (x * x + y * y)).sqrt();
        let mut p = [0.0; 3];
        p[i] = scale.copysign(ray[i]);
        p[j] = (scale * x).copysign(ray[j]);
        p[k] = (scale * y).copysign(ray[k]);
        p[1] += self.center;
        Some(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::experimental::bend::distance;

    #[test]
    fn shell_cube_carries_volume_at_the_old_ball_addresses() {
        for t in [-1.0, 1.01, f64::NAN] {
            assert!(ShellCube::at(t).is_none());
        }
        for t in [0.0, 1e-12, 0.25, 0.75, 1.0 - 1e-12, 1.0] {
            let frame = ShellCube::at(t).unwrap();
            for s in [[-0.1, 0.5, 0.5], [0.5, f64::NAN, 0.5], [0.5, 0.5, 1.1]] {
                assert!(frame.place(s).is_none());
            }
            let a = 1.0 - t;
            let volume = if a == 0.0 {
                8.0
            } else {
                16.0 * frame.width.powi(3) * wedge_angle(a) / a
            };
            for (u, v) in [
                (0.0, 0.0),
                (1.0, 1.0),
                (0.5, 0.5),
                (0.13, 0.7),
                (0.89, 0.11),
            ] {
                for w in [0.0, 0.125, 0.9, 1.0] {
                    let s = [u, v, w];
                    let p = frame.place(s).unwrap();
                    if t == 0.0 {
                        assert_eq!(p, Chart::Ball.place(&s).unwrap());
                    } else if t <= 1e-12 {
                        assert!(distance(p, Chart::Ball.place(&s).unwrap()) < 5e-12);
                    }
                    let q = [p[0], p[1] - frame.center, p[2]];
                    let m = q.into_iter().map(f64::abs).fold(0.0, f64::max);
                    let r = (a * q.iter().map(|x| x * x).sum::<f64>() + t * m * m).sqrt();
                    assert!(((r / frame.width).powi(3) - w).abs() < 5e-14);
                }
            }
            check_local_volume(frame, volume);
        }
    }

    // Differentiate the actual placement in the open share cube. The
    // signed determinant checks orientation as well as volume per share.
    fn check_local_volume(frame: ShellCube, volume: f64) {
        for s in crate::cover::crystal(32) {
            let s = s.map(|q| 0.013 + 0.974 * q);
            let d = [0, 1, 2].map(|i| {
                let mut lo = s;
                let mut hi = s;
                lo[i] -= 1e-7;
                hi[i] += 1e-7;
                let l = frame.place(lo).unwrap();
                let h = frame.place(hi).unwrap();
                [0, 1, 2].map(|j| (h[j] - l[j]) / 2e-7)
            });
            let det = (0..3)
                .map(|i| {
                    let (j, k) = ((i + 1) % 3, (i + 2) % 3);
                    d[0][i] * (d[1][j] * d[2][k] - d[1][k] * d[2][j])
                })
                .sum::<f64>();
            assert!((det / volume - 1.0).abs() < 1e-6, "{frame:?} {s:?} {det}");
        }
    }

    #[test]
    fn equal_volume_trades_face_reach_for_corners_without_losing_a_shell() {
        for t in [-0.1, 1.1, f64::NAN] {
            assert!(ShellCube::equal_volume(t).is_none());
        }
        let radius = (6.0 / PI).cbrt();
        let corner = [0.625, 0.5 + 0.5 / 3.0_f64.sqrt(), 1.0];
        let (mut face, mut diagonal) = (radius, radius);
        for t in [0.0, 1e-12, 0.25, 0.5, 0.75, 1.0 - 1e-12, 1.0] {
            let frame = ShellCube::equal_volume(t).unwrap();
            check_local_volume(frame, 8.0);
            assert!(frame.place([0.5, f64::NAN, 1.0]).is_none());
            let at = |s| frame.place(s).unwrap();
            let tip = at(corner);
            let next_face = at([0.75, 0.5, 1.0])[0];
            let next_diagonal = distance(tip, [0.0; 3]);
            assert!(next_face <= face + 1e-14 && next_diagonal >= diagonal - 1e-14);
            (face, diagonal) = (next_face, next_diagonal);
            assert!(distance(at([0.0, 0.4, 1.0]), at([1.0, 0.4, 1.0])) < 1e-14);
            for delta in [-1e-9, 1e-9] {
                let [u, v, w] = corner;
                assert!(distance(tip, at([u + delta, v, w])) < 1e-7);
            }
            for [u, v, _] in crate::cover::crystal(32).chain([corner, [0.0, 0.0, 1.0]]) {
                let skin = at([u, v, 1.0]);
                assert!(skin.iter().all(|x| x.abs() <= radius + 1e-14));
                assert_eq!(at([u, v, 0.0]), [0.0; 3]);
                assert!(distance(at([u, v, 0.125]), skin.map(|x| x / 2.0)) < 1e-14);
                if t == 0.0 {
                    assert!((distance(skin, [0.0; 3]) - radius).abs() < 1e-14);
                }
                if t == 1.0 {
                    assert_eq!(Some(skin), ShellCube::at(t).unwrap().place([u, v, 1.0]));
                }
            }
        }
        assert_eq!(face, 1.0);
        assert!((diagonal - 3.0_f64.sqrt()).abs() < 1e-14);
    }

    #[test]
    fn outer_shell_addresses_reach_each_signed_cube_face() {
        let cube = ShellCube::at(1.0).unwrap();
        // Longitude and equal-area height name a direction even at the
        // cube endpoint. Its third share is enclosed volume, not depth.
        for (u, v, axis) in [
            (0.25, 0.5, [-1., 0., 0.]),
            (0.75, 0.5, [1., 0., 0.]),
            (0.5, 0.0, [0., -1., 0.]),
            (0.5, 1.0, [0., 1., 0.]),
            (0.0, 0.5, [0., 0., -1.]),
            (0.5, 0.5, [0., 0., 1.]),
        ] {
            for (w, scale) in [(1.0, 1.0), (0.125, 0.5)] {
                let p = cube.place([u, v, w]).unwrap();
                assert!(
                    distance(p, axis.map(|x| x * scale)) < 1e-14,
                    "{u} {v} {w}: {p:?}"
                );
            }
        }
    }

    #[test]
    #[ignore = "research replay: compare the current depth route with the shell addresses"]
    fn shell_cube_compares_travel_and_the_outer_shell() {
        let dots: std::vec::Vec<_> = crate::cover::crystal(2048).collect();
        let mut forward = [[0.0; 2]; 2];
        for back in [false, true] {
            let (start, end) = if back {
                (Chart::Cube, Chart::Ball)
            } else {
                (Chart::Ball, Chart::Cube)
            };
            let route = start.route(end);
            for shell in [false, true] {
                let mut first = std::vec![[0.0; 3]; dots.len()];
                let mut last = first.clone();
                let mut travel = 0.0;
                let mut chord = 0.0;
                let mut holes = [[0.0_f64; 3]; 2];
                for step in 0..=32 {
                    let t = f64::from(step) / 32.0;
                    let cube = ShellCube::at(if back { 1.0 - t } else { t }).unwrap();
                    let old = route.together(t).unwrap().prepare().unwrap();
                    let place = |s| {
                        if shell {
                            cube.place(s).unwrap()
                        } else {
                            old.lay(&s).unwrap().0
                        }
                    };
                    for (i, &s) in dots.iter().enumerate() {
                        let p = place(s);
                        if step == 0 {
                            first[i] = p;
                        } else {
                            travel += distance(last[i], p);
                        }
                        if step == 32 {
                            chord += distance(first[i], p);
                        }
                        last[i] = p;
                    }
                    if step == if back { 0 } else { 32 } {
                        let rim: std::vec::Vec<_> =
                            dots.iter().map(|&[u, v, _]| place([u, v, 1.0])).collect();
                        for x in [-1.0, 0.0, 1.0] {
                            for y in [-1.0, 0.0, 1.0] {
                                for z in [-1.0, 0.0, 1.0] {
                                    let q = [x, y, z];
                                    let n = q.iter().filter(|&&a| a != 0.0).count();
                                    if n > 0 {
                                        for (row, points) in holes.iter_mut().zip([&last, &rim]) {
                                            let gap = points
                                                .iter()
                                                .map(|&p| distance(p, q))
                                                .fold(f64::INFINITY, f64::min);
                                            row[n - 1] = row[n - 1].max(gap);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                let means = [travel, chord].map(|s| s / dots.len() as f64);
                std::println!(
                    "shell={shell} back={back}: travel/chord {means:.6?}, boundary distances {holes:.6?}"
                );
                if back {
                    for (x, y) in means.into_iter().zip(forward[usize::from(shell)]) {
                        assert!((x - y).abs() < 1e-12);
                    }
                } else {
                    forward[usize::from(shell)] = means;
                }
            }
        }
    }

    /// The radius selecting volume share `w` on a ray occupied over sorted,
    /// disjoint, positive-length `intervals`: whole intervals are skipped by
    /// their cone volume `b³ − a³`, the selected one is inverted, a tie
    /// takes the next start, and an empty ray has no radius.
    fn occupied_radius(intervals: &[[f64; 2]], w: f64) -> Option<f64> {
        let last = intervals.last()?[1];
        if w == 1.0 {
            return Some(last);
        }
        let cube = |[a, b]: [f64; 2]| b.powi(3) - a.powi(3);
        let mut mass = w * intervals.iter().copied().map(cube).sum::<f64>();
        for &[a, b] in intervals {
            if mass == 0.0 {
                return Some(a);
            }
            let width = cube([a, b]);
            if mass < width {
                return Some((a.powi(3) + mass).cbrt().clamp(a, b));
            }
            mass -= width;
        }
        Some(last)
    }

    #[test]
    fn a_ray_through_a_gap_reads_volume_only_where_it_is_occupied() {
        let two = [[0.0, 1.0], [2.0, 3.0]];
        // The first interval holds 1 of 20: the cut is 1/20, not halfway.
        let cut = 1.0_f64 / 20.0;
        for w in [
            0.0,
            1.0 / 40.0,
            cut.next_down(),
            cut,
            cut.next_up(),
            0.5,
            1.0,
        ] {
            let r = occupied_radius(&two, w).unwrap();
            if w < cut {
                assert!((0.0..=1.0).contains(&r), "{w}: {r}");
            } else {
                assert!((2.0..=3.0).contains(&r), "{w}: {r}");
            }
            // The occupied volume up to r, however the interval was chosen.
            let volume = (r.min(1.0).powi(3) + (r.powi(3) - 8.0).max(0.0)) / 20.0;
            assert!((volume - w).abs() <= 1e-15, "{w}: {volume}");
        }
        assert_eq!(occupied_radius(&two, cut), Some(2.0));
        assert_eq!(occupied_radius(&[[0.0, 4.0]], 1.0 / 8.0), Some(2.0));
        assert_eq!(occupied_radius(&[[2.0, 3.0]], 0.0), Some(2.0));
        assert_eq!(occupied_radius(&[], 0.5), None);
    }
}

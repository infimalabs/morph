//! Track arrival indices, not screen positions. A cut can hide a neighbor,
//! but neither a cut nor a turn of the camera replaces it.

use super::{Group, K, STRIDE};
use crate::camera::project;
use crate::knife::Knife;
use std::fmt::Write;

fn xyz(dot: &[f32]) -> [f32; 3] {
    [dot[0], dot[1], dot[2]]
}

pub(crate) fn at(points: &[f32], i: usize) -> [f32; 3] {
    xyz(&points[i * STRIDE..])
}

pub(crate) struct Screen<'a> {
    pub matrix: &'a [f32; 16],
    pub size: [f32; 2],
    pub knife: Option<Knife>,
}

impl Screen<'_> {
    pub fn visible(&self, p: [f32; 3]) -> Option<([f32; 2], f32)> {
        if self.knife.is_some_and(|k| k.removes(p)) {
            return None;
        }
        let [x, y] = project(self.matrix, p)?;
        if x.abs() > 1. || y.abs() > 1. {
            return None;
        }
        let m = self.matrix;
        let row = |i: usize| m[i] * p[0] + m[i + 4] * p[1] + m[i + 8] * p[2] + m[i + 12];
        let depth = row(2) / row(3);
        let [w, h] = self.size;
        (depth.abs() <= 1.).then_some(([(1. + x) * w * 0.5, (1. - y) * h * 0.5], depth))
    }

    /// A hit belongs to the front dot. In a gap allow a small snap to the
    /// nearest centre, so even a one-pixel dot is selectable on a phone.
    pub fn pick(&self, points: &[f32], [x, y]: [f32; 2], radius: f32) -> Option<usize> {
        let mut best = (12.0_f32.powi(2), f32::INFINITY);
        let mut hit = None;
        for (i, dot) in points.chunks_exact(STRIDE).enumerate() {
            let Some(([a, b], depth)) = self.visible(xyz(dot)) else {
                continue;
            };
            let d = (a - x).powi(2) + (b - y).powi(2);
            let score = (d.max(radius * radius), depth);
            if score < best {
                best = score;
                hit = Some(i);
            }
        }
        hit
    }
}

/// Only the pinned group travels in the link. Coincidences belong to
/// the current frame and can include more than the eight neighbors.
#[derive(Clone, Copy)]
pub(crate) struct Nearest {
    pub group: Group,
    ninth: usize,
    pub count_here: usize,
    pub next_here: usize,
}

impl Nearest {
    /// At most eight arrivals can be in the held group. The first outsider
    /// must therefore appear in the first nine, even if all nine tie.
    pub fn outside(&self, points: &[f32], held: &Group) -> f64 {
        debug_assert_eq!(self.group.center, held.center);
        let i = self
            .group
            .others
            .into_iter()
            .find(|i| !held.others.contains(i))
            .unwrap_or(self.ninth);
        distance2(at(points, held.center), at(points, i)).sqrt()
    }
}

// Rank and compare before rounding lengths to f32 for the shared link.
fn distance2(a: [f32; 3], b: [f32; 3]) -> f64 {
    let d = |i: usize| f64::from(a[i]) - f64::from(b[i]);
    d(0).powi(2) + d(1).powi(2) + d(2).powi(2)
}

#[derive(Clone, Copy)]
pub(crate) enum Motion {
    Shortest,
    Ray([f64; 3]),
    LoopXY,
}

#[derive(Clone, Copy)]
pub(crate) struct Tie {
    pub gold: usize,
    pub outsider: usize,
    /// Straight travel, or the radius of the first tangent loop.
    pub distance: f64,
    pub shift: [f64; 3],
}

impl Tie {
    /// Fraction of the way to this comparison, not of the radius gap.
    pub fn trial(self, points: &[f32], center: usize, fraction: f64) -> ([f64; 3], f64, f64) {
        let start = at(points, center);
        let moved = std::array::from_fn(|k| f64::from(start[k]) + fraction * self.shift[k]);
        let range = |i| {
            let p = at(points, i);
            let d = |k: usize| f64::from(p[k]) - moved[k];
            d(0).hypot(d(1)).hypot(d(2))
        };
        (moved, range(self.gold), range(self.outsider))
    }
}

impl Group {
    /// Lab deals at least 16 dots. Keep the eight nearest and one spare;
    /// scanning in arrival order resolves exact ties, including coincidences.
    pub fn nearest(points: &[f32], center: usize) -> Nearest {
        let origin = at(points, center);
        let mut best = [(f64::INFINITY, 0); K + 1];
        let mut count_here = 0;
        let mut first = center;
        let mut next = None;
        for (i, dot) in points.chunks_exact(STRIDE).enumerate() {
            let point = xyz(dot);
            let d = distance2(origin, point);
            if point == origin {
                count_here += 1;
                first = first.min(i);
                if i > center && next.is_none() {
                    next = Some(i);
                }
            }
            if i != center && d < best[K].0 {
                let slot = best.partition_point(|&(distance, _)| distance <= d);
                best.copy_within(slot..K, slot + 1);
                best[slot] = (d, i);
            }
        }
        Nearest {
            group: Self {
                center,
                others: std::array::from_fn(|i| best[i].1),
                lengths: Some(std::array::from_fn(|i| best[i].0.sqrt() as f32)),
            },
            ninth: best[K].1,
            count_here,
            next_here: next.unwrap_or(first),
        }
    }

    /// Start with gold nearest. Find the least scale that touches a
    /// bisector, or None if the whole family stays strictly inside.
    pub fn first_tie(&self, points: &[f32], motion: Motion) -> Option<Tie> {
        let start = at(points, self.center);
        let gold = self.others.map(|i| {
            let a = at(points, i);
            (i, a, distance2(start, a))
        });
        let reach = gold.iter().map(|g| g.2).fold(0., f64::max).sqrt();
        // A loop of radius r reaches 2r from the pin. Both ranges can change.
        let closing = if matches!(motion, Motion::LoopXY) {
            4.
        } else {
            2.
        };
        let mut first = None;
        let mut limit = f64::INFINITY;
        for (j, dot) in points.chunks_exact(STRIDE).enumerate() {
            let b = xyz(dot);
            let far = distance2(start, b);
            if far > (reach + closing * limit).powi(2)
                || j == self.center
                || self.others.contains(&j)
            {
                continue;
            }
            for (i, a, near) in gold {
                let gap = far - near;
                if gap == 0. {
                    return Some(Tie {
                        gold: i,
                        outsider: j,
                        distance: 0.,
                        shift: [0.; 3],
                    });
                }
                let normal = std::array::from_fn(|k| f64::from(b[k]) - f64::from(a[k]));
                let [x, y, z] = normal;
                // Maximise normal · shift at unit scale. Normalise only
                // when this pair actually improves the limit.
                let (support, vector, divisor) = match motion {
                    Motion::Shortest => {
                        let length = (x * x + y * y + z * z).sqrt();
                        (length, normal, length)
                    }
                    Motion::Ray(u) => (u[0] * x + u[1] * y + u[2] * z, u, 1.),
                    Motion::LoopXY => {
                        let r = x.hypot(y);
                        // x+r loses precision for nearly westward normals.
                        let s = if x < 0. { y * y / (r - x) } else { x + r };
                        (s, [s, y, 0.], r)
                    }
                };
                if support > 0. && gap < 2. * support * limit {
                    limit = gap / (2. * support);
                    first = Some(Tie {
                        gold: i,
                        outsider: j,
                        distance: limit,
                        shift: vector.map(|x| x / divisor * limit),
                    });
                }
            }
        }
        first
    }

    /// Compare the same eight chords, even if their distance ranks cross.
    pub fn measure(&self, points: &[f32]) -> (f64, Option<[f32; K]>) {
        let p = at(points, self.center);
        let now = self.others.map(|i| distance2(p, at(points, i)).sqrt());
        let reach = now.into_iter().fold(0., f64::max);
        let changes = self
            .lengths
            .map(|old| std::array::from_fn(|i| now[i] as f32 - old[i]));
        (reach, changes)
    }

    /// Distance to the last neighbor when the group was chosen.
    pub fn initial_reach(&self) -> Option<f32> {
        self.lengths.map(|r| r[K - 1])
    }

    pub fn encode(&self) -> String {
        let mut text = self.center.to_string();
        for i in self.others {
            let _ = write!(text, ".{i}");
        }
        if let Some(lengths) = &self.lengths {
            for r in lengths {
                let _ = write!(text, "~{r}");
            }
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_one_observer_can_change_rank_before_membership() {
        // The pin is not a candidate. Arrival breaks ties among the other 15.
        let mut points = [0.; 16 * STRIDE];
        let sites = [
            1., 2., 3., 4., 5., 6., 7., 8., 12., -13., 20., 21., 22., 23., 24.,
        ];
        for (i, x) in sites.into_iter().enumerate() {
            points[(i + 1) * STRIDE] = x;
        }
        let held = Group::nearest(&points, 0).group;
        let right = Motion::Ray([1., 0., 0.]);
        let up = Motion::Ray([0., 1., 0.]);
        assert_eq!(held.first_tie(&points, right).unwrap().distance, 6.5);
        let nearest = held.first_tie(&points, Motion::Shortest).unwrap();
        assert_eq!((nearest.outsider, nearest.distance), (10, 2.5));

        // V* keeps the first ten from the origin. At the new pin, check
        // their updated order and the cost of excluding unseen points.
        for y in [0., 6.] {
            points[..2].copy_from_slice(&[1.75, y]);
            let now = Group::nearest(&points, 0).group;
            assert_eq!(now.others, [2, 1, 3, 4, 5, 6, 7, 8]);
            let range = |i| distance2(at(&points, 0), at(&points, i)).sqrt();
            let order = [2, 1, 3, 4, 5, 6, 7, 8, 9, 10];
            assert!(order.windows(2).all(|p| range(p[0]) < range(p[1])));
            assert_eq!(1.75_f64.hypot(y.into()) + range(8) <= 13., y == 0.);
            assert!(held.first_tie(&points, up).is_none());
            assert_eq!(held.first_tie(&points, right).unwrap().distance, 4.75);
        }
        points[0] = 6.5;
        assert!(Group::nearest(&points, 0).group.others.contains(&1));
        assert_eq!(held.first_tie(&points, right).unwrap().distance, 0.);
        points[0] = 6.75;
        assert!(!Group::nearest(&points, 0).group.others.contains(&1));

        points[..2].fill(0.);
        points[9 * STRIDE] = 8.;
        assert_eq!(Group::nearest(&points, 0).group.others, held.others);
        assert_eq!(held.first_tie(&points, up).unwrap().distance, 0.);

        // A site harmless in the entire planar strip can bound motion in Z.
        points[9 * STRIDE] = 12.;
        points[11 * STRIDE..][..3].copy_from_slice(&[0., 0., 20.]);
        let z = Motion::Ray([0., 0., 1.]);
        let hit = held.first_tie(&points, z).unwrap();
        assert_eq!((hit.gold, hit.outsider, hit.distance), (8, 11, 8.4));
    }

    #[test]
    fn opening_a_ring_keeps_the_old_group_not_the_new_ranking() {
        let mut points = Vec::new();
        for i in 0..32 {
            let (y, x) = (i as f32 * std::f32::consts::TAU / 32.).sin_cos();
            points.extend([x, y, 0., 0., 0., 0.]);
        }
        let held = Group::nearest(&points, 0).group;
        assert!(held.others.contains(&31));
        let text = held.encode();
        for (i, p) in points.chunks_exact_mut(STRIDE).enumerate() {
            p[2] = (i % 2) as f32 * 2.;
        }
        let now = Group::nearest(&points, 0).group;
        let mut expected = (1..32).collect::<Vec<_>>();
        expected.sort_by(|&a, &b| {
            let norm = |i| {
                let [x, y, z] = at(&points, i).map(f64::from);
                (x - 1.).hypot(y).hypot(z)
            };
            norm(a).total_cmp(&norm(b))
        });
        assert_eq!(now.others, expected[..K]);
        assert!(now.initial_reach().unwrap() < 2. && held.measure(&points).0 > 2.);
        assert_eq!(Group::decode(&text, 32), Some(held));
        assert_eq!(Group::decode(&text, 31), None);
        assert_eq!(Group::decode("1.1.3.4.5.6.7.8.9", 32), None);
    }

    #[test]
    fn the_ninth_distance_can_close_the_gap_without_changing_the_eight() {
        let mut points = [0.; 16 * STRIDE];
        for i in 1..16 {
            points[i * STRIDE] = i as f32;
        }
        let held = Group::nearest(&points, 0).group;
        for (x, y) in [(9., 0.), (8., 0.001), (8., 0.), (7., 0.), (0., 0.)] {
            points[9 * STRIDE..9 * STRIDE + 2].copy_from_slice(&[x, y]);
            let now = Group::nearest(&points, 0);
            let outside = now.outside(&points, &held);
            let reach = held.measure(&points).0;
            assert_eq!(now.group.others == held.others, x >= 8.);
            assert!((outside - f64::from(x).hypot(f64::from(y))).abs() < 1e-14);
            assert_eq!(reach < outside, x > 8. || y > 0.);
            if y > 0. {
                assert_eq!(reach as f32, outside as f32);
            }
        }
    }

    #[test]
    fn isolation_uses_the_closed_radius_from_the_pin_not_the_diameter() {
        let xs = [0., -1., 1., -2., 2., -3., 3., -4., 4., 5.];
        let mut points = [0.; 10 * STRIDE];
        for (p, x) in points.chunks_exact_mut(STRIDE).zip(xs) {
            p[0] = x;
        }
        let nearest = Group::nearest(&points, 0);
        let gold = nearest.group;
        let g = gold.measure(&points).0;
        let o = nearest.outside(&points, &gold);
        assert_eq!((g, o), (4., 5.));
        for (radius, isolates) in [(3.99, false), (4., true), (4.99, true), (5., false)] {
            let includes = |i| f64::from(xs[i]).abs() <= radius;
            assert_eq!(
                gold.others.into_iter().all(includes) && !includes(9),
                isolates
            );
            assert_eq!(g <= radius && radius < o, isolates);
        }
        points[9 * STRIDE] = 4.;
        let tied = Group::nearest(&points, 0);
        assert_eq!(tied.group, gold);
        assert_eq!(tied.outside(&points, &gold), g);
    }

    #[test]
    fn unchanged_neighbors_and_reach_can_hide_both_stretch_and_contraction() {
        let mut points = [0.; 16 * STRIDE];
        for (i, p) in points.chunks_exact_mut(STRIDE).enumerate() {
            p[0] = i.saturating_sub(1) as f32;
        }
        let pin = Group::nearest(&points, 0).group;
        let link = pin.encode();
        // A quarter turn and translation change the frame, not the chords.
        for p in points.chunks_exact_mut(STRIDE) {
            (p[0], p[1]) = (4., p[0] - 3.);
        }
        assert_eq!(pin.measure(&points), (7., Some([0.; K])));
        // Swap a coincident dot and a more distant one. Even the full
        // sorted list of distances would miss this change of identity.
        points.swap(STRIDE + 1, 3 * STRIDE + 1);
        let replay = Group::decode(&link, 16).unwrap();
        let (reach, changes) = replay.measure(&points);
        assert_eq!(reach, 7.);
        assert_eq!(changes, Some([2., 0., -2., 0., 0., 0., 0., 0.]));
        let repinned = Group::nearest(&points, 0).group;
        assert!(pin.others.iter().all(|i| repinned.others.contains(i)));
        assert_eq!(repinned.measure(&points), (7., Some([0.; K])));

        let ids = "0.1.2.3.4.5.6.7.8";
        let old = Group::decode(ids, 16).unwrap();
        assert_eq!(old.measure(&points), (7., None));
        assert_eq!(old.encode(), ids);
        for bad in [
            "~1",
            "~0~1~2~3~4~5~6~NaN",
            "~-1~1~2~3~4~5~6~7",
            "~0~1~2~3~4~5~6~7~8",
        ] {
            assert_eq!(Group::decode(&format!("{ids}{bad}"), 16), None);
        }
    }

    #[test]
    fn pick_uses_visible_depth_but_the_cohort_uses_uncut_world_space() {
        let mut points = [0.; 16 * STRIDE];
        points[2] = -0.5;
        points[STRIDE] = 0.01;
        points[STRIDE + 2] = -0.75;
        let mut view = Screen {
            matrix: &std::array::from_fn(|i| f32::from(i % 5 == 0)),
            size: [200., 100.],
            knife: None,
        };
        assert_eq!(view.pick(&points, [100., 50.], 2.), Some(1));
        view.knife = Some(Knife::Plane { axis: 0, at: 0. });
        assert_eq!(view.pick(&points, [100., 50.], 2.), Some(0));
        assert_eq!(view.pick(&points, [130., 50.], 2.), None);
        let front = Group::nearest(&points, 0);
        assert_eq!(front.group.others, [1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(front.count_here, 1);

        // Same pixel, distinct depths, even where squaring in f32 loses the gap.
        points[3 * STRIDE + 2] = f32::MIN_POSITIVE;
        let tied = Group::nearest(&points, 2);
        assert_eq!((tied.count_here, tied.next_here), (13, 4));
        assert_eq!(Group::nearest(&points, 15).next_here, 2);
    }
}

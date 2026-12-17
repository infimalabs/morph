//! Two concentric apertures on the Lab's radius-two Cantor shells.

use super::{STRIDE, Scene};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Detector {
    plane: [usize; 2],
    width: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// Centres between the two spheres, before projection.
    pub radial: usize,
    /// Projected centres strictly outside the smaller opening.
    pub wide: usize,
    /// Projected centres strictly outside the larger opening.
    pub narrow: usize,
}

impl Counts {
    pub fn projected(self) -> usize {
        self.wide - self.narrow
    }

    pub fn ratio(self) -> Option<f64> {
        (self.narrow != 0).then(|| self.wide as f64 / self.narrow as f64)
    }
}

impl Detector {
    pub const WIDTHS: core::ops::RangeInclusive<f64> = 1. / 65_536.0..=0.5;

    /// Look along a fixed scene axis. Width is a fraction of the outer radius.
    pub fn new(axis: &str, width: f64) -> Option<Self> {
        let plane = match axis {
            "across" => [1, 2],
            "up" => [0, 2],
            "depth" => [0, 1],
            _ => return None,
        };
        Self::WIDTHS
            .contains(&width)
            .then_some(Self { plane, width })
    }

    pub fn radii(self) -> [f64; 2] {
        [2. - 3. * self.width, 2. - 2. * self.width]
    }

    /// A uniform disk puts t(2−t) of its area in a rim of relative width t.
    pub fn disk_ratio(self) -> f64 {
        1.5 * (2. - 1.5 * self.width) / (2. - self.width)
    }

    /// Read both bands on the very same uncut, binary32 vertex positions.
    /// Subtracting two strict outside counts includes only the outer boundary.
    pub fn measure(self, scene: &Scene) -> Counts {
        self.scan(scene.points.chunks_exact(STRIDE), |_, _, _| {})
    }

    fn scan<D: AsRef<[f32]>>(
        self,
        dots: impl Iterator<Item = D>,
        mut mark: impl FnMut(D, bool, bool),
    ) -> Counts {
        let [inner, outer] = self.radii().map(|r| r * r);
        let [a, b] = self.plane;
        let mut counts = Counts::default();
        for dot in dots {
            let xyz = dot.as_ref();
            let squares = [xyz[0], xyz[1], xyz[2]].map(|v| f64::from(v).powi(2));
            let radius = squares[0] + squares[1] + squares[2];
            let shadow = squares[a] + squares[b];
            let radial = inner < radius && radius <= outer;
            counts.radial += usize::from(radial);
            counts.wide += usize::from(inner < shadow);
            counts.narrow += usize::from(outer < shadow);
            mark(dot, radial, inner < shadow && shadow <= outer);
        }
        counts
    }
}

/// One measured centre and its orthogonal landing, never added to the cloud.
#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Hit {
    pub index: usize,
    pub point: [f32; 3],
    pub foot: [f32; 3],
    pub depth: f32,
}

#[cfg(any(target_arch = "wasm32", test))]
impl Hit {
    fn new(index: usize, dot: &[f32], axis: usize) -> Self {
        let point = [dot[0], dot[1], dot[2]];
        let mut foot = point;
        foot[axis] = 0.;
        Self {
            index,
            point,
            foot,
            depth: point[axis],
        }
    }

    /// Follow the spherical band from the landing toward the source ray.
    /// Normalizing the chord sweeps the shorter arc; the foot is never
    /// the origin because even the widest opening has positive radius.
    pub fn band(self, radii: [f64; 2]) -> [[f32; 3]; 34] {
        std::array::from_fn(|i| {
            let step = i.min(33 - i) as f32 / 16.;
            let p = [0, 1, 2].map(|j| self.foot[j] + step * (self.point[j] - self.foot[j]));
            let scale = radii[i / 17] as f32 / p[0].hypot(p[1]).hypot(p[2]);
            p.map(|x| x * scale)
        })
    }
}

#[cfg(any(target_arch = "wasm32", test))]
impl Detector {
    /// For picking or stepping without repainting or storing a list of hits.
    pub(crate) fn hits(self, scene: &Scene) -> impl DoubleEndedIterator<Item = Hit> + '_ {
        let [inner, outer] = self.radii().map(|r| r * r);
        let [a, b] = self.plane;
        scene
            .points
            .chunks_exact(STRIDE)
            .enumerate()
            .filter_map(move |(index, dot)| {
                let shadow = f64::from(dot[a]).powi(2) + f64::from(dot[b]).powi(2);
                (inner < shadow && shadow <= outer).then(|| Hit::new(index, dot, 3 - a - b))
            })
    }

    /// Repaint a shell placement without moving or filtering any centres.
    pub(crate) fn draw(self, scene: &mut Scene, focus: Option<usize>) -> (Counts, Option<Hit>) {
        let [a, b] = self.plane;
        scene.lines.clear();
        scene.strips.clear();
        for r in self.radii() {
            let start = scene.lines.len() / STRIDE;
            for i in 0..=256 {
                let (sin, cos) = (core::f64::consts::TAU * (i % 256) as f64 / 256.).sin_cos();
                let mut xyz = [0.; 3];
                xyz[a] = (r * cos) as f32;
                xyz[b] = (r * sin) as f32;
                scene.lines.extend(xyz);
                scene.lines.extend([1., 0.76, 0.34]);
            }
            scene.strips.push(start..scene.lines.len() / STRIDE);
        }
        scene.sizes.clear();
        scene.sizes.reserve(scene.points.len() / STRIDE);
        let mut hit: Option<Hit> = None;
        let counts = self.scan(
            scene.points.chunks_exact_mut(STRIDE),
            |dot, radial, projected| {
                if projected {
                    let next = Hit::new(scene.sizes.len(), dot, 3 - a - b);
                    // Keep the selected material point while it still lands
                    // in the band. Otherwise open on the clearest depth.
                    if hit.is_none_or(|old| {
                        focus == Some(next.index)
                            || (focus != Some(old.index) && next.depth.abs() > old.depth.abs())
                    }) {
                        hit = Some(next);
                    }
                }
                let (color, size) = match (radial, projected) {
                    (false, false) => ([0.27, 0.35, 0.44], 0.42),
                    (true, false) => ([0.25, 0.88, 0.96], 1.1),
                    (false, true) => ([1., 0.68, 0.12], 1.1),
                    (true, true) => ([1., 1., 1.], 1.3),
                };
                dot[3..].copy_from_slice(&color);
                scene.sizes.push(size);
            },
        );
        (counts, hit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::link;

    #[test]
    fn both_bands_exclude_the_inner_edge_and_keep_the_outer_edge() {
        let mut scene = Scene::default();
        for x in [29. / 16., 15. / 8., 2.] {
            scene.points.extend([x, 0., 0., 0., 0., 0.]);
        }
        let detector = Detector::new("depth", 1. / 16.).unwrap();
        let counts = detector.measure(&scene);
        assert_eq!((counts.radial, counts.wide, counts.narrow), (1, 2, 1));
        assert_eq!(counts.ratio(), Some(2.));
        assert_eq!(detector.disk_ratio(), 183. / 124.);
        let along = Detector::new("across", 1. / 16.).unwrap().measure(&scene);
        assert_eq!(
            (along.radial, along.projected(), along.ratio()),
            (1, 0, None)
        );
    }

    #[test]
    fn a_gap_in_radius_can_be_lit_in_projection() {
        let mut scene = Scene::default();
        for (source, dots) in [("crystal", 1024), ("plastic", 257)] {
            for (axis, omit) in [("across", 0), ("up", 1), ("depth", 2)] {
                for width in [0.0625, 0.125, 0.3] {
                    let address = format!(
                        "to=cantor&source={source}&dots={dots}&detector={axis}&rim={width}"
                    );
                    let (params, detector, _) = link::lab(&address).unwrap();
                    scene.build(&params).unwrap();
                    let counts = detector.unwrap().measure(&scene);
                    let outside = |r: f64| (1. - r / 2.) < width;
                    let between = |r: f64| !outside(r) && (1. - r / 2.) < 1.5 * width;
                    let (mut radial, mut projected, mut narrow) = (0, 0, 0);
                    for dot in scene.points.chunks_exact(STRIDE) {
                        let mut p = [dot[0], dot[1], dot[2]].map(f64::from);
                        let distance = |[x, y, z]: [f64; 3]| x.hypot(y).hypot(z);
                        radial += usize::from(between(distance(p)));
                        p[omit] = 0.;
                        let r = distance(p);
                        projected += usize::from(between(r));
                        narrow += usize::from(outside(r));
                    }
                    assert_eq!(counts.radial, radial, "{address}");
                    assert_eq!(counts.projected(), projected, "{address}");
                    assert_eq!(counts.narrow, narrow, "{address}");
                    let detector = detector.unwrap();
                    let (painted, focus) = detector.draw(&mut scene, None);
                    assert_eq!(painted, counts);
                    let hits: Vec<_> = detector.hits(&scene).collect();
                    assert_eq!(hits.len(), projected);
                    for hit in &hits {
                        let [x, y, z] = hit.foot;
                        let r = f64::from(x).hypot(f64::from(y)).hypot(f64::from(z));
                        assert!(between(r));
                        assert_eq!(hit.foot[omit], 0.);
                        let mut point = hit.foot;
                        point[omit] = hit.depth;
                        assert_eq!(point, hit.point);
                        let start = hit.index * STRIDE;
                        assert_eq!(&scene.points[start..start + 3], &point);
                        assert!(hit.depth.abs() <= focus.unwrap().depth.abs());
                    }
                    if let Some(&last) = hits.last() {
                        assert_eq!(
                            detector.draw(&mut scene, Some(last.index)),
                            (counts, Some(last))
                        );
                        let arc = last.band(detector.radii());
                        for (i, [x, y, z]) in arc.into_iter().enumerate() {
                            let r = detector.radii()[i / 17];
                            assert!((f64::from(x.hypot(y).hypot(z)) - r).abs() < 5e-7);
                        }
                    }
                    for (strip, r) in scene.strips.iter().zip(detector.radii()) {
                        for i in strip.clone() {
                            let point = &scene.lines[i * STRIDE..];
                            assert_eq!(point[omit], 0.);
                            let norm = point[0].hypot(point[1]).hypot(point[2]);
                            assert!((f64::from(norm) - r).abs() < 3e-7);
                        }
                    }
                    if source == "crystal" && width == 0.0625 {
                        assert_eq!(radial, 0);
                        assert!(projected > 0 && narrow > 0);
                    }
                }
            }
        }
    }

    #[test]
    fn visibility_cannot_replace_a_detector_hit() {
        // Inverse-distance GHPR with eye (0, 0, 3), including the eye as zero.
        let invert = |[x, y, z]: [f64; 3]| {
            let z = z - 3.;
            let d2 = x * x + y * y + z * z;
            [x / d2, y / d2, z / d2]
        };
        let top = invert([0., 0., 1.]);
        let bottom = invert([0., 0., -1.]);
        let rim = [[1., 0., 0.], [-1., 0., 0.], [0., 1., 0.], [0., -1., 0.]].map(invert);
        assert_eq!(top, [0., 0., -0.5]);
        assert_eq!(bottom, [0., 0., -0.25]);
        for [x, y, z] in rim {
            assert_eq!(z, -0.3);
            assert_eq!(x.abs() + y.abs(), 0.1);
            assert!(top[2] < z && z < bottom[2] && bottom[2] < 0.);
        }

        let (params, detector, _) =
            link::lab("to=cantor&source=crystal&dots=1024&detector=depth&rim=0.0625").unwrap();
        let detector = detector.unwrap();
        let mut scene = Scene::default();
        scene.build(&params).unwrap();
        let counts = detector.measure(&scene);
        assert_eq!((counts.radial, counts.projected()), (0, 18));
        let hit = detector.hits(&scene).find(|h| h.index == 1007).unwrap();
        assert!(hit.depth < 0.);

        // Strictly positive barycentric coordinates exclude this landing
        // from the hull boundary even before adding the remaining samples.
        let p = invert(hit.point.map(f64::from));
        let [a, b, c] = [674, 629, 740].map(|i| {
            let dot = &scene.points[i * STRIDE..];
            invert([dot[0], dot[1], dot[2]].map(f64::from))
        });
        let det = |[x, y, z]: [f64; 3], [u, v, w]: [f64; 3], [r, s, t]: [f64; 3]| {
            x * (v * t - w * s) + y * (w * r - u * t) + z * (u * s - v * r)
        };
        let volume = det(a, b, c);
        let weights = [det(p, b, c), det(a, p, c), det(a, b, p)].map(|d| d / volume);
        assert!(weights.iter().all(|&w| w > 0.1));
        assert!(1. - weights.iter().sum::<f64>() > 0.1);
    }

    #[test]
    fn profile_holds_the_landing_while_the_source_rises_to_true_depth() {
        use crate::camera::{Orbit, Pose, project};
        let mut scene = Scene::default();
        let (params, _, _) = link::lab("to=cantor&dots=1024").unwrap();
        scene.build(&params).unwrap();
        for (axis, pose) in [
            ("across", Pose::Side),
            ("up", Pose::Top),
            ("depth", Pose::Front),
        ] {
            let detector = Detector::new(axis, 1. / 16.).unwrap();
            let (_, Some(hit)) = detector.draw(&mut scene, None) else {
                panic!("unlit projection");
            };
            let mut eye = Orbit::within(
                [-2., -2., -2., 2., 2., 2.],
                [800., 600.],
                [200., 0., 600., 600.],
                pose,
                true,
            );
            let xy = |eye: Orbit, p| {
                let [x, y] = project(&eye.matrix(4. / 3.), p).unwrap();
                [400. * x, 300. * y]
            };
            let foot = xy(eye, hit.foot);
            let delta = |[x, y]: [f32; 2]| (x - foot[0]).hypot(y - foot[1]);
            assert!(delta(xy(eye, hit.point)) < 0.001);
            eye.profile(hit.foot);
            assert!(delta(xy(eye, hit.foot)) < 0.001);
            let depth = delta(xy(eye, hit.point)) * eye.units_per_pixel(600.);
            assert!((depth - hit.depth.abs()).abs() < 1e-5);

            scene.points.truncate(STRIDE);
            let narrow = Detector::new(axis, *Detector::WIDTHS.start()).unwrap();
            assert_eq!(narrow.draw(&mut scene, Some(hit.index)).1, None);
            scene.build(&params).unwrap();
        }
    }
}

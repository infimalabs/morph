//! An orbit camera: it looks at a target from an orientation and a distance,
//! through a perspective or an orthographic lens. Pure arithmetic, so host
//! tests cover what the page projects.

/// Half the vertical field of view, as its tangent (20 degrees in all). A
/// narrow lens keeps a head-on view close to the flat picture it reassembles;
/// the orthographic lens matches its scale on the plane through the target.
const HALF_FOV: f32 = 0.176_326_98;
/// Fraction of the canvas a fitted face fills.
const FILL: f32 = 0.94;
/// Radians per pixel of drag.
const TURN: f32 = 0.008;

/// A rotation as a unit quaternion `[w, x, y, z]`.
type Quat = [f32; 4];

/// Fixed poses a chart is read from: one looking along each axis from
/// either end, and the isometric corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    /// Looking down `-z`: x right, y up.
    Front,
    /// Looking down `-y` from above: x right, `-z` up.
    Top,
    /// Looking down `-x` from the right: `-z` right, y up.
    Side,
    /// Looking down `+z` from behind: `-x` right, y up.
    Back,
    /// Looking down `+y` from below: x right, z up.
    Bottom,
    /// Looking down `+x` from the left: z right, y up.
    Left,
    /// The isometric corner: every axis foreshortened alike.
    Iso,
}

impl Pose {
    /// Every pose, the eye on `+x`, `-x`, `+y`, `-y`, `+z` and `-z` first.
    pub const ALL: [Self; 7] = [
        Self::Side,
        Self::Left,
        Self::Top,
        Self::Bottom,
        Self::Front,
        Self::Back,
        Self::Iso,
    ];

    /// The pose named by a control value.
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|pose| pose.name() == name)
    }

    /// The control value [`Pose::parse`] reads back.
    pub fn name(self) -> &'static str {
        match self {
            Self::Front => "front",
            Self::Top => "top",
            Self::Side => "side",
            Self::Back => "back",
            Self::Bottom => "bottom",
            Self::Left => "left",
            Self::Iso => "iso",
        }
    }

    /// The pose from the other end of the same axis; Iso is its own.
    pub fn opposite(self) -> Self {
        match Self::ALL.iter().position(|&pose| pose == self) {
            Some(i) if i < 6 => Self::ALL[i ^ 1],
            _ => self,
        }
    }

    fn orientation(self) -> Quat {
        use core::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
        let x = [1.0, 0.0, 0.0];
        let y = [0.0, 1.0, 0.0];
        match self {
            Self::Front => IDENTITY,
            Self::Top => axis_angle(x, -FRAC_PI_2),
            Self::Side => axis_angle(y, FRAC_PI_2),
            Self::Back => axis_angle(y, PI),
            Self::Bottom => axis_angle(x, FRAC_PI_2),
            Self::Left => axis_angle(y, -FRAC_PI_2),
            // Pitch down by atan(1/sqrt 2) after a quarter-right yaw, so the
            // eye sits on the (1, 1, 1) diagonal.
            Self::Iso => mul(
                axis_angle(y, FRAC_PI_4),
                axis_angle(x, -(0.5_f32.sqrt()).atan()),
            ),
        }
    }
}

const IDENTITY: Quat = [1.0, 0.0, 0.0, 0.0];

/// Where the eye sits, as seen from its target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Orbit {
    pub target: [f32; 3],
    /// Camera-to-world rotation.
    orientation: Quat,
    pub distance: f32,
    /// Half-diagonal of the fitted box; bounds the depth range and dolly.
    radius: f32,
    /// Parallel projection: equal lengths read equal anywhere in depth.
    pub orthographic: bool,
}

impl Orbit {
    /// Look at the box `[x0, y0, z0, x1, y1, z1]` from `pose`, its silhouette
    /// filling the canvas of width-over-height `aspect`.
    pub fn fit(bounds: [f32; 6], aspect: f32, pose: Pose, orthographic: bool) -> Self {
        let frame = [0.0, 0.0, aspect, 1.0];
        Self::within(bounds, [aspect, 1.0], frame, pose, orthographic)
    }

    /// Look at the box from `pose`, its silhouette filling the `frame`
    /// `[left, top, width, height]` of a `canvas` `[width, height]`, both
    /// in one unit and the frame measured from the canvas's top left.
    pub fn within(
        bounds: [f32; 6],
        canvas: [f32; 2],
        frame: [f32; 4],
        pose: Pose,
        orthographic: bool,
    ) -> Self {
        let [x0, y0, z0, x1, y1, z1] = bounds;
        let center = [(x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0];
        let half = [(x1 - x0) / 2.0, (y1 - y0) / 2.0, (z1 - z0) / 2.0];
        let mut orbit = Self {
            target: center,
            orientation: pose.orientation(),
            distance: 1.0,
            radius: half.iter().map(|h| h * h).sum::<f32>().sqrt().max(1e-6),
            orthographic,
        };
        let [right, up, forward] = orbit.basis();
        let [w, h] = canvas;
        let [left, top, width, height] = frame;
        let (width, height) = (width.max(f32::MIN_POSITIVE), height.max(f32::MIN_POSITIVE));
        // Half-extent of the box along each camera axis.
        let extent = |axis: [f32; 3]| (0..3).map(|i| (axis[i] * half[i]).abs()).sum::<f32>();
        // The lens spans the canvas's height, so the frame's sides count
        // as their shares of it.
        let across = (extent(right) / width).max(extent(up) / height) * h / HALF_FOV;
        // Through the perspective lens the nearest face is the widest, so
        // the eye backs off by the box's depth; the orthographic lens shows
        // every depth at the target plane's scale.
        let depth = if orthographic { 0.0 } else { extent(forward) };
        orbit.distance = (across / FILL + depth).max(1e-6);
        // The box's middle goes from the canvas's middle to the frame's.
        orbit.pan(
            left + width / 2.0 - w / 2.0,
            top + height / 2.0 - h / 2.0,
            h,
        );
        orbit
    }

    /// Camera right, up and forward unit vectors.
    fn basis(&self) -> [[f32; 3]; 3] {
        let q = self.orientation;
        [
            rotate(q, [1.0, 0.0, 0.0]),
            rotate(q, [0.0, 1.0, 0.0]),
            rotate(q, [0.0, 0.0, -1.0]),
        ]
    }

    fn eye(&self) -> [f32; 3] {
        let forward = self.basis()[2];
        [0, 1, 2].map(|i| self.target[i] - forward[i] * self.distance)
    }

    /// Unit vector from the eye toward the target.
    pub fn forward(&self) -> [f32; 3] {
        self.basis()[2]
    }

    /// A world direction as the camera sees it: right, up, and toward the eye.
    pub fn facing(&self, v: [f32; 3]) -> [f32; 3] {
        let [right, up, forward] = self.basis();
        [dot(v, right), dot(v, up), -dot(v, forward)]
    }

    /// A world direction of unit reach as this lens draws it when that reach
    /// fills the lens's half-height: right, up, and the scale at its depth.
    /// The orthographic lens draws every depth at scale one.
    pub fn glance(&self, v: [f32; 3]) -> [f32; 3] {
        let [x, y, z] = self.facing(v);
        let scale = if self.orthographic {
            1.0
        } else {
            1.0 / (1.0 - z * HALF_FOV)
        };
        [x * scale, y * scale, scale]
    }

    /// Projection times view, column-major for `uniformMatrix4fv`.
    pub fn matrix(&self, aspect: f32) -> [f32; 16] {
        let [right, up, forward] = self.basis();
        let eye = self.eye();
        // Rows of the view matrix: right, up, back, each with its offset.
        let row =
            |v: [f32; 3], sign: f32| [sign * v[0], sign * v[1], sign * v[2], -sign * dot(v, eye)];
        let (r, u, back) = (row(right, 1.0), row(up, 1.0), row(forward, -1.0));
        let rows = if self.orthographic {
            let half = self.distance * HALF_FOV;
            let (near, far) = (
                self.distance - 4.0 * self.radius,
                self.distance + 4.0 * self.radius,
            );
            // Depth d = -back·p runs linearly from near to far onto [-1, 1].
            let scale = -2.0 / (far - near);
            let shift = -(far + near) / (far - near);
            [
                r.map(|x| x / (half * aspect.max(f32::MIN_POSITIVE))),
                u.map(|x| x / half),
                [0, 1, 2, 3].map(|i| scale * back[i] + if i == 3 { shift } else { 0.0 }),
                [0.0, 0.0, 0.0, 1.0],
            ]
        } else {
            let near = self.distance * 0.01;
            let far = self.distance + 4.0 * self.radius;
            let (a, b) = ((far + near) / (near - far), 2.0 * far * near / (near - far));
            [
                r.map(|x| x / (HALF_FOV * aspect.max(f32::MIN_POSITIVE))),
                u.map(|x| x / HALF_FOV),
                [0, 1, 2, 3].map(|i| a * back[i] + if i == 3 { b } else { 0.0 }),
                back.map(|x| -x),
            ]
        };
        let mut columns = [0.0; 16];
        for (i, row) in rows.iter().enumerate() {
            for (j, &value) in row.iter().enumerate() {
                columns[j * 4 + i] = value;
            }
        }
        columns
    }

    /// Turn the eye around the target by a drag of `dx`, `dy` pixels: across
    /// about the world's vertical, up and down about the camera's right.
    pub fn rotate(&mut self, dx: f32, dy: f32) {
        let right = self.basis()[0];
        let across = axis_angle([0.0, 1.0, 0.0], -dx * TURN);
        let tilt = axis_angle(right, -dy * TURN);
        self.orientation = normalize(mul(tilt, mul(across, self.orientation)));
    }

    /// Turn about a world line through the origin. Rotate the off-centre
    /// framing too, so the whole line stays fixed on screen.
    #[cfg(any(target_arch = "wasm32", test))]
    pub(crate) fn profile(&mut self, axis: [f32; 3]) {
        let turn = axis_angle(axis, core::f32::consts::FRAC_PI_2);
        self.orientation = normalize(mul(turn, self.orientation));
        self.target = rotate(turn, self.target);
    }

    /// World units per pixel on the plane through the target.
    pub fn units_per_pixel(&self, height: f32) -> f32 {
        Self::pixel_size(self.distance, height)
    }

    fn pixel_size(depth: f32, height: f32) -> f32 {
        2.0 * depth * HALF_FOV / height.max(1.0)
    }

    /// Drag a visible world point by `dx` pixels right and `dy` down, parallel
    /// to the screen. Orbit between drags to move along another plane.
    pub fn drag_point(&self, point: [f32; 3], dx: f32, dy: f32, height: f32) -> [f32; 3] {
        let [right, up, forward] = self.basis();
        let depth = if self.orthographic {
            self.distance
        } else {
            let offset = [0, 1, 2].map(|i| point[i] - self.target[i]);
            self.distance + dot(offset, forward)
        };
        let step = Self::pixel_size(depth, height);
        [0, 1, 2].map(|i| point[i] + (right[i] * dx - up[i] * dy) * step)
    }

    /// Slide the target so the content follows a drag of `dx`, `dy` pixels
    /// on a canvas `height` pixels tall.
    pub fn pan(&mut self, dx: f32, dy: f32, height: f32) {
        self.target = self.drag_point(self.target, -dx, -dy, height);
    }

    /// Move toward the target by `factor` (above one comes closer, or
    /// magnifies through the orthographic lens), keeping the target-plane
    /// point under clip position `cx`, `cy` in place.
    pub fn dolly(&mut self, cx: f32, cy: f32, factor: f32, aspect: f32) {
        let [right, up, _] = self.basis();
        let span = self.distance * HALF_FOV;
        let offset = [0, 1, 2].map(|i| right[i] * cx * span * aspect + up[i] * cy * span);
        let distance = (self.distance / factor).clamp(self.radius * 1e-4, self.radius * 100.0);
        let kept = 1.0 - distance / self.distance;
        for (target, offset) in self.target.iter_mut().zip(offset) {
            *target += offset * kept;
        }
        self.distance = distance;
    }
}

/// Clip-space x and y of a world point under `matrix`, if in front of the eye.
pub fn project(matrix: &[f32; 16], p: [f32; 3]) -> Option<[f32; 2]> {
    let at = |row: usize| {
        matrix[row] * p[0] + matrix[4 + row] * p[1] + matrix[8 + row] * p[2] + matrix[12 + row]
    };
    let w = at(3);
    (w > 0.0).then(|| [at(0) / w, at(1) / w])
}

fn axis_angle(axis: [f32; 3], angle: f32) -> Quat {
    let (s, c) = (angle / 2.0).sin_cos();
    let length = dot(axis, axis).sqrt().max(f32::MIN_POSITIVE);
    [
        c,
        s * axis[0] / length,
        s * axis[1] / length,
        s * axis[2] / length,
    ]
}

fn mul([aw, ax, ay, az]: Quat, [bw, bx, by, bz]: Quat) -> Quat {
    [
        aw * bw - ax * bx - ay * by - az * bz,
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
    ]
}

fn normalize(q: Quat) -> Quat {
    let length = q.iter().map(|x| x * x).sum::<f32>().sqrt();
    q.map(|x| x / length)
}

fn rotate(q: Quat, v: [f32; 3]) -> [f32; 3] {
    let [w, x, y, z] = mul(mul(q, [0.0, v[0], v[1], v[2]]), [q[0], -q[1], -q[2], -q[3]]);
    debug_assert!(w.abs() < 1e-3);
    [x, y, z]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip(orbit: &Orbit, aspect: f32, p: [f32; 3]) -> [f32; 2] {
        project(&orbit.matrix(aspect), p).expect("point behind the eye")
    }

    const BOX: [f32; 6] = [-1.0, -1.0, 0.0, 1.0, 1.0, 1.0];
    const CORNERS: [[f32; 3]; 8] = [
        [-1.0, -1.0, 0.0],
        [1.0, -1.0, 0.0],
        [-1.0, 1.0, 0.0],
        [1.0, 1.0, 0.0],
        [-1.0, -1.0, 1.0],
        [1.0, -1.0, 1.0],
        [-1.0, 1.0, 1.0],
        [1.0, 1.0, 1.0],
    ];

    #[test]
    fn every_pose_and_lens_fits_the_whole_box_inside_the_canvas() {
        for pose in Pose::ALL {
            for orthographic in [false, true] {
                for aspect in [0.5, 1.0, 2.0] {
                    let orbit = Orbit::fit(BOX, aspect, pose, orthographic);
                    for corner in CORNERS {
                        let [x, y] = clip(&orbit, aspect, corner);
                        assert!(x.abs() <= 1.0 && y.abs() <= 1.0, "{pose:?} {x} {y}");
                    }
                    let [x, y] = clip(&orbit, aspect, orbit.target);
                    assert!(x.abs() < 1e-5 && y.abs() < 1e-5);
                }
            }
        }
        // Head-on through the orthographic lens, the front and back faces
        // coincide and the tight axis fills FILL.
        let orbit = Orbit::fit(BOX, 1.0, Pose::Front, true);
        let (front, back) = (clip(&orbit, 1.0, CORNERS[7]), clip(&orbit, 1.0, CORNERS[3]));
        assert!((front[0] - back[0]).abs() < 1e-6 && (front[1] - FILL).abs() < 1e-3);
    }

    #[test]
    fn changing_lenses_preserves_a_calibrated_edge_but_not_raw_screen_fractions() {
        let mut orbit = Orbit::fit(BOX, 1., Pose::Front, true);
        let point = |t: f32| [2. * t - 1., 0., t];
        let samples = [0., 0.5, 1., 0.49];
        let parallel = samples.map(|t| clip(&orbit, 1., point(t))[0]);
        orbit.orthographic = false;
        let perspective = samples.map(|t| clip(&orbit, 1., point(t))[0]);
        for ((t, x), y) in samples.into_iter().zip(parallel).zip(perspective) {
            let depth = orbit.distance + 0.5 - t;
            assert!((x * orbit.distance / depth - y).abs() < 1e-6);
            assert!((y * depth / orbit.distance - x).abs() < 1e-6);
        }
        let [a, m, b, p] = perspective;
        let raw = (p - a) / (b - a);
        assert!((raw - 0.49).abs() > 0.01);
        let u = (p - a) * (b - m);
        let v = (b - p) * (m - a);
        assert!((u / (u + v) - 0.49).abs() < 1e-6);

        // Two marks on one sight line: the pixel alone cannot switch lenses.
        let eye = orbit.eye();
        let near = [0, 1, 2].map(|i| eye[i] + 0.95 * (point(1.)[i] - eye[i]));
        assert!((clip(&orbit, 1., near)[0] - b).abs() < 1e-6);
        orbit.orthographic = true;
        assert!((clip(&orbit, 1., near)[0] - parallel[2]).abs() > 0.01);
    }

    fn edge_fraction([a, mark, b]: [[f64; 2]; 3]) -> Option<f64> {
        let span = [b[0] - a[0], b[1] - a[1]];
        let axis = usize::from(span[1].abs() > span[0].abs());
        (span[axis] != 0.0).then(|| (mark[axis] - a[axis]) / span[axis])
    }

    fn other_depth(z_a: f64, q: f64) -> f64 {
        z_a * q / (1.0 - q)
    }

    fn recover_edge([a, mid, b]: [[f64; 2]; 3], z_a: f64) -> Option<[[f64; 3]; 2]> {
        let q = edge_fraction([a, mid, b])?;
        (0.0 < q && q < 1.0).then(|| {
            let [[u_a, v_a], [u_b, v_b]] = [a, b];
            let z_b = other_depth(z_a, q);
            [[u_a * z_a, v_a * z_a, z_a], [u_b * z_b, v_b * z_b, z_b]]
        })
    }

    // No lower endpoint means positive depths with infimum zero; no upper
    // endpoint means arbitrarily large depths. Neither is a measured depth.
    fn depth_bounds(z_a: f64, [lo, hi]: [f64; 2]) -> Option<[Option<f64>; 2]> {
        (lo <= hi && hi > 0.0 && lo < 1.0).then(|| {
            [
                (lo > 0.0).then(|| other_depth(z_a, lo)),
                (hi < 1.0).then(|| other_depth(z_a, hi)),
            ]
        })
    }

    fn front_fixture() -> Orbit {
        let mut orbit = Orbit::fit(BOX, 1.0, Pose::Front, false);
        (orbit.target, orbit.distance) = ([0.0; 3], 8.0);
        orbit
    }

    fn lerp(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
        core::array::from_fn(|i| a[i] + t * (b[i] - a[i]))
    }

    fn ray(orbit: &Orbit, aspect: f32, point: [f32; 3]) -> [f64; 2] {
        let [u, v] = clip(orbit, aspect, point);
        [f64::from(u * HALF_FOV * aspect), f64::from(v * HALF_FOV)]
    }

    #[test]
    fn changing_lenses_recovers_an_edge_from_one_depth() {
        let perspective = front_fixture();
        let parallel = Orbit {
            orthographic: true,
            ..perspective
        };
        let eye = perspective.eye();
        let aspect = 2.0;
        for [a, b] in [
            [[-0.25, 0.125, 6.0], [0.75, -0.25, 4.0]],
            [[0.0, 0.75, 3.0], [0.0, -0.25, 6.0]],
        ] {
            let doubled = |p| lerp(eye, p, 2.0);
            let marks = [a, lerp(a, b, 0.5), b];
            let rays = marks.map(|p| ray(&perspective, aspect, p));
            for (first, second) in rays.into_iter().flatten().zip(
                marks
                    .map(|p| ray(&perspective, aspect, doubled(p)))
                    .into_iter()
                    .flatten(),
            ) {
                assert!((first - second).abs() < 1e-7);
            }
            // The same perspective marks admit a physically longer edge.
            let screen_edge = |ends: [[f32; 3]; 2]| {
                let [start, end] = ends.map(|p| clip(&parallel, aspect, p));
                (end[0] - start[0]).hypot(end[1] - start[1])
            };
            assert!(screen_edge([doubled(a), doubled(b)]) > 1.5 * screen_edge([a, b]));

            let recovered = recover_edge(rays, f64::from(eye[2] - a[2])).unwrap();
            for ([x, y, depth], original) in recovered.into_iter().zip([a, b]) {
                assert!((depth - f64::from(eye[2] - original[2])).abs() < 2e-6);
                let span = f64::from(parallel.distance * HALF_FOV);
                let predicted = [x / (span * f64::from(aspect)), y / span];
                for (estimated, direct) in
                    predicted.into_iter().zip(clip(&parallel, aspect, original))
                {
                    assert!((estimated - f64::from(direct)).abs() < 2e-6);
                }
            }

            // Comparing a tag with the physical midpoint needs no depth.
            for (t, after) in [(0.25, false), (0.75, true)] {
                for gain in [1.0, 2.0] {
                    let tag = ray(&perspective, aspect, lerp(eye, lerp(a, b, t), gain));
                    let [start, mid, end] = rays;
                    assert_eq!(
                        edge_fraction([start, tag, end]).unwrap()
                            > edge_fraction([start, mid, end]).unwrap(),
                        after
                    );
                }
            }
        }
    }

    #[test]
    fn changing_lenses_respects_end_on_and_open_depth_bounds() {
        let perspective = front_fixture();
        let parallel = Orbit {
            orthographic: true,
            ..perspective
        };
        let a = [0.25, 0.0, 6.0];
        let end_on = [[0.5, 0.0, 4.0], [1.0, 0.0, 0.0]];
        for b in end_on {
            let rays = [a, lerp(a, b, 0.5), b].map(|p| ray(&perspective, 1.0, p));
            assert_eq!(rays[0], rays[2]);
            assert_eq!(recover_edge(rays, 2.0), None);
        }
        assert_ne!(
            clip(&parallel, 1.0, end_on[0]),
            clip(&parallel, 1.0, end_on[1])
        );

        // Keep B on a different ray. Directly project the two candidate
        // depths to check the receiver's inclusive finite endpoints.
        let band = [0.25, 0.75];
        let bounds = depth_bounds(2.0, band).unwrap();
        for (depth, q) in bounds.into_iter().zip(band) {
            let depth = depth.unwrap() as f32;
            let b = [-0.25 * depth, depth * 0.125, 8.0 - depth];
            let rays = [a, lerp(a, b, 0.5), b].map(|p| ray(&perspective, 1.0, p));
            assert!((edge_fraction(rays).unwrap() - q).abs() < 2e-6);
        }
        assert_eq!(depth_bounds(2.0, [0.5, 1.0]), Some([Some(2.0), None]));
        assert_eq!(depth_bounds(2.0, [0.0, 0.5]), Some([None, Some(2.0)]));
        assert_eq!(depth_bounds(2.0, [-0.25, 1.25]), Some([None, None]));
        assert_eq!(depth_bounds(2.0, [-0.25, 0.0]), None);
        assert_eq!(depth_bounds(2.0, [1.0, 1.25]), None);
    }

    #[test]
    fn poses_put_their_axes_where_a_chart_reader_expects() {
        for pose in Pose::ALL {
            assert_eq!(Pose::parse(pose.name()), Some(pose));
        }
        // Each axis pose looks along its axis from that end: the axis
        // points at the eye and the other two lie flat on the screen.
        let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        for (i, pose) in Pose::ALL[..6].iter().enumerate() {
            let orbit = Orbit::fit(BOX, 1.0, *pose, true);
            let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
            let along = orbit.facing(axes[i / 2]);
            assert!(along[0].abs() < 1e-6 && along[1].abs() < 1e-6, "{pose:?}");
            assert!((along[2] - sign).abs() < 1e-6, "{pose:?}");
            let back = Orbit::fit(BOX, 1.0, pose.opposite(), true);
            assert!(
                (back.facing(axes[i / 2])[2] + sign).abs() < 1e-6,
                "{pose:?}"
            );
        }
        let front = Orbit::fit(BOX, 1.0, Pose::Front, true);
        assert_eq!(front.facing(axes[0]), [1.0, 0.0, 0.0]);
        assert_eq!(front.facing(axes[1]), [0.0, 1.0, 0.0]);
        let up = |pose: Pose| {
            let orbit = Orbit::fit(BOX, 1.0, pose, true);
            let o = clip(&orbit, 1.0, [0.0, 0.0, 0.5]);
            let step = |axis: [f32; 3]| {
                let p = clip(&orbit, 1.0, [axis[0], axis[1], 0.5 + axis[2]]);
                [p[0] - o[0], p[1] - o[1]]
            };
            [
                step([0.5, 0.0, 0.0]),
                step([0.0, 0.5, 0.0]),
                step([0.0, 0.0, 0.5]),
            ]
        };
        let [x, y, z] = up(Pose::Top);
        assert!(x[0] > 0.1 && y[0].abs() < 1e-5 && y[1].abs() < 1e-5 && z[1] < -0.1);
        let [x, y, z] = up(Pose::Side);
        assert!(x[0].abs() < 1e-5 && y[1] > 0.1 && z[0] < -0.1);
        // Isometric: the three axes project to equal lengths.
        let lengths = up(Pose::Iso).map(|[a, b]| (a * a + b * b).sqrt());
        assert!((lengths[0] - lengths[1]).abs() < 1e-4 && (lengths[1] - lengths[2]).abs() < 1e-4);
    }

    #[test]
    fn the_gizmo_is_drawn_through_the_camera_lens_framed_to_fill_it() {
        let ends = [1.0, -1.0].map(|s| [[s, 0.0, 0.0], [0.0, s, 0.0], [0.0, 0.0, s]]);
        for pose in Pose::ALL {
            for orthographic in [false, true] {
                let mut gizmo = Orbit::fit(BOX, 1.0, pose, orthographic);
                (gizmo.target, gizmo.distance) = ([0.0; 3], 1.0 / HALF_FOV);
                for (end, opposite) in ends[0].into_iter().zip(ends[1]) {
                    let [x, y, scale] = gizmo.glance(end);
                    let [cx, cy] = clip(&gizmo, 1.0, end);
                    assert!((x - cx).abs() < 1e-5 && (y - cy).abs() < 1e-5, "{pose:?}");
                    let toward = gizmo.facing(end)[2];
                    let other = gizmo.glance(opposite)[2];
                    if orthographic {
                        assert_eq!((scale, other), (1.0, 1.0));
                    } else if toward.abs() > 1e-3 {
                        assert_eq!(scale > other, toward > 0.0, "{pose:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_dolly_keeps_the_point_under_the_cursor_through_either_lens() {
        for orthographic in [false, true] {
            let aspect = 1.6;
            let mut orbit = Orbit::fit(BOX, aspect, Pose::Front, orthographic);
            orbit.rotate(70.0, -40.0);
            let (cx, cy) = (0.4, -0.3);
            let [right, up, _] = orbit.basis();
            let span = orbit.distance * HALF_FOV;
            let under = [0, 1, 2]
                .map(|i| orbit.target[i] + right[i] * cx * span * aspect + up[i] * cy * span);
            orbit.dolly(cx, cy, 3.0, aspect);
            let [x, y] = clip(&orbit, aspect, under);
            assert!((x - cx).abs() < 1e-4 && (y - cy).abs() < 1e-4, "{x} {y}");
        }
    }

    #[test]
    fn a_fit_within_a_frame_fills_it_about_its_middle() {
        // What a panel on the left leaves free, and what one along the
        // bottom of a phone does.
        for (canvas, frame) in [
            ([1000.0, 700.0], [382.0, 0.0, 618.0, 700.0]),
            ([384.0, 740.0], [0.0, 0.0, 384.0, 395.0]),
        ] {
            let ([w, h], [left, top, width, height]) = (canvas, frame);
            let pixel = |orbit: &Orbit, point: [f32; 3]| {
                let [x, y] = clip(orbit, w / h, point);
                [(x + 1.0) / 2.0 * w, (1.0 - y) / 2.0 * h]
            };
            let middle = [left + width / 2.0, top + height / 2.0];
            for pose in Pose::ALL {
                for orthographic in [false, true] {
                    let orbit = Orbit::within(BOX, canvas, frame, pose, orthographic);
                    let [x, y] = pixel(&orbit, [0.0, 0.0, 0.5]);
                    assert!((x - middle[0]).abs() < 0.01 && (y - middle[1]).abs() < 0.01);
                }
                // Through the orthographic lens every corner is inside.
                let orbit = Orbit::within(BOX, canvas, frame, pose, true);
                for corner in CORNERS {
                    let [x, y] = pixel(&orbit, corner);
                    assert!(x >= left && x <= left + width, "{pose:?} {x}");
                    assert!(y >= top && y <= top + height, "{pose:?} {y}");
                }
            }
            // Head-on, the tight side of the box fills FILL of the frame's.
            let orbit = Orbit::within(BOX, canvas, frame, Pose::Front, true);
            let ([x0, y0], [x1, y1]) = (pixel(&orbit, CORNERS[0]), pixel(&orbit, CORNERS[7]));
            let fill = ((x1 - x0) / width).max((y0 - y1) / height);
            assert!((fill - FILL).abs() < 1e-3, "{fill}");
        }
    }

    #[test]
    fn dragging_at_the_grabbed_depth_tracks_the_pointer_through_either_lens() {
        for (canvas, frame) in [
            ([1000.0, 700.0], [382.0, 0.0, 618.0, 700.0]),
            ([384.0, 740.0], [0.0, 0.0, 384.0, 395.0]),
        ] {
            let [w, h] = canvas;
            for orthographic in [false, true] {
                let mut orbit = Orbit::within(BOX, canvas, frame, Pose::Iso, orthographic);
                orbit.rotate(31.0, -24.0);
                let forward = orbit.forward();
                for depth in [-0.6, 0.6] {
                    let point = [0, 1, 2].map(|i| [0.2, -0.1, 0.5][i] + depth * forward[i]);
                    let moved = orbit.drag_point(point, 37.0, -23.0, h);
                    let [x, y] = clip(&orbit, w / h, point);
                    let [u, v] = clip(&orbit, w / h, moved);
                    assert!(((u - x) * w / 2.0 - 37.0).abs() < 0.001);
                    assert!(((y - v) * h / 2.0 + 23.0).abs() < 0.001);
                    assert!((dot(moved, forward) - dot(point, forward)).abs() < 1e-5);
                    let back = orbit.drag_point(moved, -37.0, 23.0, h);
                    for (a, b) in point.into_iter().zip(back) {
                        assert!((a - b).abs() < 1e-6);
                    }
                }
            }
        }
    }

    #[test]
    fn content_follows_pan_and_drag() {
        let mut orbit = Orbit::fit(BOX, 1.0, Pose::Front, false);
        let target = orbit.target;
        orbit.pan(50.0, 0.0, 500.0);
        // The old target moves right by 50 of 500 pixels: 0.2 clip units.
        let [x, y] = clip(&orbit, 1.0, target);
        assert!((x - 0.2).abs() < 1e-4 && y.abs() < 1e-5, "{x} {y}");

        // Dragging right carries the near side of the box to the right.
        let mut dragged = Orbit::fit(BOX, 1.0, Pose::Front, true);
        dragged.rotate(40.0, 0.0);
        assert!(clip(&dragged, 1.0, [0.0, 0.0, 1.0])[0] > 0.0);
    }
}

//! A cut in scene coordinates, shared by WebGL and label placement.

#[derive(Clone, Copy, Debug)]
pub(crate) enum Knife {
    Plane {
        axis: usize,
        at: f32,
    },
    Cylinder {
        axis: usize,
        centre: [f32; 2],
        radius: f32,
        hollow: bool,
    },
}

/// Coordinates perpendicular to the bore, in scene order.
pub(crate) fn cross_section(axis: usize) -> [usize; 2] {
    [[1, 2], [0, 2], [0, 1]][axis]
}

impl Knife {
    pub(crate) fn new(
        mode: &str,
        cut: f32,
        axis: usize,
        fractions: [f32; 2],
        scene: &crate::scene::Scene,
    ) -> Option<Self> {
        let bounds = scene.bounds;
        let axis = match mode {
            "across" => 0,
            "up" => 1,
            "depth" => 2,
            "hollow" | "core" => {
                let axes = cross_section(axis);
                let centre = [0, 1].map(|j| {
                    let i = axes[j];
                    bounds[i] + fractions[j] * (bounds[i + 3] - bounds[i])
                });
                let reach = if scene.round_axes[axis] {
                    // A displaced bore reaches the opposite rim last.
                    let [x, y] = [0, 1].map(|j| {
                        let i = axes[j];
                        centre[j] - (bounds[i] + bounds[i + 3]) * 0.5
                    });
                    (bounds[axes[0] + 3] - bounds[axes[0]]) * 0.5 + x.hypot(y)
                } else {
                    // The farther face alone misses corners of the square and cube.
                    let [x, y] = [0, 1].map(|j| {
                        let i = axes[j];
                        (centre[j] - bounds[i]).max(bounds[i + 3] - centre[j])
                    });
                    x.hypot(y)
                };
                // Allow for rounding the site and its distance at the outer stop.
                let radius = if cut == 1. {
                    reach * (1. + 4. * f32::EPSILON)
                } else {
                    cut * reach
                };
                return Some(Self::Cylinder {
                    axis,
                    centre,
                    radius,
                    hollow: mode == "hollow",
                });
            }
            _ => return None,
        };
        let at = bounds[axis + 3] * (1. - cut) + bounds[axis] * cut;
        (cut > 0.).then_some(Self::Plane { axis, at })
    }

    pub(crate) fn removes(self, p: [f32; 3]) -> bool {
        match self {
            Self::Plane { axis, at } => p[axis] > at,
            Self::Cylinder {
                axis,
                centre,
                radius,
                hollow,
            } => {
                let [i, j] = cross_section(axis);
                let x = p[i] - centre[0];
                let y = p[j] - centre[1];
                let d = x * x + y * y - radius * radius;
                if hollow { d < 0. } else { d > 0. }
            }
        }
    }

    pub(crate) fn uniform(self) -> [f32; 4] {
        match self {
            Self::Plane { axis, at } => {
                let mut plane = [0., 0., 0., at];
                plane[axis] = 1.;
                plane
            }
            Self::Cylinder {
                axis,
                centre: [x, y],
                radius,
                hollow,
            } => {
                let tag = [2., 3., 4.][axis];
                [x, y, if hollow { tag } else { -tag }, radius]
            }
        }
    }
}

use super::*;

/// Milliseconds a fitted picture takes to reach the frame a folded or
/// opened panel leaves it.
const GLIDE: f64 = 300.0;

/// The corner axis gizmo, drawn from the orbit through its lens: a line to
/// each positive axis end, a cone at all six ends through the perspective
/// lens or a box through the orthographic one, the Iso ball at the centre
/// and the lens named under it.
pub(super) struct Gizmo {
    root: Element,
    svg: Element,
    lines: [Element; 3],
    /// One end for each of [`Pose::ALL`], in its order.
    discs: Vec<Element>,
    /// Each axis end's cone outline, and the radius of its base: half its box.
    cones: Vec<(Element, f32)>,
    lens: Element,
    /// The x, y and z axes as last drawn: right, up and toward the eye.
    drawn: [[f32; 3]; 3],
    /// The lens as last drawn: orthographic or not.
    orthographic: Option<bool>,
}

impl Gizmo {
    /// Centre to axis end, in the SVG's units.
    const REACH: f32 = 34.0;
    /// A cone's height over its base radius.
    const CONE: f32 = 2.0;

    pub(super) fn new(document: &Document) -> Result<Self, JsValue> {
        let [x, y, z] = ["x", "y", "z"].map(|axis| element(document, &format!("axis-{axis}")));
        let discs: Vec<_> = Pose::ALL
            .iter()
            .map(|pose| element(document, &format!("pose-{}", pose.name())))
            .collect::<Result<_, _>>()?;
        let part = |end: &Element, tag: &str| {
            end.query_selector(tag)?
                .ok_or_else(|| JsValue::from(format!("no {tag} in #{}", end.id())))
        };
        let cones = discs[..6]
            .iter()
            .map(|end| {
                let width = part(end, "rect")?
                    .get_attribute("width")
                    .unwrap_or_default();
                let width: f32 = width
                    .parse()
                    .map_err(|_| JsValue::from(format!("box width {width}")))?;
                Ok((part(end, "path")?, width / 2.0))
            })
            .collect::<Result<_, JsValue>>()?;
        Ok(Self {
            root: element(document, "gizmo")?,
            svg: element(document, "gizmo-axes")?,
            lines: [x?, y?, z?],
            discs,
            cones,
            lens: element(document, "lens")?,
            drawn: [[f32::NAN; 3]; 3],
            orthographic: None,
        })
    }

    /// Follow the camera; untouched while it holds still.
    pub(super) fn draw(&mut self, orbit: &Orbit) {
        if self.orthographic != Some(orbit.orthographic) {
            self.orthographic = Some(orbit.orthographic);
            let (lens, word) = if orbit.orthographic {
                ("ortho", "Ortho")
            } else {
                ("persp", "Persp")
            };
            let _ = self.root.set_attribute("data-lens", lens);
            self.lens.set_text_content(Some(word));
            self.drawn = [[f32::NAN; 3]; 3];
        }
        let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|v| orbit.facing(v));
        if axes == self.drawn {
            return;
        }
        self.drawn = axes;
        let sign = |i: usize| if i.is_multiple_of(2) { 1.0 } else { -1.0 };
        let ends: [[f32; 3]; 6] = core::array::from_fn(|i| {
            let mut v = [0.0; 3];
            v[i / 2] = sign(i);
            orbit.glance(v)
        });
        for (line, [x, y, _]) in self.lines.iter().zip(ends.iter().step_by(2)) {
            let _ = line.set_attribute("x2", &(x * Self::REACH).to_string());
            let _ = line.set_attribute("y2", &(-y * Self::REACH).to_string());
        }
        // Ends nearer the eye paint later, so they take the click where two
        // overlap. The centre paints last, over an end facing the eye.
        let mut order: [usize; 6] = core::array::from_fn(|i| i);
        order.sort_by(|&a, &b| (sign(a) * axes[a / 2][2]).total_cmp(&(sign(b) * axes[b / 2][2])));
        for i in order {
            let [x, y, scale] = ends[i];
            let disc = &self.discs[i];
            let place = format!(
                "translate({} {}) scale({scale})",
                x * Self::REACH,
                -y * Self::REACH
            );
            let _ = disc.set_attribute("transform", &place);
            let (outline, r) = &self.cones[i];
            let [dx, dy, dz] = axes[i / 2].map(|c| sign(i) * c);
            let d = if orbit.orthographic {
                String::new()
            } else {
                cone(*r, [dx, -dy, dz])
            };
            let _ = outline.set_attribute("d", &d);
            let _ = self.svg.append_child(disc);
        }
        let _ = self.svg.append_child(&self.discs[6]);
    }
}

/// The outline of a cone with base radius `r` whose axis points `toward`
/// right, down the screen and toward the eye. The base is an ellipse that
/// flattens to a line when the axis lies across the screen; the apex sits
/// `Gizmo::CONE · r` out along a flat axis. Seen head-on the apex falls
/// inside the base and the cone is a disc. The outline is shifted back by a
/// third of the apex, so the end's label sits inside it.
fn cone(r: f32, toward: [f32; 3]) -> String {
    let [x, y, z] = toward;
    let flat = x.hypot(y);
    let [ux, uy] = if flat > 0.0 {
        [x / flat, y / flat]
    } else {
        [1.0, 0.0]
    };
    // Base semi-axes along the axis's screen direction and across it.
    let along = r * z.abs();
    let apex = Gizmo::CONE * r * flat;
    let back = apex / 3.0;
    let at = |a: f32, b: f32| [(a - back) * ux - b * uy, (a - back) * uy + b * ux];
    let turn = uy.atan2(ux).to_degrees();
    let [px, py] = at(0.0, r);
    let [qx, qy] = at(0.0, -r);
    if apex <= along {
        return format!(
            "M{px} {py}A{along} {r} {turn} 1 0 {qx} {qy}A{along} {r} {turn} 1 0 {px} {py}Z"
        );
    }
    // The two tangent points from the apex, then back the long way around
    // the base.
    let touch = along * along / apex;
    let half = r * (1.0 - (along / apex).powi(2)).sqrt();
    let [ax, ay] = at(apex, 0.0);
    let [px, py] = at(touch, half);
    let [qx, qy] = at(touch, -half);
    format!("M{px} {py}L{ax} {ay}L{qx} {qy}A{along} {r} {turn} 1 0 {px} {py}Z")
}

impl App {
    /// Width over height of the canvas as laid out.
    pub(super) fn aspect(&self) -> f32 {
        self.canvas.client_width().max(1) as f32 / self.canvas.client_height().max(1) as f32
    }

    /// The canvas's width and height, then the part of it the panel leaves
    /// free as `[left, top, width, height]`, in CSS pixels: right of an open
    /// panel that leaves at least half the width, else above one that
    /// leaves at least half the height, else the whole canvas.
    fn frame(&self) -> [f32; 6] {
        let (w, h) = (
            self.canvas.client_width().max(1) as f32,
            self.canvas.client_height().max(1) as f32,
        );
        let edge = (self.panel.offset_left() + self.panel.offset_width()) as f32;
        let top = self.panel.offset_top() as f32;
        let open = self.fold.has_attribute("open");
        if open && edge <= w / 2.0 {
            [w, h, edge, 0.0, w - edge, h]
        } else if open && top >= h / 2.0 {
            [w, h, 0.0, 0.0, w, top]
        } else {
            [w, h, 0.0, 0.0, w, h]
        }
    }

    /// Fit the scene from the current pose into what the panel leaves free.
    pub(super) fn reset_camera(&mut self) {
        self.cancel_pick();
        self.framed = self.frame();
        self.glide = None;
        self.fit();
        self.unaddressed |= self.moved;
        self.moved = false;
    }

    /// Fit the scene from the current pose into the frame last set.
    fn fit(&mut self) {
        let [w, h, left, top, width, height] = self.framed;
        self.orbit = Orbit::within(
            self.scene.extent(),
            [w, h],
            [left, top, width, height],
            self.pose,
            self.orbit.orthographic,
        );
    }

    /// Keep an unmoved camera fitted to what the panel leaves free. A
    /// canvas of a new size, from a resize or a turned phone, is fitted at
    /// once; a panel folded or opened moves the picture there over
    /// [`GLIDE`] milliseconds, eased. True while it moves.
    pub(super) fn refit(&mut self, now: f64) -> bool {
        let target = self.frame();
        if self.moved || target == self.framed {
            self.glide = None;
            return false;
        }
        if target[..2] != self.framed[..2] {
            self.reset_camera();
            return false;
        }
        let (from, started) = *self.glide.get_or_insert((self.framed, now));
        let t = ((now - started) / GLIDE).clamp(0.0, 1.0) as f32;
        let eased = t * t * (3.0 - 2.0 * t);
        for ((framed, from), target) in self.framed.iter_mut().zip(from).zip(target) {
            *framed = from + (target - from) * eased;
        }
        if t >= 1.0 {
            self.framed = target;
            self.glide = None;
        }
        self.fit();
        self.glide.is_some()
    }

    pub(super) fn cancel_pick(&self) {
        let _ = self.canvas.remove_attribute("data-picking");
    }

    pub(super) fn set_centre(&mut self, percent: [f64; 2]) {
        self.cancel_pick();
        for (field, value) in self.controls.display.centre.iter().zip(percent) {
            field.set_value_as_number(value);
        }
        self.untold = true;
        self.unaddressed = true;
    }

    /// Picking looks straight down the bore. Project the ends of each
    /// diameter at mid-depth, so panel fit and either lens are accounted for.
    pub(super) fn pick_centre(&mut self, x: i32, y: i32) {
        let matrix = self.orbit.matrix(self.aspect());
        let cursor = [
            2. * x as f32 / self.canvas.client_width() as f32 - 1.,
            1. - 2. * y as f32 / self.canvas.client_height() as f32,
        ];
        let bounds = self.scene.bounds;
        let middle = [0, 1, 2].map(|i| (bounds[i] + bounds[i + 3]) * 0.5);
        let percent = cross_section(self.read().axis).map(|i| {
            if bounds[i] == bounds[i + 3] {
                return 50.;
            }
            let [lo, hi] = [bounds[i], bounds[i + 3]].map(|end| {
                let mut p = middle;
                p[i] = end;
                project(&matrix, p).unwrap()
            });
            let j = usize::from((hi[1] - lo[1]).abs() > (hi[0] - lo[0]).abs());
            let fraction = (cursor[j] - lo[j]) / (hi[j] - lo[j]);
            f64::from((1000. * fraction.clamp(0., 1.)).round()) / 10.
        });
        self.set_centre(percent);
    }

    /// The first hand movement leaves the named pose; later movements
    /// change no shareable camera setting.
    pub(super) fn leave_pose(&mut self) {
        if !self.moved {
            self.cancel_pick();
        }
        self.unaddressed |= !self.moved;
        self.moved = true;
    }

    /// Dolly by `factor` toward the point under CSS pixel `x`, `y`.
    pub(super) fn zoom_at(&mut self, x: i32, y: i32, factor: f32) {
        let (w, h) = (
            self.canvas.client_width().max(1) as f32,
            self.canvas.client_height().max(1) as f32,
        );
        let (cx, cy) = (2.0 * x as f32 / w - 1.0, 1.0 - 2.0 * y as f32 / h);
        self.orbit.dolly(cx, cy, factor, self.aspect());
        self.leave_pose();
    }

    /// Follow the captured pointer's drag; true when the picture changed. With
    /// two fingers down, their midpoint pans and their span zooms.
    pub(super) fn drag_to(&mut self, pointer: i32, x: i32, y: i32) -> bool {
        if let (Some(first), Some(second)) = (self.drag, self.pinch) {
            let after = if pointer == first.pointer {
                [Drag { x, y, ..first }, second]
            } else if pointer == second.pointer {
                [first, Drag { x, y, ..second }]
            } else {
                return false;
            };
            (self.drag, self.pinch) = (Some(after[0]), Some(after[1]));
            self.pinch_to([first, second], after);
            return true;
        }
        let Some(drag) = self.drag.as_mut().filter(|drag| drag.pointer == pointer) else {
            return false;
        };
        let (dx, dy) = ((x - drag.x) as f32, (y - drag.y) as f32);
        (drag.x, drag.y) = (x, y);
        if let Some(tip) = &mut drag.tip {
            match tip {
                Tip::Register(tip) => {
                    let height = self.canvas.client_height() as f32;
                    let start = tip.drag(&self.orbit, dx, dy, height);
                    self.controls.register.set(tip.index, start);
                }
                Tip::Phase(tip) => {
                    let Some(phase) = tip.drag(dx, dy) else {
                        return false;
                    };
                    self.controls.shadows.phase.set_value_as_number(phase);
                }
            }
            self.stale = true;
            return true;
        }
        if drag.pan {
            let height = self.canvas.client_height() as f32;
            self.orbit.pan(dx, dy, height);
        } else {
            self.orbit.rotate(dx, dy);
        }
        self.leave_pose();
        true
    }

    /// Two fingers moved from `before` to `after`: pan by how their midpoint
    /// moved and zoom toward it by how their span grew.
    fn pinch_to(&mut self, before: [Drag; 2], after: [Drag; 2]) {
        let mid = |[a, b]: [Drag; 2]| ((a.x + b.x) as f32 / 2.0, (a.y + b.y) as f32 / 2.0);
        let span = |[a, b]: [Drag; 2]| ((a.x - b.x) as f32).hypot((a.y - b.y) as f32).max(1.0);
        let ((x0, y0), (x1, y1)) = (mid(before), mid(after));
        let height = self.canvas.client_height() as f32;
        self.orbit.pan(x1 - x0, y1 - y0, height);
        let factor = span(after) / span(before);
        self.zoom_at(x1.round() as i32, y1.round() as i32, factor);
    }
}

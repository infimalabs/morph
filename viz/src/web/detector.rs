//! The camera can move independently of the axis along which light is counted.
use super::{
    App, Document, Element, Event, Field, HtmlInputElement, HtmlSelectElement, JsCast, JsValue,
    PointerEvent, Pose, Rc, Readout, RefCell, Scene, Write, element, listen, project, schedule,
};
use crate::scene::detector::{Detector, Hit};

pub(super) struct Panel {
    axis: HtmlSelectElement,
    rim: HtmlInputElement,
    width: Readout,
    radial: Readout,
    projected: Readout,
    ratio: Readout,
    bounds: Readout,
    text: String,
    detector: Option<Detector>,
    focus: Option<Hit>,
    band: [[f32; 3]; 34],
    paths: [Element; 4],
    measurements: [Readout; 4],
    trace: Element,
    tap: Option<[i32; 2]>,
    pub face: Option<Pose>,
    pub dirty: bool,
}

impl Panel {
    pub fn new(document: &Document) -> Result<Self, JsValue> {
        let output = |id| element(document, id).map(Readout::new);
        Ok(Self {
            axis: element(document, "detector")?.dyn_into()?,
            rim: element(document, "rim")?.dyn_into()?,
            width: output("rim-width")?,
            radial: output("radial-hits")?,
            projected: output("projected-hits")?,
            ratio: output("rim-ratio")?,
            bounds: output("rim-bounds")?,
            text: String::new(),
            detector: None,
            focus: None,
            band: [[0.; 3]; 34],
            paths: [
                element(document, "shell-arc")?,
                element(document, "ray-radius")?,
                element(document, "ray-shadow")?,
                element(document, "ray-depth")?,
            ],
            measurements: [
                output("ray-dot")?,
                output("ray-length")?,
                output("ray-reach")?,
                output("ray-offset")?,
            ],
            trace: element(document, "ray-trace")?,
            tap: None,
            face: None,
            dirty: false,
        })
    }

    pub fn inactive(&self, field: &Field) -> bool {
        self.face.is_none()
            && match field {
                Field::Pick(select) => select == &self.axis,
                Field::Text(input) => input == &self.rim,
                _ => false,
            }
    }

    pub fn show(&mut self, scene: &mut Scene) {
        self.dirty = false;
        let t = self.rim.value_as_number();
        let axis = self.axis.value();
        let Some(detector) = Detector::new(&axis, t) else {
            self.face = None;
            return;
        };
        self.face = Some(match axis.as_str() {
            "across" => Pose::Side,
            "up" => Pose::Top,
            _ => Pose::Front,
        });
        let (counts, hit) = detector.draw(scene, self.focus.map(|h| h.index));
        self.detector = Some(detector);
        self.select(hit);
        let [inner, outer] = detector.radii();
        self.text.clear();
        let _ = write!(self.text, "Band ({inner:.6}, {outer:.6}]");
        self.bounds.show(&self.text);
        let text = &mut self.text;
        text.clear();
        if t.recip().fract() == 0. {
            let _ = write!(text, "1/{}", t.recip());
        } else {
            let _ = write!(text, "{t:.6}");
        }
        self.width.show(text);
        for (output, count) in [
            (&mut self.radial, counts.radial),
            (&mut self.projected, counts.projected()),
        ] {
            text.clear();
            let _ = write!(text, "{count}");
            output.show(text);
        }
        text.clear();
        let _ = write!(text, "{} / {} = ", counts.wide, counts.narrow);
        if let Some(ratio) = counts.ratio() {
            let _ = write!(text, "{ratio:.3}");
        } else {
            text.push_str("unresolved");
        }
        let _ = write!(text, " · disk {:.3}", detector.disk_ratio());
        self.ratio.show(text);
    }

    pub fn clear_focus(&mut self) {
        self.focus = None;
        self.tap = None;
    }

    fn select(&mut self, hit: Option<Hit>) {
        self.focus = hit;
        let _ = self
            .trace
            .toggle_attribute_with_force("hidden", hit.is_none());
        let Some(hit) = hit else { return };
        self.band = hit.band(self.detector.unwrap().radii());
        let text = &mut self.text;
        text.clear();
        let _ = write!(text, "Dot {}", hit.index);
        self.measurements[0].show(text);
        let radius = |[x, y, z]: [f32; 3]| x.hypot(y).hypot(z);
        for (out, value) in
            self.measurements[1..]
                .iter_mut()
                .zip([radius(hit.point), radius(hit.foot), hit.depth])
        {
            text.clear();
            let _ = write!(text, "{value:.4}");
            out.show(text);
        }
    }

    pub fn place(&mut self, matrix: &[f32; 16], size: [f32; 2]) {
        let Some(hit) = self.focus else { return };
        let text = &mut self.text;
        let mut path = |index: usize, points: &[[f32; 3]]| {
            text.clear();
            text.push('M');
            for &point in points {
                let Some([x, y]) = pixel(matrix, size, point) else {
                    let _ = self.paths[index].remove_attribute("d");
                    return;
                };
                let _ = write!(text, "{x:.1},{y:.1} ");
            }
            if index == 0 {
                text.push('Z');
            }
            let _ = self.paths[index].set_attribute("d", text);
        };
        path(0, &self.band);
        path(1, &[[0.; 3], hit.point]);
        path(2, &[[0.; 3], hit.foot]);
        path(3, &[hit.foot, hit.point]);
    }
}

fn pixel(matrix: &[f32; 16], [w, h]: [f32; 2], point: [f32; 3]) -> Option<[f32; 2]> {
    let [x, y] = project(matrix, point)?;
    Some([(1. + x) * w * 0.5, (1. - y) * h * 0.5])
}

impl App {
    pub(super) fn face_detector(&mut self) {
        if let Some(face) = self.detector.face {
            self.pose = face;
            self.orbit.orthographic = true;
            self.reset_camera();
        }
    }

    // An aperture move changes the marks, not the placement or the orbit.
    pub(super) fn redraw_detector(&mut self) {
        let before = self.detector.face;
        self.detector.show(&mut self.scene);
        self.points.upload(&self.gl, &self.scene.points);
        self.points.widen(&self.gl, &self.scene.sizes);
        self.lines.upload(&self.gl, &self.scene.lines);
        if self.detector.face != before {
            self.face_detector();
        }
    }
}

pub(super) fn bind(app: &Rc<RefCell<App>>, document: &Document) -> Result<(), JsValue> {
    let rim = app.borrow().detector.rim.clone();
    let axis = app.borrow().detector.axis.clone();
    for field in [axis.unchecked_ref(), rim.unchecked_ref()] {
        let app = app.clone();
        listen(field, "input", move |_: Event| {
            {
                let mut app = app.borrow_mut();
                // Switching off restores the original Lab paint and landmarks.
                if app.detector.face.is_none() || app.detector.axis.value() == "off" {
                    app.stale = true;
                } else {
                    app.detector.dirty = true;
                }
            }
            schedule(&app);
        })?;
    }
    bind_gap(document, &rim)?;
    bind_hits(app, document)?;
    bind_pointer(app)?;
    let app = app.clone();
    listen(
        &element(document, "face-rim")?.into(),
        "click",
        move |_: Event| {
            app.borrow_mut().face_detector();
            schedule(&app);
        },
    )
}

fn bind_gap(document: &Document, rim: &HtmlInputElement) -> Result<(), JsValue> {
    for (id, direction) in [("wider-gap", -1), ("finer-gap", 1), ("first-gap", 0)] {
        let rim = rim.clone();
        listen(&element(document, id)?.into(), "click", move |_: Event| {
            let level = -rim.value_as_number().log2() / 2.;
            let next = match direction {
                -1 => level.ceil() - 1.,
                1 => level.floor() + 1.,
                _ => 2.,
            };
            rim.set_value_as_number((-2. * next.clamp(1., 8.)).exp2());
            if let Ok(input) = Event::new("input") {
                let _ = rim.dispatch_event(&input);
            }
        })?;
    }
    Ok(())
}

fn bind_hits(app: &Rc<RefCell<App>>, document: &Document) -> Result<(), JsValue> {
    for (id, forward) in [("prev-hit", false), ("next-hit", true)] {
        let app = app.clone();
        listen(&element(document, id)?.into(), "click", move |_: Event| {
            {
                let mut page = app.borrow_mut();
                let Some(hit) = page.detector.focus else {
                    return;
                };
                let detector = page.detector.detector.unwrap();
                let hits = || detector.hits(&page.scene);
                let next = if forward {
                    hits()
                        .find(|h| h.index > hit.index)
                        .or_else(|| hits().next())
                } else {
                    hits()
                        .rfind(|h| h.index < hit.index)
                        .or_else(|| hits().next_back())
                };
                page.detector.select(next);
            }
            schedule(&app);
        })?;
    }
    let profile = app.clone();
    listen(
        &element(document, "profile-hit")?.into(),
        "click",
        move |_: Event| {
            {
                let mut page = profile.borrow_mut();
                let Some(hit) = page.detector.focus else {
                    return;
                };
                page.face_detector();
                page.orbit.profile(hit.foot);
                page.leave_pose();
            }
            schedule(&profile);
        },
    )
}

fn bind_pointer(app: &Rc<RefCell<App>>) -> Result<(), JsValue> {
    let canvas = app.borrow().canvas.clone();
    let start = app.clone();
    listen(&canvas, "pointerdown", move |e: PointerEvent| {
        let mut page = start.borrow_mut();
        page.detector.tap =
            (page.detector.face.is_some() && e.is_primary() && e.button() == 0 && !e.shift_key())
                .then(|| [e.offset_x(), e.offset_y()]);
    })?;
    let pick = app.clone();
    listen(&canvas, "pointerup", move |e: PointerEvent| {
        let mut page = pick.borrow_mut();
        let Some([x, y]) = page.detector.tap.take() else {
            return;
        };
        if page.detector.face.is_none()
            || (e.offset_x() - x).abs() > 4
            || (e.offset_y() - y).abs() > 4
        {
            return;
        }
        let matrix = page.orbit.matrix(page.aspect());
        let size = [
            page.canvas.client_width() as f32,
            page.canvas.client_height() as f32,
        ];
        let mut best = 14.0;
        let mut chosen = None;
        for hit in page.detector.detector.unwrap().hits(&page.scene) {
            if let Some([u, v]) = pixel(&matrix, size, hit.point) {
                let d = (x as f32 - u).hypot(y as f32 - v);
                if d < best {
                    best = d;
                    chosen = Some(hit);
                }
            }
        }
        if chosen.is_some() {
            page.detector.select(chosen);
        }
    })
}

//! Stream annotations live above the canvas: they never enter the stack,
//! turn into samples, or move the camera's fit.
mod trace;

use super::{
    App, Document, Element, Event, JsValue, Knife, Readout, Scene, element, listen, project,
    schedule,
};
use std::cell::RefCell;
use std::fmt::Write;
use std::rc::Rc;

pub(super) fn bind(app: &Rc<RefCell<App>>, document: &Document) -> Result<(), JsValue> {
    for (id, step) in [
        ("previous-sample", Some(-1)),
        ("next-sample", Some(1)),
        ("catch-sample", None),
    ] {
        let app = app.clone();
        let button = element(document, id)?;
        listen(&button, "click", move |_: Event| {
            {
                let mut page = app.borrow_mut();
                let super::Feed::BuiltIn(replay) = &page.feed else {
                    return;
                };
                let at = page.scene.fed();
                let stop = if let Some(step) = step {
                    Some(replay.end(at.saturating_add_signed(step)))
                } else if page.scene.guides_held() {
                    let Some(trace) = page.scene.single_trace() else {
                        return;
                    };
                    Some(trace.tick)
                } else {
                    None // Continue from this stop, without restarting.
                };
                if let Some(n) = stop {
                    page.controls.stop.set_value(&n.to_string());
                } else {
                    page.controls.stop.set_value("");
                }
                page.controls.run.set_checked(true);
                // Forward consumes the standing forecast, even at high Rate.
                if stop.is_some_and(|n| n < at || step.is_none())
                    || page.scene.replaying().is_some()
                    || page.read().stop.is_none()
                {
                    page.stale = true;
                }
                page.untold = true;
            }
            schedule(&app);
        })?;
    }
    trace::bind(app)
}

pub(super) struct Forecast {
    report: Readout,
    trace: trace::Ruler,
    lag: Readout,
    wrap: Readout,
    tail: [Element; 4],
    arcs: [String; 4],
    paths: [Element; 6],
    data: [String; 6],
}

impl Forecast {
    pub(super) fn new(document: &Document) -> Result<Self, JsValue> {
        let get = |id| element(document, id);
        Ok(Self {
            report: Readout::new(get("forecast")?),
            trace: trace::Ruler::new(document)?,
            lag: Readout::new(get("lag-out")?),
            wrap: Readout::new(get("wrap-out")?),
            tail: [get("wake0")?, get("wake1")?, get("wake2")?, get("wake3")?],
            arcs: Default::default(),
            paths: [
                get("delay-walk")?,
                get("pending-step")?,
                get("observed")?,
                get("missed")?,
                get("predicted")?,
                get("trace-point")?,
            ],
            data: Default::default(),
        })
    }

    pub(super) fn show(&mut self, scene: &Scene, controls: &super::Controls) {
        if controls.shape.value() == "wave" {
            self.lag.show(&controls.lag.value());
            self.wrap.show(&format!("{}%", controls.wrap.value()));
        }
        self.trace.show(scene, controls);
        if scene.guides_held() {
            self.report.show(scene.guide_caption());
        } else {
            let text = &mut self.data[0];
            text.clear();
            scene.forecast(text);
            self.report.show(text);
        }
    }

    pub(super) fn clear(&mut self) {
        self.trace.clear();
        if !self.report.shown.is_empty() {
            self.report.show("");
            for path in self.paths.iter().chain(&self.tail) {
                let _ = path.remove_attribute("d");
            }
        }
    }

    pub(super) fn place(
        &mut self,
        scene: &Scene,
        matrix: &[f32; 16],
        size: [f32; 2],
        knife: Option<Knife>,
    ) {
        if self.report.shown.is_empty() {
            return;
        }
        let screen = |point| {
            if knife.is_some_and(|k| k.removes(point)) {
                return None;
            }
            let [x, y] = project(matrix, point)?;
            (x.abs() <= 1.0 && y.abs() <= 1.0)
                .then(|| [(1.0 + x) * size[0] / 2.0, (1.0 - y) * size[1] / 2.0])
        };
        self.data.iter_mut().for_each(String::clear);
        self.arcs.iter_mut().for_each(String::clear);
        let [walk, step, observed, missed, predicted, focus] = &mut self.data;
        if let Some(index) = self.trace.selection
            && let Some(guide) = scene.single_guide()
            && let Some([x, y]) = guide.trace_point(index).and_then(screen)
        {
            let _ = write!(
                focus,
                "M{x:.1} {y:.1}m-8 -15h-7v7m0 16v7h7m16 0h7v-7m0 -16v-7h-7"
            );
        }
        for guide in scene.guides() {
            let mut previous: Option<[f32; 2]> = None;
            let mut last_band = None;
            for (band, point) in guide.tail() {
                let here = screen(point);
                if let Some([x, y]) = here
                    && let Some([a, b]) = previous
                {
                    let arc = &mut self.arcs[band];
                    if last_band != Some(band) {
                        let _ = write!(arc, "M{a:.1} {b:.1}");
                    }
                    let _ = write!(arc, "L{x:.1} {y:.1}");
                    last_band = Some(band);
                } else {
                    last_band = None;
                }
                previous = here;
            }
            let mut command = 'M';
            for point in guide.window() {
                if let Some([x, y]) = screen(point) {
                    let _ = write!(walk, "{command}{x:.1} {y:.1}");
                    command = 'L';
                } else {
                    command = 'M';
                }
            }
            let here = screen(guide.observed());
            if let Some([x, y]) = here {
                let _ = write!(observed, "M{x:.1} {y:.1}m-5 -5h10v10h-10z");
            }
            if let Some([x, y]) = guide.miss().and_then(screen) {
                let _ = write!(missed, "M{x:.1} {y:.1}m-7 -7l14 14m0 -14l-14 14");
                if let Some([a, b]) = here {
                    let _ = write!(missed, "M{x:.1} {y:.1}L{a:.1} {b:.1}");
                }
            }
            if let Some([x, y]) = guide.next().and_then(screen) {
                if let Some([a, b]) = here {
                    let _ = write!(step, "M{a:.1} {b:.1}L{x:.1} {y:.1}");
                }
                // Larger than the receipt square, even for a fixed point.
                let _ = write!(
                    predicted,
                    "M{x:.1} {y:.1}m-11 0a11 11 0 1 0 22 0a11 11 0 1 0 -22 0"
                );
            }
        }
        for (path, data) in self
            .paths
            .iter()
            .zip(&self.data)
            .chain(self.tail.iter().zip(&self.arcs))
        {
            let _ = path.set_attribute("d", data);
        }
    }
}

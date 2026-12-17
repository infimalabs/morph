//! The strip reads the same snapshot as the rotating plot. Moving its
//! cursor only redraws the selection; the reader never sees a new sample.

use super::{App, Document, Element, Event, JsValue, Readout, Scene, element, listen, schedule};
use crate::web::Controls;
use std::cell::RefCell;
use std::fmt::Write;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, HtmlInputElement};

pub(super) fn bind(app: &Rc<RefCell<App>>) -> Result<(), JsValue> {
    let slider = app.borrow().forecast.trace.slider.clone();
    for kind in ["input", "click"] {
        let app = app.clone();
        listen(&slider, kind, move |_: Event| {
            {
                let mut app = app.borrow_mut();
                let App {
                    scene, forecast, ..
                } = &mut *app;
                forecast.trace.inspect(scene);
            }
            schedule(&app);
        })?;
    }
    Ok(())
}

#[derive(Default)]
struct Scale {
    last: usize,
    low: i64,
    high: i64,
}

impl Scale {
    fn x(&self, i: usize) -> f64 {
        if self.last == 0 {
            return 150.;
        }
        9. + 282. * i as f64 / self.last as f64
    }

    fn y(&self, word: i64) -> f64 {
        if self.high == self.low {
            return 34.;
        }
        59. - 50. * word.abs_diff(self.low) as f64 / self.high.abs_diff(self.low) as f64
    }
}

pub(super) struct Ruler {
    panel: HtmlElement,
    slider: HtmlInputElement,
    caption: Readout,
    catch: Readout,
    paths: [Element; 6],
    data: [String; 6],
    cursor: Element,
    scale: Scale,
    pub(super) selection: Option<usize>,
}

impl Ruler {
    pub(super) fn new(document: &Document) -> Result<Self, JsValue> {
        let get = |id| element(document, id);
        // This cursor is local to the displayed readings, not a link setting.
        let panel: HtmlElement = get("ruler")?.dyn_into()?;
        let slider = panel
            .query_selector("input")?
            .ok_or("trace slider")?
            .dyn_into()?;
        Ok(Self {
            panel,
            slider,
            caption: Readout::new(get("trace-caption")?),
            catch: Readout::new(get("catch-sample")?),
            paths: [
                get("trace-zero")?,
                get("trace-history")?,
                get("trace-inputs")?,
                get("trace-miss")?,
                get("trace-head")?,
                get("trace-next")?,
            ],
            data: Default::default(),
            cursor: get("trace-cursor")?,
            scale: Scale::default(),
            selection: None,
        })
    }

    pub(super) fn clear(&mut self) {
        self.panel.set_hidden(true);
        self.selection = None;
    }

    pub(super) fn show(&mut self, scene: &Scene, controls: &Controls) {
        let Some(trace) = scene.single_trace() else {
            self.clear();
            return;
        };
        let words = trace.words;
        let head = words.len() - 1;
        let mut low = words[head];
        let mut high = low;
        for value in words.iter().copied().chain(trace.next).chain(trace.miss) {
            low = low.min(value);
            high = high.max(value);
        }
        let last = head + usize::from(trace.next.is_some());
        self.scale = Scale { last, low, high };
        let scale = &self.scale;
        self.data.iter_mut().for_each(String::clear);
        let [zero, history, inputs, miss, observed, next] = &mut self.data;
        if low < 0 && high > 0 {
            let _ = write!(zero, "M0 {:.1}H300", scale.y(0));
        }
        let from = words.len() - trace.inputs;
        for (i, &word) in words.iter().enumerate() {
            let x = scale.x(i);
            let y = scale.y(word);
            let cmd = if i == 0 { 'M' } else { 'L' };
            let _ = write!(history, "{cmd}{x:.1} {y:.1}");
            if i >= from {
                let cmd = if i == from { 'M' } else { 'L' };
                let _ = write!(inputs, "{cmd}{x:.1} {y:.1}");
            }
        }
        let x = scale.x(head);
        let y = scale.y(words[head]);
        let _ = write!(observed, "M{x:.1} {y:.1}m-4 -4h8v8h-8z");
        if let Some(word) = trace.miss {
            let z = scale.y(word);
            let _ = write!(miss, "M{x:.1} {y:.1}V{z:.1}m-4 -4l8 8m0 -8l-8 8");
        }
        if let Some(word) = trace.next {
            let a = scale.x(last);
            let b = scale.y(word);
            let _ = write!(next, "M{x:.1} {y:.1}L{a:.1} {b:.1}");
        }
        for (path, data) in self.paths.iter().zip(&self.data) {
            let _ = path.set_attribute("d", data);
        }
        self.panel.set_hidden(false);
        self.slider.set_max(&last.to_string());
        self.slider.set_value_as_number(head as f64);
        self.selection = None;
        let _ = self.cursor.remove_attribute("d");
        let _ = self.slider.remove_attribute("aria-valuetext");
        self.caption.show("Drag to trace a reading");
        self.catch.show(if scene.guides_held() {
            "Stop here"
        } else if !controls.run.checked() || !controls.stop.value().is_empty() {
            "Continue"
        } else {
            ""
        });
    }

    fn inspect(&mut self, scene: &Scene) {
        let Some(trace) = scene.single_trace() else {
            return;
        };
        let i = self.slider.value_as_number() as usize;
        if self.selection == Some(i) {
            return;
        }
        let n = trace.words.len();
        let tick = trace.tick + 1 - n + i;
        let (value, what) = if let Some(&word) = trace.words.get(i) {
            (
                word,
                if i >= n - trace.inputs {
                    "input"
                } else {
                    "seen"
                },
            )
        } else if let Some(next) = trace.next {
            (next, "forecast")
        } else {
            return;
        };
        self.selection = Some(i);
        let x = self.scale.x(i);
        let y = self.scale.y(value);
        let text = &mut self.data[0];
        text.clear();
        let _ = write!(
            text,
            "M{x:.1} 0V68M{x:.1} {y:.1}m-7 0a7 7 0 1 0 14 0a7 7 0 1 0 -14 0"
        );
        let _ = self.cursor.set_attribute("d", text);
        text.clear();
        let _ = write!(text, "#{tick} · {what} {value}");
        self.caption.show(text);
        let _ = self.slider.set_attribute("aria-valuetext", text);
    }
}

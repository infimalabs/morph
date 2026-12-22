//! Read the existing grant history and loss grid without rebuilding them on a drag.

use super::{
    App, Document, Element, Event, HtmlInputElement, JsCast, JsValue, Knife, Paid, Params,
    PointerEvent, STRIDE, Scene, View, element, listen, project, schedule,
};
use crate::scene::{MASS, PALETTE, RATE};
use std::cell::RefCell;
use std::fmt::Write;
use std::rc::Rc;

mod open_credit;
mod search_cut;
mod service;

#[derive(Clone, Copy)]
enum Probe {
    Grant(usize),
    Price(Paid, u32, u32),
}

pub(super) struct Controls {
    panel: Element,
    marks: Element,
    handle: Element,
    paths: [Element; 4],
    data: [String; 4],
    probe: Option<Probe>,
    // The addressed turn must survive navigation from a shorter run, before
    // the visible slider's range has been updated to the new history.
    pub checkpoint: HtmlInputElement,
    after: HtmlInputElement,
    after_out: Element,
    grant: Element,
    rows: [Vec<Element>; 2],
    pub price: [HtmlInputElement; 2],
    rates: [Element; 2],
    quote: Element,
    loss: Element,
    threshold: Element,
    dirty: bool,
}

impl Controls {
    pub fn new(document: &Document) -> Result<Self, JsValue> {
        let get = |id| element(document, id);
        let row = |id| {
            let parent = get(id)?;
            (0..8)
                .map(|_| {
                    let cell = document.create_element("b")?;
                    parent.append_child(&cell)?;
                    Ok(cell)
                })
                .collect::<Result<Vec<_>, JsValue>>()
        };
        Ok(Self {
            panel: get("decision")?,
            marks: get("decision-marks")?,
            handle: get("decision-handle")?,
            paths: [
                get("decision-line")?,
                get("decision-gold")?,
                get("decision-cyan")?,
                get("decision-spread")?,
            ],
            data: Default::default(),
            probe: None,
            checkpoint: get("checkpoint")?.dyn_into()?,
            after: get("grant-slider")?
                .query_selector("input")?
                .ok_or("missing grant slider")?
                .dyn_into()?,
            after_out: get("grant-out")?,
            grant: get("grant-next")?,
            rows: [row("grant-keep")?, row("grant-reset")?],
            price: [get("prior")?.dyn_into()?, get("correct")?.dyn_into()?],
            rates: [get("prior-out")?, get("correct-out")?],
            quote: get("quote")?,
            loss: get("quote-loss")?,
            threshold: get("quote-threshold")?,
            dirty: false,
        })
    }

    pub fn clear(&mut self) {
        if self.probe.take().is_some() {
            let _ = self.panel.set_attribute("hidden", "");
            let _ = self.marks.set_attribute("display", "none");
        }
    }

    pub fn open(&mut self, params: &Params, scene: &Scene) {
        match params.view {
            View::Credit => {
                self.after.set_max(&(scene.grants.len() - 1).to_string());
                self.after.set_value(&self.checkpoint.value());
                self.probe = Some(Probe::Grant(0));
            }
            View::Paid => self.probe = Some(Probe::Price(params.paid, 0, 0)),
            _ => return,
        }
        self.dirty = true;
        let _ = self.panel.remove_attribute("hidden");
        let _ = self.marks.remove_attribute("display");
    }

    fn select(&mut self, scene: &Scene) {
        match self.probe {
            Some(Probe::Grant(_)) => {
                let after = self.after.value_as_number() as usize;
                self.probe = Some(Probe::Grant(after));
                self.checkpoint.set_value(&self.after.value());
                self.after_out.set_text_content(Some(&self.after.value()));
                let kept = &scene.grants[after..];
                let reset = &scene.grants[..kept.len()];
                let (carry, zero) = (kept[0], reset[0]);
                let grant = after + 1;
                let result = if carry == zero {
                    format!("Grant {grant} · same recipient: cell {carry}")
                } else {
                    format!("Grant {grant} · carry picks cell {carry}; zero picks cell {zero}")
                };
                self.grant.set_text_content(Some(&result));
                for (row, grants) in self.rows.iter().zip([kept, reset]) {
                    for (i, chip) in row.iter().enumerate() {
                        if let Some(&cell) = grants.get(i) {
                            let [r, g, b] =
                                PALETTE[cell as usize].map(|c| (c * 255.).round() as u8);
                            let _ = chip
                                .set_attribute("style", &format!("background:rgb({r},{g},{b})"));
                            chip.set_text_content(Some(&format!("c{cell}")));
                        } else {
                            let _ = chip.set_attribute("style", "display:none");
                        }
                    }
                }
            }
            Some(Probe::Price(paid, ..)) => {
                let [prior, right] = self.price.each_ref().map(|p| p.value_as_number() as u32);
                self.probe = Some(Probe::Price(paid, prior, right));
                for (out, value) in self.rates.iter().zip([prior, right]) {
                    out.set_text_content(Some(&format!("{value}/{RATE}")));
                }
                // The bounded table was already accepted by the grid build.
                let value = paid.quote(prior, right).unwrap();
                let action = if value.buy { "Buy" } else { "Stop" };
                let _ = self.quote.set_attribute("data-action", action);
                let units = |cost: u64| cost as f64 / MASS as f64;
                let saving = units(value.stop - value.informed);
                let fee = paid.fee;
                let sign = if value.buy {
                    ">"
                } else if saving == f64::from(fee) {
                    "="
                } else {
                    "<"
                };
                self.quote.set_text_content(Some(&format!(
                    "{action} · saving {saving} {sign} fee {fee}"
                )));
                let (stop, reply) = (units(value.stop), units(value.informed));
                let cost = reply + f64::from(fee);
                self.loss.set_text_content(Some(&format!(
                    "Decide now {stop} · Reply {reply} + {fee} = {cost}"
                )));
                let scale = 100. / stop.max(cost).max(1.);
                let _ = self.loss.set_attribute(
                    "style",
                    &format!(
                        "--stop:{}%;--reply:{}%;--cost:{}%",
                        stop * scale,
                        reply * scale,
                        cost * scale
                    ),
                );
                if let Some(n) = scene.first_buy[prior as usize] {
                    let _ = self.threshold.remove_attribute("disabled");
                    self.threshold
                        .set_text_content(Some(&format!("Try first buy · correct {n}/{RATE}")));
                } else {
                    let _ = self.threshold.set_attribute("disabled", "");
                    self.threshold
                        .set_text_content(Some("Even a perfect reply won’t pay"));
                }
            }
            None => (),
        }
    }

    /// Reserve the handle's box so axis labels cannot cover the drag target.
    pub fn place(
        &mut self,
        scene: &Scene,
        matrix: &[f32; 16],
        size: [f32; 2],
        knife: Option<Knife>,
    ) -> Option<[f32; 4]> {
        if std::mem::take(&mut self.dirty) {
            self.select(scene);
        }
        let probe = self.probe?;
        let screen = |point| {
            if knife.is_some_and(|k| k.removes(point)) {
                return None;
            }
            let [x, y] = project(matrix, point)?;
            Some([(1. + x) * size[0] / 2., (1. - y) * size[1] / 2.])
        };
        // A cylindrical cut can remove the middle of a long guide even
        // when both tips survive. Break its stroke at removed samples.
        let segment = |path: &mut String, a: [f32; 3], b: [f32; 3]| {
            let n = if knife.is_some() { RATE } else { 1 };
            trace(
                path,
                (0..=n).map(|i| {
                    let t = i as f32 / n as f32;
                    screen([0, 1, 2].map(|j| (1. - t) * a[j] + t * b[j]))
                }),
            );
        };
        self.data.iter_mut().for_each(String::clear);
        let [line, gold, cyan, spread] = &mut self.data;
        let anchor = match probe {
            Probe::Grant(after) => {
                let balance = |cell: u8, t: usize| {
                    let at = (scene.strips[cell as usize].start + t) * STRIDE;
                    let p = &scene.lines[at..];
                    [p[0], p[1], p[2]]
                };
                let x = balance(0, after)[0];
                let floor = scene.bounds[1];
                let front = scene.bounds[5];
                let handle = [x, floor, front];
                segment(line, handle, [x, scene.bounds[4], front]);
                for (path, start, radius) in [(gold, 0, 9.), (cyan, after, 5.)] {
                    let winner = scene.grants[start];
                    let ends = [0, 1].map(|step| {
                        let mut p = balance(winner, start + step);
                        p[0] = balance(0, after + step)[0];
                        p
                    });
                    segment(path, ends[0], ends[1]);
                    ring(path, screen(ends[1]), radius);
                }
                handle
            }
            Probe::Price(_, prior, right) => {
                // Read depths from the actual mesh, including its peak scaling.
                let dot = |p: u32, r: u32, layer: usize| {
                    let i = ((r - RATE / 2) * (RATE + 1) + p) as usize;
                    let at = (2 * i + layer) * STRIDE;
                    let v = &scene.points[at..];
                    [v[0], v[1], v[2]]
                };
                trace(
                    gold,
                    scene
                        .first_buy
                        .iter()
                        .enumerate()
                        .map(|(p, &first)| screen(dot(p as u32, u32::from(first?), 1))),
                );
                if let Some(first) = scene.first_buy[prior as usize] {
                    ring(gold, screen(dot(prior, u32::from(first), 1)), 8.);
                }
                for (layer, path) in [&mut *line, &mut *cyan].into_iter().enumerate() {
                    trace(path, (0..=RATE).map(|p| screen(dot(p, right, layer))));
                    trace(
                        path,
                        (RATE / 2..=RATE).map(|r| screen(dot(prior, r, layer))),
                    );
                }
                let stop = dot(prior, right, 0);
                let reply = dot(prior, right, 1);
                let handle = [stop[0], stop[1], 0.];
                segment(line, handle, reply);
                segment(spread, reply, stop);
                ring(spread, screen(stop), 7.);
                ring(cyan, screen(reply), 5.);
                handle
            }
        };
        for (path, data) in self.paths.iter().zip(&self.data) {
            let _ = path.set_attribute("d", data);
        }
        if let Some([x, y]) = screen(anchor) {
            let _ = self.handle.remove_attribute("display");
            let _ = self
                .handle
                .set_attribute("transform", &format!("translate({x} {y})"));
            Some([x - 12., y - 12., x + 12., y + 12.])
        } else {
            let _ = self.handle.set_attribute("display", "none");
            None
        }
    }

    fn drag(&self, matrix: &[f32; 16], [x, y]: [f32; 2], scene: &Scene) {
        // Invert the projected grid at z=0. For the time rail only x is
        // unknown, so use its better resolved screen component. Edge-on,
        // a hidden coordinate has no inverse; the sliders still work.
        let row = |i: usize| matrix[i] - x * matrix[i + 3];
        let col = |i: usize| matrix[i + 1] - y * matrix[i + 3];
        match self.probe {
            Some(Probe::Grant(_)) => {
                let horizontal = row(0).abs() > col(0).abs();
                let f = |i| if horizontal { row(i) } else { col(i) };
                if f(0).abs() > 1e-6 {
                    let t = -(f(12) + scene.bounds[1] * f(4) + scene.bounds[5] * f(8)) / f(0);
                    let after = (1. + t) / 2. * scene.grants.len() as f32;
                    self.after.set_value_as_number(f64::from(after.round()));
                }
            }
            Some(Probe::Price(..)) => {
                let det = row(0) * col(4) - row(4) * col(0);
                if det.abs() > 1e-6 {
                    let prior = (row(4) * col(12) - row(12) * col(4)) / det;
                    let right = (row(12) * col(0) - row(0) * col(12)) / det;
                    for (field, v) in self.price.iter().zip([1. + prior, 1.5 + right]) {
                        field.set_value_as_number((f64::from(v) * f64::from(RATE / 2)).round());
                    }
                }
            }
            None => (),
        }
    }
}

fn trace(path: &mut String, points: impl IntoIterator<Item = Option<[f32; 2]>>) {
    let mut command = 'M';
    for point in points {
        if let Some([x, y]) = point {
            let _ = write!(path, "{command}{x:.1} {y:.1}");
            command = 'L';
        } else {
            command = 'M';
        }
    }
}

fn ring(path: &mut String, point: Option<[f32; 2]>, r: f32) {
    if let Some([x, y]) = point {
        let d = 2. * r;
        let _ = write!(
            path,
            "M{x} {y}m-{r} 0a{r} {r} 0 1 0 {d} 0a{r} {r} 0 1 0 -{d} 0"
        );
    }
}

fn refresh(app: &Rc<RefCell<App>>) {
    app.borrow_mut().decision.dirty = true;
    schedule(app);
}

pub(super) fn bind(app: &Rc<RefCell<App>>, document: &Document) -> Result<(), JsValue> {
    open_credit::bind(document)?;
    search_cut::bind(document)?;
    service::bind(document)?;
    let c = &app.borrow().decision;
    for input in [&c.after, &c.price[0], &c.price[1]] {
        let app = app.clone();
        listen(input, "input", move |_: Event| {
            refresh(&app);
        })?;
    }
    for (id, step) in [("prev-grant", -1.), ("next-grant", 1.)] {
        let app = app.clone();
        let after = c.after.clone();
        let button = element(document, id)?;
        listen(&button, "click", move |_: Event| {
            after.set_value_as_number(after.value_as_number() + step);
            refresh(&app);
        })?;
    }
    let jump = app.clone();
    listen(&c.threshold, "click", move |_: Event| {
        {
            let page = jump.borrow();
            let Some(Probe::Price(_, p, _)) = page.decision.probe else {
                return;
            };
            let Some(first) = page.scene.first_buy[p as usize] else {
                return;
            };
            page.decision.price[1].set_value_as_number(f64::from(first));
        }
        refresh(&jump);
    })?;
    let handle = c.handle.clone();
    listen(&c.handle, "pointerdown", move |e: PointerEvent| {
        if e.is_primary() && e.button() == 0 {
            let _ = handle.set_pointer_capture(e.pointer_id());
        }
    })?;
    let app = app.clone();
    listen(&c.handle, "pointermove", move |e: PointerEvent| {
        {
            let page = app.borrow();
            if !page.decision.handle.has_pointer_capture(e.pointer_id()) {
                return;
            }
            let cursor = [
                2. * e.client_x() as f32 / page.canvas.client_width() as f32 - 1.,
                1. - 2. * e.client_y() as f32 / page.canvas.client_height() as f32,
            ];
            page.decision
                .drag(&page.orbit.matrix(page.aspect()), cursor, &page.scene);
        }
        refresh(&app);
        app.borrow_mut().unaddressed = true;
    })
}

//! Keep the controls on the clock posts under orbit, including at height zero.

use super::{
    App, Document, Element, Event, HtmlInputElement, HtmlSelectElement, JsCast, JsValue,
    KeyboardEvent, PointerEvent, Scene, element, listen, project, schedule,
};
use crate::scene::grid::{Board, Pull, RANGE, UNIT};
use std::cell::RefCell;
use std::rc::Rc;

pub(super) struct Controls {
    board: Board,
    pub link: HtmlInputElement,
    posts: Vec<Element>,
    loops: Element,
    focus: HtmlSelectElement,
    listed: u16,
    slider: HtmlInputElement,
    value: Element,
    status: Element,
    trade: Element,
    pixels: [f32; 15],
    dragging: Option<(i32, Pull, f32)>,
    moved: bool,
    invalid: bool,
}

impl Controls {
    pub fn new(document: &Document) -> Result<Self, JsValue> {
        let get = |id| element(document, id);
        let layer = get("gap-posts")?;
        let mut posts = Vec::with_capacity(15);
        for t in 0..15 {
            let post = document.create_element("button")?;
            post.set_text_content(Some(&t.to_string()));
            layer.append_child(&post)?;
            posts.push(post);
        }
        let loops = get("gap-loops")?;
        let focus = loops.query_selector("select")?.unwrap().dyn_into()?;
        let slider: HtmlInputElement = loops.query_selector("input")?.unwrap().dyn_into()?;
        slider.set_min(&(-RANGE).to_string());
        slider.set_max(&RANGE.to_string());
        Ok(Self {
            board: Board::default(),
            link: get("pins")?.dyn_into()?,
            posts,
            loops,
            focus,
            listed: 0,
            slider,
            value: get("gap-value")?,
            status: get("gap-status")?,
            trade: get("gap-trade")?,
            pixels: [0.; 15],
            dragging: None,
            moved: false,
            invalid: false,
        })
    }

    pub fn load(&mut self) {
        let board = Board::decode(&self.link.value());
        self.invalid = board.is_none();
        self.board = board.unwrap_or_default();
        self.dragging = None;
    }

    pub fn draw(&mut self, scene: &mut Scene) {
        let board = &self.board;
        board.draw(scene);
        let puzzle = &board.puzzle;
        let cycle = board.cycle();
        let forced = puzzle.forced();
        for (t, post) in self.posts.iter().enumerate() {
            let bit = 1 << t;
            let role = if board.pins(t) {
                "pin"
            } else if forced & bit != 0 {
                "forced"
            } else if puzzle.free() & bit != 0 {
                "lift"
            } else {
                "gap"
            };
            let value = puzzle.height(t);
            post.set_class_name(role);
            let _ = post.set_attribute("data-height", &value.to_string());
            let mut label = format!("Tick {t}, {role}, height {value}");
            if let Some(n) = board.preview(t) {
                let _ = post.set_attribute("data-after", &n.to_string());
                label.push_str(&format!(", loops after trade: {n}"));
            } else {
                let _ = post.remove_attribute("data-after");
            }
            if cycle & bit != 0 {
                let direction = if board.pull(t).unwrap().step == 1 {
                    "up"
                } else {
                    "down"
                };
                let _ = post.set_attribute("data-loop", direction);
                label.push_str(&format!(", moves {direction} when the free tick rises"));
            } else {
                let _ = post.remove_attribute("data-loop");
            }
            let _ = post.set_attribute("aria-label", &label);
            let _ = post.set_attribute(
                "aria-pressed",
                if board.selected == Some(t) {
                    "true"
                } else {
                    "false"
                },
            );
        }
        let mut status = match puzzle.free().count_ones() {
            0 => "Unique · all 7 gaps forced".to_owned(),
            n => {
                let mut text = format!(
                    "Compatible · {n} free loop{}",
                    if n == 1 { "" } else { "s" }
                );
                if forced != 0 {
                    text.push_str(" · forced:");
                    for t in 0..15 {
                        if forced & (1 << t) != 0 {
                            text.push_str(&format!(" {t}"));
                        }
                    }
                }
                text
            }
        };
        if self.invalid {
            status.insert_str(0, "Invalid pins; showing reset. ");
        }
        self.status.set_text_content(Some(&status));
        let trade = match board.selected {
            Some(t) if board.pins(t) => format!("Release {t} · badges count loops left"),
            Some(t) => format!("Measure {t} · badges count loops left"),
            None => match board.receipt {
                Some((t, predicted, measured)) if predicted == measured => {
                    format!("Tick {t} matched · measured {measured}")
                }
                Some((t, predicted, measured)) => {
                    format!("Tick {t} · proposed {predicted}, measured {measured}")
                }
                None if board.active.is_some() => "Drag a circle · tap to trade".to_owned(),
                None => "Trade a square pin for a round gap".to_owned(),
            },
        };
        self.trade.set_text_content(Some(&trade));
        let _ = self
            .loops
            .toggle_attribute_with_force("hidden", board.active.is_none());
        if let Some(t) = board.active {
            if puzzle.free() != self.listed {
                self.listed = puzzle.free();
                self.focus.set_text_content(None);
                let document = self.focus.owner_document().unwrap();
                for anchor in board.anchors() {
                    let option = document.create_element("option").unwrap();
                    option.set_text_content(Some(&anchor.to_string()));
                    let _ = self.focus.append_child(&option);
                }
            }
            self.focus.set_value(&t.to_string());
            let height = puzzle.height(t);
            self.slider.set_value_as_number(height as f64);
            self.value.set_text_content(Some(&height.to_string()));
        }
    }

    pub fn place(&mut self, matrix: &[f32; 16], width: f32, height: f32) {
        for (t, post) in self.posts.iter().enumerate() {
            let mut tip = self.board.tip(t).map(|v| v as f32);
            let Some([x, y]) = project(matrix, tip) else {
                let _ = post.set_attribute("style", "display:none");
                continue;
            };
            // Follow one projected unit per step, but leave enough finger
            // travel for a deliberate lift even when looking straight down.
            tip[1] += UNIT as f32;
            self.pixels[t] = project(matrix, tip)
                .map_or(0., |p| (p[1] - y).abs() * height / 2.)
                .max(20.);
            let x = (1. + x) * width / 2.;
            let y = (1. - y) * height / 2.;
            let _ = post.set_attribute("style", &format!("transform:translate({x:.1}px,{y:.1}px)"));
        }
    }
}

fn change(app: &Rc<RefCell<App>>, update: impl FnOnce(&mut Controls)) {
    {
        let mut page = app.borrow_mut();
        let controls = &mut page.gaps;
        update(controls);
        controls.invalid = false;
        controls.link.set_value(&controls.board.encode());
        page.stale = true;
        page.unaddressed = true;
    }
    schedule(app);
}

pub(super) fn bind(app: &Rc<RefCell<App>>, document: &Document) -> Result<(), JsValue> {
    let controls = &app.borrow().gaps;
    let reset = app.clone();
    listen(
        &element(document, "reset-gaps")?.into(),
        "click",
        move |_: Event| {
            change(&reset, |c| c.board = Board::default());
            reset.borrow_mut().gaps.dragging = None;
        },
    )?;
    let select = app.clone();
    listen(&controls.focus, "input", move |_: Event| {
        change(&select, |c| c.board.active = c.focus.value().parse().ok());
    })?;
    let lift = app.clone();
    listen(&controls.slider, "input", move |_: Event| {
        change(&lift, |c| {
            if let Some(t) = c.board.active {
                let pull = c.board.pull(t).unwrap();
                let delta = c.slider.value_as_number() as i16 - c.board.puzzle.height(t) as i16;
                c.board.apply(pull, delta);
            }
        });
    })?;
    for (t, post) in controls.posts.iter().enumerate() {
        let keys = app.clone();
        listen(post, "keydown", move |e: KeyboardEvent| {
            let delta = match e.key().as_str() {
                "ArrowUp" => 1,
                "ArrowDown" => -1,
                _ => return,
            };
            let Some(pull) = keys.borrow().gaps.board.pull(t) else {
                return;
            };
            e.prevent_default();
            e.stop_propagation();
            change(&keys, |c| c.board.apply(pull, delta));
        })?;
        let start = app.clone();
        let target = post.clone();
        listen(post, "pointerdown", move |e: PointerEvent| {
            let c = &mut start.borrow_mut().gaps;
            c.moved = false;
            if e.is_primary()
                && e.button() == 0
                && let Some(pull) = c.board.pull(t)
            {
                let _ = target.set_pointer_capture(e.pointer_id());
                c.dragging = Some((e.client_y(), pull, c.pixels[t]));
            }
        })?;
        let drag = app.clone();
        listen(post, "pointermove", move |e: PointerEvent| {
            if !e.is_primary() || e.buttons() != 1 {
                return;
            }
            let (pull, delta) = {
                let c = &mut drag.borrow_mut().gaps;
                let Some((y, pull, pixels)) = c.dragging else {
                    return;
                };
                let delta = ((y - e.client_y()) as f32 / pixels).round() as i16;
                // A drag against the end stop must not spend a measurement.
                c.moved |= delta != 0;
                if i64::from(pull.target(delta)) == c.board.puzzle.height(pull.anchor) {
                    return;
                }
                (pull, delta)
            };
            change(&drag, |c| c.board.apply(pull, delta));
        })?;
        let end = app.clone();
        listen(post, "lostpointercapture", move |_: Event| {
            end.borrow_mut().gaps.dragging = None;
        })?;
        let pick = app.clone();
        listen(post, "click", move |_: Event| {
            if !std::mem::take(&mut pick.borrow_mut().gaps.moved) {
                change(&pick, |c| c.board.pick(t));
            }
        })?;
    }
    Ok(())
}

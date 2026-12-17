//! Pin actual arrivals once. Re-rank only when their positions can change;
//! orbit and cuts only reproject the two groups.

use super::{App, Document, Element, Event, HtmlInputElement, JsCast, JsValue, Readout, Source};
use super::{HtmlSelectElement, element, listen, schedule};
use crate::scene::Group;
use crate::scene::neighbors::{Motion, Nearest, Screen, Tie, at};
use std::cell::{OnceCell, RefCell};
use std::fmt::Write;
use std::rc::Rc;

pub(super) struct Pins {
    deal: Option<(Source, bool, usize)>,
    groups: Option<(Group, Nearest)>,
    next: Element,
    link: HtmlInputElement,
    button: Element,
    report: Readout,
    gauge: Element,
    ray: HtmlSelectElement,
    step: HtmlInputElement,
    percent: Readout,
    boundary: OnceCell<(Motion, Option<Tie>)>,
    paths: [Element; 4],
    data: [String; 4],
    reading: String,
    pub radius: f32,
    pub aiming: bool,
}

pub(super) fn bind(app: &Rc<RefCell<App>>, document: &Document) -> Result<(), JsValue> {
    let choose = app.clone();
    let button = app.borrow().neighbors.button.clone();
    listen(&button, "click", move |_: Event| {
        let mut page = choose.borrow_mut();
        page.cancel_pick();
        let pins = &mut page.neighbors;
        if pins.deal.is_none() {
            return;
        }
        pins.aim(!pins.aiming);
    })?;
    for id in ["pin-ray", "pin-step"] {
        let app = app.clone();
        listen(&element(document, id)?.into(), "input", move |_: Event| {
            if id == "pin-ray" {
                let mut page = app.borrow_mut();
                let pins = &mut page.neighbors;
                pins.boundary.take();
                if pins.ray.value() == "off" {
                    pins.step.set_value("100");
                }
            }
            schedule(&app);
        })?;
    }
    for id in ["repin", "next-dot", "clear-dot"] {
        let app = app.clone();
        let button = element(document, id)?;
        listen(&button, "click", move |_: Event| {
            {
                let page = &mut *app.borrow_mut();
                let pins = &mut page.neighbors;
                let Some((_, fresh)) = pins.groups else {
                    return;
                };
                match id {
                    "repin" => pins.set(Some((fresh.group, fresh))),
                    "next-dot" => pins.pin(&page.scene.points, fresh.next_here),
                    _ => pins.set(None),
                }
                page.unaddressed = true;
            }
            schedule(&app);
        })?;
    }
    Ok(())
}

impl Pins {
    pub fn new(document: &Document) -> Result<Self, JsValue> {
        let get = |id| element(document, id);
        Ok(Self {
            deal: None,
            groups: None,
            link: get("neighbors")?.dyn_into()?,
            button: get("choose-dot")?,
            next: get("next-dot")?,
            report: Readout::new(get("retained")?),
            gauge: get("radius-gauge")?,
            ray: get("pin-ray")?.dyn_into()?,
            step: get("pin-step")?.dyn_into()?,
            percent: Readout::new(get("pin-percent")?),
            boundary: OnceCell::new(),
            paths: [
                get("threads")?,
                get("pin-diamonds")?,
                get("nearest")?,
                get("anchor")?,
            ],
            data: Default::default(),
            reading: String::new(),
            radius: 0.,
            aiming: false,
        })
    }

    pub fn aim(&mut self, on: bool) {
        if self.aiming != on {
            self.aiming = on;
            let _ = self
                .button
                .set_attribute("aria-pressed", if on { "true" } else { "false" });
            self.button
                .set_text_content(Some(if on { "Cancel" } else { "Select point" }));
        }
    }

    fn pin(&mut self, points: &[f32], center: usize) {
        let fresh = Group::nearest(points, center);
        self.set(Some((fresh.group, fresh)));
    }

    fn set(&mut self, groups: Option<(Group, Nearest)>) {
        self.aim(false);
        self.boundary.take();
        self.ray.set_value("off");
        self.step.set_value("100");
        self.step.set_disabled(true);
        self.groups = groups;
        self.link
            .set_value(&groups.map_or_else(String::new, |(held, _)| held.encode()));
        if groups.is_none() {
            self.report.show("");
            for path in &self.paths {
                let _ = path.remove_attribute("d");
            }
        }
    }

    pub fn update(&mut self, deal: Option<(Source, bool, usize)>, points: &[f32], linked: bool) {
        if linked {
            // The link already supplied the ray and travel. A manual
            // repin, in contrast, starts a new measurement at rest.
            if let Some(g) = deal.and_then(|(_, _, count)| Group::decode(&self.link.value(), count))
            {
                self.aim(false);
                self.boundary.take();
                self.groups = Some((g, Group::nearest(points, g.center)));
            } else {
                self.set(None);
            }
        } else if self.deal != deal && (self.groups.is_some() || self.aiming) {
            self.set(None);
        } else if let Some((held, fresh)) = &mut self.groups {
            self.boundary.take();
            *fresh = Group::nearest(points, held.center);
        }
        self.deal = deal;
    }

    // Reserve the observer and both ends of a limiting comparison before
    // placing labels. Nearby turns can project to the same pixel.
    pub fn draw(
        &mut self,
        points: &[f32],
        playing: bool,
        screen: Screen<'_>,
        reserved: &mut Vec<[f32; 4]>,
    ) {
        let Some((held, fresh)) = self.groups.as_ref() else {
            return;
        };
        let count = fresh.count_here;
        let _ = self
            .next
            .toggle_attribute_with_force("disabled", count == 1);
        let outside = fresh.outside(points, held);
        let (reach, changes) = held.measure(points);
        let ray = self.ray.selected_index() > 0;
        let (motion, trial) = if ray && !playing && reach <= outside {
            *self.boundary.get_or_init(|| {
                let motion = match self.ray.value().as_str() {
                    "x" => Motion::Ray([1., 0., 0.]),
                    "-x" => Motion::Ray([-1., 0., 0.]),
                    "y" => Motion::Ray([0., 1., 0.]),
                    "-y" => Motion::Ray([0., -1., 0.]),
                    "z" => Motion::Ray([0., 0., 1.]),
                    "-z" => Motion::Ray([0., 0., -1.]),
                    "loop" => Motion::LoopXY,
                    _ => Motion::Shortest,
                };
                (motion, held.first_tie(points, motion))
            })
        } else {
            (Motion::Shortest, None)
        };
        let moving = trial.filter(|t| t.distance > 0.);
        let looping = matches!(motion, Motion::LoopXY);
        if self.step.disabled() == moving.is_some() {
            self.step.set_disabled(moving.is_none());
        }
        let mut frame = PinFrame {
            held,
            fresh: &fresh.group,
            center: screen.visible(at(points, held.center)).map(|(p, _)| p),
            changes: changes.as_ref().map(|ds| ds.as_slice()),
            reach,
            outside,
            moving,
            loop_radius: None,
        };
        let text = &mut self.reading;
        text.clear();
        if let Some(tie) = moving {
            let percent = self.step.value_as_number();
            let _ = write!(text, "{percent}%");
            self.percent.show(text);
            text.clear();
            frame.travel(text, points, &screen, tie, percent, looping);
        } else {
            frame.rest(text, count, playing, ray, trial, looping);
        }
        self.report.show(text);
        // One linear ruler from zero to the farther stop. A coincidence
        // at zero puts both marks at the left, not at opposite ends.
        let span = frame.reach.max(frame.outside);
        let pos = |r| if span == 0. { 0. } else { 100. * r / span };
        text.clear();
        let _ = write!(
            text,
            "--gold:{:.2}%;--out:{:.2}%",
            pos(frame.reach),
            pos(frame.outside)
        );
        let _ = self.gauge.set_attribute("style", text);
        self.data.iter_mut().for_each(String::clear);
        frame.draw_paths(&mut self.data, points, &screen, reserved);
        for (path, data) in self.paths.iter().zip(&self.data) {
            let _ = path.set_attribute("d", data);
        }
    }
}

struct PinFrame<'a> {
    held: &'a Group,
    fresh: &'a Group,
    center: Option<[f32; 2]>,
    changes: Option<&'a [f32]>,
    reach: f64,
    outside: f64,
    moving: Option<Tie>,
    loop_radius: Option<f64>,
}

impl PinFrame<'_> {
    fn travel(
        &mut self,
        text: &mut String,
        points: &[f32],
        screen: &Screen<'_>,
        tie: Tie,
        percent: f64,
        looping: bool,
    ) {
        let t = percent / 100.;
        let (p, a, b) = tie.trial(points, self.held.center, t);
        self.center = screen.visible(p.map(|x| x as f32)).map(|(p, _)| p);
        let hidden = if self.center.is_none() {
            " (hidden)"
        } else {
            ""
        };
        let state = if t < 1. {
            "Safe"
        } else if t == 1. {
            "Tie · no radius"
        } else {
            "Outsider closer"
        };
        if looping {
            let radius = t * tie.distance;
            self.loop_radius = Some(radius);
            let [x, y, _] = tie.shift;
            let phase = y.atan2(tie.distance - x).to_degrees().rem_euclid(360.);
            let _ = writeln!(text, "Loop radius {radius:.3e}{hidden} · {phase:.1}°");
            let _ = write!(text, "Tangent R {:.3e}", tie.distance);
        } else {
            let _ = writeln!(
                text,
                "Pin {}{hidden} · gap at rest {:.3e}",
                self.held.center,
                self.outside - self.reach
            );
            let _ = write!(text, "First tie at {:.3e}", tie.distance);
        }
        let _ = write!(
            text,
            " · gold {} vs outsider {}\n{percent}% · {state}\nRanges {a:.5} vs {b:.5}",
            tie.gold, tie.outsider
        );
        (self.reach, self.outside) = (a, b);
    }

    fn rest(
        &self,
        text: &mut String,
        count: usize,
        playing: bool,
        ray: bool,
        trial: Option<Tie>,
        looping: bool,
    ) {
        let kept = self
            .held
            .others
            .iter()
            .filter(|i| self.fresh.others.contains(i))
            .count();
        let note = if self.center.is_some() {
            ""
        } else {
            " (hidden)"
        };
        let nearest = self.fresh.initial_reach().unwrap();
        let Self { reach, outside, .. } = self;
        let _ = writeln!(
            text,
            "Arrival {}{note} · tracks here in 3D: {count}\n{kept}/8 still nearest\nFarthest from pin: gold {reach:.3}, blue {nearest:.3}\nNearest outsider: {outside:.3}",
            self.held.center
        );
        self.show_changes(text);
        let gap = outside - reach;
        show_gap(text, gap);
        if playing && ray {
            text.push_str("\nStop Rate to move the pin");
        } else if let Some(tie) = trial {
            let _ = write!(
                text,
                "\nTied at start · gold {} vs outsider {}",
                tie.gold, tie.outsider
            );
        } else if ray && gap > 0. {
            text.push_str(if looping {
                "\nSafe at every loop radius"
            } else {
                "\nSafe along the entire ray · no tie"
            });
        } else if ray {
            text.push_str("\nPin nearest now to try a move");
        }
    }

    fn show_changes(&self, text: &mut String) {
        let Some(changes) = self.changes else {
            text.push_str("Pin nearest now to compare 3D distances");
            return;
        };
        // Suppress signed zero at the precision of the readout. Use
        // differences, not ratios: distinct arrivals can coincide.
        let changes = changes
            .iter()
            .map(|&d| if d.abs() < 0.00005 { 0. } else { d });
        let lo = changes.clone().fold(f32::INFINITY, f32::min);
        let hi = changes.fold(f32::NEG_INFINITY, f32::max);
        if lo == 0. && hi == 0. {
            text.push_str("3D distance change since pin: 0.0000");
        } else {
            let _ = write!(text, "3D distance change since pin: {lo:+.4} to {hi:+.4}");
        }
    }

    fn draw_paths(
        &self,
        [lines, carried, rings, anchor]: &mut [String; 4],
        points: &[f32],
        screen: &Screen<'_>,
        reserved: &mut Vec<[f32; 4]>,
    ) {
        let pixel = |i| screen.visible(at(points, i)).map(|(p, _)| p);
        let mut reserve = |x, y| reserved.push([x - 10., y - 10., x + 10., y + 10.]);
        let Self {
            held,
            fresh,
            center,
            moving,
            changes,
            loop_radius,
            ..
        } = *self;
        if let Some(radius) = loop_radius {
            draw_loop(anchor, screen, at(points, held.center), radius);
        } else if moving.is_some()
            && let (Some([x, y]), Some([a, b])) = (pixel(held.center), center)
        {
            let _ = write!(anchor, "M{x:.1} {y:.1}L{a:.1} {b:.1}");
        }
        for (j, &i) in held.others.iter().enumerate() {
            if moving.is_some_and(|t| t.gold != i) {
                continue;
            }
            if let Some([x, y]) = pixel(i) {
                if moving.is_some() {
                    reserve(x, y);
                }
                if let Some([a, b]) = center {
                    let _ = write!(lines, "M{a:.1} {b:.1}L{x:.1} {y:.1}");
                    if moving.is_none()
                        && let Some(ds) = changes
                        && ds[j].abs() >= 0.00005
                    {
                        chevron(lines, [a, b], [x, y], ds[j].signum());
                    }
                }
                let _ = write!(carried, "M{x:.1} {y:.1}m0 -4l4 4l-4 4l-4 -4z");
            }
        }
        let marked = moving.as_ref().map_or(fresh.others.as_slice(), |t| {
            std::slice::from_ref(&t.outsider)
        });
        for &i in marked {
            if let Some([x, y]) = pixel(i) {
                if moving.is_some() {
                    reserve(x, y);
                    if let Some([a, b]) = center {
                        let _ = write!(rings, "M{a:.1} {b:.1}L{x:.1} {y:.1}");
                    }
                }
                let _ = write!(rings, "M{x:.1} {y:.1}m-6 0a6 6 0 1 0 12 0a6 6 0 1 0 -12 0");
            }
        }
        if let Some([x, y]) = center {
            reserve(x, y);
            let _ = write!(
                anchor,
                "M{x:.1} {y:.1}m-9 0a9 9 0 1 0 18 0a9 9 0 1 0 -18 0M{x:.1} {y:.1}m-4 0h8m-4 -4v8"
            );
        }
    }
}

fn show_gap(text: &mut String, gap: f64) {
    if gap == 0. {
        text.push_str("\nNo radius · outsider tied with gold");
        return;
    }
    let result = if gap > 0. {
        "Radius fits · gap"
    } else {
        "No radius · outsider closer by"
    };
    let margin = gap.abs();
    if margin < 0.0001 {
        let _ = write!(text, "\n{result} {margin:.2e}");
    } else {
        let _ = write!(text, "\n{result} {margin:.4}");
    }
}

// Sample only the drawing; the bound and witness use the entire circle.
fn draw_loop(path: &mut String, screen: &Screen<'_>, [x, y, z]: [f32; 3], radius: f64) {
    if radius == 0. {
        return;
    }
    let mut pen = 'M';
    for i in 0..=96 {
        let (s, c) = (std::f64::consts::TAU * f64::from(i) / 96.).sin_cos();
        let p = [x + (radius * (1. - c)) as f32, y + (radius * s) as f32, z];
        if let Some(([a, b], _)) = screen.visible(p) {
            let _ = write!(path, "{pen}{a:.1} {b:.1}");
            pen = 'L';
        } else {
            pen = 'M';
        }
    }
    if let Some(([a, b], _)) = screen.visible([x, y, z]) {
        let _ = write!(path, "M{a:.1} {b:.1}m-3 0a3 3 0 1 0 6 0a3 3 0 1 0 -6 0");
    }
}

// Point along the projected spoke for stretch, back toward the pin for
// contraction. Keep short spokes clear of the pin and neighbor glyphs.
fn chevron(path: &mut String, [a, b]: [f32; 2], [x, y]: [f32; 2], sign: f32) {
    let span = (x - a).hypot(y - b);
    if span < 28. {
        return;
    }
    let (u, v) = (sign * (x - a) / span, sign * (y - b) / span);
    let (m, n) = ((a + x) / 2., (b + y) / 2.);
    let _ = write!(
        path,
        "M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}",
        m - 3. * u - 4. * v,
        n - 3. * v + 4. * u,
        m + 3. * u,
        n + 3. * v,
        m - 3. * u + 4. * v,
        n - 3. * v - 4. * u,
    );
}

impl App {
    pub(super) fn pin_dot(&mut self, x: i32, y: i32) {
        let screen = Screen {
            matrix: &self.projection(),
            size: [
                self.canvas.client_width() as f32,
                self.canvas.client_height() as f32,
            ],
            knife: self.knife(),
        };
        let points = &self.scene.points;
        if let Some(id) = screen.pick(points, [x as f32, y as f32], self.neighbors.radius) {
            self.neighbors.pin(points, id);
            self.unaddressed = true;
        }
    }
}

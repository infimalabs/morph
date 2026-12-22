use super::{
    Document, Element, Event, HtmlInputElement, HtmlSelectElement, JsCast, JsValue, element, listen,
};
use crate::scene::shadows::{Clock, Ellipse, Grab, Launch, Projected, Reading, orthogonal_phase};
use std::fmt::Write;

#[derive(Clone)]
pub(super) struct Controls {
    pub tick: HtmlInputElement,
    pub phase: HtmlInputElement,
    pub schedule: HtmlSelectElement,
    labels: Labels,
    swap: Element,
    drawing: Drawing,
    flip: Element,
    pub shape: [HtmlInputElement; 5],
    plotted: Option<Launch>,
    ellipses: Option<[Ellipse; 2]>,
    projected: Option<Projected>,
}

#[derive(Clone)]
struct Labels {
    shape: [Element; 5],
    tick: Element,
    phase: Element,
    word: [Element; 3],
    lesson: Element,
    forecast: Element,
    other_z: [Element; 2],
}

impl Labels {
    fn new(document: &Document) -> Result<Self, JsValue> {
        let get = |id| element(document, id);
        Ok(Self {
            shape: [
                get("scalar-out")?,
                get("x-share-out")?,
                get("y-share-out")?,
                get("y-phase-out")?,
                get("z-phase-out")?,
            ],
            tick: get("tick-out")?,
            phase: get("phase-out")?,
            word: [get("past-steps")?, get("this-step")?, get("future-steps")?],
            lesson: get("shadow-lesson")?,
            forecast: get("swap-forecast")?,
            other_z: [get("alt-pair")?, get("alt-twin")?],
        })
    }
}

#[derive(Clone)]
struct Drawing {
    traces: [Element; 2],
    cursor: Element,
    faces: [Element; 2],
    handle: Element,
    instruction: Element,
    values: [[Element; 4]; 2],
}

impl Drawing {
    fn new(document: &Document) -> Result<Self, JsValue> {
        let get = |id| element(document, id);
        Ok(Self {
            traces: [get("pair-trace")?, get("twin-trace")?],
            cursor: get("selected-tick")?,
            faces: [get("pair-face")?, get("twin-face")?],
            handle: get("phase-tip")?,
            instruction: get("phase-instruction")?,
            values: [
                [
                    get("pair-power")?,
                    get("pair-radius")?,
                    get("pair-z")?,
                    get("pair-lift")?,
                ],
                [
                    get("twin-power")?,
                    get("twin-radius")?,
                    get("twin-z")?,
                    get("twin-lift")?,
                ],
            ],
        })
    }
}

fn announce(field: &HtmlInputElement) {
    if let Ok(input) = Event::new("input") {
        let _ = field.dispatch_event(&input);
    }
}

// A swap back to either preset recovers its short link. Only an edited
// schedule needs all 24 letters in the address.
pub(super) fn select(pick: &HtmlSelectElement, name: &str) {
    match Clock::parse(name).unwrap_or(Clock::PLASTIC) {
        Clock::PLASTIC => pick.set_value("plastic"),
        Clock::RETURN => pick.set_value("circuit"),
        clock => {
            let edited = pick.query_selector("[disabled]").unwrap().unwrap();
            let _ = edited.set_attribute("value", clock.steps());
            pick.set_value(clock.steps());
        }
    }
}

impl Controls {
    pub fn new(document: &Document) -> Result<Self, JsValue> {
        let get = |id| element(document, id);
        let tick: HtmlInputElement = get("tick")?.dyn_into()?;
        let phase: HtmlInputElement = get("phase")?.dyn_into()?;
        let schedule: HtmlSelectElement = get("schedule")?.dyn_into()?;
        let input = |id| {
            get(id)?
                .dyn_into::<HtmlInputElement>()
                .map_err(JsValue::from)
        };
        let shape = [
            input("scalar")?,
            input("x-share")?,
            input("y-share")?,
            input("y-phase")?,
            input("z-phase")?,
        ];
        for (field, value) in shape.iter().zip(Launch::default().shape) {
            field.set_value_as_number(value);
            field.set_default_value(&field.value());
        }
        let swap = bind_clock(document, &tick, &schedule)?;
        let flip = bind_shape(document, &shape, &phase)?;
        bind_presets(document, &shape, &tick, &phase, &schedule)?;
        Ok(Self {
            tick,
            phase,
            schedule,
            shape,
            labels: Labels::new(document)?,
            swap,
            flip,
            drawing: Drawing::new(document)?,
            plotted: None,
            ellipses: None,
            projected: None,
        })
    }
}

fn bind_clock(
    document: &Document,
    tick: &HtmlInputElement,
    schedule: &HtmlSelectElement,
) -> Result<Element, JsValue> {
    let get = |id| element(document, id);
    for (id, delta) in [("previous-tick", -1.), ("next-tick", 1.)] {
        let tick = tick.clone();
        listen(&get(id)?.into(), "click", move |_: Event| {
            tick.set_value_as_number(tick.value_as_number() + delta);
            announce(&tick);
        })?;
    }
    let swap = get("swap-tick")?;
    let step = tick.clone();
    let pick = schedule.clone();
    listen(&swap, "click", move |_: Event| {
        let clock = Clock::parse(&pick.value()).unwrap();
        // A second click can arrive before the redraw disables Swap.
        let Some(index) = (step.value_as_number() as usize).checked_sub(1) else {
            return;
        };
        select(&pick, clock.swapped(index).steps());
        announce(&step);
    })?;
    Ok(swap)
}

fn bind_shape(
    document: &Document,
    shape: &[HtmlInputElement; 5],
    phase: &HtmlInputElement,
) -> Result<Element, JsValue> {
    let get = |id| element(document, id);
    let flip = get("flip-lift")?;
    let lift = shape[0].clone();
    listen(&flip, "click", move |_: Event| {
        lift.set_value_as_number(-lift.value_as_number());
        announce(&lift);
    })?;
    let angle = phase.clone();
    let current = shape.clone();
    listen(&get("orthogonal")?.into(), "click", move |_: Event| {
        let power = current.each_ref().map(HtmlInputElement::value_as_number);
        angle.set_value_as_number(orthogonal_phase(power));
        announce(&angle);
    })?;
    Ok(flip)
}

fn bind_presets(
    document: &Document,
    shape: &[HtmlInputElement; 5],
    tick: &HtmlInputElement,
    phase: &HtmlInputElement,
    schedule: &HtmlSelectElement,
) -> Result<(), JsValue> {
    let get = |id| element(document, id);
    for (id, launch) in [
        ("reset-shadows", Launch::default()),
        ("detector-pair", Launch::DETECTOR),
    ] {
        let fields = shape.clone();
        let reset = (tick.clone(), phase.clone(), schedule.clone());
        listen(&get(id)?.into(), "click", move |_: Event| {
            for (field, value) in fields.iter().zip(launch.shape) {
                field.set_value_as_number(value);
            }
            reset.0.set_value_as_number(launch.tick as f64);
            reset.1.set_value_as_number(launch.phase);
            select(&reset.2, launch.clock.steps());
            announce(&reset.0);
        })?;
    }
    Ok(())
}

impl Controls {
    pub fn read(&self) -> Launch {
        Launch {
            phase: self.phase.value_as_number(),
            tick: self.tick.value_as_number() as usize,
            clock: Clock::parse(&self.schedule.value()).unwrap(),
            shape: self.shape.each_ref().map(HtmlInputElement::value_as_number),
        }
    }

    pub fn show(&mut self, launch: Launch, readings: [Reading; 2]) {
        self.ellipses = Some(readings.map(|r| r.ellipse));
        // The same two traces serve every tick of this launch.
        let start = Launch { tick: 0, ..launch };
        if self.plotted != Some(start) {
            self.plotted = Some(start);
            let trace = start.trace();
            let mut path = String::with_capacity(520);
            for (i, target) in self.drawing.traces.iter().enumerate() {
                path.clear();
                for (row, zero, scale) in [(0, 33., 29.), (1, 54., 14.)] {
                    for (tick, pair) in trace.iter().enumerate() {
                        let op = if tick == 0 { 'M' } else { 'L' };
                        let y = zero - scale * pair[i][row];
                        let _ = write!(path, "{op}{} {y:.2}", tick * 10);
                    }
                }
                let _ = target.set_attribute("d", &path);
            }
        }
        let _ = self
            .drawing
            .cursor
            .set_attribute("transform", &format!("translate({} 0)", launch.tick * 10));
        self.labels
            .tick
            .set_text_content(Some(&format!("Tick {} / 24", launch.tick)));
        self.labels
            .phase
            .set_text_content(Some(&format!("{:.2}°", launch.phase)));
        let (past, future) = launch.clock.steps().split_at(launch.tick);
        let (before, last) = past.split_at(past.len().saturating_sub(1));
        for (span, text) in self.labels.word.iter().zip([before, last, future]) {
            span.set_text_content(Some(text));
        }
        self.swap.set_text_content(Some(match last {
            "T" => "Swap T → G",
            "G" => "Swap G → T",
            _ => "Swap step",
        }));
        for (button, disabled) in [
            (&self.swap, past.is_empty()),
            (&self.flip, launch.shape[0] == 0.),
        ] {
            if disabled {
                let _ = button.set_attribute("disabled", "");
            } else {
                let _ = button.remove_attribute("disabled");
            }
        }
        // Distinct radii can both fall below the last decimal place.
        let number = |value: f64| {
            if value == 0. {
                "0.0000".to_owned()
            } else if !(0.001..1000.).contains(&value.abs()) {
                format!("{value:.2e}")
            } else {
                format!("{value:.4}")
            }
        };
        if let Some(index) = launch.tick.checked_sub(1) {
            let _ = self.labels.forecast.remove_attribute("hidden");
            for (out, reading) in self.labels.other_z.iter().zip(readings) {
                out.set_text_content(Some(&number(launch.clock.swapped_z(index, reading.q))));
            }
        } else {
            let _ = self.labels.forecast.set_attribute("hidden", "");
        }
        let radii = readings.map(|reading| number(reading.radius));
        let comparison = match (radii[0] == radii[1], launch.tick == 0) {
            (true, true) => "Starting radii match at this precision. Press + to mix the channels.",
            (true, false) => "Radii match at this tick. That alone does not predict the next tick.",
            (false, true) => {
                "Starting radii already differ. Choose Detector pair for a matched start."
            }
            (false, false) => {
                "Radii differ after mixing. These are measurements of the current states."
            }
        };
        self.labels.lesson.set_text_content(Some(comparison));
        for (i, out) in self.labels.shape.iter().enumerate() {
            let value = launch.shape[i];
            let text = if i < 3 {
                format!("{value:.4}")
            } else {
                format!("{value:.2}°")
            };
            out.set_text_content(Some(&text));
        }
        for (([power, radius, z, lift], reading), shown_radius) in
            self.drawing.values.iter().zip(readings).zip(&radii)
        {
            radius.set_text_content(Some(shown_radius));
            for (out, value) in [
                (power, reading.power),
                (z, reading.q[2]),
                (lift, reading.scalar),
            ] {
                out.set_text_content(Some(&number(value)));
            }
        }
    }

    pub fn place(&mut self, matrix: &[f32; 16], size: [f32; 2]) {
        let projected = self.ellipses.unwrap().map(|e| e.project(matrix, size));
        for (face, ellipse) in self.drawing.faces.iter().zip(projected) {
            if let Some(e) = ellipse {
                let [a, b, c, d, x, y] = e.transform;
                let _ =
                    face.set_attribute("transform", &format!("matrix({a} {b} {c} {d} {x} {y})"));
            } else {
                let _ = face.set_attribute("transform", "scale(0)");
            }
        }
        let next = projected[0].filter(|p| p.editable());
        if let Some(p) = next {
            let [x, y] = p.tip;
            let _ = self
                .drawing
                .handle
                .set_attribute("transform", &format!("translate({x} {y})"));
        } else {
            let _ = self.drawing.handle.set_attribute("transform", "scale(0)");
        }
        if self.projected.is_some() != next.is_some() {
            self.drawing
                .instruction
                .set_text_content(Some(if next.is_some() {
                    "Drag the cyan ring to turn the launch."
                } else {
                    "Use Phase. Orbit only turns the view."
                }));
        }
        self.projected = next;
    }

    pub fn grab(&self, at: [i32; 2]) -> Option<Grab> {
        self.projected?.grab(self.phase.value_as_number(), at)
    }
}

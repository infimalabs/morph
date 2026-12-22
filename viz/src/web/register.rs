//! Project the two editable tips and their candidate destinations through
//! the same lens as the bases. Pointer positions are in CSS pixels.
use super::{
    Document, Element, Event, HtmlInputElement, JsCast, JsValue, element, listen, project,
};
use crate::scene::register::{Grab, ORIGINS, PROBES, Study};
use crate::scene::registration::{Beacon, Estimate, GROWTH, dot};
use std::cell::Cell;
use std::fmt::Write;
use std::rc::Rc;

pub(super) struct Controls {
    previous: Cell<Option<Study>>,
    pub reads: HtmlInputElement,
    pub carried: HtmlInputElement,
    pub stations: HtmlInputElement,
    pub start: [[HtmlInputElement; 3]; 2],
    weights: [HtmlInputElement; 3],
    cutoff: HtmlInputElement,
    mix: HtmlInputElement,
    readout: Readouts,
    overlay: Overlay,
}

struct Readouts {
    mix_out: Element,
    limit: Element,
    scores: [Element; 3],
    rules: [Element; 2],
    comparison: Element,
    count: Element,
    reports: [Element; 2],
}

impl Readouts {
    fn new(document: &Document) -> Result<Self, JsValue> {
        let get = |id| element(document, id);
        Ok(Self {
            mix_out: get("receiver-out")?,
            limit: get("cutoff-out")?,
            scores: [get("sent-score")?, get("copy-score")?, get("adapt-score")?],
            rules: [get("sent-rule")?, get("adapt-rule")?],
            comparison: get("alarm-comparison")?,
            count: get("reads-out")?,
            reports: [get("reports-s")?, get("reports-r")?],
        })
    }
}

fn alarm_comparison(
    original: Option<bool>,
    copied: Option<bool>,
    adapted: Option<bool>,
) -> &'static str {
    match (original, copied, adapted) {
        (Some(false), Some(true), Some(false)) => {
            "Copying gives a false alarm. Adapting the weights keeps it off."
        }
        (Some(true), Some(false), Some(true)) => {
            "Copying misses the alarm. Adapting the weights keeps it on."
        }
        (Some(a), Some(b), Some(c)) if a == b && a == c => {
            "All three agree on this sample. That does not make copying safe."
        }
        (Some(_), Some(_), Some(_)) => {
            "The adapted reading does not reproduce this alarm; check the frame and scores."
        }
        _ => "A score is too close to the displayed limit to compare confidently.",
    }
}

struct Overlay {
    tips: [Element; 3],
    volumes: [Element; 3],
    outlines: [Element; 3],
    paths: [Element; 4],
}

impl Overlay {
    fn new(document: &Document) -> Result<Self, JsValue> {
        let get = |id| element(document, id);
        Ok(Self {
            tips: [get("sent-tip")?, get("image-tip")?, get("rival-tip")?],
            volumes: [
                get("sent-volume")?,
                get("image-volume")?,
                get("rival-volume")?,
            ],
            outlines: [get("sent-rim")?, get("image-rim")?, get("rival-rim")?],
            paths: [
                get("beacon")?,
                get("sent")?,
                get("first-map")?,
                get("other-map")?,
            ],
        })
    }
}

impl Controls {
    pub fn new(document: &Document) -> Result<Rc<Self>, JsValue> {
        let get = |id| element(document, id);
        let input = |id| {
            get(id)?
                .dyn_into::<HtmlInputElement>()
                .map_err(JsValue::from)
        };
        let controls = Rc::new(Self {
            previous: Cell::new(None),
            reads: input("reads")?,
            carried: input("carried")?,
            stations: input("stations")?,
            start: [
                [input("mark-x")?, input("mark-y")?, input("mark-z")?],
                [input("send-x")?, input("send-y")?, input("send-z")?],
            ],
            weights: [input("gain-x")?, input("gain-y")?, input("gain-z")?],
            cutoff: input("cutoff")?,
            mix: input("receiver")?,
            readout: Readouts::new(document)?,
            overlay: Overlay::new(document)?,
        });
        Self::bind(&controls, document)?;
        Ok(controls)
    }

    fn bind(controls: &Rc<Self>, document: &Document) -> Result<(), JsValue> {
        let get = |id| element(document, id);
        let filters = controls
            .weights
            .iter()
            .chain([&controls.cutoff, &controls.mix]);
        for input in filters {
            let reads = controls.reads.clone();
            listen(&input.clone().into(), "input", move |_: Event| {
                if let Ok(event) = Event::new("input") {
                    let _ = reads.dispatch_event(&event);
                }
            })?;
        }
        for (id, v) in ["send-ball", "send-sheet", "send-line", "send-dot"]
            .into_iter()
            .zip(PROBES)
        {
            let probe = controls.clone();
            listen(&get(id)?.into(), "click", move |_: Event| {
                probe.set(1, v);
                probe.announce();
            })?;
        }
        let growth = controls.clone();
        listen(&get("growth-mark")?.into(), "click", move |_: Event| {
            growth.set(0, GROWTH);
            growth.carried.set_checked(false);
            growth.announce();
        })?;
        let reset = controls.clone();
        listen(&get("reset-register")?.into(), "click", move |_: Event| {
            for input in reset.start.iter().flatten().chain(&reset.weights).chain([
                &reset.reads,
                &reset.cutoff,
                &reset.mix,
            ]) {
                input.set_value(&input.default_value());
            }
            reset.carried.set_checked(false);
            reset.stations.set_checked(false);
            reset.announce();
        })?;
        Ok(())
    }

    fn announce(&self) {
        if let Ok(event) = Event::new("input") {
            let _ = self.reads.dispatch_event(&event);
        }
    }

    pub fn owns(&self, input: &HtmlInputElement) -> bool {
        input == &self.reads
            || input == &self.carried
            || input == &self.stations
            || input == &self.cutoff
            || input == &self.mix
            || self.weights.contains(input)
            || self.start.iter().any(|row| row.contains(input))
    }

    pub fn set(&self, index: usize, value: [f64; 3]) {
        for (input, x) in self.start[index].iter().zip(value) {
            input.set_value_as_number(x);
        }
    }

    pub fn read(&self) -> Study {
        let [mark, arrow] = self
            .start
            .each_ref()
            .map(|row| row.each_ref().map(HtmlInputElement::value_as_number));
        let beacon = if self.carried.checked() {
            Beacon::Carried(mark)
        } else {
            Beacon::Fixed(mark)
        };
        let reads = self.reads.value_as_number() as usize;
        let mix = self.mix.value_as_number();
        let mut study = self
            .previous
            .take()
            .and_then(|old| old.reuse(beacon, arrow, reads, mix))
            .unwrap_or_else(|| Study::new(beacon, arrow, reads, mix));
        study.stations = self.stations.checked();
        study.weights = self
            .weights
            .each_ref()
            .map(HtmlInputElement::value_as_number);
        study.cutoff = self.cutoff.value_as_number();
        self.previous.set(Some(study));
        study
    }

    pub fn show(&self, study: &Study) {
        self.readout
            .count
            .set_text_content(Some(&format!("{} / 3", study.reads)));
        let mut text = String::new();
        for (i, out) in self.readout.reports.iter().enumerate() {
            text.clear();
            for pair in study.capture.reports {
                match pair {
                    Some(row) => {
                        let x = row[i];
                        if x.fract() == 0. {
                            let _ = write!(text, "{:>8}", x as i32);
                        } else if x.abs() < 0.001 {
                            let _ = write!(text, "{x:>8.1e}");
                        } else {
                            let _ = write!(text, "{x:>8.3}");
                        }
                    }
                    None => text.push_str("       —"),
                }
            }
            out.set_text_content(Some(&text));
        }
        for (output, probe) in self.overlay.volumes.iter().zip(study.probes()) {
            text.clear();
            match probe.map(|p| p.volume()) {
                None => {}
                Some(None) => text.push_str("≈ 0"),
                Some(Some(0.)) => text.push('0'),
                Some(Some(v)) if !(0.001..10000.).contains(&v) => {
                    let _ = write!(text, "{v:.2e}");
                }
                Some(Some(v)) => {
                    let _ = write!(text, "{v:.3}");
                }
            }
            output.set_text_content(Some(&text));
        }
        let [sender, first, other] = &self.overlay.tips;
        let mut show = |out: &Element, value: std::fmt::Arguments<'_>| {
            text.clear();
            let _ = text.write_fmt(value);
            out.set_text_content(Some(&text));
        };
        show(sender, format_args!("S  {:.3?}", study.arrow));
        match study.capture.estimate {
            Estimate::Rivals([a, b]) => {
                show(first, format_args!("R · A  {a:.2?}"));
                show(other, format_args!("R · B  {b:.2?}"));
            }
            Estimate::Located(v) => {
                show(first, format_args!("R  {v:.3?}"));
                other.set_text_content(Some("One map fits all three readings."));
            }
            Estimate::Carried => {
                first.set_text_content(Some("R unknown · the mark moves too."));
                other.set_text_content(Some("Turn off Carry mark."));
            }
            Estimate::Unresolved => {
                first.set_text_content(Some("R unknown · mark misses a direction."));
                other.set_text_content(Some("Move the gold mark or reset."));
            }
        }
        let readout = &self.readout;
        readout.mix_out.set_text_content(Some(&self.mix.value()));
        readout
            .limit
            .set_text_content(Some(&format!("≥ {:.2}", study.cutoff)));
        let [sent, copy, adapt] = &readout.scores;
        show(&readout.rules[0], format_args!("{:.0?}", study.weights));
        let mut record = |out: &Element, weights, sample| {
            let score = dot(weights, sample);
            let fires = score >= study.cutoff;
            let decision =
                (score == study.cutoff || (score - study.cutoff).abs() >= 0.0005).then_some(fires);
            let state = match decision {
                Some(true) => "ON",
                Some(false) => "off",
                None => "≈ limit",
            };
            show(out, format_args!("{score:.3}\n{state}"));
            decision
        };
        let original = record(sent, study.weights, study.arrow);
        if let (Estimate::Located(y), Some(map)) = (study.capture.estimate, &study.capture.transfer)
        {
            let weights = map.weights(study.weights);
            let copied = record(copy, study.weights, y);
            let adapted = record(adapt, weights, y);
            readout
                .comparison
                .set_text_content(Some(alarm_comparison(original, copied, adapted)));
            let shown = weights.map(|x| if x.abs() < 0.0005 { 0. } else { x });
            show(&readout.rules[1], format_args!("{shown:.3?}"));
        } else {
            copy.set_text_content(Some("—\n—"));
            adapt.set_text_content(Some("—\n—"));
            readout.rules[1].set_text_content(Some(match study.capture.estimate {
                Estimate::Rivals(_) => "Take reading 3",
                _ => "Not calibrated",
            }));
            readout.comparison.set_text_content(Some(
                "No calibrated map yet. Compare alarms only after locating R.",
            ));
        }
    }

    pub fn place(&self, study: &Study, matrix: &[f32; 16], size: [f32; 2]) {
        for (i, probe) in study.probes().into_iter().enumerate() {
            let origin = ORIGINS[usize::from(i == 0)];
            let rim = &self.overlay.outlines[i];
            if let Some([[x, y], [a, b], [c, d]]) =
                probe.and_then(|p| p.outline(origin, matrix, size))
            {
                // SVG arcs with a zero radius draw a straight line.
                let d = format!(
                    "M{x0} {y0}A{rx} {ry} {angle} 0 1 {x1} {y1}A{rx} {ry} {angle} 0 1 {x0} {y0}Z",
                    x0 = x + a,
                    y0 = y + b,
                    x1 = x - a,
                    y1 = y - b,
                    rx = a.hypot(b),
                    ry = c.hypot(d),
                    angle = b.atan2(a).to_degrees(),
                );
                let _ = rim.set_attribute("d", &d);
            } else {
                let _ = rim.remove_attribute("d");
            }
        }
        let [a, b] = study.destinations();
        let [mark, sent] = study.handles();
        let screen = |point| pixel(matrix, size, point);
        for (i, end) in [Some(mark), Some(sent), a, b].into_iter().enumerate() {
            let path = &self.overlay.paths[i];
            let origin = ORIGINS[usize::from(i == 1)];
            if let (Some([x, y]), Some([u, v])) = (screen(origin), end.and_then(screen)) {
                let _ = path.set_attribute("d", &format!("M{x:.1} {y:.1}L{u:.1} {v:.1}"));
            } else {
                let _ = path.remove_attribute("d");
            }
        }
    }
}

fn pixel(matrix: &[f32; 16], [w, h]: [f32; 2], point: [f32; 3]) -> Option<[f32; 2]> {
    let [x, y] = project(matrix, point)?;
    Some([(1. + x) * w * 0.5, (1. - y) * h * 0.5])
}

pub(super) fn grab(
    study: &Study,
    matrix: &[f32; 16],
    size: [f32; 2],
    at: [i32; 2],
) -> Option<Grab> {
    let mut nearest = 20.;
    let mut grab = None;
    for (i, point) in study.handles().into_iter().enumerate() {
        if let Some([x, y]) = pixel(matrix, size, point) {
            let distance = (x - at[0] as f32).hypot(y - at[1] as f32);
            if distance < nearest {
                nearest = distance;
                grab = Some(study.grab(i));
            }
        }
    }
    grab
}

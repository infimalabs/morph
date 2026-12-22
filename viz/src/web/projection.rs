//! One explicit capture at the current Stream position. Probe edits never
//! schedule a frame or ask the reader for the original samples.
use super::*;
use morph::moment::{Gram, Transitions};

const DIRECTIONS: [(&str, i64, i64); 4] = [
    ("x", 1, 0),
    ("y", 0, 1),
    ("sum", 1, 1),
    ("difference", 1, -1),
];

struct Energy {
    whole: u128,
    half: bool,
}

impl Energy {
    fn read(gram: &Gram, u: i64, v: i64) -> Option<Self> {
        let bill = gram.project(u, v)? as u128;
        let norm = (u * u + v * v) as u128;
        Some(Self {
            whole: bill / norm,
            half: !bill.is_multiple_of(norm),
        })
    }

    fn side(&self, limit: u128) -> &'static str {
        // The remainder is at most one half. Never double the limit.
        match (self.whole.cmp(&limit), self.half) {
            (core::cmp::Ordering::Less, _) => "below",
            (core::cmp::Ordering::Equal, false) => "equal to",
            _ => "above",
        }
    }
}

impl core::fmt::Display for Energy {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}{}", self.whole, if self.half { ".5" } else { "" })
    }
}

pub(super) struct Projection {
    gram: Option<Gram>,
    direction: HtmlSelectElement,
    limit: HtmlInputElement,
    window: Readout,
    readings: [Readout; DIRECTIONS.len()],
    result: Readout,
    peak: Option<u128>,
    step_limit: HtmlInputElement,
    step_result: Readout,
    turn: Readout,
}

impl Projection {
    pub(super) fn new(document: &Document) -> Result<Self, JsValue> {
        Ok(Self {
            gram: None,
            direction: element(document, "port-direction")?.dyn_into()?,
            limit: element(document, "port-limit")?.dyn_into()?,
            window: Readout::new(element(document, "port-window")?),
            readings: [
                Readout::new(element(document, "port-energy-x")?),
                Readout::new(element(document, "port-energy-y")?),
                Readout::new(element(document, "port-energy-sum")?),
                Readout::new(element(document, "port-energy-difference")?),
            ],
            result: Readout::new(element(document, "port-result")?),
            peak: None,
            step_limit: element(document, "port-step-limit")?.dyn_into()?,
            step_result: Readout::new(element(document, "port-step-result")?),
            turn: Readout::new(element(document, "port-turn")?),
        })
    }

    pub(super) fn clear(&mut self) {
        if !self.window.shown.is_empty() {
            self.refuse("capture the new window.");
        }
    }

    fn refuse(&mut self, reason: &str) {
        self.gram = None;
        self.window.show(&format!("Unavailable · {reason}"));
        for reading in &mut self.readings {
            reading.show("");
        }
        self.result.show("");
        self.peak = None;
        self.step_result.show("");
        self.turn.show("");
    }

    fn capture_energy(&mut self, rows: usize, gram: Option<Gram>) {
        let Some(gram) = gram else {
            return self.window.show(&format!(
                "Rows 1–{rows} · Energy unavailable (capture overflow)."
            ));
        };
        self.gram = Some(gram);
        self.window.show(&format!("Rows 1–{rows} · {rows} pairs"));
        self.show_readings(&gram);
        self.show();
    }

    fn capture_steps(&mut self, steps: Option<Transitions>) {
        let Some(steps) = steps else {
            return self
                .step_result
                .show("Unavailable · step capture overflow.");
        };
        self.peak = steps.peak_squared_step();
        if self.peak.is_none() {
            return self
                .step_result
                .show("Unavailable · need two rows for a step.");
        }
        self.show_peak();
        // Error(−90°) − error(+90°) = 4 × sweep. Only the sign is needed.
        let sweep = steps.signed_sweep();
        let fit = match sweep.cmp(&0) {
            core::cmp::Ordering::Greater => "+90° fits better",
            core::cmp::Ordering::Less => "−90° fits better",
            core::cmp::Ordering::Equal => "±90° tie",
        };
        self.turn.show(&format!("Open sweep {sweep:+} · {fit}"));
    }

    fn show_peak(&mut self) {
        let Some(peak) = self.peak else { return };
        let Ok(limit) = self.step_limit.value().trim().parse::<u128>() else {
            return self
                .step_result
                .show("Enter a whole nonnegative step limit.");
        };
        let action = if peak > limit { "over" } else { "within" };
        self.step_result
            .show(&format!("Peak step² {peak} · {action} limit {limit}"));
    }

    fn show_readings(&mut self, gram: &Gram) {
        for (reading, (_, u, v)) in self.readings.iter_mut().zip(DIRECTIONS) {
            if let Some(energy) = Energy::read(gram, u, v) {
                reading.show(&energy.to_string());
            } else {
                reading.show("Unavailable");
            }
        }
    }

    fn show(&mut self) {
        let Some(gram) = self.gram else { return };
        let direction = self.direction.value();
        let Some((_, u, v)) = DIRECTIONS
            .into_iter()
            .find(|&(name, _, _)| name == direction)
        else {
            return self.result.show("Choose a direction.");
        };
        let Ok(limit) = self.limit.value().trim().parse::<u128>() else {
            return self.result.show("Enter a whole nonnegative limit.");
        };
        let Some(energy) = Energy::read(&gram, u, v) else {
            return self.result.show("Unavailable · projection overflow.");
        };
        self.result.show(&format!(
            "Selected: {energy} · {} limit {limit}",
            energy.side(limit)
        ));
    }
}

impl App {
    fn port_stream(&self) -> Result<&crate::scene::Stream, &'static str> {
        if self.stale || !self.reading || self.scene.replaying().is_some() {
            return Err("wait for the replay to settle.");
        }
        if matches!(self.feed, Feed::BuiltIn(_)) && self.read().stop.is_none() {
            return Err("invalid sample stop.");
        }
        self.scene
            .stream()
            .ok_or("use Aligned rows with Rows blank.")
    }

    fn capture_projection(&mut self, ordered: bool) {
        let need_energy = self.projection.gram.is_none();
        let need_steps = ordered && self.projection.peak.is_none();
        if !need_energy && !need_steps {
            return;
        }
        let readings = self
            .port_stream()
            .and_then(|stream| stream.port_pairs())
            .map(|pairs| {
                let energy = need_energy.then(|| (pairs.len(), Gram::capture(pairs.clone()).ok()));
                let steps = need_steps.then(|| Transitions::capture(pairs).ok());
                (energy, steps)
            });
        match readings {
            Ok((energy, steps)) => {
                if let Some((rows, gram)) = energy {
                    self.projection.capture_energy(rows, gram);
                }
                if let Some(steps) = steps {
                    self.projection.capture_steps(steps);
                }
            }
            Err(reason) => self.projection.refuse(reason),
        }
    }
}

pub(super) fn bind(app: &Rc<RefCell<App>>, document: &Document) -> Result<(), JsValue> {
    for (id, ordered) in [("port-capture", false), ("port-ordered", true)] {
        let capture = app.clone();
        let button = element(document, id)?;
        listen(&button, "click", move |_: Event| {
            capture.borrow_mut().capture_projection(ordered);
        })?;
    }
    let peak = app.clone();
    let limit = element(document, "port-step-limit")?;
    listen(&limit, "input", move |event: Event| {
        event.stop_propagation();
        peak.borrow_mut().projection.show_peak();
    })?;
    let controls = element(document, "port-probe")?;
    let edit = app.clone();
    listen(&controls, "input", move |_: Event| {
        edit.borrow_mut().projection.show();
    })?;
    // The captured reading is local, not part of a replay address.
    for kind in ["click", "change"] {
        listen(&controls, kind, |event: Event| event.stop_propagation())?;
    }
    Ok(())
}

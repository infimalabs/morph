//! One explicit capture at the current Stream position. Probe edits never
//! schedule a frame or ask the reader for the original samples.
use super::*;
use morph::moment::Gram;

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
        })
    }

    pub(super) fn clear(&mut self) {
        if !self.window.shown.is_empty() {
            self.gram = None;
            self.window.show("Unavailable · capture the new window.");
            self.clear_readings();
        }
    }

    fn clear_readings(&mut self) {
        for reading in &mut self.readings {
            reading.show("");
        }
        self.result.show("");
    }

    fn capture(&mut self, capture: Result<(usize, Gram), &'static str>) {
        match capture {
            Ok((rows, gram)) => {
                self.gram = Some(gram);
                self.window.show(&format!("Rows 1–{rows} · {rows} pairs"));
                self.show_readings(&gram);
                self.show();
            }
            Err(reason) => {
                self.gram = None;
                self.window.show(&format!("Unavailable · {reason}"));
                self.clear_readings();
            }
        }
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
    fn port_window(&self) -> Result<(usize, Gram), &'static str> {
        if self.stale || !self.reading || self.scene.replaying().is_some() {
            return Err("wait for the replay to settle.");
        }
        if matches!(self.feed, Feed::BuiltIn(_)) && self.read().stop.is_none() {
            return Err("invalid sample stop.");
        }
        self.scene
            .stream()
            .ok_or("use Aligned rows with Rows blank.")?
            .capture_ports()
    }
}

pub(super) fn bind(app: &Rc<RefCell<App>>, document: &Document) -> Result<(), JsValue> {
    let capture = app.clone();
    let button = element(document, "port-capture")?;
    listen(&button, "click", move |_: Event| {
        let mut page = capture.borrow_mut();
        if page.projection.gram.is_none() {
            let window = page.port_window();
            page.projection.capture(window);
        }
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

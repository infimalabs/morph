//! One explicit capture at the current Stream position. Probe edits never
//! schedule a frame or ask the reader for the original samples.
use super::*;
use morph::moment::Gram;

pub(super) struct Projection {
    gram: Option<Gram>,
    direction: HtmlSelectElement,
    limit: HtmlInputElement,
    window: Readout,
    result: Readout,
}

impl Projection {
    pub(super) fn new(document: &Document) -> Result<Self, JsValue> {
        Ok(Self {
            gram: None,
            direction: element(document, "port-direction")?.dyn_into()?,
            limit: element(document, "port-limit")?.dyn_into()?,
            window: Readout::new(element(document, "port-window")?),
            result: Readout::new(element(document, "port-result")?),
        })
    }

    pub(super) fn clear(&mut self) {
        if !self.window.shown.is_empty() {
            self.gram = None;
            self.window.show("Unavailable · capture the new window.");
            self.result.show("");
        }
    }

    fn capture(&mut self, capture: Result<(usize, Gram), &'static str>) {
        match capture {
            Ok((rows, gram)) => {
                self.gram = Some(gram);
                self.window.show(&format!("Rows 1–{rows} · {rows} pairs"));
                self.show();
            }
            Err(reason) => {
                self.gram = None;
                self.window.show(&format!("Unavailable · {reason}"));
                self.result.show("");
            }
        }
    }

    fn show(&mut self) {
        let Some(gram) = self.gram else { return };
        let (u, v) = match self.direction.value().as_str() {
            "x" => (1, 0),
            "y" => (0, 1),
            "sum" => (1, 1),
            "difference" => (1, -1),
            _ => return self.result.show("Choose a direction."),
        };
        let Ok(limit) = self.limit.value().trim().parse::<u128>() else {
            return self.result.show("Enter a whole nonnegative limit.");
        };
        let (Some(bill), Some(fixed)) = (gram.project(u, v), gram.project(1, 0)) else {
            return self.result.show("Unavailable · projection overflow.");
        };
        let norm = (u * u + v * v) as u128;
        // The only denominators are one and two. Compare without doubling
        // a possibly maximal limit or rounding away a half count squared.
        let whole = bill as u128 / norm;
        let half = !(bill as u128).is_multiple_of(norm);
        let verdict = if whole < limit {
            "below"
        } else if whole == limit && !half {
            "equal to"
        } else {
            "above"
        };
        let fraction = if half { ".5" } else { "" };
        self.result.show(&format!(
            "Port 1: {fixed} · Selected: {whole}{fraction} · {verdict} {limit}"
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

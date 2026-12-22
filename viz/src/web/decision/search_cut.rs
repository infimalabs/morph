use super::{Document, Element, Event, HtmlInputElement, JsCast, JsValue, Rc, element, listen};
use crate::search_cut::{Comparison, compare};
use morph::motion::Jerk;
use std::cell::Cell;
use std::ops::RangeInclusive;

#[derive(Clone, Copy)]
struct PricedCuts {
    n: u64,
    first: u64,
    last: u64,
    pin: Option<u64>,
}

struct Motion {
    enabled: HtmlInputElement,
    history: [HtmlInputElement; 3],
    limit: HtmlInputElement,
    certified: Element,
    result: Element,
    // Editing a sample or cap doesn't require pricing the tree again.
    cuts: Cell<Option<PricedCuts>>,
}

fn sample(field: &HtmlInputElement, n: u64) -> Option<RangeInclusive<u64>> {
    let value = field.value();
    let (a, b) = value.split_once("..").unwrap_or((&value, &value));
    let lo = a.trim().parse().ok()?;
    let hi = b.trim().parse().ok()?;
    (lo > 0 && hi < n).then_some(lo..=hi)
}

fn sizes(lo: u64, hi: u64) -> String {
    if lo == hi {
        lo.to_string()
    } else {
        format!("{lo}–{hi}")
    }
}

impl Motion {
    fn draw(&self) {
        let _ = self.certified.set_attribute("display", "none");
        if !self.enabled.checked() {
            self.result.set_text_content(None);
            return;
        }
        let Some(cuts) = self.cuts.get() else {
            self.result
                .set_text_content(Some("Jerk comparison withheld until cuts are priced."));
            return;
        };
        let Some(read) = self.read(cuts.n) else {
            self.result.set_text_content(Some(
                "Jerk comparison withheld: enter three valid left sizes or increasing ranges.",
            ));
            return;
        };
        let Ok(cap) = self.limit.value().trim().parse::<u128>() else {
            self.result
                .set_text_content(Some("Enter a nonnegative whole jerk limit."));
            return;
        };
        let mut msg = match read.admissible(cuts.first..=cuts.last, cap) {
            Some(range) => {
                let (lo, hi) = range.into_inner();
                place(&self.certified, cuts.n, lo, hi);
                let _ = self.certified.remove_attribute("display");
                format!("Best within limit: {}", sizes(lo, hi))
            }
            None => match read.admissible(1..=cuts.n - 1, cap) {
                Some(range) => {
                    let (lo, hi) = range.into_inner();
                    let other = sizes(lo, hi);
                    format!("No best cut guaranteed · Within limit but not price-optimal: {other}")
                }
                None => "No left size meets the limit for every history".to_owned(),
            },
        };
        if let Some(pin) = cuts.pin {
            use std::fmt::Write;
            let worst = read.worst(pin);
            let status = if worst <= cap { "within" } else { "exceeds" };
            let _ = write!(msg, " · Pin: worst jerk {worst} ({status} limit)");
        }
        self.result.set_text_content(Some(&msg));
    }

    fn read(&self, n: u64) -> Option<Jerk> {
        let [a, b, c] = &self.history;
        Jerk::from_bands([sample(a, n)?, sample(b, n)?, sample(c, n)?])
    }
}

fn bind_motion(document: &Document, count: &HtmlInputElement) -> Result<Rc<Motion>, JsValue> {
    let motion = Rc::new(Motion {
        enabled: input(document, "cut-motion")?,
        history: [
            input(document, "cut-oldest")?,
            input(document, "cut-middle")?,
            input(document, "cut-latest")?,
        ],
        limit: input(document, "cut-limit")?,
        certified: element(document, "cut-certified")?,
        result: element(document, "cut-result")?,
        cuts: Cell::new(None),
    });
    for field in motion
        .history
        .iter()
        .chain([&motion.limit, &motion.enabled])
    {
        let motion = Rc::clone(&motion);
        listen(field, "input", move |_: Event| motion.draw())?;
    }
    // A different roster cannot inherit the old planned positions.
    let reset = Rc::clone(&motion);
    listen(count, "input", move |_: Event| {
        for sample in &reset.history {
            sample.set_value("");
        }
    })?;
    Ok(motion)
}

fn input(document: &Document, id: &str) -> Result<HtmlInputElement, JsValue> {
    Ok(element(document, id)?.dyn_into()?)
}

pub(super) fn bind(document: &Document) -> Result<(), JsValue> {
    let get = |id| element(document, id);
    let fields = [
        input(document, "cut-count")?,
        input(document, "cut-pin")?,
        input(document, "cut-left-price")?,
        input(document, "cut-right-price")?,
    ];
    let controls = fields.clone();
    let best_out = get("cut-best")?;
    let pin_out = get("cut-retained")?;
    let rail = get("cut-rail")?;
    let band = get("cut-band")?;
    let marker = get("cut-marker")?;
    let motion = bind_motion(document, &fields[0])?;
    let example = Rc::clone(&motion);
    let update = Rc::new(move || {
        let [n, pin, left, right] = fields
            .each_ref()
            .map(|field| field.value().trim().parse().ok());
        let best_msg = match n {
            None => "Enter a whole candidate count.",
            Some(n) => match compare(n, pin, left.zip(right).map(|(a, b)| [a, b])) {
                Comparison::Terminal => "No first cut with fewer than two candidates.",
                Comparison::Unquoted => "Comparison withheld: enter both positive answer prices.",
                Comparison::Priced { best, pinned } => {
                    let (lo, hi) = best.left.into_inner();
                    let sizes = sizes(lo, hi);
                    motion.cuts.set(Some(PricedCuts {
                        n,
                        first: lo,
                        last: hi,
                        pin: pinned.as_ref().map(|p| p.left),
                    }));
                    motion.draw();
                    let worst = best.worst;
                    best_out.set_text_content(Some(&format!(
                        "Best left size: {sizes} · Worst bill: {worst}"
                    )));
                    place(&band, n, lo, hi);
                    let _ = rail.remove_attribute("hidden");
                    if let Some(held) = pinned {
                        place(&marker, n, held.left, held.left);
                        let _ = marker.remove_attribute("display");
                        let excess = held.worst - worst;
                        let status = if held.joint {
                            "jointly optimal"
                        } else if excess == 0 {
                            "same worst bill, higher average"
                        } else {
                            "not jointly optimal"
                        };
                        pin_out.set_text_content(Some(&format!(
                            "Pinned left size {}: {status} · Worst bill: {} · Excess: {excess}",
                            held.left, held.worst,
                        )));
                    } else {
                        let _ = marker.set_attribute("display", "none");
                        let message = if pin.is_some() {
                            "Pinned left size is not legal at this count."
                        } else {
                            "Enter a whole pinned left size to compare."
                        };
                        pin_out.set_text_content(Some(message));
                    }
                    return;
                }
            },
        };
        best_out.set_text_content(Some(best_msg));
        pin_out.set_text_content(None);
        let _ = rail.set_attribute("hidden", "");
        motion.cuts.set(None);
        motion.draw();
    });
    update();
    for field in &controls {
        let update = Rc::clone(&update);
        listen(field, "input", move |_: Event| update())?;
    }
    let load = get("cut-example")?;
    listen(&load, "click", move |_: Event| {
        for (field, value) in controls.iter().zip(["8", "4", "2", "3"]) {
            field.set_value(value);
        }
        example.enabled.set_checked(true);
        for sample in &example.history {
            sample.set_value("4");
        }
        example.limit.set_value("0");
        update();
    })
}

fn place(line: &Element, n: u64, from: u64, to: u64) {
    // Only the rail coordinates are rounded; the labels and verdict use integers.
    for (attr, k) in [("x1", from), ("x2", to)] {
        let _ = line.set_attribute(attr, &format!("{:.6}", 100.0 * (k as f64 / n as f64)));
    }
}

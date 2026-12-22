use super::{Document, Element, Event, HtmlInputElement, JsCast, JsValue, Rc, element, listen};
use crate::search_cut::{Comparison, compare};

pub(super) fn bind(document: &Document) -> Result<(), JsValue> {
    let get = |id| element(document, id);
    let input = |id| {
        get(id)?
            .dyn_into::<HtmlInputElement>()
            .map_err(JsValue::from)
    };
    let fields = [
        input("cut-count")?,
        input("cut-pin")?,
        input("cut-left-price")?,
        input("cut-right-price")?,
    ];
    let controls = fields.clone();
    let best_out = get("cut-best")?;
    let pin_out = get("cut-retained")?;
    let rail = get("cut-rail")?;
    let band = get("cut-band")?;
    let marker = get("cut-marker")?;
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
                    let sizes = if lo == hi {
                        lo.to_string()
                    } else {
                        format!("{lo}–{hi}")
                    };
                    let worst = best.worst;
                    best_out.set_text_content(Some(&format!(
                        "Best left size: {sizes} · Worst bill: {worst}"
                    )));
                    place(&band, n, lo, hi);
                    let _ = rail.remove_attribute("hidden");
                    if let Some(held) = pinned {
                        place(&marker, n, held.left, held.left);
                        let _ = marker.remove_attribute("display");
                        let status = if held.joint {
                            "jointly optimal"
                        } else {
                            "not jointly optimal"
                        };
                        let excess = held.worst - worst;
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
    });
    update();
    for field in &controls {
        let update = Rc::clone(&update);
        listen(field, "input", move |_: Event| update())?;
    }
    Ok(())
}

fn place(line: &Element, n: u64, from: u64, to: u64) {
    // Only the rail coordinates are rounded; the labels and verdict use integers.
    for (attr, k) in [("x1", from), ("x2", to)] {
        let _ = line.set_attribute(attr, &format!("{:.6}", 100.0 * (k as f64 / n as f64)));
    }
}

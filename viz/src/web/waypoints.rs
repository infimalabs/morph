//! Only the ordered chart names travel in the address. Picking a chart
//! for the next insertion does not change the scene.

use super::{Chart, Controls, Document, Element, Event, HtmlSelectElement, JsCast, JsValue};
use super::{element, listen};
use std::fmt::Write;

pub(super) fn bind(document: &Document, controls: &Controls) -> Result<(), JsValue> {
    let editor = element(document, "waypoints")?;
    let list = element(document, "stops")?;
    let add = element(document, "add-stop")?;
    let pick: HtmlSelectElement = editor.query_selector("select")?.unwrap().dyn_into()?;
    pick.set_inner_html(&controls.chart.inner_html());
    pick.set_value("sphere");
    let via = controls.via.clone();
    let panel = editor.clone();
    listen(&controls.via, "input", move |_: Event| {
        let text = via.value();
        let stops = text.split_whitespace();
        let count = stops.clone().count();
        let mut rows = String::new();
        for (i, chart) in stops.filter_map(Chart::parse).enumerate() {
            let _ = write!(rows, "<li><span>{}</span>", chart.name());
            for (action, label, disabled) in [
                ("up", "Earlier", i == 0),
                ("down", "Later", i + 1 == count),
                ("remove", "Remove", false),
            ] {
                let disabled = if disabled { " disabled" } else { "" };
                let _ = write!(
                    rows,
                    "<button type=button data-stop={i} data-action={action}{disabled}>{label}</button>"
                );
            }
            rows.push_str("</li>");
        }
        list.set_inner_html(&rows);
        let _ = add.toggle_attribute_with_force("disabled", count >= 7);
        if count > 0 {
            let _ = panel.set_attribute("open", "");
        }
    })?;
    let via = controls.via.clone();
    listen(&editor, "click", move |event: Event| {
        let Some(button) = event.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
            return;
        };
        if button.tag_name() != "BUTTON" {
            return;
        }
        let text = via.value();
        let mut stops: Vec<_> = text.split_whitespace().collect();
        let next = pick.value();
        if button.id() == "add-stop" {
            stops.push(&next);
        } else {
            let Some(i) = button
                .get_attribute("data-stop")
                .and_then(|s| s.parse::<usize>().ok())
            else {
                return;
            };
            match button.get_attribute("data-action").as_deref() {
                Some("up") => stops.swap(i, i - 1),
                Some("down") => stops.swap(i, i + 1),
                _ => {
                    stops.remove(i);
                }
            }
        }
        via.set_value(&stops.join(" "));
        let _ = via.dispatch_event(&Event::new("input").unwrap());
    })
}

//! Addresses and captions for the guided pictures.

use wasm_bindgen::JsValue;
use web_sys::Document;

const STOPS: &[(&str, &str)] = &[
    (
        "#source=golden&chart=disk&to=none",
        path!([cover::powers], " of golden on the disk"),
    ),
    (
        "#source=golden&chart=ball&to=disk&bend=1&compose=1&dots=128&pose=top&neighbors=0.8.16.24.32.40.48.56.64~0~0~0~0~0~0~0~0",
        "Radius test · Set Progress to 0.99. Add sphere under Via. Both paths keep 8/8, but only the direct path leaves a gap between the farthest gold dot and the nearest outsider.",
    ),
    (
        "#source=golden&chart=disk&to=sphere&bend=1&compose=1",
        path!(
            [cover::powers],
            " of golden on the sphere, One sweep from the disk"
        ),
    ),
    (
        "#source=golden&chart=disk&to=torus&bend=0.5&compose=1",
        "halfway from disk to torus · switch Method from One sweep to Straight",
    ),
    (
        "#source=plastic&chart=square&to=none",
        path!([cover::powers], " of plastic on the square"),
    ),
    (
        "#view=stream",
        path!([experimental::rank::Reader], " judging a live stream"),
    ),
    (
        "#view=credit",
        path!([credit::serve], ", each cell inside its bounds"),
    ),
    (
        "#view=paid",
        path!([paid_read::price_read], ": where a reply is worth its fee"),
    ),
];

pub(super) fn populate(document: &Document) -> Result<(), JsValue> {
    let stops = document
        .get_element_by_id("tour-stops")
        .ok_or("no tour list")?;
    for &(href, text) in STOPS {
        let item = document.create_element("li")?;
        let link = document.create_element("a")?;
        link.set_attribute("href", href)?;
        link.set_text_content(Some(text));
        item.append_child(&link)?;
        stops.append_child(&item)?;
    }
    Ok(())
}

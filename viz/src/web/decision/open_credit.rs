use super::{Document, Element, Event, JsCast, JsValue, element, listen};
use crate::scene::open_credit::{NEXT_WIDTHS, comparison};
use std::cell::OnceCell;
use web_sys::HtmlSelectElement;

pub(super) fn bind(document: &Document) -> Result<(), JsValue> {
    let get = |id| element(document, id);
    let choice: HtmlSelectElement = get("credit-turn")?.dyn_into()?;
    let [left, right] = NEXT_WIDTHS;
    get("credit-turn-shares")?.set_text_content(Some(&format!(
        "New offer in both histories: {left}:{right}, one unit."
    )));
    let card = get("open-credit")?;
    let note = get("open-credit-note")?;
    let previous = get("credit-turn-back")?;
    let next = get("credit-turn-next")?;
    let issue = [get("open-credit-a-issues")?, get("open-credit-b-issues")?];
    let balances = [get("open-credit-a-balance")?, get("open-credit-b-balance")?];
    let picks = [get("open-credit-a-pick")?, get("open-credit-b-pick")?];
    let pick_row = get("open-credit-picks")?;

    for (button, offset) in [(&previous, -1), (&next, 1)] {
        let choice = choice.clone();
        listen(button, "click", move |_: Event| {
            choice.set_selected_index(choice.selected_index() + offset);
            let _ = choice.dispatch_event(&Event::new("input").unwrap());
        })?;
    }
    let shown = choice.clone();
    let histories = OnceCell::new();
    listen(&choice, "input", move |_: Event| {
        let stage = shown.selected_index() - 1;
        let Ok(stage) = usize::try_from(stage) else {
            hide(&card, true);
            return;
        };
        let histories = histories.get_or_init(|| {
            let histories = comparison();
            for (cell, history) in issue.iter().zip(histories) {
                let [first, second] = history.issued;
                let [a, b] = first.widths;
                let [c, d] = second.widths;
                cell.set_text_content(Some(&format!(
                    "{a}:{b} → cell {}\n{c}:{d} → cell {}",
                    first.recipient, second.recipient
                )));
            }
            histories
        });
        let story = match stage {
            0 => {
                "Balances alone cannot tell you which shares to use when cancelling turn 1. Compare its original issues."
            }
            1 => {
                "Cancel turn 1 at zero measured cost using its original shares, not the next offer’s."
            }
            _ if histories[0].next == histories[1].next => {
                "The same offer picks the same recipient in both histories."
            }
            _ => {
                "The same offer picks different recipients. A second cancellation of turn 1 is refused."
            }
        };
        for (i, history) in histories.iter().enumerate() {
            let [x, y] = history.balances[stage];
            balances[i].set_text_content(Some(&format!("({x}, {y})")));
            if stage == 2 {
                picks[i].set_text_content(Some(&format!("Cell {}", history.next)));
            }
        }
        hide(&pick_row, stage != 2);
        flag(&previous, "disabled", stage == 0);
        flag(&next, "disabled", stage == 2);
        note.set_text_content(Some(story));
        hide(&card, false);
    })
}

fn hide(element: &Element, hidden: bool) {
    flag(element, "hidden", hidden);
}

fn flag(element: &Element, key: &str, set: bool) {
    if set {
        let _ = element.set_attribute(key, "");
    } else {
        let _ = element.remove_attribute(key);
    }
}

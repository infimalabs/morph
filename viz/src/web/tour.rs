//! The Guide links to settings, not measurements or issued turns.

use super::{Document, Event, HtmlElement, JsCast, JsValue, element, listen};

struct Stop {
    href: &'static str,
    question: &'static str,
    operation: &'static str,
    action: &'static str,
}

const PORTS: &str = "#view=stream&feed=text&samples=1+2%0A-1+-2%0A2+1%0A-2+-1&aligned=1";
const RADIUS: &str = "#source=golden&chart=ball&to=disk&bend=1&compose=1&dots=128&pose=top&neighbors=0.8.16.24.32.40.48.56.64~0~0~0~0~0~0~0~0";

const STOPS: &[Stop] = &[
    Stop {
        href: PORTS,
        question: "Can two equal energies hide a difference?",
        operation: path!(
            "Stream · supported · ",
            [moment::Gram],
            " + ",
            [moment::Transitions]
        ),
        action: "Capture ports 1 & 2. Compare Sum and Difference at 10. Then Capture with steps. Swap the middle rows and recapture: does the peak still exceed 19?",
    },
    Stop {
        href: "#view=credit",
        question: "Which cheapest cuts meet a motion limit?",
        operation: path!(
            "Credit · supported · ",
            [search::joint_cut],
            " + ",
            [motion::Jerk]
        ),
        action: "Open Search cut after repricing → Load 8-target example. Keep the pin at 4. Change Oldest to 5, then 4..5. Watch the purple choices, not just the price.",
    },
    Stop {
        href: RADIUS,
        question: "Radius test · Can a radius isolate the same eight?",
        operation: "Lab · viewer comparison",
        action: "Set Progress to 0.99 and read the gap at the pin.",
    },
    Stop {
        href: "#experiment=register&reads=3",
        question: "Does the same sample still fire the alarm?",
        operation: "Lab · viewer comparison",
        action: "Compare S, R copy and R adapt. Orbit without changing the readings. Then change the sample with Point. Which alarm agrees with S both times?",
    },
    Stop {
        href: "#experiment=shadows",
        question: "Will a mix separate two matching readings?",
        operation: "Lab · viewer comparison",
        action: "Choose Detector pair. Compare Radius, then press +. Unlike an orbit, this mixes the channels. The starting marks alone can’t predict the next ones.",
    },
    Stop {
        href: "#view=credit&weights=1+1&total=2",
        question: "Who gets the next turn after a restart?",
        operation: path!("Credit · supported · ", [credit::serve]),
        action: "With equal weights, compare the first recipient under Carry and Zero. Press +1. When does forgetting the balances change the recipient?",
    },
    Stop {
        href: "#view=credit&credit-turn=cut",
        question: "Are balances enough to undo an open turn?",
        operation: path!("Credit · supported · ", [credit::Reservations]),
        action: "Same balances, different issue terms. Press Next step to cancel turn 1, then again for the same new offer. Compare recipients.",
    },
    Stop {
        href: "#view=credit&service-record=exact",
        question: "Five units served. Who’s still active?",
        operation: path!(
            "Credit · supported · ",
            [clip::Lengths],
            " + ",
            [search::CapSummary]
        ),
        action: "At horizon 2 compare who remains. Then choose Shared pool · longest first under Service plan. At five extra units for A, which batch gives A more than one?",
    },
    Stop {
        href: "#view=paid&correct=128&fee=49",
        question: "Is a perfect reply worth buying?",
        operation: path!("Paid · supported · ", [paid_read::price_read]),
        action: "Equal priors, either error costs 100. Raise Fee from 49 to 50. The saving must beat the fee, not tie it. This is a quote, not a purchase.",
    },
    Stop {
        href: "#view=stream",
        question: "Does the next sample fit the forecast?",
        operation: path!("Stream · ", [experimental::rank::Reader]),
        action: "Turn off Run. Compare the prediction with the next reading using +1. Unlike changing a direction, this advances the stream.",
    },
    Stop {
        href: "#source=golden&chart=disk&to=none",
        question: "Where do new dots go on the disk?",
        operation: path!("Lab · supported · ", [cover::powers]),
        action: "Raise Dots. Watch how the golden disk moves earlier points as the total changes.",
    },
    Stop {
        href: "#source=golden&chart=disk&to=sphere&bend=1&compose=1",
        question: "How does a disk close over a sphere?",
        operation: path!("Lab · supported · ", [cover::powers]),
        action: "Move Progress back toward 0. Keep the golden sequence fixed as One sweep opens the sphere.",
    },
    Stop {
        href: "#source=golden&chart=disk&to=torus&bend=0.5&compose=1",
        question: "Do the same endpoints fix the halfway shape?",
        operation: "Lab · viewer comparison",
        action: "At half progress from disk to torus, switch Method from One sweep to Straight. Compare the paths, not just the endpoints.",
    },
    Stop {
        href: "#source=plastic&chart=square&to=none",
        question: "How does the plastic sequence fill a square?",
        operation: path!("Lab · supported · ", [cover::powers]),
        action: "Keep the square and dot count fixed. Change Color from owner to order to see when each point arrived.",
    },
];

/// Recognize the direct leg of the Radius example after the address is
/// rewritten. The comparison depends on the pin and geometry, not the
/// observer or progress. An exact dot count overrides the count slider.
pub(super) fn continue_radius(shown: &str, fitted: bool) -> bool {
    let start = &RADIUS[1..];
    if fitted && shown == start {
        return false;
    }
    let here = radius_settings(shown);
    let mut base = radius_settings(start);
    here.clone().all(|field| base.clone().any(|b| b == field))
        && base.all(|field| here.clone().any(|h| h == field))
}

fn radius_settings(fragment: &str) -> impl Iterator<Item = &str> + Clone {
    fragment.split('&').filter(|field| {
        !matches!(*field, "chart=ball" | "view=lab" | "experiment=dots")
            && !field
                .split_once('=')
                .is_some_and(|(id, _)| matches!(id, "bend" | "count" | "pose" | "ortho"))
    })
}

pub(super) fn populate(document: &Document) -> Result<(), JsValue> {
    element(document, "port-example")?.set_attribute("href", PORTS)?;
    element(document, "radius-example")?.set_attribute("href", RADIUS)?;
    let stops = element(document, "tour-stops")?;
    for stop in STOPS {
        let item = document.create_element("li")?;
        let link = document.create_element("a")?;
        link.set_attribute("href", stop.href)?;
        link.set_attribute("data-action", stop.action)?;
        link.set_text_content(Some(stop.question));
        let operation = document.create_element("small")?;
        operation.set_text_content(Some(stop.operation));
        link.append_child(&operation)?;
        item.append_child(&link)?;
        stops.append_child(&item)?;
    }
    // Hand the panel back to the controls, even from the end of a long list.
    let guide = element(document, "guide")?;
    let summary: HtmlElement = element(document, "guide-label")?.dyn_into()?;
    let panel = element(document, "panel")?;
    listen(&stops, "click", move |event: Event| {
        if event
            .target()
            .and_then(|node| node.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|node| matches!(node.closest("a"), Ok(Some(_))))
        {
            let _ = guide.remove_attribute("open");
            let _ = summary.focus();
            panel.set_scroll_top(0);
        }
    })
}

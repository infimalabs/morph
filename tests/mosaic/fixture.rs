//! Fixture compiled inside the pinned consumer by the mosaic replay.

use super::*;
use crate::browser::{
    sender::SenderHandle,
    toast::{ToastProvider, use_toaster},
};
use crate::mosaic::probe_policy::Policy;

pub(super) fn policy() -> Policy {
    let search = web_sys::window().unwrap().location().search().unwrap();
    match search.split('&').next().unwrap_or_default() {
        "?never" => Policy::Never,
        "?always" => Policy::Always,
        "?direct" => Policy::Direct,
        "?morph" => Policy::Morph,
        _ => Policy::Original,
    }
}

pub(super) fn record(document: &web_sys::Document, pending: &[PendingActivityMeasurement]) {
    use std::fmt::Write;
    let mut lines = String::new();
    for item in pending {
        let name = item.activity.key();
        for (span, px) in item.spans.iter().zip(&item.heights) {
            writeln!(&mut lines, "{name} {span} {px}").unwrap();
        }
    }
    document
        .get_element_by_id("probe-reads")
        .unwrap()
        .append_with_str_1(&lines)
        .unwrap();
}

fn card(id: u64, text: String, alternate: bool, settled: bool) -> ActivityCard {
    let lane: CanonicalUuid = "018f82d4-6f59-7d06-92e3-bce9131163e5".parse().unwrap();
    let message = serde_json::from_value(serde_json::json!({
        "lane": lane, "author": lane,
        "locus": {"member": 1, "offset": id, "length": 1, "event": 0},
        "authored": "2030-04-12T18:44:09.271Z", "text": text,
        "acknowledgement": if settled { "acknowledged" } else { "pending" },
    }))
    .unwrap();
    let member = crate::runtime::LaneMember {
        lane,
        name: Some(if alternate { "Dawn" } else { "Dusk" }.to_owned()),
        worktree: "fixture".to_owned(),
        speech: wire::SpeechPlayback::Disabled {},
        life: "running".to_owned(),
        vendor: "omp".parse().unwrap(),
        model: None,
        seat_model: None,
        effort: None,
        seat_effort: None,
        fast_mode: false,
        fast_refusal: None,
        seat_fast_mode: false,
        occupant: Some(lane),
        session: None,
        disposition: "working".to_owned(),
        liveness: wire::intent::LaneLiveness::Working,
        blocked_on: None,
        bound: false,
        wakeable: false,
        jobs: vec![],
        parked: None,
    };
    ActivityCard::Agent {
        accent: 1,
        member,
        quote_lane: lane,
        quote_agents: Rc::default(),
        quote_sources: Rc::default(),
        quote_tasks: Rc::default(),
        message: Rc::new(message),
        companions: Rc::from([]),
    }
}

#[function_component(ProbeFixture)]
pub(crate) fn probe_fixture() -> Html {
    html! { <ToastProvider><GeneratedPlane /></ToastProvider> }
}

#[function_component(GeneratedPlane)]
fn generated_plane() -> Html {
    let lane = "018f82d4-6f59-7d06-92e3-bce9131163e5".parse().unwrap();
    let revision = use_state(|| 0_u32);
    let label = use_state(|| false);
    let settled = use_state(|| false);
    let narrow = use_state(|| false);
    let composer_slot = use_memo((), |_| {
        web_sys::window()
            .unwrap()
            .document()
            .unwrap()
            .create_element("div")
            .unwrap()
            .dyn_into::<web_sys::HtmlElement>()
            .unwrap()
    });
    let drafts = use_reducer(ComposerDrafts::default);
    let refusals = use_toaster();
    let history = HistorySender::new(SenderHandle {
        queue: Rc::default(),
        refusals,
    });
    let sources = [
        format!(
            "A bounded note. {} Closing marker 1.",
            "A useful line accompanies the next choice. ".repeat(6)
        ),
        "A short reading. Closing marker 2.".to_owned(),
        format!("{}\n\nClosing marker 3.", "short note\n\n".repeat(10)),
        format!(
            "{}\n\nClosing marker 4.",
            "A reader can return to this card rather than losing the earlier observation. "
                .repeat(18)
        ),
        format!(
            "Matrix data:\n\n{}\n\nClosing marker 5.",
            "one two three four five six seven eight nine ten ".repeat(11)
        ),
        "The final short reading. Closing marker 6.".to_owned(),
    ];
    let cards = sources
        .into_iter()
        .enumerate()
        .rev()
        .map(|(i, text)| card((i + 1) as u64, text, *label, *settled))
        .collect::<Vec<_>>();
    let rerender = {
        let revision = revision.clone();
        Callback::from(move |_| revision.set(*revision + 1))
    };
    let toggle = |state: UseStateHandle<bool>| Callback::from(move |_| state.set(!*state));
    html! {
        <div class="shell">
            <header id="probe-controls" data-revision={revision.to_string()}>
                <button id="probe-rerender" onclick={rerender}>{"Rerender"}</button>
                <button id="probe-label" onclick={toggle(label.clone())}>{"Live labels"}</button>
                <button id="probe-present" onclick={toggle(settled.clone())}>{"Settle receipt"}</button>
                <button id="probe-width" onclick={toggle(narrow.clone())}>{"Resize host"}</button>
            </header>
            <pre id="probe-reads" hidden=true />
            <div class="team-surface" id="probe-host" data-narrow={narrow.to_string()}>
              <div class="team-activity-grid">
                <MosaicPlane owner={PlaneOwner::Team { lane, drive: false, drain: false }}
                    members={1} {cards} quote_dispatcher={drafts.dispatcher()}
                    open_message_task={Callback::noop()} speak={Callback::noop()}
                    narrate={Callback::noop()} speech={crate::speech_queue::SpeechMode::Quiet}
                    speech_owner={None} history_targets={BTreeMap::new()} history_revision={0}
                    {history} composer_slot={(*composer_slot).clone()} />
              </div>
            </div>
        </div>
    }
}

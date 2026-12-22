use super::*;

/// A control the page's address carries.
pub(super) enum Field {
    /// A checkbox, read as `1` or `0`.
    Check(HtmlInputElement),
    Cut(HtmlInputElement),
    Text(HtmlInputElement),
    Area(HtmlTextAreaElement),
    Pick(HtmlSelectElement),
}

impl Field {
    /// Every select, input and text area of the panel that has an id, but
    /// the file picker, which a page cannot set.
    pub(super) fn all(document: &Document) -> Result<Vec<Self>, JsValue> {
        let found = document.query_selector_all(
            "#panel select[id], #panel input[id]:not([type=file]), #panel textarea[id]",
        )?;
        (0..found.length())
            .filter_map(|index| found.item(index))
            .map(|node| {
                let node = match node.dyn_into() {
                    Ok(pick) => return Ok(Self::Pick(pick)),
                    Err(node) => node,
                };
                let node = match node.dyn_into() {
                    Ok(area) => return Ok(Self::Area(area)),
                    Err(node) => node,
                };
                let input: HtmlInputElement = node.dyn_into()?;
                Ok(if input.type_() == "checkbox" {
                    Self::Check(input)
                } else if input.id() == "knife-size" {
                    Self::Cut(input)
                } else {
                    Self::Text(input)
                })
            })
            .collect()
    }

    pub(super) fn element(&self) -> &Element {
        match self {
            Self::Check(input) | Self::Cut(input) | Self::Text(input) => input,
            Self::Area(area) => area,
            Self::Pick(pick) => pick,
        }
    }

    fn value(&self) -> String {
        match self {
            Self::Check(input) => Self::check(input.checked()),
            Self::Cut(input) => cut_fraction(input).to_string(),
            Self::Text(input) => input.value(),
            Self::Area(area) => area.value(),
            Self::Pick(pick) => pick.value(),
        }
    }

    /// The value the page's markup gives the control.
    fn default(&self) -> String {
        match self {
            Self::Check(input) => Self::check(input.default_checked()),
            Self::Cut(input) | Self::Text(input) => input.default_value(),
            Self::Area(area) => area.default_value().unwrap_or_default(),
            Self::Pick(pick) => ["option[selected]", "option"]
                .into_iter()
                .find_map(|option| pick.query_selector(option).ok().flatten())
                .and_then(|option| option.get_attribute("value"))
                .unwrap_or_default(),
        }
    }

    /// Keep unavailable views and feeds unselected rather than substituting
    /// a different picture or feed.
    fn set(&self, value: &str) {
        match self {
            Self::Check(input) => input.set_checked(value == "1"),
            Self::Cut(input) | Self::Text(input) => input.set_value(value),
            Self::Area(area) => area.set_value(value),
            Self::Pick(pick) if pick.id() == "schedule" => shadows::select(pick, value),
            Self::Pick(pick) if pick.id() == "source" => restore_layout(pick, value),
            Self::Pick(pick) => {
                pick.set_value(value);
                if pick.value() != value && !matches!(pick.id().as_str(), "feed" | "view") {
                    pick.set_value(&self.default());
                }
            }
        }
    }

    fn check(checked: bool) -> String {
        if checked { "1" } else { "0" }.to_owned()
    }
}

/// Move a research option into the menu only when its address calls for it.
/// Hiding the option with CSS doesn't exclude it from keyboard navigation.
fn restore_layout(pick: &HtmlSelectElement, value: &str) {
    if pick.value() == value {
        return;
    }
    if let Some(bank) = layout_bank(pick) {
        park_research_layout(pick, &bank);
        let mut entry = bank.first_element_child();
        while let Some(option) = entry {
            if option.get_attribute("value").as_deref() == Some(value) {
                let _ = pick.append_child(&option);
                break;
            }
            entry = option.next_element_sibling();
        }
    }
    pick.set_value(value);
    if pick.selected_index() < 0 {
        pick.set_selected_index(0);
    }
}

pub(super) fn layout_bank(pick: &HtmlSelectElement) -> Option<Element> {
    pick.owner_document()?.get_element_by_id("research-layouts")
}

pub(super) fn park_research_layout(pick: &HtmlSelectElement, bank: &Element) {
    if let Ok(Some(option)) = pick.query_selector("option[data-research]") {
        let _ = bank.append_child(&option);
    }
}

/// Write the controls that are off their defaults, a pose that is not the
/// view's own and the perspective lens into the page's address, in place:
/// no entry is added to the history.
fn address<'a>(
    window: &Window,
    fields: impl Iterator<Item = &'a Field>,
    pose: Option<&str>,
    orthographic: bool,
    timed: bool,
) {
    let held: Vec<(String, String)> = fields
        .filter_map(|field| {
            let value = field.value();
            let id = field.element().id();
            let explicit = timed && matches!(id.as_str(), "pace" | "elapsed_ms");
            ((explicit || value != field.default()) && value.len() <= link::LONGEST)
                .then_some((id, value))
        })
        .collect();
    let fragment = link::write(
        held.iter()
            .map(|(id, value)| (id.as_str(), value.as_str()))
            .chain((!orthographic).then_some(("ortho", "0")))
            .chain(pose.map(|pose| ("pose", pose))),
    );
    let location = window.location();
    let shown = location.hash().unwrap_or_default();
    if shown.strip_prefix('#').unwrap_or(&shown) == fragment {
        return;
    }
    replace_fragment(window, &fragment);
}

pub(super) fn replace_fragment(window: &Window, fragment: &str) {
    let location = window.location();
    // An empty fragment leaves the bare address, without a trailing `#`.
    let url = if fragment.is_empty() {
        location.pathname().unwrap_or_default() + &location.search().unwrap_or_default()
    } else {
        format!("#{fragment}")
    };
    if let Ok(history) = window.history() {
        let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&url));
    }
}

/// Mark a matching tour stop only while its named or default pose is fitted.
fn mark(window: &Window, fitted: bool) {
    let Some(document) = window.document() else {
        return;
    };
    let shown = window.location().hash().unwrap_or_default();
    let shown = shown.strip_prefix('#').unwrap_or(&shown);
    if let Some(question) = document.get_element_by_id("first-question") {
        let _ = question.toggle_attribute_with_force("hidden", !shown.is_empty() || !fitted);
    }
    if let Some(step) = document.get_element_by_id("radius-continuation") {
        let _ = step.toggle_attribute_with_force("hidden", !tour::continue_radius(shown, fitted));
    }
    let Ok(stops) = document.query_selector_all("#tour-stops a") else {
        return;
    };
    let mut changed = false;
    let mut action = None;
    for stop in (0..stops.length()).filter_map(|index| stops.item(index)) {
        let Ok(stop) = stop.dyn_into::<Element>() else {
            continue;
        };
        let current = fitted
            && stop
                .get_attribute("href")
                .is_some_and(|href| href.strip_prefix('#') == Some(shown));
        if current == stop.has_attribute("aria-current") {
            continue;
        }
        changed = true;
        let _ = if current {
            action = stop.get_attribute("data-action");
            stop.set_attribute("aria-current", "step")
        } else {
            stop.remove_attribute("aria-current")
        };
    }
    if !changed {
        return;
    }
    if let Some(prompt) = document.get_element_by_id("tour-action") {
        prompt.set_text_content(action.as_deref());
    }
}

/// Set the controls as a fragment lists them and the rest to their defaults.
fn obey(fields: &[Field], listed: &[(&str, String)]) -> Result<(), JsValue> {
    for field in fields {
        let id = field.element().id();
        let wanted = link::setting(listed, &id).map_or_else(|| field.default(), str::to_owned);
        if field.value() != wanted {
            field.set(&wanted);
            // Editing the limit rebases a sample on the displayed frame.
            // A link supplies its own start and elapsed time; follow rebuilds it.
            if id != "sweep-limit" {
                field.element().dispatch_event(&Event::new("input")?)?;
            }
        }
    }
    Ok(())
}

pub(super) fn bind_address(
    app: &Rc<RefCell<App>>,
    window: &Window,
    document: &Document,
) -> Result<(), JsValue> {
    // The address carries the picture. A settled change of any control, or
    // a button's step or the gizmo's, has the next frame rewrite the
    // fragment in place; the fragment the page opens with, or one typed or
    // linked to later, sets the controls and the pose. A click on a link of
    // the tour is such a link followed: its address stands as written.
    for (id, kind) in [
        ("panel", "change"),
        ("panel", "click"),
        ("gizmo", "change"),
        ("gizmo", "click"),
    ] {
        let app = app.clone();
        listen(&element(document, id)?.into(), kind, move |event: Event| {
            let navigation = event
                .target()
                .and_then(|target| target.dyn_into::<Element>().ok())
                .is_some_and(|target| matches!(target.closest("a, #guide"), Ok(Some(_))));
            if navigation {
                return;
            }
            app.borrow_mut().unaddressed = true;
            schedule(&app);
        })?;
    }
    let fields = app.borrow().fields.clone();
    let target = app.clone();
    let location = window.clone();
    follow(&target, &location, &fields)?;
    let window = web_sys::window().ok_or("no window")?;
    listen(&window, "hashchange", move |_: Event| {
        let _ = follow(&target, &location, &fields);
    })
}

fn follow(app: &Rc<RefCell<App>>, window: &Window, fields: &[Field]) -> Result<(), JsValue> {
    let fragment = window.location().hash().unwrap_or_default();
    // No borrow of the app is held here: each control set announces
    // itself to the listeners above.
    {
        let mut app = app.borrow_mut();
        app.link_error = None;
        app.file_samples = false;
        app.controls.input.file.set_value("");
        // Navigation also ends a live session at the same address.
        if matches!(app.feed, Feed::Url(Some(_))) {
            app.feed = Feed::Url(None);
            app.fed = None;
        }
    }
    let mut listed = match link::restore(&fragment) {
        Ok(fields) => fields,
        Err(reason) => {
            app.borrow_mut().link_error = Some(reason);
            vec![("view", String::new())]
        }
    };
    if link::setting(&listed, "view").is_some_and(|name| View::parse(name).is_none()) {
        // Leave the selector empty and discard the whole picture, including
        // shared settings like pace that could start a different animation.
        listed.clear();
        listed.push(("view", String::new()));
    }
    obey(fields, &listed)?;
    app.borrow_mut().detector.clear_focus();
    app.borrow_mut().gaps.load();
    if link::setting(&listed, "experiment") == Some("tree") {
        app.borrow_mut().tree.replay(&fragment);
    } else {
        app.borrow_mut().tree.load();
    }
    mark(window, true);
    let pose = link::setting(&listed, "pose").and_then(Pose::parse);
    {
        let mut app = app.borrow_mut();
        app.orbit.orthographic = link::setting(&listed, "ortho") != Some("0");
        app.linked = Some(pose);
        app.stale = true;
    }
    schedule(app);
    Ok(())
}

fn service_address(id: &str, element: &Element, credit: bool) -> Option<bool> {
    let selector = match id {
        "service-record" => return Some(credit),
        "service-plan" => "#service:not([hidden]) select:enabled",
        "service-added" => "#service[data-pool]:not([hidden]) input",
        "service-z" => "#service:not([hidden]) input",
        _ => return None,
    };
    Some(credit && element.matches(selector).unwrap_or(false))
}

impl App {
    /// Write the address of what is shown: the controls, the pose the
    /// camera sits on unmoved where that is not the view's own, and the
    /// perspective lens.
    pub(super) fn address(&self) {
        let Some(params) = &self.read().params else {
            return;
        };
        let opening = if self.read().shadows.is_some()
            || self.read().register.is_some()
            || self.read().tree
        {
            Pose::Front
        } else {
            self.detector.face.unwrap_or_else(|| params.view.pose())
        };
        let pose = (!self.moved && self.pose != opening).then(|| self.pose.name());
        let timed = self.read().sample.is_some();
        let fields = self
            .fields
            .iter()
            .filter(|field| self.address_field(field, params, timed));
        address(&self.window, fields, pose, self.orbit.orthographic, timed);
        mark(&self.window, !self.moved);
    }

    fn address_field(&self, field: &Field, params: &Params, timed: bool) -> bool {
        let read = self.read();
        let id = field.element().id();
        if matches!(
            id.as_str(),
            "port-direction" | "port-limit" | "port-step-limit"
        ) {
            return false;
        }
        if id == "via" {
            return params.view == View::Lab
                && !(read.shadows.is_some()
                    || read.timing.is_some()
                    || read.register.is_some()
                    || read.tree
                    || read.gaps);
        }
        if matches!(params.lab.bends, Bends::Via(_)) && !link::lab_field(&id) {
            return matches!(id.as_str(), "neighbors" | "pin-ray" | "pin-step")
                || (!timed && matches!(id.as_str(), "walk-bend" | "walk-warp" | "walk-transport"));
        }
        if matches!(id.as_str(), "direction" | "elapsed_ms") {
            return timed;
        }
        if timed && !link::lab_field(&id) {
            return false;
        }
        if let Field::Text(input) = field
            && (input == &self.tree.link || input == &self.tree.fold)
        {
            return read.tree;
        }
        if read.tree {
            return matches!(field, Field::Pick(pick) if pick == &self.controls.experiment);
        }
        if self.detector.inactive(field) {
            return false;
        }
        service_address(&id, field.element(), params.view == View::Credit)
            .unwrap_or_else(|| self.panel_field(field, params, read))
    }

    fn panel_field(&self, field: &Field, params: &Params, read: &Read) -> bool {
        let shadows = read.shadows.is_some();
        let timing = read.timing.is_some();
        let register = read.register.is_some();
        // Keep the launch in the panel, not in a dot-placement replay.
        match field {
            Field::Text(input) if input == &self.decision.checkpoint => params.view == View::Credit,
            Field::Pick(pick) if pick.id() == "credit-turn" => params.view == View::Credit,
            Field::Text(input) if self.decision.price.contains(input) => params.view == View::Paid,
            Field::Pick(pick) if pick == &self.controls.motion.steady => read.tilt_available,
            Field::Text(input) if input == &self.gaps.link => read.gaps,
            Field::Text(input) if input == &self.controls.motion.sweep_limit => read.band_visible,
            Field::Pick(pick) if pick == &self.controls.experiment => params.view == View::Lab,
            Field::Pick(pick)
                if pick == &self.controls.motion.hold
                    || pick == &self.controls.motion.shell_clock =>
            {
                params.view == View::Lab
                    && !shadows
                    && !timing
                    && !register
                    && !read.gaps
                    && if pick == &self.controls.motion.shell_clock {
                        CornerClock::available(&params.lab)
                    } else {
                        params.lab.shell_pair()
                    }
            }
            Field::Area(area) => !self.file_samples || area != &self.controls.input.samples,
            Field::Check(input) | Field::Text(input) if self.controls.register.owns(input) => {
                register
            }
            Field::Check(input) | Field::Text(input)
                if self.controls.timing.inputs.contains(input) =>
            {
                timing
            }
            Field::Pick(pick) if !shadows => pick != &self.controls.shadows.schedule,
            Field::Text(input) if !shadows => {
                let controls = &self.controls.shadows;
                input != &controls.tick
                    && input != &controls.phase
                    && !controls.shape.contains(input)
            }
            _ => true,
        }
    }

    pub(super) fn reject_unavailable_turn(&self, params: &Params) {
        // Preserve a followed link as written except for a turn the
        // selector rejected. Don't reserialize the pin or tour settings.
        let hash = self.window.location().hash().unwrap_or_default();
        let fragment = hash.strip_prefix('#').unwrap_or(&hash);
        if let Some(field) = fragment.split('&').find(|f| f.starts_with("steady="))
            && !matches!(link::read(field).next(), Some((_, mode)) if mode == self.controls.motion.steady.value())
        {
            let mut kept = fragment
                .split('&')
                .filter(|field| !field.starts_with("steady="))
                .collect::<Vec<_>>();
            // A legacy ring control can be the only thing selecting
            // Shape. Keep that path when the turn itself is unavailable.
            if matches!(params.lab.bends, Bends::Together(_))
                && !link::read(fragment).any(|(id, _)| matches!(id, "compose" | "hold"))
            {
                kept.push("compose=1");
            }
            replace_fragment(&self.window, &kept.join("&"));
        }
    }
}

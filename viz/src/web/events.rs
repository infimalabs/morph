use super::*;

pub(super) fn run() -> Result<(), JsValue> {
    let app = Rc::new(RefCell::new(App::new()?));
    gaps::bind(&app, &app.borrow().document)?;
    tree::bind(&app, &app.borrow().document)?;
    decision::bind(&app, &app.borrow().document)?;
    schedule(&app);
    let window = install_probe(&app)?;
    let controls = app.borrow().controls.clone();
    let document = app.borrow().document.clone();
    bind_inputs(&app, &controls)?;
    bind_feed(&app, &controls)?;
    detector::bind(&app, &document)?;
    neighbors::bind(&app, &document)?;
    bind_visibility(&app, &document)?;
    forecast::bind(&app, &document)?;
    bind_stream(&app, &document)?;
    projection::bind(&app, &document)?;
    bind_pose(&app, &document)?;
    bind_centre(&app, &controls, &document)?;
    let canvas = app.borrow().canvas.clone();
    bind_window(&app, &window, &document, &canvas)?;
    bind_pointer(&app, &canvas)?;
    bind_sliders(&app, &document)?;
    address::bind_address(&app, &window, &document)
}

// `morph.state()` reports what the last build and draw left behind.
fn install_probe(app: &Rc<RefCell<App>>) -> Result<Window, JsValue> {
    let probe = app.clone();
    let state = Closure::<dyn Fn() -> JsValue>::new(move || probe.borrow().probe());
    let hook = js_sys::Object::new();
    js_sys::Reflect::set(&hook, &"state".into(), state.as_ref())?;
    state.forget();
    let window = app.borrow().window.clone();
    js_sys::Reflect::set(&window, &"morph".into(), &hook)?;
    Ok(window)
}

fn bind_inputs(app: &Rc<RefCell<App>>, controls: &Controls) -> Result<(), JsValue> {
    waypoints::bind(&app.borrow().document, controls)?;
    for target in controls.targets() {
        let app = app.clone();
        // Input only marks the scene stale, so a burst of slider steps or
        // keystrokes before the next frame costs one rebuild.
        listen(&target, "input", move |_: Event| {
            app.borrow_mut().stale = true;
            schedule(&app);
        })?;
    }
    // Moving a slider the Rate walks is where the walk goes on from: the
    // library is asked again there and no travel is carried over.
    for slider in [
        &controls.motion.bend,
        &controls.path.transport,
        &controls.path.warp,
    ] {
        let app = app.clone();
        listen(slider, "input", move |_: Event| {
            {
                let mut app = app.borrow_mut();
                app.owed = [0.0; 3];
                app.stale = true;
            }
            schedule(&app);
        })?;
    }
    let clocks: [(EventTarget, &str); 2] = [
        (controls.motion.shell_clock.clone().into(), "change"),
        (controls.motion.sweep_limit.clone().into(), "input"),
    ];
    for (target, event) in clocks {
        let clock = app.clone();
        listen(&target, event, move |_: Event| {
            {
                let mut app = clock.borrow_mut();
                if let Some(Ok(sample)) = app.read.get().and_then(|read| read.sample.as_ref()) {
                    // A fresh time model starts from the frame already on screen.
                    app.controls
                        .motion
                        .bend
                        .set_value_as_number(sample.progress);
                    app.controls.motion.elapsed_ms.set_value("0");
                }
                app.clock = None;
                app.owed[0] = 0.;
                app.stale = true;
            }
            schedule(&clock);
        })?;
    }
    let redraws: [EventTarget; 11] = [
        controls.motion.steady.clone().into(),
        controls.display.stack.clone().into(),
        controls.display.knife.clone().into(),
        controls.display.knife_size.clone().into(),
        controls.display.bore_axis.clone().into(),
        controls.display.centre[0].clone().into(),
        controls.display.centre[1].clone().into(),
        controls.input.rate.clone().into(),
        controls.lag.clone().into(),
        controls.wrap.clone().into(),
        controls.run.clone().into(),
    ];
    for target in redraws {
        let app = app.clone();
        listen(&target, "input", move |_: Event| {
            app.borrow_mut().untold = true;
            schedule(&app);
        })?;
    }
    let rate = app.clone();
    listen(&controls.motion.pace, "input", move |_: Event| {
        {
            let mut app = rate.borrow_mut();
            app.untold = true;
            app.stale |= !app.controls.motion.direction.value().is_empty();
        }
        schedule(&rate);
    })?;
    Ok(())
}

fn bind_feed(app: &Rc<RefCell<App>>, controls: &Controls) -> Result<(), JsValue> {
    // Reading a file fills the editable text box, but does not publish it.
    let edited = app.clone();
    listen(&controls.input.samples, "input", move |_: Event| {
        let mut app = edited.borrow_mut();
        app.file_samples = false;
        app.controls.input.file.set_value("");
    })?;
    // A count typed in Exactly moves the Dots slider to its nearest step;
    // the slider moved by hand lets the typed count go.
    let (slid, typed) = (controls.clone(), controls.clone());
    listen(&controls.quantity.count, "input", move |_: Event| {
        slid.quantity.dots.set_value("");
    })?;
    listen(&controls.quantity.dots, "input", move |_: Event| {
        if let Some(count) = typed.typed() {
            typed
                .quantity
                .count
                .set_value_as_number((count as f64).log2());
        }
    })?;
    let load = app.clone();
    listen(&controls.input.file, "change", move |_: Event| {
        let file = load
            .borrow()
            .controls
            .input
            .file
            .files()
            .and_then(|files| files.get(0));
        let (Some(file), Ok(reader)) = (file, FileReader::new()) else {
            return;
        };
        let (done, target) = (load.clone(), reader.clone());
        let selection = file.clone();
        let loaded = Closure::once_into_js(move |_: Event| {
            let Some(text) = target.result().ok().and_then(|text| text.as_string()) else {
                return;
            };
            {
                let mut app = done.borrow_mut();
                let current = app
                    .controls
                    .input
                    .file
                    .files()
                    .and_then(|files| files.get(0));
                if current.as_ref() != Some(&selection) {
                    return; // An edit, link or newer selection superseded the read.
                }
                app.file_samples = true;
                app.unaddressed = true;
                app.controls.input.samples.set_value(&text);
                app.controls.input.feed.set_value("text");
                app.stale = true;
            }
            schedule(&done);
        });
        reader.set_onload(Some(loaded.unchecked_ref()));
        let _ = reader.read_as_text(&file);
    })?;
    Ok(())
}

fn bind_visibility(app: &Rc<RefCell<App>>, document: &Document) -> Result<(), JsValue> {
    let visible = app.clone();
    listen(document, "visibilitychange", move |_: Event| {
        if visible.borrow().document.hidden() {
            visible.borrow_mut().suspend();
        } else {
            schedule(&visible);
        }
    })?;
    Ok(())
}

fn bind_stream(app: &Rc<RefCell<App>>, document: &Document) -> Result<(), JsValue> {
    let (restart, button) = (app.clone(), element(document, "restart")?);
    listen(&button, "click", move |_: Event| {
        {
            let mut app = restart.borrow_mut();
            app.scene.forget_stream();
            app.stale = true;
        }
        schedule(&restart);
    })?;
    // Following a link can set Address, but only this button opens it.
    let (connect, button) = (app.clone(), element(document, "connect")?);
    listen(&button, "click", move |event: Event| {
        if !event.is_trusted() {
            return;
        }
        {
            let mut app = connect.borrow_mut();
            let address = app.controls.input.url.value();
            let url = address.trim();
            if app.document.hidden()
                || app.controls.view.value() != "stream"
                || app.controls.input.feed.value() != "url"
                || url.is_empty()
            {
                return;
            }
            if !app.controls.run.checked() {
                app.problem("Turn on Run before connecting to events.");
                return;
            }
            let form = match parse_rows(&app.controls.input.rows.value()) {
                Ok(form) => form,
                Err(reason) => {
                    app.problem(&reason.to_string());
                    return;
                }
            };
            app.scene.forget_stream();
            app.read.take();
            app.fed = Some(app.feed_key());
            app.feed = Feed::Url(Some(Listener::open(url.to_owned(), form, &connect)));
            app.stale = true;
        }
        schedule(&connect);
    })?;
    Ok(())
}

fn bind_pose(app: &Rc<RefCell<App>>, document: &Document) -> Result<(), JsValue> {
    // Each end of the gizmo fits the view along its axis. The end the eye
    // already sits on covers its opposite, so clicking it again turns the
    // view around.
    for pose in &Pose::ALL[..6] {
        let (app, pose) = (app.clone(), *pose);
        let end = element(document, &format!("pose-{}", pose.name()))?;
        listen(&end, "click", move |_: Event| {
            {
                let mut app = app.borrow_mut();
                let seated = !app.moved && app.pose == pose;
                app.pose = if seated { pose.opposite() } else { pose };
                app.reset_camera();
            }
            schedule(&app);
        })?;
    }
    // The ball at the centre poses Iso; the word under the gizmo switches
    // between the orthographic and perspective lenses.
    let (iso, ball) = (app.clone(), element(document, "pose-iso")?);
    listen(&ball, "click", move |_: Event| {
        {
            let mut app = iso.borrow_mut();
            app.pose = Pose::Iso;
            app.reset_camera();
        }
        schedule(&iso);
    })?;
    let (lens, word) = (app.clone(), element(document, "lens")?);
    listen(&word, "click", move |_: Event| {
        {
            let mut app = lens.borrow_mut();
            app.orbit.orthographic = !app.orbit.orthographic;
        }
        schedule(&lens);
    })?;
    Ok(())
}

fn bind_centre(
    app: &Rc<RefCell<App>>,
    controls: &Controls,
    document: &Document,
) -> Result<(), JsValue> {
    let (pick, button) = (app.clone(), element(document, "pick-centre")?);
    listen(&button, "click", move |_: Event| {
        {
            let mut app = pick.borrow_mut();
            app.neighbors.aim(false);
            if app.canvas.has_attribute("data-picking") {
                app.cancel_pick();
            } else {
                app.pose = [Pose::Side, Pose::Top, Pose::Front][app.read().axis];
                app.reset_camera();
                let _ = app.canvas.set_attribute("data-picking", "");
            }
        }
        schedule(&pick);
    })?;
    let (centre, button) = (app.clone(), element(document, "reset-centre")?);
    listen(&button, "click", move |_: Event| {
        centre.borrow_mut().set_centre([50.; 2]);
        schedule(&centre);
    })?;
    for select in [&controls.display.knife, &controls.display.bore_axis] {
        let app = app.clone();
        listen(select, "input", move |_: Event| app.borrow().cancel_pick())?;
    }
    Ok(())
}

fn bind_window(
    app: &Rc<RefCell<App>>,
    window: &Window,
    document: &Document,
    canvas: &HtmlCanvasElement,
) -> Result<(), JsValue> {
    let redraw = app.clone();
    listen(window, "resize", move |_: Event| schedule(&redraw))?;
    // Refitting an unmoved camera depends on the panel's footprint.
    for id in ["fold", "guide", "tour", "details"] {
        let (app, fold) = (app.clone(), element(document, id)?);
        listen(&fold, "toggle", move |_: Event| schedule(&app))?;
    }
    // A phone takes the context from a page left in the background. The
    // address carries the picture, so the page loaded again opens on it;
    // a context lost as the page opened would only be lost again.
    listen(canvas, "webglcontextlost", |event: Event| {
        event.prevent_default();
        refuse(&"the graphics context was lost".into());
    })?;
    let location = window.location();
    listen(canvas, "webglcontextrestored", move |_: Event| {
        if now() > 5000.0 {
            let _ = location.reload();
        }
    })?;
    Ok(())
}

fn bind_pointer(app: &Rc<RefCell<App>>, canvas: &HtmlCanvasElement) -> Result<(), JsValue> {
    let zoom = app.clone();
    listen(canvas, "wheel", move |event: WheelEvent| {
        event.prevent_default();
        let lines = if event.delta_mode() == WheelEvent::DOM_DELTA_LINE {
            16.0
        } else {
            1.0
        };
        let factor = (-event.delta_y() * lines * 0.0015).exp() as f32;
        zoom.borrow_mut()
            .zoom_at(event.offset_x(), event.offset_y(), factor);
        schedule(&zoom);
    })?;

    // The secondary button pans, so its menu stays shut over the canvas.
    listen(canvas, "contextmenu", |event: Event| {
        event.prevent_default()
    })?;
    bind_drag(app, canvas)?;
    let follow = app.clone();
    listen(canvas, "pointermove", move |event: PointerEvent| {
        let moved =
            follow
                .borrow_mut()
                .drag_to(event.pointer_id(), event.offset_x(), event.offset_y());
        if moved {
            schedule(&follow);
        }
    })?;
    // A drag ends with its pointer's release, cancellation or lost capture;
    // lifting either finger of a pinch leaves the other dragging.
    for kind in ["pointerup", "pointercancel", "lostpointercapture"] {
        let release = app.clone();
        listen(canvas, kind, move |event: PointerEvent| {
            let mut app = release.borrow_mut();
            let lifted = |drag: Option<Drag>| drag.is_some_and(|d| d.pointer == event.pointer_id());
            if lifted(app.pinch) {
                app.pinch = None;
            } else if lifted(app.drag) {
                app.unaddressed |= app.drag.is_some_and(|d| d.tip.is_some());
                app.drag = app.pinch.take();
            }
            drop(app);
            schedule(&release);
        })?;
    }
    let reset = app.clone();
    listen(canvas, "dblclick", move |_: Event| {
        reset.borrow_mut().reset_camera();
        schedule(&reset);
    })?;
    Ok(())
}

fn bind_drag(app: &Rc<RefCell<App>>, canvas: &HtmlCanvasElement) -> Result<(), JsValue> {
    let grab = app.clone();
    listen(canvas, "pointerdown", move |event: PointerEvent| {
        let pan = match event.button() {
            0 => event.shift_key(),
            1 | 2 => true,
            _ => return,
        };
        let mut app = grab.borrow_mut();
        if !pan && app.neighbors.aiming {
            app.pin_dot(event.offset_x(), event.offset_y());
            drop(app);
            schedule(&grab);
            return;
        }
        if !pan && app.canvas.has_attribute("data-picking") {
            app.pick_centre(event.offset_x(), event.offset_y());
            drop(app);
            schedule(&grab);
            return;
        }
        if app.canvas.set_pointer_capture(event.pointer_id()).is_err() {
            return;
        }
        let touch = Drag {
            pointer: event.pointer_id(),
            x: event.offset_x(),
            y: event.offset_y(),
            pan,
            tip: if !pan && app.drag.is_none() {
                let at = [event.offset_x(), event.offset_y()];
                if let Some(study) = &app.read().register {
                    let size = [
                        app.canvas.client_width() as f32,
                        app.canvas.client_height() as f32,
                    ];
                    register::grab(study, &app.orbit.matrix(app.aspect()), size, at)
                        .map(Tip::Register)
                } else if app.read().shadows.is_some() {
                    app.controls.shadows.grab(at).map(Tip::Phase)
                } else {
                    None
                }
            } else {
                None
            },
        };
        // A second finger down while one drags turns the drag into a pinch.
        if app.drag.is_some_and(|drag| drag.pointer != touch.pointer) {
            let released = app.drag.as_mut().and_then(|drag| drag.tip.take());
            app.unaddressed |= released.is_some();
            app.pinch = Some(touch);
        } else {
            app.drag = Some(touch);
        }
    })?;
    Ok(())
}

fn bind_sliders(app: &Rc<RefCell<App>>, document: &Document) -> Result<(), JsValue> {
    // A slider marked `data-key` moves that far under an arrow key, and ten
    // times as far with Shift or a page key; one marked `data-snap` lands a
    // drag, and its release, on a near multiple of its mark. A keyed move
    // and a landed release announce themselves as a move by hand does, and
    // such an announcement, which the page made, lands nowhere.
    fn marked(slider: &HtmlInputElement, name: &str) -> Option<f64> {
        let mark = slider.get_attribute(name)?.parse().ok()?;
        (mark > 0.0).then_some(mark)
    }
    fn ends(slider: &HtmlInputElement) -> Option<(f64, f64)> {
        Some((slider.min().parse().ok()?, slider.max().parse().ok()?))
    }
    fn announce(slider: &HtmlInputElement) {
        if let Ok(input) = Event::new("input") {
            let _ = slider.dispatch_event(&input);
        }
    }
    let sliders = document.query_selector_all("input[type=range]")?;
    let stops = crate::scene::turn_stops();
    let ticks = element(document, "knife-stops")?;
    for (value, name) in stops.into_iter().zip(["golden", "plastic 1", "plastic 2"]) {
        let tick = document.create_element("option")?;
        tick.set_attribute("value", &value.to_string())?;
        tick.set_attribute("label", name)?;
        ticks.append_child(&tick)?;
    }
    for slider in (0..sliders.length()).filter_map(|index| sliders.item(index)) {
        bind_slider(app, slider.dyn_into()?, stops, marked, ends, announce)?;
    }
    Ok(())
}

fn bind_slider(
    app: &Rc<RefCell<App>>,
    slider: HtmlInputElement,
    stops: [f64; 3],
    marked: fn(&HtmlInputElement, &str) -> Option<f64>,
    ends: fn(&HtmlInputElement) -> Option<(f64, f64)>,
    announce: fn(&HtmlInputElement),
) -> Result<(), JsValue> {
    let cut = slider.id() == "knife-size";
    for kind in ["input", "change"] {
        let moved = slider.clone();
        listen(&slider, kind, move |event: Event| {
            let (true, Some(unit), Some((low, high))) = (
                event.is_trusted(),
                marked(&moved, "data-snap"),
                ends(&moved),
            ) else {
                return;
            };
            let shown = moved.value_as_number();
            let landed = if cut {
                slider::snap_stop(shown, &stops)
            } else {
                None
            }
            .unwrap_or_else(|| slider::snapped(shown, low, high, unit));
            if landed != shown {
                moved.set_value_as_number(landed);
                // A drag's own input is already heard; a release is not.
                if event.type_() == "change" {
                    announce(&moved);
                }
            }
        })?;
    }
    let (moved, app) = (slider.clone(), app.clone());
    listen(&slider, "keydown", move |event: KeyboardEvent| {
        let steps = match event.key().as_str() {
            "ArrowRight" | "ArrowUp" => 1.0,
            "ArrowLeft" | "ArrowDown" => -1.0,
            "PageUp" => 10.0,
            "PageDown" => -10.0,
            _ => return,
        };
        let steps = if event.shift_key() {
            10.0 * steps
        } else {
            steps
        };
        let (Some(key), Some((low, high))) = (marked(&moved, "data-key"), ends(&moved)) else {
            return;
        };
        event.prevent_default();
        let shown = moved.value_as_number();
        let next = slider::keyed(shown, low, high, key, steps);
        if next == shown {
            return;
        }
        moved.set_value_as_number(next);
        // No borrow of the app is held while the slider's own
        // listeners hear of the move.
        announce(&moved);
        app.borrow_mut().unaddressed = true;
        schedule(&app);
    })?;
    Ok(())
}

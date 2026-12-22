use super::*;

/// The longest a frame counts for, in milliseconds: one later than this, as
/// after a slow draw, moves the walk no further.
const LATE: f64 = 100.0;
/// Rebuilds a playing walk makes for each one it times: timing a frame
/// waits for the GPU to finish it, which a moving picture cannot spare.
const SAMPLED: u32 = 30;

/// Rebuild if stale, advance a turn or a playing morph, then draw, once on
/// the next animation frame however many events ask before it. Motion in
/// progress asks for the frame after.
pub(super) fn schedule(app: &Rc<RefCell<App>>) {
    let mut queued = app.borrow_mut();
    if queued.stale {
        queued.projection.clear();
    }
    if queued.queued.is_some() || queued.document.hidden() {
        return;
    }
    let frame_app = app.clone();
    let frame = Closure::once(move |now: f64| {
        let (moving, read) = {
            let mut app = frame_app.borrow_mut();
            app.queued = None;
            // A camera turn changes no settings. Only a rebuild or an
            // input that affects drawing needs a fresh control snapshot.
            if app.stale || app.untold {
                app.read.take();
                app.show_turn();
            }
            let rebuilt = app.stale;
            if app.stale {
                app.stale = false;
                app.rebuild();
                // Rebuilding the same placement retains its worker, including
                // when just the paint changed. Any other build retires it.
                if !matches!(
                    app.scene.spacing.as_ref().map(|s| &s.status),
                    Some(Status::Worker(_))
                ) {
                    cancel_spacing();
                }
            } else if app.detector.dirty {
                app.redraw_detector();
            }
            if std::mem::take(&mut app.untold) {
                app.show_rate();
                app.show_pace();
                if app.reading {
                    let shape = app.read().params.as_ref().and_then(|p| p.stream.shape);
                    if app.scene.retune_wave(shape) {
                        app.upload_wave();
                    }
                }
                if app.summarized {
                    app.show_summary();
                }
            }
            let playing = app.play(now);
            if playing || app.knife().is_some() {
                app.stop_spacing();
            }
            let streaming = app.stream();
            let gliding = app.refit(now);
            app.draw();
            if std::mem::take(&mut app.unaddressed) {
                app.address();
            }
            let moving = gliding || playing || streaming;
            if !playing {
                app.rest();
            }
            let pending = app
                .scene
                .spacing
                .as_ref()
                .is_some_and(|s| matches!(s.status, Status::Unread));
            let quiet = pending
                && !moving
                && app.drag.is_none()
                && app
                    .body
                    .query_selector("input[type=range]:active")
                    .ok()
                    .flatten()
                    .is_none();
            let reads = quiet && app.knife().is_none();
            (moving || (reads && rebuilt), reads && !rebuilt)
        };
        if moving {
            schedule(&frame_app);
        }
        if read {
            start_spacing(&frame_app);
        }
    });
    if let Ok(id) = queued
        .window
        .request_animation_frame(frame.as_ref().unchecked_ref())
    {
        queued.queued = Some((id, frame));
    }
}

#[wasm_bindgen(module = "/src/web/spacing.js")]
extern "C" {
    fn cancel_spacing();

    #[wasm_bindgen(catch)]
    fn dispatch(
        bindings: &js_sys::JsString,
        module: JsValue,
        chart: usize,
        aligned: bool,
        points: &[f32],
        stride: usize,
        receive: &JsValue,
    ) -> Result<(), JsValue>;
}

const CHARTS: [morph::experimental::bend::Chart; 5] = {
    use morph::experimental::bend::Chart::{Ball, Cylinder, Disk, Sphere, Square};
    [Disk, Sphere, Ball, Square, Cylinder]
};

/// Entry from the worker, on a private copy of the drawn positions.
#[wasm_bindgen]
pub fn read_spacing(
    chart: usize,
    aligned: bool,
    xyz: &[f32],
    report: &js_sys::Function,
) -> Option<f64> {
    crate::scene::packed(CHARTS[chart], aligned, xyz, |pair| {
        report.call1(&JsValue::NULL, &pair.into()).unwrap_throw();
    })
    .map(|[_, hole]| hole)
}

fn start_spacing(app: &Rc<RefCell<App>>) {
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(thread_local_v2, js_namespace = ["import", "meta"], js_name = url)]
        static URL: js_sys::JsString;
    }
    let reader = app.clone();
    let receive =
        Closure::<dyn Fn(Option<f64>, Option<f64>, bool)>::new(move |pair, hole, failed| {
            let mut app = reader.borrow_mut();
            let Some(spacing) = &mut app.scene.spacing else {
                return;
            };
            spacing.status = match (pair, hole, failed) {
                (_, _, true) => Status::Failed,
                (Some(pair), None, _) => Status::Worker(Some(pair)),
                (Some(pair), Some(hole), _) => Status::Done(Some([pair, hole])),
                _ => Status::Done(None),
            };
            if !app.stale {
                app.show_summary();
            }
        })
        .into_js_value();
    let mut app = app.borrow_mut();
    let scene = &mut app.scene;
    let spacing = scene.spacing.as_mut().unwrap();
    let chart = CHARTS
        .iter()
        .position(|&chart| chart == spacing.placement.chart)
        .unwrap();
    spacing.status = Status::Worker(None);
    let started = URL.with(|url| {
        dispatch(
            url,
            wasm_bindgen::module(),
            chart,
            spacing.placement.aligned,
            &scene.points,
            STRIDE,
            &receive,
        )
    });
    if started.is_err() {
        cancel_spacing();
        spacing.status = Status::Failed;
        app.show_summary();
    }
}

impl App {
    pub(super) fn stop_spacing(&mut self) {
        if let Some(spacing) = &mut self.scene.spacing
            && matches!(spacing.status, Status::Worker(_))
        {
            cancel_spacing();
            spacing.status = Status::Unread;
        }
    }

    pub(super) fn suspend(&mut self) {
        if let Some((id, _frame)) = self.queued.take() {
            let _ = self.window.cancel_animation_frame(id);
        }
        // Keep the walk's direction, but never charge it for hidden time.
        self.clock = None;
        self.stop_spacing();
        if let Feed::Url(Some(listener)) = &self.feed {
            listener.stop("Disconnected while hidden. Connect to events starts a new stream.");
        }
    }

    /// Recompute the scene from the controls and upload it. The upload's
    /// time waits for the GPU to take the buffers, not just the copies
    /// queuing them.
    fn rebuild(&mut self) {
        let started = now();
        self.decision.clear();
        let previous_face = self.detector.face.take();
        self.detector.dirty = false;
        let Some(mut params) = self.read().params.clone() else {
            self.clear_view();
            return;
        };
        let fitted = self.scene.bounds;
        self.prepare_feed(&mut params);
        // The library is timed only where the time is shown: a sampled
        // build, and each stream read.
        let timed = self.clock.is_none() || self.untimed + 1 >= SAMPLED;
        self.untimed = if timed { 0 } else { self.untimed + 1 };
        let clock: fn() -> f64 = now;
        self.scene.watch.clock = (timed || params.view == View::Stream).then_some(clock);
        let built = self.build_scene(&params);
        self.prepare_scene(&params, built.is_ok());
        let computed = now();
        if built.is_ok() {
            self.decision.open(&params, &self.scene);
        }
        self.points.upload(&self.gl, &self.scene.points);
        self.points.widen(&self.gl, &self.scene.sizes);
        self.lines.upload(&self.gl, &self.scene.lines);
        if timed {
            self.gl.finish();
        }
        let uploaded = now();
        self.label();
        self.update_panel(&params, built.is_ok());
        self.reading = params.view == View::Stream && built.is_ok();
        self.summarized = built.is_ok() && !self.reading;
        self.show_pace();
        match built {
            Ok(()) if self.reading => self.summarize(None),
            Ok(()) => self.show_summary(),
            Err(refusal) => self.problem(&refusal),
        }
        let vertices = self.points.vertices + self.lines.vertices;
        let library = self.scene.watch.library;
        self.measured = timed.then_some((
            vertices,
            [library, computed - started - library, uploaded - computed],
        ));
        self.seat_camera(&params, fitted, previous_face);
    }

    fn clear_view(&mut self) {
        (self.feed, self.fed) = (Feed::BuiltIn(Replay::Demo), None);
        self.scene = Scene::default();
        self.points.vertices = 0;
        self.lines.vertices = 0;
        self.reading = false;
        self.summarized = false;
        self.marks[0].clear();
        let _ = self.body.set_attribute("data-view", "");
        self.output.timing.show("");
        let error = self.link_error.take();
        self.problem(
            error
                .as_deref()
                .unwrap_or("View unavailable. Choose a view."),
        );
    }

    fn prepare_feed(&mut self, params: &mut Params) {
        // A new feed, or new text or address for it, starts an empty stream;
        // anything else re-reads the samples so far.
        if params.view == View::Stream {
            let key = self.feed_key();
            if self.fed.as_ref() != Some(&key) {
                self.scene.forget_stream();
                self.feed = self.connect();
                self.fed = Some(key);
            }
            match &self.feed {
                Feed::BuiltIn(replay) => {
                    replay.configure(&mut params.stream);
                    self.scene.rewind_stream(self.read().stop.unwrap_or(0));
                }
                Feed::Text { .. } if self.controls.input.aligned.checked() => {
                    params.stream.align(&self.controls.input.samples.value());
                }
                _ => {}
            }
            if matches!(
                self.feed,
                Feed::Text { .. } | Feed::Rows { .. } | Feed::Url(_)
            ) {
                params.stream.rows = parse_rows(&self.controls.input.rows.value());
            }
        } else {
            self.forecast.clear();
            (self.feed, self.fed) = (Feed::BuiltIn(Replay::Demo), None);
        }
    }

    fn build_scene(&mut self, params: &Params) -> Result<(), String> {
        let gaps = self.read().gaps;
        let tree = self.read().tree;
        let shadows = self.read().shadows;
        let timing = self.read().timing;
        let sample_error = self
            .read()
            .sample
            .as_ref()
            .and_then(|sample| sample.as_ref().err())
            .copied();
        if let Some(reason) = self.read().path_error.or(sample_error) {
            self.scene = Scene::default();
            Err(reason.to_owned())
        } else if gaps {
            self.gaps.draw(&mut self.scene);
            Ok(())
        } else if tree {
            self.tree.draw(&mut self.scene);
            Ok(())
        } else if let Some(launch) = shadows {
            self.controls
                .shadows
                .show(launch, launch.draw(&mut self.scene));
            Ok(())
        } else if let Some(study) = self.read.get().and_then(|read| read.register.as_ref()) {
            study.draw(&mut self.scene);
            self.controls.register.show(study);
            Ok(())
        } else if let Some(settings) = timing {
            self.controls
                .timing
                .show(settings, &settings.draw(&mut self.scene));
            Ok(())
        } else {
            self.scene
                .build(params)
                .map_err(|error| match (error, params.lab.source) {
                    (Refusal::Rests, Source::Rests(_)) => {
                        "cubic: could not certify three distinct real roots".to_owned()
                    }
                    (Refusal::Clocks, Source::Rests(_)) => {
                        "cubic: three distinct real roots found; could not place dots at this count"
                            .to_owned()
                    }
                    _ => error.to_string(),
                })
        }
    }

    fn prepare_scene(&mut self, params: &Params, built: bool) {
        if built
            && params.view == View::Lab
            && matches!(params.lab.bends, Bends::Cantor)
            && params.lab.source != Source::PlasticDisk
            && self.controls.experiment.value() == "dots"
        {
            self.detector.show(&mut self.scene);
        }
        let parts = params.lab.parts();
        if parts != self.parts {
            // Each chart on the way and the middle of each leg is a mark.
            let mark = 0.5 / parts.0 as f64;
            let _ = self
                .controls
                .motion
                .bend
                .set_attribute("data-snap", &mark.to_string());
        }
        self.parts = parts;
    }

    fn update_panel(&mut self, params: &Params, built: bool) {
        let read = self.read.get_or_init(|| self.controls.read());
        let blocked = !read.tilt_available;
        let steady = &self.controls.motion.steady;
        if steady.disabled() != blocked {
            steady.set_disabled(blocked);
        }
        if blocked && steady.selected_index() != 0 {
            steady.set_selected_index(0);
        }
        let register = read.register.is_some();
        let to = match params.lab.bends {
            _ if read.gaps => "gaps",
            _ if read.tree => "tree",
            _ if read.shadows.is_some() => "shadows",
            _ if register => "register",
            _ if read.timing.is_some() => "timing",
            _ if params.lab.source == Source::PlasticDisk => "fixed-disk",
            Bends::Stay => "none",
            Bends::Mirrors => "mirrors",
            Bends::Cantor => "cantor",
            Bends::Straight(_) | Bends::Together(_) | Bends::Via(_) => "route",
        };
        // Golden uses a different sequence when the route needs a third share.
        let deal = (params.view == View::Lab && to == "route" && built).then(|| {
            (
                params.lab.source,
                params.lab.rays(),
                self.scene.points.len() / STRIDE,
            )
        });
        self.neighbors
            .update(deal, &self.scene.points, self.linked.is_some());
        if to == "route" && params.view == View::Lab && built {
            self.output.material.show(&self.scene.material);
        }
        let painted = match params.lab.painted() {
            Paint::Arrival => "arrival",
            Paint::Owner => "owner",
            Paint::Pair => "pair",
            Paint::Nested => "nested",
            Paint::Crowded => "crowded",
            Paint::Spin => "spin",
        };
        let marks = [
            ("data-view", read.view.as_str()),
            ("data-feed", read.feed.as_str()),
            ("data-to", to),
            ("data-paint", painted),
            (
                "data-shell",
                if to == "route" && params.lab.shell_pair() {
                    "yes"
                } else {
                    "no"
                },
            ),
            ("data-band", if read.band_visible { "yes" } else { "no" }),
        ];
        for ((name, value), kept) in marks.into_iter().zip(&mut self.marks) {
            if kept != value {
                let _ = self.body.set_attribute(name, value);
                kept.clear();
                kept.push_str(value);
            }
        }
        self.update_layout(&params.lab);
        self.update_readouts(params);
    }

    fn update_layout(&mut self, lab: &Lab) {
        let source = &self.controls.quantity.source;
        if matches!(lab.source, Source::Crystal | Source::Seven)
            && source.length() > 2
            && let Some(bank) = layout_bank(source)
        {
            park_research_layout(source, &bank);
        }
        let tooltip = lab.tooltip();
        if self.source_tip != tooltip {
            self.controls.quantity.source.set_title(&tooltip);
            if let Ok(Some(option)) = source.query_selector("option[data-research]:checked") {
                option.set_text_content(Some(lab.layout_label()));
            }
            self.source_tip = tooltip;
        }
        // Keep a saved Pair selected when Golden draws it as Owner, but do
        // not offer the redundant choice in the menu.
        let hide_pair = lab.source == Source::Golden;
        let label = if hide_pair {
            "pair (saved): draws owner on golden"
        } else {
            "pair: first cell’s hue, second cell’s shade"
        };
        if self.pair_entry != label
            && let Ok(Some(option)) = self
                .controls
                .path
                .paint
                .query_selector("option[value=pair]")
        {
            option.set_text_content(Some(label));
            let _ = option.toggle_attribute_with_force("hidden", hide_pair);
            self.pair_entry = label;
        }
    }

    fn update_readouts(&mut self, params: &Params) {
        let t = params.lab.elapsed();
        let chain = params.lab.transport(&params.steps);
        self.transport_moves = chain.as_ref().is_ok_and(|chain| {
            chain
                .runs()
                .iter()
                .any(|run| run.whole != morph::LogScale::IDENTITY)
        });
        let transport = match chain {
            Ok(chain) => match chain.runs() {
                _ if !self.transport_moves => format!("t {t:.2} · no motion"),
                [run] => {
                    let factor = run.part.factor().unwrap_or(f64::NAN);
                    if (0.0005..1e4).contains(&factor) {
                        format!("t {t:.2} · g^t {factor:.3}")
                    } else {
                        format!("t {t:.2} · g^t {factor:.2e}")
                    }
                }
                _ => format!("t {t:.2} · ½ → {:.3}", chain.carry(0.5).unwrap_or(f64::NAN)),
            },
            Err(_) => format!("t {t:.2} · invalid steps"),
        };
        self.output.transport_out.show(&transport);
        self.output
            .warp_out
            .show(&format!("w {:.3}", warp_at(params.lab.warp)));
        let progress = match &self.read().sample {
            Some(Ok(sample)) => format!("→ {:.2}", sample.progress),
            Some(Err(_)) => String::new(),
            None => format!("{:.2}", params.lab.share),
        };
        self.output.bend_out.show(&progress);
        let read = self.read();
        let elapsed = (params.view == View::Lab
            && CornerClock::available(&params.lab)
            && !matches!(&read.sample, Some(Err(_))))
        .then(|| {
            let elapsed = read
                .sweep
                .as_ref()
                .map_or(params.lab.share, |(_, elapsed)| *elapsed);
            format!("Elapsed fraction {elapsed:.3}")
        });
        let band = if read.band_visible {
            match read.band {
                Some(Err(reason)) => reason.to_owned(),
                Some(Ok(())) if matches!(&read.sample, Some(Err(_))) => String::new(),
                Some(Ok(())) => {
                    let (_, at) = read.sweep.as_ref().unwrap();
                    format!(
                        "Elapsed fraction {at:.3}. Bounded at both polar edges. Rate moves only Progress."
                    )
                }
                None => format!(
                    "Elapsed fraction {:.3}. Uniform progress peaks at {:.3} at the circle, on both polar edges.",
                    params.lab.share,
                    core::f64::consts::PI.sqrt() / 2.,
                ),
            }
        } else {
            String::new()
        };
        self.output
            .corner_out
            .show(elapsed.as_deref().unwrap_or(""));
        self.output.band_out.show(&band);
        self.output.count_out.show(&params.count.to_string());
        self.output.turns_out.show(&params.turns.to_string());
        for (out, value) in [
            (&mut self.output.miss_out, params.paid.miss),
            (&mut self.output.alarm_out, params.paid.alarm),
            (&mut self.output.fee_out, params.paid.fee),
        ] {
            out.show(&value.to_string());
        }
        self.show_rate();
    }

    fn seat_camera(&mut self, params: &Params, fitted: [f32; 6], previous_face: Option<Pose>) {
        // A view keeps its own camera: leaving one saves it, and returning
        // to one the user had moved restores it as it was left. A view not
        // yet shown opens from its own pose, and one left unmoved refits
        // from the pose it was left in. On the view shown, new bounds refit
        // a camera the user has not moved, so a shorter credit history stays
        // in view; a deliberate turn, pan or zoom is kept until
        // double-click. An address just followed overrides all of it: the
        // camera fits from the pose it lists, or from the view's own.
        let refit = !self.moved && self.scene.bounds != fitted;
        // Iso looks almost down the plastic area axis. Start face-on and
        // keep a separate orbit so zooming into the dots cannot hide it.
        let (seat, opening) = if self.read().gaps {
            (6, Pose::Iso)
        } else if self.read().tree {
            (8, Pose::Front)
        } else if self.read().shadows.is_some() {
            (4, Pose::Front)
        } else if self.read().register.is_some() {
            (7, Pose::Front)
        } else if self.read().timing.is_some() {
            (5, Pose::Iso)
        } else {
            (params.view as usize, params.view.pose())
        };
        if self.shown == Some(seat) {
            if refit {
                self.reset_camera();
            }
        } else {
            if let Some(left) = self.shown.replace(seat) {
                self.seats[left] = Some((self.orbit, self.pose, self.moved));
            }
            match self.seats[seat] {
                Some((orbit, pose, true)) => {
                    // The lens is the page's, not the seat's.
                    let orthographic = self.orbit.orthographic;
                    (self.orbit, self.pose, self.moved) = (orbit, pose, true);
                    self.orbit.orthographic = orthographic;
                }
                seat => {
                    self.pose = seat.map_or(opening, |(_, pose, _)| pose);
                    self.reset_camera();
                }
            }
        }
        if self.linked.is_none() && previous_face != self.detector.face {
            self.face_detector();
        }
        if let Some(pose) = self.linked.take() {
            self.pose = pose.or(self.detector.face).unwrap_or(opening);
            self.reset_camera();
            self.reject_unavailable_turn(params);
            self.unaddressed = false;
        }
    }

    pub(super) fn show_pace(&mut self) {
        if let Some(sample) = &self.read().sample {
            let label = match sample {
                Ok(sample) => format!("{:+} {}/s", sample.rate, self.parts.1),
                Err(_) => "no sample".to_owned(),
            };
            self.pace_out.show(&label);
            return;
        }
        let stop = self.read().pace;
        match self.walks().into_iter().flatten().next() {
            Some(walk) => self.pace_out.show(&Pace::text(stop, walk.unit)),
            None => self.pace_out.show("still"),
        }
    }

    /// Bend walks a leg or sweep at a time, Warp and Transport a sweep at a
    /// time. All turn back at their ends.
    fn walks(&self) -> [Option<Walk>; 3] {
        let read = self.read();
        let Some(params) = &read.params else {
            return [None, None, None];
        };
        if read.sample.is_some()
            || read.path_error.is_some()
            || params.view != View::Lab
            || read.gaps
            || read.tree
            || read.shadows.is_some()
            || read.register.is_some()
            || read.timing.is_some()
            || params.lab.source == Source::PlasticDisk
        {
            return [None, None, None];
        }
        let controls = &self.controls;
        let amounts = [
            (&controls.motion.bend, params.lab.share, self.parts),
            (&controls.path.warp, params.lab.warp, (1, "sweep")),
            (&controls.path.transport, params.lab.transport, (1, "sweep")),
        ];
        std::array::from_fn(|slot| {
            // Keep the selection and amount for the next moving route.
            if !read.walks[slot] || (slot == 2 && !self.transport_moves) {
                return None;
            }
            if slot == 0 && (!params.lab.progress_moves() || matches!(read.band, Some(Err(_)))) {
                return None;
            }
            if slot != 0 && read.band.is_some() {
                return None;
            }
            let (slider, shown, (parts, unit)) = amounts[slot];
            Some(Walk {
                slider: slider.clone(),
                shown,
                slot,
                unit,
                size: 1.0 / parts as f64,
                span: parts as f64,
            })
        })
    }

    /// Walk the shown view's sliders at the Rate; true while any moves. Each
    /// frame moves on from the value a slider shows, so a value the user
    /// set is where it continues; only the travel not yet shown and, while
    /// they move, the lab's directions are kept between frames, and walks
    /// that start head forward. The active clock advances at a constant
    /// rate, so under transport ln g^t = t ln g does too. The scene
    /// rebuilds at each value.
    fn play(&mut self, now: f64) -> bool {
        let last = self.clock.replace(now);
        let stop = if self.summarized { self.read().pace } else { 0 };
        let mut walks = self.walks().into_iter().flatten().peekable();
        let (Some(pace), Some(_)) = (Pace::at(stop), walks.peek()) else {
            (self.clock, self.owed, self.back) = (None, [0.0; 3], [false; 3]);
            return false;
        };
        let elapsed = last.map_or(0.0, |last| (now - last).min(LATE));
        for walk in walks {
            let shown = if walk.slot == 0 {
                self.read().sweep.as_ref().map_or(walk.shown, |(_, at)| *at)
            } else {
                walk.shown
            };
            // In units from the end the walk is leaving; a value a rounding
            // away from a whole unit is that unit.
            let mut at = shown / walk.size;
            if (at - at.round()).abs() < 1e-9 {
                at = at.round();
            }
            let back = self.back[walk.slot];
            if back {
                at = walk.span - at;
            }
            let (mut at, owed) = pace.step(at, self.owed[walk.slot], elapsed);
            self.owed[walk.slot] = owed;
            if at >= walk.span {
                at = walk.span;
                self.back[walk.slot] = !back;
            }
            if back {
                at = walk.span - at;
            }
            let value = at * walk.size;
            if value != shown {
                let progress = if walk.slot == 0 {
                    self.read()
                        .sweep
                        .as_ref()
                        .map_or(value, |(clock, _)| clock.progress(value))
                } else {
                    value
                };
                walk.slider.set_value_as_number(progress);
                self.stale = true;
            }
        }
        true
    }
}

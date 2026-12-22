use super::*;

/// Samples an event source has sent and not yet read, and how it stands.
struct Inbox {
    samples: VecDeque<i64>,
    /// Tokens in its messages that were not numbers.
    skipped: usize,
    /// With a declared row form: its reader, and the ticks it placed.
    rows: Option<Rows>,
    ticks: VecDeque<Option<i64>>,
    state: &'static str,
    /// Whether anything changed since the summary last showed it.
    changed: bool,
}

/// An open `EventSource` filling an inbox; dropping it closes the source.
pub(super) struct Listener {
    url: String,
    source: Option<EventSource>,
    inbox: Rc<RefCell<Inbox>>,
    _handlers: [Closure<dyn FnMut(Event)>; 3],
}

impl Listener {
    pub(super) fn open(url: String, form: Option<RowForm>, app: &Rc<RefCell<App>>) -> Self {
        // Events wake the renderer. An open but quiet source needs no frames.
        let owner = Rc::downgrade(app);
        let wake = move || {
            if let Some(app) = owner.upgrade() {
                schedule(&app);
            }
        };
        let inbox = Rc::new(RefCell::new(Inbox {
            samples: VecDeque::new(),
            skipped: 0,
            rows: form.map(Rows::new),
            ticks: VecDeque::new(),
            state: "connecting",
            changed: true,
        }));
        let source = EventSource::new(&url).ok();
        let told = |state: &'static str| {
            let inbox = inbox.clone();
            let wake = wake.clone();
            move |_: Event| {
                let mut inbox = inbox.borrow_mut();
                (inbox.state, inbox.changed) = (state, true);
                wake();
            }
        };
        let opened = Closure::<dyn FnMut(Event)>::new(told("connected"));
        let failed = told("reconnecting");
        let closed = told("closed: the address did not answer with text/event-stream");
        let watched = source.clone();
        let error = Closure::<dyn FnMut(Event)>::new(move |event: Event| match &watched {
            Some(source) if source.ready_state() == EventSource::CLOSED => closed(event),
            _ => failed(event),
        });
        let messages = inbox.clone();
        let message = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
            let Some(data) = event.unchecked_into::<MessageEvent>().data().as_string() else {
                return;
            };
            let mut inbox = messages.borrow_mut();
            let inbox = &mut *inbox;
            if let Some(rows) = &mut inbox.rows {
                inbox.ticks.extend(rows.text(&data));
            } else {
                let (samples, skipped) = parse_samples(&data);
                inbox.samples.extend(samples);
                inbox.skipped += skipped;
            }
            inbox.changed = true;
            wake();
        });
        match &source {
            Some(source) => {
                source.set_onopen(Some(opened.as_ref().unchecked_ref()));
                source.set_onerror(Some(error.as_ref().unchecked_ref()));
                source.set_onmessage(Some(message.as_ref().unchecked_ref()));
            }
            None => inbox.borrow_mut().state = "refused: not an address EventSource opens",
        }
        Self {
            url,
            source,
            inbox,
            _handlers: [opened, error, message],
        }
    }

    pub(super) fn stop(&self, reason: &'static str) {
        if let Some(source) = &self.source
            && source.ready_state() != EventSource::CLOSED
        {
            source.set_onopen(None);
            source.set_onerror(None);
            source.set_onmessage(None);
            source.close();
            let mut inbox = self.inbox.borrow_mut();
            (inbox.state, inbox.changed) = (reason, true);
        }
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.stop("closed");
    }
}

/// Where the stream's samples come from.
pub(super) enum Feed {
    BuiltIn(Replay),
    Unknown,
    /// Pasted or loaded samples, and the tokens that were not numbers.
    Text {
        samples: Vec<i64>,
        skipped: usize,
    },
    /// Pasted or loaded rows in a declared form, and every tick they place.
    Rows {
        rows: Rows,
        ticks: Vec<Option<i64>>,
    },
    Url(Option<Listener>),
}

impl App {
    /// The feed kind with the text or address it reads.
    pub(super) fn feed_key(&self) -> String {
        let feed = &self.read().feed;
        let detail = match feed.as_str() {
            "text" => self.controls.input.samples.value(),
            "url" => self.controls.input.url.value(),
            _ => String::new(),
        };
        let rows = self.controls.input.rows.value();
        format!("{feed}\n{detail}\n{rows}")
    }

    pub(super) fn connect(&self) -> Feed {
        match self.read().feed.as_str() {
            "text" => {
                let text = self.controls.input.samples.value();
                match parse_rows(&self.controls.input.rows.value()) {
                    Ok(Some(form)) => {
                        let mut rows = Rows::new(form);
                        let ticks = rows.text(&text);
                        Feed::Rows { rows, ticks }
                    }
                    _ => {
                        let (samples, skipped) = parse_samples(&text);
                        Feed::Text { samples, skipped }
                    }
                }
            }
            "url" => Feed::Url(None),
            key => Replay::open(key).map_or(Feed::Unknown, Feed::BuiltIn),
        }
    }

    pub(super) fn show_rate(&mut self) {
        let rate = self.read().rate;
        self.output.rate_out.show(&format!("{rate}/frame"));
    }

    /// More work *now*, not just a source that might have more later.
    pub(super) fn pending_samples(&self) -> bool {
        let read = self.scene.fed();
        self.scene.replaying().is_some()
            || self.read().run
                && read < LIMIT
                && match &self.feed {
                    Feed::BuiltIn(replay) => self.read().stop.is_some_and(|s| read < replay.end(s)),
                    Feed::Unknown | Feed::Url(None) => false,
                    Feed::Text { samples, .. } => read < samples.len(),
                    Feed::Rows { rows, ticks } => read < ticks.len() / rows.form.channels.len(),
                    Feed::Url(Some(listener)) => {
                        let inbox = listener.inbox.borrow();
                        !inbox.samples.is_empty() || !inbox.ticks.is_empty()
                    }
                }
    }

    pub(super) fn upload_wave(&mut self) {
        self.points.upload(&self.gl, &self.scene.points);
        self.summarize(None);
    }

    /// Read this frame's samples into the stream and upload the dots that
    /// changed: only the new ones, unless the stream laid every dot again.
    /// Stored samples read again after a setting change go first, even when
    /// Run is off. True while the next frame has work.
    pub(super) fn stream(&mut self) -> bool {
        let run = self.read().run;
        if let Feed::Url(Some(listener)) = &self.feed {
            if !self.reading || !run {
                listener.stop("Disconnected. Connect to events starts a new stream.");
            } else if listener
                .inbox
                .borrow()
                .rows
                .as_ref()
                .is_some_and(|r| r.stopped)
            {
                listener.stop("Row limit reached.");
            }
        }
        if !self.reading {
            return false;
        }
        if !self.pending_samples() {
            let changed = match &self.feed {
                Feed::Url(Some(listener)) => {
                    core::mem::take(&mut listener.inbox.borrow_mut().changed)
                }
                _ => false,
            };
            if changed || (!run && self.scene.guides_held()) {
                self.summarize(None);
            }
            return false;
        }
        let started = now();
        let fitted = self.scene.bounds;
        let before = self.scene.fed();
        let rate = if run { self.read().rate as usize } else { 0 };
        let stop = match self.read().stop {
            Some(stop) => stop,
            None if matches!(self.feed, Feed::BuiltIn(_)) => return false,
            None => LIMIT, // Text and live feeds have no Stop after control.
        };
        let scene = &mut self.scene;
        let from = match &self.feed {
            Feed::BuiltIn(replay) => scene.feed(rate.min(stop.saturating_sub(before)), |words| {
                replay.next(words)
            }),
            Feed::Unknown | Feed::Url(None) => return false,
            Feed::Text { samples, .. } => {
                scene.feed(rate, |words| samples.get(words.len()).copied())
            }
            Feed::Rows { rows, ticks } => {
                let width = rows.form.channels.len();
                let row = |at: usize, row: &mut Vec<Option<i64>>| {
                    let found = ticks.get(at * width..(at + 1) * width);
                    found
                        .inspect(|found| row.extend_from_slice(found))
                        .is_some()
                };
                scene.feed_rows(rate, row)
            }
            Feed::Url(Some(listener)) => {
                let mut inbox = listener.inbox.borrow_mut();
                let inbox = &mut *inbox;
                inbox.changed = false;
                match &inbox.rows {
                    Some(rows) => {
                        let width = rows.form.channels.len();
                        let ticks = &mut inbox.ticks;
                        scene.feed_rows(rate, |_, row| {
                            let whole = ticks.len() >= width;
                            row.extend(ticks.drain(..if whole { width } else { 0 }));
                            whole
                        })
                    }
                    None => scene.feed(rate, |_| inbox.samples.pop_front()),
                }
            }
        };
        let Some(from) = from else {
            return false;
        };
        let read = self.scene.fed();
        if read == LIMIT
            && let Feed::Url(Some(listener)) = &self.feed
        {
            listener.stop("Sample limit reached.");
        }
        let more = self.pending_samples();
        if read == before {
            return more;
        }
        self.projection.clear();
        let computed = now();
        if from == 0 {
            self.points.upload(&self.gl, &self.scene.points);
            self.label();
        } else {
            self.points.append(&self.gl, &self.scene.points, from);
        }
        self.gl.finish();
        let uploaded = now();
        let live = matches!(&self.feed, Feed::Url(Some(listener)) if listener.source.is_some());
        self.summarize((more || live).then_some(uploaded));
        let library = self.scene.watch.library;
        self.measured = Some((
            self.points.vertices,
            [library, computed - started - library, uploaded - computed],
        ));
        if !self.moved && self.scene.bounds != fitted {
            self.reset_camera();
        }
        more
    }

    /// Show the stream's summary and where its samples come from.
    pub(super) fn summarize(&mut self, running_ms: Option<f64>) {
        let mut connection = "";
        let feed = match &self.feed {
            Feed::BuiltIn(_) if self.read().stop.is_none() => {
                self.problem(&format!(
                    "Invalid stop. Enter a whole sample count from 0 to {LIMIT}, or clear Stop after."
                ));
                return;
            }
            Feed::BuiltIn(replay) => replay.credit(),
            Feed::Unknown => {
                self.problem("Feed unavailable. Choose a source from Feed.");
                return;
            }
            Feed::Text { samples, skipped } => {
                format!("text, {} samples, {skipped} skipped", samples.len())
            }
            Feed::Rows { rows, .. } => format!("text, {}", rows.describe()),
            Feed::Url(None) => {
                self.problem("Not connected. Check Address, then choose Connect to events.");
                return;
            }
            Feed::Url(Some(listener)) => {
                let inbox = listener.inbox.borrow();
                connection = inbox.state;
                let read = match &inbox.rows {
                    Some(rows) => format!(
                        "{} ticks waiting, {}",
                        inbox.ticks.len() / rows.form.channels.len(),
                        rows.describe()
                    ),
                    None => format!("{} waiting, {} skipped", inbox.samples.len(), inbox.skipped),
                };
                format!("{}: {}, {read}", listener.url, inbox.state)
            }
        };
        let warning = self
            .scene
            .stream()
            .and_then(|stream| stream.input_warning());
        self.output.notice.show(warning.unwrap_or(connection));
        if self.scene.capture_guides(running_ms) {
            self.forecast.show(&self.scene, &self.controls);
        }
        let text = format!("{}\n{feed}", self.scene.summary);
        self.output.summary.show(&text);
    }
}

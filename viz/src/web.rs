//! The page: controls in, WebGL2 out. Control input marks the geometry stale
//! and the next animation frame rebuilds it once; rotation, pan, zoom and
//! resize redraw the uploaded buffers. A stream reads its samples a frame at
//! a time and uploads only the dots they add.

mod address;
mod controls;
mod decision;
mod detector;
mod events;
mod forecast;
mod frame;
mod gaps;
mod neighbors;
mod orbit;
mod projection;
mod register;
mod render;
mod shadows;
mod stream;
mod timing;
mod tour;
mod tree;
mod waypoints;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::{OnceCell, RefCell};
use std::collections::VecDeque;
use std::fmt::Write;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use js_sys::{Float32Array, Object};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{
    Document, Element, Event, EventSource, EventTarget, FileReader, HtmlCanvasElement, HtmlElement,
    HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement, KeyboardEvent, MessageEvent,
    PointerEvent, WebGl2RenderingContext as Gl, WebGlBuffer, WebGlFramebuffer, WebGlProgram,
    WebGlShader, WebGlTexture, WebGlUniformLocation, WebGlVertexArrayObject, WheelEvent, Window,
};

use crate::camera::{Orbit, Pose, project};
use crate::knife::{Knife, cross_section};
use crate::link;
use crate::pace::Pace;
use crate::scene::Status;
use crate::scene::corner_clock::CornerClock;
use crate::scene::sweep_clock::{self, BandTable, CELLS, SweepClock};
use crate::scene::{
    Bends, Chart, Hue, LIMIT, Lab, Paid, Paint, Params, Refusal, Replay, RowForm, Rows, STRIDE,
    Scene, Settings, Side, Source, View, clear, parse_chart, parse_laws, parse_rows, parse_samples,
    parse_steps, parse_total, parse_weights, warp_at,
};

type BandResult = Result<Rc<BandTable<CELLS>>, &'static str>;
use crate::slider;

use address::Field;
use controls::Controls;
use frame::schedule;
use orbit::Gizmo;
use render::{Mesh, Pipeline};
use stream::{Feed, Listener};

/// Bytes the page's allocations hold now.
static LIVE: AtomicUsize = AtomicUsize::new(0);

// A failed resize leaves the original allocation live. A failed new
// allocation holds nothing. Only a non-null result changes the total.
fn counted(at: *mut u8, change: usize) -> *mut u8 {
    if !at.is_null() {
        LIVE.fetch_add(change, Ordering::Relaxed);
    }
    at
}

/// The system's allocator, counting what it holds into [`LIVE`].
struct Counted;

// SAFETY: each call is the system allocator's own with the same arguments.
// Out of line: written into every caller, the four add 100 KB of code.
unsafe impl GlobalAlloc for Counted {
    #[inline(never)]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        counted(unsafe { System.alloc(layout) }, layout.size())
    }
    #[inline(never)]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        counted(unsafe { System.alloc_zeroed(layout) }, layout.size())
    }
    #[inline(never)]
    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { System.dealloc(at, layout) }
    }
    #[inline(never)]
    unsafe fn realloc(&self, at: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let resized = unsafe { System.realloc(at, layout, size) };
        counted(resized, size.wrapping_sub(layout.size()))
    }
}

#[global_allocator]
static COUNTED: Counted = Counted;

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    // The spacing worker instantiates this same module without a page.
    if web_sys::window().is_none() {
        return Ok(());
    }
    events::run().inspect_err(refuse)
}

/// Say on the page why it shows no picture, where it could not start.
fn refuse(error: &JsValue) {
    let reason = error.as_string().unwrap_or_else(|| format!("{error:?}"));
    let notice = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id("notice"));
    if let Some(notice) = notice {
        notice.set_text_content(Some(&format!("no picture: {reason}")));
    }
}

/// Attach a listener for the life of the page.
fn listen<E: JsCast + 'static>(
    target: &EventTarget,
    kind: &str,
    mut handler: impl FnMut(E) + 'static,
) -> Result<(), JsValue> {
    let closure =
        Closure::<dyn FnMut(Event)>::new(move |event: Event| handler(event.unchecked_into()));
    target.add_event_listener_with_callback(kind, closure.as_ref().unchecked_ref())?;
    closure.forget();
    Ok(())
}

fn element(document: &Document, id: &str) -> Result<Element, JsValue> {
    document
        .get_element_by_id(id)
        .ok_or_else(|| format!("no #{id}").into())
}

/// A slider a view's Rate walks, measured in the view's own unit.
struct Walk {
    slider: HtmlInputElement,
    /// The slider's value as this frame read it.
    shown: f64,
    /// Which kept travel and direction are this walk's.
    slot: usize,
    /// What one unit is called.
    unit: &'static str,
    /// The slider's value a unit.
    size: f64,
    /// Units from one end to the other.
    span: f64,
}

/// The picture and drawing settings read together from the controls.
struct Read {
    params: Option<Params>,
    path_error: Option<&'static str>,
    tilt_available: bool,
    turn_note: &'static str,
    turn_price: Option<crate::scene::axis::Route>,
    steady: Option<crate::scene::axis::Turn>,
    gaps: bool,
    tree: bool,
    shadows: Option<crate::scene::shadows::Launch>,
    register: Option<crate::scene::register::Study>,
    timing: Option<crate::scene::timing::Settings>,
    sample: Option<Result<link::Sample, &'static str>>,
    /// Active clock and its elapsed fraction at the drawn frame.
    sweep: Option<(SweepClock, f64)>,
    band_visible: bool,
    band: Option<Result<(), &'static str>>,
    /// The View list's value as written.
    view: String,
    feed: String,
    /// Whether Bend, Warp and Transport are ticked for the Rate to walk.
    walks: [bool; 3],
    /// The Rate's stop.
    pace: u32,
    /// The samples read a frame.
    rate: u64,
    /// Built-in sample limit. None means invalid, not unbounded.
    stop: Option<usize>,
    run: bool,
    stack: bool,
    knife: String,
    axis: usize,
    centre: [f32; 2],
    /// The knife's cut, its marked turns restored.
    cut: f64,
}

/// An element whose text the page writes, with the text last written: a
/// text the same as that is not written again.
struct Readout {
    element: Element,
    shown: String,
}

impl Readout {
    fn new(element: Element) -> Self {
        let shown = element.text_content().unwrap_or_default();
        Self { element, shown }
    }

    fn show(&mut self, text: &str) {
        if self.shown != text {
            self.element.set_text_content(Some(text));
            self.shown.clear();
            self.shown.push_str(text);
        }
    }
}

#[derive(Clone, Copy)]
enum Tip {
    Register(crate::scene::register::Grab),
    Phase(crate::scene::shadows::Grab),
}

/// A drag in progress: its captured pointer, last position and whether it
/// pans rather than rotates. A second one at once makes a pinch.
#[derive(Clone, Copy)]
struct Drag {
    pointer: i32,
    x: i32,
    y: i32,
    pan: bool,
    tip: Option<Tip>,
}

struct Readouts {
    notice: Readout,
    summary: Readout,
    material: Readout,
    turn_note: Readout,
    turn_cost: Readout,
    timing: Readout,
    count_out: Readout,
    turns_out: Readout,
    transport_out: Readout,
    warp_out: Readout,
    bend_out: Readout,
    corner_out: Readout,
    band_out: Readout,
    miss_out: Readout,
    alarm_out: Readout,
    fee_out: Readout,
    rate_out: Readout,
}

impl Readouts {
    fn new(document: &Document) -> Result<Self, JsValue> {
        let readout = |id: &str| element(document, id).map(Readout::new);
        Ok(Self {
            notice: readout("notice")?,
            summary: readout("summary")?,
            material: readout("material")?,
            turn_note: readout("turn-note")?,
            turn_cost: readout("turn-cost")?,
            timing: readout("timing")?,
            count_out: readout("count-out")?,
            turns_out: readout("turns-out")?,
            transport_out: readout("transport-out")?,
            warp_out: readout("warp-out")?,
            bend_out: readout("bend-out")?,
            corner_out: readout("corner-out")?,
            band_out: readout("band-out")?,
            miss_out: readout("miss-out")?,
            alarm_out: readout("alarm-out")?,
            fee_out: readout("fee-out")?,
            rate_out: readout("rate-out")?,
        })
    }
}

use address::{layout_bank, park_research_layout};
use controls::cut_fraction;

type Frame = (i32, Closure<dyn FnMut(f64)>);

struct App {
    window: Window,
    document: Document,
    canvas: HtmlCanvasElement,
    gl: Gl,
    pipeline: Pipeline,
    /// The widest point the driver draws, in pixels.
    cap: f32,
    /// What the context drew of the test picture at start: the path the
    /// dots take, what was read where one failed, and the graphics chip.
    report: String,
    points: Mesh,
    lines: Mesh,
    controls: Controls,
    detector: detector::Panel,
    body: HtmlElement,
    /// The control panel floating over the canvas: along its left edge, or
    /// along its bottom on a narrow screen.
    panel: HtmlElement,
    /// The fold the panel's controls sit in; shut, the panel is its title.
    fold: Element,
    output: Readouts,
    priced_turn: Option<crate::scene::axis::Route>,
    /// The page's view and control attributes as last set.
    marks: [String; 6],
    /// The layout's tooltip and the pair paint's entry as last written.
    source_tip: String,
    pair_entry: &'static str,
    /// The last control snapshot, also used by camera-only draws.
    read: OnceCell<Read>,
    gaps: gaps::Controls,
    tree: tree::Controls,
    decision: decision::Controls,
    projection: projection::Projection,
    /// Layer the scene's labels are positioned in, and its reused spans.
    overlay: Element,
    tags: Vec<HtmlElement>,
    /// The text last written to each span.
    tagged: Vec<String>,
    /// Width and height of each span's text as laid out, in CSS pixels,
    /// measured when the text is set.
    extents: Vec<[f32; 2]>,
    /// The boxes of the labels shown this frame.
    kept: Vec<[f32; 4]>,
    scene: Scene,
    shown: Option<usize>,
    pose: Pose,
    /// The pose whose button is lit: the one the camera still sits on, none
    /// once it has moved.
    seated: Option<Pose>,
    orbit: Orbit,
    /// Whether the user rotated, panned or zoomed since the last fit.
    moved: bool,
    /// The canvas and free frame the camera was last fitted to.
    framed: [f32; 6],
    /// A fit easing toward the frame the panel now leaves: the frame it
    /// set out from and the frame time it began.
    glide: Option<([f32; 6], f64)>,
    /// An address followed and not yet shown: the pose it lists, or none
    /// for the view's own.
    linked: Option<Option<Pose>>,
    link_error: Option<String>,
    /// The controls the address carries.
    fields: Rc<Vec<Field>>,
    /// Whether a control changed since the address was last written.
    unaddressed: bool,
    /// Samples came from a local file, not a shareable edit.
    file_samples: bool,
    drag: Option<Drag>,
    /// The second finger of a two-finger pinch, beside `drag`'s first.
    pinch: Option<Drag>,
    queued: Option<Frame>,
    /// Whether the controls changed since the last rebuild.
    stale: bool,
    /// The corner gizmo the camera is posed from.
    gizmo: Gizmo,
    /// Each view's camera as it was left: its orbit, its pose and whether
    /// the user had moved it. `None` until the view has been shown.
    seats: [Option<(Orbit, Pose, bool)>; 9],
    /// The frame time the walks last moved at, while any moves.
    clock: Option<f64>,
    /// Travel each walk has not yet shown, less than a unit.
    owed: [f64; 3],
    /// Whether each of the lab's walks is on its way back.
    back: [bool; 3],
    /// The equal parts of the lab's Bend and what one is called.
    parts: (usize, &'static str),
    /// The assembled chain has a nonidentity run for Transport to walk.
    transport_moves: bool,
    pace_out: Readout,
    /// The last rebuild's vertex count and library, layout and upload
    /// milliseconds, until the draw after it is timed too.
    measured: Option<(i32, [f64; 3])>,
    /// Rebuilds since one was timed, while a walk plays.
    untimed: u32,
    neighbors: neighbors::Pins,
    forecast: forecast::Forecast,
    /// The stream's feed, and the feed kind and text or address it was
    /// opened from; `None` until the stream view first builds.
    feed: Feed,
    fed: Option<String>,
    /// Whether the stream view built and reads samples each frame.
    reading: bool,
    /// Whether the build summary can be refreshed when the knife moves.
    summarized: bool,
    /// Whether the Rate, its pace or the knife changed since their readouts
    /// were written: the next frame writes them.
    untold: bool,
}

struct Mount {
    window: Window,
    document: Document,
    canvas: HtmlCanvasElement,
    gl: Gl,
    pipeline: Pipeline,
    controls: Controls,
    gizmo: Gizmo,
    scene: Scene,
    fields: Rc<Vec<Field>>,
}

impl Mount {
    fn open() -> Result<Self, JsValue> {
        let window = web_sys::window().ok_or("no window")?;
        let document = window.document().ok_or("no document")?;
        tour::populate(&document)?;
        let canvas: HtmlCanvasElement = element(&document, "canvas")?.dyn_into()?;
        let gl: Gl = canvas
            .get_context("webgl2")?
            .ok_or("this browser has no WebGL2")?
            .dyn_into()?;
        let pipeline = Pipeline::new(&gl)?;
        let controls = Controls::new(&document)?;
        let gizmo = Gizmo::new(&document)?;
        let mut scene = Scene::default();
        scene.watch.clock = Some(now);
        let fields = Rc::new(Field::all(&document)?);
        Ok(Self {
            window,
            document,
            canvas,
            gl,
            pipeline,
            controls,
            gizmo,
            scene,
            fields,
        })
    }
}

impl App {
    fn new() -> Result<Self, JsValue> {
        let mount = Mount::open()?;
        let (document, gl) = (&mount.document, &mount.gl);
        let element = |id: &str| element(document, id);
        let readout = |id: &str| element(id).map(Readout::new);
        let mut app = Self {
            cap: Float32Array::new(&gl.get_parameter(Gl::ALIASED_POINT_SIZE_RANGE)?).get_index(1),
            points: Mesh::new(gl)?,
            lines: Mesh::new(gl)?,
            body: document.body().ok_or("no body")?,
            detector: detector::Panel::new(document)?,
            panel: element("panel")?.dyn_into()?,
            fold: element("fold")?,
            output: Readouts::new(document)?,
            priced_turn: None,
            neighbors: neighbors::Pins::new(document)?,
            forecast: forecast::Forecast::new(document)?,
            pace_out: readout("pace-out")?,
            marks: Default::default(),
            source_tip: String::new(),
            pair_entry: "",
            read: OnceCell::new(),
            feed: Feed::BuiltIn(Replay::Demo),
            fed: None,
            reading: false,
            summarized: false,
            untold: false,
            gaps: gaps::Controls::new(document)?,
            tree: tree::Controls::new(document)?,
            decision: decision::Controls::new(document)?,
            projection: projection::Projection::new(document)?,
            overlay: element("labels")?,
            tags: Vec::new(),
            tagged: Vec::new(),
            extents: Vec::new(),
            kept: Vec::new(),
            window: mount.window,
            document: mount.document,
            canvas: mount.canvas,
            gl: mount.gl,
            pipeline: mount.pipeline,
            controls: mount.controls,
            scene: mount.scene,
            shown: None,
            pose: Pose::Front,
            seated: None,
            orbit: Orbit::fit([-1.0, -1.0, -1.0, 1.0, 1.0, 1.0], 1.0, Pose::Front, true),
            moved: false,
            framed: [0.0; 6],
            glide: None,
            linked: None,
            link_error: None,
            fields: mount.fields,
            unaddressed: false,
            file_samples: false,
            drag: None,
            pinch: None,
            queued: None,
            stale: true,
            gizmo: mount.gizmo,
            seats: [None; 9],
            clock: None,
            owed: [0.0; 3],
            back: [false; 3],
            parts: (1, "sweep"),
            transport_moves: false,
            measured: None,
            untimed: 0,
            report: String::new(),
        };
        app.report = app.prove()?;
        Ok(app)
    }

    /// Read once after invalidation, regardless of how many frames draw it.
    fn read(&self) -> &Read {
        self.read.get_or_init(|| self.controls.read())
    }

    // Changing the turn redraws the view without rebuilding the dots.
    // Price the whole route once, not on each step of a Bend walk.
    fn show_turn(&mut self) {
        let read = self.read();
        let price = read.turn_price;
        let note = read.turn_note;
        self.output.turn_note.show(note);
        if self.priced_turn == price {
            return;
        }
        self.priced_turn = price;
        if let Some(route) = price {
            let [even, low] = route.costs();
            let saving = 100. * (1. - low / even);
            self.output.turn_cost.show(&format!(
                "Constant angular speed {even:.3} · Low energy {low:.3} ({saving:.1}% less)"
            ));
        } else {
            self.output.turn_cost.show("");
        }
    }

    /// A refusal replaces the readings, even with Details folded.
    fn problem(&mut self, reason: &str) {
        self.neighbors.update(None, &[], false);
        self.forecast.clear();
        self.output.notice.show(reason);
        self.output.material.show("");
        self.output.summary.show("");
    }

    /// What the debug hook reports: the built buffers, their spread and a
    /// sample of points, the shown summary and timing, the frame state, and
    /// the bytes of memory the page's WebAssembly holds.
    fn probe(&self) -> JsValue {
        let state = js_sys::Object::new();
        let set = |key: &str, value: JsValue| {
            let _ = js_sys::Reflect::set(&state, &key.into(), &value);
        };
        let text = |element: &Element| JsValue::from(element.text_content().unwrap_or_default());
        let floats = |values: &[f32]| JsValue::from(js_sys::Float32Array::from(values));
        let scene = &self.scene;
        set("view", self.controls.view.value().into());
        let summary = if self.output.summary.shown.is_empty() {
            &self.output.notice
        } else {
            &self.output.summary
        };
        set("summary", text(&summary.element));
        set("timing", text(&self.output.timing.element));
        set("bend", text(&self.output.bend_out.element));
        set("points", (scene.points.len() / STRIDE).into());
        set("lines", (scene.lines.len() / STRIDE).into());
        set("strips", scene.strips.len().into());
        set("bounds", floats(&scene.bounds));
        set("queued", self.queued.is_some().into());
        set("stale", self.stale.into());
        set("pose", self.pose.name().into());
        set("moved", self.moved.into());
        // Memory grows as it is needed and is never given back, so this is
        // the most the page has held at once; `live` is what it holds now.
        set(
            "memory",
            (65536.0 * core::arch::wasm32::memory_size(0) as f64).into(),
        );
        set("live", (LIVE.load(Ordering::Relaxed) as f64).into());
        set("frame", floats(&self.framed));
        // How stacked dots are drawn: counted in a float target, or added
        // straight onto the canvas where the context has none.
        set(
            "stack",
            if self.pipeline.counted() {
                "counted"
            } else {
                "added"
            }
            .into(),
        );
        set("report", self.report.as_str().into());
        set("camera", floats(&self.projection()));
        // Each channel's lowest, highest and mean over the points.
        let mut spread = [f32::INFINITY, f32::NEG_INFINITY, 0.0].repeat(STRIDE);
        for vertex in scene.points.chunks(STRIDE) {
            for (k, &value) in vertex.iter().enumerate() {
                spread[3 * k] = spread[3 * k].min(value);
                spread[3 * k + 1] = spread[3 * k + 1].max(value);
                spread[3 * k + 2] += value;
            }
        }
        let count = (scene.points.len() / STRIDE).max(1) as f32;
        for k in 0..STRIDE {
            spread[3 * k + 2] /= count;
        }
        set("spread", floats(&spread));
        // Eight vertices spaced evenly through the points.
        let vertices = scene.points.len() / STRIDE;
        let sample: Vec<f32> = (0..8.min(vertices))
            .flat_map(|k| {
                let at = k * vertices / 8;
                scene.points[at * STRIDE..(at + 1) * STRIDE].iter().copied()
            })
            .collect();
        set("sample", floats(&sample));
        let labels = js_sys::Array::new();
        for label in &scene.labels {
            labels.push(&label.text.as_str().into());
        }
        set("labels", labels.into());
        state.into()
    }

    /// The build's summary with uncut spacing, when available.
    fn show_summary(&mut self) {
        self.output.notice.show("");
        let mut text = self.scene.summary.clone();
        if self.detector.face.is_some() {
            text.push_str("detector colors replace the base paint · uncut centres\n");
        }
        if let Some(reading) = self.scene.spacing_line()
            && self.knife().is_none()
        {
            let _ = writeln!(text, "{reading}");
        }
        self.output.summary.show(&text);
    }
}

/// Milliseconds on the page's clock.
fn now() -> f64 {
    web_sys::window()
        .and_then(|window| window.performance())
        .map_or(0.0, |clock| clock.now())
}

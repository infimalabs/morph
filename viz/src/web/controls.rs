use super::*;

#[derive(Clone)]
pub(super) struct Controls {
    pub(super) view: HtmlSelectElement,
    pub(super) experiment: HtmlSelectElement,
    pub(super) shadows: shadows::Controls,
    pub(super) register: Rc<register::Controls>,
    pub(super) timing: timing::Controls,
    pub(super) quantity: Quantity,
    pub(super) chart: HtmlSelectElement,
    pub(super) path: Path,
    pub(super) via: HtmlInputElement,
    pub(super) motion: Motion,
    pub(super) display: Display,
    pub(super) input: Input,
    pub(super) stop: HtmlInputElement,
    /// Checked while samples are read.
    pub(super) run: HtmlInputElement,
    rules: Rules,
    pub(super) shape: HtmlSelectElement,
    pub(super) lag: HtmlInputElement,
    pub(super) wrap: HtmlInputElement,
    hue: HtmlSelectElement,
    prices: Prices,
}

#[derive(Clone)]
pub(super) struct Quantity {
    pub(super) count: HtmlInputElement,
    pub(super) dots: HtmlInputElement,
    pub(super) turns: HtmlInputElement,
    pub(super) weights: HtmlInputElement,
    pub(super) total: HtmlInputElement,
    pub(super) steps: HtmlInputElement,
    pub(super) source: HtmlSelectElement,
    pub(super) coefficients: HtmlInputElement,
}

impl Quantity {
    fn new(document: &Document) -> Result<Self, JsValue> {
        let element = |id: &str| element(document, id);
        Ok(Self {
            count: element("count")?.dyn_into()?,
            dots: element("dots")?.dyn_into()?,
            turns: element("turns")?.dyn_into()?,
            weights: element("weights")?.dyn_into()?,
            total: element("total")?.dyn_into()?,
            steps: element("steps")?.dyn_into()?,
            source: element("source")?.dyn_into()?,
            coefficients: element("coefficients")?.dyn_into()?,
        })
    }
}

#[derive(Clone)]
pub(super) struct Path {
    pub(super) paint: HtmlSelectElement,
    /// The share of the Steps chain's power transport applies, on `[0, 1]`.
    pub(super) transport: HtmlInputElement,
    /// The warp's share, on `[0, 1]`: no warp at the middle.
    pub(super) warp: HtmlInputElement,
    /// The chart the bends run to, or none to stay on the Chart.
    pub(super) to: HtmlSelectElement,
    /// Straight tracks, one shaped sweep, or successive chart legs.
    pub(super) compose: HtmlSelectElement,
}

impl Path {
    fn new(document: &Document) -> Result<Self, JsValue> {
        let element = |id: &str| element(document, id);
        Ok(Self {
            paint: element("paint")?.dyn_into()?,
            transport: element("transport")?.dyn_into()?,
            warp: element("warp")?.dyn_into()?,
            to: element("to")?.dyn_into()?,
            compose: element("compose")?.dyn_into()?,
        })
    }
}

#[derive(Clone)]
pub(super) struct Motion {
    /// Change the rigid turn of the rings without moving the camera.
    pub(super) steady: HtmlSelectElement,
    pub(super) hold: HtmlSelectElement,
    pub(super) shell_clock: HtmlSelectElement,
    pub(super) sweep_limit: HtmlInputElement,
    band_clock: RefCell<Option<(f64, BandResult)>>,
    /// The bends' progress, on `[0, 1]`.
    pub(super) bend: HtmlInputElement,
    /// Ticked for each of the lab's amounts the Rate walks: Bend, Warp,
    /// Transport.
    pub(super) walks: [HtmlInputElement; 3],
    /// How fast the shown view's slider walks: a stop of [`Pace`].
    pub(super) pace: HtmlInputElement,
    pub(super) direction: HtmlSelectElement,
    pub(super) elapsed_ms: HtmlInputElement,
}

impl Motion {
    fn new(document: &Document) -> Result<Self, JsValue> {
        let element = |id: &str| element(document, id);
        Ok(Self {
            steady: element("steady")?.dyn_into()?,
            hold: element("hold")?.dyn_into()?,
            shell_clock: element("shell-clock")?.dyn_into()?,
            sweep_limit: element("sweep-limit")?.dyn_into()?,
            band_clock: RefCell::new(None),
            bend: element("bend")?.dyn_into()?,
            walks: [
                element("walk-bend")?.dyn_into()?,
                element("walk-warp")?.dyn_into()?,
                element("walk-transport")?.dyn_into()?,
            ],
            pace: element("pace")?.dyn_into()?,
            direction: element("direction")?.dyn_into()?,
            elapsed_ms: element("elapsed_ms")?.dyn_into()?,
        })
    }

    fn band_clock(&self, text: &str) -> BandResult {
        let limit = sweep_clock::limit(text)?;
        let mut cache = self.band_clock.borrow_mut();
        if let Some((saved, clock)) = &*cache
            && limit == *saved
        {
            return clock.clone();
        }
        let clock = BandTable::under(limit).map(Rc::new);
        *cache = Some((limit, clock.clone()));
        clock
    }
}

#[derive(Clone)]
pub(super) struct Display {
    /// Checked to draw points translucent and additive.
    pub(super) stack: HtmlInputElement,
    /// Scene-space clipping plane or cylinder.
    pub(super) knife: HtmlSelectElement,
    /// Plane cut fraction or cylinder radius fraction.
    pub(super) knife_size: HtmlInputElement,
    pub(super) bore_axis: HtmlSelectElement,
    pub(super) centre: [HtmlInputElement; 2],
    /// Bits of a turn's position that pick its block before ownership.
    pub(super) mix: HtmlInputElement,
    /// Levels cells inside cells reads.
    pub(super) depth: HtmlInputElement,
}

impl Display {
    fn new(document: &Document) -> Result<Self, JsValue> {
        let element = |id: &str| element(document, id);
        Ok(Self {
            stack: element("stack")?.dyn_into()?,
            knife: element("knife")?.dyn_into()?,
            knife_size: element("knife-size")?.dyn_into()?,
            bore_axis: element("bore-axis")?.dyn_into()?,
            centre: [
                element("bore-first")?.dyn_into()?,
                element("bore-second")?.dyn_into()?,
            ],
            mix: element("mix")?.dyn_into()?,
            depth: element("depth")?.dyn_into()?,
        })
    }
}

#[derive(Clone)]
pub(super) struct Input {
    /// A generated feed, text or file, or an address sending server-sent events.
    pub(super) feed: HtmlSelectElement,
    pub(super) samples: HtmlTextAreaElement,
    pub(super) aligned: HtmlInputElement,
    /// A declared row form: clock column, channel columns, counts per unit.
    pub(super) rows: HtmlInputElement,
    /// A file whose text becomes the pasted samples.
    pub(super) file: HtmlInputElement,
    pub(super) url: HtmlInputElement,
    /// Base-2 exponent of the samples read per frame.
    pub(super) rate: HtmlInputElement,
}

impl Input {
    fn new(document: &Document) -> Result<Self, JsValue> {
        let element = |id: &str| element(document, id);
        Ok(Self {
            feed: element("feed")?.dyn_into()?,
            samples: element("samples")?.dyn_into()?,
            aligned: element("aligned")?.dyn_into()?,
            rows: element("rows")?.dyn_into()?,
            file: element("file")?.dyn_into()?,
            url: element("url")?.dyn_into()?,
            rate: element("rate")?.dyn_into()?,
        })
    }
}

#[derive(Clone)]
pub(super) struct Rules {
    pub(super) laws: HtmlInputElement,
    pub(super) error: HtmlInputElement,
    pub(super) learn: HtmlInputElement,
}

#[derive(Clone)]
struct Prices {
    /// The paid read view's two losses and its fee.
    pub(super) miss: HtmlInputElement,
    pub(super) alarm: HtmlInputElement,
    pub(super) fee: HtmlInputElement,
}

impl Rules {
    fn new(document: &Document) -> Result<Self, JsValue> {
        let element = |id: &str| element(document, id);
        Ok(Self {
            laws: element("laws")?.dyn_into()?,
            error: element("error")?.dyn_into()?,
            learn: element("learn")?.dyn_into()?,
        })
    }
}

impl Prices {
    fn new(document: &Document) -> Result<Self, JsValue> {
        let element = |id: &str| element(document, id);
        Ok(Self {
            miss: element("miss")?.dyn_into()?,
            alarm: element("alarm")?.dyn_into()?,
            fee: element("fee")?.dyn_into()?,
        })
    }
}

fn control<T: JsCast>(document: &Document, id: &str) -> Result<T, JsValue> {
    element(document, id)?.dyn_into().map_err(Into::into)
}

impl Controls {
    pub(super) fn new(document: &Document) -> Result<Self, JsValue> {
        Ok(Self {
            view: control(document, "view")?,
            experiment: control(document, "experiment")?,
            shadows: shadows::Controls::new(document)?,
            register: register::Controls::new(document)?,
            timing: timing::Controls::new(document)?,
            quantity: Quantity::new(document)?,
            chart: control(document, "chart")?,
            path: Path::new(document)?,
            via: control(document, "via")?,
            motion: Motion::new(document)?,
            display: Display::new(document)?,
            input: Input::new(document)?,
            stop: control(document, "stop")?,
            run: control(document, "run")?,
            rules: Rules::new(document)?,
            shape: control(document, "shape")?,
            lag: control(document, "lag")?,
            wrap: control(document, "wrap")?,
            hue: control(document, "hue")?,
            prices: Prices::new(document)?,
        })
    }

    /// The controls whose input changes the geometry.
    pub(super) fn targets(&self) -> [EventTarget; 61] {
        [
            self.view.clone().into(),
            self.experiment.clone().into(),
            self.shadows.phase.clone().into(),
            self.shadows.tick.clone().into(),
            self.shadows.schedule.clone().into(),
            self.shadows.shape[0].clone().into(),
            self.shadows.shape[1].clone().into(),
            self.shadows.shape[2].clone().into(),
            self.shadows.shape[3].clone().into(),
            self.shadows.shape[4].clone().into(),
            self.register.reads.clone().into(),
            self.register.carried.clone().into(),
            self.register.stations.clone().into(),
            self.register.start[0][0].clone().into(),
            self.register.start[0][1].clone().into(),
            self.register.start[0][2].clone().into(),
            self.register.start[1][0].clone().into(),
            self.register.start[1][1].clone().into(),
            self.register.start[1][2].clone().into(),
            self.timing.inputs[0].clone().into(),
            self.timing.inputs[1].clone().into(),
            self.timing.inputs[2].clone().into(),
            self.timing.inputs[3].clone().into(),
            self.timing.inputs[4].clone().into(),
            self.timing.inputs[5].clone().into(),
            self.quantity.count.clone().into(),
            self.quantity.dots.clone().into(),
            self.quantity.turns.clone().into(),
            self.quantity.weights.clone().into(),
            self.quantity.total.clone().into(),
            self.quantity.steps.clone().into(),
            self.quantity.source.clone().into(),
            self.quantity.coefficients.clone().into(),
            self.chart.clone().into(),
            self.path.paint.clone().into(),
            self.motion.walks[0].clone().into(),
            self.motion.walks[1].clone().into(),
            self.motion.walks[2].clone().into(),
            self.path.to.clone().into(),
            self.path.compose.clone().into(),
            self.via.clone().into(),
            self.motion.hold.clone().into(),
            self.motion.shell_clock.clone().into(),
            self.motion.direction.clone().into(),
            self.motion.elapsed_ms.clone().into(),
            self.display.mix.clone().into(),
            self.display.depth.clone().into(),
            self.input.feed.clone().into(),
            self.stop.clone().into(),
            self.input.samples.clone().into(),
            self.input.aligned.clone().into(),
            self.input.rows.clone().into(),
            self.input.url.clone().into(),
            self.rules.laws.clone().into(),
            self.rules.error.clone().into(),
            self.rules.learn.clone().into(),
            self.shape.clone().into(),
            self.hue.clone().into(),
            self.prices.miss.clone().into(),
            self.prices.alarm.clone().into(),
            self.prices.fee.clone().into(),
        ]
    }

    /// Every control the frame needs, each read once.
    pub(super) fn read(&self) -> Read {
        let view = self.view.value();
        let experiment = self.experiment.value();
        let experiment = if view == "lab" {
            experiment.as_str()
        } else {
            ""
        };
        let register = experiment == "register";
        let gaps = experiment == "gaps";
        let tree = experiment == "tree";
        let shadows = experiment == "shadows";
        let timing = experiment == "timing";
        let study = matches!(
            experiment,
            "register" | "gaps" | "tree" | "shadows" | "timing"
        );
        let mut params = View::parse(&view).map(|view| self.params(view));
        let (path_error, sample, alignment, sweep, band_visible, band) = match &mut params {
            Some(p) if !study && p.view == View::Lab => {
                let path_error = self.read_path(&mut p.lab);
                let band_visible = path_error.is_none() && sweep_clock::band_available(&p.lab);
                let text = if band_visible {
                    self.motion.sweep_limit.value()
                } else {
                    String::new()
                };
                let clock = if !text.is_empty() {
                    self.motion
                        .band_clock(&text)
                        .map(|table| Some(SweepClock::Band(table, p.lab.chart == Chart::Sphere)))
                } else if self.motion.shell_clock.value() == "corner" && path_error.is_none() {
                    Ok(CornerClock::for_lab(&p.lab).map(SweepClock::Corner))
                } else {
                    Ok(None)
                };
                let sample = self.read_sample(
                    &mut p.lab,
                    clock.as_ref().map(Option::as_ref).map_err(|&e| e),
                );
                let band = (!text.is_empty()).then(|| clock.as_ref().map(|_| ()).map_err(|&e| e));
                let sweep = clock.ok().flatten().map(|clock| {
                    let elapsed = clock.elapsed(p.lab.share);
                    (clock, elapsed)
                });
                (
                    path_error,
                    sample,
                    crate::scene::axis::alignment(&p.lab),
                    sweep,
                    band_visible,
                    band,
                )
            }
            _ => (None, None, Err(""), None, false, None),
        };
        let (steady, turn_price, turn_note) = self.read_turn(alignment);
        Read {
            path_error,
            tilt_available: alignment.is_ok(),
            turn_note,
            turn_price: turn_price.filter(|_| band.is_none()),
            steady,
            params,
            sample,
            sweep,
            band_visible,
            band,
            gaps,
            tree,
            shadows: shadows.then(|| self.shadows.read()),
            register: register.then(|| self.register.read()),
            timing: timing.then(|| self.timing.read()),
            feed: self.input.feed.value(),
            walks: [0, 1, 2].map(|slot| self.motion.walks[slot].checked()),
            pace: self.motion.pace.value_as_number() as u32,
            rate: power(&self.input.rate),
            stop: match self.stop.value().as_str() {
                "" => Some(LIMIT),
                text => link::stop(text),
            },
            run: self.run.checked(),
            stack: !study && self.display.stack.checked(),
            knife: if study {
                String::new()
            } else {
                self.display.knife.value()
            },
            cut: cut_fraction(&self.display.knife_size),
            axis: match self.display.bore_axis.value().as_str() {
                "across" => 0,
                "up" => 1,
                _ => 2,
            },
            centre: self.display.centre.each_ref().map(|field| {
                let percent = field.value_as_number();
                if percent.is_nan() {
                    0.5
                } else {
                    (percent.clamp(0., 100.) / 100.) as f32
                }
            }),
            view,
        }
    }

    fn read_path(&self, lab: &mut Lab) -> Option<&'static str> {
        let via = self.via.value();
        if via.is_empty() {
            None
        } else {
            lab.via(&via).err()
        }
    }

    fn read_sample(
        &self,
        lab: &mut Lab,
        clock: Result<Option<&SweepClock>, &'static str>,
    ) -> Option<Result<link::Sample, &'static str>> {
        let direction = self.motion.direction.value();
        (!direction.is_empty()).then(|| {
            link::Sample::apply(
                lab,
                &self.motion.steady.value(),
                &self.motion.elapsed_ms.value(),
                &direction,
                &self.motion.pace.value(),
                clock?,
            )
        })
    }

    fn read_turn(
        &self,
        alignment: Result<(crate::scene::axis::Route, f64), &'static str>,
    ) -> (
        Option<crate::scene::axis::Turn>,
        Option<crate::scene::axis::Route>,
        &'static str,
    ) {
        match alignment {
            Err(reason) => (None, None, reason),
            Ok((route, t)) => {
                let mode = self.motion.steady.value();
                let turn = crate::scene::axis::Turn::correction((route, t), &mode);
                let price = (route.closed() || mode == "low").then_some(route);
                // Auto leaves the chart's constant angular speed alone unless
                // the renderer applies the low-energy correction.
                let note = match mode.as_str() {
                    "auto" if turn.is_some() => "Auto uses Low energy on this route.",
                    "auto" => "Auto uses Constant angular speed on this route.",
                    "low" if !route.closed() => "Low energy uses numerical integration here.",
                    "low" => "Low energy stays selected across quarter turns.",
                    "1" => "No tilt skips the turn and changes an end orientation.",
                    _ => "Constant angular speed stays selected across quarter turns.",
                };
                (turn, price, note)
            }
        }
    }

    fn params(&self, view: View) -> Params {
        Params {
            view,
            count: self.typed().unwrap_or_else(|| power(&self.quantity.count)),
            weights: parse_weights(&self.quantity.weights.value()).unwrap_or_default(),
            total: parse_total(&self.quantity.total.value()).unwrap_or(0),
            turns: power(&self.quantity.turns),
            steps: parse_steps(&self.quantity.steps.value()),
            lab: Lab {
                source: Source::parse(
                    &self.quantity.source.value(),
                    &self.quantity.coefficients.value(),
                )
                .unwrap_or_default(),
                chart: Chart::parse(&self.chart.value()).unwrap_or(Chart::Ball),
                paint: Paint::parse(&self.path.paint.value()).unwrap_or_default(),
                transport: self.path.transport.value_as_number(),
                warp: self.path.warp.value_as_number(),
                bends: Bends::parse(&self.path.to.value(), &self.path.compose.value())
                    .unwrap_or_default(),
                fixed_width: self.motion.hold.value() == "width",
                share: self.motion.bend.value_as_number(),
                mix: self.display.mix.value_as_number(),
                depth: self.display.depth.value_as_number() as u32,
            },
            stream: Settings {
                laws: parse_laws(&self.rules.laws.value()),
                error: self.rules.error.value().trim().parse().unwrap_or(0),
                aligned: None,
                rows: Ok(None),
                learn: self.rules.learn.checked(),
                shape: parse_chart(&self.shape.value()).flatten().and_then(|s| {
                    s.tuned(
                        self.lag.value_as_number() as usize,
                        self.wrap.value_as_number() as u8,
                    )
                }),
                hue: Hue::parse(&self.hue.value()).unwrap_or(Hue::Grant),
            },
            paid: Paid {
                miss: self.prices.miss.value_as_number() as u32,
                alarm: self.prices.alarm.value_as_number() as u32,
                fee: self.prices.fee.value_as_number() as u32,
            },
        }
    }

    /// The count Exactly asks for, held to the ends of the Dots
    /// slider; nothing while the box holds no number.
    pub(super) fn typed(&self) -> Option<u64> {
        let end = |power: String| power.parse().map_or(0.0, f64::exp2) as u64;
        slider::typed(
            &self.quantity.dots.value(),
            end(self.quantity.count.min()),
            end(self.quantity.count.max()),
        )
    }
}

/// Range inputs may serialize only 15 significant digits. Restore the
/// marked turn before writing a link or rounding the radius for WebGL.
pub(super) fn cut_fraction(input: &HtmlInputElement) -> f64 {
    let shown = input.value_as_number();
    crate::scene::turn_stops()
        .into_iter()
        .find(|&stop| (stop - shown).abs() <= 5e-16)
        .unwrap_or(shown)
}

/// A range input holds a base-2 exponent.
fn power(input: &HtmlInputElement) -> u64 {
    input.value_as_number().exp2().round() as u64
}

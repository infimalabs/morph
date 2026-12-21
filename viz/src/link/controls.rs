use super::{DOTS, pairs, setting};
use crate::camera::Pose;
use crate::pace::{FULL, Pace};
use crate::scene::corner_clock::CornerClock;
use crate::scene::detector::Detector;
use crate::scene::sweep_clock::{self, BandTable, SweepClock};
use crate::scene::{
    Bends, Chart, Lab, PALETTE, Paint, Params, Refusal, Source, View, parse_steps, parse_total,
    parse_weights,
};
use crate::slider;
use std::rc::Rc;

/// One stopped Progress sample. The signed rate is outgoing, in legs or
/// sweeps per second. A camera turn does not change the measured centres.
#[derive(Debug)]
pub struct Sample {
    pub elapsed_ms: u32,
    pub direction: i8,
    pub stages: usize,
    pub progress: f64,
    pub rate: f64,
    pub selector: &'static str,
    pub turn: Option<&'static str>,
}

impl Sample {
    pub(crate) fn apply(
        lab: &mut Lab,
        mode: &str,
        elapsed: &str,
        direction: &str,
        pace: &str,
        clock: Option<&SweepClock>,
    ) -> Result<Self, &'static str> {
        let elapsed_ms = elapsed
            .parse::<u32>()
            .map_err(|_| "elapsed_ms: expected whole milliseconds from 0 to 4294967295")?;
        let direction = match direction {
            "1" => 1,
            "-1" => -1,
            _ => return Err("direction: expected 1 or -1"),
        };
        let stop = pace
            .parse::<u32>()
            .ok()
            .filter(|&s| s <= FULL)
            .ok_or("pace: expected a Rate stop from 0 to 6")?;
        if !lab.progress_moves() || lab.source == Source::PlasticDisk {
            return Err("elapsed_ms requires a moving Progress route");
        }
        let selector = turn_selector(mode)?;
        let stages = lab.parts().0;
        let start = lab.share;
        let (progress, rate) = if let Some(pace) = Pace::at(stop) {
            let at = clock.map_or(start, |clock| clock.elapsed(start));
            let (next, rate) = pace.sample(at, stages, direction, elapsed_ms);
            let progress = if next == at {
                start
            } else {
                clock.map_or(next, |clock| clock.progress(next))
            };
            (progress, rate)
        } else {
            (start, 0.)
        };
        lab.share = progress;
        Ok(Self {
            elapsed_ms,
            direction,
            stages,
            progress,
            rate,
            selector,
            turn: crate::scene::axis::alignment(lab)
                .ok()
                .map(|(route, _)| route.effective(selector)),
        })
    }
}

fn turn_selector(value: &str) -> Result<&'static str, &'static str> {
    match value {
        "auto" => Ok("auto"),
        "1" => Ok("1"),
        "0" => Ok("0"),
        "low" => Ok("low"),
        _ => Err("steady: expected auto, 0, 1 or low"),
    }
}

pub(crate) fn lab_field(id: &str) -> bool {
    matches!(
        id,
        "steady"
            | "elapsed_ms"
            | "direction"
            | "pace"
            | "view"
            | "pose"
            | "ortho"
            | "source"
            | "coefficients"
            | "chart"
            | "to"
            | "compose"
            | "via"
            | "hold"
            | "shell-clock"
            | "sweep-limit"
            | "bend"
            | "warp"
            | "steps"
            | "transport"
            | "count"
            | "dots"
            | "paint"
            | "mix"
            | "depth"
            | "weights"
            | "total"
            | "detector"
            | "rim"
            | "stack"
            | "knife"
            | "knife-size"
            | "bore-axis"
            | "bore-first"
            | "bore-second"
    )
}

type Picture = (Params, Option<Detector>, Option<Sample>);

/// Open one uncut Lab instant and its optional measurement without a DOM.
/// A dropped field must not turn an experiment into a different experiment.
pub fn lab(fragment: &str) -> Result<Picture, String> {
    open(fragment, &mut Vec::new(), false)
}

pub(super) fn open<'a>(
    fragment: &'a str,
    listed: &mut Vec<(&'a str, String)>,
    browser: bool,
) -> Result<Picture, String> {
    list_fields(fragment, listed, browser)?;
    let fields = LabFields(listed);
    let count = fields.count()?;
    let mut lab = fields.geometry()?;
    let selector = fields.route(&mut lab, count)?;
    let clock = fields.clock(&lab, browser)?;
    let sample = fields.sample(&mut lab, selector, browser, clock.as_ref())?;
    let detector = fields.detector(&lab)?;
    Ok((fields.params(lab, count)?, detector, sample))
}

fn list_fields<'a>(
    fragment: &'a str,
    listed: &mut Vec<(&'a str, String)>,
    browser: bool,
) -> Result<(), String> {
    if fragment == "#" {
        return Ok(());
    }
    let chain = super::fields(fragment).any(|s| s.split('=').next() == Some("via"));
    for pair in pairs(fragment) {
        let (id, value) = pair?;
        match id {
            "view" if View::parse(&value) != Some(View::Lab) => {
                return Err("expected view=lab".into());
            }
            "count" | "dots" | "total" | "bend" | "warp" | "transport" | "mix" | "depth"
            | "rim"
                if value.starts_with('+') || value.ends_with('.') || value.trim() != value =>
            {
                return Err(format!("invalid number for {id}"));
            }
            "pose" if Pose::parse(&value).is_none() => return Err("invalid pose".into()),
            "ortho" if !matches!(value.as_str(), "0" | "1") => {
                return Err("invalid lens".into());
            }
            "via" if setting(listed, "via").is_some() => {
                return Err("use one via list for all waypoints".into());
            }
            "neighbors" if chain => listed.push((id, value)),
            "pin-ray" | "pin-step" | "walk-bend" | "walk-warp" | "walk-transport"
                if chain && browser =>
            {
                listed.push((id, value));
            }
            _ if lab_field(id) => listed.push((id, value)),
            _ => return Err(format!("unsupported Lab control: {id}")),
        }
    }
    Ok(())
}

struct LabFields<'a, 'b>(&'a [(&'b str, String)]);

impl LabFields<'_, '_> {
    fn get(&self, id: &str) -> Option<&str> {
        setting(self.0, id)
    }

    // A range input rounds to the nearest tick before Controls::params
    // reads it. Dots instead goes through the viewer's Exactly box.
    fn range(
        &self,
        id: &str,
        default: f64,
        low: f64,
        high: f64,
        ticks: f64,
    ) -> Result<f64, String> {
        let Some(text) = self.get(id) else {
            return Ok(default);
        };
        let x = text
            .parse::<f64>()
            .ok()
            .filter(|x| (low..=high).contains(x))
            .ok_or_else(|| format!("{id}: expected a number from {low} to {high}"))?;
        Ok(if ticks == 0.0 {
            x
        } else {
            (x * ticks).round() / ticks
        })
    }

    fn count(&self) -> Result<u64, String> {
        let exponent = self.range("count", 17., 4., 22., 4.)?;
        match self.get("dots") {
            Some(text) => {
                slider::typed(text, *DOTS.start(), *DOTS.end()).ok_or("invalid dots".into())
            }
            None => Ok(exponent.exp2().round() as u64),
        }
    }

    fn geometry(&self) -> Result<Lab, String> {
        let compose = self.get("compose").unwrap_or("straight");
        if compose == "0" {
            return Err(super::STAGED.into());
        }
        if !matches!(compose, "straight" | "1") {
            return Err("compose: expected straight or 1".into());
        }
        let defaults = Lab::default();
        let coefficients = self.get("coefficients").unwrap_or("1 -2 -1");
        let source = Source::parse(self.get("source").unwrap_or("crystal"), coefficients)
            .ok_or("invalid source")?;
        Ok(Lab {
            source,
            chart: Chart::parse(self.get("chart").unwrap_or(defaults.chart.name()))
                .ok_or("invalid chart")?,
            bends: Bends::parse(self.get("to").unwrap_or("sphere"), compose).ok_or("invalid to")?,
            fixed_width: match self.get("hold") {
                None | Some("volume") => false,
                Some("width") => true,
                _ => return Err("hold: expected volume or width".into()),
            },
            paint: Paint::parse(self.get("paint").unwrap_or("owner")).ok_or("invalid paint")?,
            share: self.range("bend", defaults.share, 0., 1., 0.)?,
            warp: self.range("warp", defaults.warp, 0., 1., 0.)?,
            transport: self.range("transport", defaults.transport, 0., 1., 0.)?,
            mix: self.range("mix", defaults.mix, 0., 1., 2000.)?,
            depth: self.range("depth", 2., 1., 6., 1.)? as u32,
        })
    }

    fn route(&self, lab: &mut Lab, count: u64) -> Result<&'static str, String> {
        if let Some(via) = self.get("via") {
            lab.via(via)?;
            if self.get("steady").is_some_and(|mode| mode != "auto") {
                return Err("Waypoints do not support Tilt.".into());
            }
            if let Some(pin) = self.get("neighbors") {
                crate::scene::Group::decode(pin, count as usize)
                    .ok_or("invalid pin for this deal")?;
            }
        }
        let selector = turn_selector(self.get("steady").unwrap_or("auto"))?;
        if matches!(selector, "1" | "low") {
            crate::scene::axis::alignment(lab)?;
        }
        if self.get("hold").is_some() && !lab.shell_pair() {
            return Err("hold requires a direct cube–ball sweep".into());
        }
        Ok(selector)
    }

    fn clock(&self, lab: &Lab, browser: bool) -> Result<Option<SweepClock>, &'static str> {
        let corner = match self.get("shell-clock") {
            None | Some("progress") => None,
            Some("corner") => Some(SweepClock::Corner(
                CornerClock::for_lab(lab)
                    .ok_or("Corner travel requires a direct cube–ball sweep")?,
            )),
            _ => return Err("shell-clock: expected progress or corner"),
        };
        let Some(text) = self.get("sweep-limit") else {
            return Ok(corner);
        };
        if !sweep_clock::band_available(lab) {
            return Err("sweep-limit requires a direct circle–sphere sweep");
        }
        // The browser consumes the fields, not this sample. Its panel
        // prepares the clock and shows any refusal without losing the input.
        if browser {
            return Ok(None);
        }
        let table = BandTable::under(sweep_clock::limit(text)?)?;
        Ok(Some(SweepClock::Band(
            Rc::new(table),
            lab.chart == Chart::Sphere,
        )))
    }

    fn sample(
        &self,
        lab: &mut Lab,
        selector: &str,
        browser: bool,
        clock: Option<&SweepClock>,
    ) -> Result<Option<Sample>, String> {
        let elapsed = self.get("elapsed_ms");
        let direction = self.get("direction");
        let pace = self.get("pace");
        if elapsed.is_some() || direction.is_some() || (!browser && pace.is_some()) {
            Ok(Some(Sample::apply(
                lab,
                selector,
                elapsed.unwrap_or_default(),
                direction.unwrap_or_default(),
                pace.unwrap_or_default(),
                clock,
            )?))
        } else {
            Ok(None)
        }
    }

    fn detector(&self, lab: &Lab) -> Result<Option<Detector>, String> {
        match self.get("detector") {
            None if self.get("rim").is_none() => Ok(None),
            None => Err("rim requires a detector axis".into()),
            Some(_) if lab.bends != Bends::Cantor => Err("detector requires to=cantor".into()),
            Some(axis) => {
                let (min, max) = Detector::WIDTHS.into_inner();
                let width = self.range("rim", 1. / 16., min, max, 0.)?;
                Ok(Some(
                    Detector::new(axis, width).ok_or("detector: expected across, up or depth")?,
                ))
            }
        }
    }

    fn params(&self, lab: Lab, count: u64) -> Result<Params, String> {
        let steps = parse_steps(self.get("steps").unwrap_or("0")).map_err(|e| e.to_string())?;
        let weights =
            parse_weights(self.get("weights").unwrap_or("5 3 2 1")).map_err(|e| e.to_string())?;
        if weights.len() > PALETTE.len() {
            return Err(Refusal::Cells.to_string());
        }
        if morph::split::Weights::of(&weights).is_none() {
            return Err(Refusal::Weights.to_string());
        }
        let total = parse_total(self.get("total").unwrap_or("1000"))
            .filter(|&n| n > 0 && n <= i64::MAX as u64)
            .ok_or_else(|| Refusal::Total.to_string())?;
        Ok(Params {
            view: View::Lab,
            count,
            weights,
            total,
            turns: 256,
            steps: Ok(steps),
            lab,
            stream: Default::default(),
            paid: Default::default(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_settings_never_fall_back_to_a_default_picture() {
        for field in [
            "chart",
            "chart=%4",
            "chart=%xx",
            "chart=%ff",
            "colour=owner",
            "view=stream",
            "source=other",
            "paint=other",
            "to=other",
            "count=NaN",
            "dots=",
            "warp=inf",
            "steps=10",
            "weights=NaN",
            "total=-1",
            "compose=true",
            "steady=1",
            "chart=circle&to=disk&steady=yes",
            "chart=circle&to=disk&steady=1&compose=0",
            "chart=circle&to=cylinder&steady=low",
            "chart=sphere&to=disk&steady=low",
            "chart=disk&to=circle&steady=low&compose=0",
            "chart=disk&to=circle&steady=low&source=plastic-disk",
            "hold=width",
            "chart=cube&to=ball&hold=area",
            "chart=ball&to=cube&hold=width&compose=0",
            "chart=cube&to=ball&compose=1&shell-clock=bad",
            "chart=cube&to=ball&compose=0&shell-clock=corner",
            "chart=cube&to=ball&compose=1&source=plastic-disk&shell-clock=corner",
            "chart=circle&to=sphere&compose=1&sweep-limit=NaN",
            "chart=circle&to=sphere&compose=0&sweep-limit=0.8",
            "chart=circle&to=sphere&compose=1&sweep-limit=0.65",
            "chart=circle&to=sphere&compose=1&sweep-limit=0.706631",
            "bend=2",
            "pose=no",
            "detector=depth",
            "to=cantor&detector=near",
            "to=cantor&rim=0.1",
            "to=cantor&detector=up&rim=NaN",
            "to=cantor&detector=depth&rim=0",
            "to=cantor&detector=across&rim=0.51",
        ] {
            assert!(lab(&format!("depth=3&{field}")).is_err(), "{field}");
        }
    }

    #[test]
    fn low_energy_links_preserve_both_directions_of_every_quarter_turn() {
        use Chart::*;
        for ring in [Circle, Cylinder] {
            for cap in [Disk, Bowl, Sphere, Ball] {
                for (start, end) in [(ring, cap), (cap, ring)] {
                    let link = format!(
                        "chart={}&to={}&steady=low&bend=0.25",
                        start.name(),
                        end.name()
                    );
                    let (p, _, _) = lab(&link).unwrap();
                    assert_eq!(p.lab.chart, start);
                    assert_eq!(p.lab.bends, Bends::Together(end));
                    assert_eq!(p.lab.share, 0.25);
                }
            }
        }
    }

    #[test]
    fn sampling_a_bounce_keeps_the_outgoing_rate_and_restores_the_inputs() {
        for (path, stages, at, progress, rate) in [
            ("", 1, 500, 0.5, 1.),
            ("", 1, 1000, 1., -1.),
            ("", 1, 1500, 0.5, -1.),
            ("", 1, 2000, 0., 1.),
            ("&via=sphere", 2, 500, 0.25, 1.),
            ("&via=sphere", 2, 1000, 0.5, 1.),
            ("&via=sphere", 2, 2000, 1., -1.),
            ("&via=sphere", 2, 2500, 0.75, -1.),
        ] {
            let hash = format!(
                "#chart=ball&to=disk&compose=1{path}&bend=0&pace=6&direction=1&elapsed_ms={at}&ortho=0"
            );
            let (params, _, sample) = lab(&hash).unwrap();
            let sample = sample.unwrap();
            assert_eq!((sample.stages, sample.rate), (stages, rate));
            assert_eq!(params.lab.share, progress);
            let fields = super::super::restore(&hash).unwrap();
            assert_eq!(setting(&fields, "pace"), Some("6"));
            assert_eq!(setting(&fields, "bend"), Some("0"));
            assert_eq!(setting(&fields, "direction"), Some("1"));
            assert_eq!(
                setting(&fields, "elapsed_ms").unwrap().parse::<u32>(),
                Ok(at)
            );
            assert_eq!(setting(&fields, "ortho"), Some("0"));
        }
    }

    #[test]
    fn a_saved_band_clock_retraces_the_same_geometric_progress() {
        let sample = |route, start, direction, ms, limit| {
            lab(&format!(
                "{route}&compose=1&bend={start}&pace=6&direction={direction}&elapsed_ms={ms}{limit}"
            ))
            .unwrap()
            .0
            .lab
            .share
        };
        let forward = "chart=circle&to=sphere";
        let reverse = "chart=sphere&to=circle";
        let cap = "&sweep-limit=0.8";
        let p = sample(forward, 0, 1, 500, cap);
        assert!(p < sample(forward, 0, 1, 500, ""));
        assert!((p + sample(reverse, 0, 1, 500, cap) - 1.).abs() < 1e-15);
        assert_eq!(sample(forward, 0, 1, 1000, cap), 1.);
        assert_eq!(sample(forward, 1, -1, 1000, cap), 0.);
        assert_eq!(sample(forward, 0, 1, 0, cap), 0.);
    }

    #[test]
    fn same_instant_does_not_imply_the_next_direction_or_turn() {
        let read = |to, direction, pace, ms| {
            let hash = format!(
                "chart=circle&to={to}&compose=1&bend=0.5&pace={pace}&direction={direction}&elapsed_ms={ms}"
            );
            lab(&hash).unwrap().2.unwrap()
        };
        let disk = read("disk", -1, 6, 250);
        let ball = read("ball", 1, 6, 250);
        assert_eq!((disk.selector, ball.selector), ("auto", "auto"));
        assert_eq!((disk.turn, ball.turn), (Some("low"), Some("even")));
        assert_eq!((disk.progress, disk.rate), (0.25, -1.));
        assert_eq!(read("disk", 1, 6, 250).progress, 0.75);
        let paused = read("disk", -1, 0, 250);
        assert_eq!((paused.progress, paused.rate), (0.5, 0.));
        for timed in [
            "direction=1&pace=6",
            "elapsed_ms=1&pace=6",
            "elapsed_ms=0&direction=1",
            "elapsed_ms=-1&direction=-1&pace=6",
            "elapsed_ms=4294967296&direction=-1&pace=6",
            "elapsed_ms=1&direction=0&pace=6",
            "elapsed_ms=1&direction=1&pace=7",
            "elapsed_ms=1&direction=1&pace=6&to=none",
        ] {
            let error = lab(timed).err().unwrap();
            assert_eq!(super::super::restore(timed).unwrap_err(), error);
        }
    }

    #[test]
    fn the_first_value_wins_and_exactly_overrides_the_slider() {
        let (p, _, _) =
            lab("count=10&dots=1000&dots=16&source=cubic&coefficients=0+-1%20-1&chart=auto")
                .unwrap();
        assert_eq!(p.count, 1000);
        assert!(matches!(p.lab.source, Source::Cubic(Ok(([-1, -1, 0], _)))));
        assert_eq!(p.lab.chart, Chart::Ball);
        assert_eq!(lab("count=10.12").unwrap().0.count, 1024);
        assert_eq!(lab("dots=2").unwrap().0.count, 16);
        assert_eq!(lab("dots=1e8").unwrap().0.count, 4_194_304);
    }
}

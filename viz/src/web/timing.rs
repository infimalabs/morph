use super::{Document, Element, HtmlInputElement, JsCast, JsValue, element};
use crate::scene::{
    ringdown::{Measure, Trace},
    timing::Settings,
};

#[derive(Clone)]
pub(super) struct Controls {
    pub inputs: [HtmlInputElement; 6],
    outputs: [Element; 4],
    interval: Element,
    measure: Element,
    sizes: [Element; 2],
}

impl Controls {
    pub fn new(document: &Document) -> Result<Self, JsValue> {
        let get = |id| element(document, id);
        let input = |id| {
            get(id)?
                .dyn_into::<HtmlInputElement>()
                .map_err(JsValue::from)
        };
        Ok(Self {
            inputs: [
                input("capture")?,
                input("spacing")?,
                input("tilt")?,
                input("drift")?,
                input("match-drag")?,
                input("lock-frame")?,
            ],
            outputs: [
                get("capture-out")?,
                get("spacing-out")?,
                get("tilt-out")?,
                get("drift-out")?,
            ],
            interval: get("interval")?,
            measure: get("locked-measure")?,
            sizes: [get("first-size")?, get("last-size")?],
        })
    }

    pub fn read(&self) -> Settings {
        let [sample, spacing, tilt, drift, law, lock] = &self.inputs;
        Settings {
            sample: sample.value_as_number() as usize,
            spacing: spacing.value_as_number(),
            tilt: tilt.value_as_number() / 90.,
            drift: drift.value_as_number(),
            matched: law.checked(),
            locked: lock.checked(),
        }
    }

    pub fn show(&self, settings: Settings, trace: &Trace) {
        let tilt = match (settings.tilt * 90.).round() as u32 {
            0 => "plane".to_owned(),
            90 => "axis".to_owned(),
            degrees => format!("{degrees}°"),
        };
        let values = [
            ["0 start", "1 / 3", "2 / 3", "3 end"][settings.sample].to_owned(),
            format!("{:.2}", settings.spacing),
            tilt,
            format!("{:+.2}", settings.drift),
        ];
        for (out, value) in self.outputs.iter().zip(values) {
            out.set_text_content(Some(&value));
        }
        let result = match trace.interval {
            Some(t) => format!("Measured interval  {t:.3}"),
            None if settings.matched => "Cannot tell · no relative motion".into(),
            None => "Cannot tell · readings too close".into(),
        };
        self.interval.set_text_content(Some(&result));
        let label = match trace.measure {
            Measure::Volume => "Locked · signed volumes 012 → 123",
            Measure::Area => "Locked · triangle areas 01 → 12",
            Measure::Length => "Locked · lengths 0 → 1",
            Measure::Frozen => "One locked position in all four captures",
        };
        self.measure.set_text_content(Some(label));
        if trace.measure == Measure::Frozen {
            for out in &self.sizes {
                out.set_text_content(None);
            }
            return;
        }
        for (out, v) in self.sizes.iter().zip(trace.measures) {
            let text = if v.abs() < 0.001 {
                format!("{v:+.2e}")
            } else {
                format!("{v:+.4}")
            };
            out.set_text_content(Some(&text));
        }
    }
}

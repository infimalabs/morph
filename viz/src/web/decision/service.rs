use super::{Document, Element, Event, HtmlInputElement, JsCast, JsValue, element, listen};
use crate::scene::service::{BOUNDED, COINCIDENT, EXACT, LIMIT, REORDERED, Record};
use morph::search::CapFit;
use std::cell::RefCell;
use std::fmt::{Display, Write};
use std::rc::Rc;
use web_sys::HtmlSelectElement;

fn range<T: Display + Eq>((lo, hi): (T, T)) -> String {
    if lo == hi {
        lo.to_string()
    } else {
        format!("{lo}–{hi}")
    }
}

fn verdict(record: &Record, count: (usize, usize), fit: CapFit) -> String {
    let name = |slot: usize| record.jobs[slot].0;
    match fit {
        CapFit::None => "None remain".to_owned(),
        CapFit::Guaranteed { slot } => format!("{} alone", name(slot)),
        CapFit::Possible { slot } => format!("Withheld: only {} may remain", name(slot)),
        CapFit::Multiple { first, second } if count.0 == count.1 => {
            format!(
                "No sole survivor: {} and {} remain",
                name(first),
                name(second)
            )
        }
        CapFit::Multiple { first, second } if count.0 >= 2 => {
            format!(
                "At least two remain; possible: {}, {}",
                name(first),
                name(second)
            )
        }
        CapFit::Multiple { first, second } => {
            format!("Withheld: {} and {} may remain", name(first), name(second))
        }
    }
}

fn finishes(record: &Record, z: u64) -> String {
    let mut result = String::new();
    for (job, (lo, hi)) in record.jobs {
        if (lo..=hi).contains(&z) {
            if !result.is_empty() {
                result.push_str(", ");
            }
            let _ = write!(result, "{job}{}", if lo == hi { "" } else { "?" });
        }
    }
    if result.is_empty() {
        "None".into()
    } else {
        result
    }
}

#[derive(Clone)]
struct Column {
    jobs: Element,
    total: Element,
    readings: [Element; 5],
}

impl Column {
    fn new(document: &Document, side: &str) -> Result<Self, JsValue> {
        let get = |key| element(document, &format!("service-{side}-{key}"));
        Ok(Self {
            jobs: get("jobs")?,
            total: get("total")?,
            readings: [
                get("served")?,
                get("before")?,
                get("finish")?,
                get("after")?,
                get("last")?,
            ],
        })
    }

    fn set_record(&self, record: &Record) {
        let mut jobs = String::new();
        for (job, band) in record.jobs {
            if !jobs.is_empty() {
                jobs.push_str(" · ");
            }
            let _ = write!(jobs, "{job} {}", range(band));
        }
        self.jobs.set_text_content(Some(&jobs));
        self.total.set_text_content(Some(&range(record.total)));
    }

    fn show(&self, record: &Record, z: u64) {
        let (meter, fit) = record.read(z);
        for (out, value) in self.readings.iter().zip([
            range(meter.total),
            meter.before.map_or_else(|| "—".into(), range),
            finishes(record, z),
            range(meter.after),
            verdict(record, meter.after, fit),
        ]) {
            out.set_text_content(Some(&value));
        }
    }
}

pub(super) fn bind(document: &Document) -> Result<(), JsValue> {
    let get = |id| element(document, id);
    let choice: HtmlSelectElement = get("service-record")?.dyn_into()?;
    let ruler: HtmlInputElement = get("service-z")?.dyn_into()?;
    ruler.set_max(&LIMIT.to_string());
    let panel = get("service")?;
    let tick = get("service-tick")?;
    let table = get("service-table")?;
    let left = Column::new(document, "left")?;
    let right = Column::new(document, "right")?;
    let records = Rc::new(RefCell::new(None));
    let refresh = {
        let (left, right) = (left.clone(), right.clone());
        let records = records.clone();
        let ruler = ruler.clone();
        move || {
            let records = records.borrow();
            let Some((main, comparison)) = records.as_ref() else {
                return;
            };
            let z = ruler.value_as_number() as u64;
            tick.set_text_content(Some(&z.to_string()));
            left.show(main, z);
            if let Some(record) = comparison {
                right.show(record, z);
            }
        }
    };
    let update = refresh.clone();
    let selected = choice.clone();
    listen(&choice, "input", move |_: Event| {
        let jobs = match selected.value().as_str() {
            "exact" => Some((EXACT[0], Some(EXACT[1]))),
            "bounded" => Some((BOUNDED, None)),
            "reordered" => Some((REORDERED, None)),
            "coincident" => Some((COINCIDENT, None)),
            _ => None,
        };
        *records.borrow_mut() = jobs.map(|(a, b)| {
            let main = Record::prepare(a);
            left.set_record(&main);
            let comparison = b.map(|jobs| {
                let record = Record::prepare(jobs);
                right.set_record(&record);
                record
            });
            (main, comparison)
        });
        let _ = panel.toggle_attribute_with_force("hidden", jobs.is_none());
        let _ = table.toggle_attribute_with_force("data-pair", matches!(jobs, Some((_, Some(_)))));
        update();
    })?;
    listen(&ruler, "input", move |_: Event| refresh())
}

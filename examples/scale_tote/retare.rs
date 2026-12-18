use super::{Band, MAX_REFERENCES, end, field};
use std::borrow::Cow;
use std::ffi::OsStr;
use std::io::{self, Read, Write};
use std::str::SplitWhitespace;

#[path = "retare_fit.rs"]
mod fit;
use fit::Gains;

const LIMIT: i32 = 2;
const REFERENCE: i32 = 4;
const GRID: std::ops::RangeInclusive<i32> = 0..=REFERENCE;
const DEADLINE: u8 = 2;
const HOLD_COST: u32 = 4;
const WRONG_COST: u32 = 16;
const DEMO: &str = "\
gain 1 4
prior 0 0 0
prior 4 8 8
case quiet same 2 2 0 0 1 open
case drift-pass offset 2 2 2 0 1 open
case drift-reject offset 3 2 0 0 1 open
case gain-pass gain 2 3 0 0 1 open
case gain-reject gain 3 2 0 0 1 open
case bounded offset 2 2 2 1 1 open
case late gain 2 3 0 0 2 open
case denied offset 2 2 2 0 1 closed
case foreign offset 2 2 2 0 1 foreign
case conflict same 2 2 16 0 1 open
";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    Same,
    Offset,
    Gain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Port {
    Open,
    Closed,
    Foreign,
}

struct Plant<'a> {
    name: &'a str,
    change: Change,
    mass: i32,
    gain: i32,
    offset: i32,
    radius: i32,
    delay: u8,
    port: Port,
}

struct Calibration {
    fresh: Gains,
    carried: Gains,
    prior: Vec<Band>,
}

fn plant<'a>(row: &mut SplitWhitespace<'a>) -> Result<Plant<'a>, &'static str> {
    let name = row.next().ok_or("missing case name")?;
    let change = match row.next() {
        Some("same") => Change::Same,
        Some("offset") => Change::Offset,
        Some("gain") => Change::Gain,
        _ => return Err("expected same, offset or gain"),
    };
    let (mass, gain, offset, radius, delay) = (
        field(row)?,
        field(row)?,
        field(row)?,
        field(row)?,
        field(row)?,
    );
    let port = match row.next() {
        Some("open") => Port::Open,
        Some("closed") => Port::Closed,
        Some("foreign") => Port::Foreign,
        _ => return Err("expected open, closed or foreign ADC port"),
    };
    end(row)?;
    if !GRID.contains(&mass)
        || !(1..=64).contains(&gain)
        || !(-256..=256).contains(&offset)
        || !(0..=16).contains(&radius)
        || !(1..=4).contains(&delay)
    {
        return Err(
            "case out of range: mass 0..4, gain 1..64, offset ±256, radius 0..16, delay 1..4",
        );
    }
    Ok(Plant {
        name,
        change,
        mass,
        gain,
        offset,
        radius,
        delay,
        port,
    })
}

fn parse(text: &str) -> Result<(Calibration, Vec<Plant<'_>>), String> {
    let mut range = None;
    let mut prior = Vec::new();
    let mut cases = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let mut row = line.split('#').next().unwrap().split_whitespace();
        let Some(kind) = row.next() else { continue };
        let mut accept = || match kind {
            "gain" if range.is_none() => {
                let low = field(&mut row)?;
                let high = field(&mut row)?;
                end(&mut row)?;
                range = Some((low, high));
                Ok(())
            }
            "prior" if range.is_some() && cases.is_empty() && prior.len() < MAX_REFERENCES => {
                let b = Band::new(field(&mut row)?, field(&mut row)?, field(&mut row)?);
                end(&mut row)?;
                prior.push(b.ok_or("reversed reference interval")?);
                Ok(())
            }
            "case" if range.is_some() && !prior.is_empty() => {
                let p = plant(&mut row)?;
                let (lo, hi) = range.unwrap();
                if !(lo..=hi).contains(&p.gain) {
                    return Err("plant gain outside the declared host range");
                }
                cases.push(p);
                Ok(())
            }
            _ => Err("expected gain, prior bands, then cases"),
        };
        accept().map_err(|err| format!("line {}: {err}", index + 1))?;
    }
    let fresh = range
        .and_then(|(lo, hi)| Gains::new(lo, hi))
        .ok_or("expected a positive ordered gain range")?;
    let carried = fresh
        .prior(&prior)
        .ok_or("prior references admit no allowed nonvertical calibration")?;
    if cases.is_empty() {
        return Err("expected at least one case".into());
    }
    Ok((
        Calibration {
            fresh,
            carried,
            prior,
        },
        cases,
    ))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Readout {
    Repeat,
    Zero,
    Span,
    Direct,
}

impl Readout {
    fn fee(self) -> u32 {
        if self == Self::Direct { 5 } else { 1 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Policy {
    Cached,
    Repeat,
    Tare,
    Full,
    Selective,
    Direct,
}

const POLICIES: [Policy; 6] = [
    Policy::Cached,
    Policy::Repeat,
    Policy::Tare,
    Policy::Full,
    Policy::Selective,
    Policy::Direct,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Exposure(u8);

const PRIOR: Exposure = Exposure(0);
const FRESH: Exposure = Exposure(1);
const FOREIGN: Exposure = Exposure(2);

struct Receipt {
    stamp: Exposure,
    arrival: u8,
    values: [i32; 2],
}

impl Plant<'_> {
    fn stamp(&self) -> Exposure {
        if self.change == Change::Same {
            PRIOR
        } else {
            FRESH
        }
    }

    fn counts(&self, mass: i32, radius: i32) -> [i32; 2] {
        let count = self.gain * mass + self.offset;
        [count - radius, count + radius]
    }

    fn acquire(&self, ask: Readout, issue: u8) -> Option<Receipt> {
        if self.port == Port::Closed && ask != Readout::Direct {
            return None;
        }
        let values = match ask {
            Readout::Repeat => self.counts(self.mass, 0),
            Readout::Zero => self.counts(0, self.radius),
            Readout::Span => self.counts(REFERENCE, self.radius),
            Readout::Direct => [self.mass; 2],
        };
        let stamp = if self.port == Port::Foreign && ask != Readout::Direct {
            FOREIGN
        } else {
            self.stamp()
        };
        Some(Receipt {
            stamp,
            arrival: issue + self.delay,
            values,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Pass,
    Reject,
    Hold,
    Inconsistent,
}

fn verdict(bounds: Option<(i32, i32)>) -> Verdict {
    match bounds {
        None => Verdict::Inconsistent,
        Some((_, hi)) if hi <= LIMIT => Verdict::Pass,
        Some((lo, _)) if lo > LIMIT => Verdict::Reject,
        Some(_) => Verdict::Hold,
    }
}

fn bounds(mut candidates: impl Iterator<Item = i32>) -> Option<(i32, i32)> {
    let lo = candidates.next()?;
    Some((lo, candidates.last().unwrap_or(lo)))
}

struct Evidence<'a> {
    gains: Gains,
    rows: Cow<'a, [Band]>,
    stamp: Exposure,
    counts: [i32; 2],
    direct: Option<i32>,
}

impl<'a> Evidence<'a> {
    fn new(
        calibration: &'a Calibration,
        change: Change,
        stamp: Exposure,
        counts: [i32; 2],
    ) -> Self {
        let (gains, rows) = match change {
            Change::Same => (
                calibration.carried,
                Cow::Borrowed(calibration.prior.as_slice()),
            ),
            Change::Offset => (calibration.carried, Cow::Borrowed(&[][..])),
            Change::Gain => (calibration.fresh, Cow::Borrowed(&[][..])),
        };
        Self {
            gains,
            rows,
            stamp,
            counts,
            direct: None,
        }
    }

    fn accept(&mut self, ask: Readout, [lo, hi]: [i32; 2]) {
        match ask {
            Readout::Repeat => self.counts = [self.counts[0].max(lo), self.counts[1].min(hi)],
            Readout::Zero => self.rows.to_mut().push(Band::new(0, lo, hi).unwrap()),
            Readout::Span => self
                .rows
                .to_mut()
                .push(Band::new(REFERENCE, lo, hi).unwrap()),
            Readout::Direct => self.direct = Some(lo),
        }
    }

    fn assess(&self) -> Option<(i32, i32)> {
        if let Some(mass) = self.direct {
            return Some((mass, mass));
        }
        let gains = self.gains.intersect(&self.rows)?;
        let [lo, hi] = self.counts;
        let mut tote = Band::new(0, lo, hi)?;
        bounds(GRID.filter(|&mass| {
            tote.x = mass;
            gains.supports(&self.rows, tote)
        }))
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Bill {
    attempts: u32,
    replies: u32,
    fees: u32,
}

#[derive(PartialEq, Eq)]
enum Disposition {
    Accepted,
    Late,
    MixedExposure,
}

impl Disposition {
    fn label(&self) -> &'static str {
        match self {
            Self::Accepted => "accepted",
            Self::Late => "late",
            Self::MixedExposure => "mixed-exposure",
        }
    }
}

fn buy(
    evidence: &mut Evidence<'_>,
    plant: &Plant<'_>,
    ask: Readout,
    issue: u8,
    bill: &mut Bill,
    mut out: impl Write,
) -> io::Result<Option<u8>> {
    let Some(receipt) = plant.acquire(ask, issue) else {
        writeln!(out, "  issue={issue} read={ask:?} refused fee=0")?;
        return Ok(None);
    };
    bill.attempts += 1;
    bill.replies += 1; // Every transmitted reply is counted, including drain.
    bill.fees += ask.fee();
    let status = if receipt.stamp != evidence.stamp {
        Disposition::MixedExposure
    } else if receipt.arrival > DEADLINE {
        Disposition::Late
    } else {
        Disposition::Accepted
    };
    writeln!(
        out,
        "  issue={issue} read={ask:?} arrival={} stamp={} values={:?} {} fee={}",
        receipt.arrival,
        receipt.stamp.0,
        receipt.values,
        status.label(),
        ask.fee()
    )?;
    if status == Disposition::Accepted {
        evidence.accept(ask, receipt.values);
        Ok(Some(receipt.arrival))
    } else {
        Ok(None)
    }
}

fn run<'a>(
    calibration: &'a Calibration,
    plant: &Plant<'_>,
    policy: Policy,
    mut out: impl Write,
) -> io::Result<(Evidence<'a>, Bill)> {
    let mut evidence = Evidence::new(
        calibration,
        plant.change,
        plant.stamp(),
        plant.counts(plant.mass, plant.radius),
    );
    let mut bill = Bill::default();
    writeln!(
        out,
        "case={} policy={policy:?} exposure={} deadline={DEADLINE} initial-counts={:?}",
        plant.name, evidence.stamp.0, evidence.counts
    )?;
    let mut ask = |read, issue, evidence: &mut Evidence<'_>| {
        buy(evidence, plant, read, issue, &mut bill, &mut out)
    };
    match policy {
        Policy::Cached => {}
        Policy::Repeat => {
            ask(Readout::Repeat, 0, &mut evidence)?;
        }
        Policy::Tare => {
            ask(Readout::Zero, 0, &mut evidence)?;
        }
        Policy::Full => {
            ask(Readout::Zero, 0, &mut evidence)?;
            ask(Readout::Span, 1, &mut evidence)?;
        }
        Policy::Selective => {
            if verdict(evidence.assess()) == Verdict::Hold
                && let Some(when) = ask(Readout::Zero, 0, &mut evidence)?
                && when < DEADLINE
                && verdict(evidence.assess()) == Verdict::Hold
            {
                ask(Readout::Span, when, &mut evidence)?;
            }
        }
        Policy::Direct => {
            ask(Readout::Direct, 0, &mut evidence)?;
        }
    }
    Ok((evidence, bill))
}

fn score(pick: Verdict, actual: i32) -> u32 {
    match (pick, actual <= LIMIT) {
        (Verdict::Pass, true) | (Verdict::Reject, false) => 0,
        (Verdict::Hold | Verdict::Inconsistent, _) => HOLD_COST,
        _ => WRONG_COST,
    }
}

fn replay(text: &str, mut out: impl Write) -> Result<(), Box<dyn std::error::Error>> {
    let (calibration, plants) = parse(text)?;
    writeln!(
        out,
        "mass-grid=0..={REFERENCE} limit={LIMIT} receipt-fee=1 direct-fee=5 hold-cost={HOLD_COST} wrong-cost={WRONG_COST}"
    )?;
    for plant in &plants {
        for policy in POLICIES {
            let (evidence, bill) = run(&calibration, plant, policy, &mut out)?;
            let candidates = evidence.assess();
            let pick = verdict(candidates);
            let loss = score(pick, plant.mass);
            writeln!(
                out,
                "  {pick:?} masses={candidates:?} actual={} paid-requests={} replies={} fees={} decision-cost={loss} total={}",
                plant.mass,
                bill.attempts,
                bill.replies + 1,
                bill.fees,
                bill.fees + loss
            )?;
        }
    }
    Ok(())
}

pub(super) fn main(path: Option<&OsStr>) -> Result<(), Box<dyn std::error::Error>> {
    let mut out = io::stdout().lock();
    match path {
        None => replay(DEMO, &mut out),
        Some(path) if path == "-" => {
            let mut input = String::new();
            io::stdin().lock().read_to_string(&mut input)?;
            replay(&input, &mut out)
        }
        Some(path) => replay(&std::fs::read_to_string(path)?, &mut out),
    }
}

#[cfg(test)]
#[path = "retare_test.rs"]
mod tests;

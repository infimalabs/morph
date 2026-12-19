use super::{Capture, MASS_MAX, STEP, Stamp, end, field};
use std::collections::BTreeSet;
use std::ops::Range;
use std::str::SplitWhitespace;

pub(super) const DEMO: &str = "\
gain 1 4
# epoch tote mass gain offset radius bias sku-mask limit lane centre velocity deadline link-delay delivery handoff
7 1 1 2 -3 0 0 31 1 right 8 -2 5 0 single restart
7 2 2 2 -3 0 0 31 1 right 8 2 5 0 single keep
7 3 2 2 -2 0 0 31 2 left 8 2 5 0 duplicate restart
7 4 2 2 -2 1 0 31 2 right 8 2 5 0 single keep
7 5 2 2 -2 0 16 31 2 right 8 2 5 0 single keep
7 6 1 2 -3 0 0 31 1 right 8 -2 5 0 tote keep
7 7 1 2 -3 0 0 31 1 right 8 -2 5 0 epoch keep
7 8 1 2 -3 0 0 31 1 right 8 -2 5 4 single keep
7 9 1 2 -3 0 0 31 1 right 9 -2 5 0 single keep
7 10 2 2 -3 0 0 31 2 right 8 -2 1 0 single keep
7 11 2 2 -3 0 0 31 2 left 8 2 5 0 single keep
";

pub(super) const MAX_GAIN: u8 = 32;
const MAX_COUNT_OFFSET: i16 = 128;
const MAX_RADIUS: i16 = 16;
const MAX_CENTRE: u64 = 12;
const MIN_CENTRE: u64 = 4;
const MAX_TICK: u16 = 64;
pub(super) const ALL_SKUS: u8 = (1 << (MASS_MAX + 1)) - 1;

const LEFT: Range<u64> = 2..7;
const STRAIGHT: Range<u64> = 6..11;
const RIGHT: Range<u64> = 10..15;

#[derive(Clone, Debug)]
pub(super) struct Lane {
    pub(super) limit: u8,
    pub(super) window: Range<u64>,
}

#[derive(Clone, Copy)]
pub(super) enum Delivery {
    Single,
    Duplicate,
    WrongTote,
    WrongEpoch,
}

pub(super) struct Case {
    pub(super) stamp: Stamp,
    pub(super) capture: Capture,
    pub(super) mass: u8,
    pub(super) lane: Lane,
    pub(super) centre: u64,
    pub(super) velocity: i64,
    pub(super) deadline: u16,
    pub(super) delay: u16,
    pub(super) delivery: Delivery,
    pub(super) restart: bool,
}

struct Plant {
    mass: u8,
    gain: u8,
    offset: i16,
    radius: i16,
    bias: i16,
    skus: u8,
}

impl Plant {
    fn parse(row: &mut SplitWhitespace<'_>, [lo, hi]: [u8; 2]) -> Result<Self, &'static str> {
        let fields = Self {
            mass: field(row)?,
            gain: field(row)?,
            offset: field(row)?,
            radius: field(row)?,
            bias: field(row)?,
            skus: field(row)?,
        };
        if fields.mass > MASS_MAX
            || !(lo..=hi).contains(&fields.gain)
            || !(-MAX_COUNT_OFFSET..=MAX_COUNT_OFFSET).contains(&fields.offset)
            || !(0..=MAX_RADIUS).contains(&fields.radius)
            || !(-MAX_COUNT_OFFSET..=MAX_COUNT_OFFSET).contains(&fields.bias)
            || fields.skus & !ALL_SKUS != 0
            || fields.skus & (1 << fields.mass) == 0
        {
            return Err("outside promised plant gain, SKU or ADC range");
        }
        Ok(fields)
    }

    fn capture(&self, gain: [u8; 2]) -> Capture {
        let counts = |m, bias| {
            let count = i16::from(self.gain) * i16::from(m) + self.offset + bias;
            [count - self.radius, count + self.radius]
        };
        Capture {
            gain,
            skus: self.skus,
            bands: [
                counts(0, 0),
                counts(MASS_MAX, 0),
                counts(self.mass, self.bias),
            ],
        }
    }
}

fn lane(row: &mut SplitWhitespace<'_>) -> Result<Lane, &'static str> {
    let limit: u8 = field(row)?;
    let window = match row.next() {
        Some("left") => LEFT,
        Some("straight") => STRAIGHT,
        Some("right") => RIGHT,
        _ => return Err("expected left, straight or right lane"),
    };
    if limit > MASS_MAX {
        return Err("lane load outside the mass grid");
    }
    Ok(Lane { limit, window })
}

fn case(row: &mut SplitWhitespace<'_>, gain: [u8; 2]) -> Result<Case, &'static str> {
    let stamp = [field(row)?, field(row)?];
    let plant = Plant::parse(row, gain)?;
    let lane = lane(row)?;
    let (centre, velocity, deadline, delay) = (field(row)?, field(row)?, field(row)?, field(row)?);
    let delivery = match row.next() {
        Some("single") => Delivery::Single,
        Some("duplicate") => Delivery::Duplicate,
        Some("tote") => Delivery::WrongTote,
        Some("epoch") => Delivery::WrongEpoch,
        _ => return Err("expected single, duplicate, tote or epoch delivery"),
    };
    let restart = match row.next() {
        Some("restart") => true,
        Some("keep") => false,
        _ => return Err("expected restart or keep at handoff"),
    };
    end(row)?;
    if !(MIN_CENTRE..=MAX_CENTRE).contains(&centre)
        || ![-STEP, STEP].contains(&velocity)
        || deadline > MAX_TICK
        || delay > MAX_TICK
    {
        return Err("centre must be 4..12, velocity ±2 and ticks at most 64");
    }
    Ok(Case {
        stamp,
        capture: plant.capture(gain),
        mass: plant.mass,
        lane,
        centre,
        velocity,
        deadline,
        delay,
        delivery,
        restart,
    })
}

pub(super) fn parse(text: &str) -> Result<Vec<Case>, String> {
    let mut gain = None;
    let mut cases = Vec::new();
    let mut stamps = BTreeSet::new();
    for (index, line) in text.lines().enumerate() {
        let mut words = line.split('#').next().unwrap().split_whitespace();
        let Some(first) = words.clone().next() else {
            continue;
        };
        let mut accept = || {
            if first == "gain" && gain.is_none() {
                words.next();
                let (lo, hi) = (field(&mut words)?, field(&mut words)?);
                end(&mut words)?;
                if lo == 0 || lo > hi || hi > MAX_GAIN {
                    return Err("expected 1 <= gain min <= max <= 32");
                }
                gain = Some([lo, hi]);
            } else {
                let item = case(&mut words, gain.ok_or("expected gain MIN MAX first")?)?;
                if !stamps.insert(item.stamp) {
                    return Err("reused exposure and tote stamp");
                }
                cases.push(item);
            }
            Ok(())
        };
        accept().map_err(|err| format!("line {}: {err}", index + 1))?;
    }
    if cases.is_empty() {
        return Err("expected at least one tote".into());
    }
    Ok(cases)
}

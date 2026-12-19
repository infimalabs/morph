//! Send one addressed 64-row window. No source or scorer in the reader.
use super::{Four, check, predict, ranges, turn};
use std::error::Error;
use std::io::{BufRead, BufReader, Read, Write};

#[path = "voltage_link.rs"]
pub(super) mod link;

type Result<T, E = Box<dyn Error>> = std::result::Result<T, E>;
type Rows = [[i32; 3]; 64];
const MASS: Four = [28, 20, 10, 6];
const ENDS: [u64; 4] = [28, 48, 58, 64];
const PERIOD: u8 = 32;
const CHANNELS: &[u8] = b"V1,V2,V3";
const SCALE: i64 = 100_000;

#[derive(Clone, Copy)]
struct Address {
    epoch: u64,
    tick: i32,
}

impl Address {
    fn parse(epoch: &str, tick: &str) -> Result<Self> {
        Ok(Self {
            epoch: epoch.parse()?,
            tick: tick.parse()?,
        })
    }
}

// Five decimal places for seconds and volts, including negative fractions.
fn counts(field: &str) -> Result<i32> {
    let (whole, frac) = field.split_once('.').ok_or("missing decimal point")?;
    let magnitude = whole.strip_prefix('-').unwrap_or(whole);
    if frac.len() != 5
        || !magnitude
            .bytes()
            .chain(frac.bytes())
            .all(|c| c.is_ascii_digit())
    {
        return Err("expected five-place signed decimal".into());
    }
    let n = i64::from(magnitude.parse::<i32>()?) * SCALE + frac.parse::<i64>()?;
    Ok(i32::try_from(if whole.starts_with('-') { -n } else { n })?)
}

fn slice(input: impl BufRead, tick: i32) -> Result<Rows> {
    let mut lines = input.lines();
    if lines.nth(2).transpose()?.as_deref() != Some("t_sec,V1,V2,V3") {
        return Err("expected Rennes header".into());
    }
    let mut rows = [[0; 3]; 64];
    let mut filled = 0;
    for line in lines {
        let line = line?;
        let mut fields = line.split(',');
        let time = counts(fields.next().unwrap())?;
        if filled == 0 && time < tick {
            continue;
        }
        if tick.checked_add(filled as i32) != Some(time) {
            return Err("missing or reordered voltage tick".into());
        }
        for sample in &mut rows[filled] {
            *sample = counts(fields.next().ok_or("short voltage row")?)?;
        }
        if fields.next().is_some() {
            return Err("extra voltage channel".into());
        }
        filled += 1;
        if filled == rows.len() {
            return Ok(rows);
        }
    }
    Err("incomplete voltage window".into())
}

fn generated() -> Rows {
    std::array::from_fn(|i| {
        let t = i as i32 - 32;
        [t, 3 - t * t, 7 * (t % 5) + 2 * t]
    })
}

fn moments(rows: &Rows, channel: usize) -> Four {
    ranges(&ENDS).map(|span| rows[span].iter().map(|r| i64::from(r[channel])).sum())
}

const RELATIVE: u8 = 0;
const MOMENTS: u8 = 1;
const SAMPLES: u8 = 2;
const B_SUMS: u8 = 4;

fn header(address: Address, format: u8) -> Vec<u8> {
    let mut bytes = CHANNELS.to_vec();
    bytes.extend(address.epoch.to_le_bytes());
    bytes.extend(address.tick.to_le_bytes());
    bytes.push(format);
    bytes
}

#[derive(Clone, Copy, Debug)]
enum Offer {
    Relative,
    Upgrade,
    Moments,
    Raw,
}

struct Capture {
    packet: Vec<u8>,
    retained: Option<Vec<u8>>,
}

impl Capture {
    fn seal(rows: &Rows, address: Address, offer: Offer) -> Result<Self> {
        let format = match offer {
            Offer::Relative | Offer::Upgrade => RELATIVE,
            Offer::Moments => MOMENTS,
            Offer::Raw => SAMPLES,
        };
        let mut retained = matches!(offer, Offer::Upgrade).then(|| header(address, B_SUMS));
        let mut bytes = header(address, format);
        for channel in 0..3 {
            if format == SAMPLES {
                for row in rows {
                    bytes.extend(row[channel].to_le_bytes());
                }
                continue;
            }
            let sums = moments(rows, channel);
            if format == RELATIVE {
                if let Some(reply) = &mut retained {
                    reply.extend(i32::try_from(sums[1])?.to_le_bytes());
                }
                bytes.push(sums.iter().sum::<i64>().rem_euclid(i64::from(PERIOD)) as u8);
                for detail in check::encode(MASS, sums, check::OTHERS[3]) {
                    bytes.extend(i32::try_from(detail)?.to_le_bytes());
                }
            } else {
                for sum in sums {
                    bytes.extend(i32::try_from(sum)?.to_le_bytes());
                }
            }
        }
        Ok(Self {
            packet: bytes,
            retained,
        })
    }
}

type Values = [i64; 3];

struct Window {
    contrast: Values,
    mean: Option<Values>,
    first: Option<Values>,
}

fn channels<const N: usize>(body: &[u8]) -> Result<&[[u8; N]; 3]> {
    if body.len() > 3 * N {
        return Err("trailing voltage data".into());
    }
    body.as_chunks::<N>()
        .0
        .first_chunk()
        .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::UnexpectedEof).into())
}

fn word(bytes: [u8; 4]) -> i64 {
    i64::from(i32::from_le_bytes(bytes))
}

// (AB)(CD) -> A(B(CD)) -> A((BC)D). In the last chart retain
// the fractional part as well as the rounded B|C detail.
fn contrast(phase: u8, mut details: [i64; 3]) -> i64 {
    let [a, b, c, d] = MASS;
    let sum = i64::from(phase);
    turn(sum, [a, b, c + d], [0, 1], &mut details, true);
    let bcd = sum - predict(sum, a, a + b + c + d) - details[0];
    turn(bcd, [b, c, d], [1, 2], &mut details, false);
    let bc = predict(bcd, b + c, b + c + d) + details[2];
    let left = predict(bc, b, b + c) + details[1];
    3 * left - 2 * bc
}

fn unpack(bytes: &[u8], address: Address) -> Result<(u8, &[u8])> {
    let stamped = bytes.strip_prefix(CHANNELS).ok_or("wrong channel order")?;
    let payload = stamped
        .strip_prefix(&address.epoch.to_le_bytes())
        .and_then(|p| p.strip_prefix(&address.tick.to_le_bytes()))
        .ok_or("wrong voltage window")?;
    let (&format, body) = payload.split_first().ok_or("missing voltage format")?;
    Ok((format, body))
}

fn receive(bytes: &[u8], address: Address) -> Result<Window> {
    let (format, body) = unpack(bytes, address)?;
    let (b, c, first) = match format {
        RELATIVE => {
            let data = channels::<{ 1 + size_of::<[i32; 3]>() }>(body)?;
            if data.iter().any(|ch| ch[0] >= PERIOD) {
                return Err("invalid relative phase".into());
            }
            let contrast = data.each_ref().map(|ch| {
                let details = ch[1..].as_chunks::<4>().0;
                contrast(ch[0], std::array::from_fn(|i| word(details[i])))
            });
            return Ok(Window {
                contrast,
                mean: None,
                first: None,
            });
        }
        MOMENTS => {
            let data = channels::<{ size_of::<[i32; 4]>() }>(body)?
                .each_ref()
                .map(|ch| ch.as_chunks::<4>().0);
            (data.map(|ch| word(ch[1])), data.map(|ch| word(ch[2])), None)
        }
        SAMPLES => {
            let data = channels::<{ size_of::<Rows>() / 3 }>(body)?
                .each_ref()
                .map(|ch| ch.as_chunks::<4>().0);
            let sum = |span: std::ops::Range<usize>| {
                data.map(|ch| ch[span.clone()].iter().copied().map(word).sum::<i64>())
            };
            let [_, b, c, _] = ranges(&ENDS);
            (sum(b), sum(c), Some(data.map(|ch| word(ch[0]))))
        }
        _ => return Err("unknown voltage format".into()),
    };
    Ok(Window {
        contrast: std::array::from_fn(|i| b[i] - 2 * c[i]),
        mean: Some(b),
        first,
    })
}

fn answer(
    address: Address,
    name: &str,
    mass: i64,
    query: impl FnOnce(Window) -> Option<Values>,
) -> Result<()> {
    // One extra byte suffices to reject overlong frames.
    const LIMIT: u64 = (CHANNELS.len() + 8 + 4 + 1 + size_of::<Rows>() + 1) as u64;
    let mut bytes = Vec::new();
    std::io::stdin()
        .lock()
        .take(LIMIT)
        .read_to_end(&mut bytes)?;
    let answers = query(receive(&bytes, address)?);
    let denominator = mass * SCALE;
    println!(
        "epoch={} tick={} bytes={} {name}",
        address.epoch,
        address.tick,
        bytes.len()
    );
    for i in 0..3 {
        match answers.as_ref().map(|values| values[i]) {
            Some(n) => println!("V{} {n}/{denominator} V", i + 1),
            None => println!("V{} unavailable", i + 1),
        }
    }
    Ok(())
}

pub(super) fn run(mut args: impl Iterator<Item = String>) -> Result<()> {
    let usage = "--voltage send relative|moments|samples EPOCH TICK [CSV] or --voltage read contrast|mean|first EPOCH TICK < FRAME";
    let operation = args.next().ok_or(usage)?;
    let name = args.next().ok_or(usage)?;
    let address = Address::parse(&args.next().ok_or(usage)?, &args.next().ok_or(usage)?)?;
    match operation.as_str() {
        "send" => {
            let offer = match name.as_str() {
                "relative" => Offer::Relative,
                "moments" => Offer::Moments,
                "samples" => Offer::Raw,
                _ => return Err(usage.into()),
            };
            let rows = match args.next() {
                Some(file) if args.next().is_none() => {
                    slice(BufReader::new(std::fs::File::open(file)?), address.tick)?
                }
                None => generated(),
                _ => return Err(usage.into()),
            };
            let capture = Capture::seal(&rows, address, offer)?;
            std::io::stdout().lock().write_all(&capture.packet)?;
        }
        "read" => {
            if args.next().is_some() {
                return Err(usage.into());
            }
            match name.as_str() {
                "contrast" => answer(address, &name, MASS[1], |w| Some(w.contrast))?,
                "mean" => answer(address, &name, MASS[1], |w| w.mean)?,
                "first" => answer(address, &name, 1, |w| w.first)?,
                _ => return Err(usage.into()),
            }
        }
        _ => return Err(usage.into()),
    }
    Ok(())
}

#[cfg(test)]
#[path = "voltage_tests.rs"]
mod tests;

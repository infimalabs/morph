//! Send one addressed 64-row window. No source or scorer in the reader.
use super::{Four, check, predict, ranges, turn};
use std::error::Error;
use std::io::{BufRead, BufReader, Read, Write};

#[path = "voltage_link.rs"]
pub(super) mod link;

type Result<T, E = Box<dyn Error>> = std::result::Result<T, E>;
type Rows = [[i32; 3]; 64];
const MASS: Four = [28, 20, 10, 6];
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
    ranges(&[28, 48, 58, 64]).map(|span| rows[span].iter().map(|r| i64::from(r[channel])).sum())
}

const RELATIVE: u8 = 0;
const MOMENTS: u8 = 1;
const SAMPLES: u8 = 2;

fn header(address: Address, format: u8) -> Vec<u8> {
    let mut bytes = CHANNELS.to_vec();
    bytes.extend(address.epoch.to_le_bytes());
    bytes.extend(address.tick.to_le_bytes());
    bytes.push(format);
    bytes
}

fn send(address: Address, format: u8, rows: &Rows) -> Result<Vec<u8>> {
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
    Ok(bytes)
}

fn take<const N: usize>(bytes: &mut &[u8]) -> Result<[u8; N]> {
    let mut field = [0; N];
    bytes.read_exact(&mut field)?;
    Ok(field)
}

fn word(bytes: &mut &[u8]) -> Result<i64> {
    Ok(i64::from(i32::from_le_bytes(take(bytes)?)))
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

#[derive(Clone, Copy)]
enum Query {
    Contrast,
    Mean,
    First,
}

fn read_channel(bytes: &mut &[u8], format: u8, query: Query) -> Result<Option<i64>> {
    let sums = match format {
        RELATIVE => {
            let [phase] = take(bytes)?;
            if phase >= PERIOD {
                return Err("invalid relative phase".into());
            }
            let details = [word(bytes)?, word(bytes)?, word(bytes)?];
            return Ok(matches!(query, Query::Contrast).then(|| contrast(phase, details)));
        }
        MOMENTS => [word(bytes)?, word(bytes)?, word(bytes)?, word(bytes)?],
        SAMPLES => {
            let mut sums = [0; 4];
            let mut first = None;
            for (count, sum) in MASS.into_iter().zip(&mut sums) {
                for _ in 0..count {
                    let value = word(bytes)?;
                    first.get_or_insert(value);
                    *sum += value;
                }
            }
            if matches!(query, Query::First) {
                return Ok(first);
            }
            sums
        }
        _ => return Err("unknown voltage format".into()),
    };
    Ok(match query {
        Query::Contrast => Some(sums[1] - 2 * sums[2]),
        Query::Mean => Some(sums[1]),
        Query::First => None,
    })
}

fn unpack(mut bytes: &[u8], address: Address) -> Result<(u8, &[u8])> {
    if !bytes.starts_with(CHANNELS) {
        return Err("wrong channel order".into());
    }
    bytes = &bytes[CHANNELS.len()..];
    if u64::from_le_bytes(take(&mut bytes)?) != address.epoch
        || i32::from_le_bytes(take(&mut bytes)?) != address.tick
    {
        return Err("wrong voltage window".into());
    }
    let [format] = take(&mut bytes)?;
    Ok((format, bytes))
}

fn receive(bytes: &[u8], address: Address, query: Query) -> Result<[Option<i64>; 3]> {
    let (format, mut bytes) = unpack(bytes, address)?;
    let mut answers = [None; 3];
    for answer in &mut answers {
        *answer = read_channel(&mut bytes, format, query)?;
    }
    if !bytes.is_empty() {
        return Err("trailing voltage data".into());
    }
    Ok(answers)
}

fn answer(address: Address, name: &str, query: Query) -> Result<()> {
    // One extra byte suffices to reject overlong frames.
    const LIMIT: u64 = (CHANNELS.len() + 8 + 4 + 1 + size_of::<Rows>() + 1) as u64;
    let mut bytes = Vec::new();
    std::io::stdin()
        .lock()
        .take(LIMIT)
        .read_to_end(&mut bytes)?;
    let answers = receive(&bytes, address, query)?;
    let denominator = if matches!(query, Query::First) {
        SCALE
    } else {
        MASS[1] * SCALE
    };
    println!(
        "epoch={} tick={} bytes={} {name}",
        address.epoch,
        address.tick,
        bytes.len()
    );
    for (i, answer) in answers.into_iter().enumerate() {
        match answer {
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
            let format = match name.as_str() {
                "relative" => RELATIVE,
                "moments" => MOMENTS,
                "samples" => SAMPLES,
                _ => return Err(usage.into()),
            };
            let rows = match args.next() {
                Some(file) if args.next().is_none() => {
                    slice(BufReader::new(std::fs::File::open(file)?), address.tick)?
                }
                None => generated(),
                _ => return Err(usage.into()),
            };
            let wire = send(address, format, &rows)?;
            std::io::stdout().lock().write_all(&wire)?;
        }
        "read" => {
            if args.next().is_some() {
                return Err(usage.into());
            }
            let query = match name.as_str() {
                "contrast" => Query::Contrast,
                "mean" => Query::Mean,
                "first" => Query::First,
                _ => return Err(usage.into()),
            };
            answer(address, &name, query)?;
        }
        _ => return Err(usage.into()),
    }
    Ok(())
}

#[cfg(test)]
#[path = "voltage_tests.rs"]
mod tests;

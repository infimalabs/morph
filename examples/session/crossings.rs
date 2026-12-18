//! Fetch changed windows from sealed crossing reports, not the scorer's hours.
use morph::partition::Partition;
use std::{collections::BTreeMap, error::Error, ops::Range};

#[path = "revisions.rs"]
mod revisions;

const DAY: usize = 24;
const STRIDE: usize = 2;
const HEADER: usize = 1 + 4 + 2 + 2;
const PREFIX: u8 = b'P';
const RAW: u8 = b'R';
const ABSENT: u8 = b'?';

#[derive(Clone, Copy)]
struct Window {
    epoch: u32, // caller identifies source, local origin and revision together
    hours: u16,
}

impl Window {
    fn header(self, kind: u8, slot: u16) -> [u8; HEADER] {
        let [a, b, c, d] = self.epoch.to_le_bytes();
        let [n, m] = self.hours.to_le_bytes();
        let [i, j] = slot.to_le_bytes();
        [kind, a, b, c, d, n, m, i, j]
    }
}

#[derive(Default)]
struct Publication {
    bytes: Vec<u8>,
    ends: Vec<u64>, // archive-local index, not sent
}

impl Publication {
    fn push(&mut self, header: [u8; HEADER], payload: &[u8]) {
        self.bytes.extend(header);
        self.bytes.extend_from_slice(payload);
        self.ends.push(self.bytes.len() as u64);
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct Counts {
    crossings: u64,
    covered: u16,
}

fn publish(window: Window, hours: &[Option<i64>]) -> Result<[Publication; 2], &'static str> {
    if usize::from(window.hours) != hours.len() {
        return Err("wrong source length");
    }
    let [mut prefixes, mut raw]: [Publication; 2] = Default::default();
    let mut total = Counts::default();
    prefixes.push(window.header(PREFIX, 0), &[0; 10]);
    for (i, &hour) in hours.iter().enumerate() {
        let slot = i as u16;
        if let Some(value) = hour {
            let value = u32::try_from(value).map_err(|_| "expected u32 crossings or ?")?;
            raw.push(window.header(RAW, slot), &value.to_le_bytes());
            total.crossings += u64::from(value);
            total.covered += 1;
        } else {
            raw.push(window.header(ABSENT, slot), &[]);
        }
        if (i + 1).is_multiple_of(STRIDE) {
            let mut payload = [0; 10];
            payload[..8].copy_from_slice(&total.crossings.to_le_bytes());
            payload[8..].copy_from_slice(&total.covered.to_le_bytes());
            prefixes.push(window.header(PREFIX, slot + 1), &payload);
        }
    }
    Ok([prefixes, raw])
}

#[derive(Clone, Copy)]
enum Format {
    Prefix,
    Hour,
}

struct Reader<'a> {
    window: Window,
    format: Format,
    bytes: &'a [u8],
    frames: Partition<'a>,
    cache: BTreeMap<u16, Counts>,
    fetched: usize,
    calls: usize,
}

impl<'a> Reader<'a> {
    fn new(window: Window, format: Format, publication: &'a Publication) -> Self {
        Self {
            window,
            format,
            bytes: &publication.bytes,
            frames: Partition::from_ends(&publication.ends).unwrap(),
            cache: BTreeMap::new(),
            fetched: 0,
            calls: 0,
        }
    }

    fn read(&mut self, slot: u16) -> Option<Counts> {
        if let Some(&hit) = self.cache.get(&slot) {
            return Some(hit);
        }
        let i = match self.format {
            Format::Prefix => usize::from(slot) / STRIDE,
            Format::Hour => usize::from(slot),
        };
        self.calls += 1;
        let range = self.frames.range(i)?;
        let frame = self.bytes.get(range.start as usize..range.end as usize)?;
        self.fetched += frame.len();
        let (header, body) = frame.split_at_checked(HEADER)?;
        if header != self.window.header(header[0], slot) {
            return None;
        }
        let counts = match (self.format, header[0]) {
            (Format::Prefix, PREFIX) => {
                let (sum, n) = body.split_at_checked(8)?;
                let covered = u16::from_le_bytes(n.try_into().ok()?);
                if covered > slot {
                    return None;
                }
                Counts {
                    crossings: u64::from_le_bytes(sum.try_into().ok()?),
                    covered,
                }
            }
            (Format::Hour, RAW) => Counts {
                crossings: u32::from_le_bytes(body.try_into().ok()?).into(),
                covered: 1,
            },
            (Format::Hour, ABSENT) if body.is_empty() => Counts::default(),
            _ => return None,
        };
        if counts.crossings > u64::from(counts.covered) * u64::from(u32::MAX) {
            return None;
        }
        self.cache.insert(slot, counts);
        Some(counts)
    }

    fn answer(&mut self, span: Range<u16>) -> Option<Counts> {
        if span.is_empty() || span.end > self.window.hours {
            return None;
        }
        match self.format {
            Format::Prefix => {
                if !span.start.is_multiple_of(STRIDE as u16)
                    || !span.end.is_multiple_of(STRIDE as u16)
                {
                    return None;
                }
                let a = self.read(span.start)?;
                let b = self.read(span.end)?;
                let covered = b.covered.checked_sub(a.covered)?;
                let crossings = b.crossings.checked_sub(a.crossings)?;
                (covered <= span.end - span.start
                    && crossings <= u64::from(covered) * u64::from(u32::MAX))
                .then_some(Counts { crossings, covered })
            }
            Format::Hour => {
                let mut total = Counts::default();
                for slot in span {
                    let hour = self.read(slot)?;
                    total.crossings += hour.crossings;
                    total.covered += hour.covered;
                }
                Some(total)
            }
        }
    }
}

fn score(
    window: Window,
    hours: &[Option<i64>],
    reports: &[Publication; 2],
    workload: &str,
    requests: &[Range<u16>],
) {
    for (name, format, publication) in [
        ("prefix", Format::Prefix, &reports[0]),
        ("raw", Format::Hour, &reports[1]),
    ] {
        let mut reader = Reader::new(window, format, publication);
        let (mut answered, mut exact) = (0, 0);
        for span in requests {
            print!(
                "{workload} {name} local hours [{},{}) ",
                span.start, span.end
            );
            let Some(reply) = reader.answer(span.clone()) else {
                println!("unavailable");
                continue;
            };
            let slice = &hours[usize::from(span.start)..usize::from(span.end)];
            let measured = slice.iter().flatten();
            assert_eq!(usize::from(reply.covered), measured.clone().count());
            assert_eq!(reply.crossings, measured.sum::<i64>() as u64);
            answered += 1;
            let missing = span.end - span.start - reply.covered;
            if missing == 0 {
                exact += 1;
                println!("exact crossings={}", reply.crossings);
            } else {
                println!(
                    "measured crossings={} missing hours={missing}",
                    reply.crossings
                );
            }
        }
        println!(
            "{workload} {name} answered={answered}/{} exact={exact} published={}B fetched={}B calls={}",
            requests.len(),
            publication.bytes.len(),
            reader.fetched,
            reader.calls
        );
    }
}

pub(super) fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    let (epoch, hours) = match args {
        [mode] if mode == "revise" => {
            revisions::run();
            return Ok(());
        }
        [] => (
            0,
            (0..DAY)
                .map(|i| match i {
                    6 | 7 => Some(0),
                    9 => None,
                    _ => Some(i as i64),
                })
                .collect(),
        ),
        [epoch, path] => (epoch.parse()?, super::read_counts(path)?),
        _ => return Err("usage: session --crossings [revise | EPOCH FILE]".into()),
    };
    if hours.len() < DAY {
        return Err("need at least one day of hourly slots".into());
    }
    let window = Window {
        epoch,
        hours: hours.len().try_into()?,
    };
    let reports = publish(window, &hours)?;
    println!(
        "epoch={epoch} local hours={} prefix stride={STRIDE}",
        hours.len()
    );
    score(
        window,
        &hours,
        &reports,
        "overlap",
        &[4..12, 6..14, 4..12, 4..14, 7..11],
    );
    score(
        window,
        &hours,
        &reports,
        "cold",
        std::slice::from_ref(&(6..8)),
    );
    Ok(())
}

#[test]
fn crossings_use_coverage_not_a_zero_default() {
    let hours = [Some(0), Some(0), None, Some(0), Some(8), Some(5)];
    let window = Window {
        epoch: 42,
        hours: 6,
    };
    let [prefixes, raw] = publish(window, &hours).unwrap();
    let mut p = Reader::new(window, Format::Prefix, &prefixes);
    let mut r = Reader::new(window, Format::Hour, &raw);
    for (span, crossings, covered) in [
        (0..2, 0, 2),
        (2..4, 0, 1),
        (0..6, 13, 5),
        (2..6, 13, 3),
        (0..6, 13, 5),
    ] {
        let expected = Some(Counts { crossings, covered });
        assert_eq!(p.answer(span.clone()), expected);
        assert_eq!(r.answer(span), expected);
    }
    assert_eq!((p.calls, p.fetched), (4, 76));
    assert_eq!((r.calls, r.fetched), (6, 74));
    assert_eq!(p.answer(1..3), None);
    assert_eq!(
        r.answer(1..3),
        Some(Counts {
            crossings: 0,
            covered: 1
        })
    );
    for span in [2..2, Range { start: 4, end: 2 }, 2..8] {
        assert_eq!(p.answer(span.clone()), None);
        assert_eq!(r.answer(span), None);
    }
    assert!(
        publish(
            Window {
                epoch: 42,
                hours: 1
            },
            &[Some(-1)]
        )
        .is_err()
    );
}

#[test]
fn crossings_require_both_sealed_endpoints() {
    let window = Window { epoch: 1, hours: 4 };
    let hours = [Some(1); 4];
    let [mut prefixes, _] = publish(window, &hours).unwrap();
    let answer = |reports: &Publication| Reader::new(window, Format::Prefix, reports).answer(0..4);
    let offset = prefixes.ends[1] as usize;
    for foreign in [Window { epoch: 2, ..window }, Window { hours: 6, ..window }] {
        prefixes.bytes[offset..offset + HEADER].copy_from_slice(&foreign.header(PREFIX, 4));
        assert_eq!(answer(&prefixes), None);
    }
    prefixes.bytes[offset..offset + HEADER].copy_from_slice(&window.header(PREFIX, 4));
    assert_eq!(
        answer(&prefixes),
        Some(Counts {
            crossings: 4,
            covered: 4
        })
    );
    prefixes.bytes.pop();
    assert_eq!(answer(&prefixes), None);
    prefixes.ends.pop();
    assert_eq!(answer(&prefixes), None);
}

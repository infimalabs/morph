//! Exact tile summaries and on-demand pixels; no original raster at the receiver.
use super::{N, W, morton_spread, read_raster};
use morph::partition::Partition;
use std::{
    error::Error,
    ffi::OsString,
    fs::File,
    io::{self, Read, Write},
    path::Path,
};

#[path = "crop_replay.rs"]
mod replay;
#[path = "crop_series.rs"]
mod series;

const SIDE: usize = 8;
const AREA: usize = SIDE * SIDE;
const TILES: usize = N / AREA;
const WHITE: u32 = u8::MAX as u32;
const HEADER: usize = 1 + size_of::<u64>();
const SUMMARY: usize = HEADER + TILES * size_of::<u16>();
const REQUEST: usize = HEADER + 1;
const TILE: usize = REQUEST + AREA;
const USAGE: &str = "usage: refine --crop encode STAMP | tile STAMP INDEX | ask STAMP X Y WIDTH HEIGHT LIMIT DEADLINE RIGHTS SUMMARY [ARRIVAL FILE]... | demo | series [QUERY_TAPE] | series --change [OLD NEW AT QUERY_TAPE]";
const ENDS: [u64; TILES] = {
    let mut ends = [0; TILES];
    let mut tile = 0;
    while tile < TILES {
        ends[tile] = ((tile + 1) * AREA) as u64;
        tile += 1;
    }
    ends
};

type Fallible<T> = Result<T, Box<dyn Error>>;

#[derive(Clone, Copy)]
struct Rect {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
}

impl Rect {
    fn masks(self) -> [u64; TILES] {
        let partition = Partition::from_ends(&ENDS).unwrap();
        let mut masks = [0; TILES];
        let spread: [_; W] = std::array::from_fn(morton_spread);
        for &row in &spread[self.y..self.y + self.h] {
            for &column in &spread[self.x..self.x + self.w] {
                let (tile, offset) = partition.locate((column | (row << 1)) as u64).unwrap();
                masks[tile] |= 1 << offset;
            }
        }
        masks
    }
}

fn pixels(image: &[u8; N], tile: usize) -> [u8; AREA] {
    let compact = |v| (0..W.ilog2()).fold(0, |bits, k| bits | (((v >> (2 * k)) & 1) << k));
    std::array::from_fn(|offset| {
        let rank = tile * AREA + offset;
        image[compact(rank >> 1) * W + compact(rank)]
    })
}

fn header(kind: u8, stamp: u64, bytes: &mut [u8]) {
    bytes[0] = kind;
    bytes[1..HEADER].copy_from_slice(&stamp.to_le_bytes());
}

fn stamp(buf: &[u8]) -> u64 {
    u64::from_le_bytes(buf[1..HEADER].try_into().unwrap())
}

fn summary(image: &[u8; N], stamp: u64) -> [u8; SUMMARY] {
    let mut frame = [0; SUMMARY];
    header(b'S', stamp, &mut frame);
    for (tile, field) in frame[HEADER..].chunks_exact_mut(2).enumerate() {
        let sum = pixels(image, tile).into_iter().map(u16::from).sum::<u16>();
        field.copy_from_slice(&sum.to_le_bytes());
    }
    frame
}

fn tile_frame(image: &[u8; N], stamp: u64, tile: usize) -> Vec<u8> {
    let mut frame = vec![0; TILE];
    header(b'T', stamp, &mut frame);
    frame[HEADER] = tile as u8;
    frame[REQUEST..].copy_from_slice(&pixels(image, tile));
    frame
}

struct Archive {
    stamp: u64,
    sums: [u16; TILES],
}

impl Archive {
    fn read(bytes: &[u8], expected: u64) -> Fallible<Self> {
        if bytes.len() != SUMMARY || bytes[0] != b'S' || stamp(bytes) != expected {
            return Err("expected a tile summary with the requested stamp".into());
        }
        let sums = std::array::from_fn(|tile| {
            let at = HEADER + 2 * tile;
            u16::from_le_bytes([bytes[at], bytes[at + 1]])
        });
        if sums.iter().any(|&sum| u32::from(sum) > WHITE * AREA as u32) {
            return Err("impossible tile sum".into());
        }
        Ok(Self {
            stamp: expected,
            sums,
        })
    }

    fn piece(&self, tile: usize, mask: u64, payload: Option<&[u8; AREA]>) -> Bounds {
        if let Some(pixels) = payload {
            let sum = project(pixels, mask);
            (sum, sum)
        } else {
            bounds(
                u32::from(self.sums[tile]),
                mask.count_ones(),
                AREA as u32,
                WHITE,
            )
        }
    }
}

type Bounds = (u32, u32);

fn bounds(sum: u32, count: u32, area: u32, max: u32) -> Bounds {
    (
        sum.saturating_sub(max * (area - count)),
        sum.min(max * count),
    )
}

fn extent(pieces: &[Bounds; TILES]) -> Bounds {
    pieces
        .iter()
        .fold((0, 0), |(lo, hi), &(a, b)| (lo + a, hi + b))
}

fn uncertain(pieces: &[Bounds; TILES]) -> u64 {
    pieces
        .iter()
        .enumerate()
        .fold(0, |mask, (i, &(lo, hi))| mask | (u64::from(lo < hi) << i))
}

fn preferred(pieces: &[Bounds; TILES], eligible: u64) -> Option<usize> {
    tiles(eligible).max_by_key(|&i| (pieces[i].1 - pieces[i].0, std::cmp::Reverse(i)))
}

fn verdict((lo, hi): Bounds, threshold: u32) -> Option<bool> {
    if lo >= threshold {
        Some(true)
    } else if hi < threshold {
        Some(false)
    } else {
        None
    }
}

struct Receipt {
    arrival: u64,
    bytes: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Refusal {
    Late,
    BeforeIssue,
    Malformed,
    Stale,
    Address,
    Sum,
}

fn inspect(
    receipt: &Receipt,
    archive: &Archive,
    tile: usize,
    mask: u64,
    issue: u64,
    deadline: u64,
) -> Result<u32, Refusal> {
    if receipt.arrival > deadline {
        return Err(Refusal::Late);
    }
    if receipt.arrival <= issue {
        return Err(Refusal::BeforeIssue);
    }
    let payload = admit(&receipt.bytes, archive, tile)?;
    Ok(project(payload, mask))
}

fn admit<'a>(bytes: &'a [u8], archive: &Archive, tile: usize) -> Result<&'a [u8; AREA], Refusal> {
    if bytes.len() != TILE || bytes[0] != b'T' {
        return Err(Refusal::Malformed);
    }
    if stamp(bytes) != archive.stamp {
        return Err(Refusal::Stale);
    }
    if usize::from(bytes[HEADER]) != tile {
        return Err(Refusal::Address);
    }
    let payload: &[u8; AREA] = bytes[REQUEST..].try_into().unwrap();
    if payload.iter().copied().map(u16::from).sum::<u16>() != archive.sums[tile] {
        return Err(Refusal::Sum);
    }
    Ok(payload)
}

fn project(payload: &[u8; AREA], mask: u64) -> u32 {
    tiles(mask).map(|i| u32::from(payload[i])).sum()
}

fn tiles(mut mask: u64) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if mask == 0 {
            return None;
        }
        let i = mask.trailing_zeros() as usize;
        mask &= mask - 1;
        Some(i)
    })
}

#[derive(Clone, Copy)]
struct Query {
    rect: Rect,
    threshold: u32,
    deadline: u64,
    rights: u64,
}

struct Report {
    range: Bounds,
    answer: Option<bool>,
    requests: usize,
    received: usize,
}

fn ask(
    archive: &Archive,
    query: &Query,
    mut request: impl FnMut(usize, u64) -> Fallible<Option<Receipt>>,
    mut observe: impl FnMut(usize, u64, &Result<u32, Refusal>),
) -> Fallible<Report> {
    let masks = query.rect.masks();
    let pieces = std::array::from_fn(|i| archive.piece(i, masks[i], None));
    let mut range = extent(&pieces);
    let mut now = 0;
    let mut rights = query.rights & uncertain(&pieces);
    let (mut requests, mut received) = (0, 0);
    let answer = loop {
        if let Some(answer) = verdict(range, query.threshold) {
            break Some(answer);
        }
        if now >= query.deadline {
            break None;
        }
        let Some(tile) = preferred(&pieces, rights) else {
            break None;
        };
        rights &= !(1 << tile);
        requests += 1;
        let Some(receipt) = request(tile, now)? else {
            break None;
        };
        received += receipt.bytes.len();
        let outcome = inspect(&receipt, archive, tile, masks[tile], now, query.deadline);
        observe(tile, receipt.arrival, &outcome);
        if let Ok(sum) = outcome {
            range.0 += sum - pieces[tile].0;
            range.1 -= pieces[tile].1 - sum;
        }
        now = now.max(receipt.arrival);
    };
    Ok(Report {
        range,
        answer,
        requests,
        received,
    })
}

fn read_frame(path: &Path, max: usize) -> io::Result<Vec<u8>> {
    let mut frame = Vec::with_capacity(max + 1);
    File::open(path)?
        .take((max + 1) as u64)
        .read_to_end(&mut frame)?;
    Ok(frame)
}

fn number(text: OsString) -> Fallible<u64> {
    Ok(text.to_str().ok_or(USAGE)?.parse()?)
}

fn parse_query(args: &mut impl Iterator<Item = OsString>) -> Fallible<Query> {
    let mut next = || args.next().ok_or(USAGE);
    let x = number(next()?)?;
    let y = number(next()?)?;
    let w = number(next()?)?;
    let h = number(next()?)?;
    if x > W as u64 || y > W as u64 || w > W as u64 - x || h > W as u64 - y {
        return Err("crop must fit within the raster".into());
    }
    let rect = Rect {
        x: x as usize,
        y: y as usize,
        w: w as usize,
        h: h as usize,
    };
    let threshold = u32::try_from(number(next()?)?)?;
    let deadline = number(next()?)?;
    let rights = match next()?.to_str().ok_or(USAGE)? {
        "all" => u64::MAX,
        "-" => 0,
        mask => u64::from_str_radix(mask, 16)?,
    };
    Ok(Query {
        rect,
        threshold,
        deadline,
        rights,
    })
}

fn run_ask(stamp: u64, mut args: impl Iterator<Item = OsString>) -> Fallible<()> {
    let query = parse_query(&mut args)?;
    let bytes = read_frame(Path::new(&args.next().ok_or(USAGE)?), SUMMARY)?;
    let archive = Archive::read(&bytes, stamp)?;
    let report = ask(
        &archive,
        &query,
        |tile, issue| {
            println!("request stamp={stamp} tile={tile} at={issue}");
            let Some(arrival) = args.next() else {
                return Ok(None);
            };
            let path = args.next().ok_or(USAGE)?;
            Ok(Some(Receipt {
                arrival: number(arrival)?,
                bytes: read_frame(Path::new(&path), TILE)?,
            }))
        },
        |tile, at, outcome| println!("reply tile={tile} arrival={at} {outcome:?}"),
    )?;
    if args.next().is_some() {
        return Err("unsolicited reply: no matching request".into());
    }
    println!(
        "bounds={}..={} verdict={:?} requests={} bytes={}",
        report.range.0,
        report.range.1,
        report.answer,
        report.requests,
        SUMMARY + REQUEST * report.requests + report.received
    );
    Ok(())
}

pub(super) fn run(mut args: impl Iterator<Item = OsString>) -> Fallible<()> {
    let mode = args.next().ok_or(USAGE)?;
    if mode == "demo" {
        if args.next().is_some() {
            return Err(USAGE.into());
        }
        return replay::demo();
    }
    if mode == "series" {
        return series::run(args);
    }
    let stamp = number(args.next().ok_or(USAGE)?)?;
    match mode.to_str() {
        Some("encode") if args.next().is_none() => io::stdout()
            .lock()
            .write_all(&summary(&read_raster()?, stamp))?,
        Some("tile") => {
            let tile = number(args.next().ok_or(USAGE)?)?;
            if tile >= TILES as u64 || args.next().is_some() {
                return Err(USAGE.into());
            }
            io::stdout()
                .lock()
                .write_all(&tile_frame(&read_raster()?, stamp, tile as usize))?;
        }
        Some("ask") => return run_ask(stamp, args),
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

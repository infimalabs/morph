//! Inspect at the sender, then route a newly disclosed half at the receiver.
use super::{Support, arc_mask, update};
use crate::inspection_half::{balanced_gap, bisect, physical, recheck};

const N: u32 = 128;
const M: u32 = N / 2;
const SENTINEL: u16 = N as u16;
const PREFIX: usize = 9;
const LOCATE: usize = 11;
const HEADER: usize = 4;
const BATCH: usize = 8;
type Stamp = [u8; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    Chute,
    Rank,
    Journal,
}

impl Format {
    fn width(self) -> usize {
        match self {
            Self::Chute => 8,
            Self::Rank => 7,
            Self::Journal => PREFIX,
        }
    }
}

fn answer(state: Support, gap: u32, yes: bool) -> Support {
    let half = arc_mask(N, gap, M);
    update(state, if yes { half } else { !half })
}

fn inspect(mut read: impl FnMut(u32) -> bool) -> Support {
    let mut state = (u128::MAX, u128::MAX);
    let mut scan = |gap| {
        let yes = read(gap);
        state = answer(state, gap, yes);
        yes
    };
    let rank = bisect(N, &mut scan);
    recheck(M, rank, &mut scan);
    state
}

fn locate(mut read: impl FnMut(u32) -> bool) -> Support {
    let mut state = (u128::MAX, u128::MAX);
    for left in (1..=LOCATE as u32).rev() {
        let weight = |(live, clean): Support, r| live.count_ones() + r * clean.count_ones();
        let gap = if state.0.is_power_of_two() {
            0 // Pay for the full advertised tape, including padding.
        } else {
            balanced_gap(M, weight(state, left), |g| {
                weight(answer(state, g, true), left - 1)
            })
        };
        state = answer(state, gap, read(gap));
    }
    state
}

fn label((live, clean): Support) -> Option<u16> {
    match live.count_ones() {
        0 => None,
        1 => Some(live.trailing_zeros() as u16),
        _ if clean == 0 => Some(SENTINEL),
        _ => unreachable!("a clean candidate survives both border checks alone"),
    }
}

fn frame(stamp: Stamp, format: Format, codes: &[u16]) -> Vec<u8> {
    let width = format.width();
    let body = codes.iter().enumerate().fold(0_u128, |bits, (i, &code)| {
        bits | (u128::from(code) << (i * width))
    });
    let mut frame = Vec::with_capacity(HEADER + (codes.len() * width).div_ceil(8));
    frame.extend([stamp[0], stamp[1], format as u8, codes.len() as u8]);
    frame.extend_from_slice(&body.to_le_bytes()[..(codes.len() * width).div_ceil(8)]);
    frame
}

fn open(stamp: Stamp, format: Format, count: usize, frame: &[u8]) -> Result<u128, &'static str> {
    let bits = count * format.width();
    if frame.len() != HEADER + bits.div_ceil(8)
        || frame[..HEADER] != [stamp[0], stamp[1], format as u8, count as u8]
    {
        return Err("wrong stamp, format or frame size");
    }
    let mut body = [0; 16];
    body[..frame.len() - HEADER].copy_from_slice(&frame[HEADER..]);
    let body = u128::from_le_bytes(body);
    if body >> bits != 0
        || (format == Format::Chute && frame[HEADER..].iter().any(|&c| u16::from(c) > SENTINEL))
    {
        return Err("malformed handoff code");
    }
    Ok(body)
}

fn route(
    stamp: Stamp,
    format: Format,
    frame: &[u8],
    goal: u32,
    final_scan: impl FnOnce(u32) -> Option<bool>,
) -> Result<Option<bool>, &'static str> {
    let code = open(stamp, format, 1, frame)? as u16;
    match format {
        Format::Rank => Ok(Some(physical(M, goal, code.into()))),
        Format::Chute if code != SENTINEL => Ok(Some(physical(M, goal, code.into()))),
        Format::Chute => Ok(final_scan(goal)),
        Format::Journal => {
            let mut i = 0;
            let state = inspect(|_| {
                let yes = code & (1 << i) != 0;
                i += 1;
                yes
            });
            let (live, _) = state;
            if live == 0 {
                return Err("inconsistent transcript");
            }
            let inside = live & arc_mask(N, goal, M);
            if inside == 0 || inside == live {
                Ok(Some(inside != 0))
            } else {
                debug_assert_eq!(label(state), Some(SENTINEL));
                Ok(final_scan(goal))
            }
        }
    }
}

fn sample(stamp: Stamp, bits: &str, goal: &str, end: &str) -> Result<(), &'static str> {
    if !matches!(bits.len(), PREFIX | LOCATE) || !bits.bytes().all(|b| matches!(b, b'0' | b'1')) {
        return Err("supply exactly 9 or 11 binary scan replies");
    }
    let mut log = Vec::with_capacity(bits.len());
    let mut read = |gap| {
        let yes = bits.as_bytes()[log.len()] == b'1';
        log.push((gap, yes));
        yes
    };
    let (format, code) = if bits.len() == PREFIX {
        (Format::Chute, label(inspect(read)))
    } else {
        let (live, _) = locate(&mut read);
        (
            Format::Rank,
            live.is_power_of_two().then(|| live.trailing_zeros() as u16),
        )
    };
    println!("paid prefix: {log:?}");
    let Some(code) = code else {
        println!("inconsistent prefix: no handoff");
        return Ok(());
    };
    let bytes = frame(stamp, format, &[code]);
    let goal = goal
        .parse()
        .ok()
        .filter(|&g| g < N)
        .ok_or("goal must be a gap from 0 to 127")?;
    let reply = match end {
        "0" => Some(false),
        "1" => Some(true),
        "-" => None,
        _ => return Err("final reply must be 0, 1 or - (no slot)"),
    };
    show(stamp, format, &bytes, goal, reply)?;
    if format == Format::Chute {
        let journal = bits
            .bytes()
            .enumerate()
            .fold(0, |j, (i, b)| j | (u16::from(b == b'1') << i));
        show(
            stamp,
            Format::Journal,
            &frame(stamp, Format::Journal, &[journal]),
            goal,
            reply,
        )?;
        println!("no record: hold (one fresh reply cannot correct one possible lie)");
    }
    Ok(())
}

fn show(
    stamp: Stamp,
    format: Format,
    bytes: &[u8],
    goal: u32,
    reply: Option<bool>,
) -> Result<(), &'static str> {
    let mut requested = false;
    let result = route(stamp, format, bytes, goal, |_| {
        requested = true;
        reply
    })?;
    let chute = match result {
        Some(true) => "inside",
        Some(false) => "outside",
        None => "hold",
    };
    println!(
        "{format:?}: frame={bytes:?}; final-request={requested} scans={}; chute={chute}",
        usize::from(requested && reply.is_some())
    );
    Ok(())
}

fn prices() {
    let stamp = [7, 3];
    let quick = frame(stamp, Format::Chute, &[SENTINEL; BATCH]);
    let rank = frame(stamp, Format::Rank, &[0; BATCH]);
    let calls = [BATCH * (PREFIX + 1), BATCH * LOCATE];
    let wire = [quick.len(), rank.len()];
    println!(
        "eight packed: {wire:?} wire bytes (4 context bytes each), worst-case scans {calls:?}"
    );
    for byte_fee in [1, 10] {
        println!(
            "one per scan, {byte_fee} per byte: {:?}",
            std::array::from_fn::<_, 2, _>(|i| calls[i] + byte_fee * wire[i])
        );
    }
}

pub(super) fn cli(args: &[String]) -> Result<(), &'static str> {
    match args {
        [] => {
            prices();
            Ok(())
        }
        [epoch, window, bits, goal, end] => {
            let stamp = [epoch, window].map(|v| v.parse().map_err(|_| "expected byte stamps"));
            let [epoch, window] = stamp;
            sample([epoch?, window?], bits, goal, end)
        }
        _ => Err("expected late-half [EPOCH WINDOW REPLIES GOAL FINAL]"),
    }
}

#[cfg(test)]
#[path = "carousel_handoff_tests.rs"]
mod tests;

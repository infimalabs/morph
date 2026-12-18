//! Service begins when both finite inputs are sealed. Only a complete
//! acknowledged window can answer the question; later drain is not timely.
use super::{Receiver, Sender};
use std::error::Error;
use std::io::Write;

#[path = "../plastic_selector/packets.rs"]
mod packets;

type Result<T, E = Box<dyn Error>> = std::result::Result<T, E>;
type Pair = (i16, i16);
const EPOCH: u32 = 7;
const START: u64 = 40;
const BLOCK: usize = 16;
const CHUNK: usize = 16;
const DEADLINE: usize = 4;

#[derive(Clone, Copy, Debug)]
enum Format {
    Raw,
    Summary,
}

#[derive(Clone, Copy)]
struct Window {
    format: Format,
    count: u32,
}

impl Window {
    fn len(self) -> usize {
        let frames = (self.count as usize).div_ceil(BLOCK);
        match self.format {
            Format::Raw => frames * packets::HEADER as usize + self.count as usize * 4,
            Format::Summary => frames * packets::FRAME as usize,
        }
    }

    fn score(self, bytes: &[u8]) -> Result<i64> {
        if bytes.len() != self.len() {
            return Err("incomplete or repeated window".into());
        }
        match self.format {
            Format::Summary => Ok(packets::receive(bytes, EPOCH, START, self.count)?.0.score()),
            Format::Raw => {
                let mut ring = packets::Ring::default();
                for (serial, frame) in bytes
                    .chunks(packets::HEADER as usize + 4 * BLOCK)
                    .enumerate()
                {
                    let (header, body) = frame.split_at(packets::HEADER as usize);
                    if header != stamp(serial, body.len() / 4) {
                        return Err("wrong raw frame".into());
                    }
                    for pair in body.chunks_exact(4) {
                        ring.push(
                            i16::from_le_bytes([pair[0], pair[1]]),
                            i16::from_le_bytes([pair[2], pair[3]]),
                        );
                    }
                }
                Ok(ring.finish().score())
            }
        }
    }
}

fn stamp(serial: usize, n: usize) -> [u8; packets::HEADER as usize] {
    let mut bytes = [0; packets::HEADER as usize];
    bytes[..4].copy_from_slice(&EPOCH.to_le_bytes());
    bytes[4..8].copy_from_slice(&(serial as u32).to_le_bytes());
    bytes[8..16].copy_from_slice(&(START + (serial * BLOCK) as u64).to_le_bytes());
    bytes[16..].copy_from_slice(&(n as u32).to_le_bytes());
    bytes
}

fn produce(rows: &[Pair], format: Format) -> Result<(Window, Vec<u8>)> {
    let window = Window {
        format,
        count: rows.len().try_into()?,
    };
    if rows.is_empty() || window.len() > usize::from(u16::MAX) {
        return Err("window outside link limits".into());
    }
    let mut wire = Vec::with_capacity(window.len());
    match format {
        Format::Summary => {
            let mut input = Vec::new();
            for (i, (a, b)) in rows.iter().enumerate() {
                writeln!(input, "{EPOCH} {} {a} {b}", START + i as u64)?;
            }
            packets::send(input.as_slice(), &mut wire, BLOCK as u32)?;
        }
        Format::Raw => {
            for (i, block) in rows.chunks(BLOCK).enumerate() {
                wire.extend(stamp(i, block.len()));
                for &(a, b) in block {
                    wire.extend(a.to_le_bytes());
                    wire.extend(b.to_le_bytes());
                }
            }
        }
    }
    Ok((window, wire))
}

struct Delivery {
    tick: usize,
    score: i64,
    spent: [usize; 2],
    backlog: [usize; 2],
    after_deadline: usize,
    drain: usize,
}

impl Delivery {
    fn current(&self, deadline: usize) -> Option<bool> {
        (self.tick <= deadline).then_some(self.score > 0)
    }
}

// Refill at the start of each tick. A reservation is not transmission:
// unused allowance remains spendable. The receipt path is trusted and free.
fn deliver(
    window: Window,
    payload: &[u8],
    bulk: &[u8],
    rate: usize,
    deadline: usize,
) -> Result<Delivery> {
    let mut tx = Sender::new([payload, bulk], CHUNK, 0, true)?;
    let mut rx = Receiver::default();
    let mut wire = Vec::with_capacity(tx.bound);
    let mut spent = [0; 2];
    let mut tick = 0;
    let mut after_deadline = 0;
    let mut backlog = [payload.len(), bulk.len()];
    let mut arrival = None;
    while tx.confirmed != [payload.len(), bulk.len()] {
        while tx.remaining < tx.bound {
            tx.remaining += rate;
            tick += 1;
        }
        wire.clear();
        let id = tx.send(&mut wire)?.ok_or("missing transfer")?;
        spent[id] += wire.len();
        let receipt = rx.receive(&mut wire.as_slice())?;
        if !tx.confirm(receipt) {
            return Err("missing acknowledgment".into());
        }
        if tick <= deadline {
            backlog[id] = tx.input[id].len() - receipt.through;
        } else {
            after_deadline += wire.len();
        }
        if receipt.id == 0 && receipt.through == window.len() {
            arrival = Some((tick, window.score(&rx.0[0])?));
        }
    }
    let (tick_ready, score) = arrival.ok_or("window never closed")?;
    assert_eq!(rx.0[1], bulk);
    assert_eq!(spent.iter().sum::<usize>() + tx.remaining, tick * rate);
    Ok(Delivery {
        tick: tick_ready,
        score,
        spent,
        backlog,
        after_deadline,
        drain: tick,
    })
}

fn referee(rows: &[Pair]) -> i64 {
    let lag: i64 = rows
        .windows(4)
        .map(|w| -i64::from(w[0].0) * i64::from(w[3].1))
        .sum();
    lag + rows
        .windows(2)
        .filter(|w| i32::from(w[0].0) * i32::from(w[1].0) < 0)
        .count() as i64
}

fn generated() -> (Vec<Pair>, Vec<u8>) {
    let mut rows = vec![(0, 0); 2 * BLOCK];
    rows[BLOCK - 1].0 = 2;
    rows[BLOCK + 2].1 = -3;
    let mut file: Vec<u8> = (0..64).collect();
    file[..3].copy_from_slice(&[0xff, super::END, super::ESC]);
    (rows, file)
}

fn inputs(args: &[String]) -> Result<(Vec<Pair>, Vec<u8>)> {
    match args {
        [] => Ok(generated()),
        [text, file] => {
            let mut rows = Vec::new();
            for line in std::fs::read_to_string(text)?.lines() {
                let mut fields = line.split_whitespace();
                let a = packets::number(fields.next())?;
                let b = packets::number(fields.next())?;
                if fields.next().is_some() {
                    return Err("expected a b".into());
                }
                rows.push((a, b));
            }
            Ok((rows, std::fs::read(file)?))
        }
        _ => Err("expected alarm [PAIRS FILE]".into()),
    }
}

pub(crate) fn run(args: &[String]) -> Result<()> {
    let (rows, bulk) = inputs(args)?;
    let truth = referee(&rows);
    println!("epoch={EPOCH} first={START} rows={rows:?} deadline={DEADLINE} threshold=0");
    for kind in [Format::Raw, Format::Summary] {
        let (window, payload) = produce(&rows, kind)?;
        for rate in [64, 512] {
            let d = deliver(window, &payload, &bulk, rate, DEADLINE)?;
            assert_eq!(d.score, truth);
            println!(
                "{kind:?} rate={rate} payload={} wire={:?} ready={} score={} current={:?} outstanding={:?} drain={} extra_wire={} bulk_verified={}",
                payload.len(),
                d.spent,
                d.tick,
                d.score,
                d.current(DEADLINE),
                d.backlog,
                d.drain,
                d.after_deadline,
                bulk.len()
            );
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "alarm_tests.rs"]
mod tests;

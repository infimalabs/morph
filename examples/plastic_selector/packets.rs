//! One requested window, split into independently scored blocks.
use std::io::{self, BufRead, Read, Write};

const LAG: usize = 3;
const HEADER: u64 = 4 + 4 + 8 + 4; // epoch, serial, tick, samples
const LOCAL: u64 = HEADER + 8 + 8 + 4; // energy, lag, reversals
const FRAME: u64 = LOCAL + 1 + 4 * LAG as u64;
const PEAK_PRODUCT: u64 = 1 << 30; // signed 16-bit counts

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
struct Block {
    n: u32,
    energy: u64,
    lag: i64,
    flips: u32,
    first_sign: i8,
    head: [i16; LAG], // first b values, padded on the right
    tail: [i16; LAG], // last a values, padded on the left
}

impl Block {
    fn then(self, right: Self) -> Option<Self> {
        if self.n == 0 {
            return Some(right);
        }
        if right.n == 0 {
            return Some(self);
        }
        let mut out = self;
        out.n = self.n.checked_add(right.n)?;
        out.energy += right.energy;
        out.lag += right.lag;
        for (a, b) in self.tail.into_iter().zip(right.head) {
            out.lag -= i64::from(a) * i64::from(b);
        }
        let last = self.tail[LAG - 1].signum() as i8;
        out.flips += right.flips + u32::from(last * right.first_sign < 0);
        let used = (self.n as usize).min(LAG);
        out.head[used..].copy_from_slice(&right.head[..LAG - used]);
        let take = (right.n as usize).min(LAG);
        out.tail.copy_within(take.., 0);
        out.tail[LAG - take..].copy_from_slice(&right.tail[LAG - take..]);
        Some(out)
    }

    fn score(self) -> i64 {
        self.lag + i64::from(self.flips)
    }

    fn write(self, out: &mut impl Write, epoch: u32, serial: u32, tick: u64) -> io::Result<()> {
        out.write_all(&epoch.to_le_bytes())?;
        out.write_all(&serial.to_le_bytes())?;
        out.write_all(&tick.to_le_bytes())?;
        out.write_all(&self.n.to_le_bytes())?;
        out.write_all(&self.energy.to_le_bytes())?;
        out.write_all(&self.lag.to_le_bytes())?;
        out.write_all(&self.flips.to_le_bytes())?;
        out.write_all(&self.first_sign.to_le_bytes())?;
        for count in self.head.into_iter().chain(self.tail) {
            out.write_all(&count.to_le_bytes())?;
        }
        Ok(())
    }

    fn read(input: &mut impl Read) -> io::Result<Self> {
        let mut block = Self {
            n: u32::from_le_bytes(field(input)?),
            energy: u64::from_le_bytes(field(input)?),
            lag: i64::from_le_bytes(field(input)?),
            flips: u32::from_le_bytes(field(input)?),
            first_sign: i8::from_le_bytes(field(input)?),
            ..Self::default()
        };
        for count in block.head.iter_mut().chain(&mut block.tail) {
            *count = i16::from_le_bytes(field(input)?);
        }
        // These bounds also hold under concatenation. At u32::MAX samples
        // energy fits u64 and even lag plus all reversals fits i64.
        let n = u64::from(block.n);
        let used = (block.n as usize).min(LAG);
        if block.flips >= block.n
            || block.first_sign.unsigned_abs() > 1
            || block.energy > n * 2 * PEAK_PRODUCT
            || block.lag.unsigned_abs() > n.saturating_sub(LAG as u64) * PEAK_PRODUCT
            || block.head[used..]
                .iter()
                .chain(&block.tail[..LAG - used])
                .any(|&x| x != 0)
        {
            return Err(invalid());
        }
        Ok(block)
    }
}

// Raw control: a three-count ring, reset only at the requested window start.
// A sender resets one per packet and exports its final state in time order.
#[derive(Default)]
struct Ring(Block);

impl Ring {
    fn push(&mut self, a: i16, b: i16) {
        let s = &mut self.0;
        let i = s.n as usize;
        let slot = i % LAG;
        if i == 0 {
            s.first_sign = a.signum() as i8;
        } else {
            s.flips += u32::from(s.tail[(i - 1) % LAG].signum() * a.signum() < 0);
        }
        if i < LAG {
            s.head[i] = b;
        } else {
            s.lag -= i64::from(s.tail[slot]) * i64::from(b);
        }
        s.energy += u64::from(a.unsigned_abs()).pow(2) + u64::from(b.unsigned_abs()).pow(2);
        s.tail[slot] = a;
        s.n += 1;
    }

    fn finish(mut self) -> Block {
        self.0.tail.rotate_left(self.0.n as usize % LAG);
        self.0
    }
}

fn field<const N: usize>(input: &mut impl Read) -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    input.read_exact(&mut bytes)?;
    Ok(bytes)
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid or incomplete window")
}

fn number<T: std::str::FromStr>(text: Option<&str>) -> io::Result<T> {
    text.and_then(|s| s.parse().ok()).ok_or_else(invalid)
}

fn send(input: impl BufRead, mut out: impl Write, size: u32) -> io::Result<()> {
    if size == 0 {
        return Err(invalid());
    }
    let mut expected = None;
    let mut ring = Ring::default();
    let mut serial = 0u32;
    for line in input.lines() {
        let line = line?;
        let mut words = line.split_whitespace();
        let epoch: u32 = number(words.next())?;
        let tick: u64 = number(words.next())?;
        let a = number(words.next())?;
        let b = number(words.next())?;
        if words.next().is_some() || expected.is_some_and(|stamp| stamp != (epoch, tick)) {
            return Err(invalid());
        }
        let next = tick.checked_add(1).ok_or_else(invalid)?;
        expected = Some((epoch, next));
        ring.push(a, b);
        if ring.0.n == size {
            ring.finish()
                .write(&mut out, epoch, serial, next - u64::from(size))?;
            serial = serial.checked_add(1).ok_or_else(invalid)?;
            ring = Ring::default();
        }
    }
    let (epoch, next) = expected.ok_or_else(invalid)?;
    if ring.0.n != 0 {
        let last = ring.finish();
        last.write(&mut out, epoch, serial, next - u64::from(last.n))?;
    }
    out.flush()
}

fn receive(
    mut input: impl BufRead,
    epoch: u32,
    mut tick: u64,
    count: u32,
) -> io::Result<(Block, u64)> {
    let mut total = Block::default();
    let mut frames = 0;
    while !input.fill_buf()?.is_empty() {
        if u32::from_le_bytes(field(&mut input)?) != epoch
            || u32::from_le_bytes(field(&mut input)?) != frames
            || u64::from_le_bytes(field(&mut input)?) != tick
        {
            return Err(invalid());
        }
        let next = Block::read(&mut input)?;
        tick = tick.checked_add(u64::from(next.n)).ok_or_else(invalid)?;
        total = total.then(next).ok_or_else(invalid)?;
        if total.n > count {
            return Err(invalid());
        }
        frames += 1;
    }
    if total.n != count || count == 0 {
        return Err(invalid());
    }
    Ok((total, u64::from(frames)))
}

pub(super) fn run(args: &[String]) -> io::Result<()> {
    let input = io::stdin().lock();
    match args {
        [mode, size] if mode == "send" => send(
            input,
            io::BufWriter::new(io::stdout().lock()),
            number(Some(size))?,
        ),
        [mode, epoch, tick, count, limit] if mode == "read" => {
            let threshold: i64 = number(Some(limit))?;
            let (block, frames) = receive(
                input,
                number(Some(epoch))?,
                number(Some(tick))?,
                number(Some(count))?,
            )?;
            println!(
                "energy={} lag={} reversals={} score={} alarm={}",
                block.energy,
                block.lag,
                block.flips,
                block.score(),
                block.score() > threshold
            );
            println!(
                "frames={frames} bytes={} local_only={} raw={}",
                frames * FRAME,
                frames * LOCAL,
                frames * HEADER + 4 * u64::from(block.n)
            );
            Ok(())
        }
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "--packets send SIZE | --packets read EPOCH FIRST COUNT THRESHOLD",
        )),
    }
}

#[cfg(test)]
#[path = "packet_tests.rs"]
mod tests;

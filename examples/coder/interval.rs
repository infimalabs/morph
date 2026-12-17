use super::model::{Model, Predictor};
use std::{io, ops::Range};

pub(super) const UNIT: u64 = 1 << 32;
const HALF: u64 = UNIT / 2;
const QUARTER: u64 = HALF / 2;
pub(super) const HEADER: usize = 5;

struct Window {
    lo: u64,
    hi: u64,
}
impl Window {
    fn full() -> Self {
        Self { lo: 0, hi: UNIT }
    }
    fn width(&self) -> u64 {
        self.hi - self.lo
    }
    fn enter(&mut self, cell: Range<u64>, byte: u8) -> Result<(), String> {
        if cell.is_empty() {
            return Err(format!("byte 0x{byte:02x} has zero issued width"));
        }
        self.hi = self.lo + cell.end;
        self.lo += cell.start;
        Ok(())
    }
    // Remove a common leading bit, or defer the bit when the interval straddles the middle.
    fn double(&mut self) -> Option<u64> {
        let offset = if self.hi <= HALF {
            0
        } else if self.lo >= HALF {
            HALF
        } else if self.lo >= QUARTER && self.hi <= HALF + QUARTER {
            QUARTER
        } else {
            return None;
        };
        self.lo = 2 * (self.lo - offset);
        self.hi = 2 * (self.hi - offset);
        Some(offset)
    }
}

struct Bits {
    frame: Vec<u8>,
    n: u64,
}
impl Bits {
    fn push(&mut self, bit: bool) {
        if self.n.is_multiple_of(8) {
            self.frame.push(0);
        }
        if bit {
            *self.frame.last_mut().unwrap() |= 0x80 >> (self.n % 8);
        }
        self.n += 1;
    }
    fn resolve(&mut self, bit: bool, pending: u64) {
        self.push(bit);
        for _ in 0..pending {
            self.push(!bit);
        }
    }
}

pub(super) struct Encoded {
    pub frame: Vec<u8>,
    pub bits: u64,
    pub issued: f64,
    pub real: f64,
    pub width: u64,
    pub work: Work,
}

#[derive(Default)]
pub(super) struct Work {
    pub state_bytes: usize,
    pub choices: [usize; 3],
    pub switches: usize,
}

pub(super) fn encode<const MEASURE: bool>(data: &[u8], kind: Model) -> Result<Encoded, String> {
    let len = u32::try_from(data.len()).map_err(|_| "frame length exceeds u32")?;
    let mut out = Bits {
        frame: Vec::with_capacity(HEADER + data.len()),
        n: 0,
    };
    out.frame.push(kind.id());
    out.frame.extend(len.to_le_bytes());
    let mut model = Predictor::new(kind);
    let mut win = Window::full();
    let (mut issued, mut real) = (0., 0.);
    let (mut deferred, mut shifts) = (0, 0);
    let mut work = Work::default();
    if MEASURE {
        work.state_bytes = model.state_bytes();
    }
    let mut last = None;
    for &byte in data {
        let old = win.width();
        let (cell, mass, total) = model.distribution().cell(byte, old);
        win.enter(cell, byte)?;
        let h = win.width();
        if MEASURE {
            issued += (old as f64 / h as f64).log2();
            real += (f64::from(total) / f64::from(mass)).log2();
            if let Some(choice) = model.choice() {
                work.choices[choice] += 1;
                work.switches += usize::from(last.is_some_and(|previous| previous != choice));
                last = Some(choice);
            }
        }
        let mut k = 0;
        while let Some(offset) = win.double() {
            if offset == QUARTER {
                deferred += 1;
            } else {
                out.resolve(offset == HALF, deferred);
                deferred = 0;
            }
            k += 1;
        }
        shifts += k;
        if MEASURE {
            assert_eq!(win.width(), h << k);
            assert!(QUARTER < win.width() && win.width() <= UNIT);
            assert_eq!(out.n + deferred, shifts);
        }
        model.learn(byte);
    }
    out.resolve(win.lo >= QUARTER, deferred + 1);
    assert_eq!(out.n, shifts + 2);
    Ok(Encoded {
        frame: out.frame,
        bits: out.n,
        issued,
        real,
        width: win.width(),
        work,
    })
}

pub(super) fn decode(
    frame: &[u8],
    mut emit: impl FnMut(u8) -> io::Result<()>,
) -> Result<(), Box<dyn std::error::Error>> {
    let (head, bytes) = frame.split_at_checked(HEADER).ok_or("short frame header")?;
    let mut model = Predictor::new(Model::from_id(head[0]).ok_or("unknown model")?);
    let n = u32::from_le_bytes(head[1..].try_into()?);
    let mut read = 0u64;
    let mut bit = || -> Result<u64, &'static str> {
        // A tag has 32 bits of lookahead; termination supplies two of them.
        if read >= bytes.len() as u64 * 8 + 30 {
            return Err("truncated arithmetic payload");
        }
        let x = bytes
            .get((read / 8) as usize)
            .map_or(0, |b| (b >> (7 - read % 8)) & 1);
        read += 1;
        Ok(x.into())
    };
    let mut tag = 0;
    for _ in 0..32 {
        tag = 2 * tag + bit()?;
    }
    let mut win = Window::full();
    for _ in 0..n {
        let (byte, cell) = model.distribution().locate(tag - win.lo, win.width());
        win.enter(cell, byte)?;
        while let Some(offset) = win.double() {
            tag = 2 * (tag - offset) + bit()?;
        }
        emit(byte)?;
        model.learn(byte);
    }
    if (read - 30).div_ceil(8) != bytes.len() as u64 {
        return Err("wrong arithmetic payload length".into());
    }
    Ok(())
}

pub(super) fn refusal(cell: Range<u64>, byte: u8) -> String {
    Window::full().enter(cell, byte).unwrap_err()
}

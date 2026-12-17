//! One deflated `.npy` member of a zip archive, read record by record with the
//! standard library only. A cut-off archive yields every record it holds whole.
use std::{
    io::{self, BufRead, ErrorKind, Read},
    ops::ControlFlow,
};

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, message.into())
}

/// Bits in DEFLATE's order: least significant first within each byte.
struct Bits<R> {
    input: R,
    held: u64,
    count: u32,
}

impl<R: BufRead> Bits<R> {
    /// Fails with `UnexpectedEof` where the input stops, which a prefix does.
    fn take(&mut self, n: u32) -> io::Result<u32> {
        while self.count < n {
            let byte = match self.input.fill_buf()? {
                [] => return Err(ErrorKind::UnexpectedEof.into()),
                [byte, ..] => *byte,
            };
            self.input.consume(1);
            self.held |= u64::from(byte) << self.count;
            self.count += 8;
        }
        let value = (self.held & ((1 << n) - 1)) as u32;
        self.held >>= n;
        self.count -= n;
        Ok(value)
    }

    fn align(&mut self) {
        let spare = self.count % 8;
        self.held >>= spare;
        self.count -= spare;
    }
}

/// A canonical code: how many codes of each length, and the symbols in code order.
struct Code {
    count: [u16; 16],
    symbol: Vec<u16>,
}

impl Code {
    fn new(lengths: &[u8]) -> io::Result<Self> {
        let mut count = [0u16; 16];
        for &length in lengths {
            count[usize::from(length)] += 1;
        }
        let mut left = 1i32;
        for &n in &count[1..] {
            left = 2 * left - i32::from(n);
            if left < 0 {
                return Err(invalid("over-subscribed Huffman code"));
            }
        }
        let mut next = [0u16; 16];
        for length in 1..15 {
            next[length + 1] = next[length] + count[length];
        }
        let mut symbol = vec![0; lengths.len()];
        for (s, &length) in lengths.iter().enumerate() {
            if length != 0 {
                symbol[usize::from(next[usize::from(length)])] = s as u16;
                next[usize::from(length)] += 1;
            }
        }
        count[0] = 0;
        Ok(Self { count, symbol })
    }

    fn decode<R: BufRead>(&self, bits: &mut Bits<R>) -> io::Result<u16> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for &n in &self.count[1..] {
            code |= bits.take(1)? as i32;
            let n = i32::from(n);
            if code - first < n {
                return Ok(self.symbol[(index + code - first) as usize]);
            }
            index += n;
            first = (first + n) << 1;
            code <<= 1;
        }
        Err(invalid("code not in the Huffman table"))
    }
}

const LENGTH_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LENGTH_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DISTANCE_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DISTANCE_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];
const LENGTH_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

const CRC_TABLE: [u32; 256] = {
    let mut table = [0; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 == 1 {
                0xedb8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
            k += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
};

/// How an inflated stream ended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum End {
    /// The final block ended; the CRC-32 of everything inflated.
    Complete { crc: u32 },
    /// The input stopped first: a prefix.
    Cut,
    /// The sink asked for no more.
    Stopped,
}

/// The last 32 KiB stay for back-references; older bytes go to the sink.
struct Window<F> {
    out: Vec<u8>,
    crc: u32,
    sink: F,
}

const REACH: usize = 1 << 15;
const BATCH: usize = 1 << 20;

impl<F: FnMut(&[u8]) -> ControlFlow<()>> Window<F> {
    fn deliver(&mut self, keep: usize) -> ControlFlow<()> {
        let done = self.out.len() - keep;
        for &byte in &self.out[..done] {
            self.crc = CRC_TABLE[((self.crc ^ u32::from(byte)) & 0xff) as usize] ^ (self.crc >> 8);
        }
        let flow = (self.sink)(&self.out[..done]);
        self.out.drain(..done);
        flow
    }

    fn settle(&mut self) -> ControlFlow<()> {
        if self.out.len() < BATCH + REACH {
            return ControlFlow::Continue(());
        }
        self.deliver(REACH)
    }

    fn repeat(&mut self, distance: usize, length: usize) -> io::Result<()> {
        if distance > self.out.len() {
            return Err(invalid("distance reaches before the stream"));
        }
        let from = self.out.len() - distance;
        for i in 0..length {
            self.out.push(self.out[from + i]);
        }
        Ok(())
    }
}

/// Inflates a raw DEFLATE stream (RFC 1951) into `sink` in order.
pub(super) fn inflate(
    input: impl BufRead,
    sink: impl FnMut(&[u8]) -> ControlFlow<()>,
) -> io::Result<End> {
    let mut bits = Bits {
        input,
        held: 0,
        count: 0,
    };
    let mut window = Window {
        out: Vec::with_capacity(BATCH + REACH + 258),
        crc: !0,
        sink,
    };
    let end = match blocks(&mut bits, &mut window) {
        Ok(ControlFlow::Break(())) => return Ok(End::Stopped),
        Ok(ControlFlow::Continue(())) => End::Complete { crc: 0 },
        Err(e) if e.kind() == ErrorKind::UnexpectedEof => End::Cut,
        Err(e) => return Err(e),
    };
    if window.deliver(0).is_break() {
        return Ok(End::Stopped);
    }
    Ok(match end {
        End::Complete { .. } => End::Complete { crc: !window.crc },
        other => other,
    })
}

fn blocks<R: BufRead, F: FnMut(&[u8]) -> ControlFlow<()>>(
    bits: &mut Bits<R>,
    window: &mut Window<F>,
) -> io::Result<ControlFlow<()>> {
    loop {
        let last = bits.take(1)? == 1;
        match bits.take(2)? {
            0 => {
                bits.align();
                let length = bits.take(16)?;
                if length != !bits.take(16)? & 0xffff {
                    return Err(invalid("stored block length does not match its complement"));
                }
                for _ in 0..length {
                    window.out.push(bits.take(8)? as u8);
                }
            }
            1 => {
                let mut lengths = [8u8; 288];
                lengths[144..256].fill(9);
                lengths[256..280].fill(7);
                let literal = Code::new(&lengths)?;
                let distance = Code::new(&[5; 30])?;
                if codes(bits, window, &literal, &distance)?.is_break() {
                    return Ok(ControlFlow::Break(()));
                }
            }
            2 => {
                let (literal, distance) = dynamic(bits)?;
                if codes(bits, window, &literal, &distance)?.is_break() {
                    return Ok(ControlFlow::Break(()));
                }
            }
            _ => return Err(invalid("reserved block type")),
        }
        if window.settle().is_break() {
            return Ok(ControlFlow::Break(()));
        }
        if last {
            return Ok(ControlFlow::Continue(()));
        }
    }
}

fn dynamic<R: BufRead>(bits: &mut Bits<R>) -> io::Result<(Code, Code)> {
    let literals = bits.take(5)? as usize + 257;
    let distances = bits.take(5)? as usize + 1;
    let header = bits.take(4)? as usize + 4;
    if literals > 286 || distances > 30 {
        return Err(invalid("too many length or distance codes"));
    }
    let mut order = [0u8; 19];
    for &at in &LENGTH_ORDER[..header] {
        order[at] = bits.take(3)? as u8;
    }
    let lengths_code = Code::new(&order)?;
    let mut lengths = Vec::with_capacity(literals + distances);
    while lengths.len() < literals + distances {
        let (value, times) = match lengths_code.decode(bits)? {
            symbol @ 0..=15 => (symbol as u8, 1),
            16 => {
                let previous = *lengths
                    .last()
                    .ok_or_else(|| invalid("repeat with no length before it"))?;
                (previous, 3 + bits.take(2)?)
            }
            17 => (0, 3 + bits.take(3)?),
            _ => (0, 11 + bits.take(7)?),
        };
        lengths.extend(std::iter::repeat_n(value, times as usize));
    }
    if lengths.len() > literals + distances {
        return Err(invalid("code lengths run past their count"));
    }
    if lengths[256] == 0 {
        return Err(invalid("no end-of-block code"));
    }
    let (literal, distance) = lengths.split_at(literals);
    Ok((Code::new(literal)?, Code::new(distance)?))
}

fn codes<R: BufRead, F: FnMut(&[u8]) -> ControlFlow<()>>(
    bits: &mut Bits<R>,
    window: &mut Window<F>,
    literal: &Code,
    distance: &Code,
) -> io::Result<ControlFlow<()>> {
    loop {
        match literal.decode(bits)? {
            byte @ 0..=255 => window.out.push(byte as u8),
            256 => return Ok(ControlFlow::Continue(())),
            symbol => {
                let i = usize::from(symbol - 257);
                if i >= 29 {
                    return Err(invalid("length symbol out of range"));
                }
                let length =
                    usize::from(LENGTH_BASE[i]) + bits.take(u32::from(LENGTH_EXTRA[i]))? as usize;
                let d = usize::from(distance.decode(bits)?);
                if d >= 30 {
                    return Err(invalid("distance symbol out of range"));
                }
                let back = usize::from(DISTANCE_BASE[d])
                    + bits.take(u32::from(DISTANCE_EXTRA[d]))? as usize;
                window.repeat(back, length)?;
                if window.settle().is_break() {
                    return Ok(ControlFlow::Break(()));
                }
            }
        }
    }
}

/// Records, channels and samples per channel, from the `.npy` header.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Shape {
    pub records: usize,
    pub channels: usize,
    pub len: usize,
}

/// One record: its channels end to end, as stored.
pub(super) struct Record {
    samples: Vec<f64>,
    len: usize,
}

impl Record {
    pub fn channel(&self, c: usize) -> &[f64] {
        &self.samples[c * self.len..(c + 1) * self.len]
    }

    /// The channel as 16-bit counts, a missing sample (NaN) as `None`. Any
    /// other sample that is not a whole number from −32,767 to 32,767 is an
    /// error naming its tick; nothing is repaired.
    pub fn counts(&self, c: usize) -> Result<Vec<Option<i64>>, String> {
        let channel = self.channel(c);
        channel
            .iter()
            .enumerate()
            .map(|(tick, &x)| match x {
                x if x.is_nan() => Ok(None),
                x if x.fract() == 0.0 && x.abs() <= 32_767.0 => Ok(Some(x as i64)),
                x => Err(format!(
                    "channel {c} tick {tick} holds {x}, not a 16-bit count"
                )),
            })
            .collect()
    }
}

/// What a read found: the declared shape, the records read whole and how the
/// member ended.
#[derive(Debug, PartialEq)]
pub(super) struct Summary {
    pub shape: Shape,
    pub whole: usize,
    pub end: End,
}

/// The fields of a `.npy` header this reader accepts: little-endian 64-bit
/// floats in C order, three dimensions.
fn shape(header: &str) -> io::Result<Shape> {
    let refuse = || invalid(format!("unsupported .npy header {header:?}"));
    if !header.contains("'descr': '<f8'") || !header.contains("'fortran_order': False") {
        return Err(refuse());
    }
    let start = header.find("'shape': (").ok_or_else(refuse)? + "'shape': (".len();
    let dims: Vec<usize> = header[start..]
        .split(')')
        .next()
        .ok_or_else(refuse)?
        .split(',')
        .map(str::trim)
        .filter(|d| !d.is_empty())
        .map(|d| d.parse().map_err(|_| refuse()))
        .collect::<io::Result<_>>()?;
    match dims[..] {
        [records, channels, len] => Ok(Shape {
            records,
            channels,
            len,
        }),
        _ => Err(refuse()),
    }
}

/// Reads the zip member `name` from the start of `input` and hands each whole
/// record to `each` with its index. A complete member must match the CRC-32 in
/// its local header and hold every declared record.
pub(super) fn records(
    mut input: impl BufRead,
    name: &str,
    mut each: impl FnMut(&Shape, usize, Record) -> ControlFlow<()>,
) -> io::Result<Summary> {
    let mut head = [0u8; 30];
    input.read_exact(&mut head)?;
    let word = |at: usize| u16::from_le_bytes([head[at], head[at + 1]]);
    if head[..4] != *b"PK\x03\x04" {
        return Err(invalid("not a zip local file header"));
    }
    let (flags, method) = (word(6), word(8));
    if flags & 1 != 0 || method != 8 {
        return Err(invalid(format!(
            "member is encrypted or not deflated (flags {flags:#x}, method {method})"
        )));
    }
    let crc = u32::from_le_bytes(head[14..18].try_into().unwrap());
    let mut member = vec![0; usize::from(word(26))];
    input.read_exact(&mut member)?;
    if member != name.as_bytes() {
        return Err(invalid(format!(
            "first member is {:?}, not {name}",
            String::from_utf8_lossy(&member)
        )));
    }
    io::copy(&mut (&mut input).take(u64::from(word(28))), &mut io::sink())?;

    let mut pending: Vec<u8> = Vec::new();
    let mut found: Option<Shape> = None;
    let mut whole = 0;
    let mut failed: Option<io::Error> = None;
    let fail = |e: io::Error, failed: &mut Option<io::Error>| {
        *failed = Some(e);
        ControlFlow::Break(())
    };
    let end = inflate(input, |bytes| {
        pending.extend_from_slice(bytes);
        let shape = match found {
            Some(shape) => shape,
            None => {
                if pending.len() < 10 {
                    return ControlFlow::Continue(());
                }
                if pending[..6] != *b"\x93NUMPY" || pending[6] != 1 {
                    return fail(invalid("not a version 1 .npy array"), &mut failed);
                }
                let size = 10 + usize::from(u16::from_le_bytes([pending[8], pending[9]]));
                if pending.len() < size {
                    return ControlFlow::Continue(());
                }
                let parsed = std::str::from_utf8(&pending[10..size])
                    .map_err(|_| invalid(".npy header is not text"))
                    .and_then(shape);
                match parsed {
                    Ok(shape) => {
                        pending.drain(..size);
                        found = Some(shape);
                        shape
                    }
                    Err(e) => return fail(e, &mut failed),
                }
            }
        };
        let bytes = 8 * shape.channels * shape.len;
        while pending.len() >= bytes {
            if whole == shape.records {
                return fail(invalid("bytes past the last declared record"), &mut failed);
            }
            let samples = pending[..bytes]
                .chunks_exact(8)
                .map(|b| f64::from_le_bytes(b.try_into().unwrap()))
                .collect();
            pending.drain(..bytes);
            let record = Record {
                samples,
                len: shape.len,
            };
            whole += 1;
            each(&shape, whole - 1, record)?;
        }
        ControlFlow::Continue(())
    })?;
    if let Some(e) = failed {
        return Err(e);
    }
    let shape = found.ok_or_else(|| invalid("input ends before the .npy header does"))?;
    if let End::Complete { crc: actual } = end {
        if actual != crc {
            return Err(invalid(format!(
                "member CRC-32 {actual:08x}, header says {crc:08x}"
            )));
        }
        if whole != shape.records || !pending.is_empty() {
            return Err(invalid(format!(
                "member ends after {whole} of {} records",
                shape.records
            )));
        }
    }
    Ok(Summary { shape, whole, end })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inflated(raw: &[u8]) -> (Vec<u8>, End) {
        let mut out = Vec::new();
        let end = inflate(raw, |b| {
            out.extend_from_slice(b);
            ControlFlow::Continue(())
        })
        .unwrap();
        (out, end)
    }

    /// `gzip -9 -n` of the text, header and trailer removed: one fixed block.
    const FIXED: [u8; 26] = [
        0x4b, 0x54, 0x48, 0x4b, 0x2c, 0xcd, 0x29, 0xd1, 0x51, 0x48, 0x44, 0x63, 0x28, 0xe4, 0xe7,
        0x29, 0x94, 0x64, 0xa4, 0x2a, 0xe4, 0x64, 0xe6, 0xa5, 0x02, 0x00,
    ];

    /// `gzip -9 -n` of `squares()`: one dynamic block.
    const DYNAMIC: [u8; 152] = [
        0xed, 0x90, 0x09, 0x8d, 0x45, 0x21, 0x0c, 0x45, 0xad, 0x1c, 0x09, 0xaf, 0x2d, 0x14, 0xf0,
        0x6f, 0x6c, 0x0e, 0x18, 0xf8, 0x06, 0x26, 0x21, 0x84, 0xe5, 0xae, 0xfd, 0x08, 0x06, 0x87,
        0x68, 0x72, 0x52, 0xcd, 0x38, 0xf4, 0x60, 0x07, 0x45, 0x0e, 0xc6, 0x62, 0x25, 0x49, 0x05,
        0x9d, 0x1c, 0x11, 0xc5, 0xfa, 0x88, 0x64, 0x16, 0x47, 0xb4, 0x5c, 0x05, 0x3c, 0x0f, 0xe6,
        0xc7, 0xa6, 0x27, 0xb9, 0xd8, 0x9b, 0x39, 0xc8, 0x64, 0xab, 0xa6, 0xd4, 0x24, 0x82, 0xdd,
        0xb4, 0x8c, 0x4d, 0x25, 0x21, 0x92, 0x53, 0xec, 0xc9, 0x3a, 0x2c, 0xf7, 0x7a, 0xeb, 0x5d,
        0x7d, 0xf4, 0xab, 0x2f, 0x48, 0xa8, 0x04, 0x69, 0x92, 0xe3, 0x09, 0x29, 0xa7, 0xa8, 0xd2,
        0x1a, 0x68, 0xa3, 0x99, 0x96, 0xfb, 0x9a, 0x1b, 0xe1, 0x06, 0x89, 0x17, 0xaa, 0x6f, 0x40,
        0x63, 0x1a, 0xd6, 0xc8, 0x06, 0xef, 0x57, 0x22, 0x6f, 0x1d, 0x4b, 0x59, 0xad, 0x6e, 0x49,
        0xab, 0x5a, 0xb8, 0x5e, 0x79, 0x47, 0x70, 0x9c, 0x45, 0xf0, 0xfd, 0xcf, 0xe4, 0xc7, 0x4c,
        0xfe, 0x00,
    ];

    fn squares() -> Vec<u8> {
        (0..200)
            .map(|i| format!("{} ", i * i % 97))
            .collect::<String>()
            .into_bytes()
    }

    #[test]
    fn fixed_and_dynamic_blocks_inflate_to_their_text_and_crc() {
        let (text, end) = inflated(&FIXED);
        assert_eq!(text, b"a fault, a fault, a fault on the line");
        // CRC-32s from the gzip trailers of the same texts.
        assert_eq!(end, End::Complete { crc: 0x4a3e_fc25 });
        let (text, end) = inflated(&DYNAMIC);
        assert_eq!(text, squares());
        assert_eq!(end, End::Complete { crc: 0x6ca7_df2c });
    }

    #[test]
    fn a_cut_stream_yields_a_prefix_of_its_text() {
        let whole = squares();
        for cut in [1, 40, 100, 151] {
            let (text, end) = inflated(&DYNAMIC[..cut]);
            assert_eq!(end, End::Cut);
            assert_eq!(text, whole[..text.len()]);
        }
    }

    /// A zip member holding a `.npy` of `values`, shape (records, 2, 3), in
    /// stored blocks of at most `block` bytes.
    fn npz(name: &str, records: usize, values: &[f64], block: usize) -> Vec<u8> {
        let dict =
            format!("{{'descr': '<f8', 'fortran_order': False, 'shape': ({records}, 2, 3), }}");
        let mut npy = b"\x93NUMPY\x01\x00".to_vec();
        let padded = (10 + dict.len() + 1).div_ceil(64) * 64 - 10;
        npy.extend_from_slice(&(padded as u16).to_le_bytes());
        npy.extend_from_slice(dict.as_bytes());
        npy.resize(10 + padded - 1, b' ');
        npy.push(b'\n');
        for v in values {
            npy.extend_from_slice(&v.to_le_bytes());
        }
        let mut crc = !0u32;
        for &b in &npy {
            crc = CRC_TABLE[((crc ^ u32::from(b)) & 0xff) as usize] ^ (crc >> 8);
        }
        let mut zip = b"PK\x03\x04\x14\x00\x00\x00\x08\x00\x00\x00\x00\x00".to_vec();
        zip.extend_from_slice(&(!crc).to_le_bytes());
        zip.extend_from_slice(&[0; 8]);
        zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&[0, 0]);
        zip.extend_from_slice(name.as_bytes());
        let chunks: Vec<_> = npy.chunks(block).collect();
        for (i, chunk) in chunks.iter().enumerate() {
            zip.push(u8::from(i + 1 == chunks.len()));
            let n = chunk.len() as u16;
            zip.extend_from_slice(&n.to_le_bytes());
            zip.extend_from_slice(&(!n).to_le_bytes());
            zip.extend_from_slice(chunk);
        }
        zip
    }

    /// Each record's channels as counts.
    type Counts = Vec<Vec<Option<i64>>>;

    fn read(bytes: &[u8]) -> io::Result<(Summary, Vec<Counts>)> {
        let mut seen = Vec::new();
        let summary = records(bytes, "A.npy", |shape, _, record| {
            seen.push(
                (0..shape.channels)
                    .map(|c| record.counts(c).unwrap())
                    .collect(),
            );
            ControlFlow::Continue(())
        })?;
        Ok((summary, seen))
    }

    #[test]
    fn records_split_into_channels_keep_missing_samples_apart() {
        let values = [
            1.0,
            -2.0,
            32_767.0,
            4.0,
            f64::NAN,
            -32_767.0,
            7.0,
            8.0,
            9.0,
            10.0,
            11.0,
            12.0,
        ];
        let (summary, seen) = read(&npz("A.npy", 2, &values, 17)).unwrap();
        assert_eq!(
            summary.shape,
            Shape {
                records: 2,
                channels: 2,
                len: 3
            }
        );
        assert_eq!(
            (summary.whole, matches!(summary.end, End::Complete { .. })),
            (2, true)
        );
        assert_eq!(seen[0][0], [Some(1), Some(-2), Some(32_767)]);
        assert_eq!(seen[0][1], [Some(4), None, Some(-32_767)]);
        assert_eq!(seen[1][1], [Some(10), Some(11), Some(12)]);
    }

    #[test]
    fn a_prefix_yields_only_whole_records_and_a_whole_member_must_be_complete() {
        let values: Vec<f64> = (0..18).map(f64::from).collect();
        let zip = npz("A.npy", 3, &values, 40);
        // Cut inside the third record: two whole records, the third withheld.
        let (summary, seen) = read(&zip[..zip.len() - 20]).unwrap();
        assert_eq!((summary.whole, summary.end), (2, End::Cut));
        assert_eq!(seen[1][1], [Some(9), Some(10), Some(11)]);
        // Declaring four records but holding three is refused once complete.
        let short = npz("A.npy", 4, &values, 40);
        assert!(read(&short).unwrap_err().to_string().contains("3 of 4"));
        // A changed sample, its sign flipped, fails the member's CRC-32.
        let mut changed = zip.clone();
        let at = changed.len() - 1;
        changed[at] ^= 0x80;
        assert!(read(&changed).unwrap_err().to_string().contains("CRC-32"));
    }

    fn first(values: &[f64; 6]) -> Record {
        let zip = npz("A.npy", 1, values, 64);
        let mut got = None;
        let summary = records(&zip[..], "A.npy", |_, _, r| {
            got = Some(r);
            ControlFlow::Break(())
        })
        .unwrap();
        assert_eq!(summary.end, End::Stopped);
        got.unwrap()
    }

    #[test]
    fn fractions_out_of_range_samples_and_other_members_are_refused() {
        let mut values = [0.0; 6];
        values[4] = 0.5;
        let error = first(&values).counts(1).unwrap_err();
        assert!(error.contains("tick 1 holds 0.5"), "{error}");
        values[4] = 32_768.0;
        assert!(first(&values).counts(1).is_err());
        assert!(first(&values).counts(0).is_ok());
        let error = read(&npz("B.npy", 1, &[0.0; 6], 64)).unwrap_err();
        assert!(error.to_string().contains("B.npy"));
    }
}

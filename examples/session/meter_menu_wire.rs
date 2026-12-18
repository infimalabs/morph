use super::{super::HEADER, *};

#[derive(Clone, Copy)]
pub(super) struct Stamp {
    address: Address,
}

impl Stamp {
    pub(super) fn batch(first: usize, length: usize) -> Self {
        Self {
            address: Address {
                epoch: EPOCH,
                slot: (2 * first) as u16,
                span: (2 * length) as u8,
            },
        }
    }

    pub(super) fn encode(self) -> [u8; HEADER + 2] {
        let mut header = [SOURCE, MENU, 0, 0, 0, 0, 0];
        header[2..].copy_from_slice(&self.address.encode());
        header
    }
}

#[derive(Clone, Copy, Debug)]
#[repr(u8)]
pub(super) enum Format {
    Dense,
    Bins,
    Bitmap,
    Native,
}

const RADIX: usize = (2 * M + 1) as usize;
const fn bits(n: usize) -> usize {
    (usize::BITS - (n - 1).leading_zeros()) as usize
}
const BIN_BITS: usize = bits(BINS);

impl Format {
    pub(super) fn width(self, alphabet: &[Cell]) -> usize {
        match self {
            Self::Dense => bits(alphabet.len()),
            Self::Bins => 2 * BIN_BITS,
            Self::Bitmap => 2 * CUTS.len(),
            Self::Native => bits(RADIX * RADIX),
        }
    }

    fn encode(self, pair: [i16; 2], alphabet: &[Cell]) -> usize {
        match self {
            Self::Dense => alphabet.binary_search(&bins(pair)).unwrap(),
            Self::Bins => {
                let [s, d] = bins(pair);
                s | d << BIN_BITS
            }
            Self::Bitmap => {
                let [s, d] = bins(pair).map(|n| (1usize << n) - 1);
                s | d << CUTS.len()
            }
            Self::Native => {
                let [x, y] = pair.map(|v| (v + M) as usize);
                x + RADIX * y
            }
        }
    }

    fn decode(self, code: usize, alphabet: &[Cell]) -> Option<Record> {
        let cell = match self {
            Self::Dense => return alphabet.get(code).copied().map(Record::Label),
            Self::Bins => [code % (1 << BIN_BITS), code >> BIN_BITS],
            Self::Bitmap => {
                let masks = [code % (1 << CUTS.len()), code >> CUTS.len()];
                if masks.iter().any(|n| n & (n + 1) != 0) {
                    return None;
                }
                masks.map(|n| n.count_ones() as usize)
            }
            Self::Native => {
                return (code < RADIX * RADIX)
                    .then(|| Record::Pair([code % RADIX, code / RADIX].map(|v| v as i16 - M)));
            }
        };
        alphabet.contains(&cell).then_some(Record::Label(cell))
    }

    pub(super) fn send(self, stamp: Stamp, rows: &[[i16; 2]], alphabet: &[Cell]) -> Vec<u8> {
        assert_eq!(rows.len() * 2, usize::from(stamp.address.span));
        let width = self.width(alphabet);
        let n = (rows.len() * width).div_ceil(8);
        let mut word = 0u64;
        for (i, &pair) in rows.iter().enumerate() {
            word |= (self.encode(pair, alphabet) as u64) << (i * width);
        }
        let mut frame = Vec::with_capacity(HEADER + 3 + n);
        frame.extend(stamp.encode());
        frame.push(self as u8);
        frame.extend_from_slice(&word.to_le_bytes()[..n]);
        frame
    }

    pub(super) fn receive(
        self,
        stamp: Stamp,
        frame: &[u8],
        i: usize,
        alphabet: &[Cell],
    ) -> Option<Record> {
        let data = frame
            .strip_prefix(stamp.encode().as_slice())?
            .strip_prefix(&[self as u8])?;
        let width = self.width(alphabet);
        let rows = usize::from(stamp.address.span) / 2;
        if i >= rows || data.len() != (rows * width).div_ceil(8) {
            return None;
        }
        let mut bytes = [0; 8];
        bytes[..data.len()].copy_from_slice(data);
        let word = u64::from_le_bytes(bytes);
        self.decode(
            ((word >> (i * width)) & ((1 << width) - 1)) as usize,
            alphabet,
        )
    }
}

pub(super) fn refine(
    old: Record,
    expected: Stamp,
    reply: &[u8],
    alphabet: &[Cell],
    arrival: u8,
    deadline: u8,
) -> Option<Record> {
    if arrival > deadline {
        return None;
    }
    let detail = Format::Native.receive(expected, reply, 0, alphabet)?;
    let Record::Pair(pair) = detail else {
        return None;
    };
    (old == Record::Label(bins(pair))).then_some(detail)
}

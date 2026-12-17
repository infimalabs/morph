// Wire frame: 9-bit tree ID, 14-bit sum, then one signed
// order-0 Exp-Golomb prediction error per internal node, in preorder.
use super::{Frame, N, Shape, TREES, shape};

#[derive(Default)]
pub(super) struct Packet {
    bytes: [u8; 32],
    pub(super) bits: usize,
}

impl Packet {
    fn put(&mut self, value: u32, bits: usize) {
        for shift in (0..bits).rev() {
            self.bytes[self.bits / 8] |= (((value >> shift) & 1) as u8) << (7 - self.bits % 8);
            self.bits += 1;
        }
    }

    pub(super) fn bytes(&self) -> &[u8] {
        &self.bytes[..self.bits.div_ceil(8)]
    }
}

pub(super) fn unsigned(d: i32) -> u32 {
    ((d << 1) ^ (d >> 31)) as u32
}

pub(super) fn pack(f: &Frame, tree: &Shape, id: usize) -> Packet {
    let mut out = Packet::default();
    out.put(id as u32, 9);
    out.put(f.sums[N] as u32, 14);
    for &[lo, mid, hi] in tree {
        let n = unsigned(f.detail(lo, mid, hi)) + 1;
        let zeros = n.ilog2() as usize;
        out.put(n, 2 * zeros + 1);
    }
    out
}

struct Bits<'a> {
    input: &'a [u8],
    pos: usize,
}

impl Bits<'_> {
    fn get(&mut self, bits: usize) -> Option<u32> {
        let mut value = 0;
        for _ in 0..bits {
            let b = *self.input.get(self.pos / 8)?;
            value = (value << 1) | u32::from((b >> (7 - self.pos % 8)) & 1);
            self.pos += 1;
        }
        Some(value)
    }

    fn detail(&mut self) -> Option<i32> {
        let mut zeros = 0;
        while self.get(1)? == 0 {
            zeros += 1;
            if zeros > 14 {
                return None;
            }
        }
        let n = ((1 << zeros) | self.get(zeros)?) - 1;
        Some(((n >> 1) as i32) ^ -((n & 1) as i32))
    }
}

pub(super) fn unpack(input: &[u8], mass: &[i32; N + 1]) -> Option<[i32; N]> {
    let mut bits = Bits { input, pos: 0 };
    let id = bits.get(9)? as usize;
    if id >= TREES[N] {
        return None;
    }
    let mut prefix = [0; N + 1];
    prefix[N] = bits.get(14)? as i32;
    for [lo, mid, hi] in shape(id) {
        let parent = prefix[hi] - prefix[lo];
        let split = parent * (mass[mid] - mass[lo]) / (mass[hi] - mass[lo]) + bits.detail()?;
        if !(0..=parent).contains(&split) {
            return None;
        }
        prefix[mid] = prefix[lo] + split;
    }
    let sums = std::array::from_fn(|i| prefix[i + 1] - prefix[i]);
    let padding = (8 - bits.pos % 8) % 8;
    (bits.get(padding)? == 0
        && bits.pos / 8 == input.len()
        && (0..N).all(|i| sums[i] <= 255 * (mass[i + 1] - mass[i])))
    .then_some(sums)
}

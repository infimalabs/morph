//! Did the reader and the state take the same step?
//!
//! Use one tag on each side of a **previously aligned** pair of ordered bases.
//! Both name the vector frame `W`: if the reader holds the dual basis `D`, its
//! vector frame is the inverse transpose of `D`. Tag the actual change, not
//! the command that was supposed to run. If both sides have trusted command
//! receipts, just compare one bit instead.
//!
//! ```
//! use morph::experimental::frame::tag::transport;
//!
//! // Columns of plastic and padded golden, reduced modulo two.
//! let plastic = [4, 5, 2, 8];
//! let golden = [2, 3, 4, 8];
//! let before = transport(0, golden).unwrap();
//! let state = transport(before, plastic).unwrap();
//! let reader = transport(before, golden).unwrap();
//! assert_ne!(state, reader);
//! // Trust the state. The relative quarter turn swaps two axes modulo two.
//! assert_eq!(transport(reader, [1, 4, 2, 8]), Some(state));
//! ```
//!
//! This checks one split step, not agreement over an unchecked interval.
//! For example plastic fixes tag zero, not the basis. See the frame audit in
//! `docs/math/recurrences/steps.md` for the proof and the retirement boundary.

/// Carry a three-bit tag through a binary change of basis, or read a basis
/// from scratch by starting at zero. Bit `i` of `columns[j]` is row `i`,
/// column `j`. Pad three dimensions with a fixed fourth axis. Return `None`
/// for a tag above seven, a column above fifteen or a singular matrix.
///
/// Applying `A` then `B` agrees with applying `BA`. Every single nonidentity
/// rank-one change from the identity moves every tag. Equal tags do not
/// identify a basis or tell which side to trust.
pub fn transport(tag: u8, columns: [u8; 4]) -> Option<u8> {
    if tag >= 8 || columns.iter().any(|&c| c >= 16) {
        return None;
    }
    let mut bits = [tag & 1, (tag >> 1) & 1, tag >> 2];
    // Reduce on the right. If M E1 ... Ek = I for involutions Ei, then
    // M = Ek ... E1: apply the same operations to the tag as we find them.
    reduce::<4>(columns, |i, j| bits = shear(bits, i, j))?;
    let [x, y, z] = bits;
    Some(x | (y << 1) | (z << 2))
}

/// Recover the fourth column of a binary basis from its first three and
/// its tag measured by [`transport`] from zero. Returns `None` for a tag
/// above seven, a column above fifteen or dependent columns. Every valid
/// tag fits exactly one completion, so a stale tag cannot be detected here.
///
/// ```
/// use morph::experimental::frame::tag::{complete, transport};
/// let tag = transport(0, [5, 2, 8, 6]).unwrap();
/// assert_eq!(complete([5, 2, 8], tag), Some(6));
/// ```
pub fn complete(columns: [u8; 3], tag: u8) -> Option<u8> {
    if tag >= 8 || columns.iter().any(|&c| c >= 16) {
        return None;
    }
    let [a, b, c] = columns;
    let rows =
        std::array::from_fn(|i| ((a >> i) & 1) | (((b >> i) & 1) << 1) | (((c >> i) & 1) << 2));
    // Carry the label through row reduction. The unknown column in these
    // coordinates is exactly (x,y,z,1). Keep the way back, not eight trials.
    let mut bits = [tag & 1, (tag >> 1) & 1, tag >> 2];
    let mut back = [1, 2, 4, 8];
    reduce::<3>(rows, |i, j| {
        bits = shear(bits, j, i);
        back[i] ^= back[j];
    })?;
    let [x, y, z] = bits;
    Some(back[3] ^ (x * back[0]) ^ (y * back[1]) ^ (z * back[2]))
}

// XOR line i into line j and report each elementary operation in order.
fn reduce<const D: usize>(mut lines: [u8; 4], mut add: impl FnMut(usize, usize)) -> Option<()> {
    for i in 0..D {
        let mask = 1 << i;
        if lines[i] & mask == 0 {
            let j = (i + 1..4).find(|&j| lines[j] & mask != 0)?;
            lines[i] ^= lines[j];
            add(j, i);
        }
        for j in 0..4 {
            if j != i && lines[j] & mask != 0 {
                lines[j] ^= lines[i];
                add(i, j);
            }
        }
    }
    Some(())
}

// The adjacent axis swaps (12), (23), (34) on the eight labels.
fn swap([x, y, z]: [u8; 3], i: usize) -> [u8; 3] {
    match i {
        0 => [y ^ 1, x ^ 1, z ^ 1],
        1 => [x ^ 1, z, y],
        _ if z == 0 => [y ^ 1, x ^ y, 1],
        _ => [x ^ y ^ 1, x ^ 1, 0],
    }
}

// Adding coordinate j to i is a bit flip when j is the last axis.
fn shear(mut bits: [u8; 3], i: usize, j: usize) -> [u8; 3] {
    for k in j..3 {
        bits = swap(bits, k);
    }
    bits[i - usize::from(i > j)] ^= 1;
    for k in (j..3).rev() {
        bits = swap(bits, k);
    }
    bits
}

#[cfg(test)]
mod tests {
    use super::transport;
    use crate::experimental::frame::FrameStep::{PaddedGolden as G, Plastic as T};

    const ID: [u8; 4] = [1, 2, 4, 8];

    fn tick(step: super::super::FrameStep, column: u8) -> u8 {
        let v = i64::from(column);
        let [x, y, z] = step.vector([v & 1, (v >> 1) & 1, (v >> 2) & 1]).unwrap();
        (column & 8) | ((x & 1) | ((y & 1) << 1) | ((z & 1) << 2)) as u8
    }

    fn fourth(v: u8) -> u8 {
        (v & 3) | ((v & 4) << 1) | ((v & 8) >> 1)
    }

    #[test]
    fn every_basis_and_every_tag_agree_with_the_three_generators() {
        // Independent rank test: no nonempty subset of columns sums to zero.
        let mut bases = 0;
        for word in 0..=u16::MAX {
            let cols: [u8; 4] = std::array::from_fn(|i| ((word >> (4 * i)) & 15) as u8);
            let mut span = 1u16;
            for col in cols {
                for v in 0..16 {
                    if span & (1 << v) != 0 {
                        span |= 1 << (v ^ col);
                    }
                }
            }
            if span != u16::MAX {
                assert_eq!(transport(0, cols), None);
                continue;
            }
            bases += 1;
            let [a, b, c, d] = cols;
            let tag = transport(0, cols).unwrap();
            assert_eq!(super::complete([a, b, c], tag), Some(d));
            let plastic = cols.map(|v| tick(T, v));
            let golden = cols.map(|v| tick(G, v));
            let exchanged = cols.map(fourth);
            for start in 0..8 {
                let tag = transport(start, cols).unwrap();
                let p = tick(T, tag);
                let g = tick(G, tag) ^ 1;
                assert_eq!(transport(start, plastic), Some(p));
                assert_eq!(transport(start, golden), Some(g));
                assert_ne!(p, g);
                // Exchange the fourth axis twice to restore the old reading.
                let next = transport(start, exchanged).unwrap();
                assert_ne!(tag, next);
                assert_eq!(transport(tag, ID.map(fourth)), Some(next));
            }
        }
        assert_eq!(bases, 15 * 14 * 12 * 8);
        assert_eq!(transport(8, ID), None);
        assert_eq!(transport(0, [1, 2, 4, 24]), None);
        assert_eq!(super::complete([1, 2, 3], 0), None);
        assert_eq!(super::complete([1, 2, 16], 0), None);
        assert_eq!(super::complete([1, 2, 4], 8), None);
    }

    #[test]
    fn a_split_can_keep_the_dot_product_forever() {
        let [u, f] = [[1, 0, 0], [1, 0, -1]];
        let v = T.vector(u).unwrap();
        let stale = G.reader(f).unwrap();
        let dot = |v: [i64; 3], r: [i64; 3]| v.into_iter().zip(r).map(|(x, y)| x * y).sum::<i64>();
        assert_eq!(dot(v, stale), dot(u, f));
        assert_ne!(stale, T.reader(f).unwrap());
        let trusted = transport(0, ID.map(|v| tick(T, v))).unwrap();
        let other = transport(0, ID.map(|v| tick(G, v))).unwrap();
        assert_ne!(trusted, other);
        assert_eq!(transport(other, [1, 4, 2, 8]), Some(trusted));
        let repaired = T.reader(G.undo_reader(stale).unwrap()).unwrap();
        let [a, b, c] = v;
        let [x, y, z] = repaired;
        let next = G.pair([a, b, c, x, y, z]);
        assert_eq!(next, T.pair([1, 0, 0, 1, 0, -1]).and_then(|p| G.pair(p)));
    }

    #[test]
    fn one_missing_bit_moves_with_the_frame_until_a_read_separates_it() {
        for bit in 0..3 {
            let missing = 1 << bit;
            for v in 0..8 {
                let possibilities = [v, v ^ missing];
                for step in [T, G] {
                    let [a, b] = possibilities.map(|w| tick(step, w));
                    let direction = tick(step, missing);
                    for f in 0u8..8 {
                        let read = |w: u8| (f & w).count_ones() & 1;
                        assert_eq!(read(a) == read(b), read(direction) == 0);
                    }
                }
            }
        }
        let gap = [0, 0, 1];
        assert_eq!(G.vector(gap).unwrap()[1], 0);
        assert_eq!(T.vector(gap).unwrap()[1], 1);
        assert_eq!(T.reader([0, 1, 0]).unwrap()[0], 1);
        assert_eq!(T.reader([0, 1, 0]).unwrap()[1], 0);
        for v in 0..8 {
            assert_eq!((0..7).fold(v, |w, _| tick(T, w)), v);
        }
    }

    #[test]
    fn averaging_the_commands_requires_a_different_reader() {
        let twice = |v| {
            let a = T.vector(v).unwrap();
            let b = G.vector(v).unwrap();
            std::array::from_fn(|i| a[i] + b[i])
        };
        let undo = |[x, y, z]: [i64; 3]| [y + z - x, x, y - z];
        let reader = |[x, y, z]: [i64; 3]| [y - x, x + z, x - z];
        let axes = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
        for v @ [x, y, z] in axes {
            assert_eq!(undo(twice(v)), v.map(|a| 2 * a));
            let reduced = [2 * z - x, x - z, y - x];
            assert_eq!(undo(undo(undo(v))), reduced.map(|a| 2 * a));
            for f in axes {
                let value: i64 = twice(v)
                    .into_iter()
                    .zip(reader(f))
                    .map(|(a, b)| a * b)
                    .sum();
                assert_eq!(value, 2 * i64::from(v == f));
            }
        }
        let f = [1, 0, 0];
        let sum = T.reader(f).unwrap()[2] + G.reader(f).unwrap()[2];
        assert_ne!(sum, 2 * reader(f)[2]);
    }

    #[test]
    fn the_audit_cannot_name_the_axis_to_retire() {
        let mixed = ID.map(fourth);
        let held = ID.map(|v| tick(T, tick(T, tick(T, tick(G, v)))));
        assert_eq!(transport(0, mixed), transport(0, held));
        assert_eq!((mixed[3], held[3]), (4, 8));
    }
}

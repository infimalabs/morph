//! Extract the verified S01 trials' four labeled trajectories. This is not a general C3D reader.
use super::invalid;
use std::io::{self, Write};

const LABELS: usize = 918;
const WIDTH: usize = 32;
const MARKERS: [(usize, &[u8]); 4] = [(2, b"RPSIS"), (0, b"RASIS"), (8, b"RFLE"), (18, b"RFAL")];

pub(super) fn write(bytes: &[u8], mut out: impl Write) -> io::Result<()> {
    let header = bytes
        .get(..512)
        .ok_or_else(|| invalid("short motion header"))?;
    let word = |offset| u16::from_le_bytes(header[offset..offset + 2].try_into().unwrap()) as usize;
    let float = |bytes: &[u8]| f32::from_le_bytes(bytes.try_into().unwrap());
    let (points, analog, first, last, block) = (word(2), word(4), word(6), word(8), word(16));
    // Intel encoding, float points, millimetres and the pinned POINT:LABELS layout.
    if header[..2] != [2, 80]
        || bytes.get(515) != Some(&84)
        || points != 32
        || float(&header[12..16]) >= 0.0
        || float(&header[20..24]) != 200.0
        || block == 0
    {
        return Err(invalid("unexpected S01 motion layout"));
    }
    for (index, label) in MARKERS {
        let start = LABELS + WIDTH * index;
        let field = bytes
            .get(start..start + WIDTH)
            .ok_or_else(|| invalid("short motion label table"))?;
        if !field.starts_with(label) || !field[label.len()..].iter().all(|&b| b == b' ') {
            return Err(invalid("unexpected motion marker order"));
        }
    }
    let data = (block - 1) * 512;
    let stride = 4 * (4 * points + analog);
    for frame in (13..=1133).step_by(10) {
        write!(out, "{frame}")?;
        for (index, _) in MARKERS {
            if (first..=last).contains(&frame) {
                let start = data + (frame - first) * stride + index * 16;
                let point = bytes
                    .get(start..start + 16)
                    .ok_or_else(|| invalid("short motion frame"))?;
                let (x, z) = (float(&point[..4]), float(&point[8..12]));
                // The fourth float holds the packed residual and camera masks,
                // or a negative value for an invalid point.
                if float(&point[12..]) >= 0.0 && x.is_finite() && z.is_finite() {
                    write!(
                        out,
                        " {} {}",
                        x.round_ties_even() as i32,
                        z.round_ties_even() as i32
                    )?;
                    continue;
                }
            }
            write!(out, " . .")?;
        }
        writeln!(out)?;
    }
    out.flush()
}

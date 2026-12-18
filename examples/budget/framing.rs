//! Byte stuffing and ordered receipt checks shared by the two example links.
pub(super) const END: u8 = 0x7e;
pub(super) const ESC: u8 = 0x7d;
const MASK: u8 = 0x20;
pub(super) const HEADER: usize = 3; // stream ID, then a little-endian byte offset

pub(super) fn frame_bound(chunk: usize) -> usize {
    // Fixed ID and terminator; the offset and payload may each double.
    2 * (chunk + HEADER - 1) + 2
}

pub(super) fn encode(wire: &mut Vec<u8>, id: usize, offset: u16, payload: &[u8]) {
    for byte in [id as u8]
        .into_iter()
        .chain(offset.to_le_bytes())
        .chain(payload.iter().copied())
    {
        match byte {
            END | ESC => wire.extend([ESC, byte ^ MASK]),
            _ => wire.push(byte),
        }
    }
    wire.push(END);
}

fn octet(body: &mut &[u8]) -> Result<u8, &'static str> {
    let (&byte, rest) = body.split_first().ok_or("short frame")?;
    *body = rest;
    if byte != ESC {
        return Ok(byte);
    }
    let (&escaped, rest) = body.split_first().ok_or("dangling escape")?;
    *body = rest;
    match escaped ^ MASK {
        byte @ (END | ESC) => Ok(byte),
        _ => Err("bad escape"),
    }
}

// Only a complete, in-order frame advances the input or either output.
#[derive(Default)]
pub(super) struct Receiver(pub(super) [Vec<u8>; 2]);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Receipt {
    pub(super) id: usize,
    pub(super) through: usize,
}

impl Receiver {
    pub(super) fn receive(&mut self, stream: &mut &[u8]) -> Result<Receipt, &'static str> {
        let end = stream.iter().position(|&x| x == END).ok_or("incomplete")?;
        let mut body = &stream[..end];
        let id = usize::from(octet(&mut body)?);
        let offset = usize::from(u16::from_le_bytes([octet(&mut body)?, octet(&mut body)?]));
        let out = self.0.get_mut(id).ok_or("unknown stream")?;
        if offset != out.len() || body.is_empty() {
            return Err("unexpected offset or empty payload");
        }
        while !body.is_empty() {
            match octet(&mut body) {
                Ok(byte) => out.push(byte),
                Err(error) => {
                    out.truncate(offset);
                    return Err(error);
                }
            }
        }
        *stream = &stream[end + 1..];
        Ok(Receipt {
            id,
            through: out.len(),
        })
    }
}

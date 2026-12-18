//! Byte stuffing shared by the local serial replays; no transport policy.
pub(super) const END: u8 = 0x7e;
pub(super) const ESC: u8 = 0x7d;
const MASK: u8 = 0x20;

pub(super) fn encode(wire: &mut Vec<u8>, body: impl IntoIterator<Item = u8>) {
    for byte in body {
        match byte {
            END | ESC => wire.extend([ESC, byte ^ MASK]),
            _ => wire.push(byte),
        }
    }
    wire.push(END);
}

pub(super) fn octet(body: &mut &[u8]) -> Result<u8, &'static str> {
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

//! A half-duplex FIFO: one encoded octet per tick, one packet per frame.
use super::*;

#[path = "../support/ordered_receiver.rs"]
mod framing;

const REQUEST: u8 = 3;
const ADDRESS: Address = Address {
    epoch: 126,
    tick: -32,
};
const CHANGE: usize = 100;
const RETURN: usize = 200;
const TIGHT: usize = 135;
const RELAXED: usize = 190;
const CONTRAST: i64 = -300;
const ABSOLUTE: i64 = 110;
const BULK: &[u8] = &[framing::ESC, framing::END];

type Verdict = Option<[bool; 3]>;

impl Capture {
    fn release(&self, request: &[u8], address: Address, permit: bool) -> Option<&[u8]> {
        if permit && matches!(unpack(request, address), Ok((REQUEST, []))) {
            self.retained.as_deref()
        } else {
            None
        }
    }
}

#[derive(Default, Debug)]
struct Bill {
    // background, opening, request, reply (including their application stamps)
    packets: [usize; 4],
    framing: usize,
    stuffing: usize,
    wire: usize,
    late: usize,
    after_return: usize,
    drained: usize,
}

#[derive(Default)]
struct Link {
    rx: framing::Receiver,
    bill: Bill,
    wire: Vec<u8>,
}

impl Link {
    fn transfer(
        &mut self,
        part: usize,
        packet: &[u8],
        release: usize,
        due: usize,
    ) -> Result<&[u8]> {
        let id = usize::from(part == 2);
        let start = self.rx.0[id].len();
        self.wire.clear();
        self.wire.reserve(framing::frame_bound(packet.len()));
        framing::encode(&mut self.wire, id, start.try_into()?, packet);
        let n = self.wire.len();
        let b = &mut self.bill;
        b.packets[part] += packet.len();
        b.framing += framing::HEADER + 1;
        b.stuffing += n - packet.len() - framing::HEADER - 1;
        b.wire += n;
        b.drained = b.drained.max(release) + n;
        b.late += n.min(b.drained.saturating_sub(due));
        b.after_return += n.min(b.drained.saturating_sub(RETURN));
        let receipt = self.rx.receive(&mut self.wire.as_slice())?;
        Ok(&self.rx.0[receipt.id][start..receipt.through])
    }
}

fn accept(cache: &mut Option<Values>, bytes: &[u8], address: Address) -> Result<bool> {
    let (tag, body) = unpack(bytes, address)?;
    if tag != B_SUMS {
        return Err("expected three B sums".into());
    }
    let sums = channels::<4>(body)?;
    if cache.is_some() {
        return Ok(false);
    }
    *cache = Some(sums.map(word));
    Ok(true)
}

#[derive(Debug)]
struct Trial {
    answers: [Verdict; 3],
    arrived: [Option<usize>; 2],
    bill: Bill,
}

// Middle request, if any, is revealed at CHANGE. A late first packet
// can help the next question but cannot revise the first verdict.
fn play(
    capture: &Capture,
    address: Address,
    due: Option<usize>,
    ask: bool,
    permit: bool,
) -> Result<Trial> {
    let mut link = Link::default();
    link.transfer(0, BULK, 0, CHANGE)?;
    let packet = link.transfer(1, &capture.packet, 0, CHANGE)?;
    let window = receive(packet, address)?;
    let contrast = window.contrast.map(|n| n >= CONTRAST);
    let arrival = link.bill.drained;
    let mut arrived = [Some(arrival), None];
    let mut answers = [
        (arrival <= CHANGE).then_some(contrast),
        None,
        (arrival <= RETURN).then_some(contrast),
    ];
    if let Some(deadline) = due {
        let mut mean = window.mean.filter(|_| arrival <= deadline);
        if ask {
            let request = link.transfer(2, &header(address, REQUEST), CHANGE, deadline)?;
            if let Some(reply) = capture.release(request, address, permit) {
                let bytes = link.transfer(3, reply, link.bill.drained, deadline)?;
                let mut cache = None;
                accept(&mut cache, bytes, address)?;
                arrived[1] = Some(link.bill.drained);
                if link.bill.drained <= deadline {
                    mean = cache;
                }
            }
        }
        answers[1] = mean.map(|row| row.map(|n| n >= ABSOLUTE));
    }
    Ok(Trial {
        answers,
        arrived,
        bill: link.bill,
    })
}

pub(crate) fn run(mut args: impl Iterator<Item = String>) -> Result<()> {
    let (address, rows) = match (args.next(), args.next(), args.next(), args.next()) {
        (None, None, None, None) => (ADDRESS, generated()),
        (Some(epoch), Some(tick), Some(file), None) => {
            let address = Address::parse(&epoch, &tick)?;
            let rows = slice(BufReader::new(std::fs::File::open(file)?), address.tick)?;
            (address, rows)
        }
        _ => return Err("expected --voltage-link [EPOCH TICK CSV]".into()),
    };
    println!(
        "V1,V2,V3 numerators >= {CONTRAST}/{ABSOLUTE}/{CONTRAST}; contrast by {CHANGE}, return by {RETURN}; packet bytes [bulk, opening, request, reply]"
    );
    for offer in [Offer::Relative, Offer::Upgrade, Offer::Moments, Offer::Raw] {
        let capture = Capture::seal(&rows, address, offer)?;
        let kept = capture.retained.as_ref().map_or(0, Vec::len);
        let ask = matches!(offer, Offer::Upgrade);
        for due in [None, Some(TIGHT), Some(RELAXED)] {
            let r = play(&capture, address, due, ask, true)?;
            println!(
                "{offer:?} retained={kept} mean-by={due:?} arrived={:?} verdicts={:?} {:?}",
                r.arrived, r.answers, r.bill
            );
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "voltage_link_tests.rs"]
mod tests;

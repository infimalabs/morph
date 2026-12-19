use super::*;

pub(super) fn replay(
    desk: &Desk<'_>,
    start: Option<State>,
    log: &[(u8, bool)],
    trace: bool,
) -> frame::Bill {
    replay_with(desk, |_| start, log, trace)
}

fn replay_with(
    desk: &Desk<'_>,
    record: impl Fn(u8) -> Option<State>,
    log: &[(u8, bool)],
    trace: bool,
) -> frame::Bill {
    frame::replay(
        desk,
        log,
        TICKS,
        record,
        (desk.chutes == OLD).then_some('A'),
        trace.then_some(frame::Trace::Menu),
    )
}

// Compare byte padding in one frame per row with a block. Same epoch,
// head, budget and prefix length; row order is shared, not squeezed out.
pub(super) fn block(header: &[u8], codes: [u8; LOGS.len()], width: u32) -> Vec<u8> {
    let mut packet = header[..5].to_vec();
    packet.push(codes.len() as u8);
    let mut bits = 0u32;
    for (i, code) in codes.into_iter().enumerate() {
        assert!(u32::from(code) < 1 << width);
        bits |= u32::from(code) << (i as u32 * width);
    }
    packet.extend_from_slice(&bits.to_le_bytes()[..(LOGS.len() * width as usize).div_ceil(8)]);
    packet
}

fn records(
    desk: &Desk<'_>,
    states: &[State],
    classes: &[usize],
    index: usize,
) -> Result<(), &'static str> {
    let log = &LOGS[index];
    let [journal, masks, _] = frame::send(desk, TICKS, log)?;
    let decided = [b'V', EPOCH, masks[2], masks[3], masks[4], b'A'];
    let compact = seal(classes, index, &masks);
    let native = [
        b'N',
        EPOCH,
        masks[2],
        masks[3],
        masks[4],
        masks[5] | (masks[6] << desk.n()),
    ];
    let joined = from_label(states, classes, &compact, desk.epoch)?;
    let bytes = [
        ("old verdict", decided.len(), None),
        ("menu label", compact.len(), Some(joined)),
        (
            "tight masks",
            native.len(),
            Some(State {
                support: (
                    u128::from(native[5] & 15),
                    u128::from(native[5] >> desk.n()),
                ),
                ..states[index]
            }),
        ),
        (
            "original masks",
            masks.len(),
            Some(frame::receive(desk, &masks)?),
        ),
        (
            "journal",
            journal.len(),
            Some(frame::receive(desk, &journal)?),
        ),
    ];
    for (name, count, state) in bytes {
        println!(
            "  {name:<14} {count} B: {:?}",
            replay(desk, state, log, true)
        );
    }
    // Extra right: read the bin itself, paying one tick at the source.
    let direct = [b'D', desk.epoch, masks[2], masks[3] - 1, masks[4], 0];
    let raw = replay_with(
        desk,
        |bin| {
            let mut packet = direct;
            packet[5] = bin;
            let [b'D', epoch, gap, left, _, rank] = packet else {
                return None;
            };
            (epoch == desk.epoch && rank < desk.n()).then_some(State {
                gap,
                left,
                support: (1 << rank, 0),
            })
        },
        log,
        false,
    );
    println!(
        "  direct rank    {} B + one direct acquisition per parcel: {raw:?}",
        direct.len()
    );
    Ok(())
}

pub(in super::super) fn run(args: &[String]) -> Result<(), &'static str> {
    let [requested] = args else {
        return Err("expected --carousel menu old|split|join");
    };
    let chutes = map(requested)?;
    let states = options();
    let classes = best_partition(&states);
    let desk = desk(chutes);
    let header = frame::send(&desk, TICKS, &LOGS[0])?[1].clone();
    let packed = seal(&classes, 0, &header);
    let masks = states.map(|s| (s.support.0 | (s.support.1 << desk.n())) as u8);
    let labels = std::array::from_fn(|i| seal(&classes, i, &header)[5]);
    let codes = (usize::BITS - (classes.len() - 1).leading_zeros()).max(1);
    let dense = block(&packed, labels, codes);
    let mut raw = header;
    raw[0] = b'N';
    let raw = block(&raw, masks, 2 * u32::from(desk.n()));
    println!(
        "sealed {} policy labels for {} exact supports, {requested} requested",
        classes.len(),
        LOGS.len()
    );
    println!(
        "  common-context block: labels {} B {:?}; exact {} B {:?}",
        dense.len(),
        dense,
        raw.len(),
        raw
    );
    for i in 0..LOGS.len() {
        println!("  journal {i} {:?}, label {}", LOGS[i], labels[i]);
        records(&desk, &states, &classes, i)?;
    }
    Ok(())
}

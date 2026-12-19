use super::*;

// An epoch identifies the public ring, motion right and job. The checkpoint
// channel is trusted; the one faulty bit is a sensor reply, not a wire fault.
fn journal(
    desk: &Desk<'_>,
    log: impl Iterator<Item = (u8, bool)>,
) -> Result<Support, &'static str> {
    let mut support = (desk.all(), desk.all());
    let mut head = 0;
    for (i, (gap, yes)) in log.enumerate() {
        if (i == 0 && gap != 0) || !desk.legal(head, gap) {
            return Err("illegal carousel movement");
        }
        support = desk.answer(support, gap, yes);
        head = gap;
    }
    Ok(support)
}

pub(super) fn send(
    desk: &Desk<'_>,
    left: u8,
    log: &[(u8, bool)],
) -> Result<[Vec<u8>; 3], &'static str> {
    let (live, clean) = journal(desk, log.iter().copied())?;
    let gap = log.last().ok_or("missing first read")?.0;
    let header = |tag| vec![tag, desk.epoch, gap, left, log.len() as u8];
    let mut full = header(b'J');
    full.extend(log.iter().map(|&(g, yes)| g * 2 + u8::from(yes)));
    let mut masks = header(b'M');
    masks.extend([live as u8, clean as u8]);
    // Forget all ranks. Keep only whether any clean explanation remains.
    let fresh = header(if clean == 0 { b'S' } else { b'F' });
    Ok([full, masks, fresh])
}

pub(super) fn receive(desk: &Desk<'_>, bytes: &[u8]) -> Result<State, &'static str> {
    let &[tag, epoch, gap, left, count, ref body @ ..] = bytes else {
        return Err("short carousel header");
    };
    if epoch != desk.epoch || gap >= desk.n() || !(1..=32).contains(&count) || left > 8 {
        return Err("wrong carousel epoch or bounds");
    }
    let all = desk.all();
    let support = match (tag, body) {
        (b'J', rows) if rows.len() == count as usize && rows[count as usize - 1] / 2 == gap => {
            journal(desk, rows.iter().map(|b| (b / 2, b % 2 != 0)))?
        }
        (b'M', &[live, clean]) if clean & !live == 0 && live as u128 <= all => {
            (live.into(), clean.into())
        }
        (b'F', []) => (all, all),
        (b'S', []) => (all, 0),
        _ => return Err("invalid carousel frame"),
    };
    Ok(State { support, gap, left })
}

// Only the referee sees the physical mark and the single damaged tick.
pub(super) fn reply(n: u8, bin: u8, gap: u8, tick: usize, damage: usize) -> bool {
    ((bin + n - gap) % n < n / 2) ^ (tick == damage)
}

#[derive(Default, Debug)]
pub(super) struct Bill {
    pub(super) moves: usize,
    pub(super) parked: usize,
    pub(super) routed: usize,
    pub(super) held: usize,
}

#[derive(Clone, Copy)]
pub(super) enum Trace {
    Frame,
    Menu,
}

pub(super) fn replay(
    desk: &Desk<'_>,
    log: &[(u8, bool)],
    left: u8,
    record: impl Fn(u8) -> Option<State>,
    verdict: Option<char>,
    trace: Option<Trace>,
) -> Bill {
    let mut bill = Bill::default();
    let mut memo = HashMap::new();
    let end = log.len() + usize::from(left);
    for bin in 0..desk.n() {
        // The end index represents no damage to any purchased read.
        for damage in 0..=end {
            if !log
                .iter()
                .enumerate()
                .all(|(i, &(g, y))| reply(desk.n(), bin, g, i, damage) == y)
            {
                continue;
            }
            let Some(mut state) = record(bin) else {
                if let Some(chute) = verdict {
                    assert_eq!(chute as u8, desk.chutes[usize::from(bin)]);
                    bill.routed += 1;
                } else {
                    bill.held += 1;
                }
                continue;
            };
            let mut tick = log.len();
            let show = trace.filter(|_| bill.routed + bill.held == 0);
            loop {
                let (_, command) = desk.solve(state, &mut memo);
                match show {
                    Some(Trace::Frame) => {
                        println!("  gap={} left={} next={command:?}", state.gap, state.left);
                    }
                    Some(Trace::Menu) => {
                        println!(
                            "    head={} ticks={} command={command:?}",
                            state.gap, state.left
                        );
                    }
                    None => {}
                }
                match command {
                    Command::Route(c) => {
                        assert_eq!(c as u8, desk.chutes[bin as usize]);
                        assert!(desk.motion != Motion::Home || state.gap == 0);
                        bill.routed += 1;
                        break;
                    }
                    Command::Hold => {
                        bill.held += 1;
                        break;
                    }
                    Command::Inconsistent => unreachable!("the true bin must survive"),
                    Command::Read(gap) => {
                        assert!(state.left > 0 && desk.legal(state.gap, gap));
                        if state.gap == gap {
                            bill.parked += 1;
                        } else {
                            bill.moves += 1;
                        }
                        let yes = reply(desk.n(), bin, gap, tick, damage);
                        if matches!(show, Some(Trace::Frame)) {
                            println!("  reply={yes}");
                        }
                        state = desk.step(state, gap, yes);
                        tick += 1;
                    }
                }
            }
        }
    }
    bill
}

pub(super) fn compare(desk: &Desk<'_>, left: u8, log: &[(u8, bool)]) -> Result<(), &'static str> {
    for (name, bytes) in ["journal", "masks", "fresh"]
        .into_iter()
        .zip(send(desk, left, log)?)
    {
        let start = receive(desk, &bytes)?;
        if start.support.0 == 0 {
            return Err("inconsistent carousel replies");
        }
        println!("{name}: {} bytes {bytes:?}", bytes.len());
        let Bill {
            moves,
            parked: stationary_reads,
            routed,
            held: missed,
        } = replay(desk, log, left, |_| Some(start), None, Some(Trace::Frame));
        println!(
            "  suffix totals: Bill {{ moves: {moves}, stationary_reads: {stationary_reads}, missed: {missed}, routed: {routed} }}"
        );
    }
    Ok(())
}

use super::wire::{self, Reply, Source, Ticket, Y};
use super::{Command, Phase, Stamp};

pub(super) const GENERATED: &str = "\
7 1 P 0 0 1 4 6 ok@5,ok@5 BAAB\n\
7 2 P 0 0 0 4 6 ok@6 BAAB\n\
7 3 Q 0 1 1 4 6 stale@4,other@5,field@5,nonce@5,ok@6,ok@7 ABA\n\
7 4 Q 0 0 1 4 6 - ABA\n\
7 5 Q 2 0 0 4 6 ok@7 ABA\n\
7 6 Q 2 1 3 - 6 - BA\n\
7 7 P 0 0 1 4 6 denied@5 BA\n\
7 8 Q 0 0 1 4 6 empty@5 ABA\n\
7 9 Q 0 0 1 4 6 stale@5 ABA\n";

#[derive(Clone, Copy)]
enum Route {
    OnTimeOrLate,
    Stale,
    Other,
    Field,
    Nonce,
    Empty,
    Denied,
}

pub(super) struct Delivery {
    pub(super) arrival: u8,
    route: Route,
}

impl Delivery {
    pub(super) fn reply(&self, source: &Source, ticket: Ticket) -> Reply {
        let mut reply = source.serve(ticket, !matches!(self.route, Route::Denied));
        match self.route {
            Route::OnTimeOrLate | Route::Denied => (),
            Route::Stale => reply[0] = reply[0].wrapping_add(1),
            Route::Other => reply[1] = reply[1].wrapping_add(1),
            Route::Nonce => reply[2] = reply[2].wrapping_add(1),
            Route::Field => reply[3] ^= Y,
            Route::Empty => reply[4] = wire::EMPTY,
        }
        reply
    }
}

pub(super) struct Slot {
    pub(super) at: u8,
    pub(super) command: usize,
}

pub(super) struct Case {
    pub(super) stamp: Stamp,
    pub(super) phase: Phase,
    pub(super) word: [u8; 3],
    pub(super) handover: Option<u8>,
    pub(super) issue: u8,
    pub(super) delivery: Vec<Delivery>,
    pub(super) commands: Vec<Command>,
    pub(super) schedule: Vec<Slot>,
}

impl Case {
    pub(super) fn slot(&self, index: usize) -> Option<(u8, usize)> {
        if self.schedule.is_empty() {
            self.commands.get(index).map(|_| (self.issue, index))
        } else {
            self.schedule.get(index).map(|slot| (slot.at, slot.command))
        }
    }
}

fn deliveries(raw: &str, handover: Option<u8>) -> Result<Vec<Delivery>, &'static str> {
    if raw == "-" {
        return Ok(Vec::new());
    }
    let handover = handover.ok_or("reply without a handover request")?;
    let mut result = Vec::new();
    for item in raw.split(',') {
        let (route, at) = item.split_once('@').ok_or("expected reply@tick")?;
        let arrival = at.parse().map_err(|_| "invalid arrival tick")?;
        if arrival < handover {
            return Err("reply before request");
        }
        let route = match route {
            "ok" => Route::OnTimeOrLate,
            "stale" => Route::Stale,
            "other" => Route::Other,
            "field" => Route::Field,
            "nonce" => Route::Nonce,
            "empty" => Route::Empty,
            "denied" => Route::Denied,
            _ => return Err("unknown reply kind"),
        };
        result.push(Delivery { arrival, route });
    }
    result.sort_by_key(|d| d.arrival);
    Ok(result)
}

fn command(c: u8) -> Result<Command, &'static str> {
    match c {
        b'A' => Ok(Command::A),
        b'B' => Ok(Command::B),
        _ => Err("commands must be A or B"),
    }
}

fn commands(raw: &str, issue: u8) -> Result<(Vec<Command>, Vec<Slot>), &'static str> {
    if !raw.contains('@') {
        return Ok((
            raw.bytes().map(command).collect::<Result<_, _>>()?,
            Vec::new(),
        ));
    }
    let mut commands = Vec::new();
    let mut schedule = Vec::new();
    let mut previous = None;
    for item in raw.split(',') {
        let (name, times) = item.split_once('@').ok_or("expected command@tick")?;
        let &[c] = name.as_bytes() else {
            return Err("commands must be A or B");
        };
        let index = commands.len();
        commands.push(command(c)?);
        for time in times.split('+') {
            let at = time.parse().map_err(|_| "invalid slot tick")?;
            if !previous.map_or(at == issue, |p| p < at) {
                return Err("slots must start at issue and increase strictly");
            }
            previous = Some(at);
            schedule.push(Slot { at, command: index });
        }
    }
    Ok((commands, schedule))
}

fn case(line: &str) -> Result<Case, &'static str> {
    let fields: Vec<_> = line.split_whitespace().collect();
    let &[epoch, id, phase, x, y, z, handover, issue, reply, commands] = fields.as_slice() else {
        return Err("expected EPOCH ID P|Q X Y Z HANDOVER ISSUE REPLIES COMMANDS");
    };
    let stamp = [epoch, id].map(str::parse);
    let [Ok(epoch), Ok(id)] = stamp else {
        return Err("invalid checkpoint stamp");
    };
    let phase = match phase {
        "P" => Phase::P,
        "Q" => Phase::Q,
        _ => return Err("phase must be P or Q"),
    };
    let [Ok(x), Ok(y), Ok(z)] = [x, y, z].map(str::parse) else {
        return Err("coordinates must be residues 0..3");
    };
    if [x, y, z].into_iter().any(|n| n >= 4) {
        return Err("coordinates must be residues 0..3");
    }
    let issue: u8 = issue.parse().map_err(|_| "invalid issue tick")?;
    let handover = if handover == "-" {
        None
    } else {
        Some(handover.parse().map_err(|_| "invalid handover tick")?)
    };
    if handover.is_some_and(|t| t > issue) {
        return Err("handover after issue");
    }
    let (commands, schedule) = self::commands(commands, issue)?;
    Ok(Case {
        stamp: [epoch, id],
        phase,
        word: [x, y, z],
        handover,
        issue,
        delivery: deliveries(reply, handover)?,
        commands,
        schedule,
    })
}

pub(super) fn parse(text: &str) -> Result<Vec<Case>, String> {
    let cases: Vec<_> = text
        .lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let data = line.split('#').next().unwrap().trim();
            (!data.is_empty()).then(|| case(data).map_err(|err| format!("line {}: {err}", i + 1)))
        })
        .collect::<Result<_, _>>()?;
    if cases.is_empty() {
        return Err("no checkpoints in tape".into());
    }
    Ok(cases)
}

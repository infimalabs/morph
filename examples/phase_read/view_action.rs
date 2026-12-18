//! Pick another certified view, not another copy of an exact alias.
#[path = "view_words.rs"]
mod geometry;
use geometry::{
    ALL, DIRECTIONS, Direction, MENU, MODES, Mask, Mode, RadiusSq, SMALL, TANGENCY, Word, disk,
    support, words,
};

const EPOCH: u8 = 7;
const ISSUE: u8 = 1;
const DEADLINE: u8 = 2;
const HOLD: u8 = 7;
const WRONG: u8 = 16;
const HEADER: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Goal {
    Opening,
    Changed,
}

impl Goal {
    fn side(self, [x, y, z]: Direction) -> bool {
        match self {
            Self::Opening => z == 0,
            Self::Changed => x > y,
        }
    }

    fn sides(self) -> Mask {
        DIRECTIONS
            .iter()
            .enumerate()
            .fold(0, |set, (i, &p)| set | (u8::from(self.side(p)) << i))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Port {
    Open,
    Late,
    Denied,
    Dark,
    Touch,
}

struct Case {
    name: &'static str,
    direction: Direction,
    goal: Goal,
    port: Port,
}

const CASES: [Case; 8] = [
    Case {
        name: "steady",
        direction: DIRECTIONS[0],
        goal: Goal::Opening,
        port: Port::Open,
    },
    Case {
        name: "changed-left",
        direction: DIRECTIONS[0],
        goal: Goal::Changed,
        port: Port::Open,
    },
    Case {
        name: "changed-right",
        direction: DIRECTIONS[1],
        goal: Goal::Changed,
        port: Port::Open,
    },
    Case {
        name: "late",
        direction: DIRECTIONS[0],
        goal: Goal::Changed,
        port: Port::Late,
    },
    Case {
        name: "denied",
        direction: DIRECTIONS[0],
        goal: Goal::Changed,
        port: Port::Denied,
    },
    Case {
        name: "dark",
        direction: DIRECTIONS[0],
        goal: Goal::Changed,
        port: Port::Dark,
    },
    Case {
        name: "boundary",
        direction: DIRECTIONS[0],
        goal: Goal::Changed,
        port: Port::Touch,
    },
    Case {
        name: "already-separated",
        direction: DIRECTIONS[2],
        goal: Goal::Changed,
        port: Port::Open,
    },
];

#[derive(Clone, Copy)]
struct Rights {
    alternate: bool,
    radius: RadiusSq,
}

impl Rights {
    fn allows(self, mode: Mode) -> bool {
        self.alternate || mode != Mode::Alternate
    }
}

impl Case {
    fn rights(&self) -> Rights {
        Rights {
            alternate: self.port != Port::Denied,
            radius: if self.port == Port::Touch {
                TANGENCY
            } else {
                SMALL
            },
        }
    }

    fn expose(&self, request: Request) -> Packet {
        let mode = request.mode;
        let alternate = mode == Mode::Alternate;
        let word = match mode.form() {
            None => Word::Vector(self.direction),
            Some(_) if alternate && self.port == Port::Dark => Word::Dark,
            Some(_) if alternate && self.port == Port::Touch => mode.encode([5, 5]),
            Some(form) => mode.encode(disk(form, self.direction).0),
        };
        let arrival = if mode == Mode::Opening {
            0
        } else {
            DEADLINE + u8::from(alternate && self.port == Port::Late)
        };
        Packet::encode(request, word, arrival)
    }
}

#[derive(Clone, Copy)]
struct Request {
    mode: Mode,
    sampled: u8,
}

impl Request {
    fn for_mode(mode: Mode) -> Self {
        Self {
            mode,
            sampled: if mode == Mode::Opening { 0 } else { ISSUE },
        }
    }

    fn stamp(self) -> [u8; HEADER - 1] {
        [
            EPOCH,
            self.sampled,
            u8::from(self.mode != Mode::Opening),
            self.mode.source(),
            self.mode as u8,
        ]
    }
}

struct Packet {
    bytes: [u8; HEADER + 3],
    len: usize,
    arrival: u8,
}

impl Packet {
    fn encode(request: Request, word: Word, arrival: u8) -> Self {
        let mut bytes = [0; HEADER + 3];
        bytes[..HEADER - 1].copy_from_slice(&request.stamp());
        // The tag distinguishes a dark exposure from phase word zero.
        let len = match word {
            Word::Dark => HEADER,
            Word::Phase(bin) => {
                bytes[HEADER - 1] = 1;
                bytes[HEADER] = bin;
                HEADER + 1
            }
            Word::Vector(p) => {
                bytes[HEADER - 1] = 2;
                bytes[HEADER..].copy_from_slice(&p);
                HEADER + p.len()
            }
        };
        Self {
            bytes,
            len,
            arrival,
        }
    }

    fn decode(&self, request: Request) -> Option<(Word, u8)> {
        if self.bytes[..HEADER - 1] != request.stamp() {
            return None;
        }
        match &self.bytes[HEADER - 1..self.len] {
            [0] if request.mode != Mode::Direct => Some((Word::Dark, 0)),
            [1, bin]
                if request.mode != Mode::Direct && (*bin as usize) <= request.mode.cuts().len() =>
            {
                Some((Word::Phase(*bin), request.mode.phase_bits()))
            }
            [2, x, y, z] if request.mode == Mode::Direct => Some((Word::Vector([*x, *y, *z]), 24)),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Side(bool),
    Hold,
    Inconsistent,
}

fn decide(goal: Goal, candidates: Mask) -> Verdict {
    match candidates {
        0 => Verdict::Inconsistent,
        live if live & goal.sides() == live => Verdict::Side(true),
        live if live & goal.sides() == 0 => Verdict::Side(false),
        _ => Verdict::Hold,
    }
}

fn guarantees(mode: Mode, goal: Goal, candidates: Mask, radius: RadiusSq) -> bool {
    if mode == Mode::Direct {
        return true; // Exact vector counts, not a second phase word.
    }
    let mut reply = [0; 2];
    for (i, &p) in DIRECTIONS.iter().enumerate() {
        if candidates & (1 << i) != 0 {
            reply[usize::from(goal.side(p))] |= words(mode, p, radius);
        }
    }
    reply[0] & reply[1] == 0
}

fn choose(goal: Goal, candidates: Mask, rights: Rights) -> Option<Mode> {
    if decide(goal, candidates) != Verdict::Hold {
        return None;
    }
    MENU.into_iter()
        .filter_map(|m| {
            let (read, setup) = m.price();
            (rights.allows(m)
                && read + setup < HOLD
                && guarantees(m, goal, candidates, rights.radius))
            .then_some((read + setup, m as u8))
        })
        .min()
        .map(|(_, index)| MODES[index as usize])
}

#[derive(Clone, Copy)]
enum Policy {
    Hold,
    Buy(Mode),
    Select,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Bill {
    read: u8,
    setup: u8,
    payload_bits: u8,
    bytes: usize,
}

#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    verdict: Verdict,
    chosen: Option<Mode>,
    bill: Bill,
    loss: u8,
}

fn receive(
    candidates: &mut Mask,
    bill: &mut Bill,
    packet: &Packet,
    expected: Request,
    rights: Rights,
    trace: bool,
) {
    bill.bytes += packet.len;
    let reading = packet.decode(expected);
    if let Some((_, bits)) = reading {
        bill.payload_bits += bits;
    }
    let status = if let Some((word, _)) = reading {
        if packet.arrival <= DEADLINE {
            *candidates &= support(expected.mode, word, rights.radius);
            "used"
        } else {
            "late: drain only"
        }
    } else {
        "wrong stamp or word"
    };
    if trace {
        println!(
            "    issue={} arrival={} {:?} source={} bytes={:?} word={:?} {status} candidates={candidates:03b}",
            expected.sampled,
            packet.arrival,
            expected.mode,
            expected.mode.source(),
            &packet.bytes[..packet.len],
            reading.map(|x| x.0)
        );
    }
}

fn run(case: &Case, policy: Policy, trace: bool) -> Outcome {
    let mut bill = Bill::default();
    let rights = case.rights();
    let opening = Request::for_mode(Mode::Opening);
    let mut candidates = ALL;
    receive(
        &mut candidates,
        &mut bill,
        &case.expose(opening),
        opening,
        rights,
        trace,
    );
    let chosen = match policy {
        Policy::Hold => None,
        Policy::Buy(mode) => Some(mode),
        Policy::Select => choose(case.goal, candidates, rights),
    };
    if let Some(mode) = chosen {
        if rights.allows(mode) {
            (bill.read, bill.setup) = mode.price();
            let request = Request::for_mode(mode);
            receive(
                &mut candidates,
                &mut bill,
                &case.expose(request),
                request,
                rights,
                trace,
            );
        } else if trace {
            println!("    issue={ISSUE} {mode:?} denied: no send or charge");
        }
    }
    let verdict = decide(case.goal, candidates);
    let loss = match verdict {
        Verdict::Side(side) if side == case.goal.side(case.direction) => 0,
        Verdict::Side(_) => WRONG,
        Verdict::Hold | Verdict::Inconsistent => HOLD,
    };
    Outcome {
        verdict,
        chosen,
        bill,
        loss,
    }
}

pub(super) fn demo() {
    println!(
        "one retained word, new issue={ISSUE}, deadline={DEADLINE}; hold loss={HOLD}, wrong loss={WRONG}"
    );
    for case in &CASES {
        println!("case {} goal={:?}", case.name, case.goal);
        for (name, policy) in [
            ("existing", Policy::Hold),
            ("same-view precision", Policy::Buy(Mode::Precision)),
            ("near, original width", Policy::Buy(Mode::Near)),
            ("near, higher precision", Policy::Buy(Mode::NearFine)),
            ("alternate", Policy::Buy(Mode::Alternate)),
            ("direct", Policy::Buy(Mode::Direct)),
            ("choose", Policy::Select),
        ] {
            let Outcome {
                verdict,
                bill,
                loss,
                ..
            } = run(case, policy, true);
            println!(
                "  {name}: {verdict:?} total={} loss={loss}, read={} setup={} payload-bits={} delivered-bytes={}",
                loss + bill.read + bill.setup,
                bill.read,
                bill.setup,
                bill.payload_bits,
                bill.bytes
            );
        }
    }
}

#[cfg(test)]
#[path = "view_action_tests.rs"]
mod tests;

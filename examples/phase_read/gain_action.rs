//! Book the exposure before the scene, decide only on delivered counts.
#[path = "gain_words.rs"]
mod words;
use words::{Counts, Kind, Margin, Side, Stamp, decode, decode_side, encode, encode_side, margin};

const OPEN: u8 = 0;
const STROBE: u8 = 1;
const ISSUE: u8 = 2;
const SETTLE: u8 = 3;
const SCENE_SCALE: u16 = 4;
const ROUTE_STEP: i8 = 2;
const BOOK_FEE: u8 = 1;
const PILOT_FEE: u8 = 1;
const FINE_FEE: u8 = 2;
const DIRECT_FEE: u8 = 6;
const COMMAND_FEE: u8 = 1;
const MISS_FEE: u8 = 7;
const WRONG_FEE: u8 = 16;

const OPENING: World = World {
    scene: [8, 2],
    gain: [1, 1],
};
const CHANGED: World = World {
    scene: [3, 4],
    gain: [2, 1],
};
const SAME_SCENE: World = World {
    scene: [6, 4],
    gain: [1, 1],
};

#[derive(Clone, Copy)]
struct World {
    scene: [u16; 2],
    gain: [u16; 2],
}

impl World {
    fn seen(self, fine: bool) -> Counts {
        let [x, y] = self.scene;
        let [gx, gy] = self.gain;
        Counts {
            xy: [x * gx * SCENE_SCALE, y * gy * SCENE_SCALE],
            error: u8::from(!fine),
        }
    }

    fn pilot(self) -> Counts {
        Counts {
            xy: self.gain,
            error: 0,
        }
    }

    // Literal actuator/referee: the load moves on its own before delivery.
    fn drift(self) -> i8 {
        use std::cmp::Ordering::*;
        match self.scene[1].cmp(&self.scene[0]) {
            Less => -ROUTE_STEP,
            Equal => 0,
            Greater => ROUTE_STEP,
        }
    }

    fn direct(self) -> Side {
        match self.drift() {
            d if d < 0 => Side::Below,
            d if d > 0 => Side::Above,
            _ => Side::Tie,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Delivery {
    Ready,
    Late,
    Stale,
    WrongJob,
    Lost,
}

#[derive(Clone, Copy)]
struct Rights {
    reserve: bool,
    pilot: bool,
    fine: bool,
    direct: bool,
    known_zero: bool,
}

const RIGHTS: Rights = Rights {
    reserve: true,
    pilot: true,
    fine: true,
    direct: true,
    known_zero: true,
};
const BASE: Stamp = Stamp {
    job: 17,
    epoch: 1,
    sample: OPEN,
};

#[derive(Clone, Copy)]
struct Case {
    name: &'static str,
    world: World,
    epoch: u8,
    delivery: Delivery,
    rights: Rights,
}

const SWITCH: Case = Case {
    name: "changed gain",
    world: CHANGED,
    epoch: BASE.epoch + 1,
    delivery: Delivery::Ready,
    rights: RIGHTS,
};
const CASES: [Case; 8] = [
    SWITCH,
    Case {
        name: "same exact scene, other side",
        world: SAME_SCENE,
        ..SWITCH
    },
    Case {
        name: "steady clear margin",
        world: OPENING,
        epoch: BASE.epoch,
        ..SWITCH
    },
    Case {
        name: "late pilot",
        delivery: Delivery::Late,
        ..SWITCH
    },
    Case {
        name: "stale pilot",
        delivery: Delivery::Stale,
        ..SWITCH
    },
    Case {
        name: "wrong pilot job",
        delivery: Delivery::WrongJob,
        ..SWITCH
    },
    Case {
        name: "lost pilot",
        delivery: Delivery::Lost,
        ..SWITCH
    },
    Case {
        name: "no pilot booking or trusted side",
        rights: Rights {
            reserve: false,
            direct: false,
            ..RIGHTS
        },
        ..SWITCH
    },
];

#[derive(Clone, Copy, Debug)]
enum Policy {
    Retain,
    Book,
    ReadNow,
    Fine,
    Hold,
    Direct,
}
const POLICIES: [Policy; 6] = [
    Policy::Retain,
    Policy::Book,
    Policy::ReadNow,
    Policy::Fine,
    Policy::Hold,
    Policy::Direct,
];

#[derive(Debug, PartialEq, Eq)]
enum Receipt {
    Accepted(u8),
    Rejected(u8),
    Late(u8),
    Lost,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Bill {
    reservations: u8,
    exposures: u8,
    scene_bytes: usize,
    read_bytes: usize,
    spent: u8,
}

impl Bill {
    fn exposure(&mut self, fee: u8, bytes: usize) {
        self.exposures += 1;
        self.read_bytes += bytes;
        self.spent += fee;
    }
}

#[derive(Debug)]
struct Outcome {
    bill: Bill,
    margin: Option<Margin>,
    verdict: Option<Side>,
    receipt: Option<Receipt>,
    occupied: bool,
    issued: Option<(u8, i8)>,
    settled: (u8, i8),
    loss: u8,
}

fn pilot_receipt(
    case: Case,
    stamp: Stamp,
    booked: bool,
    bill: &mut Bill,
) -> (Option<Counts>, Receipt) {
    let mut sampled = stamp;
    match case.delivery {
        Delivery::Lost => {
            bill.exposure(PILOT_FEE, 0);
            return (None, Receipt::Lost);
        }
        Delivery::Stale => sampled.epoch -= 1,
        Delivery::WrongJob => sampled.job += 1,
        _ => {}
    }
    let bytes = encode(Kind::Pilot, sampled, case.world.pilot());
    bill.exposure(PILOT_FEE, bytes.len());
    let arrived = match case.delivery {
        Delivery::Late => SETTLE,
        _ if booked => STROBE,
        _ => ISSUE,
    };
    if arrived > ISSUE {
        return (None, Receipt::Late(arrived));
    }
    let received = decode(&bytes, Kind::Pilot, stamp);
    let receipt = if received.is_some() {
        Receipt::Accepted(arrived)
    } else {
        Receipt::Rejected(arrived)
    };
    (received, receipt)
}

fn issue(verdict: Option<Side>, occupied: bool) -> Option<(u8, i8)> {
    if occupied {
        return None;
    }
    match verdict? {
        Side::Below => Some((ISSUE, ROUTE_STEP)),
        Side::Above => Some((ISSUE, -ROUTE_STEP)),
        Side::Tie => None,
    }
}

fn replay(case: Case, policy: Policy) -> Outcome {
    // Reservation can see rights, not the subsequent epoch, scene or delivery.
    let rights = case.rights;
    let booked = matches!(policy, Policy::Book) && rights.reserve && rights.pilot;
    let mut bill = Bill::default();
    if booked {
        bill.reservations = 1;
        bill.spent = BOOK_FEE;
    }

    let stamp = Stamp {
        epoch: case.epoch,
        sample: STROBE,
        ..BASE
    };
    let scene = encode(Kind::Scene, stamp, case.world.seen(false));
    bill.scene_bytes = scene.len();
    let mut counts = decode(&scene, Kind::Scene, stamp);
    let opening = encode(Kind::Pilot, BASE, OPENING.pilot());
    let mut pilot = decode(
        &opening,
        Kind::Pilot,
        Stamp {
            sample: OPEN,
            ..stamp
        },
    );
    let mut receipt = None;
    let mut direct = None;
    // The new pilot uses the command slot when ordered at issue, even when lost.
    let occupied = matches!(policy, Policy::ReadNow) && rights.pilot;
    if booked || occupied {
        let (received, status) = pilot_receipt(case, stamp, booked, &mut bill);
        pilot = received.or(pilot);
        receipt = Some(status);
    }
    if matches!(policy, Policy::Fine) && rights.fine {
        let bytes = encode(Kind::Fine, stamp, case.world.seen(true));
        bill.exposure(FINE_FEE, bytes.len());
        counts = decode(&bytes, Kind::Fine, stamp);
        receipt = Some(Receipt::Accepted(ISSUE));
    }
    if matches!(policy, Policy::Direct) && rights.direct {
        let bytes = encode_side(stamp, case.world.direct());
        bill.exposure(DIRECT_FEE, bytes.len());
        direct = decode_side(&bytes, stamp);
        receipt = Some(Receipt::Accepted(ISSUE));
    }
    let margin = counts
        .filter(|_| rights.known_zero)
        .and_then(|scene| margin(scene, pilot));
    let verdict = direct.or_else(|| margin.and_then(Margin::decide));
    let issued = issue(verdict, occupied || matches!(policy, Policy::Hold));
    let settled = (
        SETTLE,
        case.world.drift() + issued.map_or(0, |(_, step)| step),
    );
    bill.spent += COMMAND_FEE * u8::from(issued.is_some());
    let loss = match (settled.1, issued) {
        (0, _) => 0,
        (_, Some(_)) => WRONG_FEE,
        (_, None) => MISS_FEE,
    };
    Outcome {
        bill,
        margin,
        verdict,
        receipt,
        occupied,
        issued,
        settled,
        loss,
    }
}

pub(super) fn demo() {
    let opening = replay(
        Case {
            world: OPENING,
            epoch: BASE.epoch,
            ..SWITCH
        },
        Policy::Retain,
    );
    println!(
        "common opening uses valid calibration: {:?}, issued {:?}, settled {:?}",
        opening.margin, opening.issued, opening.settled
    );
    println!(
        "fees: reserve {BOOK_FEE}, pilot {PILOT_FEE}, fine {FINE_FEE}, trusted side {DIRECT_FEE}, command {COMMAND_FEE}, miss {MISS_FEE}, wrong {WRONG_FEE}; cold gain band 1..=2 on each axis"
    );
    for case in CASES {
        println!("{}:", case.name);
        for policy in POLICIES {
            let out = replay(case, policy);
            let Bill {
                reservations,
                exposures,
                scene_bytes,
                read_bytes,
                spent,
            } = out.bill;
            println!(
                "  {policy:?}: reserve={reservations} exposures={exposures} scene={scene_bytes}B read-through-drain={read_bytes}B receipt={:?} margin={:?} verdict={:?} slot-used={} issued={:?} settled={:?} loss={} total={}",
                out.receipt,
                out.margin,
                out.verdict,
                out.occupied,
                out.issued,
                out.settled,
                out.loss,
                spent + out.loss
            );
        }
    }
}

#[cfg(test)]
#[path = "gain_action_tests.rs"]
mod tests;

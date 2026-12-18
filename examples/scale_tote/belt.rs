use super::{Band, end, field, fit::Gains, io};
use std::ffi::OsStr;
use std::io::Read;

#[path = "../extensible_sensor/diversion.rs"]
mod diversion;
#[path = "belt_input.rs"]
mod input;
#[path = "belt_wire.rs"]
mod wire;
use diversion::{COMMAND_FEE, STEP, SWITCH_FEE, displaced, safe_stroke};
use input::{Case, Delivery, Lane};
use wire::{Capture, Evidence, Load};

type Stamp = [u8; 2]; // exposure, tote
const MASS_MAX: u8 = 4;
const NOMINAL: u8 = 2;
const HANDOFF: u16 = 2;
const BYTES_PER_TICK: usize = 4;
const ADC_READS: u64 = 3;
const HOLD_FEE: u64 = 8;
const WRONG_FEE: u64 = 16;

#[derive(Clone, Copy, Debug)]
enum Policy {
    Hold,
    Verdict,
    Bounds,
    Direct,
}

impl Policy {
    fn encode(self, stamp: Stamp, capture: Capture) -> Vec<u8> {
        match self {
            Self::Hold => Vec::new(),
            Self::Verdict => capture.nominal_frame(stamp, NOMINAL),
            Self::Bounds => capture.bounds_frame(stamp),
            Self::Direct => capture.direct_frame(stamp),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Receipt {
    Accepted,
    Duplicate,
    WrongTote,
    WrongEpoch,
    Late,
    Malformed,
}

// The sealed mailbox belongs to the handoff, not to the running controller.
// A fresh controller gets the same mailbox, not source memory or a new read.
#[derive(Default)]
struct Mailbox(Option<(u16, Evidence)>);

struct Receiver {
    stamp: Stamp,
    mailbox: Mailbox,
}

impl Receiver {
    fn resume(stamp: Stamp, mailbox: Mailbox) -> Self {
        Self { stamp, mailbox }
    }

    fn receive(&mut self, at: u16, by: u16, bytes: &[u8]) -> Receipt {
        let [epoch, tote, payload @ ..] = bytes else {
            return Receipt::Malformed;
        };
        match ([*epoch, *tote], self.stamp) {
            ([epoch, _], [want, _]) if epoch != want => return Receipt::WrongEpoch,
            ([_, tote], [_, want]) if tote != want => return Receipt::WrongTote,
            _ => {}
        }
        if at > by {
            return Receipt::Late;
        }
        if self.mailbox.0.is_some() {
            return Receipt::Duplicate;
        }
        let Some(evidence) = wire::decode(payload) else {
            return Receipt::Malformed;
        };
        self.mailbox.0 = Some((at, evidence));
        Receipt::Accepted
    }

    fn decide(&self, lane: &Lane, centre: u64, deadline: u16, sent: bool) -> Decision {
        if deadline < HANDOFF {
            return Decision::hold(Load::Unknown, deadline);
        }
        let Some((at, evidence)) = self.mailbox.0 else {
            return Decision::hold(Load::Unknown, if sent { deadline } else { HANDOFF });
        };
        let at = at.max(HANDOFF);
        match evidence.query(NOMINAL, lane.limit) {
            Load::Safe => {
                let ends = [-STEP, STEP]
                    .into_iter()
                    .filter_map(|v| displaced(centre, v));
                let Some(stroke) = safe_stroke(ends, &lane.window, true) else {
                    return Decision::hold(Load::Safe, at);
                };
                Decision {
                    action: Action::Release(stroke),
                    load: Load::Safe,
                    at,
                }
            }
            Load::Over => Decision {
                action: Action::Reject,
                load: Load::Over,
                at,
            },
            load => Decision::hold(load, at),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Action {
    Hold,
    Reject,
    Release(i64),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Decision {
    action: Action,
    load: Load,
    at: u16,
}

impl Decision {
    fn hold(load: Load, at: u16) -> Self {
        Self {
            action: Action::Hold,
            load,
            at,
        }
    }
}

#[derive(Debug)]
struct Transport {
    bytes: usize,
    first: u16,
    drain: u16,
    delivered: [Option<(u16, Receipt)>; 2],
}

fn deliver(case: &Case, policy: Policy) -> (Receiver, Transport) {
    let mut bytes = policy.encode(case.stamp, case.capture);
    let mut receiver = Receiver::resume(case.stamp, Mailbox::default());
    let mut transport = Transport {
        bytes: 0,
        first: 0,
        drain: 0,
        delivered: [None; 2],
    };
    if bytes.is_empty() {
        return (receiver, transport);
    }
    match case.delivery {
        Delivery::WrongEpoch => bytes[0] = bytes[0].wrapping_add(1),
        Delivery::WrongTote => bytes[1] = bytes[1].wrapping_add(1),
        _ => {}
    }
    let transmit = bytes.len().div_ceil(BYTES_PER_TICK) as u16;
    let copies = 1 + usize::from(matches!(case.delivery, Delivery::Duplicate));
    transport.first = case.delay + transmit;
    let mut restarted = !case.restart;
    for reply in transport.delivered.iter_mut().take(copies) {
        transport.drain = if transport.bytes == 0 {
            transport.first
        } else {
            transport.drain + transmit
        };
        transport.bytes += bytes.len();
        if !restarted && transport.drain > HANDOFF {
            receiver = Receiver::resume(case.stamp, receiver.mailbox);
            restarted = true;
        }
        *reply = Some((
            transport.drain,
            receiver.receive(transport.drain, case.deadline, &bytes),
        ));
    }
    if !restarted {
        receiver = Receiver::resume(case.stamp, receiver.mailbox);
    }
    (receiver, transport)
}

#[derive(Debug)]
struct Outcome {
    decision: Decision,
    transport: Transport,
    end: u64,
    settled: u16,
    charge: Charge,
}

#[derive(Debug)]
struct Charge {
    read: u64,
    payload: u64,
    wait: u64,
    tail: u64,
    stroke: u64,
    loss: u64,
}

impl Charge {
    fn total(&self) -> u64 {
        self.read + self.payload + self.wait + self.tail + self.stroke + self.loss
    }
}

fn replay(case: &Case, policy: Policy) -> Outcome {
    let (receiver, transport) = deliver(case, policy);
    let decision = receiver.decide(&case.lane, case.centre, case.deadline, transport.bytes != 0);
    settle(case, decision, transport)
}

fn settle(case: &Case, decision: Decision, transport: Transport) -> Outcome {
    let stroke = match decision.action {
        Action::Release(dx) => dx,
        _ => 0,
    };
    let end = displaced(displaced(case.centre, case.velocity).unwrap(), stroke).unwrap();
    let settled = decision.at + u16::from(matches!(decision.action, Action::Release(_)));
    let loss = match decision.action {
        Action::Hold => HOLD_FEE,
        Action::Reject if case.mass > case.lane.limit => 0,
        Action::Release(_) if case.mass <= case.lane.limit && case.lane.window.contains(&end) => 0,
        _ => WRONG_FEE,
    };
    let charge = Charge {
        read: ADC_READS,
        payload: transport.bytes as u64,
        wait: u64::from(decision.at),
        tail: u64::from(transport.drain.saturating_sub(settled)),
        stroke: u64::from(stroke != 0) * (COMMAND_FEE + SWITCH_FEE),
        loss,
    };
    Outcome {
        decision,
        transport,
        end,
        settled,
        charge,
    }
}

fn report(cases: &[Case]) {
    for case in cases {
        println!(
            "tote {:?}: lane {:?} limit {} by {} restart={}",
            case.stamp, case.lane.window, case.lane.limit, case.deadline, case.restart
        );
        for policy in [
            Policy::Hold,
            Policy::Verdict,
            Policy::Bounds,
            Policy::Direct,
        ] {
            let out = replay(case, policy);
            println!(
                "  {policy:?}: {:?} load={:?} issue={} receipts={:?} actual-mass={} end={} settled={} drain={} charge={:?} bill={}",
                out.decision.action,
                out.decision.load,
                out.decision.at,
                out.transport.delivered,
                case.mass,
                out.end,
                out.settled,
                out.transport.drain.max(out.settled),
                out.charge,
                out.charge.total(),
            );
        }
    }
}

pub(super) fn run(path: Option<&OsStr>) -> Result<(), Box<dyn std::error::Error>> {
    let cases = match path {
        None => input::parse(input::DEMO),
        Some(path) if path == "-" => {
            let mut text = String::new();
            io::stdin().lock().read_to_string(&mut text)?;
            input::parse(&text)
        }
        Some(path) => input::parse(&std::fs::read_to_string(path)?),
    }?;
    println!("nominal mass limit {NOMINAL}; mass grid 0..={MASS_MAX}");
    report(&cases);
    Ok(())
}

#[cfg(test)]
#[path = "belt_tests.rs"]
mod tests;

use super::*;
use std::collections::VecDeque;

const RATE: usize = 6;
const RETURN_FROM: u8 = 7;
const REQUEST_FEE: usize = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Policy {
    Hold,
    Open,
    Shield,
    DeliveredOnly,
    AfterDrain,
    Branchwise,
}

#[derive(Clone, Copy)]
pub(super) struct Query {
    pub(super) release: u8,
    pub(super) packet: Packet,
}

pub(super) const fn query(id: u8, cut: u8, release: u8, deadline: u8) -> Query {
    Query {
        release,
        packet: Packet {
            kind: b'Q',
            stamp: STAMP,
            id,
            value: cut,
            deadline,
        },
    }
}

pub(super) const TAPE: [Query; 2] = [query(1, 2, 2, 9), query(2, 3, 4, 11)];

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Frame {
    pub(super) start: u8,
    pub(super) arrival: u8,
    pub(super) wire: Vec<u8>,
}

impl Frame {
    fn new(start: u8, packet: Packet) -> Self {
        let wire = packet.wire();
        let arrival = start + wire.len().div_ceil(RATE) as u8;
        Self {
            start,
            arrival,
            wire,
        }
    }

    pub(super) fn packet(&self) -> Packet {
        Packet::read(&self.wire).unwrap()
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
pub(super) struct Bill {
    pub(super) attempts: usize,
    pub(super) denials: usize,
    pub(super) canceled: usize,
    pub(super) cancel_too_late: usize,
    pub(super) payload: usize,
    pub(super) framing: usize,
    pub(super) busy: u8,
    pub(super) drain: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct ResultLog {
    pub(super) frames: Vec<Frame>,
    pub(super) answered: Vec<(u8, Reply, u8)>,
    pub(super) narrowing: Vec<(u8, Sums)>,
    pub(super) bill: Bill,
}

impl ResultLog {
    fn place(&mut self, now: u8, packet: Packet) -> usize {
        let frame = Frame::new(now, packet);
        self.bill.payload += 1;
        self.bill.framing += frame.wire.len() - 1;
        self.bill.busy += frame.arrival - now;
        self.bill.drain = self.bill.drain.max(frame.arrival);
        self.frames.push(frame);
        self.frames.len() - 1
    }
}

#[derive(Clone, Copy)]
struct Order {
    request: Packet,
    serve: bool,
}

impl Order {
    fn cut(self) -> Option<u8> {
        self.serve.then_some(self.request.value)
    }

    fn reply(self, sum: i16) -> Packet {
        let value = self.cut().map_or(Reply::Refuse, |t| Reply::answer(sum, t));
        Packet {
            kind: b'A',
            value: value as u8,
            ..self.request
        }
    }
}

type Saved = (
    Sums,
    VecDeque<Order>,
    Option<usize>,
    Option<(usize, Order)>,
    usize,
    ResultLog,
);

// Owned checkpoint: request flight, committed replies, evidence and costs all
// survive restart. No receiver obtains the sender's pair from this record.
struct Desk {
    sums: Sums,
    queue: VecDeque<Order>,
    receiving: Option<usize>,
    sending: Option<(usize, Order)>,
    next_query: usize,
    log: ResultLog,
}

impl Desk {
    fn new(pairs: &[[i16; 2]]) -> Self {
        let label = opening(pairs[0]);
        assert!(pairs.iter().all(|&pair| opening(pair) == label));
        let mut log = ResultLog {
            frames: Vec::new(),
            answered: Vec::new(),
            narrowing: Vec::new(),
            bill: Bill::default(),
        };
        let first = log.place(0, label);
        assert_eq!(log.frames[first].packet(), label);
        Self {
            sums: support(pairs),
            queue: VecDeque::new(),
            receiving: None,
            sending: None,
            next_query: 0,
            log,
        }
    }

    fn checkpoint(self) -> Saved {
        (
            self.sums,
            self.queue,
            self.receiving,
            self.sending,
            self.next_query,
            self.log,
        )
    }

    fn restore((sums, queue, receiving, sending, next_query, log): Saved) -> Self {
        Self {
            sums,
            queue,
            receiving,
            sending,
            next_query,
            log,
        }
    }

    fn admit(&mut self, request: Packet, policy: Policy, sealed: i16) {
        let valid = request.kind == b'Q' && request.stamp == STAMP;
        let serve = valid
            && match policy {
                Policy::Shield => safe(
                    self.sums,
                    self.sending
                        .iter()
                        .map(|&(_, o)| o)
                        .chain(self.queue.iter().copied())
                        .filter_map(Order::cut),
                    request.value,
                ),
                Policy::DeliveredOnly => safe(self.sums, [], request.value),
                Policy::Branchwise => {
                    let [no, yes] = splits(self.sums, request.value);
                    let branch = if sealed >= i16::from(request.value) {
                        yes
                    } else {
                        no
                    };
                    branch.count_ones() >= 2
                }
                Policy::Open | Policy::AfterDrain => true,
                Policy::Hold => unreachable!("hold sends no requests"),
            };
        self.log.bill.denials += usize::from(!serve);
        self.queue.push_back(Order { request, serve });
    }

    fn receive(&mut self, now: u8, policy: Policy, sum: i16) {
        if let Some((i, order)) = self
            .sending
            .filter(|&(i, _)| self.log.frames[i].arrival == now)
        {
            let packet = self.log.frames[i].packet();
            let answer = Reply::read(packet.value).unwrap();
            if order.serve {
                self.sums =
                    splits(self.sums, order.request.value)[usize::from(answer == Reply::Yes)];
                self.log.narrowing.push((now, self.sums));
                if now <= packet.deadline {
                    self.log.answered.push((packet.id, answer, now));
                }
            }
            self.sending = None;
        }
        if let Some(i) = self
            .receiving
            .filter(|&i| self.log.frames[i].arrival == now)
        {
            self.admit(self.log.frames[i].packet(), policy, sum);
            self.receiving = None;
        }
    }

    fn cancel(&mut self, id: u8) {
        if let Some(i) = self.queue.iter().position(|o| o.request.id == id) {
            self.queue.remove(i);
            self.log.bill.canceled += 1;
        } else {
            self.log.bill.cancel_too_late += 1;
        }
    }

    fn issue(&mut self, now: u8, query: Query, policy: Policy) {
        let packet = query.packet;
        let [lo, hi] = splits(self.sums, packet.value);
        if packet.stamp == STAMP && (lo == 0 || hi == 0) {
            if now <= packet.deadline {
                let answer = if lo == 0 { Reply::Yes } else { Reply::No };
                self.log.answered.push((packet.id, answer, now));
            }
        } else if policy != Policy::Hold {
            self.log.bill.attempts += 1;
            self.receiving = Some(self.log.place(now, packet));
        }
        self.next_query += 1;
    }
}

fn opening(pair: [i16; 2]) -> Packet {
    let [sum, contrast] = bins(pair);
    Packet {
        kind: b'L',
        stamp: STAMP,
        id: 0,
        value: (sum * super::super::BINS + contrast) as u8,
        deadline: 0,
    }
}

pub(super) fn run(
    pairs: &[[i16; 2]],
    pair: [i16; 2],
    tape: &[Query],
    policy: Policy,
    restart: Option<u8>,
    cancels: &[(u8, u8)],
) -> ResultLog {
    let mut desk = Desk::new(pairs);
    let sum = readings(pair)[0];
    let start = desk.log.bill.drain;
    for now in start..u8::MAX {
        if restart == Some(now) {
            desk = Desk::restore(desk.checkpoint());
        }
        desk.receive(now, policy, sum);
        for &(_, id) in cancels.iter().filter(|&&(at, _)| at == now) {
            desk.cancel(id);
        }
        if desk.receiving.is_none()
            && (policy != Policy::AfterDrain || (desk.sending.is_none() && desk.queue.is_empty()))
            && let Some(&q) = tape.get(desk.next_query).filter(|q| q.release <= now)
        {
            desk.issue(now, q, policy);
        }
        if now >= RETURN_FROM
            && desk.sending.is_none()
            && let Some(order) = desk.queue.pop_front()
        {
            let i = desk.log.place(now, order.reply(sum));
            desk.sending = Some((i, order));
        }
        if desk.next_query == tape.len()
            && desk.receiving.is_none()
            && desk.sending.is_none()
            && desk.queue.is_empty()
        {
            return desk.log;
        }
    }
    unreachable!("finite demonstration tape drains")
}

fn show(name: &str, log: ResultLog) {
    println!(
        "{name}: usable={:?}, delivered support masks={:?}",
        log.answered, log.narrowing
    );
    for frame in &log.frames {
        println!(
            "  {}..{} {:?} wire={:02x?}",
            frame.start,
            frame.arrival,
            frame.packet(),
            frame.wire
        );
    }
    let b = log.bill;
    println!(
        "  wire={} (payload={} framing={}) attempts={} (fee={}) denials={} canceled={} too-late={} busy={} drain={}",
        b.payload + b.framing,
        b.payload,
        b.framing,
        b.attempts,
        b.attempts * REQUEST_FEE,
        b.denials,
        b.canceled,
        b.cancel_too_late,
        b.busy,
        b.drain
    );
}

pub(super) fn demo() {
    let pair = [1, 1];
    for (name, policy) in [
        ("hold", Policy::Hold),
        ("unshielded", Policy::Open),
        ("delivered-only guard", Policy::DeliveredOnly),
        ("shield", Policy::Shield),
        ("unshielded after drain", Policy::AfterDrain),
    ] {
        show(name, run(&PAIRS, pair, &TAPE, policy, Some(8), &[]));
    }
    show(
        "shield, other branch",
        run(&PAIRS, [0, 0], &TAPE, Policy::Shield, None, &[]),
    );
    show(
        "shield, cancel before issue vs too late",
        run(
            &PAIRS,
            pair,
            &[TAPE[0], query(2, 4, 4, 11)],
            Policy::Shield,
            Some(8),
            &[(8, 2), (8, 1)],
        ),
    );
    show(
        "steady answer from public label",
        run(
            &PAIRS,
            pair,
            &[query(1, 6, 2, 2)],
            Policy::Shield,
            None,
            &[],
        ),
    );
    show(
        "unsafe: observable refusal",
        run(
            &PAIRS[..4],
            [0, 0],
            &[query(1, 1, 2, 9)],
            Policy::Branchwise,
            None,
            &[],
        ),
    );
    let [x, y] = pair.map(|v| (v + super::super::M) as u8);
    let native = Frame::new(
        0,
        Packet {
            kind: b'X',
            value: x * (2 * super::super::M + 1) as u8 + y,
            ..opening(pair)
        },
    );
    println!(
        "separately authorized native pair reference: {} B, {} turns, not legal for the threshold-only client",
        native.wire.len(),
        native.arrival
    );
}

//! Offline aligned-tick replay. Payload and dated rights have separate lifetimes.

#[path = "dated_headroom/menus.rs"]
mod menus;

const BLOCK: usize = 8;
const HALF: usize = 2 * BLOCK;
const CAP: usize = 10;
const A: usize = 0;
const B: usize = 1;

fn byte(owner: usize, offset: usize) -> u8 {
    (HALF * owner + offset % HALF) as u8
}

struct Record {
    original: Option<Box<[u8; 2 * HALF]>>,
    copy: Option<Box<[u8; HALF]>>,
}

impl Record {
    fn new(owner: usize) -> Self {
        Self {
            original: Some(Box::new(std::array::from_fn(|i| byte(owner, i)))),
            copy: None,
        }
    }

    fn begin(&mut self) -> bool {
        let Some(original) = &self.original else {
            return false;
        };
        if self.copy.is_some() {
            return false;
        }
        let mut copy = Box::new([0; HALF]);
        copy.copy_from_slice(&original[..HALF]);
        self.copy = Some(copy);
        true
    }

    fn finish(&mut self) -> bool {
        let original = self.original.as_ref().unwrap();
        let copy = self.copy.as_ref().unwrap();
        // Compare two slices against the one replacement; no reconstruction buffer.
        if original[..HALF] == copy[..] && original[HALF..] == copy[..] {
            self.original = None;
            true
        } else {
            self.copy = None;
            false
        }
    }

    fn busy(&self) -> bool {
        self.original.is_some() && self.copy.is_some()
    }

    fn bytes(&self) -> usize {
        self.original.as_ref().map_or(0, |p| p.len()) + self.copy.as_ref().map_or(0, |p| p.len())
    }

    fn matches(&self, expected: impl Fn(usize) -> u8) -> bool {
        if let Some(original) = &self.original {
            return original.iter().enumerate().all(|(i, &b)| b == expected(i));
        }
        let copy = self.copy.as_ref().unwrap();
        (0..2 * HALF).all(|i| copy[i % HALF] == expected(i))
    }
}

type Buffers = [Record; 2];

fn buffers() -> Buffers {
    [Record::new(A), Record::new(B)]
}

fn blocks(payload: &Buffers) -> usize {
    payload.iter().map(Record::bytes).sum::<usize>() / BLOCK
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ticket {
    tick: usize,
    owner: usize,
    generation: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Released(Ticket);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Right {
    Issued,
    Withdrawing,
    Fenced,
}

struct Slot {
    ticket: Ticket,
    right: Right,
}

// Saved metadata: no copies of payload, no completion inferred from intent.
struct Ledger {
    tick: usize,
    slots: Vec<Slot>,
}

impl Ledger {
    fn new(owners: &[usize]) -> Self {
        let slots = owners
            .iter()
            .enumerate()
            .map(|(i, &owner)| Slot {
                ticket: Ticket {
                    tick: i + 1,
                    owner,
                    generation: 0,
                },
                right: Right::Issued,
            })
            .collect();
        Self { tick: 1, slots }
    }
}

struct Run<'a> {
    ledger: &'a mut Ledger,
    payload: &'a mut Buffers,
}

impl Run<'_> {
    fn open<'a>(ledger: &'a mut Ledger, payload: &'a mut Buffers) -> Run<'a> {
        Run { ledger, payload }
    }

    fn request_move(&mut self, ticket: Ticket) -> bool {
        let slot = &mut self.ledger.slots[ticket.tick - 1];
        if ticket.tick < self.ledger.tick || slot.ticket != ticket || slot.right != Right::Issued {
            return false;
        }
        slot.right = Right::Withdrawing;
        true
    }

    fn withdraw(&mut self, ticket: Ticket) -> Option<Released> {
        let slot = &mut self.ledger.slots[ticket.tick - 1];
        if slot.ticket != ticket || slot.right == Right::Issued {
            return None;
        }
        slot.right = Right::Fenced;
        // No fresh start after the fence. The old attempt may still be live.
        if ticket.tick == self.ledger.tick && self.payload[ticket.owner].busy() {
            return None;
        }
        Some(Released(ticket))
    }

    fn confirm(&mut self, Released(ticket): Released) -> Option<Ticket> {
        let slot = &mut self.ledger.slots[ticket.tick - 1];
        if slot.ticket != ticket || slot.right != Right::Fenced || ticket.tick < self.ledger.tick {
            return None;
        }
        slot.ticket = Ticket {
            owner: 1 - ticket.owner,
            generation: ticket.generation.checked_add(1).unwrap(),
            ..ticket
        };
        slot.right = Right::Issued;
        Some(slot.ticket)
    }

    fn start(&mut self, ticket: Ticket) -> bool {
        let slot = &self.ledger.slots[ticket.tick - 1];
        if ticket.tick != self.ledger.tick || slot.ticket != ticket || slot.right == Right::Fenced {
            return false;
        }
        self.payload[ticket.owner].begin()
    }

    fn advance(&mut self) -> bool {
        if self.payload.iter().any(Record::busy) {
            return false;
        }
        self.ledger.tick += 1;
        true
    }

    fn check(&self, expected_blocks: usize) {
        assert_eq!(blocks(self.payload), expected_blocks);
        assert!(expected_blocks <= CAP);
        for (owner, record) in self.payload.iter().enumerate() {
            assert!(record.matches(|i| byte(owner, i)));
        }
    }
}

#[test]
fn dated_headroom_waits_for_the_right_receipt_not_the_whole_worker() {
    let mut ledger = Ledger::new(&[A, A, B]);
    let [first, moved, last] = std::array::from_fn(|i| ledger.slots[i].ticket);
    let mut payload = buffers();
    let receipt = {
        let mut run = Run::open(&mut ledger, &mut payload);
        run.check(8);
        assert!(run.request_move(moved));
        run.check(8);
        assert!(run.start(first)); // unrelated choice still executable
        run.check(10);
        let receipt = run.withdraw(moved).unwrap();
        // Fencing tick two need not drain tick one's copy.
        assert!(!run.advance());
        run.check(10);
        assert!(run.payload[A].finish());
        run.check(6);
        assert!(run.advance());
        receipt
    };
    // Restart the runner using the retained book and the same live buffers.
    let mut run = Run::open(&mut ledger, &mut payload);
    run.check(6);
    assert!(!run.start(moved)); // the fence survives the runner
    let fresh = run.confirm(receipt).unwrap();
    assert_eq!(fresh.owner, B);
    assert_eq!(run.confirm(receipt), None); // duplicate after delivery
    run.check(6);
    assert!(run.start(fresh));
    run.check(8);
    assert!(run.payload[B].finish());
    assert!(run.advance());
    assert!(!run.start(last)); // already verified and retired
    assert!(run.advance());
    run.check(4);
}

#[test]
fn dated_headroom_keeps_lost_in_flight_and_stale_grants_distinct() {
    let mut ledger = Ledger::new(&[A, A, B]);
    let old = ledger.slots[1].ticket;
    let last = ledger.slots[2].ticket;
    let mut payload = buffers();
    let mut run = Run::open(&mut ledger, &mut payload);
    assert!(run.request_move(old));
    assert!(run.advance());
    assert!(run.start(old)); // notice has not reached A; the old grant is live
    run.check(10);
    assert_eq!(run.withdraw(old), None);
    assert!(!run.advance());
    run.check(10);
    assert!(run.payload[A].finish());
    run.check(6);
    let receipt = run.withdraw(old).unwrap();
    assert_eq!(run.withdraw(old), Some(receipt)); // duplicate delivery before confirmation
    assert!(run.advance()); // receipt for tick two is lost until tick three
    assert_eq!(run.confirm(receipt), None); // expired; no resurrected tick two
    assert!(run.start(last));
    run.check(8);
    assert!(run.payload[B].finish());
    assert!(run.advance());
    run.check(4);

    let mut ledger = Ledger::new(&[A, A, B]);
    let old = ledger.slots[1].ticket;
    let mut payload = buffers();
    let mut run = Run::open(&mut ledger, &mut payload);
    assert!(run.request_move(old));
    let released = run.withdraw(old).unwrap();
    let middle = run.confirm(released).unwrap();
    assert!(run.request_move(middle));
    let release_middle = run.withdraw(middle).unwrap();
    assert_eq!(run.confirm(released), None); // old generation, while a new move is pending
    let back = run.confirm(release_middle).unwrap();
    assert!(run.advance());
    assert!(!run.start(old)); // same tick and owner as back, wrong generation
    assert!(run.start(back));
    run.check(10);
    assert!(run.payload[A].finish());
    run.check(6);

    let mut ledger = Ledger::new(&[A, B]);
    let old = ledger.slots[0].ticket;
    let last = ledger.slots[1].ticket;
    let mut payload = buffers();
    let mut run = Run::open(&mut ledger, &mut payload);
    assert!(run.request_move(old));
    let _lost = run.withdraw(old).unwrap();
    assert!(!run.start(old));
    run.check(8);
    assert!(run.advance());
    assert!(run.start(last));
    run.check(10);
    assert!(run.payload[B].finish());
    assert!(run.advance());
    run.check(6); // A's deadline missed: no credit for an imagined replacement
}

#[test]
fn dated_headroom_does_not_credit_a_failed_or_unenforced_release() {
    let mut payload = buffers();
    payload[A].original.as_mut().unwrap()[HALF] ^= 1;
    assert!(payload[A].begin());
    assert_eq!(blocks(&payload), CAP);
    assert!(!payload[A].finish());
    assert_eq!(blocks(&payload), 8);
    assert!(payload[A].matches(|i| byte(A, i) ^ u8::from(i == HALF)));
    assert!(payload[B].matches(|i| byte(B, i)));

    let mut payload = buffers();
    // In either old 12-block grants or a mixed menu acting at tick two,
    // both copies really can coexist. Asking to reduce the cap frees nothing.
    assert!(payload[A].begin());
    assert!(payload[B].begin());
    assert_eq!(blocks(&payload), 12);
    for record in &mut payload {
        assert!(record.finish());
    }
    assert_eq!(blocks(&payload), 4);
}

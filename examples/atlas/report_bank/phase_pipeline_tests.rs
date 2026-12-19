//! One issue per slot. Source stamps survive every payload replacement.
use super::*;

const MAX_SIGNS: usize = 3;
const SOURCES: usize = 3;
const PAYLOADS: usize = 3; // Two signs and one off-alphabet representative.

#[path = "phase_visibility_tests.rs"]
mod visibility;

#[derive(Clone, Copy)]
struct Receipt {
    frame: Frame,
    issued: usize,
    ready: usize,
}

struct Bus {
    meter: Meter,
    cells: Cells,
    source: usize,
    replacement: [u8; MAX_SIGNS],
    lag: usize,
    last: usize,
    paid: [Option<Receipt>; SOURCES * MAX_SIGNS],
}

impl Bus {
    fn new(opening: usize, source: usize, replacement: [u8; MAX_SIGNS], lag: usize) -> Self {
        let mut meter = Meter::independent();
        for id in 0..SOURCES * MAX_SIGNS {
            let sign = id / SOURCES;
            meter.offers[id].span = (sign, sign + 1);
            meter.source[id] = (id % SOURCES) as u8;
        }
        Self {
            meter,
            cells: std::array::from_fn(|i| (opening >> i & 1) as i64),
            source,
            replacement,
            lag,
            last: 0,
            paid: [None; SOURCES * MAX_SIGNS],
        }
    }

    fn issue(&mut self, slot: usize, sign: usize, source: usize) {
        let id = sign * SOURCES + source;
        assert!(slot > self.last && self.paid[id].is_none());
        let mut frame = self.meter.frame(id, &self.cells);
        if usize::from(frame[3]) == self.source {
            frame[6] = self.replacement[sign];
        }
        self.paid[id] = Some(Receipt {
            frame,
            issued: slot,
            ready: slot + self.lag,
        });
        self.last = slot;
    }

    fn reply(&self, sign: usize, source: usize, by: usize) -> Option<u8> {
        let receipt = self.paid[sign * SOURCES + source]?;
        (receipt.ready <= by).then_some(receipt.frame[6])
    }

    // Independent of the routing policy: keep all worlds that can generate
    // the delivered tape by corrupting payloads at at most one source stamp.
    fn products(&self, signs: usize, by: usize) -> u8 {
        let mut products = 0;
        for opening in 0..1_usize << signs {
            let mut disagreeing = 0_u8;
            for receipt in self.paid.iter().flatten().filter(|r| r.ready <= by) {
                let frame = receipt.frame;
                let sign = usize::from(frame[4]);
                if frame[6] != (opening >> sign & 1) as u8 {
                    disagreeing |= 1 << frame[3];
                }
            }
            if disagreeing.count_ones() <= 1 {
                products |= 1 << (opening.count_ones() % 2);
            }
        }
        products
    }

    fn backup_issues(&self) -> usize {
        self.paid
            .iter()
            .flatten()
            .filter(|r| usize::from(r.frame[3]) == C)
            .count()
    }

    fn decide(&self, signs: usize, split: Option<usize>) -> u8 {
        let by = self.last + self.lag;
        if let Some(i) = split {
            let source = if self.reply(i, A, by) == self.reply(i, C, by) {
                A
            } else {
                B
            };
            return (0..signs).fold(0, |product, j| product ^ self.reply(j, source, by).unwrap());
        }
        (0..signs).fold(0, |product, i| {
            let a = self.reply(i, A, by).unwrap();
            let b = self.reply(i, B, by).unwrap();
            let sign = if a == b || self.reply(i, C, by) == Some(a) {
                a
            } else {
                b
            };
            product ^ sign
        })
    }

    fn buy(&mut self, signs: usize, pairs: usize) -> u8 {
        for i in 0..signs {
            self.issue(self.last + 1, i, A);
            self.issue(self.last + 1, i, B);
            if i >= pairs && (pairs == 0 || i + 1 < signs) {
                self.issue(self.last + 1, i, C);
            }
        }
        self.finish(signs, pairs)
    }

    fn finish(&mut self, signs: usize, pairs: usize) -> u8 {
        let mut split = None;
        if pairs > 0 {
            let reserved = (self.last + 1).max(2 * pairs + self.lag + 1);
            split = (0..pairs).find(|&i| {
                self.reply(i, A, reserved - 1).unwrap() != self.reply(i, B, reserved - 1).unwrap()
            });
            if let Some(i) = split {
                self.issue(reserved, i, C);
            } else if pairs < signs {
                self.issue(reserved, signs - 1, C);
            }
        }
        self.decide(signs, split)
    }
}

fn deadline(signs: usize, pairs: usize, lag: usize) -> usize {
    if pairs == 0 {
        SOURCES * signs
    } else {
        (SOURCES * signs - pairs).max(2 * pairs + lag + 1)
    }
}

fn choices(signs: usize, cap: usize) -> impl Iterator<Item = usize> {
    (signs - cap..=signs).filter(move |_| cap > 0)
}

fn optimum(signs: usize, cap: usize, lag: usize) -> Option<usize> {
    choices(signs, cap).map(|r| deadline(signs, r, lag)).min()
}

#[test]
fn phase_purchase_pipeline_replays_every_small_source_tape() {
    for signs in 1..=MAX_SIGNS {
        for lag in 0..=6 {
            for pairs in choices(signs, signs) {
                assert_eq!(
                    worst_pipeline(signs, lag, pairs),
                    deadline(signs, pairs, lag)
                );
            }
        }
    }
}

fn worst_pipeline(signs: usize, lag: usize, pairs: usize) -> usize {
    let mut worst = 0;
    for opening in 0..1_usize << signs {
        for source in A..=C {
            for mut tape in 0..PAYLOADS.pow(signs as u32) {
                let replacement = std::array::from_fn(|_| {
                    let symbol = (tape % PAYLOADS) as u8;
                    tape /= PAYLOADS;
                    symbol
                });
                let mut bus = Bus::new(opening, source, replacement, lag);
                let product = bus.buy(signs, pairs);
                assert_eq!(u32::from(product), opening.count_ones() % 2);
                assert_eq!(bus.products(signs, bus.last + lag), 1 << product);
                assert!(bus.backup_issues() <= (signs - pairs).max(1));
                worst = worst.max(bus.last);
            }
        }
    }
    worst
}

#[test]
fn phase_purchase_pipeline_capacity_changes_the_deadline() {
    let signs = 3;
    let lag = 4;
    assert_eq!(
        [0, 1, 2, 3].map(|cap| optimum(signs, cap, lag)),
        [None, Some(9), Some(8), Some(8)]
    );
    // r=d is the optimal genuine two-wave schedule, but costs the wait.
    assert_eq!(deadline(signs, signs, lag) + lag, 15);
    assert_eq!(deadline(signs, 0, lag) + lag, 13);
    assert_eq!(optimum(signs, signs, 6), Some(9));

    let mut bus = Bus::new(0, B, [1, 0, 0], lag);
    assert_eq!(bus.buy(signs, 1), 0);
    assert_eq!(bus.backup_issues(), 2);
    let last = bus.paid[C].unwrap();
    assert_eq!((last.issued, last.ready), (8, 12));
    assert_eq!(bus.products(signs, last.ready - 1), 0b11);
    assert_eq!(bus.products(signs, last.ready), 0b01);
}

#[test]
fn phase_purchase_pipeline_authenticates_a_source_not_a_payload() {
    // Both A readings lie. Repairing the first split and trusting A on the
    // other coordinate would give product 1. C agrees with B, not with A.
    let mut bus = Bus::new(0, A, [1, 1, 0], 0);
    assert_eq!(bus.buy(2, 2), 0);
    let cutoff = bus.last;
    assert_eq!(bus.reply(0, C, cutoff), bus.reply(0, B, cutoff));
    assert_eq!(bus.reply(1, B, cutoff), Some(0));
    assert_eq!(bus.reply(1, A, cutoff), Some(1));
    assert_eq!(bus.products(2, cutoff), 0b01);

    // If the backup is an A copy, apparent two-out-of-three agreement no
    // longer settles the first sign. The literal stamp referee preserves both.
    let mut aliased = Bus::new(0, A, [1, 0, 0], 0);
    aliased.meter.source[C] = A as u8;
    aliased.issue(1, 0, A);
    aliased.issue(2, 0, B);
    aliased.issue(3, 0, C);
    assert_eq!(aliased.products(1, 2), 0b11);
    assert_eq!(aliased.products(1, 3), 0b11);
}

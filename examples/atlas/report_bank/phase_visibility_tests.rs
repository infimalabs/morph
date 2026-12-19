//! Group actual bus histories by what the public sees, not by the fault label.
use super::*;
use std::collections::BTreeMap;

#[path = "phase_publication_tests.rs"]
mod publication;

const LAG: usize = 4;
const LAST: usize = 8;
const PAIRS: usize = 1;
const STAMPS: usize = MAX_SIGNS * SOURCES;
const X: usize = 0;
const Y: usize = 1;
const Z: usize = 2;
const X_C: u16 = 1 << C;
const ALL_Y: u16 = 0b111 << SOURCES;
const FOUR: u16 = (1 << A) | (1 << B) | (1 << SOURCES) | (1 << (2 * SOURCES));

#[derive(Clone, Copy)]
enum Orders {
    Preset(usize),
    Capped,
    EncodeX,
}

// Change only the order of the two paid z commands. Slot six can use
// the first reply, not the second. The reserved C decision is unchanged.
fn encode_x(bus: &mut Bus) -> u8 {
    for (slot, (sign, source)) in [(X, A), (X, B), (Y, A), (Y, B), (Y, C)]
        .into_iter()
        .enumerate()
    {
        bus.issue(slot + 1, sign, source);
    }
    assert_eq!(bus.reply(X, B, bus.last), None);
    let order = match bus.reply(X, A, bus.last).unwrap() {
        0 => [A, B],
        _ => [B, A],
    };
    for source in order {
        bus.issue(bus.last + 1, Z, source);
    }
    bus.finish(MAX_SIGNS, PAIRS)
}

// Index by stamped source/sign ID. Zero denotes no order. Fixed lag makes
// every delivery time recoverable from its issue slot, including the drain.
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
struct Trace {
    slots: [u8; STAMPS],
    product: u8,
    ones: u16,
    invalid: u16,
}

struct Run {
    opening: usize,
    trace: Trace,
    paid: u16,
    honest: bool,
}

fn run(orders: Orders, opening: usize, source: usize, tape: [u8; MAX_SIGNS]) -> Run {
    let mut bus = Bus::new(opening, source, tape, LAG);
    let (signs, product) = match orders {
        Orders::Preset(d) => (d, bus.buy(d, 0)),
        Orders::Capped => (MAX_SIGNS, bus.buy(MAX_SIGNS, PAIRS)),
        Orders::EncodeX => (MAX_SIGNS, encode_x(&mut bus)),
    };
    if !matches!(orders, Orders::Preset(_)) {
        assert_eq!(bus.last, LAST);
        assert_eq!(bus.backup_issues(), 2);
    }
    record(&bus, opening, signs, product)
}

fn record(bus: &Bus, opening: usize, signs: usize, product: u8) -> Run {
    assert_eq!(u32::from(product), opening.count_ones() % 2);
    assert_eq!(bus.products(signs, bus.last + LAG), 1 << product);
    let mut trace = Trace {
        slots: [0; STAMPS],
        product,
        ones: 0,
        invalid: 0,
    };
    let mut paid = 0;
    let mut honest = true;
    for (id, receipt) in bus.paid.iter().enumerate() {
        let Some(r) = receipt else { continue };
        assert_eq!(r.ready, r.issued + LAG);
        trace.slots[id] = r.issued as u8;
        paid |= 1 << id;
        let value = r.frame[6];
        honest &= value == (opening >> (id / SOURCES) & 1) as u8;
        match value {
            0 => (),
            1 => trace.ones |= 1 << id,
            _ => trace.invalid |= 1 << id,
        }
    }
    Run {
        opening,
        trace,
        paid,
        honest,
    }
}

fn runs(orders: Orders, alphabet: usize) -> Vec<Run> {
    let d = match orders {
        Orders::Preset(d) => d,
        _ => MAX_SIGNS,
    };
    let mut runs = Vec::new();
    for opening in 0..1 << d {
        for source in A..=C {
            for mut word in 0..alphabet.pow(d as u32) {
                let tape = std::array::from_fn(|_| {
                    let value = word % alphabet;
                    word /= alphabet;
                    value as u8
                });
                runs.push(run(orders, opening, source, tape));
            }
        }
    }
    runs
}

fn public(mut trace: Trace, mask: u16) -> Trace {
    trace.ones &= mask;
    trace.invalid &= mask;
    trace
}

fn candidates<'a>(runs: impl IntoIterator<Item = &'a Run>, trace: Trace, mask: u16) -> u8 {
    let view = public(trace, mask);
    runs.into_iter()
        .filter(|r| public(r.trace, mask) == view)
        .fold(0, |set, r| set | (1 << r.opening))
}

// Slots determine flag and delivery times for each fixed wait and lag.
// Every prefix is a projection of this key, so its support can only grow.
fn histories<'a>(
    cases: impl Iterator<Item = (&'a Run, u16, u32)>,
) -> BTreeMap<(Trace, u16, u32), u8> {
    let mut groups = BTreeMap::new();
    for (r, mask, certificate) in cases {
        let key = (public(r.trace, mask), mask & r.paid, certificate);
        *groups.entry(key).or_default() |= 1 << r.opening;
    }
    groups
}

fn floor<'a>(cases: impl Iterator<Item = (&'a Run, u16, u32)>) -> u32 {
    histories(cases)
        .values()
        .map(|s| s.count_ones())
        .min()
        .unwrap()
}

fn score(runs: &[Run], mask: u16) -> (u32, u32) {
    let exposed = runs
        .iter()
        .map(|r| (mask & r.paid).count_ones())
        .min()
        .unwrap();
    (exposed, floor(runs.iter().map(|r| (r, mask, 0))))
}

fn best(runs: &[Run], signs: usize) -> u32 {
    (0..1 << (signs * SOURCES))
        .map(|mask| score(runs, mask))
        .filter_map(|(exposed, floor)| (floor >= 2).then_some(exposed))
        .max()
        .unwrap()
}

#[test]
fn phase_purchase_public_masks_depend_on_the_fault_alphabet() {
    let binary = runs(Orders::Capped, 2);
    assert_eq!(score(&binary, 0), (0, 4));
    assert_eq!(score(&binary, FOUR), (4, 2));
    assert_eq!(best(&binary, MAX_SIGNS), 4);
    let arbitrary = runs(Orders::Capped, PAYLOADS);
    assert_eq!(score(&arbitrary, 0), (0, 4));
    assert_eq!(score(&arbitrary, FOUR), (4, 1));
    assert_eq!(score(&arbitrary, ALL_Y), (3, 2));
    assert_eq!(best(&arbitrary, MAX_SIGNS), 3);
    for (signs, private) in [(2, 4), (3, 5)] {
        let bank = runs(Orders::Preset(signs), 2);
        assert_eq!((SOURCES * signs) as u32 - best(&bank, signs), private);
    }
}

#[test]
fn phase_purchase_public_route_and_disputes_can_identify_an_opening() {
    let binary = runs(Orders::Capped, 2);
    // Revealing the backup x is harmless on clean runs: it was not bought.
    let mask = FOUR | X_C;
    assert_eq!(score(&binary, mask), (4, 1));
    for r in binary.iter().filter(|r| r.honest) {
        assert_eq!(r.paid & X_C, 0);
        assert_eq!(candidates(&binary, r.trace, mask).count_ones(), 2);
        assert_eq!(candidates(&binary, r.trace, r.paid), 1 << r.opening);
    }
    let clean = run(Orders::Capped, 0, B, [0; MAX_SIGNS]);
    let split = run(Orders::Capped, 0, B, [1, 1, 0]);
    assert_eq!(clean.trace.slots[Z * SOURCES + C], LAST as u8);
    assert_eq!(split.trace.slots[C], LAST as u8);
    assert_eq!(split.trace.slots[Z * SOURCES + C], 0);
    assert_eq!(candidates(&binary, split.trace, mask), 1);
    assert_eq!(score(&binary, ALL_Y), (3, 2));
    let reordered = runs(Orders::EncodeX, 2);
    assert_eq!(score(&reordered, ALL_Y), (3, 1));
    for (ordinary, encoded) in binary.iter().zip(&reordered) {
        assert_eq!(ordinary.paid, encoded.paid);
        assert_eq!(ordinary.trace.product, encoded.trace.product);
    }
    assert_eq!(candidates(&reordered, clean.trace, ALL_Y), 1);
}

//! A deterministic handoff before a late request and the surviving probe menu.
use super::{A, B, Q, packed, play};
use std::{vec, vec::Vec};

#[path = "branch_probe_record_tests.rs"]
mod branch_probe;

type Mask = u16;
type Branches<'a> = [&'a [Request]; 2];
const EIGHT: Mask = 0xff;

const A_BIT: u8 = 1;
const B_BIT: u8 = 2;
const C_BIT: u8 = 4;
const PARITIES: u8 = A_BIT | B_BIT;

#[derive(Clone, Copy)]
struct Request {
    row: u8,
    probes: Mask,
}

fn elements(mut mask: Mask) -> impl Iterator<Item = u8> {
    core::iter::from_fn(move || {
        let first = mask.trailing_zeros();
        mask &= mask.wrapping_sub(1);
        (first < Mask::BITS).then_some(first as u8)
    })
}

fn bit(row: u8, x: u8) -> bool {
    (row & x).count_ones() & 1 != 0
}

fn keep(cell: Mask, row: u8, value: bool) -> Mask {
    elements(cell)
        .filter(|&x| bit(row, x) == value)
        .fold(0, |mask, x| mask | (1 << x))
}

// Literal Boolean policy search: stop with either constant, or try each
// allowed read and independently settle either possible result. It knows
// nothing about subspaces or the shape of the encoder's cells.
fn answers(cell: Mask, request: Request, reads: u8) -> bool {
    answers_with_floor(cell, request, reads, 1)
}

fn answers_with_floor(cell: Mask, request: Request, reads: u8, floor: u32) -> bool {
    if cell.count_ones() < floor {
        return false;
    }
    let yes = keep(cell, request.row, true);
    yes == 0
        || yes == cell
        || (reads > 0
            && elements(request.probes).any(|probe| {
                let high = keep(cell, probe, true);
                high != 0
                    && high != cell
                    && answers_with_floor(high, request, reads - 1, floor)
                    && answers_with_floor(cell ^ high, request, reads - 1, floor)
            }))
}

// Price each uncovered mask once. Only blocks containing its first point
// can be next; neither their shape nor the grouping of selectors is assumed.
fn fewest_labels(cube: Mask, accepts: &impl Fn(Mask) -> bool) -> Option<u32> {
    let mut blocks = [const { Vec::new() }; Mask::BITS as usize];
    for cell in (1..=cube).filter(|&c| accepts(c)) {
        blocks[cell.trailing_zeros() as usize].push(cell);
    }
    let mut cost = vec![None; usize::from(cube) + 1];
    cost[0] = Some(0);
    for rest in 1..=cube {
        cost[usize::from(rest)] = blocks[rest.trailing_zeros() as usize]
            .iter()
            .filter(|&&c| rest & c == c)
            .filter_map(|&c| cost[usize::from(rest ^ c)])
            .min()
            .map(|n| n + 1);
    }
    cost[usize::from(cube)]
}

fn span_of_differences(cell: Mask) -> Mask {
    let base = cell.trailing_zeros() as u8;
    let mut span = 1;
    for x in elements(cell) {
        for h in elements(span) {
            span |= 1 << (h ^ x ^ base);
        }
    }
    span
}

fn covers(hull: Mask, request: Request) -> bool {
    // Row 0 stands for answering without a read.
    elements(request.probes | 1).any(|p| elements(hull).all(|h| !bit(request.row ^ p, h)))
}

fn check(cube: Mask, requests: &[Request]) -> u32 {
    for cell in 1..=cube {
        let hull = span_of_differences(cell);
        for &r in requests {
            assert_eq!(answers(cell, r, 1), covers(hull, r));
        }
    }
    let hull = (1..=cube)
        .filter(|&h| h & 1 != 0 && span_of_differences(h) == h)
        .filter(|&h| requests.iter().all(|&r| covers(h, r)))
        .max_by_key(|h| h.count_ones())
        .unwrap();
    let labels =
        fewest_labels(cube, &|cell| requests.iter().all(|&r| answers(cell, r, 1))).unwrap();
    assert_eq!(labels * hull.count_ones(), cube.count_ones());

    let mut unseen = cube;
    let mut cosets = 0;
    while unseen != 0 {
        let offset = unseen.trailing_zeros() as u8;
        let cell = elements(hull).fold(0, |mask, h| mask | (1 << (h ^ offset)));
        assert_eq!(unseen & cell, cell);
        assert!(requests.iter().all(|&r| answers(cell, r, 1)));
        unseen ^= cell;
        cosets += 1;
    }
    assert_eq!(cosets, labels);
    labels
}

fn announced(d: u8, faults: u8) -> Vec<Request> {
    (0..1_u8 << d)
        .filter(|lost| lost.count_ones() <= u32::from(faults))
        .flat_map(|lost| {
            let probes = (0..d)
                .filter(|&axis| lost & (1 << axis) == 0)
                .fold(0, |mask, axis| mask | (1 << (1 << axis)));
            (1..1 << d).map(move |row| Request { row, probes })
        })
        .collect()
}

#[test]
fn parity_record_matches_arbitrary_partitions_and_announced_outages() {
    // Every possible menu and request set on two coordinates, not just
    // coordinate probes or all parities. Omit row 0, which is always known.
    for probes in (0..=0b1110).step_by(2) {
        for targets in (0..=0b1110).step_by(2) {
            let requests: Vec<_> = elements(targets)
                .map(|row| Request { row, probes })
                .collect();
            check(0b1111, &requests);
        }
    }
    for d in 1..=3 {
        let points = 1_u32 << d;
        let cube = Mask::MAX >> (Mask::BITS - points);
        for outages in 0..=d {
            let r = (0..=d)
                .rev()
                .find(|&r| (outages + 1) * ((1 << r) - 1) <= d)
                .unwrap();
            assert_eq!(check(cube, &announced(d, outages)), 1 << (d - r));
        }
    }
}

#[test]
fn parity_record_late_outage_can_cost_a_checkpoint_bit() {
    let cube = 0b1111;
    let announced = announced(2, 1);
    assert_eq!(check(cube, &announced), 2);
    // Each coordinate can disappear AFTER the receiver selects its one
    // attempted read. The missing result is independent of the opening.
    // Thus for each attempted read its missing branch needs a no-read answer.
    let probes = (1 << A_BIT) | (1 << B_BIT);
    let slots = [1 << A_BIT, 1 << B_BIT];
    let late = fewest_labels(cube, &|cell| {
        (1..=PARITIES).all(|row| {
            elements(probes | 1).any(|chosen| {
                // Row zero is the no-read choice. Test the chosen read
                // against every surviving menu, not one choice per menu.
                slots.iter().all(|survives| {
                    answers(
                        cell,
                        Request {
                            row,
                            probes: survives & (1 << chosen),
                        },
                        1,
                    )
                })
            })
        })
    });
    assert_eq!(late, Some(4));
}

#[test]
fn parity_record_two_reads_need_not_extend_to_the_affine_hull() {
    let graph = 1 | (1 << A_BIT) | (1 << B_BIT) | (1 << (PARITIES | C_BIT));
    let full = span_of_differences(graph);
    let request = Request {
        row: C_BIT,
        probes: (1 << A_BIT) | (1 << B_BIT),
    };
    assert_eq!(full, EIGHT);
    assert!(!answers(graph, request, 1));
    assert!(answers(graph, request, 2));
    assert!(!answers(full, request, 2));
}

#[test]
fn parity_record_sealed_clock_view_preserves_the_first_changed_instruction() {
    // Store the joint opening parity with x=1; keep no raw y or z at the
    // issuer. A seal is a same-opening view, not a live A or B command.
    for y in 0..4 {
        for z in 0..4 {
            let opening = [1, y, z];
            let joint = (y ^ z) & 1;
            for prefix in [&[B][..], &[B, B][..]] {
                let (phase, state) = play(opening, prefix, |r| assert_eq!(r, 1));
                assert!(matches!(phase, Q));
                let literal = super::tick(true, phase, A, state).unwrap().1;
                if prefix.len() == 1 {
                    assert_eq!(literal, 1 + 2 * joint);
                } else {
                    for opening_y in [y & 1, joint ^ (z & 1)] {
                        assert_eq!(literal, 1 + 2 * opening_y);
                    }
                    let alternative = [1, y ^ 1, z ^ 1];
                    let (_, other) = play(alternative, prefix, |r| assert_eq!(r, 1));
                    assert_ne!(literal, super::tick(true, Q, A, other).unwrap().1);
                    // Live read of y now executes A, not a free read. This
                    // fixed four-tick diagnostic restores the phase/record.
                    let mut readings = Vec::new();
                    let (after_phase, after) = play(state, &[A, A, B, B], |r| readings.push(r));
                    assert_eq!(readings, [literal, 1, 1, 1]);
                    assert!(matches!(after_phase, Q));
                    assert_eq!(packed(true, Q, after), packed(true, Q, state));
                }
            }
        }
    }
}

fn selector_serves(cell: Mask, branches: Branches, floor: u32) -> bool {
    branches
        .into_iter()
        .enumerate()
        .all(|(selector, requests)| {
            let slice = keep(cell, A_BIT, selector != 0);
            slice == 0
                || (slice.count_ones() >= floor
                    && requests
                        .iter()
                        .all(|&r| answers_with_floor(slice, r, 1, floor)))
        })
}

// A single affine encoder partitions the cube into translates of one kernel.
// Try every kernel, and judge each translate by its actual Boolean traces.
fn fewest_parallel_labels(cube: Mask, accepts: &impl Fn(Mask) -> bool) -> Option<u32> {
    (1..=cube)
        .filter(|&h| h & 1 != 0 && h.count_ones().is_power_of_two() && span_of_differences(h) == h)
        .filter(|&kernel| {
            elements(cube)
                .all(|point| accepts(elements(kernel).fold(0, |cell, h| cell | (1 << (point ^ h)))))
        })
        .map(|kernel| cube.count_ones() / kernel.count_ones())
        .min()
}

fn affine(cell: Mask) -> bool {
    cell.count_ones().is_power_of_two()
        && cell.count_ones() == span_of_differences(cell).count_ones()
}

fn prices(cube: Mask, branches: Branches, floor: u32) -> [Option<u32>; 3] {
    let legal = |cell| selector_serves(cell, branches, floor);
    [
        fewest_labels(cube, &legal),
        fewest_labels(cube, &|c| affine(c) && legal(c)),
        fewest_parallel_labels(cube, &legal),
    ]
}

const READ_Y: Request = Request {
    row: B_BIT,
    probes: 0,
};
const READ_Z: Request = Request {
    row: C_BIT,
    probes: 0,
};

#[test]
fn parity_record_selector_separates_three_encoder_classes() {
    let branches: Branches = [&[READ_Y], &[READ_Z]];
    assert_eq!(prices(EIGHT, branches, 1), [Some(2), Some(4), Some(4)]);
    assert_eq!(prices(EIGHT, branches, 2), [Some(2), Some(4), None]);
}

#[test]
fn parity_record_selector_unequal_menus_price_the_public_reply() {
    let w = Request { row: 8, probes: 0 };
    let quote = |last, floor| prices(Mask::MAX, [&[READ_Y], &[READ_Z, last]], floor);
    assert_eq!(quote(w, 1), [Some(4), Some(6), Some(8)]);
    let xor = Request {
        probes: 1 << (B_BIT | w.row),
        ..w
    };
    assert_eq!(quote(xor, 1), [Some(4); 3]);
    for last in [w, xor] {
        assert_eq!(quote(last, 2), [Some(4), Some(6), None]);
    }
}

#[test]
fn parity_record_selector_xor_repairs_only_exactness() {
    let xor_then_z = Request {
        probes: 1 << (B_BIT | C_BIT),
        ..READ_Z
    };
    let branches: Branches = [&[READ_Y], &[xor_then_z]];
    assert_eq!(prices(EIGHT, branches, 1), [Some(2); 3]);
    assert_eq!(prices(EIGHT, branches, 2), [Some(2), Some(4), None]);
}

#[test]
fn parity_record_selector_without_request_gating_forces_disclosure() {
    let both = [READ_Y, READ_Z];
    let branches = [both.as_slice(); 2];
    assert_eq!(prices(EIGHT, branches, 1), [Some(4); 3]);
    assert_eq!(prices(EIGHT, branches, 2), [None; 3]);
}

//! A deterministic handoff before a late request and the surviving probe menu.
use super::{A, B, Q, packed, play};
use std::vec::Vec;

#[path = "branch_probe_record_tests.rs"]
mod branch_probe;

type Mask = u8;

const A_BIT: u8 = 1;
const B_BIT: u8 = 2;
const C_BIT: u8 = 4;
const PARITIES: u8 = A_BIT | B_BIT;

#[derive(Clone, Copy)]
struct Request {
    row: u8,
    probes: Mask,
}

fn elements(mask: Mask) -> impl Iterator<Item = u8> {
    (0..u8::BITS as u8).filter(move |&i| mask & (1 << i) != 0)
}

fn bit(row: u8, x: u8) -> bool {
    (row & x).count_ones() & 1 != 0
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
    let values = |row| {
        elements(cell)
            .filter(|&x| bit(row, x))
            .fold(0, |mask, x| mask | (1 << x))
    };
    let yes = values(request.row);
    yes == 0
        || yes == cell
        || (reads > 0
            && elements(request.probes).any(|probe| {
                let high = values(probe);
                high != 0
                    && high != cell
                    && answers_with_floor(high, request, reads - 1, floor)
                    && answers_with_floor(cell ^ high, request, reads - 1, floor)
            }))
}

// Exhaust arbitrary set partitions, choosing the next block containing the
// least uncovered point. Non-affine blocks are not filtered out.
fn fewest_labels(uncovered: Mask, accepts: &impl Fn(Mask) -> bool) -> Option<u32> {
    if uncovered == 0 {
        return Some(0);
    }
    let anchor = 1 << uncovered.trailing_zeros();
    let rest = uncovered ^ anchor;
    let mut sub = rest;
    let mut best = None;
    loop {
        let cell = anchor | sub;
        if accepts(cell)
            && let Some(suffix) = fewest_labels(uncovered ^ cell, accepts)
        {
            let count = 1 + suffix;
            best = Some(best.map_or(count, |other: u32| other.min(count)));
        }
        if sub == 0 {
            return best;
        }
        sub = (sub - 1) & rest;
    }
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
        let cube = Mask::MAX >> (u8::BITS - points);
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
    assert_eq!(full, Mask::MAX);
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

fn selector_serves(cell: Mask, branches: [&[Request]; 2], floor: u32) -> bool {
    branches.iter().enumerate().all(|(selector, requests)| {
        let slice = elements(cell)
            .filter(|&point| usize::from(bit(A_BIT, point)) == selector)
            .fold(0, |mask, point| mask | (1 << point));
        slice == 0
            || requests
                .iter()
                .all(|&request| answers_with_floor(slice, request, 1, floor))
    })
}

// A single affine encoder partitions the cube into translates of one kernel.
// Try every kernel, and judge each translate by its actual Boolean traces.
fn fewest_parallel_labels(accepts: &impl Fn(Mask) -> bool) -> Option<u32> {
    let cube = Mask::MAX;
    (1..=cube)
        .filter(|&kernel| kernel & 1 != 0 && span_of_differences(kernel) == kernel)
        .filter(|&kernel| {
            elements(cube)
                .all(|point| accepts(elements(kernel).fold(0, |cell, h| cell | (1 << (point ^ h)))))
        })
        .map(|kernel| cube.count_ones() / kernel.count_ones())
        .min()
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
    let cube = Mask::MAX;
    let branches = [&[READ_Y][..], &[READ_Z][..]];
    let exact = |cell| selector_serves(cell, branches, 1);
    let private = |cell| selector_serves(cell, branches, 2);
    assert_eq!(fewest_labels(cube, &exact), Some(2));
    assert_eq!(fewest_labels(cube, &private), Some(2));
    for floor in [1, 2] {
        assert_eq!(
            fewest_labels(cube, &|cell| {
                cell.count_ones() == span_of_differences(cell).count_ones()
                    && selector_serves(cell, branches, floor)
            }),
            Some(4)
        );
    }
    assert_eq!(fewest_parallel_labels(&exact), Some(4));
    assert_eq!(fewest_parallel_labels(&private), None);
}

#[test]
fn parity_record_selector_xor_repairs_only_exactness() {
    let xor_then_z = Request {
        probes: 1 << (B_BIT | C_BIT),
        ..READ_Z
    };
    let branches = [&[READ_Y][..], &[xor_then_z][..]];
    assert_eq!(
        fewest_parallel_labels(&|cell| selector_serves(cell, branches, 1)),
        Some(2)
    );
    assert_eq!(
        fewest_parallel_labels(&|cell| selector_serves(cell, branches, 2)),
        None
    );
}

#[test]
fn parity_record_selector_without_request_gating_forces_disclosure() {
    let both = [READ_Y, READ_Z];
    let branches = [both.as_slice(); 2];
    assert_eq!(
        fewest_labels(Mask::MAX, &|cell| selector_serves(cell, branches, 1)),
        Some(4)
    );
    assert_eq!(
        fewest_labels(Mask::MAX, &|cell| selector_serves(cell, branches, 2)),
        None
    );
}

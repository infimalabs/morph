//! Both requests remain legal; the first public answer changes the probe menu.
use super::{
    A_BIT as X, B_BIT as Y, Branches, C_BIT as Z, Mask, READ_Z, Request, affine, bit, elements,
    keep, selector_serves,
};

const W: u8 = 8;
const REQUESTS: [u8; 2] = [Y, Z];

const fn read(row: u8, probe: u8) -> Request {
    Request {
        row,
        probes: 1 << probe,
    }
}

const DIRECT: &[Request] = &[read(Y, Y), read(Z, Z)];
const OTHER: &[Request] = &[read(Y, Z), read(Z, Y)];
const BRANCH: Branches = [&[read(Y, Y), READ_Z], OTHER];
const EXTRA_Z: Branches = [DIRECT, OTHER];
const NATIVE: Branches = [DIRECT; 2];

fn mux(opening: u8) -> u8 {
    u8::from(bit(Z, opening) ^ (bit(X, opening) && bit(Y, opening)))
}

fn stored(opening: u8) -> u8 {
    opening & (Y | Z)
}

// The returned policy can depend on only label, x and request. Its answer is
// either a constant or a chosen read's reply XOR a public-prefix bit.
fn mux_route(label: u8, x: bool, request: u8) -> (Option<u8>, bool) {
    match (x, request) {
        (false, Y) => (Some(Y), false),
        (false, Z) => (None, label != 0),
        (true, Y) => (Some(Z), label != 0),
        (true, Z) => (Some(Y), label != 0),
        _ => unreachable!(),
    }
}

fn stored_route(label: u8, _: bool, request: u8) -> (Option<u8>, bool) {
    (None, label & request != 0)
}

fn label_cell(label: fn(u8) -> u8, value: u8) -> Mask {
    elements(Mask::MAX)
        .filter(|&other| label(other) == value)
        .fold(0, |cell, other| cell | (1 << other))
}

fn replay(
    opening: u8,
    menu: Branches,
    label: fn(u8) -> u8,
    route: fn(u8, bool, u8) -> (Option<u8>, bool),
    requests: &[u8],
) -> Mask {
    let saved = label(opening);
    let after_label = label_cell(label, saved);
    assert!(after_label.count_ones() >= 2);
    let x = bit(X, opening);
    let mut live = keep(after_label, X, x);
    assert!(live.count_ones() >= 2);
    for &request in requests {
        // The request and the probe choice are fixed by this public prefix;
        // neither filters candidates until the chosen probe returns its bit.
        let right = menu[usize::from(x)]
            .iter()
            .find(|r| r.row == request)
            .unwrap();
        let (probe, complement) = route(saved, x, request);
        let mut answer = complement;
        if let Some(row) = probe {
            assert_ne!(right.probes & (1 << row), 0);
            let reply = bit(row, opening);
            live = keep(live, row, reply);
            assert!(live.count_ones() >= 2);
            answer ^= reply;
        }
        assert_eq!(answer, bit(request, opening));
        assert_eq!(live, keep(live, request, answer));
    }
    live
}

#[test]
fn parity_record_branch_probes_force_four_affine_cells_but_two_arbitrary_labels() {
    let legal = |cell| selector_serves(cell, BRANCH, 2);
    assert!(!legal(Mask::MAX));
    let largest = (1..=Mask::MAX)
        .filter(|&cell| affine(cell) && legal(cell))
        .map(Mask::count_ones)
        .max();
    assert_eq!(largest, Some(4));
    for saved in [0, 1] {
        let cell = label_cell(mux, saved);
        assert_eq!(cell.count_ones(), 8);
        assert!(legal(cell));
    }
    for saved in [0, Y, Z, Y | Z] {
        let cell = label_cell(stored, saved);
        assert_eq!(cell.count_ones(), 4);
        assert!(affine(cell) && legal(cell));
    }
    for opening in elements(Mask::MAX) {
        for request in REQUESTS {
            replay(opening, BRANCH, mux, mux_route, &[request]);
            let two = (1 << opening) | (1 << (opening ^ W));
            assert_eq!(
                replay(opening, BRANCH, stored, stored_route, &[request]),
                two
            );
        }
    }
}

#[test]
fn parity_record_branch_probes_one_new_right_removes_the_alphabet_gap() {
    let xor = |opening| u8::from(bit(Y ^ Z, opening));
    let xor_route = |label, x: bool, request| {
        let row = if x { request ^ Y ^ Z } else { request };
        (Some(row), x && label != 0)
    };
    let native = |_, _, request| (Some(request), false);
    assert!(!selector_serves(Mask::MAX, EXTRA_Z, 2));
    assert!(selector_serves(Mask::MAX, NATIVE, 2));
    for saved in [0, 1] {
        let cell = label_cell(xor, saved);
        assert!(affine(cell) && selector_serves(cell, EXTRA_Z, 2));
        assert!(!selector_serves(cell, BRANCH, 2));
    }
    for opening in elements(Mask::MAX) {
        for request in REQUESTS {
            assert_eq!(
                replay(opening, EXTRA_Z, xor, xor_route, &[request]).count_ones(),
                2
            );
            assert_eq!(
                replay(opening, NATIVE, |_| 0, native, &[request]).count_ones(),
                4
            );
        }
    }
}

#[test]
fn parity_record_branch_probes_repeated_requests_refine_the_same_trace() {
    for opening in elements(Mask::MAX) {
        let before = replay(opening, BRANCH, mux, mux_route, &[Z]);
        let after = replay(opening, BRANCH, mux, mux_route, &[Z, Y]);
        assert_eq!(before.count_ones(), if bit(X, opening) { 2 } else { 4 });
        assert_eq!(after, (1 << opening) | (1 << (opening ^ W)));
    }
}

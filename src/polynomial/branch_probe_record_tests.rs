//! Both requests remain legal; the first public answer changes the probe menu.
use super::bit;

type Openings = u16;
const X: u8 = 1;
const Y: u8 = 2;
const Z: u8 = 4;
const W: u8 = 8;
const REQUESTS: [u8; 2] = [Y, Z];

#[derive(Clone, Copy)]
enum Menu {
    Branch,
    ExtraZ,
    Native,
}

impl Menu {
    fn probe(self, x: bool, request: u8) -> Option<u8> {
        match self {
            Self::Native => Some(request),
            Self::Branch | Self::ExtraZ if x => Some(if request == Y { Z } else { Y }),
            Self::Branch if request == Z => None,
            Self::Branch | Self::ExtraZ => Some(request),
        }
    }
}

fn openings(cell: Openings) -> impl Iterator<Item = u8> {
    (0..Openings::BITS as u8).filter(move |&opening| cell & (1 << opening) != 0)
}

fn keep(cell: Openings, row: u8, value: bool) -> Openings {
    openings(cell)
        .filter(|&opening| bit(row, opening) == value)
        .fold(0, |mask, opening| mask | (1 << opening))
}

// Literal referee: try both constant answers; if neither works, try the
// authorized read and settle each reply independently. No rank or label shape.
fn settle(cell: Openings, request: u8, probe: Option<u8>) -> bool {
    let replies = [false, true];
    cell == 0
        || (cell.count_ones() >= 2
            && (replies
                .into_iter()
                .any(|answer| keep(cell, request, answer) == cell)
                || probe.is_some_and(|row| {
                    replies
                        .into_iter()
                        .all(|reply| settle(keep(cell, row, reply), request, None))
                })))
}

fn admissible(cell: Openings, menu: Menu) -> bool {
    [false, true].into_iter().all(|x| {
        let branch = keep(cell, X, x);
        REQUESTS
            .into_iter()
            .all(|request| settle(branch, request, menu.probe(x, request)))
    })
}

fn affine(cell: Openings) -> bool {
    let a = cell.trailing_zeros() as u8;
    openings(cell).all(|b| openings(cell).all(|c| cell & (1 << (a ^ b ^ c)) != 0))
}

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

fn label_cell(label: fn(u8) -> u8, value: u8) -> Openings {
    openings(Openings::MAX)
        .filter(|&other| label(other) == value)
        .fold(0, |cell, other| cell | (1 << other))
}

fn replay(
    opening: u8,
    menu: Menu,
    label: fn(u8) -> u8,
    route: fn(u8, bool, u8) -> (Option<u8>, bool),
    requests: &[u8],
) -> Openings {
    let saved = label(opening);
    let after_label = label_cell(label, saved);
    assert!(after_label.count_ones() >= 2);
    let x = bit(X, opening);
    let mut live = keep(after_label, X, x);
    assert!(live.count_ones() >= 2);
    for &request in requests {
        // The request and the probe choice are fixed by this public prefix;
        // neither filters candidates until the chosen probe returns its bit.
        let (probe, complement) = route(saved, x, request);
        let mut answer = complement;
        if let Some(row) = probe {
            assert_eq!(Some(row), menu.probe(x, request));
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
    assert!(!admissible(Openings::MAX, Menu::Branch));
    let largest = (1..=Openings::MAX)
        .filter(|&cell| affine(cell) && admissible(cell, Menu::Branch))
        .map(Openings::count_ones)
        .max();
    assert_eq!(largest, Some(4));
    for saved in [0, 1] {
        let cell = label_cell(mux, saved);
        assert_eq!(cell.count_ones(), 8);
        assert!(admissible(cell, Menu::Branch));
    }
    for saved in [0, Y, Z, Y | Z] {
        let cell = label_cell(stored, saved);
        assert_eq!(cell.count_ones(), 4);
        assert!(affine(cell) && admissible(cell, Menu::Branch));
    }
    for opening in openings(Openings::MAX) {
        for request in REQUESTS {
            replay(opening, Menu::Branch, mux, mux_route, &[request]);
            let two = (1 << opening) | (1 << (opening ^ W));
            assert_eq!(
                replay(opening, Menu::Branch, stored, stored_route, &[request]),
                two
            );
        }
    }
}

#[test]
fn parity_record_branch_probes_one_new_right_removes_the_alphabet_gap() {
    let xor = |opening| u8::from(bit(Y ^ Z, opening));
    let xor_route = |label, x: bool, request| {
        let row = if !x {
            request
        } else if request == Y {
            Z
        } else {
            Y
        };
        (Some(row), x && label != 0)
    };
    let native = |_, _, request| (Some(request), false);
    assert!(!admissible(Openings::MAX, Menu::ExtraZ));
    assert!(admissible(Openings::MAX, Menu::Native));
    for saved in [0, 1] {
        let cell = label_cell(xor, saved);
        assert!(affine(cell) && admissible(cell, Menu::ExtraZ));
        assert!(!admissible(cell, Menu::Branch));
    }
    for opening in openings(Openings::MAX) {
        for request in REQUESTS {
            assert_eq!(
                replay(opening, Menu::ExtraZ, xor, xor_route, &[request]).count_ones(),
                2
            );
            assert_eq!(
                replay(opening, Menu::Native, |_| 0, native, &[request]).count_ones(),
                4
            );
        }
    }
}

#[test]
fn parity_record_branch_probes_repeated_requests_refine_the_same_trace() {
    for opening in openings(Openings::MAX) {
        let before = replay(opening, Menu::Branch, mux, mux_route, &[Z]);
        let after = replay(opening, Menu::Branch, mux, mux_route, &[Z, Y]);
        assert_eq!(before.count_ones(), if bit(X, opening) { 2 } else { 4 });
        assert_eq!(after, (1 << opening) | (1 << (opening ^ W)));
    }
}

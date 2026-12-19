//! A fixed menu shared before capture. The receiver never sees the producer's rows.
use super::Address;

#[path = "meter_menu_wire.rs"]
mod wire;
use wire::{Format, Stamp};
#[path = "meter_release.rs"]
pub(in super::super) mod release;
#[cfg(test)]
#[path = "meter_menu_tests.rs"]
mod tests;

const M: i16 = 4;
const CUTS: [i16; 4] = [-6, -5, 6, 7];
const BINS: usize = CUTS.len() + 1;
const MENU: u8 = 1;
const SOURCE: u8 = 2;
const EPOCH: u16 = 7;
const ROWS: [[i16; 2]; 8] = [
    [0, 0],
    [1, 1],
    [3, 3],
    [4, -4],
    [-4, 4],
    [-3, -3],
    [4, 4],
    [-4, -4],
];

type Cell = [usize; 2];
type Interval = [i16; 2];

fn readings([x, y]: [i16; 2]) -> [i16; 2] {
    [x + y, x - y]
}

fn bins(pair: [i16; 2]) -> Cell {
    readings(pair).map(|v| CUTS.partition_point(|&t| t <= v))
}

fn bounds(bin: usize, m: i16) -> Interval {
    let mut range = [-2 * m, 2 * m];
    if bin > 0 {
        range[0] = range[0].max(CUTS[bin - 1]);
    }
    if bin < CUTS.len() {
        range[1] = range[1].min(CUTS[bin] - 1);
    }
    range
}

fn nearest([lo, hi]: Interval, parity: i16) -> Option<i16> {
    let first = lo + (lo - parity).rem_euclid(2);
    let last = hi - (hi - parity).rem_euclid(2);
    (first <= last).then(|| first.max(-last).max(parity))
}

fn reachable([sum, diff]: [Interval; 2], m: i16) -> bool {
    [0, 1].into_iter().any(|p| {
        nearest(sum, p)
            .zip(nearest(diff, p))
            .is_some_and(|(s, d)| s + d <= 2 * m)
    })
}

fn alphabet(m: i16) -> Vec<Cell> {
    (0..BINS)
        .flat_map(|s| (0..BINS).map(move |d| [s, d]))
        .filter(|cell| reachable(cell.map(|b| bounds(b, m)), m))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Record {
    Label(Cell),
    Pair([i16; 2]),
}

impl Record {
    fn answer(self, axis: usize, threshold: i16) -> Option<bool> {
        let cell = match self {
            Self::Pair(pair) => return Some(readings(pair)[axis] >= threshold),
            Self::Label(cell) => cell,
        };
        // Split just the queried interval; the other coordinate still
        // constrains it even for a threshold outside the frozen menu.
        let mut yes = cell.map(|b| bounds(b, M));
        let mut no = yes;
        yes[axis][0] = yes[axis][0].max(threshold);
        no[axis][1] = no[axis][1].min(threshold - 1);
        match (reachable(no, M), reachable(yes, M)) {
            (true, false) => Some(false),
            (false, true) => Some(true),
            _ => None,
        }
    }
}

fn release(format: Format, alphabet: &[Cell]) {
    let stamp = Stamp::batch(0, ROWS.len());
    let archive = format.send(stamp, &ROWS, alphabet);
    let single: usize = ROWS
        .iter()
        .enumerate()
        .map(|(i, pair)| {
            format
                .send(Stamp::batch(i, 1), std::slice::from_ref(pair), alphabet)
                .len()
        })
        .sum();
    println!(
        "{format:?}: {} bits/row, batch={} B, separate={single} B",
        format.width(alphabet),
        archive.len()
    );
    let mut total = archive.len();
    // The source separately retains the second pair only, in its own frame.
    let permit = Stamp::batch(1, 1);
    let retained = (!matches!(format, Format::Native))
        .then(|| Format::Native.send(permit, &ROWS[1..2], alphabet));
    for (i, axis, cut) in [(2, 0, 6), (3, 1, 7), (3, 0, 2), (0, 0, 1), (1, 0, 1)] {
        let record = format.receive(stamp, &archive, i, alphabet).unwrap();
        let frozen = record.answer(axis, cut);
        let mut answer = frozen;
        if frozen.is_none()
            && i == 1
            && let Some(retained) = &retained
        {
            let request = Stamp::batch(i, 1).encode();
            total += request.len();
            if request == permit.encode() {
                total += retained.len();
                answer = wire::refine(record, permit, retained, alphabet, 1, 1)
                    .and_then(|detail| detail.answer(axis, cut));
            }
        }
        println!(
            "  row {i} {} >= {cut}: frozen={frozen:?} issued={answer:?}, sent={total} B",
            ["sum", "contrast"][axis]
        );
    }
    if let Some(retained) = retained {
        println!(
            "  optional repair: {} B retained separately at source",
            retained.len()
        );
    }
}

pub(in super::super) fn demo() {
    let alphabet = alphabet(M);
    println!(
        "Menu {MENU}: >= {CUTS:?} on sum and contrast; {} reachable cells",
        alphabet.len()
    );
    for format in [Format::Dense, Format::Bins, Format::Bitmap, Format::Native] {
        release(format, &alphabet);
    }
}

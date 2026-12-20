//! Counts are complete source minutes. A test-only overlay changes counts or delivery, never time resolution.
use morph::search::{Cursor, Order, Probe, Scope, Step as SearchStep};
use morph::turn;
use std::path::Path;

pub(super) const N: usize = 32;
pub(super) const C: usize = 4;
pub(super) type Row = [i32; C];

pub(super) struct Tape {
    pub name: &'static str,
    pub rows: Vec<Row>,
    pub fit: usize,
    pub train: usize,
    pub pilot: i32,
    pub addition: i32,
}

const PILOT: i32 = 24;
const ADDITION: i32 = 16;

pub(super) fn generated() -> Tape {
    Tape {
        name: "generated counts",
        rows: (0..20 * N)
            .map(|t| std::array::from_fn(|c| ((t * (2 * c + 1) + t / 7 + c * 3) % 11) as i32))
            .collect(),
        fit: 4 * N,
        train: 8 * N,
        pilot: PILOT,
        addition: ADDITION,
    }
}

pub(super) fn cluster(path: &Path) -> Tape {
    let table =
        std::fs::read_to_string(path).unwrap_or_else(|err| panic!("{}: {err}", path.display()));
    let rows: Vec<_> = table
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.starts_with('#'))
        .map(|(line_no, line)| {
            let invalid = || {
                panic!(
                    "{}:{}: expected four job counts",
                    path.display(),
                    line_no + 1
                )
            };
            let mut fields = line.split_ascii_whitespace();
            let row = std::array::from_fn(|_| {
                fields
                    .next()
                    .and_then(|field| field.parse::<i32>().ok())
                    .filter(|v| (0..=i32::MAX - PILOT - ADDITION).contains(v))
                    .unwrap_or_else(invalid)
            });
            if fields.next().is_some() {
                invalid();
            }
            row
        })
        .collect();
    assert_eq!(rows.len(), 10080, "{}: expected one week", path.display());
    Tape {
        name: "cluster classes 0/1/2/3",
        rows,
        fit: 2880,
        train: 4320,
        pilot: PILOT,
        addition: ADDITION,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Case {
    Quiet,
    Jitter,
    Drift,
    Pulse,
    Step,
    Lull,
    Exchange,
    Blind,
    Drop,
    Late,
    Tail,
    Return,
}
use Case::*;
pub(super) const CASES: [Case; 12] = [
    Quiet, Jitter, Drift, Pulse, Step, Lull, Exchange, Blind, Drop, Late, Tail, Return,
];

pub(super) struct Frame {
    pub start: usize,
    pub origin: usize,
    pub kind: Case,
    pub n: usize,
    pub phase: [usize; N],
    pub values: [Row; N],
    pub changed: [Row; N], // Scorer only: signed difference from this unperturbed minute.
    pub onset: usize,
}

pub(super) fn golden(t: usize, origin: usize) -> usize {
    let phase = turn::golden(t as u64).wrapping_add((origin as u64) << 62);
    turn::rank(phase, C as u64) as usize
}

impl Frame {
    pub fn new(tape: &Tape, start: usize, origin: usize, kind: Case, n: usize) -> Self {
        let block = start / N;
        let mut onset = 6 + (block * 3 + origin) % 9;
        let mut phase = [0; N];
        let mut values = [[0; C]; N];
        let mut changed = [[0; C]; N];
        for t in 0..n {
            let slip = match kind {
                Jitter => usize::from(t % 7 == 3),
                Drift => t / 11,
                _ => 0,
            };
            phase[t] = (start + t + origin + slip) % C;
            values[t] = tape.rows[start + t];
            values[t][phase[t]] += tape.pilot;
        }
        let mut ch = (block / 3 + origin) % C;
        if kind == Blind {
            ch = (golden(onset, origin) + 1) % C;
        }
        if kind == Tail {
            onset = n.saturating_sub(2);
        }
        // Removing a non-existent event is not a planted deficit. Choose the first eligible
        // donor in a predeclared search, or leave a genuinely unchanged block.
        let donor = if matches!(kind, Lull | Exchange) {
            let width = n.saturating_sub(onset).min(8);
            let scope = Scope {
                view: 0,
                rule: 0,
                len: C * width,
            };
            match Cursor::<0>::new(scope, Order::First).inspect(scope, scope.len, |slot| {
                let c = (ch + slot / width) % C;
                let t = onset + slot % width;
                if values[t][c] > 0 {
                    Probe::Match((c, t))
                } else {
                    Probe::NoMatch
                }
            }) {
                SearchStep::Found(witness) => Some(witness.evidence),
                SearchStep::Absent(_) => None,
                _ => unreachable!("the frame supplies every donor observation"),
            }
        } else {
            None
        };
        if let Some((c, t)) = donor {
            ch = c;
            onset = t;
        }
        for t in 0..n {
            let dt = t.checked_sub(onset);
            match kind {
                Pulse | Blind | Drop | Late if dt == Some(0) => changed[t][ch] = tape.addition,
                Step if dt.is_some_and(|d| d < 12) => changed[t][ch] = tape.addition,
                Return if (4..9).contains(&t) || (19..24).contains(&t) => {
                    changed[t][ch] = tape.addition
                }
                Tail if t >= onset => changed[t][ch] = tape.addition,
                Lull if donor.is_some() && dt.is_some_and(|d| d < 6) => {
                    changed[t][ch] = -values[t][ch]
                }
                Exchange if donor.is_some() && dt == Some(0) => {
                    let move_count = values[t][ch].min(tape.addition);
                    changed[t][ch] = -move_count;
                    changed[t][(ch + 1) % C] = move_count;
                }
                _ => (),
            }
            for c in 0..C {
                values[t][c] += changed[t][c];
            }
        }
        Self {
            start,
            origin,
            kind,
            n,
            phase,
            values,
            changed,
            onset,
        }
    }

    pub fn delivery(&self, t: usize) -> Option<usize> {
        match self.kind {
            Drop if t == self.onset => None,
            Tail if t >= self.onset => None,
            Late if t == self.onset => Some(t + 2),
            _ => Some(t),
        }
    }
}

#[test]
fn exchange_keeps_channel_priority_and_an_empty_block_unchanged() {
    let mut tape = Tape {
        name: "donor control",
        rows: vec![[0; C]; N],
        fit: 0,
        train: 0,
        pilot: 0,
        addition: 5,
    };
    for kind in [Exchange, Lull] {
        let blank = Frame::new(&tape, 0, 0, kind, N);
        assert_eq!(blank.changed, [[0; C]; N]);
        assert_eq!(blank.values, [[0; C]; N]);
    }
    tape.rows[6][1] = 4;
    tape.rows[8][0] = 3;
    tape.rows[9][0] = 2;
    let exchange = Frame::new(&tape, 0, 0, Exchange, N);
    assert_eq!(exchange.onset, 8);
    assert_eq!(exchange.values[6], tape.rows[6]);
    assert_eq!(exchange.values[8], [0, 3, 0, 0]);
    assert_eq!(exchange.values[9], tape.rows[9]);
    let lull = Frame::new(&tape, 0, 0, Lull, N);
    assert_eq!(lull.values[6], tape.rows[6]);
    assert_eq!(lull.changed[8], [-3, 0, 0, 0]);
    assert_eq!(lull.changed[9], [-2, 0, 0, 0]);
}

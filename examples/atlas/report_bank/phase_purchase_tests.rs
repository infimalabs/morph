//! Source faults persist across both coordinates. A wave is ordered atomically.
use super::*;
use std::collections::BTreeMap;

#[path = "phase_rounds_tests.rs"]
mod rounds;

// IDs in source order: xA xB xC yA yB yC. A set bit orders that receipt.
const X_PAIR: u8 = 0b000011;
const X_C: u8 = 0b000100;
const Y_PAIR: u8 = X_PAIR << 3;
const Y_C: u8 = X_C << 3;
const ALL_Y: u8 = Y_PAIR | Y_C;
const BANK: u8 = 0b111111;
const PRODUCT: usize = 6;
const INVALID: u8 = 2;
const SIGNS: [[u8; 2]; 4] = [[0, 0], [0, 1], [1, 0], [1, 1]];

type Tape = [u8; PRODUCT];

// Each tape fixes both replacements before any orders. Truthful replacements
// include the no-fault case. All non-sign payloads have the same effect.
fn tapes() -> impl Iterator<Item = ([u8; 2], Tape)> {
    SIGNS.into_iter().flat_map(|signs| {
        (A..=C).flat_map(move |source| {
            (0..=INVALID).flat_map(move |x| {
                (0..=INVALID).map(move |y| {
                    let mut tape = std::array::from_fn(|i| signs[i / 3]);
                    tape[source] = x;
                    tape[3 + source] = y;
                    (signs, tape)
                })
            })
        })
    })
}

fn observe(tape: Tape, batch: u8) -> Tape {
    std::array::from_fn(|i| {
        if batch & (1 << i) == 0 {
            u8::MAX
        } else {
            tape[i]
        }
    })
}

// Independent policy referee. For each literal first transcript a second
// batch works iff no two identical second transcripts need opposite outputs.
fn worst_orders(first: u8, second_menu: u8, one_at_c: bool) -> Option<u32> {
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for ([x, y], tape) in tapes() {
        groups
            .entry(observe(tape, first))
            .or_default()
            .push((tape, x ^ y));
    }
    let mut worst = 0;
    for group in groups.values() {
        let best = (0..=BANK)
            .filter(|&second| second & (first | !second_menu) == 0)
            .filter(|&second| !one_at_c || second & (X_C | Y_C) != (X_C | Y_C))
            .filter(|&second| {
                let mut answers = BTreeMap::new();
                group.iter().all(|&(tape, sign)| {
                    *answers.entry(observe(tape, second)).or_insert(sign) == sign
                })
            })
            .map(u8::count_ones)
            .min()?;
        worst = worst.max(best);
    }
    Some(first.count_ones() + worst)
}

#[test]
fn phase_purchase_minimum_over_atomic_orders() {
    for (menu, one_at_c, optimum) in [(0, false, 6), (BANK, false, 5), (BANK, true, 5)] {
        let minimum = (0..=BANK)
            .filter_map(|first| worst_orders(first, menu, one_at_c))
            .min();
        assert_eq!(minimum, Some(optimum));
    }
    // Freeze a dispute. Choosing yA or yB now, before seeing xC, can fail.
    for source in [A, B] {
        let mut possible = 0;
        for ([x, b], tape) in tapes() {
            if tape[..2] == [0, 1] && tape[C] != tape[source] && tape[3 + source] == 0 {
                possible |= 1 << (x ^ b);
            }
        }
        assert_eq!(possible, 3);
    }
}

#[derive(Clone, Copy)]
enum Purchase {
    Prepay,
    Feedback { one_at_c: bool },
    Trusted,
    Hold,
}

#[derive(Clone, Copy)]
pub(super) struct Receipt {
    pub(super) frame: Frame,
    pub(super) ordered: u8,
    pub(super) release: Option<u8>,
}

#[derive(Default)]
pub(super) struct Run {
    pub(super) log: Vec<Receipt>,
    issued: Option<(u8, u8)>,
}

impl Run {
    pub(super) fn record(&mut self, frame: Frame, ordered: u8, release: Option<u8>) {
        self.log.push(Receipt {
            frame,
            ordered,
            release,
        });
    }

    fn bill(&self) -> (usize, usize, u32) {
        let bytes = self.log.len() * size_of::<Frame>();
        let mut cost = bytes as u32;
        for receipt in &self.log {
            cost += if receipt.frame[3] == TRUSTED {
                DIRECT_FEE
            } else {
                REPORT_FEE
            };
        }
        if self.issued.is_none() {
            cost += HOLD_LOSS;
        }
        (self.log.len(), bytes, cost)
    }

    fn delivered(&self, by: u8) -> impl Iterator<Item = &Frame> {
        self.log
            .iter()
            .filter_map(move |r| r.release.filter(|&turn| turn <= by).map(|_| &r.frame))
    }

    pub(super) fn products(&self, signs: usize, by: u8, faults: u32) -> u8 {
        let mut answers = 0;
        for truth in 0..1_u8 << signs {
            let parity = (truth.count_ones() % 2) as u8;
            let mut bad = 0_u16;
            let fits = self.delivered(by).all(|&[_, _, _, source, axis, _, bit]| {
                if source == TRUSTED {
                    return bit == parity;
                }
                if bit != (truth >> axis) & 1 {
                    bad |= 1 << source;
                }
                bad.count_ones() <= faults
            });
            if fits {
                answers |= 1 << parity;
            }
        }
        answers
    }

    fn product(&self, signs: usize, by: u8, faults: u32) -> Option<u8> {
        let answers = self.products(signs, by, faults);
        (answers.count_ones() == 1).then(|| answers.trailing_zeros() as u8)
    }

    fn issue_at(&mut self, signs: usize, turn: u8, faults: u32) {
        self.issued = self
            .product(signs, turn - 1, faults)
            .map(|value| (turn, value));
    }
}

fn follow(a: u8, b: u8, one_at_c: bool) -> u8 {
    match (a, b) {
        (INVALID, _) => 1 << (3 + B),
        (_, INVALID) => 1 << (3 + A),
        _ if a == b => ALL_Y,
        _ if one_at_c => X_C | Y_PAIR,
        _ => X_C | Y_C,
    }
}

// Complete stamped frames travel in parallel. Missing frames were still sent.
fn purchase(
    policy: Purchase,
    [x, y]: [u8; 2],
    tape: Tape,
    delay: Option<(usize, Option<u8>)>,
    output_turn: u8,
) -> Run {
    let mut run = Run::default();
    let order = |run: &mut Run, batch: u8, turn| {
        let payloads = tape.into_iter().chain([x ^ y]);
        for (id, value) in payloads.enumerate() {
            if batch & (1 << id) == 0 {
                continue;
            }
            let axis = id / 3;
            let source = if id == PRODUCT {
                TRUSTED
            } else {
                (id % 3) as u8
            };
            let frame = Meter::stamp(EPOCH, id, source, (axis, axis + 1), value);
            let release = match delay {
                Some((late, at)) if late == id => at,
                _ => Some(turn + 1),
            };
            run.record(frame, turn, release);
        }
    };
    match policy {
        Purchase::Prepay => order(&mut run, BANK, ISSUE),
        Purchase::Feedback { one_at_c } => {
            order(&mut run, X_PAIR, ISSUE);
            let pair = {
                let mut first = run.delivered(ISSUE + 1);
                first.next().zip(first.next()).map(|(a, b)| (a[6], b[6]))
            };
            if let Some((a, b)) = pair {
                order(&mut run, follow(a, b, one_at_c), ISSUE + 1);
            }
        }
        Purchase::Trusted => order(&mut run, 1 << PRODUCT, ISSUE),
        Purchase::Hold => {}
    }
    if output_turn <= CLOSE {
        run.issue_at(2, output_turn, 1);
    }
    run
}

#[test]
fn phase_purchase_preserves_the_output_turn() {
    for (signs, tape) in tapes() {
        let target = Some((CLOSE, signs[0] ^ signs[1]));
        for one_at_c in [false, true] {
            let policy = Purchase::Feedback { one_at_c };
            let run = purchase(policy, signs, tape, None, CLOSE);
            assert_eq!(run.issued, target);
            let count = match (tape[A], tape[B]) {
                (INVALID, _) | (_, INVALID) => 3,
                (a, b) if a != b && !one_at_c => 4,
                _ => 5,
            };
            assert_eq!(run.bill(), (count, count * 7, count as u32 * 9));
            for (i, receipt) in run.log.iter().enumerate() {
                assert_eq!(receipt.ordered, ISSUE + u8::from(i >= 2));
                assert_eq!(receipt.release, Some(receipt.ordered + 1));
            }
        }
        for (policy, bill) in [
            (Purchase::Prepay, (6, 42, 54)),
            (Purchase::Trusted, (1, 7, 22)),
        ] {
            let run = purchase(policy, signs, tape, None, CLOSE);
            assert_eq!(run.issued, target);
            assert_eq!(run.bill(), bill);
        }
    }
    let signs = [0, 0];
    let dispute = [0, 1, 0, 0, 1, 0];
    let policy = Purchase::Feedback { one_at_c: true };
    let late = purchase(policy, signs, dispute, Some((A, Some(DEADLINE))), CLOSE);
    assert_eq!(late.bill(), (2, 14, 50));
    let erased = purchase(policy, signs, dispute, Some((3, None)), CLOSE);
    assert_eq!(erased.issued, None);
    assert_eq!(erased.bill(), (5, 35, 77));
    let missed = purchase(policy, signs, dispute, None, CLOSE + 1);
    assert_eq!(missed.product(2, DEADLINE, 1), Some(0));
    assert_eq!(missed.issued, None);
    for release in [CLOSE, CLOSE + 1] {
        let drained = purchase(policy, signs, dispute, Some((3, Some(release))), CLOSE);
        assert_eq!(drained.issued, None);
        assert_eq!(drained.product(2, release, 1), Some(0));
        assert_eq!(drained.bill(), erased.bill());
    }
    assert_eq!(
        purchase(Purchase::Hold, signs, dispute, None, CLOSE).bill(),
        (0, 0, 32)
    );
}

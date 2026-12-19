use super::*;

#[path = "preview.rs"]
mod preview;

// Recompute the root entitlement, then round its cumulative total only.
#[derive(Clone, Copy, Default)]
struct Ledger {
    due: [i64; 2],
    paid: i64,
}

impl Ledger {
    fn at(tape: &[Offer]) -> Self {
        let mut book = Self::default();
        for &(m, p, q, _) in tape {
            for _ in 0..m {
                book.due[0] += (p * q) as i64;
                book.due[1] += (p * D - p * q) as i64;
            }
        }
        book.paid = (book.due.iter().sum::<i64>() + UNIT / 2) / UNIT;
        book
    }

    fn error(self, a: i64) -> i64 {
        let [y, z] = self.due;
        (a * UNIT - y).abs().max(((self.paid - a) * UNIT - z).abs())
    }
}

fn legal(lock: Lock, a: i64, b: i64) -> bool {
    match lock {
        Both => true,
        A => b == 0,
        B => a == 0,
        Neither => a == 0 && b == 0,
        Band(l, u) => (l..=u).contains(&a),
    }
}

// Keep all prefixes for the optimum, only the terminal cost for a witness.
fn best(tape: &[Offer], t: usize, a: i64, all: bool) -> Option<i64> {
    let here = Ledger::at(&tape[..t]);
    if t == tape.len() {
        return Some(here.error(a));
    }
    let turns = Ledger::at(&tape[..=t]).paid - here.paid;
    (0..=turns)
        .filter(|&n| legal(tape[t].3, n, turns - n))
        .filter_map(|n| best(tape, t + 1, a + n, all))
        .min()
        .map(|e| if all { e.max(here.error(a)) } else { e })
}

fn check_conflict(tape: &[Offer], Conflict(s, t): Conflict, bound: i64) {
    assert!(s <= t && t <= tape.len());
    assert!(best(&tape[..t - 1], 0, 0, true).is_some_and(|e| e <= bound));
    let from = Ledger::at(&tape[..s]);
    if s == t {
        let turns = from.paid - Ledger::at(&tape[..t - 1]).paid;
        if !(0..=turns).any(|a| legal(tape[t - 1].3, a, turns - a)) {
            return;
        }
    }
    for a in 0..=from.paid {
        if from.error(a) <= bound {
            assert!(best(&tape[..t], s, a, false).is_none_or(|e| e > bound));
        }
    }
}

fn audit<const N: usize>(tape: [Offer; N]) -> Option<i64> {
    let rows = seal(tape);
    let expected = best(&tape, 0, 0, true);
    assert_eq!(minimum(&rows), expected, "{tape:?}");
    if let Some(limit) = expected {
        let grants = assign(&rows, limit).unwrap();
        let (mut a, mut paid, mut worst) = (0, 0, 0);
        for (i, n) in grants.into_iter().enumerate() {
            let book = Ledger::at(&tape[..=i]);
            let turns = book.paid - paid;
            assert_eq!(rows[i].turns, turns);
            assert!((0..=turns).contains(&n) && legal(tape[i].3, n, turns - n));
            a += n;
            paid = book.paid;
            worst = worst.max(book.error(a));
        }
        assert_eq!(worst, limit);
    }
    if expected != Some(0) {
        let bound = expected.map_or(N as i64 * UNIT * 2, |e| e - 1);
        check_conflict(&tape, assign(&rows, bound).unwrap_err(), bound);
    }
    expected
}

#[test]
fn nested_grant_corridor_matches_literal_splits() {
    let offers = (0..=D).flat_map(|p| {
        (0..=D).flat_map(move |q| {
            [1, 2]
                .into_iter()
                .flat_map(move |m| [Both, A, B, Neither, Band(1, 1)].map(|lock| (m, p, q, lock)))
        })
    });
    for first in offers.clone() {
        for second in offers.clone() {
            audit([first, second]);
        }
    }
    assert_eq!(audit([]), Some(0));
    assert_eq!(audit([(0, D, D, Neither), (1, D, D, Neither)]), None);
}

#[test]
fn nested_grant_corridor_first_broken_promise() {
    let pair = [(1, D / 2, 0, B), (1, D / 2, D, A)];
    let mut tape = [pair[0]; 8];
    for (i, row) in tape.iter_mut().enumerate() {
        *row = pair[i % 2];
    }
    assert_eq!(audit(pair), Some(UNIT / 2));
    assert_eq!(audit(tape), Some(2 * UNIT));
    assert_eq!(audit::<4>(tape[..4].try_into().unwrap()), Some(UNIT));
    assert_eq!(
        audit::<5>(tape[..5].try_into().unwrap()),
        Some(UNIT + UNIT / 2)
    );
    let bound = UNIT;
    let conflict = assign(&seal(tape), bound).unwrap_err();
    assert_eq!(conflict, Conflict(0, 5));
    check_conflict(&tape, conflict, bound);
    let locked = [(1, D, D, Both), (1, D, 0, A)];
    assert_eq!(assign(&seal(locked), 0), Err(Conflict(1, 2)));
    assert_eq!(audit(locked), Some(UNIT));
    let (simple, _) = Credit::EVEN.grant(1, Share::of(1, D - 1).unwrap());
    assert_eq!(simple, 0);
    assert_eq!(audit([(1, D, D / 4, Both)]), Some(UNIT / 4));
}

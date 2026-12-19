use super::{A, B, COMMANDS, Command, MOD, Phase, Q, STATES, Word, target, tick, word};
use std::vec::Vec;

#[derive(Clone, Copy, Default)]
struct Evidence {
    y: Option<u8>,
    z: Option<u8>,
}

struct Cursor {
    phase: Phase,
    x: u8,
    opening: Evidence,
    odd_b: bool,
}

impl Cursor {
    fn new(x: u8, opening: Evidence) -> Self {
        Self {
            phase: Q,
            x,
            opening,
            odd_b: false,
        }
    }

    fn commit(&mut self, cmd: Command) -> Option<u8> {
        match cmd {
            A => {
                let shift = if self.odd_b { self.opening.z? } else { 0 };
                let y = self.opening.y? ^ shift;
                self.x = (self.x + 2 * y) % MOD;
            }
            B => self.odd_b = !self.odd_b,
        }
        self.phase = target(true, self.phase, cmd).unwrap();
        Some(self.x)
    }

    fn contains(&self, [x, y, z]: Word) -> bool {
        let shift = if self.odd_b { z % 2 } else { 0 };
        x == self.x
            && self.opening.y.is_none_or(|bit| bit == (y % 2) ^ shift)
            && self.opening.z.is_none_or(|bit| bit == z % 2)
    }
}

// Referee: independently evolve every compatible raw opening, allowing a
// command only when every literal transition supplies the same reply.
fn check(x: u8, evidence: Evidence, commands: &[Command]) -> Vec<u8> {
    let mut cursor = Cursor::new(x, evidence);
    let mut compatible: Vec<_> = (0..STATES)
        .map(word)
        .filter(|&[a, b, c]| {
            a == x && evidence.y.is_none_or(|y| b % 2 == y) && evidence.z.is_none_or(|z| c % 2 == z)
        })
        .collect();
    let mut phase = Q;
    let mut replies = Vec::new();
    for &cmd in commands {
        let native: Vec<_> = compatible
            .iter()
            .copied()
            .map(|w| tick(true, phase, cmd, w).unwrap())
            .collect();
        let (next, first, _) = native[0];
        let agreed = native.iter().all(|&(_, reply, _)| reply == first);
        assert_eq!(cursor.commit(cmd), agreed.then_some(first));
        if agreed {
            phase = next;
            compatible = native.into_iter().map(|(_, _, after)| after).collect();
            replies.push(first);
        }
        assert_eq!(cursor.phase as u8, phase as u8);
        for state in (0..STATES).map(word) {
            assert_eq!(cursor.contains(state), compatible.contains(&state));
        }
        if !agreed {
            break;
        }
    }
    replies
}

#[test]
fn clock_partial_repair_matches_every_compatible_opening() {
    const MAX_SHORT: usize = 7;
    for length in 0..=MAX_SHORT {
        for mask in 0..1 << length {
            let mut tape = [A; MAX_SHORT];
            for (i, cmd) in tape[..length].iter_mut().enumerate() {
                *cmd = COMMANDS[(mask >> i) & 1];
            }
            for x in 0..MOD {
                check(x, Evidence::default(), &tape[..length]);
                for y in [0, 1] {
                    for z in [None, Some(0), Some(1)] {
                        check(x, Evidence { y: Some(y), z }, &tape[..length]);
                    }
                }
            }
        }
    }
}

#[test]
fn clock_partial_repair_holds_at_the_first_ambiguous_command() {
    let partial = Evidence {
        y: Some(1),
        z: None,
    };
    assert_eq!(check(3, partial, &[A]), [1]);
    assert_eq!(check(3, partial, &[B, A, B, A]), [3]);
    assert_eq!(check(3, partial, &[B, B, A]), [3, 3, 1]);

    let mut live = Cursor::new(3, partial);
    assert_eq!(live.commit(B), Some(3));
    for _ in 0..2 {
        assert_eq!(live.commit(A), None);
        assert!(matches!(live.phase, Q));
        assert!(live.odd_b);
        assert_eq!(live.opening.z, None);
    }
    // A separate authorized tape, not a skip past the refused A.
    let mut prefix = Cursor::new(3, partial);
    assert_eq!([prefix.commit(B), prefix.commit(B)], [Some(3), Some(3)]);
    assert_eq!(prefix.commit(A), Some(1));
    for z in 0..MOD {
        assert_eq!(
            super::reads(true, Q, [3, 1, z], &[B, B, A]).unwrap(),
            [3, 3, 1]
        );
    }
}

#[derive(Clone, Copy, Debug)]
enum Buy {
    None,
    Partial,
    Full,
}

#[derive(Clone, Copy)]
struct Terms {
    field_fee: [usize; 2],
    cutoff: usize,
    deadline: usize,
    missing_reply: usize,
}

#[derive(Debug, PartialEq, Eq)]
struct Bill {
    replies: Vec<u8>,
    attempts: usize,
    evidence_fee: usize,
    waiting: usize,
    total: usize,
}

// The timestamped reply value is bound to the opening. Attempts at tick
// zero run in parallel. Each arm uses the same evidence cutoff and last
// command tick; each completed command accounts for one tick and one unit.
fn replay(
    x: u8,
    sealed: [Option<(usize, u8)>; 2],
    tape: &[Command],
    buy: Buy,
    terms: Terms,
) -> Bill {
    let attempts = match buy {
        Buy::None => 0,
        Buy::Partial => 1,
        Buy::Full => 2,
    };
    let evidence_fee = terms.field_fee[..attempts].iter().sum::<usize>();
    let mut bits = [None; 2];
    let mut waiting = 0;
    for (bit, datum) in bits[..attempts].iter_mut().zip(sealed) {
        if let Some((time, value)) = datum.filter(|&(time, _)| time <= terms.cutoff) {
            *bit = Some(value);
            waiting = waiting.max(time);
        } else {
            waiting = terms.cutoff;
        }
    }
    let [y, z] = bits;
    let mut cursor = Cursor::new(x, Evidence { y, z });
    let mut replies = Vec::new();
    for &cmd in tape.iter().take(terms.deadline.saturating_sub(waiting)) {
        let Some(reply) = cursor.commit(cmd) else {
            break;
        };
        replies.push(reply);
    }
    let total = evidence_fee + replies.len() + (tape.len() - replies.len()) * terms.missing_reply;
    Bill {
        replies,
        attempts,
        evidence_fee,
        waiting,
        total,
    }
}

#[test]
fn clock_partial_repair_prices_only_delivered_replies() {
    let terms = Terms {
        field_fee: [1, 2],
        cutoff: 2,
        deadline: 5,
        missing_reply: 5,
    };
    let sealed = [Some((1, 1)), Some((2, 1))];
    for (tape, expected) in [
        (&[B, B, A][..], [7, 4, 6]),
        (&[B, A], [6, 7, 5]),
        (&[B, B], [2, 3, 5]),
    ] {
        let bills =
            [Buy::None, Buy::Partial, Buy::Full].map(|buy| replay(3, sealed, tape, buy, terms));
        let native = super::reads(true, Q, [3, 1, 1], tape).unwrap();
        assert_eq!(bills[2].replies, native);
        for (bill, total) in bills.iter().zip(expected) {
            assert_eq!(bill.total, total);
            assert!(native.starts_with(&bill.replies));
        }
        match tape {
            [B, B, A] => assert_eq!(bills[1].replies, bills[2].replies),
            [B, A] => assert_eq!(bills[1].replies, [3]),
            _ => {}
        }
    }
    let ba = &[B, A];
    let stopped = Bill {
        replies: Vec::from([3]),
        attempts: 2,
        evidence_fee: 3,
        waiting: 2,
        total: 9,
    };
    assert_eq!(replay(3, [sealed[0], None], ba, Buy::Full, terms), stopped);
    assert_eq!(
        replay(
            3,
            [sealed[0], Some((terms.cutoff + 1, 1))],
            ba,
            Buy::Full,
            terms
        ),
        stopped
    );
    assert_eq!(
        replay(
            3,
            sealed,
            ba,
            Buy::Full,
            Terms {
                deadline: 3,
                ..terms
            }
        ),
        stopped
    );
}

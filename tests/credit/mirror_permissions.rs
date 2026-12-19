//! A matching endpoint sends the same head but spends no ordinary credit step.
use super::{Credit, NATIVE, grant, native_share};

type Tape = u16;

#[derive(Clone, Copy)]
struct Dispatch {
    grid: i128,
    share: i128,
    comparator: i128,
    advance: usize,
}

impl Dispatch {
    fn live(self) -> i128 {
        grant(
            self.comparator,
            self.advance as i128 * self.share,
            self.grid,
        )
        .1
    }

    fn step(self, opening: i128, share: i128) -> (i128, i128) {
        grant(opening, share, self.grid)
    }

    fn word(self, turns: usize) -> Vec<i128> {
        let mut credit = self.comparator;
        (0..turns + 2)
            .map(|_| {
                let (winner, next) = self.step(credit, self.share);
                credit = next;
                winner
            })
            .collect()
    }

    // Literal offer replay, without the shifted word or deadline test.
    fn replay(self, turns: usize, forced: Tape) -> Result<bool, usize> {
        let (mut live, mut comparator) = (self.live(), self.comparator);
        for t in 0..turns {
            let (expected, next) = self.step(comparator, self.share);
            let share = if enabled(forced, t) {
                expected * self.grid
            } else {
                self.share
            };
            let (winner, next_live) = self.step(live, share);
            if winner != expected {
                return Err(t);
            }
            (live, comparator) = (next_live, next);
        }
        Ok(live == comparator)
    }

    fn offers(self, turns: usize, rights: Tape, rejoin: bool) -> impl Iterator<Item = Tape> {
        (0..1 << turns).filter(move |&forced: &Tape| {
            forced & !rights == 0
                && forced.count_ones() as usize <= self.advance
                && self
                    .replay(turns, forced)
                    .is_ok_and(|joined| !rejoin || joined)
        })
    }
}

fn enabled(tape: Tape, t: usize) -> bool {
    tape & (1 << t) != 0
}

fn first_deadline(word: &[i128]) -> Option<usize> {
    let last = (word.len() - 2).checked_sub(2)?;
    Some((0..last).find(|&i| word[i] != word[i + 2]).unwrap_or(last))
}

fn second_deadline(word: &[i128], first: usize) -> usize {
    let last = word.len() - 3;
    (first + 1..last)
        .find(|&j| word[j] != word[j + 1])
        .unwrap_or(last)
}

fn next_override(word: &[i128], t: usize, issued: Tape, now: bool, next: bool) -> Option<bool> {
    match issued.count_ones() {
        0 => {
            let last = first_deadline(word)?;
            if t == last {
                return now.then_some(true);
            }
            Some(now && (word[0] == word[1] || next))
        }
        1 => {
            let first = issued.trailing_zeros() as usize;
            (now || t < second_deadline(word, first)).then_some(now)
        }
        _ => Some(false),
    }
}

fn preview(word: &[i128], observe: impl Fn(usize) -> (bool, bool)) -> Option<Tape> {
    let mut issued = 0;
    for t in 0..word.len() - 2 {
        let (now, next) = observe(t);
        if next_override(word, t, issued, now, next)? {
            issued |= 1 << t;
        }
    }
    (issued.count_ones() == 2).then_some(issued)
}

// For two tapes, policies must issue identical offers until the first
// differing observation. After that the literal continuations can diverge.
fn common(
    dispatch: Dispatch,
    turns: usize,
    tapes: [Tape; 2],
    lookahead: impl Fn(usize) -> usize,
    rejoin: bool,
) -> bool {
    let [a, b] = tapes;
    let first_difference = (0..turns)
        .find(|&i| (i..=(i + lookahead(i)).min(turns - 1)).any(|j| enabled(a, j) != enabled(b, j)))
        .unwrap_or(turns);
    let same_prefix = (1 << first_difference) - 1;
    dispatch.offers(turns, a, rejoin).any(|x| {
        dispatch
            .offers(turns, b, rejoin)
            .any(|y| (x ^ y) & same_prefix == 0)
    })
}

#[test]
fn preview_matches_literal_offer_strings_including_short_horizons() {
    for grid in [4, 8] {
        for share in (1..grid).filter(|&p| 2 * p % grid != 0) {
            for comparator in 0..grid {
                let dispatch = Dispatch {
                    grid,
                    share,
                    comparator,
                    advance: 2,
                };
                for turns in 0..=6 {
                    let word = dispatch.word(turns);
                    for rights in 0..1 << turns {
                        let offers: Vec<_> = dispatch.offers(turns, rights, true).collect();
                        let deadlines: Vec<_> = first_deadline(&word)
                            .into_iter()
                            .flat_map(|last| 0..=last)
                            .filter(|&i| enabled(rights, i))
                            .flat_map(|i| {
                                (i + 1..=second_deadline(&word, i))
                                    .filter(move |&j| enabled(rights, j))
                                    .map(move |j| (1 << i) | (1 << j))
                            })
                            .collect();
                        assert!(deadlines.iter().all(|path| offers.contains(path)));
                        assert_eq!(deadlines.len(), offers.len());
                        let policy =
                            preview(&word, |i| (enabled(rights, i), enabled(rights, i + 1)));
                        assert_eq!(policy.is_none(), offers.is_empty());
                        assert!(policy.is_none_or(|path| offers.contains(&path)));
                    }
                }
            }
        }
    }
}

const WITNESS: Dispatch = Dispatch {
    grid: 16,
    share: 7,
    comparator: 5,
    advance: 2,
};
const EARLY: Tape = 0b0011;
const LATER: Tape = 0b1101;

#[test]
fn preview_before_first_offer_is_decisive() {
    let tapes = [EARLY, LATER];
    for (rights, expected) in [(EARLY, 0b0011), (LATER, 0b1100)] {
        assert_eq!(
            WITNESS.offers(4, rights, true).collect::<Vec<_>>(),
            [expected]
        );
    }
    assert!(!common(WITNESS, 4, tapes, |_| 0, true));
    assert!(!common(WITNESS, 4, tapes, |i| usize::from(i != 0), true));
    assert!(common(WITNESS, 4, tapes, |_| 1, true));
    // Stop before the first ordinary mismatch: no change is needed for service.
    assert!(common(WITNESS, 3, tapes, |_| 0, false));
    assert!(WITNESS.offers(3, 0, false).any(|offer| offer == 0));
    assert_eq!(WITNESS.offers(4, 0, false).next(), None);
}

#[test]
fn preview_checks_both_mismatch_deadlines_and_when_notice_is_wasteful() {
    let constant = Dispatch {
        share: 3,
        comparator: 0,
        ..WITNESS
    };
    // The first permission can be used without knowing whether the second is
    // on turn four or five; intervening ordinary sends pay the same head.
    assert!(common(constant, 6, [0b001001, 0b010001], |_| 0, true));
    // One late second permission cannot recover the turn-five mismatch.
    assert_eq!(constant.offers(6, 0b100001, true).next(), None);
    // In the alternating witness, the last legal first freeze is turn four.
    // Here the next two comparator winners match, so the second can wait to six.
    assert!(WITNESS.offers(6, 0b101000, true).any(|o| o == 0b101000));
    assert_eq!(WITNESS.offers(6, 0b110000, true).next(), None);
}

#[test]
fn credit_preview_can_require_almost_twice_the_advance() {
    for advance in 3..=5 {
        for grid in [16, 32, 64] {
            let k = advance as i128;
            let share = (grid - 1) / k;
            let r = grid - k * share;
            if share <= 2 * r {
                continue;
            }
            let dispatch = Dispatch {
                grid,
                share,
                comparator: 3 * r,
                advance,
            };
            let turns = 3 * advance - 1;
            let word = dispatch.word(turns);
            for block in word[..turns + 1].chunks_exact(advance) {
                assert!(block[..advance - 1].iter().all(|&w| w == 0));
                assert_eq!(block[advance - 1], 1);
            }
            assert_eq!(dispatch.live(), 2 * r);
            assert!(
                (1..=k).all(|steps| dispatch.step(dispatch.comparator, steps * share).1
                    != dispatch.comparator)
            );
            let interval = |from, to| (from..to).fold(0, |out, t| out | (1 as Tape) << t);
            let early = 1 | (1 << (advance - 1)) | interval(advance + 1, 2 * advance - 1);
            let last = interval(2 * advance - 1, turns);
            let missing = 2 * advance - 2;
            let premature = early ^ (1 << missing);
            let late = premature | last;
            assert_eq!((early ^ late).trailing_zeros() as usize, missing);
            assert!(dispatch.offers(turns, early, true).eq([early]));
            let mut has_last = false;
            for path in dispatch.offers(turns, late, true) {
                assert!(!enabled(path, 0));
                has_last |= path == last;
            }
            assert!(has_last);
            assert_eq!(dispatch.replay(turns, premature), Err(missing));
            let tapes = [early, late];
            assert!(!common(dispatch, turns, tapes, |_| missing - 1, true));
            assert!(common(dispatch, turns, tapes, |_| missing, true));

            // Even this whole horizon costs no repair for service alone.
            assert_eq!(dispatch.replay(turns, 0), Ok(false));
            assert_eq!(dispatch.replay(turns + 1, 0), Err(turns));
        }
    }
}

struct Sender {
    credit: Credit,
    sent: [u8; 2],
}

impl Sender {
    fn new(credit: i128) -> Self {
        Self {
            credit: Credit::from_bits(credit as u64),
            sent: [0; 2],
        }
    }

    fn send(&mut self, share: super::Share) -> (u64, u8) {
        let (paid, next) = self.credit.grant(1, share);
        self.credit = next;
        let lane = paid as usize;
        let id = [20, 10][lane] + self.sent[lane];
        self.sent[lane] += 1;
        (paid, id)
    }

    fn restart(self) -> Self {
        let credit = self.credit.bits().to_le_bytes();
        Self {
            credit: Credit::from_bits(u64::from_le_bytes(credit)),
            sent: self.sent,
        }
    }
}

#[test]
fn preview_preserves_native_fifo_sends_and_restarts_the_next_ordinary_issue() {
    let scale = NATIVE / WITNESS.grid;
    let ordinary = native_share(WITNESS.share * scale);
    let word = WITNESS.word(4);
    for rights in [EARLY, LATER] {
        let mut live = Sender::new(WITNESS.live() * scale);
        let mut comparator = Sender::new(WITNESS.comparator * scale);
        let mut issued = 0;
        let mut sends = [0; 5];
        for (t, sent) in sends.iter_mut().enumerate() {
            let (want, expected) = comparator.send(ordinary);
            let force = next_override(&word, t, issued, enabled(rights, t), enabled(rights, t + 1))
                .unwrap();
            let share = if force {
                issued |= 1 << t;
                native_share(i128::from(want) * NATIVE)
            } else {
                ordinary
            };
            let (paid, id) = live.send(share);
            assert_eq!((paid, id), (want, expected));
            *sent = id;
            if t == 0 {
                assert_ne!(live.credit, comparator.credit);
                live = live.restart();
            }
            if t >= 3 {
                assert_eq!(live.credit, comparator.credit);
                assert_eq!(live.sent, comparator.sent);
            }
        }
        assert_eq!(sends, [20, 10, 21, 11, 22]);
    }
}

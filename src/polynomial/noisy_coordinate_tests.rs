use std::{collections::BTreeMap, vec, vec::Vec};

#[path = "pipelined_coordinate_tests.rs"]
mod pipeline;

type Support = u16;
type Journal = Vec<Receipt>;
const REPLIES: [bool; 2] = [false, true];

fn bit(opening: usize, coordinate: usize) -> bool {
    opening & (1 << coordinate) != 0
}

// Independent minimax: each candidate carries its own remaining fault.
// Search every native read and both possible replies, not just repeats.
fn minimax(
    width: usize,
    live: Support,
    clean: Support,
    slots: usize,
    memo: &mut BTreeMap<(Support, Support, usize), bool>,
) -> bool {
    if live.count_ones() <= 1 {
        return true;
    }
    if slots == 0 {
        return false;
    }
    let key = (live, clean, slots);
    if let Some(&wins) = memo.get(&key) {
        return wins;
    }
    let wins = (0..width).any(|coordinate| {
        REPLIES.into_iter().all(|reply| {
            let mut next = 0;
            let mut unspent = 0;
            for opening in 0..1 << width {
                let flag = 1 << opening;
                if live & flag == 0 {
                    continue;
                }
                if bit(opening, coordinate) == reply {
                    next |= flag;
                    unspent |= clean & flag;
                } else if clean & flag != 0 {
                    next |= flag;
                }
            }
            minimax(width, next, unspent, slots - 1, memo)
        })
    });
    memo.insert(key, wins);
    wins
}

// A separate fixed-word referee enumerates the clean word and each literal
// flip, grouping transcripts rather than assuming a repetition distance.
fn fixed_exact(width: usize, word: &[usize]) -> bool {
    let mut seen = vec![None; 1 << word.len()];
    (0..1 << width).all(|opening| {
        let clean = word
            .iter()
            .enumerate()
            .fold(0, |code, (slot, &coordinate)| {
                code | (usize::from(bit(opening, coordinate)) << slot)
            });
        core::iter::once(0)
            .chain((0..word.len()).map(|slot| 1 << slot))
            .all(|flip| *seen[clean ^ flip].get_or_insert(opening) == opening)
    })
}

fn fixed_search(width: usize, word: &mut [usize], filled: usize) -> bool {
    if filled == word.len() {
        return fixed_exact(width, word);
    }
    (0..width).any(|coordinate| {
        word[filled] = coordinate;
        fixed_search(width, word, filled + 1)
    })
}

const COPIES: usize = 3;

#[test]
fn noisy_coordinate_optima_match_literal_strategy_search() {
    for width in 1..=3 {
        let live = ((1u32 << (1 << width)) - 1) as Support;
        let mut memo = BTreeMap::new();
        let adaptive = 2 * width + 1;
        assert!(!minimax(width, live, live, adaptive - 1, &mut memo));
        assert!(minimax(width, live, live, adaptive, &mut memo));
        let mut word = vec![0; COPIES * width];
        assert!(!fixed_search(width, &mut word[..COPIES * width - 1], 0));
        assert!(fixed_search(width, &mut word, 0));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Receipt {
    ready: usize,
    coordinate: usize,
    value: bool,
}

struct Run {
    opening: usize,
    flips: usize,
    elapsed: usize,
    journal: Journal,
}

impl Run {
    fn new(opening: usize, lie: Option<usize>) -> Self {
        Self {
            opening,
            flips: lie.map_or(0, |slot| 1 << slot),
            elapsed: 0,
            journal: Vec::new(),
        }
    }

    fn read(&mut self, coordinate: usize) -> bool {
        let value = bit(self.opening, coordinate) ^ bit(self.flips, self.journal.len());
        self.elapsed += 1;
        self.journal.push(Receipt {
            ready: self.elapsed,
            coordinate,
            value,
        });
        value
    }
}

fn preset(mut run: Run, width: usize) -> (Run, usize) {
    let mut answer = 0;
    for coordinate in 0..width {
        let yes: usize = (0..COPIES).map(|_| usize::from(run.read(coordinate))).sum();
        answer |= usize::from(yes > COPIES / 2) << coordinate;
    }
    (run, answer)
}

fn confirm(mut run: Run, width: usize, turnaround: usize) -> (Run, usize) {
    let mut spent = false;
    let mut answer = 0;
    for coordinate in 0..width {
        let mut value = run.read(coordinate);
        if !spent {
            let mate = run.read(coordinate);
            run.elapsed += turnaround;
            if value != mate {
                value = run.read(coordinate);
                spent = true;
            }
        }
        answer |= usize::from(value) << coordinate;
    }
    (run, answer)
}

fn candidates(
    width: usize,
    journal: &[Receipt],
    faults: usize,
) -> impl Iterator<Item = usize> + '_ {
    (0..1 << width).filter(move |&opening| {
        journal
            .iter()
            .filter(|r| bit(opening, r.coordinate) != r.value)
            .take(faults + 1)
            .count()
            <= faults
    })
}

#[test]
fn noisy_coordinate_settles_openings_not_fault_histories() {
    const SPARES: usize = 2;
    for width in 1..=4 {
        let mask = (1 << width) - 1;
        let budget = 2 * width + 1;
        for opening in 0..1 << (width + SPARES) {
            for lie in core::iter::once(None).chain((0..COPIES * width).map(Some)) {
                let (run, answer) = confirm(Run::new(opening, lie), width, 0);
                assert_eq!(answer, opening & mask);
                assert_eq!(
                    candidates(width + SPARES, &run.journal, 1).collect::<Vec<_>>(),
                    (0..1 << SPARES)
                        .map(|spare| (spare << width) | answer)
                        .collect::<Vec<_>>()
                );
                let (pre, pre_answer) = preset(Run::new(opening, lie), width);
                assert_eq!(pre_answer, answer);
                assert_eq!(
                    candidates(width + SPARES, &pre.journal, 1).count(),
                    1 << SPARES
                );
                assert!(run.journal.len() <= budget);
            }
        }
        let (early, _) = confirm(Run::new(0, Some(0)), width, 0);
        let (late, _) = confirm(Run::new(0, Some(budget - 2)), width, 0);
        let (honest, _) = confirm(Run::new(0, None), width, 0);
        assert_eq!(early.journal.len(), width + 2);
        assert_eq!(late.journal.len(), budget);
        assert_eq!(honest.journal.len(), budget - 1);
        assert_eq!(candidates(width, &late.journal[..budget - 1], 1).count(), 2);
        assert_eq!(late.journal[budget - 2].coordinate, width - 1);
        assert!(late.journal[budget - 2].value);
        assert!(!late.journal[budget - 1].value);
    }
}

#[test]
fn noisy_coordinate_turnaround_can_make_preset_win() {
    let width = 4;
    let late = Some(2 * width - 1);
    let ((free, answer), (billed, billed_answer)) = (
        confirm(Run::new(0, late), width, 0),
        confirm(Run::new(0, late), width, 1),
    );
    let (fixed, fixed_answer) = preset(Run::new(0, late), width);
    assert_eq!((answer, billed_answer, fixed_answer), (0, 0, 0));
    assert_eq!((free.elapsed, billed.elapsed, fixed.elapsed), (9, 13, 12));
    let cutoff = fixed.elapsed;
    let present = billed
        .journal
        .partition_point(|receipt| receipt.ready <= cutoff);
    assert_eq!(candidates(width, &billed.journal[..present], 1).count(), 2);
    assert_eq!(candidates(width, &fixed.journal, 1).count(), 1);
    assert_eq!(billed.journal.last().unwrap().ready, cutoff + 1);
}

// Only the largest minority can exceed half the total minority. Keep its
// original votes: the second batch never starts a fresh fault allowance.
fn batch(mut run: Run, width: usize, faults: usize, wait: usize) -> (Run, usize) {
    let copies = faults + 1;
    let mut answer = 0;
    let mut total = 0;
    let mut largest = (0, 0, 0);
    for i in 0..width {
        let yes: usize = (0..copies).map(|_| usize::from(run.read(i))).sum();
        answer |= usize::from(2 * yes > copies) << i;
        let minority = yes.min(copies - yes);
        total += minority;
        if minority > largest.0 {
            largest = (minority, i, yes);
        }
    }
    let (votes, i, mut yes) = largest;
    if 2 * votes > total {
        run.elapsed += wait;
        let extra = faults - 2 * (total - votes);
        for _ in 0..extra {
            yes += usize::from(run.read(i));
        }
        answer = (answer & !(1 << i)) | (usize::from(2 * yes > copies + extra) << i);
    }
    (run, answer)
}

#[test]
fn noisy_coordinate_one_turn_resolves_every_remaining_opening() {
    for width in 1..=3 {
        for faults in 0..=3 {
            let first = width * (faults + 1);
            let limit = first + faults;
            let mut worst = 0;
            for opening in 0..1 << width {
                for flips in (0..1_usize << limit).filter(|f| f.count_ones() as usize <= faults) {
                    let run = Run {
                        flips,
                        ..Run::new(opening, None)
                    };
                    let (run, answer) = batch(run, width, faults, 1);
                    assert_eq!(answer, opening);
                    assert!(candidates(width, &run.journal, faults).eq([opening]));
                    let mut before = candidates(width, &run.journal[..first], faults);
                    let base = before.next().unwrap();
                    let retry = before.next().map(|x| {
                        let difference = x ^ base;
                        assert!(difference.is_power_of_two());
                        difference.trailing_zeros() as usize
                    });
                    assert_eq!(before.next(), None);
                    assert_eq!(retry.is_some(), run.journal.len() > first);
                    for (slot, r) in run.journal.iter().enumerate() {
                        let coordinate = if slot < first {
                            slot / (faults + 1)
                        } else {
                            retry.unwrap()
                        };
                        assert_eq!(r.coordinate, coordinate);
                        assert_eq!(r.value, bit(opening, coordinate) ^ bit(flips, slot));
                        assert_eq!(r.ready, slot + 1 + usize::from(slot >= first));
                    }
                    worst = worst.max(run.journal.len());
                }
            }
            assert_eq!(worst, limit);
        }
    }
    // t=3. A 2:2 tie and a separate 3:1 vote leave just one extra read.
    let (short, _) = batch(
        Run {
            flips: 0b0001_0011,
            ..Run::new(0, None)
        },
        2,
        3,
        1,
    );
    assert_eq!(short.journal.len(), 9);
    // With all faults available on the tied coordinate, two more votes
    // can still split evenly. The last receipt really is necessary.
    let (long, _) = batch(
        Run {
            flips: 0b01_0000_0011,
            ..Run::new(0, None)
        },
        2,
        3,
        1,
    );
    assert!(candidates(2, &long.journal[..10], 3).eq([0, 1]));
    assert!(candidates(2, &long.journal, 3).eq([0]));
}

#[test]
fn noisy_coordinate_shared_wait_flips_the_deadline_comparison() {
    let width = 4;
    let late = 2 * width - 1;
    let cutoff = COPIES * width;
    let bills = |lie, wait| {
        let run = || Run::new(0, Some(lie));
        let attempts = [
            confirm(run(), width, wait),
            batch(run(), width, 1, wait),
            preset(run(), width),
        ];
        attempts.map(|(run, answer)| {
            assert_eq!(answer, 0);
            let on_time = run.journal.partition_point(|r| r.ready <= cutoff);
            (
                run.elapsed,
                candidates(width, &run.journal[..on_time], 1).count(),
            )
        })
    };
    let preset_bill = (cutoff, 1);
    assert_eq!(bills(0, 1), [(7, 1), (10, 1), preset_bill]);
    assert_eq!(bills(late, 1), [(13, 2), (10, 1), preset_bill]);
    assert_eq!(bills(late, 3), [(21, 2), (12, 1), preset_bill]);
    assert_eq!(bills(late, 4), [(25, 4), (13, 2), preset_bill]);
}

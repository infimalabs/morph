use std::{collections::BTreeMap, vec, vec::Vec};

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
    lie: Option<usize>,
    elapsed: usize,
    journal: Journal,
}

impl Run {
    fn new(opening: usize, lie: Option<usize>) -> Self {
        Self {
            opening,
            lie,
            elapsed: 0,
            journal: Vec::new(),
        }
    }

    fn read(&mut self, coordinate: usize) -> bool {
        let value = bit(self.opening, coordinate) ^ (self.lie == Some(self.journal.len()));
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

fn candidates(width: usize, journal: &[Receipt]) -> impl Iterator<Item = usize> + '_ {
    (0..1 << width).filter(|&opening| {
        journal
            .iter()
            .filter(|r| bit(opening, r.coordinate) != r.value)
            .take(2)
            .count()
            <= 1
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
                    candidates(width + SPARES, &run.journal).collect::<Vec<_>>(),
                    (0..1 << SPARES)
                        .map(|spare| (spare << width) | answer)
                        .collect::<Vec<_>>()
                );
                let (pre, pre_answer) = preset(Run::new(opening, lie), width);
                assert_eq!(pre_answer, answer);
                assert_eq!(
                    candidates(width + SPARES, &pre.journal).count(),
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
        assert_eq!(candidates(width, &late.journal[..budget - 1]).count(), 2);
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
    assert_eq!(candidates(width, &billed.journal[..present]).count(), 2);
    assert_eq!(candidates(width, &fixed.journal).count(), 1);
    assert_eq!(billed.journal.last().unwrap().ready, cutoff + 1);
}

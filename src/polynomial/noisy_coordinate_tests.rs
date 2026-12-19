use std::{vec, vec::Vec};

#[path = "pipelined_coordinate_tests.rs"]
mod pipeline;

type Journal = Vec<Receipt>;
const REPLIES: [bool; 2] = [false, true];

fn bit(opening: usize, coordinate: usize) -> bool {
    opening & (1 << coordinate) != 0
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
    fn new(opening: usize, flips: usize) -> Self {
        Self {
            opening,
            flips,
            elapsed: 0,
            journal: Vec::new(),
        }
    }

    fn issue(&mut self, coordinate: usize, lag: usize) -> bool {
        let value = bit(self.opening, coordinate) ^ bit(self.flips, self.journal.len());
        self.elapsed += 1;
        self.journal.push(Receipt {
            ready: self.elapsed + lag,
            coordinate,
            value,
        });
        value
    }

    fn delivered(&self, cutoff: usize) -> &[Receipt] {
        &self.journal[..self.journal.partition_point(|r| r.ready <= cutoff)]
    }
}

fn preset(mut run: Run, width: usize) -> (Run, usize) {
    let mut answer = 0;
    for coordinate in 0..width {
        let yes: usize = (0..COPIES).filter(|_| run.issue(coordinate, 0)).count();
        answer |= usize::from(yes > COPIES / 2) << coordinate;
    }
    (run, answer)
}

fn confirm(mut run: Run, width: usize, turnaround: usize) -> (Run, usize) {
    let mut spent = false;
    let mut answer = 0;
    for coordinate in 0..width {
        let mut value = run.issue(coordinate, 0);
        if !spent {
            let mate = run.issue(coordinate, 0);
            run.elapsed += turnaround;
            if value != mate {
                value = run.issue(coordinate, 0);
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
    (0..1 << width).filter(move |&opening| allowance(opening, journal, faults).is_some())
}

fn allowance(opening: usize, journal: &[Receipt], faults: usize) -> Option<usize> {
    faults.checked_sub(
        journal
            .iter()
            .filter(|r| bit(opening, r.coordinate) != r.value)
            .count(),
    )
}

#[test]
fn noisy_coordinate_settles_openings_not_fault_histories() {
    const SPARES: usize = 2;
    for width in 1..=4 {
        let mask = (1 << width) - 1;
        let budget = 2 * width + 1;
        for opening in 0..1 << (width + SPARES) {
            for flips in core::iter::once(0).chain((0..COPIES * width).map(|slot| 1 << slot)) {
                let (run, answer) = confirm(Run::new(opening, flips), width, 0);
                assert_eq!(answer, opening & mask);
                assert!(
                    candidates(width + SPARES, &run.journal, 1)
                        .eq((0..1 << SPARES).map(|spare| (spare << width) | answer))
                );
                let (pre, pre_answer) = preset(Run::new(opening, flips), width);
                assert_eq!(pre_answer, answer);
                assert_eq!(
                    candidates(width + SPARES, &pre.journal, 1).count(),
                    1 << SPARES
                );
                assert!(run.journal.len() <= budget);
            }
        }
        let (early, _) = confirm(Run::new(0, 1), width, 0);
        let (late, _) = confirm(Run::new(0, 1 << (budget - 2)), width, 0);
        let (honest, _) = confirm(Run::new(0, 0), width, 0);
        assert_eq!(early.journal.len(), width + 2);
        assert_eq!(late.journal.len(), budget);
        assert_eq!(honest.journal.len(), budget - 1);
        assert_eq!(candidates(width, &late.journal[..budget - 1], 1).count(), 2);
        assert_eq!(late.journal[budget - 2].coordinate, width - 1);
        assert!(late.journal[budget - 2].value);
        assert!(!late.journal[budget - 1].value);
    }
}

#[derive(Clone, Copy)]
struct Votes<const D: usize> {
    left: isize,
    margin: [isize; D], // ones minus zeros, clipped at ±(left+1)
}

impl<const D: usize> Votes<D> {
    fn new(faults: usize) -> Self {
        Self {
            left: faults as isize,
            margin: [0; D],
        }
    }

    fn settle(&mut self, coordinate: usize, value: bool) {
        if self.left < 0 {
            return;
        }
        let step = if value { 1 } else { -1 };
        let margin = &mut self.margin[coordinate];
        let dissent = margin.signum() == -step;
        self.left -= isize::from(dissent);
        let cap = self.left + 1;
        *margin = (*margin + step).clamp(-cap, cap);
        if dissent {
            self.margin
                .iter_mut()
                .for_each(|m| *m = (*m).clamp(-cap, cap));
        }
    }

    fn from_receipts(faults: usize, receipts: &[Receipt]) -> Self {
        let mut votes = Self::new(faults);
        for r in receipts {
            votes.settle(r.coordinate, r.value);
        }
        votes
    }

    fn last_batch(self, pending: [usize; D]) -> Option<[usize; D]> {
        let left = usize::try_from(self.left).ok()?;
        Some(core::array::from_fn(|i| {
            let margin = self.margin[i].unsigned_abs();
            if margin > left {
                0
            } else {
                (2 * left + 1 - margin).saturating_sub(pending[i])
            }
        }))
    }

    fn allowance(self, opening: usize) -> Option<usize> {
        let mut left = usize::try_from(self.left).ok()?;
        for (i, margin) in self.margin.into_iter().enumerate() {
            if bit(opening, i) != (margin > 0) {
                left = left.checked_sub(margin.unsigned_abs())?;
            }
        }
        Some(left)
    }
}

fn batch<const D: usize>(mut run: Run, faults: usize, wait: usize) -> (Run, usize) {
    let mut votes = Votes::<D>::new(faults);
    for i in 0..D {
        for _ in 0..=faults {
            votes.settle(i, run.issue(i, 0));
        }
    }
    let more = votes.last_batch([0; D]).unwrap();
    if more != [0; D] {
        run.elapsed += wait;
    }
    let mut answer = 0;
    for (i, count) in more.into_iter().enumerate() {
        for _ in 0..count {
            votes.settle(i, run.issue(i, 0));
        }
        answer |= usize::from(votes.margin[i] > 0) << i;
    }
    (run, answer)
}

#[test]
fn noisy_coordinate_one_turn_resolves_every_remaining_opening() {
    fn check<const D: usize>() {
        for faults in 0..=3 {
            let first = D * (faults + 1);
            let limit = first + faults;
            let mut worst = 0;
            for opening in 0..1 << D {
                for flips in (0..1_usize << limit).filter(|f| f.count_ones() as usize <= faults) {
                    let (run, answer) = batch::<D>(Run::new(opening, flips), faults, 1);
                    assert_eq!(answer, opening);
                    assert!(candidates(D, &run.journal, faults).eq([opening]));
                    let mut before = candidates(D, &run.journal[..first], faults);
                    let base = before.next().unwrap();
                    let retry = before.next().map(|x| {
                        let difference = x ^ base;
                        assert!(difference.is_power_of_two());
                        difference.trailing_zeros() as usize
                    });
                    assert_eq!(before.next(), None);
                    assert_eq!(retry.is_some(), run.journal.len() > first);
                    let mut votes = Votes::<D>::new(faults);
                    for (slot, r) in run.journal.iter().enumerate() {
                        let coordinate = if slot < first {
                            slot / (faults + 1)
                        } else {
                            retry.unwrap()
                        };
                        assert_eq!(r.coordinate, coordinate);
                        assert_eq!(r.value, bit(opening, coordinate) ^ bit(flips, slot));
                        assert_eq!(r.ready, slot + 1 + usize::from(slot >= first));
                        votes.settle(coordinate, r.value);
                        for word in 0..1 << D {
                            assert_eq!(
                                votes.allowance(word),
                                allowance(word, &run.journal[..=slot], faults)
                            );
                        }
                    }
                    worst = worst.max(run.journal.len());
                }
            }
            assert_eq!(worst, limit);
        }
    }
    check::<1>();
    check::<2>();
    check::<3>();
    let replay = |flips| batch::<2>(Run::new(0, flips), 3, 1).0;
    // t=3. A 2:2 tie and a separate 3:1 vote leave just one extra read.
    let short = replay(0b0001_0011);
    assert_eq!(short.journal.len(), 9);
    // With all faults available on the tied coordinate, two more votes
    // can still split evenly. The last receipt really is necessary.
    let long = replay(0b01_0000_0011);
    assert!(candidates(2, &long.journal[..10], 3).eq([0, 1]));
    assert!(candidates(2, &long.journal, 3).eq([0]));
}

#[test]
fn noisy_coordinate_shared_wait_flips_the_deadline_comparison() {
    let width = 4;
    let late = 2 * width - 1;
    let cutoff = COPIES * width;
    let bills = |lie: usize, wait| {
        let run = || Run::new(0, 1_usize << lie);
        let attempts = [
            confirm(run(), width, wait),
            batch::<4>(run(), 1, wait),
            preset(run(), width),
        ];
        attempts.map(|(run, answer)| {
            assert_eq!(answer, 0);
            (
                run.elapsed,
                candidates(width, run.delivered(cutoff), 1).count(),
            )
        })
    };
    let preset_bill = (cutoff, 1);
    assert_eq!(bills(late, 0), [(9, 1), (9, 1), preset_bill]);
    assert_eq!(bills(0, 1), [(7, 1), (10, 1), preset_bill]);
    assert_eq!(bills(late, 1), [(13, 2), (10, 1), preset_bill]);
    assert_eq!(bills(late, 3), [(21, 2), (12, 1), preset_bill]);
    assert_eq!(bills(late, 4), [(25, 4), (13, 2), preset_bill]);
}

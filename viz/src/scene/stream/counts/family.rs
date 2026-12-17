//! A flat race and a race in which the moving delay choice has its own bill.
use super::{Adaptive, DELAYS, HORIZON};
use morph::experimental::stream::lead;
use std::collections::VecDeque;

const LIMITS: [usize; 2] = [3, DELAYS];

#[derive(Debug, Default, PartialEq)]
struct Window {
    past: VecDeque<(u64, bool)>,
    loss: u128,
    silent: usize,
}

impl Window {
    fn push(&mut self, error: u64, silent: bool) {
        if self.past.len() == HORIZON {
            let (cost, skipped) = self.past.pop_front().unwrap();
            self.loss -= u128::from(cost);
            self.silent -= usize::from(skipped);
        }
        self.loss += u128::from(error);
        self.silent += usize::from(silent);
        self.past.push_back((error, silent));
    }
}

#[derive(Default, Debug, PartialEq)]
struct Totals {
    // Inner winner, flat winner, outer winner. Label zero is the median,
    // one persistence and k the actual delay; count outer gates separately.
    loss: [u128; 3],
    switches: [usize; 3],
    gate_switches: usize,
    silent: usize,
    fallback: u128,
}

#[derive(Default, Debug, PartialEq)]
pub(super) struct Races {
    median: Window,
    inner: [Window; LIMITS.len()],
    previous: [Option<([usize; 3], usize)>; LIMITS.len()],
    totals: [Totals; LIMITS.len()],
}

pub(super) struct Choices {
    methods: [usize; 3],
    gate: usize,
    values: [i64; 3],
}

impl Races {
    // No target here. Adaptive offers repeats in increasing order, with
    // persistence already charged on any tick too early for a long copy.
    pub(super) fn issue(&self, reader: &Adaptive, median: i64) -> [Choices; LIMITS.len()] {
        std::array::from_fn(|i| {
            let copies = &reader.offers()[..LIMITS[i]];
            let longer = copies[1..]
                .iter()
                .map(|o| (!o.fallback).then_some((o.loss, o.silent)));
            let member = lead(longer.clone()).map_or(1, |(j, _)| j + 2);
            let baselines = [Some((copies[0].loss, 0)), Some((self.median.loss, 0))];
            let flat = lead(baselines.into_iter().chain(longer)).unwrap().0;
            let history = &self.inner[i];
            let family = (member != 1).then_some((history.loss, history.silent));
            let gate = lead(baselines.into_iter().chain([family])).unwrap().0;
            let methods = [
                member,
                match flat {
                    0 => 1,
                    1 => 0,
                    k => k,
                },
                [1, 0, member][gate],
            ];
            let values = methods.map(|k| if k == 0 { median } else { copies[k - 1].value });
            Choices {
                methods,
                gate,
                values,
            }
        })
    }

    pub(super) fn settle(&mut self, choices: [Choices; LIMITS.len()], median: i64, count: i64) {
        self.median.push(count.abs_diff(median), false);
        for (
            i,
            Choices {
                methods,
                gate,
                values,
            },
        ) in choices.into_iter().enumerate()
        {
            let errors = values.map(|v| count.abs_diff(v));
            let silent = methods[0] == 1;
            self.inner[i].push(errors[0], silent);
            let total = &mut self.totals[i];
            if silent {
                total.silent += 1;
                total.fallback += u128::from(errors[0]);
            }
            if let Some((old, last)) = self.previous[i].replace((methods, gate)) {
                for (n, (a, b)) in total.switches.iter_mut().zip(old.into_iter().zip(methods)) {
                    *n += usize::from(a != b);
                }
                total.gate_switches += usize::from(last != gate);
            }
            for (loss, error) in total.loss.iter_mut().zip(errors) {
                *loss += u128::from(error);
            }
        }
    }

    pub(super) fn gap(&mut self) {
        self.median = Window::default();
        self.inner = Default::default();
        self.previous = Default::default();
    }

    pub(super) fn report(&self) {
        for (limit, total) in LIMITS.into_iter().zip(&self.totals) {
            println!("copies 2..={limit}, inner/flat/outer {total:?}");
        }
    }
}

#[test]
fn counts_keep_paid_choices_not_the_current_winners_past() {
    // On 0 4 4 0 the chosen longer copies pay 4 (silent), 4 (two)
    // and 0 (three). Delay three alone paid only 4. Its offer is 4;
    // flat takes it, but the family's 8 ties persistence so outer says 0.
    for last in [0, 4, 8] {
        let s = super::replay(&[0, 4, 4, 0, last].map(Some));
        let total = &s.races.totals[0];
        let miss = u128::from(last.abs_diff(4));
        assert_eq!((total.silent, total.fallback), (1, 4));
        assert_eq!(total.loss, [8 + miss, 8 + miss, 8 + last as u128]);
    }
    let run = [Some(0), Some(4), Some(4), Some(0), Some(8)];
    let twice = super::replay(&[&run[..], &[None], &run].concat());
    assert_eq!(twice.races.totals[0].loss, [24, 24, 32]);
    assert_eq!(twice.races.totals[0].switches, [4, 2, 0]);
}

#[test]
fn counts_keep_family_races_on_the_same_bins() {
    fn rhythm(i: usize) -> i64 {
        [0, 3, 1, 4, 1][i % 5]
    }
    let change = |i: usize| {
        if i < 180 {
            rhythm(i)
        } else {
            [10, 2, 7][i % 3]
        }
    };
    let bursts = |i: usize| {
        let level = super::golden((i * i) as u64) >> 56;
        level.saturating_sub(230) as i64
    };
    type Tape = fn(usize) -> i64;
    let cases: [(&str, Tape); 3] = [("rhythm", rhythm), ("change", change), ("bursts", bursts)];
    for (name, word) in cases {
        let bins: Vec<_> = (0..360).map(|i| Some(word(i))).collect();
        let plain = super::report(name, &bins);
        let mixed = super::report("shuffled", &super::shuffled(&bins));
        assert_eq!((plain.scored, mixed.scored), (359, 359));
        if name == "rhythm" {
            let loss = plain.races.totals[1].loss[2];
            assert!(loss < plain.races.totals[0].loss[2]);
            assert!(loss < plain.loss.median && loss < mixed.races.totals[1].loss[2]);
        }
    }
}

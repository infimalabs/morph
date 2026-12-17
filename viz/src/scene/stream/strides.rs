//! Blind scalar replay. Strides compete on the same receipts, not on the
//! residuals of the windows that supplied their laws.
use super::{LEARN, ORDER, Settings, Stream, rank};

mod correction;
mod local;
mod receipts;
mod residuals;
mod scalar;

fn draw(state: &mut u32) -> u32 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    *state
}

pub(super) fn shuffle<T>(items: &mut [T], state: &mut u32) {
    for end in (1..items.len()).rev() {
        let index = (u64::from(draw(state)) * (end + 1) as u64) >> 32;
        items.swap(end, index as usize);
    }
}

const STRIDES: [usize; 4] = [1, 2, 3, 6];
const TRIAL: usize = 60;
const HISTORY: usize = 6 * LEARN;

struct Race {
    words: std::collections::VecDeque<i64>,
    scores: [[i8; 4]; TRIAL],
    total: [i16; 4],
    slot: usize,
}

fn score(prediction: Option<i64>, word: i64) -> i8 {
    match prediction {
        None => 0,
        Some(value) if value == word => 1,
        Some(_) => -1,
    }
}

impl Race {
    fn new() -> Self {
        Self {
            words: std::collections::VecDeque::with_capacity(HISTORY),
            scores: [[0; 4]; TRIAL],
            total: [0; 4],
            slot: 0,
        }
    }

    // Only one strand per stride is due now. Look backwards from its
    // preceding sample, without assuming where a frame starts.
    fn forecast(&self, stride: usize) -> Option<i64> {
        let start = self.words.len().checked_sub(stride * LEARN)?;
        let window: [_; LEARN] = std::array::from_fn(|i| self.words[start + i * stride]);
        let fit = rank::infer(&window, ORDER).ok()?;
        rank::next_word(&fit.law, &window)
    }

    fn choice(&self) -> Option<usize> {
        // At least 45 net hits in 60 trials. Keep the smallest stride on
        // ties. A winning arm unable to forecast now still abstains.
        let best = *self.total.iter().max().unwrap();
        self.total.iter().position(|&s| s == best && s >= 45)
    }

    fn push(&mut self, word: i64) -> [i8; 4] {
        let scores = STRIDES.map(|d| score(self.forecast(d), word));
        for (i, total) in self.total.iter_mut().enumerate() {
            *total += i16::from(scores[i] - self.scores[self.slot][i]);
        }
        self.scores[self.slot] = scores;
        self.slot = (self.slot + 1) % TRIAL;
        if self.words.len() == HISTORY {
            self.words.pop_front();
        }
        self.words.push_back(word);
        scores
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
struct Score {
    right: usize,
    wrong: usize,
    withheld: usize,
}

impl Score {
    fn add(&mut self, outcome: i8) {
        match outcome {
            1 => self.right += 1,
            -1 => self.wrong += 1,
            _ => self.withheld += 1,
        }
    }
}

// The scorer alone knows which run a word belongs to. Neither the ordinary
// Stream control nor the competition restarts at a change of run.
fn run() -> impl FnMut(&str, &[i64]) -> ([Score; 6], Option<usize>) {
    let mut previous = None;
    let mut stream = Stream::new(&Settings::default(), &[1.0], 1).unwrap();
    let mut race = Race::new();
    move |label, input| {
        let mut report = [Score::default(); 6];
        let mut filled = [Score::default(); 3];
        let mut last = None;
        for &word in input {
            let chosen = race.choice();
            let arms = race.push(word);
            for (arm, outcome) in report.iter_mut().zip(arms) {
                arm.add(outcome);
            }
            let selected = chosen.map_or(0, |i| arms[i]);
            let ordinary = score(stream.pending.map(|(_, value)| value), word);
            report[4].add(selected);
            report[5].add(ordinary);
            let repeat = score(previous, word);
            for (count, outcome) in filled.iter_mut().zip([arms[0], selected, ordinary]) {
                count.add(if outcome == 0 { repeat } else { outcome });
            }
            previous = Some(word);
            stream.push(word);
            last = chosen.map(|i| STRIDES[i]);
        }
        print!("{label}: 1 2 3 6 choice Stream (right/wrong/withheld)");
        for s in report {
            print!("  {}/{}/{}", s.right, s.wrong, s.withheld);
        }
        println!("; last stride {last:?}");
        print!("  repeating when silent: 1 choice Stream");
        for s in filled {
            print!("  {}/{}/{}", s.right, s.wrong, s.withheld);
        }
        println!();
        (report, last)
    }
}

// 20 cos(2πt/9) in whole counts, shifted by one third-cycle per channel.
// 3.47 is taken as 4, not 3, so the three channels sum to zero.
pub(super) fn frame(t: usize) -> [i64; 3] {
    [0, 6, 3].map(|d| [20, 15, 4, -10, -19, -19, -10, 4, 15][(t + d) % 9])
}

#[test]
fn blind_strides_track_a_damaged_and_repaired_interleave() {
    let clean: Vec<_> = (0..90).flat_map(frame).collect();
    for offset in 0..3 {
        let (scores, last) = run()("rotated start", &clean[offset..]);
        assert_eq!(last, Some(3));
        assert_eq!(scores[2].right, clean.len() - offset - 3 * LEARN);
        assert!(scores[4].right > scores[0].right);
        // Stream learns the delay x^27 - 1 once 78 words repeat at 27, each
        // window of the law twice over and 20 more, then keeps every forecast.
        let learned = clean.len() - offset - 78;
        assert_eq!((scores[5].right, scores[5].wrong), (learned, 0));
        assert_eq!(scores[4].withheld, 3 * LEARN + 45);
    }
    let mut read = run();
    read("clean", &clean);
    let dirt: Vec<_> = clean
        .iter()
        .enumerate()
        .map(|(i, &x)| x + (morph::turn::golden(i as u64) >> 62) as i64 - 2)
        .collect();
    let (dirty, last) = read("dirt", &dirt);
    assert!(dirty[4].wrong > 0 && last.is_none());
    let stuck: Vec<_> = clean
        .chunks_exact(3)
        .flat_map(|row| [row[0], 0, row[2]])
        .collect();
    let (broken, last) = read("stuck B", &stuck);
    assert!(broken[4].right > 0 && last == Some(3));
    let (repair, last) = read("repair", &clean);
    assert!(repair[4].wrong > 0 && last == Some(3));
    let (slip, last) = read("lost scalar", &clean[1..]);
    assert!(slip[4].wrong > 0 && slip[4].withheld > 0 && last == Some(3));
}

#[test]
fn blind_strides_decline_unsupported_and_redundant_splits() {
    let single: Vec<_> = (0..270).map(|t| frame(t)[0]).collect();
    let (scores, last) = run()("one wave", &single);
    assert_eq!(last, Some(1));
    assert!(scores[0].right > scores[2].right);
    let sum: Vec<i64> = (0..270).map(|t| frame(t).into_iter().sum()).collect();
    assert_eq!(sum, [0; 270]);
    let (scores, last) = run()("balanced sum or silence", &sum);
    assert_eq!(last, Some(1));
    assert_eq!(scores[4].wrong, 0);
    let mut state = 1_u32;
    let noise: Vec<_> = (0..270)
        .map(|_| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            i64::from(state >> 27) - 16
        })
        .collect();
    let (scores, last) = run()("unstructured", &noise);
    assert_eq!(last, None);
    assert_eq!(scores[4].withheld, noise.len());
}

pub(super) const DELAYS: usize = 12;
pub(super) const WARMUP: usize = DELAYS + TRIAL;

#[derive(Default)]
struct Losses {
    fixed: [u128; DELAYS],
    choices: [usize; DELAYS],
    chosen: u128,
    ties: usize,
}

// Both levels repeat a past word. Keep just enough history to remove
// the oldest loss at lag twelve before writing over its operand.
pub(super) struct Lags {
    history: [i128; WARMUP],
    seen: usize,
    recent: [u128; DELAYS],
    choices: [usize; DELAYS],
    ties: usize,
}

impl Lags {
    pub(super) fn new() -> Self {
        Self {
            history: [0; WARMUP],
            seen: 0,
            recent: [0; DELAYS],
            choices: [0; DELAYS],
            ties: 0,
        }
    }

    fn restart(&mut self) {
        self.seen = 0;
        self.recent.fill(0);
    }

    fn back(&self, delay: usize) -> i128 {
        self.history[(self.seen - delay) % WARMUP]
    }

    pub(super) fn choose(&mut self) -> Option<i128> {
        if self.seen < WARMUP {
            return None;
        }
        let best = *self.recent.iter().min().unwrap();
        let mut winners = (0..DELAYS).filter(|&j| self.recent[j] == best);
        let chosen = winners.next().unwrap();
        self.ties += usize::from(winners.next().is_some());
        self.choices[chosen] += 1;
        Some(self.back(1 + chosen))
    }

    pub(super) fn settle(&mut self, word: i128) -> [u128; DELAYS] {
        let mut losses = [0; DELAYS];
        if self.seen >= DELAYS {
            for (j, loss) in losses.iter_mut().enumerate() {
                *loss = word.abs_diff(self.back(1 + j));
                if self.seen >= WARMUP {
                    let old = self.back(TRIAL).abs_diff(self.back(TRIAL + 1 + j));
                    self.recent[j] -= old;
                }
                self.recent[j] += *loss;
            }
        }
        self.history[self.seen % WARMUP] = word;
        self.seen += 1;
        losses
    }
}

// Predict by repeating an earlier word. All lags have the same 60
// settled errors before the first decision, including lag twelve.
fn delays(label: &str, words: &[i64]) -> Losses {
    let mut result = Losses::default();
    let mut lags = Lags::new();
    for &actual in words {
        let prediction = lags.choose();
        let losses = lags.settle(i128::from(actual));
        if let Some(prediction) = prediction {
            result.chosen += i128::from(actual).abs_diff(prediction);
            for (total, loss) in result.fixed.iter_mut().zip(losses) {
                *total += loss;
            }
        }
    }
    result.choices = lags.choices;
    result.ties = lags.ties;
    println!(
        "{label}: absolute loss at lags 1..={DELAYS} {:?}, chosen {}; selections {:?}, ties {}",
        result.fixed, result.chosen, result.choices, result.ties
    );
    result
}

#[test]
fn blind_delays_compare_unseen_words_and_count_aliases() {
    // Five steadily rising, widely separated counters. Waiting ten words
    // instead of five doubles the error; the chooser gets no row width.
    let counters: Vec<_> = (0..40)
        .flat_map(|t| (0..5).map(move |j| 1000 * j + t))
        .collect();
    let result = delays("five counters", &counters);
    let scored = counters.len() - WARMUP;
    assert_eq!(result.choices[4], scored);
    assert_eq!(result.chosen, scored as u128);
    assert_eq!(result.fixed[9], 2 * result.chosen);
    assert_eq!(result.ties, 0);

    let mut constant = [0; WARMUP + 1];
    let tied = delays("constant", &constant);
    assert_eq!(tied.fixed, [0; DELAYS]);
    assert_eq!((tied.ties, tied.choices[0]), (1, 1));
    // All lags miss the last warmup word equally. Seeing the next zero
    // before choosing would let the winner avoid this miss.
    constant[WARMUP - 1] = 1;
    let surprise = delays("one pulse", &constant);
    assert_eq!(
        (surprise.ties, surprise.chosen, surprise.fixed[1]),
        (1, 1, 0)
    );
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn rennes_blind_interleave() {
    let mut rows = super::rennes::recording();
    let sums: Vec<i64> = rows.iter().map(|row| row.iter().sum()).collect();
    let (ordered, _) = run()("V1 V2 V3", rows.as_flattened());
    let (summed, _) = run()("row sum", &sums);
    let intact = delays("V1 V2 V3", rows.as_flattened());
    let sum = delays("row sum", &sums);
    assert_eq!(intact.choices[2], rows.len() * 3 - WARMUP);
    assert_eq!(sum.choices[0], sums.len() - WARMUP);
    assert_eq!(
        (intact.fixed[0], intact.chosen),
        (35_711_298_153, 63_384_692)
    );
    assert_eq!(sum.chosen, 4_822_259);

    // A fresh Fisher-Yates permutation within each tick, never across it.
    let mut state = 1_u32;
    for (row, &sum) in rows.iter_mut().zip(&sums) {
        shuffle(row, &mut state);
        assert_eq!(row.iter().sum::<i64>(), sum);
    }
    let (shuffled, _) = run()("permuted", rows.as_flattened());
    let mixed = delays("permuted", rows.as_flattened());
    assert_eq!(
        (mixed.fixed[0], mixed.chosen),
        (31_757_824_266, 23_237_815_942)
    );
    assert_eq!(mixed.choices[0], 0);
    assert!(mixed.choices[1..].iter().all(|&count| count > 0));
    assert_eq!(intact.ties + sum.ties + mixed.ties, 0);
    for (scores, count) in [
        (ordered, rows.len() * 3),
        (summed, rows.len()),
        (shuffled, rows.len() * 3),
    ] {
        assert_eq!(scores[4].withheld, count);
    }
}

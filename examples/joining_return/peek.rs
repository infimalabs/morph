//! Counterfactuals on a closed prefix of a passive tape. Nothing rewinds its writer.
use morph::experimental::joining::{long_next, long_prev, short_next, short_prev};

#[path = "inverse.rs"]
pub(super) mod inverse;

const TICKS: usize = 48;
const TAPES: usize = 128;
type Window = [i64; 5];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Rule {
    Golden,
    Short,
    Long,
}
use Rule::{Golden, Long, Short};
const RULES: [Rule; 3] = [Golden, Short, Long];

impl Rule {
    fn sum(self, [u, _, a, b, c]: Window) -> i64 {
        match self {
            Golden => b + c,
            Short => a + b,
            Long => u + c,
        }
    }

    fn peek(self, w @ [_, _, a, b, c]: Window) -> i64 {
        match self {
            Golden => {
                let (x, y) = (c, b + c);
                assert_eq!((y - x, x), (b, c));
                y
            }
            Short => {
                let next = short_next([a, b, c]).unwrap();
                assert_eq!(short_prev(next), Some([a, b, c]));
                next[2]
            }
            Long => {
                let next = long_next(w).unwrap();
                assert_eq!(long_prev(next), Some(w));
                next[4]
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Arm {
    Last,
    Fixed(Rule),
    Recent,
    Direct,
    Undo,
}
use Arm::{Direct, Fixed, Last, Recent, Undo};
const ARMS: [(&str, Arm); 7] = [
    ("last", Last),
    ("golden", Fixed(Golden)),
    ("short", Fixed(Short)),
    ("long", Fixed(Long)),
    ("recent", Recent),
    ("direct", Direct),
    ("undo", Undo),
];

#[derive(Default, Clone, Copy)]
struct Score {
    wrong: usize,
    work: usize,
    switches: usize,
    deeper: usize,
    max_depth: usize,
}

impl Score {
    fn bill(self) -> usize {
        self.work + 16 * self.wrong
    }
    fn add(&mut self, s: Self) {
        self.wrong += s.wrong;
        self.work += s.work;
        self.switches += s.switches;
        self.deeper += s.deeper;
        self.max_depth = self.max_depth.max(s.max_depth);
    }
}

// Choose the lexicographically smallest vector of absolute errors, newest tick first.
// `history` ends at the last settled outcome; each six-word slice is input plus label.
fn select(arm: Arm, history: &[i64], incumbent: Rule, score: &mut Score) -> Rule {
    let mut live = 0b111u8;
    let mut depth = 0;
    for row in history.windows(6).rev() {
        depth += 1;
        let w = row[..5].try_into().unwrap();
        let mut best = u64::MAX;
        let mut ties = 0;
        for rule in RULES {
            let bit = 1 << rule as u8;
            if live & bit == 0 {
                continue;
            }
            let n = if matches!(arm, Undo) {
                score.work += 2;
                rule.peek(w)
            } else {
                score.work += 1;
                rule.sum(w)
            };
            let error = n.abs_diff(row[5]);
            if error < best {
                ties = 0;
                best = error;
            }
            if error == best {
                ties |= bit;
            }
        }
        live = ties;
        if live.is_power_of_two() || matches!(arm, Recent) {
            break;
        }
    }
    score.deeper += usize::from(depth > 1);
    score.max_depth = score.max_depth.max(depth);
    if live & (1 << incumbent as u8) != 0 {
        incumbent
    } else {
        RULES[live.trailing_zeros() as usize]
    }
}

struct Rng(u64);
impl Rng {
    fn below(&mut self, limit: u64) -> u64 {
        // SplitMix64. Rejection keeps even the ternary rule draw unbiased.
        loop {
            self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
            z ^= z >> 31;
            if z >= limit.wrapping_neg() % limit {
                return z % limit;
            }
        }
    }
}

fn run(seed: u64, regime: usize, shocks: bool) -> [Score; ARMS.len()] {
    let mut rng = Rng(seed);
    let mut tape = [0; 5 + TICKS];
    for x in &mut tape[..5] {
        *x = rng.below(17) as i64 - 8;
    }
    let mut hidden = rng.below(3) as usize;
    let mut mode = [Short; ARMS.len()];
    let mut missed = [false; ARMS.len()];
    let mut scores = [Score::default(); ARMS.len()];
    for t in 5..tape.len() {
        let w: Window = tape[t - 5..t].try_into().unwrap();
        let mut predictions = [0; ARMS.len()];
        for (i, (_, arm)) in ARMS.iter().copied().enumerate() {
            let rule = match arm {
                Last => {
                    predictions[i] = w[4];
                    continue;
                }
                Fixed(rule) => rule,
                _ if missed[i] => select(arm, &tape[..t], mode[i], &mut scores[i]),
                _ => mode[i],
            };
            if !matches!(arm, Fixed(_)) {
                scores[i].switches += usize::from(rule != mode[i]);
            }
            mode[i] = rule;
            scores[i].work += 1;
            predictions[i] = rule.sum(w);
        }
        assert!(mode[5] == mode[6] && predictions[5] == predictions[6]);
        // All proposals made. Only now does the passive source take its hidden step.
        if regime == 2 {
            hidden = rng.below(3) as usize;
        } else if regime == 1 && rng.below(8) == 0 {
            hidden = (hidden + 1 + rng.below(2) as usize) % 3;
        }
        let mut actual = RULES[hidden].sum(w);
        if shocks && rng.below(8) == 0 {
            actual += if rng.below(2) == 0 { -1 } else { 1 };
        }
        tape[t] = actual;
        for (i, prediction) in predictions.into_iter().enumerate() {
            missed[i] = prediction != actual;
            scores[i].wrong += usize::from(missed[i]);
        }
    }
    scores
}

pub(super) fn report() {
    let mut worst = [0.0_f64; ARMS.len()];
    for (regime, name) in ["held", "switch", "iid"].into_iter().enumerate() {
        for shocks in [false, true] {
            let mut totals = [Score::default(); ARMS.len()];
            let mut reference = [0; 2];
            let mut pairs = [[0; 3]; ARMS.len()];
            for k in 0..TAPES {
                let seed = ((2 * regime + usize::from(shocks)) * TAPES + k) as u64;
                let scores = run(0xf48c_1d07 ^ seed, regime, shocks);
                let best = scores.iter().map(|s| s.bill()).min().unwrap();
                let recent = scores[4];
                reference[0] += usize::from(recent.wrong * 4 <= TICKS);
                reference[1] += usize::from(recent.bill() * 100 <= best * 105);
                for (i, score) in scores.into_iter().enumerate() {
                    totals[i].add(score);
                    let cmp = score.bill().cmp(&recent.bill());
                    pairs[i][if cmp.is_lt() {
                        0
                    } else if cmp.is_eq() {
                        1
                    } else {
                        2
                    }] += 1;
                }
            }
            let best = totals.iter().map(|s| s.bill()).min().unwrap();
            println!(
                "{name} shocks={shocks}; recent tapes >=75% exact, within 5% of best bill: {reference:?} / {TAPES}"
            );
            for (i, s) in totals.into_iter().enumerate() {
                let gap = 100.0 * (s.bill() - best) as f64 / best as f64;
                worst[i] = worst[i].max(gap);
                println!(
                    "  {}: exact {}/{} work {} bill {} (+{gap:.2}%) switches {} deeper {} max {} vs recent {:?}",
                    ARMS[i].0,
                    TICKS * TAPES - s.wrong,
                    TICKS * TAPES,
                    s.work,
                    s.bill(),
                    s.switches,
                    s.deeper,
                    s.max_depth,
                    pairs[i]
                );
            }
        }
    }
    for ((name, _), gap) in ARMS.iter().zip(worst) {
        println!("{name} worst: {gap:.2}%");
    }
}

//! Price a causal choice of direction, not a rewind of an observed outcome.
use super::{RULES, Rng, TAPES, TICKS, Window};
use morph::experimental::joining::{long_next, long_prev, short_next, short_prev};

const FORWARD: usize = 0;
const REVERSE: usize = 3;

fn scalar(law: usize, w @ [u, v, a, b, c]: Window) -> i64 {
    match law {
        0..3 => RULES[law].sum(w),
        3 => b - c,
        4 => a - c,
        5 => u - v,
        _ => unreachable!(),
    }
}

fn step(law: usize, w @ [u, v, a, b, c]: Window) -> i64 {
    match law {
        0 => (c, b + c).1,
        1 => short_next([a, b, c]).unwrap()[2],
        2 => long_next(w).unwrap()[4],
        3 => (b - c, c).0,
        4 => short_prev([c, b, a]).unwrap()[0],
        5 => long_prev([c, b, a, v, u]).unwrap()[0],
        _ => unreachable!(),
    }
}

#[derive(Clone, Copy)]
enum Bank {
    Fixed(usize),
    Half(usize),
    Full,
    Map,
    Staged,
    TwoMiss,
}
use Bank::{Fixed, Full, Half, Map, Staged, TwoMiss};
const BANKS: [(&str, Bank); 12] = [
    ("+G", Fixed(0)),
    ("+S", Fixed(1)),
    ("+L", Fixed(2)),
    ("-G", Fixed(3)),
    ("-S", Fixed(4)),
    ("-L", Fixed(5)),
    ("forward", Half(FORWARD)),
    ("reverse", Half(REVERSE)),
    ("full-scalar", Full),
    ("full-map", Map),
    ("staged", Staged),
    ("two-miss", TwoMiss),
];
const REFERENCE: usize = 8;

#[derive(Clone, Copy, Default)]
struct Score {
    wrong: usize,
    work: usize,
    switches: usize,
    helped: usize,
    hurt: usize,
    opens: usize,
}
impl Score {
    fn bill(self) -> usize {
        self.work + self.switches + 16 * self.wrong
    }
    fn add(&mut self, s: Self) {
        self.wrong += s.wrong;
        self.work += s.work;
        self.switches += s.switches;
        self.helped += s.helped;
        self.hurt += s.hurt;
        self.opens += s.opens;
    }
}

impl Bank {
    fn eval(self, law: usize, w: Window) -> i64 {
        if matches!(self, Map) {
            step(law, w)
        } else {
            scalar(law, w)
        }
    }

    fn choose(
        self,
        old: usize,
        misses: usize,
        previous: Window,
        label: i64,
        s: &mut Score,
    ) -> usize {
        if let Fixed(i) = self {
            return i;
        }
        if misses == 0 || (matches!(self, TwoMiss) && misses == 1) {
            return old;
        }
        let first = match self {
            Half(start) => start,
            Staged => (old / 3) * 3,
            _ => FORWARD,
        };
        let mut best = (u64::MAX, true, old);
        for start in [first, REVERSE - first] {
            for law in start..start + 3 {
                s.work += 1;
                best = best.min((self.eval(law, previous).abs_diff(label), law != old, law));
            }
            if matches!(self, Half(_)) || (matches!(self, Staged) && best.0 == 0) {
                break;
            }
            if matches!(self, Staged) && start == first {
                s.opens += 1;
            }
        }
        best.2
    }
}

fn stream(seed: u64, source: usize, shocks: bool) -> [Score; BANKS.len()] {
    let mut rng = Rng(seed);
    let mut w = std::array::from_fn(|_| rng.below(17) as i64 - 8);
    let mut prev = w;
    let mut family = rng.below(3) as usize;
    let mut reversed = source == 1 || (source == 2 && rng.below(2) != 0);
    let mut modes = BANKS.map(|(_, b)| match b {
        Fixed(i) => i,
        Half(start) => start + 1,
        _ => 1,
    });
    let mut misses = [0; BANKS.len()];
    let mut scores = [Score::default(); BANKS.len()];
    for _ in 0..TICKS {
        let old = modes;
        let mut predictions = [0; BANKS.len()];
        for (i, (_, bank)) in BANKS.iter().copied().enumerate() {
            modes[i] = bank.choose(old[i], misses[i], prev, w[4], &mut scores[i]);
            predictions[i] = bank.eval(modes[i], w);
            scores[i].work += 1;
        }
        assert_eq!((modes[8], predictions[8]), (modes[9], predictions[9]));
        if source == 3 {
            family = rng.below(3) as usize;
            reversed = rng.below(2) != 0;
        } else {
            if rng.below(8) == 0 {
                family = (family + 1 + rng.below(2) as usize) % 3;
            }
            if source == 2 && rng.below(8) == 0 {
                reversed = !reversed;
            }
        }
        let mut truth = step(family + REVERSE * usize::from(reversed), w);
        if shocks && rng.below(8) == 0 {
            truth += if rng.below(2) == 0 { -1 } else { 1 };
        }
        for (i, forecast) in predictions.into_iter().enumerate() {
            let wrong = forecast != truth;
            scores[i].wrong += usize::from(wrong);
            misses[i] = if wrong { misses[i] + 1 } else { 0 };
            if modes[i] != old[i] {
                let old_wrong = scalar(old[i], w) != truth; // scorer only; passive source
                scores[i].switches += 1;
                scores[i].hurt += usize::from(!old_wrong && wrong);
                scores[i].helped += usize::from(old_wrong && !wrong);
            }
        }
        prev = w;
        w = [w[1], w[2], w[3], w[4], truth];
    }
    scores
}

pub(crate) fn report() {
    let mut worst = [0.0_f64; BANKS.len()];
    for (source, name) in ["forward", "reverse", "flips", "iid"]
        .into_iter()
        .enumerate()
    {
        for shocks in [false, true] {
            let mut totals = [Score::default(); BANKS.len()];
            let mut ref_success = [0; 2];
            for k in 0..TAPES {
                let id = (source * 2 + usize::from(shocks)) * TAPES + k;
                let scores = stream(0x5aca_1973 ^ id as u64, source, shocks);
                let cheapest = scores.iter().map(|s| s.bill()).min().unwrap();
                let r = scores[REFERENCE];
                ref_success[0] += usize::from(r.wrong * 4 <= TICKS);
                ref_success[1] += usize::from(100 * r.bill() <= 105 * cheapest);
                for (total, s) in totals.iter_mut().zip(scores) {
                    total.add(s);
                }
            }
            let best = totals.iter().map(|s| s.bill()).min().unwrap();
            println!(
                "{name} shocks={shocks} full-scalar reference exact-target/bill-target {ref_success:?} / {TAPES}; best mean {:.2}",
                best as f64 / TAPES as f64
            );
            for (i, s) in totals.into_iter().enumerate() {
                let gap = 100.0 * (s.bill() - best) as f64 / best as f64;
                worst[i] = worst[i].max(gap);
                println!(
                    "  {}: bill {} (+{gap:.2}%) correct {}/{} work {} switches {} helped/hurt {}/{} opened {}",
                    BANKS[i].0,
                    s.bill(),
                    TAPES * TICKS - s.wrong,
                    TAPES * TICKS,
                    s.work,
                    s.switches,
                    s.helped,
                    s.hurt,
                    s.opens
                );
            }
        }
    }
    for ((name, _), gap) in BANKS.iter().zip(worst) {
        println!("{name} worst +{gap:.2}%");
    }
}

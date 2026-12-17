//! Exact, unwrapped fixtures: a bounded seed can fit in one sufficiently late word.
use super::{RHO, cube, get, history};
use morph::ring::Plastic;

struct LateWord {
    tick: usize,
    bound: i64,
    peak: i64,
    previous: [(i64, i64); 2], // numerator and positive denominator, oldest first
}

impl LateWord {
    // Small signed fixture (ticks 2..=23, bound 3); no root evaluation or codebook.
    fn certified(tick: usize, bound: i64) -> Option<Self> {
        let a = (2..tick).try_fold(Plastic([1, 0, 0]), |r, _| RHO.checked_mul(r))?;
        let b = RHO.checked_mul(a)?;
        let row = RHO.checked_mul(b)?;
        let narrow = |Plastic([a, b, c])| {
            Some([
                i64::try_from(a).ok()?,
                i64::try_from(b).ok()?,
                i64::try_from(c).ok()?,
            ])
        };
        let (a, b, row) = (narrow(a)?, narrow(b)?, narrow(row)?);
        let predictor = |target: [i64; 3]| {
            target.into_iter().zip(row).find(|&(p, q)| {
                let width: i64 = target
                    .iter()
                    .zip(row)
                    .map(|(&t, r)| (q * t - p * r).abs())
                    .sum();
                2 * bound * width < q
            })
        };
        Some(Self {
            tick,
            bound,
            peak: bound * row.iter().sum::<i64>(),
            previous: [predictor(a)?, predictor(b)?],
        })
    }

    fn decode(&self, word: i64) -> Option<[i64; 3]> {
        if !(-self.peak..=self.peak).contains(&word) {
            return None;
        }
        let [a, b] = self
            .previous
            .map(|(p, q)| (2 * p * word + q).div_euclid(2 * q));
        let mut x = [a, b, word];
        for _ in 2..self.tick {
            x = [x[2] - x[0], x[0], x[1]];
        }
        x.iter().all(|v| v.abs() <= self.bound).then_some(x)
    }
}

#[test]
fn one_delayed_word_has_three_distinct_recovery_thresholds() {
    let bound = 3;
    let seeds = cube(bound);
    let tapes: Vec<_> = seeds
        .iter()
        .map(|s| history(get("plastic"), s, 24))
        .collect();
    let mut gaps = Vec::new();
    for t in 0..24 {
        let mut words: Vec<_> = tapes.iter().map(|x| x[t]).collect();
        words.sort_unstable();
        gaps.push(words.windows(2).map(|w| w[1] - w[0]).min().unwrap());
    }
    assert_eq!(gaps.iter().position(|&g| g > 0), Some(18)); // first injective codebook
    assert_eq!(
        (2..24).find(|&t| LateWord::certified(t, bound).is_some()),
        Some(20)
    );
    assert_eq!(gaps.iter().position(|&g| g >= 3), Some(23)); // first ±1 correction

    let exact = LateWord::certified(20, bound).unwrap();
    let spaced = LateWord::certified(23, bound).unwrap();
    assert_eq!((exact.peak, spaced.peak), (600, 1395));
    assert_eq!(exact.decode(1), None); // in range, not in the image
    let pair = [[-2, 0, 2], [2, 0, -1]].map(|s| history(get("plastic"), &s, 24));
    for (t, expected) in [(17, [14, 14]), (20, [32, 33]), (23, [74, 77])] {
        assert_eq!(pair.each_ref().map(|x| x[t]), expected);
    }
    for (seed, tape) in seeds.iter().zip(tapes) {
        let expected: [i64; 3] = seed.as_slice().try_into().unwrap();
        assert_eq!(exact.decode(tape[20]), Some(expected));
        for received in tape[23] - 1..=tape[23] + 1 {
            let mut candidates = (received - 1..=received + 1).filter_map(|m| spaced.decode(m));
            assert_eq!(candidates.next(), Some(expected));
            assert_eq!(candidates.next(), None);
        }
    }
}

// The receiver knows the seed box, source tick, modulus and error bound. Build
// its table only if every possible received residue has at most one owner.
fn wrapped_table(
    row: [i64; 3],
    seeds: &[Vec<i64>],
    modulus: i64,
    error: i64,
) -> Option<Vec<Option<usize>>> {
    let mut table = vec![None; modulus as usize];
    for (i, seed) in seeds.iter().enumerate() {
        let center: i64 = row.iter().zip(seed).map(|(r, s)| r * s).sum();
        for delta in -error..=error {
            let slot = (center + delta).rem_euclid(modulus) as usize;
            if table[slot].replace(i).is_some() {
                return None;
            }
        }
    }
    Some(table)
}

#[test]
fn scheduled_wrapped_word_reaches_the_counting_bound() {
    let seeds = cube(3);
    let plastic = get("plastic");
    // Tick 18 distinguishes these exact counts, but not their nine-bit words.
    for sign in [-1, 1] {
        let m = history(plastic, &[3 * sign, 2 * sign, 2 * sign], 19)[18];
        assert_eq!((m, m.rem_euclid(512)), (256 * sign, 256));
    }
    for (bits, error, tick, expected_row) in
        [(9, 0, 43, [340, 109, 352]), (11, 1, 90, [689, 1898, 1537])]
    {
        let modulus = 1 << bits;
        let needed = seeds.len() as i64 * (2 * error + 1);
        assert!(modulus / 2 < needed && needed <= modulus);
        let mut row = [1, 0, 0];
        for _ in 0..tick {
            assert!(wrapped_table(row, &seeds, modulus, error).is_none());
            row = RHO
                .checked_mul(Plastic(row.map(i128::from)))
                .expect("reduced plastic coefficients fit")
                .0
                .map(|r| r.rem_euclid(i128::from(modulus)) as i64);
        }
        assert_eq!(row, expected_row);
        let table = wrapped_table(row, &seeds, modulus, error).unwrap();
        assert_eq!(table[2], None); // impossible received word, including allowed noise
        for (i, seed) in seeds.iter().enumerate() {
            // Direct unwrapped recurrence, independent of the modular coefficient rows.
            let count = history(plastic, seed, tick + 1)[tick];
            for delta in -error..=error {
                assert_eq!(table[(count + delta).rem_euclid(modulus) as usize], Some(i));
            }
        }
        if error == 1 {
            assert_eq!(seeds[table[2047].unwrap()], [0, 0, 0]); // 0 with −1 error
        }
    }
}

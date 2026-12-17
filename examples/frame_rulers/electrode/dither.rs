//! Requantize six already-recorded ADC counts. Compare one shot per arm;
//! average scores over virtual dither patterns, never average reconstructions.
use crate::interval::threshold::{STEP, coarse};

const TONE: [i64; 6] = [3, 0, -3, 3, -3, 0]; // exact plastic inside each burst

fn residual(w: &[i64]) -> i64 {
    w[3] - w[0] - w[1]
}

#[derive(Default)]
struct Score {
    sample_error: i64,
    contrast_error: i64,
    fine_hits: usize,
    fine_rows: usize,
    blocks: usize,
}

impl Score {
    fn expose(&mut self, words: &[i64], tone: [i64; 6]) {
        for x in words.chunks_exact(6) {
            let y: [i64; 6] = core::array::from_fn(|i| coarse(x[i] + tone[i]) - tone[i]);
            self.sample_error += y.iter().zip(x).map(|(a, b)| (a - b).abs()).sum::<i64>();
            for (a, b) in x.windows(4).zip(y.windows(4)) {
                let (wanted, got) = (residual(a), residual(b));
                self.contrast_error += (wanted - got).abs();
                if (1..STEP).contains(&wanted.abs()) {
                    self.fine_rows += 1;
                    self.fine_hits += usize::from(wanted == got);
                }
            }
            self.blocks += 1;
        }
    }
}

// Uniformly permute exactly two +3s, two -3s and two zeros. No random seed,
// phase search, different energy or additional observation for the receiver.
fn permutations(mut visit: impl FnMut([i64; 6])) {
    for p in (0u8..64).filter(|m| m.count_ones() == 2) {
        for n in (0u8..64).filter(|m| m.count_ones() == 2 && m & p == 0) {
            visit(core::array::from_fn(|i| {
                3 * (i64::from(p >> i & 1) - i64::from(n >> i & 1))
            }));
        }
    }
}

pub(super) fn run(cal: &[i64], test: &[i64]) {
    for (span, words) in [("calibration", cal), ("held-out", test)] {
        assert_eq!(words.len() % 6, 0);
        let mut plain = Score::default();
        plain.expose(words, [0; 6]);
        let mut lawful = Score::default();
        for p in [TONE, TONE.map(|v| -v)] {
            lawful.expose(words, p);
        }
        let mut ordinary = Score::default();
        permutations(|p| ordinary.expose(words, p));
        assert_eq!(ordinary.blocks, 90 * plain.blocks);
        assert_eq!((plain.fine_hits, lawful.fine_hits), (0, 0));
        for (arm, s) in [
            ("none", plain),
            ("plastic burst", lawful),
            ("permuted burst", ordinary),
        ] {
            println!(
                "8-count quantizer, {span}, {arm}: sample MAE {:.4}, plastic contrast MAE {:.4} counts; sub-bin nonzero contrasts exact {}/{} (pattern exposures)",
                s.sample_error as f64 / (6 * s.blocks) as f64,
                s.contrast_error as f64 / (3 * s.blocks) as f64,
                s.fine_hits,
                s.fine_rows
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_before_the_threshold_or_the_old_code_still_aliases() {
        assert_eq!([-13, -12, -5, -4, 3, 4].map(coarse), [-16, -8, -8, 0, 0, 8]);
        let post = [6, 7].map(|x| coarse(x) - 3 + 3);
        let pre = [6, 7].map(|x| coarse(x - 3) + 3);
        assert_eq!(post, [8, 8]);
        assert_eq!(pre, [3, 11]);
        // A bounded exact burst cancels from the unquantized contrast; after
        // requantization and subtraction, the contrast still lies on 8Z.
        let x = [-12, 7, 4, -4, 0, 11];
        for p in [TONE, TONE.map(|v| -v)] {
            let shifted: [i64; 6] = core::array::from_fn(|i| x[i] + p[i]);
            let restored: [i64; 6] = core::array::from_fn(|i| coarse(shifted[i]) - p[i]);
            for j in 0..3 {
                assert_eq!(residual(&shifted[j..]), residual(&x[j..]));
                assert_eq!(residual(&restored[j..]).rem_euclid(STEP), 0);
            }
        }
        let mut s = Score::default();
        permutations(|p| s.expose(&x, p));
        assert_eq!(s.blocks, 90);
        assert!(s.fine_hits > 0);
    }
}

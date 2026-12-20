//! Row and column are the two binary words, earliest bit most significant.

const RADIX: usize = 2;

// Count in units of 1/(q * width). Intersect each left interval with both
// possible lifts of the right interval shifted back by p/q turns.
fn intersections(p: usize, q: usize, width: usize) -> Vec<usize> {
    let mut law = vec![0; width * width];
    for (index, count) in law.iter_mut().enumerate() {
        let left = (index / width) * q + width * p;
        let right = (index % width) * q;
        for start in [right, right + width * q] {
            *count += (left.min(start) + q).saturating_sub(left.max(start));
        }
    }
    law
}

// The generator never sees the requested horizon. Enumerate all initial
// cells and all equally weighted coin paths between reads.
fn cell_chain(p: usize, q: usize, width: usize) -> Vec<usize> {
    let mut law = vec![0; width * width];
    let cells = RADIX * q;
    for initial in 0..cells {
        for path in 0..width / RADIX {
            let (mut cell, mut offset) = (initial, RADIX * p);
            let (mut left, mut right) = (0, 0);
            for tick in 0..width.ilog2() {
                left = RADIX * left + cell / q;
                right = RADIX * right + (cell + offset) % cells / q;
                cell = (RADIX * cell + ((path >> tick) & 1)) % cells;
                offset = RADIX * offset % cells;
            }
            law[width * left + right] += 1;
        }
    }
    law
}

// One uniform word and one biased carry preselect both tapes.
fn prefix_machine(p: usize, q: usize, width: usize) -> Vec<usize> {
    let mut law = vec![0; width * width];
    let shift = p * width / q;
    let carry = p * width % q;
    for left in 0..width {
        let right = (left + shift) % width;
        law[left * width + right] += q - carry;
        law[left * width + (right + 1) % width] += carry;
    }
    law
}

fn mismatch(law: &[usize], width: usize, tick: u32) -> usize {
    let bit = width >> (tick + 1);
    law.iter()
        .enumerate()
        .filter(|&(i, _)| ((i / width) ^ (i % width)) & bit != 0)
        .map(|(_, count)| count)
        .sum()
}

#[test]
fn paired_tapes_match_every_short_word_not_just_the_disagreement_rate() {
    const MAX_DENOMINATOR: usize = 9;
    const MAX_READS: u32 = 6;
    for q in 1..=MAX_DENOMINATOR {
        for p in 0..q {
            for length in 1..=MAX_READS {
                let width = 1 << length;
                let law = intersections(p, q, width);
                assert_eq!(cell_chain(p, q, width), law);
                assert_eq!(prefix_machine(p, q, width), law);
                for i in 0..width {
                    assert_eq!(law[i * width..(i + 1) * width].iter().sum::<usize>(), q);
                    assert_eq!(law[i..].iter().step_by(width).sum::<usize>(), q);
                }
                for tick in 0..length {
                    let distance = (p << tick) % q;
                    let expected = 2 * width * distance.min(q - distance);
                    assert_eq!(mismatch(&law, width, tick), expected);
                }
            }
        }
    }
}

#[test]
fn paired_tapes_recur_or_merge_after_initial_separation() {
    let ticks = [0, 1, 2];
    let width = 1 << ticks.len();
    let counts = |q| {
        let law = intersections(1, q, width);
        ticks.map(|t| mismatch(&law, width, t))
    };
    assert_eq!(counts(4), [2 * width, 4 * width, 0]);
    assert_eq!(counts(3), [2 * width; 3]);
}

#[test]
fn paired_tapes_matching_now_can_force_opposite_next_bits() {
    // At the first 00, keep the two next bits in order 00,01,10,11.
    const WORDS: usize = 4;
    let after_match = |law: &[usize]| [law[0], law[1], law[WORDS], law[WORDS + 1]];
    let identical = intersections(0, WORDS, WORDS);
    let shifted = intersections(1, WORDS, WORDS);
    let independent = [1; WORDS * WORDS];
    assert_eq!(after_match(&identical), [WORDS, 0, 0, WORDS]);
    assert_eq!(after_match(&shifted), [0, WORDS, 0, 0]);
    assert_eq!(after_match(&independent), [1; WORDS]);
}

#[test]
fn paired_tapes_rounding_predicts_a_false_merger() {
    // Rounding sqrt(2)-1 down to six binary places predicts merger at
    // tick six. Enclose the true shift by squaring integer endpoints.
    const BITS: u32 = 6;
    const MISMATCH_BOUND: (usize, usize) = (9, 10);
    let grid = 1usize << BITS;
    let width = grid * RADIX;
    let q = grid * grid;
    let radicand = 2 * q * q;
    let lo = radicand.isqrt() - q;
    let hi = lo + 1;
    assert!((q + lo) * (q + lo) < radicand);
    assert!((q + hi) * (q + hi) > radicand);
    let rounded = cell_chain(lo * grid / q, grid, width);
    assert_eq!(mismatch(&rounded, width, BITS), 0);
    // No word boundary crosses the shift bracket. Pair probabilities
    // are affine there, so the two endpoint checks cover the irrational too.
    assert_eq!(width * lo / q, width * hi / q);
    for p in [lo, hi] {
        let law = intersections(p, q, width);
        assert_eq!(prefix_machine(p, q, width), law);
        let (numerator, denominator) = MISMATCH_BOUND;
        assert!(mismatch(&law, width, BITS) * denominator > numerator * q * width);
    }
}

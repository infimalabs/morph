// One start per site; each tick has D equally weighted choices. Record four
// frames, most significant first, without observing the intervening steps.
const D: i64 = 8;
const FOUR: [usize; 4] = [0, 0, 1, 1];
const SIX: [usize; 6] = [0, 0, 1, 0, 1, 1];
type Words = [i64; 16];

fn paths(meter: &[usize], clockwise: i64, stride: usize) -> Words {
    let n = meter.len();
    let mut counts = [0; 16];
    for (start, &first) in meter.iter().enumerate() {
        for turns in 0..1 << (3 * stride) {
            let (mut site, mut word, mut weight) = (start, first, 1);
            for tick in 0..3 * stride {
                if turns & (1 << tick) != 0 {
                    site = (site + 1) % n;
                    weight *= clockwise;
                } else {
                    site = (site + n - 1) % n;
                    weight *= D - clockwise;
                }
                if (tick + 1).is_multiple_of(stride) {
                    word = 2 * word + meter[site];
                }
            }
            counts[word] += weight;
        }
    }
    counts
}

fn lag_two(words: &Words) -> i64 {
    words
        .iter()
        .enumerate()
        .map(|(word, &weight)| {
            if (word ^ (word >> 2)) & 2 == 0 {
                weight
            } else {
                -weight
            }
        })
        .sum()
}

fn reversed(words: &Words) -> Words {
    std::array::from_fn(|i| words[i.reverse_bits() >> (usize::BITS - 4)])
}

#[test]
fn reversible_movie_changes_with_the_clock() {
    for p in 0..=D {
        let q = D - p;
        let words = paths(&FOUR, p, 1);
        assert_eq!(words, reversed(&words));
        assert_eq!(words, paths(&FOUR, q, 1));
        for pair in words.chunks_exact(4) {
            assert_eq!(pair.iter().sum::<i64>(), D.pow(3));
        }
        if p == q {
            assert_eq!(words, [D.pow(3) / 4; 16]);
        }
        let alternating = paths(&[0, 1, 0, 1], p, 1);
        assert_eq!(alternating[0b0101], 2 * D.pow(3));
        assert_eq!(alternating[0b1010], 2 * D.pow(3));

        // Independently form the stationary edge weights (denominator 4D).
        // Reflection preserves the meter and exchanges past and future.
        let edges = [[0, p, 0, q], [q, 0, p, 0], [0, q, 0, p], [p, 0, q, 0]];
        let mirror = [1, 0, 3, 2];
        let mut product = 0;
        for (i, row) in edges.iter().enumerate() {
            let forward = row[2] + row[3] - row[0] - row[1];
            let backward = edges[2][i] + edges[3][i] - edges[0][i] - edges[1][i];
            assert_eq!(forward, -backward);
            assert_eq!(forward.abs(), (p - q).abs());
            product += forward * backward;
            for (j, &weight) in row.iter().enumerate() {
                assert_eq!(weight, edges[mirror[j]][mirror[i]]);
                assert_eq!(weight == edges[j][i], p == q || (i + j) % 2 == 0);
            }
        }
        assert_eq!(lag_two(&words), product * D);

        // The coarser clock admits a symmetric transition on the two signs.
        let stay = 2 * p * q;
        let flip = p * p + q * q;
        let slow = paths(&FOUR, p, 2);
        for (w, &count) in slow.iter().enumerate() {
            let flips = ((w ^ (w >> 1)) & 7).count_ones();
            assert_eq!(count, 2 * stay.pow(3 - flips) * flip.pow(flips));
        }
        assert_eq!(lag_two(&slow), 4 * D.pow(2) * (p - q).pow(4));
    }
}

// Calibrate only on the four-site product. No step probabilities or
// orientation enter these two predictions, in units of 1/(6 D³).
fn predict(four: &Words) -> (i64, i64) {
    let square = -lag_two(four) / (4 * D);
    let magnitude = square.isqrt();
    assert_eq!(4 * D * magnitude.pow(2), -lag_two(four));
    (
        2 * D * (D * D - 2 * square),
        magnitude * (3 * D * D + square) / 4,
    )
}

#[test]
fn reversible_movie_transfers_magnitude_not_direction() {
    for p in 0..=D {
        let six = paths(&SIX, p, 1);
        assert_eq!(reversed(&six), paths(&SIX, D - p, 1));
        assert_eq!(six.iter().sum::<i64>(), 6 * D.pow(3));
        for (prefix, pair) in six.chunks_exact(2).enumerate() {
            let reverse = prefix.reverse_bits() >> (usize::BITS - 3);
            assert_eq!(pair[0] + pair[1], six[2 * reverse] + six[2 * reverse + 1]);
        }
        let contrast = six[0b0010] - six[0b0100];
        assert_eq!(contrast.signum(), (2 * p - D).signum());
        assert_eq!(
            (lag_two(&six), contrast.abs()),
            predict(&paths(&FOUR, p, 1))
        );
    }
    let (lag, contrast) = predict(&paths(&FOUR, 6, 1));
    let changed = paths(&SIX, 4, 1);
    assert_ne!(lag_two(&changed), lag);
    assert_ne!((changed[0b0010] - changed[0b0100]).abs(), contrast);
}

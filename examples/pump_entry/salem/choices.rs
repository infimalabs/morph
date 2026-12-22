//! Compare priced words with first returns, counting either letters or ticks.
use super::open;

type Column = [i64; 3];
type Basis = [Column; 3];
const START: Basis = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
const A: usize = 0;
const B: usize = 1;

fn shift([x, y, z]: Basis, choice: usize) -> Basis {
    let next = std::array::from_fn(|i| match choice {
        A => x[i] + y[i],
        B => x[i] + 2 * y[i] - z[i],
        _ => unreachable!(),
    });
    [y, z, next]
}

fn read(reader: Column, x: Column) -> i64 {
    reader.into_iter().zip(x).map(|(a, b)| a * b).sum()
}

fn price(p: usize, q: usize, eta: i64) -> i64 {
    let initial = [-1, -1, -2];
    let mut reader = initial;
    let mut basis = START;
    // The last two shifts advance the reader to tick four. Its first
    // column there is x4 regardless of those two choices.
    for choice in [p, q, A, A] {
        let [[a, b, c], [d, e, f], _] = basis;
        let cross = [b * f - c * e, c * d - a * f, a * e - b * d];
        reader = std::array::from_fn(|i| reader[i] + cross[i]);
        basis = shift(basis, choice);
        assert_eq!(basis.map(|x| read(reader, x)), initial);
    }
    let r = 1 + read(initial, basis[0]);
    let s = 1 + read(reader, START[0]);
    (r - s).pow(2) + eta * (r + s).pow(2)
}

#[test]
fn which_choices_survive_repricing() {
    const LIMIT: usize = 12;
    for eta in [6, 7, 8] {
        let costs = [A, B].map(|p| [A, B].map(|q| price(p, q, eta)));
        assert_eq!(costs, [[9 + eta, 16], [16, 49 + eta]]);
        let best = *costs.iter().flatten().min().unwrap();
        let allowed = costs.map(|row| row.map(|cost| cost == best));
        if eta == 7 {
            // AB and BA cost the same, but only BA permits another B.
            assert_eq!(allowed, [[true, true], [true, false]]);
        }

        let mut ticks = [0; LIMIT + 1];
        let (mut free, mut after_b) = (1, 0);
        for n in 0..=LIMIT {
            let mut words = 0;
            let mut returns = 0;
            for word in 0..1_usize << n {
                let letter = |j: usize| (word >> j) & 1;
                if !(1..n).all(|j| allowed[letter(j - 1)][letter(j)]) {
                    continue;
                }
                words += 1;
                if n == 0 || letter(n - 1) == A {
                    returns += 1;
                    let duration = 2 * n - word.count_ones() as usize;
                    if duration <= LIMIT {
                        ticks[duration] += 1;
                    }
                }
            }
            match eta {
                7 => {
                    assert_eq!((returns, words), (free, free + after_b));
                    (free, after_b) = (free + after_b, free);
                }
                6 if n >= 2 => assert_eq!(words, 1),
                8 if n >= 2 => assert_eq!(words, 2),
                _ => (),
            }
        }
        if eta == 7 {
            let mut state = [1, 0, 1, 0]; // start at d = m − n
            for count in ticks {
                assert_eq!(state[2] - state[3], count);
                state = open(state);
            }
        }
    }
}

#[test]
fn deterministic_words_can_stretch_at_different_rates() {
    let (mut constant, mut alternating) = (START, START);
    for k in 0..=24 {
        let pairs = k * (k - 1) / 2;
        assert_eq!(
            alternating,
            [[1 - k, 0, k], [k - pairs, 1, pairs], [-k, 0, 1 + k]]
        );
        alternating = shift(shift(alternating, A), B);
        let before = read([1; 3], constant[0]);
        constant = shift(shift(shift(constant, A), A), A);
        assert!(read([1; 3], constant[0]) >= 2 * before);
    }
}

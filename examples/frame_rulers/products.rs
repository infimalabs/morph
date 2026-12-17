//! What one scalar pointwise product retains of two moving integer histories.
use super::Parts;

type Table = [[i128; 3]; 2];

// Invert the six product readings, not six polynomial coefficients. All forms
// are small multiples of six i64 inputs; widen before taking differences.
fn recover(words: [i64; 6]) -> Option<Table> {
    let [a, e, s2, s3, s4, s5] = words.map(i128::from);
    let m = s3 - a - 2 * e;
    let k = s4 - 3 * e - 2 * s2;
    let l = s5 - 3 * a - 5 * e - 3 * s2;
    let n = m - 2 * k + l;
    if n % 7 != 0 {
        return None;
    }
    let d = n / 7;
    let b = m - 2 * d;
    let f = k - 2 * b;
    Some([[a, b, s2 - f], [d, e, f]])
}

// A single pair exists iff all columns have the same primitive integer
// direction, ignoring sign. Recover that direction once, rather than forming
// minors whose two products need not fit i128 for full-width readings.
fn factors(w: Table) -> Option<Parts> {
    let mut state = Parts {
        golden: [0; 2],
        plastic: [0; 3],
    };
    let Some(j) = (0..3).find(|&j| w[0][j] != 0 || w[1][j] != 0) else {
        return Some(state); // one representative, not two identified zero sources
    };
    let col = [w[0][j], w[1][j]];
    let pivot = usize::from(col[0] == 0);
    let [mut a, mut b] = col.map(i128::abs);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    state.golden = col.map(|x| x / (a * col[pivot].signum()));
    for (j, p) in state.plastic.iter_mut().enumerate() {
        *p = w[pivot][j] / state.golden[pivot];
        if !(0..2).all(|i| state.golden[i].checked_mul(*p) == Some(w[i][j])) {
            return None;
        }
    }
    Some(state)
}

// No coefficient for tick t+5. The seventh count is predictable from five.
fn seventh([a, b, c, d, e]: [i64; 5]) -> i128 {
    i128::from(a) - i128::from(b) - i128::from(c) + 4 * i128::from(d) + 3 * i128::from(e)
}

fn table(state: Parts) -> Table {
    state.golden.map(|g| state.plastic.map(|p| g * p))
}

// The control port advances the separate, signed sources. Only small bounded
// fixtures use it and the endpoint form; the inverse sees just six i64 words.
fn sample(state: Parts) -> i64 {
    i64::try_from(state.golden[0] * state.plastic[0]).unwrap()
}

fn trajectory<const N: usize>(mut state: Parts) -> [i64; N] {
    std::array::from_fn(|_| {
        let word = sample(state);
        state = state.step().unwrap();
        word
    })
}

fn endpoint(state: Parts) -> i128 {
    let [[a, b, c], [d, e, f]] = table(state);
    -3 * a + 3 * b - c + d - e + 2 * f
}

pub(super) fn run() {
    let left = Parts {
        golden: [1, 0],
        plastic: [0, -2, -4],
    };
    let right = Parts {
        golden: [0, 1],
        plastic: [-1, 0, -4],
    };
    let [x, y] = [left, right].map(trajectory::<8>);
    assert_eq!(x[..5], y[..5]);
    assert_eq!(
        (x[5], y[5], x[6], y[6], x[7], y[7]),
        (-18, -25, -40, -40, -96, -117)
    );
    for (tape, state) in [(x, left), (y, right)] {
        let w = recover(tape[..6].try_into().unwrap()).unwrap();
        assert_eq!(w, table(state));
        assert_eq!(trajectory::<8>(factors(w).unwrap()), tape);
        assert_eq!(seventh(tape[..5].try_into().unwrap()), i128::from(tape[6]));
        let end = (0..8).fold(state, |s, _| s.step().unwrap());
        assert_eq!(
            endpoint(end) - endpoint(state),
            5 * tape.map(i128::from).iter().sum::<i128>()
        );
    }
    let mixture = recover([1, 1, 0, 3, 3, 8]).unwrap();
    assert_eq!(mixture, [[1, 0, 0], [0, 1, 0]]);
    assert!(factors(mixture).is_none());
    assert!(recover([0, 0, 0, 0, 0, 1]).is_none());
    println!(
        "pointwise products {:?}: sixth {} or {}, seventh {} either way; eighth {} or {}",
        &x[..5],
        x[5],
        y[5],
        x[6],
        x[7],
        y[7]
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovered_products_advance_and_sum_like_the_two_separate_sources() {
        for mut index in 0..5_usize.pow(5) {
            let mut digit = || {
                let v = (index % 5) as i128 - 2;
                index /= 5;
                v
            };
            let mut state = Parts {
                golden: std::array::from_fn(|_| digit()),
                plastic: std::array::from_fn(|_| digit()),
            };
            let initial = endpoint(state);
            let tape = trajectory::<13>(state);
            let mut sum = 0;
            for window in tape.windows(7) {
                let w = recover(window[..6].try_into().unwrap()).unwrap();
                assert_eq!(w, table(state));
                assert_eq!(table(factors(w).unwrap()), w);
                let prediction = seventh(window[..5].try_into().unwrap());
                assert_eq!(prediction, i128::from(window[6]));
                sum += i128::from(window[0]);
                state = state.step().unwrap();
                assert_eq!(endpoint(state) - initial, 5 * sum);
            }
        }
    }

    #[test]
    fn the_reader_accepts_a_shape_not_a_provenance() {
        let a = Parts {
            golden: [2, -4],
            plastic: [1, 0, 2],
        };
        let b = Parts {
            golden: [-1, 2],
            plastic: [-2, 0, -4],
        };
        assert_eq!(trajectory::<8>(a), trajectory::<8>(b));
        let w = recover(trajectory(a)).unwrap();
        assert_eq!(
            factors(w).unwrap(),
            Parts {
                golden: [1, -2],
                plastic: [2, 0, 4]
            }
        );
        let one = Parts {
            golden: [1, 0],
            plastic: [1, 0, 0],
        };
        let two = Parts {
            golden: [0, 1],
            plastic: [0, 1, 0],
        };
        let (x, y) = (trajectory::<7>(one), trajectory::<7>(two));
        let mixture: [i64; 7] = std::array::from_fn(|i| x[i] + y[i]);
        let w = recover(mixture[..6].try_into().unwrap()).unwrap();
        assert!(factors(w).is_none());
        assert_eq!(
            seventh(mixture[..5].try_into().unwrap()),
            i128::from(mixture[6])
        );
        let mut off_model = trajectory::<7>(one);
        off_model[6] += 1;
        assert!(
            recover(off_model[..6].try_into().unwrap())
                .and_then(factors)
                .is_some()
        );
        assert_ne!(
            seventh(off_model[..5].try_into().unwrap()),
            i128::from(off_model[6])
        );
    }
}

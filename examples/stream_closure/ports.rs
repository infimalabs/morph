//! Minimal reachable-observable order from independently reset impulse ports.
use super::exact::{Q, int};

pub(super) type V = Vec<Q>;
type Poly = V;
const ZERO: Q = int(0);
const ONE: Q = int(1);

const DIM: usize = 5; // Declared upper bound on latent state, not granted measurements.
const TRAIN: usize = 2 * DIM;
const FUTURE: usize = 4;

// Coordinates in independent columns; no solution if the last column
// leaves a nonzero residual after the basis pivots.
pub(super) fn coordinates(basis: &[V], target: &[Q]) -> Option<V> {
    let n = basis.len();
    let mut rows: Vec<V> = (0..target.len())
        .map(|i| basis.iter().map(|b| b[i]).chain([target[i]]).collect())
        .collect();
    for col in 0..n {
        let pivot = (col..rows.len())
            .find(|&i| rows[i][col] != ZERO)
            .expect("independent basis");
        rows.swap(col, pivot);
        let scale = rows[col][col];
        for x in &mut rows[col][col..] {
            *x = *x / scale;
        }
        let (above, rest) = rows.split_at_mut(col);
        let (row, below) = rest.split_first_mut().unwrap();
        for other in above.iter_mut().chain(below) {
            let scale = other[col];
            if scale != ZERO {
                for (x, &r) in other[col..].iter_mut().zip(&row[col..]) {
                    *x = *x - scale * r;
                }
            }
        }
    }
    rows[n..]
        .iter()
        .all(|row| row[n] == ZERO)
        .then(|| rows[..n].iter().map(|row| row[n]).collect())
}

type State = [i64; DIM];
// World coordinates (s+c, t, c, d, h); the two columns are calibrated actuators.
const INPUTS: [State; 2] = [[2, 0, 1, 0, 1], [0, 0, 0, 1, 0]];

#[derive(Clone, Copy)]
struct Center {
    shear: i64,
    dark: i64,
}

impl Center {
    fn step(self, [w, t, c, d, h]: State) -> State {
        [
            w + t + self.shear * d,
            w - c,
            c + self.shear * d,
            d,
            self.dark * h,
        ]
    }
}

#[derive(Clone, Copy)]
struct Grant {
    inputs: usize,
    outputs: usize,
}
const GRANTS: [Grant; 3] = [
    Grant {
        inputs: 1,
        outputs: 1,
    },
    Grant {
        inputs: 2,
        outputs: 1,
    },
    Grant {
        inputs: 2,
        outputs: 2,
    },
];

// Tick zero reads immediately after the single kick. One run per named input;
// each admitted output is read on that same state, never filled with a hidden mark.
fn response(center: Center, grant: Grant) -> impl Iterator<Item = V> {
    let mut states = INPUTS;
    std::iter::from_fn(move || {
        let mut row = Vec::with_capacity(grant.inputs * grant.outputs);
        for state in &mut states[..grant.inputs] {
            let [w, _, c, d, _] = *state;
            row.push(int(i128::from(w - c + d)));
            if grant.outputs == 2 {
                row.push(int(i128::from(c)));
            }
            *state = center.step(*state);
        }
        Some(row)
    })
}

// H_(i,m),(j,b) = (C A^(i+j) B)_(m,b). For a d-dimensional LTI realization,
// d block rows and columns cover the observability and reachability spaces.
fn realization_rank(rows: &[V], grant: Grant) -> usize {
    let mut basis = Vec::new();
    for j in 0..DIM {
        for input in 0..grant.inputs {
            let start = input * grant.outputs;
            let col: V = rows[j..j + DIM]
                .iter()
                .flat_map(|r| r[start..start + grant.outputs].iter().copied())
                .collect();
            if coordinates(&basis, &col).is_none() {
                basis.push(col);
            }
        }
    }
    basis.len()
}

// Find the first dependent shift of the *whole* input/output response row.
// DIM consecutive zero residual blocks suffice by Cayley–Hamilton, even if
// a repeated eigenspace contributes several states to the realization rank.
fn annihilator(rows: &[V]) -> Poly {
    let mut shifts = Vec::new();
    for k in 0..=DIM {
        let col = rows[k..k + DIM].iter().flatten().copied().collect::<V>();
        if let Some(weights) = coordinates(&shifts, &col) {
            return weights.into_iter().map(|x| ZERO - x).chain([ONE]).collect();
        }
        shifts.push(col);
    }
    unreachable!("declared realization dimension bounds the degree")
}

// Advance entirely from previously committed words, without refitting or
// revealing a target. Each slot of a row is one input/output pairing.
fn extend(history: &mut Vec<V>, law: &Poly) {
    let k = law.len() - 1;
    let mut next = vec![ZERO; history[0].len()];
    for (lag, &coefficient) in history[history.len() - k..].iter().zip(law) {
        if coefficient != ZERO {
            for (out, &x) in next.iter_mut().zip(lag) {
                *out = *out - coefficient * x;
            }
        }
    }
    history.push(next);
}

mod tests {
    use super::*;
    #[test]
    fn second_mark_resolves_chain_but_not_dark_pole() {
        let diagonal = Center { shear: 0, dark: 3 };
        let chain = Center {
            shear: 1,
            ..diagonal
        };
        let other = Center { dark: 4, ..chain };
        for (i, grant) in GRANTS.into_iter().enumerate() {
            let trace = |center| {
                response(center, grant)
                    .take(TRAIN + FUTURE)
                    .collect::<Vec<_>>()
            };
            let a = trace(diagonal);
            let b = trace(chain);
            assert_eq!(a == b, i < 2);
            assert_eq!(b, trace(other));
            for (rows, degree) in [(&a, [2, 3, 3][i]), (&b, [2, 3, 4][i])] {
                let law = annihilator(&rows[..TRAIN]);
                assert_eq!(law.len() - 1, degree);
                assert_eq!(realization_rank(&rows[..TRAIN], grant), [2, 3, 4][i]);
                let mut issued = rows[..TRAIN].to_vec();
                for _ in 0..FUTURE {
                    extend(&mut issued, &law);
                }
                assert_eq!(&issued[TRAIN..], &rows[TRAIN..]);
            }
        }
    }

    #[test]
    fn a_larger_register_passes_every_withheld_row_then_disagrees() {
        let reference = Center { shear: 0, dark: 3 };
        for n in 4..=TRAIN + FUTURE {
            let rows = response(reference, GRANTS[2]).take(n + 1);
            let mut fib = vec![0_i64, 1];
            for k in 2..n {
                fib.push(fib[k - 2] + fib[k - 1]);
            }
            let mut registers = [fib[1..].to_vec(), vec![1; n - 1]];
            let gain = fib[n - 4];
            let scale = fib[n - 3];
            for (k, row) in rows.enumerate() {
                for (y, pair) in registers.iter_mut().zip(row.chunks_exact(2)) {
                    let last = y.len() - 1;
                    let level = y[last] - y[last - 1] - gain * (y[1] - y[0]);
                    let observed = int(i128::from(level));
                    assert_eq!(observed, pair[1] * int(i128::from(scale)));
                    let shortfall = pair[0] - int(i128::from(y[0]));
                    assert_eq!(shortfall, if k == n { observed } else { ZERO });
                    let next = y[last] + level + gain * (y[2] - y[1]);
                    y.rotate_left(1);
                    y[last] = next;
                }
            }
        }
    }

    #[test]
    fn mixed_chart_preserves_the_marked_impulse_ports() {
        let center = Center { shear: 1, dark: 3 };
        let grant = GRANTS[2];
        let mut latent = [[1, 0, 1, 0, 1], [0, 0, 0, 1, 0]];
        for world_row in response(center, grant).take(TRAIN + FUTURE) {
            for (pair, state) in world_row.chunks_exact(2).zip(&mut latent) {
                let [s, t, c, d, h] = *state;
                assert_eq!(pair, [int(i128::from(s + d)), int(i128::from(c))]);
                *state = [s + t, s, c + d, d, 3 * h];
            }
        }
    }
}

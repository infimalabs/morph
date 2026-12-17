//! One fixed affine mix of the discovered parts, read an unknown number
//! of ticks late. No independent delay per part, no fit after the miss.
use super::{Limits, Reader, read};
use morph::experimental::ports::{Relation, independent_ticks};
use morph::experimental::stream::Decision;

const WARM: usize = 12;
const CUT: usize = 36;
const END: usize = CUT + 3;

// Columns in Reader order, including three forecasts of the unbroken state.
// Projected values are integral in these controls.
fn columns(reader: &mut Reader, training: &[i64]) -> Vec<[i64; END]> {
    for &y in &training[..WARM] {
        reader.push(y);
    }
    let mut parts = vec![[0; END]; reader.parts().count()];
    for t in WARM..END {
        for (part, p) in parts.iter_mut().zip(reader.parts()) {
            assert_eq!(p.value % p.scale, 0);
            part[t] = (p.value / p.scale).try_into().unwrap();
        }
        let forecast = reader.forecast().unwrap();
        assert_eq!(parts.iter().map(|p| p[t]).sum::<i64>(), forecast);
        if let Some(&y) = training.get(t) {
            assert_eq!(forecast, y);
            reader.push(y);
        } else {
            reader.push(forecast);
        }
    }
    parts
}

// Equal-length pre-break overlap for every trial. Set the inner delay to
// zero so that a fit cannot slide one projected part past another.
fn align(parts: &[[i64; END]], second: &[i64], limit: usize) -> Vec<(usize, Relation)> {
    let limits = Limits {
        order: 6,
        delay: 0,
        stride: 1,
        readmit: false,
    };
    let mut ports: Vec<_> = parts.iter().map(|p| &p[WARM..CUT - limit]).collect();
    let mut fits = Vec::new();
    for lag in 0..=limit {
        ports.push(&second[WARM + lag..CUT - limit + lag]);
        let mut reading = read(&ports, limits).unwrap();
        for relation in reading.relations.pop().unwrap().unwrap() {
            fits.push((lag, relation));
        }
        ports.pop();
    }
    fits
}

fn replay(
    first: &[i64; END],
    second: &[i64; END],
    limit: usize,
    lags: &[usize],
    independent: bool,
) -> Option<Vec<i128>> {
    let parts = columns(&mut Reader::new(6, 0).unwrap(), &first[..CUT]);
    let fits = align(&parts, &second[..CUT], limit);
    assert_eq!(fits.iter().map(|f| f.0).collect::<Vec<_>>(), lags);
    for &(lag, _) in &fits {
        let aligned = [
            &first[WARM..CUT - limit],
            &second[WARM + lag..CUT - limit + lag],
        ];
        assert_eq!(independent_ticks(&aligned).unwrap().is_some(), independent);
    }

    // The live reader never sees a projected word. At Tie, test every
    // discovered block against the observed displacement from continuation.
    let mut live = Reader::new(6, 0).unwrap();
    let mut decision = None;
    for &y in first {
        decision = Some(live.push(y));
    }
    assert_eq!(decision, Some(Decision::Tie { since: CUT as u64 }));
    let delta: [i64; 3] =
        std::array::from_fn(|i| first[CUT + i] - parts.iter().map(|p| p[CUT + i]).sum::<i64>());
    let mut survivors = Vec::new();
    let mut tested = 0;
    for (j, block) in live.split().unwrap().blocks().iter().enumerate() {
        let law = block.power();
        if !delta.windows(law.len()).all(|w| {
            w.iter()
                .zip(law)
                .map(|(&v, c)| i128::from(v) * c)
                .sum::<i128>()
                == 0
        }) {
            continue;
        }
        tested += 1;
        for (lag, equation) in &fits {
            let misses = (CUT..END)
                .filter(|&t| {
                    let source = t - lag;
                    let mut balance = equation.level;
                    for term in &equation.terms {
                        let value = if term.port == parts.len() {
                            second[t]
                        } else {
                            let change = if term.port == j && source >= CUT {
                                delta[source - CUT]
                            } else {
                                0
                            };
                            parts[term.port][source] + change
                        };
                        balance += term.coefficient * i128::from(value);
                    }
                    balance != 0
                })
                .count();
            println!("lag {lag}, {equation:?}, change {law:?}: {misses}/3 misses");
            if misses == 0 {
                survivors.push(law);
            }
        }
    }
    assert_eq!(tested, 2);
    match (fits.len(), survivors.as_slice()) {
        (1, [law]) => Some(law.to_vec()),
        _ => {
            // In every negative control both moves remain possible, not
            // just a failure of the calibrated equations to describe either.
            assert_eq!(survivors.len(), 2);
            assert_ne!(survivors[0], survivors[1]);
            None
        }
    }
}

#[test]
fn another_port_must_distinguish_the_tied_moves_not_just_vary_independently() {
    let histories = [0, 1].map(|moved| {
        let source = |t: usize| {
            let mut row = [
                [3, 1, -2, -3, -1, 2][t % 6],
                [5, 2, -5, -2][t % 4],
                [4, -4][t % 2],
            ];
            if t >= CUT {
                row[moved] += [5, 0, -5][t - CUT];
            }
            row
        };
        let first = std::array::from_fn(|t| source(t).iter().sum());
        let wire = |weights: [i64; 3], lag: usize| {
            std::array::from_fn(|t| {
                // Initial padding is outside every calibration window.
                31 + source(t.saturating_sub(lag))
                    .iter()
                    .zip(weights)
                    .map(|(x, w)| x * w)
                    .sum::<i64>()
            })
        };
        assert_eq!(replay(&first, &wire([2, 2, 2], 1), 2, &[1], false), None);
        assert_eq!(replay(&first, &wire([2, 2, 4], 1), 2, &[1], true), None);
        // A six-tick shift flips only the quarter turn.
        assert_eq!(replay(&first, &wire([2, 3, 4], 7), 7, &[1, 7], true), None);
        let second = wire([2, 3, 4], 1);
        let law = if moved == 0 { [1, -1, 1] } else { [1, 0, 1] };
        assert_eq!(replay(&first, &second, 2, &[1], true), Some(law.to_vec()));
        (first, second)
    });
    let [(a, b), (x, y)] = histories;
    assert_eq!(a, x);
    assert_eq!(b[..=CUT], y[..=CUT]);
    assert_eq!((b[CUT + 1], y[CUT + 1]), (78, 83));
}

#[test]
fn growing_counts_have_the_same_tie_without_any_cycle() {
    let (mut a, mut b) = (1_i64, 1_i64);
    let growth: [i64; END] = std::array::from_fn(|_| {
        (a, b) = (b, a + b);
        a
    });
    for moved in [0, 1] {
        let counts = |t: usize| {
            let mut row = [growth[t], 10 + t as i64];
            if t >= CUT {
                row[moved] += [1, 2, 3][t - CUT];
            }
            row
        };
        let first = std::array::from_fn(|t| counts(t).iter().sum());
        let second = std::array::from_fn(|t| {
            let [x, y] = counts(t.saturating_sub(1));
            17 + 2 * x + 5 * y
        });
        let law = if moved == 0 { [-1, -1, 1] } else { [1, -2, 1] };
        assert_eq!(replay(&first, &second, 2, &[1], true), Some(law.to_vec()));
    }
}

//! Six aligned sums of squares; no channel labels or signed words at the reader.
use super::Law;
use morph::determinant_in_place;

type Seed = [i64; 3];
type Gram = [Seed; 3];
const BASIS: Gram = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];

// Bounded witness: |q| <= 2, three updates, small integer fixtures. All
// products (including determinants) are exact here, not unbounded ADC inputs.
fn history(seed: Seed, steps: [Law; 3]) -> [i64; 6] {
    let mut x = [0; 6];
    x[..3].copy_from_slice(&seed);
    for (i, law) in steps.into_iter().enumerate() {
        x[i + 3] = law.next([x[i], x[i + 1], x[i + 2]]);
    }
    x
}

fn observe(seeds: &[Seed], steps: [Law; 3]) -> [i64; 6] {
    let mut energy = [0; 6];
    for &seed in seeds {
        for (sum, x) in energy.iter_mut().zip(history(seed, steps)) {
            *sum += x * x;
        }
    }
    energy
}

fn det(matrix: Gram) -> i64 {
    let mut matrix = matrix.map(|row| row.map(i128::from));
    determinant_in_place(&mut matrix)
        .unwrap()
        .try_into()
        .unwrap()
}

// The first three reads already give the diagonal. For a later linear read
// with row (a,b,c), subtract that diagonal contribution and solve for ab, ac,
// bc seed moments. This is a linear inverse, not a test of sensor provenance.
fn recover(steps: [Law; 3], y: [i64; 6]) -> Option<Gram> {
    let impulse = BASIS.map(|v| history(v, steps));
    let mut rhs = [0; 3];
    let rows = std::array::from_fn(|i| {
        let t = i + 3;
        let [a, b, c] = impulse.map(|x| x[t]);
        rhs[i] = y[t] - a * a * y[0] - b * b * y[1] - c * c * y[2];
        [2 * a * b, 2 * a * c, 2 * b * c]
    });
    let denominator = det(rows);
    if denominator == 0 {
        return None;
    }
    let mut cross = [0; 3];
    for (i, entry) in cross.iter_mut().enumerate() {
        let mut m = rows;
        for (row, value) in m.iter_mut().zip(rhs) {
            row[i] = value;
        }
        let n = det(m);
        if n % denominator != 0 {
            return None;
        }
        *entry = n / denominator;
    }
    let [ab, ac, bc] = cross;
    Some([[y[0], ab, ac], [ab, y[1], bc], [ac, bc, y[2]]])
}

fn energy(g: Gram, w: Seed) -> i64 {
    g.iter()
        .zip(w)
        .map(|(row, wi)| wi * row.iter().zip(w).map(|(gij, wj)| gij * wj).sum::<i64>())
        .sum()
}

// Integer single-channel interpretation: choose the sign of one nonzero
// coordinate, then require that its outer product explains the whole matrix.
fn one_channel(g: Gram) -> Option<Seed> {
    let mut v = [0; 3];
    if let Some(k) = (0..3).find(|&i| g[i][i] > 0) {
        let pivot = g[k][k].isqrt();
        v = g[k].map(|x| x / pivot);
    }
    (v.map(|x| v.map(|y| x * y)) == g).then_some(v)
}

pub(super) fn run() {
    let p = Law::new(1, false);
    let switched = Law::new(-1, false);
    let channels = [[1, 2, -1], [2, 0, 3]];
    let seen = observe(&channels, [p; 3]);
    let g = recover([p; 3], seen).unwrap();
    let motion = energy(g, [1, 0, -1]);
    let forecast = |law: Law| {
        let next = |seed| {
            let [_, _, _, d, e, f] = history(seed, [p; 3]);
            law.next([d, e, f])
        };
        let predicted = energy(g, BASIS.map(next));
        let acquired: i64 = channels.map(next).map(|x| x * x).iter().sum();
        assert_eq!(predicted, acquired);
        predicted
    };
    assert_eq!(one_channel(g), None);
    assert_eq!(
        motion,
        channels.map(|[a, _, c]| (a - c).pow(2)).iter().sum()
    );
    let (held, changed) = (forecast(p), forecast(switched));
    println!(
        "six channel energies {seen:?}: two-tick motion {motion}, next energy {held} if held, {changed} if switched"
    );
}

#[cfg(test)]
mod tests {
    use super::super::LAWS;
    use super::*;

    #[test]
    fn changing_charge_preserves_energy_information_only_in_one_orientation() {
        let seeds = [[2, -1, 3], [-3, 4, 0]];
        let expected = std::array::from_fn(|i| {
            std::array::from_fn(|j| seeds.iter().map(|s| s[i] * s[j]).sum())
        });
        let nonzero = || LAWS.into_iter().filter(|law| law.q != 0);
        for a in nonzero() {
            for b in nonzero() {
                for c in nonzero() {
                    let steps = [a, b, c];
                    let full = a.reciprocal == b.reciprocal && b.reciprocal == c.reciprocal;
                    assert_eq!(
                        recover(steps, observe(&seeds, steps)),
                        full.then_some(expected)
                    );
                }
            }
        }
    }

    #[test]
    fn squares_recover_relative_signs_but_not_an_unexcited_cross_term() {
        for law in LAWS.into_iter().filter(|law| law.q != 0) {
            for a in -2..=2 {
                for b in -2..=2 {
                    for c in -2..=2 {
                        let s = [a, b, c];
                        let y = observe(&[s], [law; 3]);
                        let seed = one_channel(recover([law; 3], y).unwrap()).unwrap();
                        assert!(s == seed || s == seed.map(|x| -x));
                        let mut five: [i64; 5] = history(s, [law; 3])[..5].try_into().unwrap();
                        if law.reciprocal {
                            five.reverse();
                        }
                        let [a, b, c, _, _] = five;
                        if b != 0 {
                            let [u, v, w, x, y] = five.map(|n| n * n);
                            let ab = (x - u - law.q.pow(2) * v) / (2 * law.q);
                            let bc = (y - v - law.q.pow(2) * w) / (2 * law.q);
                            let pivot = v.isqrt();
                            let canonical = [ab / pivot, pivot, bc / pivot];
                            // A nonzero signed observation orients this representative.
                            assert_eq!(canonical.map(|n| b.signum() * n), [a, b, c]);
                        }
                    }
                }
            }
        }
        let p = Law::new(1, false);
        for steps in [[p; 3], [p, p, Law::new(1, true)], [Law::new(0, false); 3]] {
            let left = observe(&[[1, 0, 1]], steps);
            let right = observe(&[[1, 0, -1]], steps);
            assert_eq!(left[..5], right[..5]);
            assert_eq!(left[5] == right[5], steps != [p; 3]);
            assert_eq!(recover(steps, left).is_some(), steps == [p; 3]);
        }
        assert_eq!(recover([p; 3], [1, 1, 1, 1, 1, 1]), None); // half-integral ab
        assert_eq!(one_channel([[2, 0, 0], [0; 3], [0; 3]]), None);
    }

    #[test]
    fn relabelled_mixtures_keep_energy_and_motion_has_a_sharp_error_bound() {
        let u = [1, 2, -1];
        let v = [2, 0, 3];
        let mix = |a, b| std::array::from_fn(|i| a * u[i] + b * v[i]);
        for law in LAWS {
            let steps = [law; 3];
            assert_eq!(
                observe(&[mix(5, 0), mix(0, 5)], steps),
                observe(&[mix(3, 4), mix(4, -3)], steps)
            );
        }
        let steps = [Law::new(1, false); 3];
        let y = observe(&[u, v], steps);
        let motion = |[a, b, c, d, e, f]: [i64; 6]| a - b + c + d + e - f;
        assert_eq!(motion(y), energy(recover(steps, y).unwrap(), [1, 0, -1]));
        let signed_error = [1, -1, 1, 1, 1, -1];
        assert_eq!(
            motion(std::array::from_fn(|i| y[i] + signed_error[i])) - motion(y),
            6
        );
    }
}

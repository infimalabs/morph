//! Resolve the two parity blocks of a mixed pair without full tomography.

use super::{COMPLEMENT, CUTS, Complex, EPS, WORDS, entropy, multiply, near};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4};

const QUARTERS: [Complex; 4] = [(1., 0.), (0., 1.), (-1., 0.), (0., -1.)];
type Density = [[Complex; WORDS]; WORDS];
type Table = [f64; WORDS];

fn source(a: f64, b: f64) -> Density {
    std::array::from_fn(|x| {
        std::array::from_fn(|y| {
            if (x.count_ones() | y.count_ones()) & 1 != 0 {
                return (0., 0.);
            }
            let class_x = x.min(x ^ COMPLEMENT);
            let class_y = y.min(y ^ COMPLEMENT);
            let weight = if class_x == class_y {
                1.
            } else if class_x == 0 || class_y == 0 {
                a
            } else {
                b
            };
            (weight / 8., 0.)
        })
    })
}

fn rephase(state: &Density, phase: impl Fn(usize, usize) -> Complex) -> Density {
    std::array::from_fn(|x| std::array::from_fn(|y| multiply(state[x][y], phase(x, y))))
}

fn subsets(mask: usize) -> impl Iterator<Item = usize> {
    std::iter::successors(Some(mask), move |&m| (m != 0).then(|| (m - 1) & mask))
}

fn sign(mask: usize) -> f64 {
    if mask.count_ones().is_multiple_of(2) {
        1.
    } else {
        -1.
    }
}

fn exchange_table(left: &Density, right: &Density) -> Table {
    let mut table = [0.; WORDS];
    for x in 0..WORDS {
        for y in 0..WORDS {
            // Equal bits permit only +. On unequal bits each eigenprojector
            // has diagonal 1/2 and off-diagonal +/-1/2, with no other entries.
            let unequal = x ^ y;
            let weight = 1. / (1 << unequal.count_ones()) as f64;
            for flipped in subsets(unequal) {
                let entry = multiply(left[x][x ^ flipped], right[y][y ^ flipped]).0;
                for minus in subsets(unequal) {
                    table[minus] += weight * sign(minus & flipped) * entry;
                }
            }
        }
    }
    table
}

fn rotation(state: &Density) -> Density {
    rephase(state, |x, y| {
        QUARTERS[((x.count_ones() + 4 - y.count_ones()) % 4) as usize]
    })
}

fn trace_to(state: &Density, cut: usize) -> Density {
    let mut reduced = [[(0., 0.); WORDS]; WORDS];
    for (x, row) in state.iter().enumerate() {
        for (y, &(re, im)) in row.iter().enumerate() {
            if ((x ^ y) & !cut) == 0 {
                let entry = &mut reduced[x & cut][y & cut];
                entry.0 += re;
                entry.1 += im;
            }
        }
    }
    reduced
}

fn check_exchange(left: &Density, right: &Density) -> Table {
    let table = exchange_table(left, right);
    near(table.iter().sum(), 1.);
    assert!(table.iter().all(|&p| p >= -EPS));
    std::array::from_fn(|cut| {
        let l = trace_to(left, cut);
        let r = trace_to(right, cut);
        let moment: f64 = l
            .iter()
            .flatten()
            .zip(r.iter().flatten())
            .map(|(&(a, b), &(c, d))| a * c + b * d)
            .sum();
        let from_table: f64 = table
            .iter()
            .enumerate()
            .map(|(i, p)| sign(cut & i) * p)
            .sum();
        near(from_table, moment);
        from_table
    })
}

fn block_spectrum(state: &Density, x: usize, y: usize) -> [f64; 2] {
    let (a, d) = (state[x][x].0, state[y][y].0);
    let (re, im) = state[x][y];
    let gap = (a - d).hypot(2. * re.hypot(im));
    [(a + d - gap) / 2., (a + d + gap) / 2.]
}

fn pair_spectrum(reduced: &Density, cut: usize) -> [f64; 4] {
    let [a, b] = block_spectrum(reduced, 0, cut);
    let first = cut & cut.wrapping_neg();
    let [c, d] = block_spectrum(reduced, first, cut ^ first);
    [a, b, c, d]
}

fn in_block_order([even, odd]: [f64; 2]) -> [f64; 4] {
    [
        (1. - even) / 4.,
        (1. + even) / 4.,
        (1. - odd) / 4.,
        (1. + odd) / 4.,
    ]
}

fn squared_magnitudes(ordinary: f64, rotated: f64) -> [f64; 2] {
    [4. * (ordinary - rotated), 4. * (ordinary + rotated) - 2.]
}

fn pauli(state: &Density, flip: usize, y: usize) -> f64 {
    state
        .iter()
        .enumerate()
        .map(|(x, row)| {
            let phasor = QUARTERS[y.count_ones() as usize];
            sign(x & y) * multiply(row[x ^ flip], phasor).0
        })
        .sum()
}

fn pauli_magnitudes(state: &Density, cut: usize) -> [f64; 2] {
    let [xx, yy, xy, yx] = [0, cut, cut ^ 1, 1].map(|y| pauli(state, cut, y));
    [(xx - yy).hypot(xy + yx), (xx + yy).hypot(xy - yx)]
}

fn entropy_from_magnitude(m: f64) -> f64 {
    entropy([(1. - m) / 4., (1. + m) / 4.])
}

fn entropy_interval(ordinary: &Table, rotated: &Table, radius: f64) -> [f64; 2] {
    let squared_radius = 8. * radius;
    let mut bounds = [0.; 2];
    for cut in CUTS {
        for q in squared_magnitudes(ordinary[cut], rotated[cut]) {
            let lo = (q - squared_radius).clamp(0., 1.);
            let hi = (q + squared_radius).clamp(0., 1.);
            bounds[0] += entropy_from_magnitude(hi.sqrt());
            bounds[1] += entropy_from_magnitude(lo.sqrt());
        }
    }
    bounds
}

#[test]
fn full_exchange_table_ties_across_the_entropy_threshold() {
    let t = 3_f64.sqrt() / 2.;
    let low = source(FRAC_1_SQRT_2, 1.);
    let high = source(t, t);
    for (p, q) in exchange_table(&low, &low)
        .into_iter()
        .zip(exchange_table(&high, &high))
    {
        near(p, q);
    }
    let ordinary = check_exchange(&low, &low);
    for (cut, got) in ordinary.into_iter().enumerate() {
        let moment = [1., 1. / 2., 7. / 16., 13. / 32., 13. / 16.][cut.count_ones() as usize];
        near(got, moment);
    }
    let totals = [&low, &high].map(|state| {
        CUTS.into_iter()
            .map(|cut| entropy(pair_spectrum(&trace_to(state, cut), cut)))
            .sum::<f64>()
    });
    assert!((3.90..3.91).contains(&totals[0]));
    assert!((4.06..4.07).contains(&totals[1]));

    let low_rotated = check_exchange(&low, &rotation(&low));
    let high_rotated = check_exchange(&high, &rotation(&high));
    for cut in CUTS {
        near(low_rotated[cut], 5. / 16.);
        near(high_rotated[cut], 1. / 4.);
    }
    assert!(entropy_interval(&ordinary, &low_rotated, 0.0001)[1] < 4.);
    assert!(entropy_interval(&ordinary, &high_rotated, 0.0001)[0] > 4.);
    let [lo, hi] = entropy_interval(&ordinary, &low_rotated, 1. / 16.);
    assert!(lo < totals[0] && totals[1] < hi);
}

#[test]
fn a_phase_setting_recovers_both_blocks_including_complex_coherence() {
    let a = FRAC_1_SQRT_2;
    let t = 3_f64.sqrt() / 2.;
    let base = source(a, 1.);
    let complex = rephase(&base, |x, y| {
        let angle = |w: usize| FRAC_PI_2 * (w & 1) as f64 + FRAC_PI_4 * ((w >> 1) & 1) as f64;
        let (sin, cos) = (angle(x) - angle(y)).sin_cos();
        (cos, sin)
    });
    assert!(trace_to(&complex, CUTS[0])[0][CUTS[0]].1.abs() > 0.1);
    for state in [base, source(t, t), complex] {
        let ordinary = check_exchange(&state, &state);
        let rotated = check_exchange(&state, &rotation(&state));
        for cut in CUTS {
            let direct = pair_spectrum(&trace_to(&state, cut), cut);
            let exchange =
                squared_magnitudes(ordinary[cut], rotated[cut]).map(|q| q.clamp(0., 1.).sqrt());
            let local = pauli_magnitudes(&state, cut);
            for (predicted, actual) in in_block_order(exchange).into_iter().zip(direct) {
                near(predicted, actual);
            }
            for (predicted, actual) in in_block_order(local).into_iter().zip(direct) {
                near(predicted, actual);
            }
        }
    }
}

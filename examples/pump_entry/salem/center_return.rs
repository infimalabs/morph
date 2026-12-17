//! Probe the same marked root before and after cutting the shortest arm.
use super::{Poly, mul};
use crate::exact::rank;
use morph::experimental::cartan::{Cartan, characteristic, determinant};

const CENTER: usize = 0;
const SHORT: usize = 1;
const MIDDLE: usize = 2;
const LONG: usize = 4;
const E9: usize = 9;
const ALTERNATING: [i64; E9] = [0, 1, 0, 0, -1, 0, 1, 0, -1];
const PERIOD_THREE: [i64; E9] = [0, 0, 1, 0, -1, 0, 0, 0, 1];

fn diagram(c: usize, connected: bool) -> Cartan {
    let star = Cartan::star([1, 2, c]).unwrap();
    if connected {
        return star;
    }
    let mut rows = star.rows().to_vec();
    (rows[CENTER][SHORT], rows[SHORT][CENTER]) = (0, 0);
    Cartan::new(rows).unwrap()
}

fn tick(a: &Cartan, state: &mut [i64], input: i64) {
    // Center, depth two on the middle arm, then even depths on the long arm.
    tick_with_colors(a, state, input, |i| {
        matches!(i, CENTER | 3) || (i > LONG && i % 2 == 1)
    });
}

fn tick_with_colors(a: &Cartan, state: &mut [i64], input: i64, is_black: impl Fn(usize) -> bool) {
    for black in [true, false] {
        for (i, row) in a.rows().iter().enumerate() {
            if black == is_black(i) {
                state[i] -= row
                    .iter()
                    .zip(state.iter())
                    .map(|(a, w)| a * w)
                    .sum::<i64>();
            }
        }
        if black {
            state[CENTER] += input;
        }
    }
}

fn path(nodes: usize) -> Poly {
    vec![1; nodes + 1]
}

fn transfer(c: usize, connected: bool) -> (Poly, Poly) {
    let arms = [1, 2, c].map(path);
    let numerator = mul(&mul(&arms[0], &arms[1]), &arms[2]);
    let mut denominator = mul(&[1, 1], &numerator);
    for i in usize::from(!connected)..arms.len() {
        let shortened = &arms[i][..arms[i].len() - 1];
        let others = mul(&arms[(i + 1) % 3], &arms[(i + 2) % 3]);
        for (coefficient, used) in denominator[1..].iter_mut().zip(mul(shortened, &others)) {
            *coefficient -= used;
        }
    }
    (numerator, denominator)
}

#[test]
fn fixed_probe_detects_the_three_arm_return_and_the_edge_cut() {
    for (c, three_order, cut_order, three_gram, cut_gram) in
        [(4, 8, 7, 1, 16), (5, 6, 6, 0, 18), (6, 10, 9, -1, 20)]
    {
        for (connected, order, gram) in [
            (true, three_order, three_gram),
            (false, cut_order, cut_gram),
        ] {
            let a = diagram(c, connected);
            let n = a.rank();
            let (numerator, full) = transfer(c, connected);
            let restriction = match (c, connected) {
                (5, true) => Some(mul(&[1, -2, 1], &path(4))), // (x−1)² Φ₅
                (5, false) => Some(vec![1, 0, 0, 1, 0, 0, 1]), // Φ₉
                (_, false) => Some(path(c + 3)),
                (_, true) => None,
            };
            let law = restriction.as_deref().unwrap_or(&full);
            assert_eq!(law.len() - 1, order);
            assert_eq!(a.determinant(), Some(gram));
            assert_eq!(full.iter().sum::<i128>(), i128::from(gram));

            let mut element = vec![vec![0; n]; n];
            let mut tape = vec![0; n + order];
            for j in 0..n {
                let mut state = vec![0; n];
                state[j] = 1;
                tape[0] = state[CENTER];
                tick(&a, &mut state, 0);
                for (row, &coordinate) in element.iter_mut().zip(&state) {
                    row[j] = coordinate;
                }
                for value in &mut tape[1..] {
                    *value = state[CENTER];
                    tick(&a, &mut state, 0);
                }
                // Each of the first n shifts annihilates all basis states.
                for window in tape.windows(order + 1) {
                    let residual = window
                        .iter()
                        .zip(law)
                        .map(|(&s, k)| i128::from(s) * k)
                        .sum::<i128>();
                    assert_eq!(residual, 0, "arm {c}, connected {connected}, seed {j}");
                }
            }
            let measured: Poly = characteristic(&element)
                .unwrap()
                .into_iter()
                .map(i128::from)
                .collect();
            assert_eq!(measured, full);

            let mut state = vec![0; n];
            tick(&a, &mut state, 1);
            for value in &mut tape {
                *value = state[CENTER];
                tick(&a, &mut state, 0);
            }
            // Multiply the measured Laurent series by the full monic law.
            for i in 0..n {
                let coefficient = (0..=i)
                    .map(|t| i128::from(tape[t]) * full[n - i + t])
                    .sum::<i128>();
                assert_eq!(coefficient, numerator[n - 1 - i]);
            }
            // A lower-order law would make these order consecutive columns dependent.
            let hankel: Vec<_> = (0..order).map(|i| tape[i..i + order].to_vec()).collect();
            assert_ne!(
                determinant(&hankel).unwrap(),
                0,
                "arm {c}, connected {connected}"
            );
        }
    }
}

#[test]
fn first_trace_echo_between_adjacent_ranks() {
    const LAST: usize = 32;
    const LEN: usize = 2 * (LAST - 2);

    fn readings(n: usize) -> ([i64; LEN], [i64; LAST - 1]) {
        let a = diagram(n - 4, true);
        let mut state = vec![0; n];
        let mut trace = [0; LEN];
        for seed in 0..n {
            state.fill(0);
            state[seed] = 1;
            for sum in &mut trace[1..LEN.min(2 * (n - 2))] {
                tick(&a, &mut state, 0);
                *sum += state[seed];
            }
        }
        state.fill(0);
        let mut impulse = [0; LAST - 1];
        for (j, h) in impulse[..n - 2].iter_mut().enumerate() {
            tick(&a, &mut state, i64::from(j == 0));
            *h = state[CENTER];
        }
        (trace, impulse)
    }

    let plastic = |seed: [i64; 3]| {
        let mut p = [0; LEN];
        p[..3].copy_from_slice(&seed);
        for j in 3..LEN {
            p[j] = p[j - 2] + p[j - 3];
        }
        p
    };
    let perrin = plastic([3, 0, 2]);
    let gaps = plastic([1, 0, 1]);
    let mut lower = readings(E9);
    for n in E9..=LAST {
        let upper = readings(n + 1);
        let m = n - 2;
        let (trace, h) = &lower;
        assert_eq!(h[..m - 1], upper.1[..m - 1]);
        // The launch counts as lap one. Only this center sample is needed.
        let reference = gaps[m + 4];
        assert_eq!((h[m - 1], upper.1[m - 1]), (reference - 1, reference));
        let differs = |lap: usize, value: i64| value & 1 != [1, 0, 1, 1, 1, 0, 0][(lap + 4) % 7];
        assert!(differs(m, h[m - 1]));
        assert!(!differs(m, upper.1[m - 1]));
        let first = (7..=m).find(|&lap| differs(lap, h[lap - 1]));
        assert_eq!(first.map(|lap| lap + 2), Some(n));
        if n == 20 {
            assert_eq!((h[17], upper.1[17]), (199, 200));
        }
        for j in 1..m {
            assert_eq!(trace[j] + 1, perrin[j]);
        }
        let difference = |j: usize| upper.0[j] - trace[j];
        assert_eq!(difference(m), m as i64);
        for j in m + 1..2 * m {
            let count = j.checked_sub(m + 4).map_or(0, |i| gaps[i]);
            assert_eq!(difference(j), j as i64 * count);
        }
        for modulus in 2..=LAST {
            let first = (1..2 * m).find(|&j| difference(j) % modulus as i64 != 0);
            let delay = match modulus {
                _ if !m.is_multiple_of(modulus) => 0,
                2 => 7,
                4 => 6,
                _ => 4,
            };
            assert_eq!(first, Some(m + delay), "rank {n} mod {modulus}");
        }
        lower = upper;
    }
}

#[test]
fn center_impulse_recovers_connected_arm_lengths() {
    fn impulse(c: usize, connected: bool) -> [i64; 8] {
        let a = diagram(c, connected);
        let mut state = vec![0; a.rank()];
        std::array::from_fn(|t| {
            tick(&a, &mut state, i64::from(t == 0));
            state[CENTER]
        })
    }

    fn recover(h: &[i64]) -> Option<Vec<usize>> {
        assert_eq!(h[0], 1);
        let degree = usize::try_from(1 + h[1]).unwrap();
        let mut arms = Vec::new();
        let mut inverse = vec![1, -h[1]];
        let mut divisor_sum = 0;
        for j in 2..h.len() {
            let coefficient = -(1..=j).map(|i| h[i] * inverse[j - i]).sum::<i64>();
            inverse.push(coefficient);
            divisor_sum += coefficient;
            let known = arms.iter().filter(|&&l| j.is_multiple_of(l + 1)).count();
            let count = usize::try_from(divisor_sum).unwrap() - known;
            arms.extend(std::iter::repeat_n(j - 1, count));
            if arms.len() == degree {
                return Some(arms);
            }
        }
        None
    }

    let short = impulse(5, true);
    let long = impulse(6, true);
    assert_eq!(short[..6], long[..6]);
    assert_eq!(short[6], long[6] - 1);
    assert_eq!(recover(&short[..6]), None);
    assert_eq!(recover(&short[..7]), Some(vec![1, 2, 5]));
    assert_eq!(recover(&long[..7]), None);
    assert_eq!(recover(&long), Some(vec![1, 2, 6]));
    assert_eq!(recover(&impulse(2, true)), Some(vec![1, 2, 2]));
    assert_eq!(recover(&impulse(5, false)), Some(vec![2, 5]));
}

#[test]
fn e9_can_alternate_or_return_in_three_ticks_without_a_center_signal() {
    let a = diagram(5, true);
    let mut alternating = ALTERNATING;
    tick(&a, &mut alternating, 0);
    assert_eq!(alternating, ALTERNATING.map(|w| -w));
    assert_eq!(alternating[MIDDLE], 0);

    let mut period_three = PERIOD_THREE;
    for middle in [1, 0, -1] {
        assert_eq!(
            (
                period_three[CENTER],
                period_three[SHORT],
                period_three[MIDDLE]
            ),
            (0, 0, middle)
        );
        tick(&a, &mut period_three, 0);
    }
    assert_eq!(period_three, PERIOD_THREE);
}

#[test]
fn only_the_long_arm_tap_completes_integer_readback() {
    let a = diagram(5, true);
    let taps = [CENTER, SHORT, MIDDLE, LONG];
    let mut rows = [[[0i128; E9]; E9]; 4];
    for j in 0..E9 {
        let mut state = [0; E9];
        state[j] = 1;
        let [center, short, middle, long] = &mut rows;
        for (((center, short), middle), long) in center.iter_mut().zip(short).zip(middle).zip(long)
        {
            for (row, node) in [center, short, middle, long].into_iter().zip(taps) {
                row[j] = i128::from(state[node]);
            }
            tick(&a, &mut state, 0);
        }
    }
    let calibrated: Vec<_> = rows[0][..6]
        .iter()
        .chain(&rows[3][..3])
        .map(|row| row.map(|v| i64::try_from(v).unwrap()).to_vec())
        .collect();
    assert_eq!(determinant(&calibrated), Some(-1));

    // Modular ranks are lower bounds over Q. The dark period-three pair is
    // invisible at the short tap; the alternating state is invisible at the
    // middle tap. Verify these independent kernels for both nine-word windows.
    let mut shifted = PERIOD_THREE;
    tick(&a, &mut shifted, 0);
    assert_ne!(
        PERIOD_THREE[MIDDLE] * shifted[MIDDLE + 1],
        PERIOD_THREE[MIDDLE + 1] * shifted[MIDDLE],
    );
    for (port, invisible, expected) in [
        (1, &[PERIOD_THREE, shifted][..], 7),
        (2, &[ALTERNATING][..], 8),
    ] {
        let mut paired: Vec<_> = rows[0].into_iter().chain(rows[port]).collect();
        for seed in invisible {
            assert!(paired.iter().all(|row| {
                row.iter()
                    .zip(seed)
                    .map(|(a, &w)| a * i128::from(w))
                    .sum::<i128>()
                    == 0
            }));
        }
        assert_eq!(rank(&mut paired), expected);
    }
}

#[test]
fn the_two_port_schedule_is_unimodular_across_residue_classes() {
    // All six residues of c+1 twice, including the shortest arms and E9.
    for (c, hidden) in [
        (1, 1),
        (2, 2),
        (3, 1),
        (4, 0),
        (5, 3),
        (6, 0),
        (7, 1),
        (8, 2),
        (9, 1),
        (10, 0),
        (11, 3),
        (12, 0),
    ] {
        let a = diagram(c, true);
        let n = a.rank();
        let center_reads = n - hidden;
        let mut observation = vec![vec![0; n]; n];
        for j in 0..n {
            let mut state = vec![0; n];
            state[j] = 1;
            for t in 0..center_reads {
                observation[t][j] = state[CENTER];
                if t < hidden {
                    observation[center_reads + t][j] = state[LONG];
                }
                tick(&a, &mut state, 0);
            }
        }
        assert_eq!(determinant(&observation).unwrap().abs(), 1, "arm {c}");
    }
}

#[test]
fn one_extra_mirror_at_the_end_recovers_the_start_and_restores_the_orbit() {
    // Native E labels, not the center-first numbering of the two-color sweep.
    const HUB: usize = 2;
    for n in 9..=20 {
        let a = Cartan::e_series(n).unwrap();
        let extended = Cartan::e_series(n + 1).unwrap();
        let mut silent = vec![1];
        for period in [2, 3] {
            if (n - 3) % period == 0 {
                silent = mul(&silent, &path(period - 1));
            }
        }
        let g = i64::try_from(silent.iter().sum::<i128>()).unwrap();
        let plain = n + 1 - silent.len();
        let mut law = transfer(n - 4, true).1;
        // Divide by the silent law from its unit constant term.
        for i in 1..=n {
            for j in 1..=i.min(silent.len() - 1) {
                let term = silent[j] * law[i - j];
                law[i] -= term;
            }
        }
        assert!(law[plain + 1..].iter().all(|&x| x == 0));
        assert_eq!(law[plain], 1);

        // No extension, last, first. A determinant of 6 alone would not
        // tell us whether a single fixed difference accounts for all six.
        for (pulse, index) in [(n, g), (n - 1, 1), (plain, g - 1)] {
            if plain == n && index != 1 {
                continue;
            }
            let mut rows = vec![vec![0; n]; n];
            for column in 0..n {
                let mut x = vec![0; n];
                x[column] = 1;
                let mut hub = vec![0; n];
                for t in 0..plain {
                    if t > 0 {
                        a.lap(&mut x).unwrap();
                    }
                    hub[t] = x[HUB];
                    rows[t][column] = x[HUB];
                }
                let mut untouched = x.clone();
                for t in plain..n {
                    let forecast = -law[..plain]
                        .iter()
                        .zip(&hub[t - plain..t])
                        .map(|(&a, &b)| a * i128::from(b))
                        .sum::<i128>();
                    hub[t] = i64::try_from(forecast).unwrap();
                    if t == pulse {
                        x.insert(n - 1, 0);
                        extended.lap(&mut x).unwrap();
                        x.remove(n - 1);
                    } else {
                        for i in (0..n).rev().filter(|&i| i != n - 2) {
                            a.reflect(&mut x, i).unwrap();
                        }
                    }
                    rows[t][column] = x[HUB];
                    let delta = x[HUB] - hub[t];
                    for w in &mut x[..n - 1] {
                        *w -= delta;
                    }
                    a.lap(&mut untouched).unwrap();
                    assert_eq!(x, untouched);
                }
            }
            assert_eq!(determinant(&rows).unwrap().abs(), index, "E{n}, {pulse}");
        }
    }
    let a = Cartan::e_series(E9).unwrap();
    let mut root = [2, 4, 6, 5, 4, 3, 2, 1, 3];
    for i in 0..E9 {
        let before = root;
        a.reflect(&mut root, i).unwrap();
        assert_eq!(root, before);
    }
    assert_eq!((root[HUB] % 6, root[E9 - 2] % 6), (0, 1));
}

#[test]
fn unequal_arms_hide_only_their_shared_standing_modes() {
    fn observe<const N: usize>(
        m: usize,
        n: usize,
        hidden: usize,
        shared: Option<(&[i64], &[i64])>,
    ) {
        assert_eq!(N, 1 + m + n);
        let path = Cartan::star([m, n, 0]).unwrap();
        let advance = |state: &mut [i64; N]| {
            tick_with_colors(&path, state, 0, |i| {
                (if i <= m { i } else { i - m }) % 2 == 0
            });
        };
        let mut tape = [[0; N]; N];
        for col in 0..N {
            let mut state = [0; N];
            state[col] = 1;
            for row in &mut tape {
                row[col] = i128::from(state[CENTER]);
                advance(&mut state);
            }
        }
        // The independent coupled map has dimension N: Cayley-Hamilton
        // extends equality on the first N observations to every later lap.
        assert_eq!(rank(&mut tape), N - hidden);
        if let Some((a, b)) = shared {
            let (mut left, mut right) = ([0; N], [0; N]);
            left[1..=m].copy_from_slice(a);
            right[m + 1..].copy_from_slice(b);
            assert_ne!(left[1], right[1]); // a local branch tap separates them
            let mut difference = std::array::from_fn(|i| left[i] - right[i]);
            for k in 0..N {
                assert_eq!(left[CENTER], right[CENTER]);
                assert_eq!(difference[CENTER], 0);
                if k == 1 {
                    assert_eq!(left[CENTER], 1);
                }
                advance(&mut left);
                advance(&mut right);
                advance(&mut difference);
            }
        }
    }
    observe::<8>(2, 5, 2, Some((&[1, 1], &[1, 1, 0, -1, -1])));
    observe::<7>(2, 4, 0, None);
    observe::<5>(1, 3, 1, Some((&[1], &[1, 0, -1])));
}

fn twin_arm_sums(state: &[i64]) -> Vec<i128> {
    let [h, a, u, b, v, tail @ ..] = state else {
        unreachable!("two length-two arms");
    };
    [
        i128::from(*h),
        i128::from(*a) + i128::from(*b),
        i128::from(*u) + i128::from(*v),
    ]
    .into_iter()
    .chain(tail.iter().copied().map(i128::from))
    .collect()
}

fn twin_arm_quotient_tick(state: &mut [i128], input: i64) {
    let [hub, near, far, long @ ..] = state else {
        unreachable!("two summed arm depths");
    };
    *hub = *near + long[0] - *hub + i128::from(input);
    *far = *near - *far;
    for i in (1..long.len()).step_by(2).chain((0..long.len()).step_by(2)) {
        let previous = if i == 0 { *hub } else { long[i - 1] };
        long[i] = previous + long.get(i + 1).copied().unwrap_or(0) - long[i];
    }
    *near = 2 * *hub + *far - *near;
}

fn twin_arm_difference_at([near, far]: [i128; 2], lap: usize) -> [i128; 2] {
    match lap % 3 {
        0 => [near, far],
        1 => [-far, near - far],
        _ => [far - near, -near],
    }
}

fn lift_twin_pair(sum: i128, difference: i128) -> Option<[i128; 2]> {
    if (sum ^ difference) & 1 != 0 {
        return None;
    }
    Some([(sum + difference) / 2, (sum - difference) / 2])
}

#[test]
fn twin_arm_checkpoint_restarts_both_dirty_labels_at_every_phase() {
    for c in [1, 2, 5, 6] {
        let star = Cartan::star([2, 2, c]).unwrap();
        let mut first: Vec<i64> = [3, 9, -2, -4, 6].into_iter().chain(1..=c as i64).collect();
        let mut second = first.clone();
        second.swap(1, 3);
        second.swap(2, 4);
        let saved = [13, -8];
        let mut quotient = twin_arm_sums(&first);
        for (lap, drive) in [2, -5, 0, 1, 0, 4, -3].into_iter().enumerate() {
            assert_eq!(twin_arm_sums(&first), quotient, "arm {c}, lap {lap}");
            assert_eq!(twin_arm_sums(&second), quotient, "arm {c}, lap {lap}");
            assert_ne!(&first[1..5], &second[1..5]);
            let [dn, df] = twin_arm_difference_at(saved, lap);
            for (sign, native) in [(1, &first), (-1, &second)] {
                let [a, b] = lift_twin_pair(quotient[1], sign * dn).unwrap();
                let [u, v] = lift_twin_pair(quotient[2], sign * df).unwrap();
                let restored = [quotient[0], a, u, b, v]
                    .into_iter()
                    .chain(quotient[3..].iter().copied());
                assert!(
                    restored.eq(native.iter().copied().map(i128::from)),
                    "arm {c}, lap {lap}, sign {sign}"
                );
            }
            let even_depth = |i| matches!(i, 0 | 2 | 4) || (i > 5 && i % 2 == 0);
            tick_with_colors(&star, &mut first, drive, even_depth);
            tick_with_colors(&star, &mut second, drive, even_depth);
            twin_arm_quotient_tick(&mut quotient, drive);
        }
    }
}

#[test]
fn twin_arm_checkpoint_needs_matching_parity_and_widened_words() {
    assert_eq!(lift_twin_pair(5, 0), None); // an equal-arm promise cannot lift an odd sum
    assert_eq!(lift_twin_pair(4, 1), None);
    assert_eq!(lift_twin_pair(-5, 3), Some([-1, -4]));
    assert_eq!(lift_twin_pair(4, 0), Some([2, 2]));

    let [hi, lo] = [i64::MAX, i64::MIN];
    let quotient = twin_arm_sums(&[0, hi, lo, hi, hi, 0]);
    let [hi, lo] = [i128::from(hi), i128::from(lo)];
    assert_eq!(quotient[1], 2 * hi);
    assert!(i64::try_from(quotient[1]).is_err());
    let difference = lo - hi;
    assert!(i64::try_from(difference).is_err());
    assert_eq!(lift_twin_pair(quotient[1], 0), Some([hi, hi]));
    assert_eq!(lift_twin_pair(quotient[2], difference), Some([lo, hi]));
}

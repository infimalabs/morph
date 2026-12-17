//! Two inverse questions on the same junction: the exterior impulse tape and the sealed spectrum.
use super::OpenJunction;
use crate::exact::{P, Q, int, polynomial_gcd};
use morph::experimental::cartan::characteristic;

// This switch acts at the receiving head, including on samples already in flight.
fn tape<const N: usize>(arms: [&[i128]; 2], sign_a: i128, pulse: bool) -> [Q; N] {
    let mut port = OpenJunction::new(arms);
    std::array::from_fn(|t| {
        *port.arms[0].front_mut().unwrap() *= sign_a;
        let y = port.tick(i128::from(pulse && t == 0), [1; 2]);
        Q::new(y, port.scale)
    })
}

// Reverse one long launch for each block used to recover a head.
fn signs(b: usize, t: usize) -> [i128; 2] {
    let long = if b.is_multiple_of(2) { -1 } else { 1 };
    [1, if t == 2 || t == 2 * b { -long } else { long }]
}

fn sum(values: &[Q]) -> Q {
    values.iter().copied().fold(int(0), |s, v| s + v)
}

fn alternate(y: &mut [Q]) {
    for odd in y.iter_mut().skip(1).step_by(2) {
        *odd = int(0) - *odd;
    }
}

// Input already demodulated. Reuse the output buffer for the sliding checks.
fn syndrome(y: &[Q], fill: &mut [Q]) {
    let b = fill.len() - 1;
    let h = b - 2;
    assert!(b >= 6 && y.len() == 2 * b - 1);
    let checks = &mut fill[..=h];
    let mut window = sum(&y[..b]);
    for (i, check) in checks.iter_mut().enumerate() {
        *check = int(2) * window - y[i] + int(3) * y[i + b];
        window = window - y[i] + y[i + b];
    }
    checks[2] = int(0); // a head measurement, not a parity check
}

// A reversed sign at i gives 4u_i−2z_i instead of a parity check.
fn heads(y: &mut [Q], fill: &mut [Q], i: usize) {
    let end = i + fill.len() - 1;
    let u = (int(2) * sum(&y[i..end]) + y[i] + int(3) * y[end]) / int(4);
    let mut a = u + sum(&y[..i]);
    fill[0] = a;
    alternate(y);
    for (head, &sample) in fill[1..].iter_mut().zip(y.iter()) {
        *head = int(3) * sample / int(2) - a;
        a = sample - a;
    }
}

// Repair one phase in place and recover the short head then b long heads.
fn repair(y: &mut [Q], fill: &mut [Q]) -> Option<usize> {
    let b = fill.len() - 1;
    let h = b - 2;
    alternate(y);
    syndrome(y, fill);
    let checks = &fill[..=h];
    let (left, right) = (checks[0], checks[h]);
    let error = if left == int(0) && right == int(0) {
        None
    } else if right == int(0) {
        let k = checks.iter().rposition(|&v| v != int(0)).unwrap();
        let j = k + usize::from(k > 0 && checks[k] == left);
        Some((j, if j == 0 { left } else { left / int(2) }))
    } else if left == int(0) {
        let k = checks.iter().position(|&v| v != int(0)).unwrap();
        let j = k - usize::from(k < h && checks[k] == right);
        Some((b + j, right / int(if j == h { 3 } else { 2 })))
    } else if left == int(2) * right {
        Some((h, right))
    } else if left == right {
        Some((b - 1, right / int(2)))
    } else {
        assert_eq!(int(2) * left, int(3) * right);
        Some((b, right / int(2)))
    };
    if let Some((j, amount)) = error {
        y[j] = y[j] - amount;
    }

    heads(y, fill, 2);
    error.map(|(j, _)| j)
}

// At most two adjacent bad visits. Read the guarded suffix only if needed.
fn burst(y: &mut [Q], fill: &mut [Q]) {
    let b = fill.len() - 1;
    let (front, tail) = y.split_at_mut(2 * b - 1);
    alternate(front);
    syndrome(front, fill);
    if fill[..b - 1].iter().all(|&v| v == int(0)) {
        heads(front, fill, 2);
        return;
    }
    alternate(front);
    let clean = &mut tail[1..];
    alternate(clean);
    heads(clean, fill, 0);
    // After 2b visits the long FIFO is aligned. Undo one scatter in place.
    for t in (0..2 * b).rev() {
        let slot = 1 + t % b;
        let left = fill[0];
        let right = int(signs(b, t)[1]) * fill[slot];
        let sample = int(2) * (left + right);
        fill[0] = sample - left;
        fill[slot] = sample - right;
    }
}

#[test]
fn scattering_bursts_cross_the_phase_boundary_and_the_guard() {
    for (g, b) in [(1, 7), (2, 6)] {
        let initial: Vec<_> = (0..g * (b + 1)).map(|t| t as i128 % 3 - 1).collect();
        let mut port = OpenJunction::new([&initial[..g], &initial[g..]]);
        let tape: Vec<_> = (0..g * (3 * b + 1))
            .map(|t| Q::new(port.tick(0, signs(b, t / g)), port.scale))
            .collect();
        let mut phase = vec![int(0); 3 * b + 1];
        let mut fill = vec![int(0); b + 1];
        for (visits, span) in [(2 * b - 1, g), (3 * b + 1, 2 * g)] {
            for start in 0..=g * visits - span {
                for r in 0..g {
                    let block = &mut phase[..visits];
                    for (i, value) in block.iter_mut().enumerate() {
                        let t = r + g * i;
                        *value = tape[t] + int(i128::from((start..start + span).contains(&t)));
                    }
                    if span == g {
                        repair(block, &mut fill);
                    } else {
                        burst(block, &mut fill);
                    }
                    let expected = initial[r..].iter().step_by(g).copied().map(int);
                    assert!(fill.iter().copied().eq(expected));
                }
            }
        }
    }
}

#[test]
fn scattering_locates_one_bad_echo_even_on_the_last_return() {
    for (g, b) in [(1, 6), (1, 7), (1, 12), (2, 6)] {
        let d = g * (b + 1);
        let ticks = g * (2 * b - 1);
        let mut initial = vec![0; d];
        let mut fill = vec![int(0); b + 1];
        let mut phase = vec![int(0); 2 * b - 1];
        for basis in 0..=d {
            for (j, cell) in initial.iter_mut().enumerate() {
                *cell = if basis == d {
                    j as i128 - 4
                } else {
                    i128::from(j == basis)
                };
            }
            let mut port = OpenJunction::new([&initial[..g], &initial[g..]]);
            let tape: Vec<_> = (0..ticks)
                .map(|t| Q::new(port.tick(0, signs(b, t / g)), port.scale))
                .collect();
            for bad in 0..=ticks {
                for r in 0..g {
                    for (i, sample) in phase.iter_mut().enumerate() {
                        let t = r + g * i;
                        *sample = tape[t] + if t == bad { Q::new(-5, 7) } else { int(0) };
                    }
                    let located = repair(&mut phase, &mut fill).map(|i| r + g * i);
                    assert_eq!(located, (bad < ticks && bad % g == r).then_some(bad));
                    assert!(phase.iter().eq(tape.iter().skip(r).step_by(g)));
                    let expected = initial[r..].iter().step_by(g).copied().map(int);
                    assert!(fill.iter().copied().eq(expected));
                }
            }
        }
    }
}

#[test]
fn scattering_one_tick_less_leaves_two_possible_fills() {
    for (g, b) in [(1, 6), (1, 9), (2, 6)] {
        let start = g * (b - 2) + g - 1;
        for alpha in [-1, 1] {
            let mut long = vec![0; g * b];
            long[start] = 3;
            long[start + g] = alpha;
            let mut port = OpenJunction::new([&[0; 2][..g], &long]);
            for t in 0..g * (2 * b - 1) - 1 {
                let launch = if t == start {
                    [alpha, 1]
                } else {
                    signs(b, t / g)
                };
                let y = port.tick(0, launch);
                let received = if t == start { 2 * port.scale } else { 0 };
                // Zero fill lies at start; this fill lies one phase visit later.
                let pulse = 2 * alpha * i128::from(t == start + g);
                assert_eq!(y - received, pulse * port.scale);
            }
            // At the single-error deadline there is exactly one more pulse.
            // Erase the first two (span g+1) or forge this one from silence.
            // Alternatively retain just the first, hiding two separated errors.
            let echo = port.coast();
            assert_eq!(3 * echo.abs(), 2 * port.scale);
            assert_eq!(start + g + g * (b - 1), g * (2 * b - 1) - 1);
        }
    }
}

fn response<const N: usize>(arms: [&[i128]; 2], sign_a: i128) -> [Q; N] {
    let driven = tape::<N>(arms, sign_a, true);
    let baseline = tape::<N>(arms, sign_a, false);
    std::array::from_fn(|t| driven[t] - baseline[t])
}

fn arrived(r: &[Q]) -> Vec<usize> {
    // (1+R)U=(1+3R)/2, with U[0]=0. Compute only the measured prefix.
    let mut u = vec![int(0); r.len()];
    for t in 1..r.len() {
        let mixed = (1..t).fold(int(0), |s, i| s + r[i] * u[t - i]);
        u[t] = (Q::new(3, 2) * r[t] - mixed) / (int(1) + r[0]);
    }
    let mut delays = Vec::new();
    for d in 1..u.len() {
        let count = u[d];
        if count == int(0) {
            continue;
        }
        let (n, den) = count.parts();
        assert_eq!(den, 1);
        delays.extend(std::iter::repeat_n(d, usize::try_from(n).unwrap()));
        // Remove the entire known arm series, including its negative second echo.
        for (k, j) in (d..u.len()).step_by(d).enumerate() {
            u[j] = if k % 2 == 0 {
                u[j] - count
            } else {
                u[j] + count
            };
        }
    }
    delays
}

#[test]
fn scattering_prefix_recovers_only_the_delays_that_have_arrived() {
    for ds in [[1, 1], [2, 4], [2, 6], [3, 3]] {
        let r = response::<10>([&[0; 6][..ds[0]], &[0; 6][..ds[1]]], 1);
        for t in 0..r.len() {
            assert_eq!(arrived(&r[..=t]), &ds[..ds.partition_point(|&d| d <= t)]);
        }
    }
    let short = response::<5>([&[0; 2], &[0; 4]], 1);
    let long = response::<5>([&[0; 2], &[0; 6]], 1);
    assert_eq!(short[..4], long[..4]);
    assert_eq!((short[4], long[4]), (Q::new(8, 27), Q::new(-4, 27)));
}

#[test]
fn scattering_timing_error_margin_is_sharp() {
    // Tick four is the last sample; length five represents any later return.
    let model = |[p, q]: [usize; 2]| response::<5>([&[0; 6][..p], &[0; 6][..q]], 1);
    let gain = Q::new(4, 9);
    let classify = |measured: [Q; 5], error: Q| {
        let mut ds = [5; 2];
        let mut found = 0;
        for (t, &sample) in measured.iter().enumerate().skip(1) {
            // Already identified arms predict the background, including repeat echoes.
            let background = model(ds)[t];
            let mut matches = (0..=2 - found)
                .filter(|&n| (sample - background - int(n as i128) * gain).abs() <= error);
            let n = matches.next()?;
            if matches.next().is_some() {
                return None;
            }
            ds[found..found + n].fill(t);
            found += n;
        }
        Some(ds)
    };
    let raw_error = Q::new(11, 100); // just below 1/9 per raw tape
    let error = int(2) * raw_error;
    for ds in [[5, 5], [2, 5], [2, 2], [2, 4]] {
        let truth = model(ds);
        for sign in [-1, 1] {
            let noisy = std::array::from_fn(|t| {
                truth[t] + int(if t % 2 == 0 { sign } else { -sign }) * error
            });
            assert_eq!(classify(noisy, error), Some(ds));
        }
    }

    let (a, b) = (model([2, 4]), model([2, 6]));
    let midpoint = std::array::from_fn(|i| (a[i] + b[i]) / int(2));
    assert_eq!(midpoint[4], Q::new(2, 27));
    let radius = gain / int(2);
    for truth in [a, b] {
        assert!(
            truth
                .iter()
                .zip(midpoint)
                .all(|(&x, y)| (x - y).abs() <= radius)
        );
    }
    assert_eq!(classify(midpoint, radius), None);
}

#[test]
fn scattering_a_named_return_needs_its_own_baseline() {
    let fills: [&[i128]; 2] = [&[1, -2], &[1, 3, -1, 0, 2, 1]];
    let positive = response::<10>(fills, 1);
    for arms in [fills, [fills[1], fills[0]]] {
        let d = arms[0].len();
        let quiet: [&[i128]; 2] = [&[0; 6][..d], &[0; 6][..arms[1].len()]];
        assert_eq!(response::<10>(arms, 1), positive);
        let negative = response::<10>(arms, -1);
        assert_eq!(negative, response::<10>(quiet, -1));
        assert_eq!(negative[..d], positive[..d]);
        assert_eq!(negative[d] - positive[d], Q::new(-8, 9));
        let raw = tape::<1>(arms, -1, true)[0] - tape::<1>(arms, 1, true)[0];
        assert_eq!(raw, Q::new(-4, 3)); // initial A head, not the new impulse
    }
}

// Close the exterior with a third FIFO. One tick per basis fill gives the
// transpose of 3C, without using the feedback polynomial to build its entries.
fn sealed_law([p, q, h]: [usize; 3]) -> Vec<i128> {
    let d = p + q + h;
    let columns: Vec<Vec<i64>> = (0..d)
        .map(|j| {
            let mut fill = vec![0; d];
            fill[j] = 1;
            let mut port = OpenJunction::new([&fill[..p], &fill[p..p + q]]);
            let y = port.tick(fill[p + q], [1; 2]);
            port.arms
                .iter()
                .flatten()
                .copied()
                .chain(fill[p + q + 1..].iter().map(|v| port.scale * v))
                .chain([y])
                .map(|v| i64::try_from(v).unwrap())
                .collect()
        })
        .collect();
    characteristic(&columns)
        .unwrap()
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            let power = 3_i128.pow((d - i) as u32);
            let scaled = 3 * i128::from(c);
            assert_eq!(scaled % power, 0);
            scaled / power
        })
        .collect()
}

fn lengths(law: &[i128]) -> Vec<usize> {
    let d = law.len() - 1;
    let mut ds: Vec<_> = (1..d)
        .flat_map(|i| std::iter::repeat_n(i, (-law[i]).max(0) as usize))
        .collect();
    if ds.len() == 2 {
        assert_eq!(d % 2, 0);
        ds.push(d / 2);
        ds.sort_unstable();
    }
    ds
}

#[test]
fn scattering_sealed_spectrum_reads_lengths_not_labels() {
    for (ds, expected) in [
        ([1, 1, 3], &[-3, -2, 1, -1, 2, 3][..]),
        ([1, 2, 2], &[-3, -1, -2, 2, 1, 3]),
        ([1, 2, 3], &[-3, -1, -1, 0, 1, 1, 3]),
    ] {
        let law = sealed_law(ds);
        assert_eq!(law, expected);
        assert_eq!(lengths(&law), ds);
        assert_eq!(sealed_law([ds[2], ds[0], ds[1]]), law);
    }
}

#[test]
fn scattering_adjacent_sealed_rungs_have_only_the_predicted_common_modes() {
    for (p, q, expected) in [
        (1, 5, &[-1, 0, 1][..]),
        (2, 4, &[-1, 1]),
        (2, 6, &[-1, 1, -1, 1]),
    ] {
        let [a, b, c] = [1, 2, 3].map(|h| sealed_law([p, q, h]));
        let coeff = |v: &[i128], j| v.get(j).copied().unwrap_or(0);
        for (i, &v) in c.iter().enumerate() {
            let shifted = i.checked_sub(1).map_or(0, |j| coeff(&b, j) - coeff(&a, j));
            assert_eq!(v, coeff(&b, i) + shifted);
        }
        // Finite-field cross-check of the characteristic-zero gcd proved in the guide.
        assert_eq!(
            polynomial_gcd(&a, &b),
            expected
                .iter()
                .map(|&v: &i128| v.rem_euclid(P))
                .collect::<Vec<_>>()
        );
    }
}

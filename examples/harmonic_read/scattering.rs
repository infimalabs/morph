use morph::experimental::{cartan::determinant, rotating_port::RotatingPort};
use std::collections::VecDeque;

#[path = "echo.rs"]
mod echo;

// Bounded witness. At tick n every stored numerator has denominator 3^n.
struct OpenJunction {
    arms: [VecDeque<i128>; 2],
    scale: i128,
}

impl OpenJunction {
    fn new(arms: [&[i128]; 2]) -> Self {
        Self {
            arms: arms.map(|arm| arm.iter().copied().collect()),
            scale: 1,
        }
    }

    fn energy_numerator(&self) -> i128 {
        self.arms.iter().flatten().map(|v| v * v).sum()
    }

    // Return signs act on launched samples, before they enter the queues.
    // Old heads are read together; even a one-cell return takes another tick.
    fn tick(&mut self, input: i128, signs: [i128; 2]) -> i128 {
        let u = input * self.scale;
        let before = self.energy_numerator();
        let [a, b] = self.arms.each_mut().map(|arm| arm.pop_front().unwrap());
        let [y, c, d] = scatter_numerators([u, a, b]);
        for ((arm, sent), sign) in self.arms.iter_mut().zip([c, d]).zip(signs) {
            for v in arm.iter_mut() {
                *v *= 3;
            }
            arm.push_back(sign * sent);
        }
        self.scale *= 3;
        assert_eq!(self.energy_numerator() + y * y, 9 * (before + u * u));
        y
    }

    fn coast(&mut self) -> i128 {
        self.tick(0, [1; 2])
    }
}

// Equal admittances: all three outputs share one junction amplitude.
fn scatter_numerators(incoming: [i128; 3]) -> [i128; 3] {
    let common = 2 * incoming.iter().sum::<i128>();
    incoming.map(|a| common - 3 * a)
}

#[test]
fn scattering_ringing_is_hidden_but_a_late_return_leaks() {
    // Packets start in the launch cells. Index 1 of the three-cell queue
    // is the marked interior tap, one advance away from the launch cell.
    let mut dark = OpenJunction::new([&[0, 0, 1], &[0, 0, -1]]);
    let mut quiet = OpenJunction::new([&[0; 3], &[0; 3]]);
    let mut common = OpenJunction::new([&[0, 0, 1], &[0, 0, 1]]);
    let mut late = OpenJunction::new([&[0, 0, 1], &[0, 0, 0, -1]]);
    // Two identical downstream oscillators see only the full-rate line tape.
    // Store the signed state of v' = y - v using the same scale as the line.
    let (mut dark_receiver, mut quiet_receiver) = (2, 2);
    for t in 0..12 {
        let tap = if t % 3 == 1 { 1 - 2 * (t / 3 % 2) } else { 0 };
        assert_eq!(
            [dark.arms[0][1], dark.arms[1][1]],
            [tap * dark.scale, -tap * dark.scale]
        );
        assert_eq!(dark.energy_numerator(), 2 * dark.scale.pow(2));
        let dark_out = dark.coast();
        let quiet_out = quiet.coast();
        assert_eq!([dark_out, quiet_out], [0, 0]);
        dark_receiver = dark_out - 3 * dark_receiver;
        quiet_receiver = quiet_out - 3 * quiet_receiver;
        assert_eq!(dark_receiver, quiet_receiver);

        let (common_out, late_out) = (common.coast(), late.coast());
        if t < 2 {
            assert_eq!([common_out, late_out], [0, 0]);
        } else if t == 2 {
            assert_eq!(3 * common_out, 4 * common.scale);
            assert_eq!(3 * late_out, 2 * late.scale);
        }
    }
}

#[test]
fn scattering_dark_modes_need_both_arms() {
    let mut dark = OpenJunction::new([&[1], &[-1, 1, -1, 1, -1]]);
    for _ in 0..12 {
        assert_eq!(dark.coast(), 0);
        assert_eq!(dark.energy_numerator(), 6 * dark.scale.pow(2));
    }

    for parity in 0..2 {
        let mut a = [0; 2];
        let mut b = [0; 6];
        a[parity] = 1;
        for (i, j) in (parity..6).step_by(2).enumerate() {
            b[j] = if i % 2 == 0 { -1 } else { 1 };
        }
        let mut open = OpenJunction::new([&a, &b]);
        for _ in 0..12 {
            assert_eq!(open.coast(), 0);
            assert_eq!(open.energy_numerator(), 4 * open.scale.pow(2));
        }
    }
    // Six independent responses to basis fills of the long arm alone.
    let columns: Vec<Vec<i64>> = (0..6)
        .map(|col| {
            let b: [i128; 6] = std::array::from_fn(|i| i128::from(i == col));
            let mut open = OpenJunction::new([&[0; 2], &b]);
            (0..6)
                .map(|_| i64::try_from(open.coast()).unwrap())
                .collect()
        })
        .collect();
    assert_ne!(determinant(&columns).unwrap(), 0);
}

// Return four times the initial fill, A then B in due order. Walk each
// cycle twice: close x -> offset - x, then propagate 2x without division.
fn fourfold_fill<const D: usize>(
    p: usize,
    signs: &[[i128; 2]; D],
    y: [i128; D],
) -> Option<[i128; D]> {
    let q = D - p;
    let edge = |t: usize| {
        let w = 1 + i128::from(t >= p) + i128::from(t >= q);
        let sign = if t < q { signs[t][0] } else { signs[t - q][1] };
        ((t + p) % D, sign, w * y[t])
    };
    let (mut g, mut r) = (p, q);
    while r != 0 {
        (g, r) = (r, g % r);
    }
    let mut fill = [0; D];
    for start in 0..g {
        let (mut t, mut slope, mut x) = (start, 1, 0);
        loop {
            let (next, s, offset) = edge(t);
            x = s * (offset - x);
            slope *= -s;
            t = next;
            if t == start {
                break;
            }
        }
        if slope == 1 {
            return None;
        }
        loop {
            let (next, s, offset) = edge(t);
            if t < p {
                fill[t] = x + 2 * y[t];
            }
            if t < q {
                fill[p + t] = 2 * (offset + y[t]) - x;
            }
            x = s * (2 * offset - x);
            t = next;
            if t == start {
                break;
            }
        }
    }
    Some(fill)
}

fn launch_signs<const D: usize>(q: usize, mask: usize) -> [[i128; 2]; D] {
    let sign = |i: usize| 1 - 2 * ((mask >> i) & 1) as i128;
    std::array::from_fn(|t| [if t < q { sign(t) } else { 1 }, sign(q + t)])
}

#[test]
fn scattering_one_tape_reopens_both_arms() {
    // Bit order: the q A launches and p B launches that arrive before D.
    fn check<const D: usize>(p: usize, g: usize, mask: usize) {
        let q = D - p;
        let signs = launch_signs(q, mask);
        let free = (0..g)
            .filter(|&j| {
                let flips = (j..D).step_by(g).filter(|&i| mask >> i & 1 == 1).count();
                (D / g + flips).is_multiple_of(2)
            })
            .count();
        let mut responses = [[0; D]; D];
        for (i, tape) in responses.iter_mut().enumerate() {
            let mut fill = [0; D];
            fill[i] = 1;
            let mut port = OpenJunction::new([&fill[..p], &fill[p..]]);
            for (t, sample) in tape.iter_mut().enumerate() {
                *sample = port.tick(0, signs[t]) * 3_i128.pow((D - t - 1) as u32);
            }
            let expected = (free == 0).then(|| fill.map(|v| 4 * port.scale * v));
            assert_eq!(fourfold_fill(p, &signs, *tape), expected);
        }
        assert_eq!(crate::exact::rank(&mut responses), D - free);
        if free == 0 {
            let mut sums = [0; D];
            let mut squares = 0;
            for t in 0..D {
                let mut pulse = [0; D];
                pulse[t] = 1;
                let column = fourfold_fill(p, &signs, pulse).unwrap();
                for (sum, v) in sums.iter_mut().zip(column) {
                    *sum += v.abs();
                    squares += v * v;
                }
            }
            assert_eq!(sums, [2 * (D / g + 1) as i128; D]);
            if (p, q) == (2, 4) {
                assert_eq!(squares, 140);
            }
        }
    }
    for mask in 0..64 {
        check::<6>(1, 1, mask);
        check::<6>(2, 2, mask);
        check::<6>(3, 3, mask);
        check::<6>(4, 2, mask);
    }
    for mask in [0, 3, 7, 7 << 9] {
        check::<12>(3, 3, mask);
    }
}

#[test]
fn scattering_repair_one_erased_reading() {
    // One phase. An isolated pulse in the first n outputs is the
    // ambiguity left by erasing its arrival. Can the next reads see it?
    fn check<const N: usize>(p: usize) {
        let q = N - p;
        for mask in 0..1_usize << N {
            let signs = launch_signs::<N>(q, mask);
            if fourfold_fill(p, &signs, [0; N]).is_none() {
                continue;
            }
            for cross in [1, -1] {
                let mut launch = signs;
                let mut extra = [1; 2];
                for (j, parity) in [cross, -1].into_iter().enumerate() {
                    let a = parity * launch[j][0] * launch[j][1];
                    launch.get_mut(q + j).unwrap_or(&mut extra)[0] = a;
                }
                let mut covered = 0;
                for t in 0..N {
                    let mut pulse = [0; N];
                    pulse[t] = 1;
                    let fill = fourfold_fill(p, &signs, pulse).unwrap();
                    let mut port = OpenJunction::new([&fill[..p], &fill[p..]]);
                    for j in 0..N {
                        assert_eq!(port.tick(0, launch[j]), 4 * pulse[j] * port.scale);
                    }
                    let seen = port.tick(0, extra) != 0;
                    covered += usize::from(seen);
                    if cross == -1 {
                        assert_eq!(seen, t != 0);
                        assert!(seen || port.coast() != 0);
                    }
                }
                assert_eq!(covered == N, cross == 1 && N == 3);
            }
        }
    }
    check::<2>(1);
    check::<3>(1);
    check::<4>(3);
    check::<5>(2);
    check::<7>(3);
}

#[test]
fn scattering_read_once_or_drain_forever() {
    // The first switch makes a symmetric fill dark, but the two reads
    // still identify it. With a switch every other tick both modes drain.
    let mut once = OpenJunction::new([&[1], &[1]]);
    let tape = [3 * once.tick(0, [-1, 1]), once.coast()];
    assert_eq!(fourfold_fill(1, &[[-1, 1], [1, 1]], tape), Some([36; 2]));
    for _ in 0..8 {
        assert_eq!(once.coast(), 0);
        assert_eq!(9 * once.energy_numerator(), 2 * once.scale.pow(2));
    }
    for b in [-1, 1] {
        let mut sliding = OpenJunction::new([&[1], &[b]]);
        sliding.coast();
        let before = sliding.energy_numerator();
        for n in 1..=4 {
            sliding.tick(0, [-1, 1]);
            sliding.coast();
            assert_eq!(sliding.energy_numerator(), before * 9_i128.pow(n));
        }
    }
}

#[test]
fn scattering_wrapped_tape_has_permanent_aliases() {
    // Modulo eight the denominators 3^n are units. Count all quiet fills
    // before and after more sign changes, using the ordinary signed FIFO.
    let mut quiet = 0;
    for word in 0..8_usize.pow(4) {
        let fill: [i128; 4] = std::array::from_fn(|i| ((word >> (3 * i)) & 7) as i128);
        let mut port = OpenJunction::new([&fill[..2], &fill[2..]]);
        let hidden = (0..4).all(|_| port.tick(0, [-1, 1]) % 8 == 0);
        assert_eq!(
            hidden,
            (0..2).all(|i| fill[i] % 2 == 0 && (fill[i] + fill[i + 2]) % 4 == 0)
        );
        if hidden {
            quiet += 1;
            for signs in [[1, -1], [-1, -1], [1, 1], [-1, 1]] {
                assert_eq!(port.tick(0, signs) % 8, 0);
            }
        }
    }
    assert_eq!(quiet, 1 << (4 + 2));
}

#[test]
fn scattering_transfer_matches_exact_fifo_echoes() {
    for (p, q) in [(1, 5), (2, 4), (2, 6), (1, 1), (3, 3)] {
        let mut open = OpenJunction::new([&[0; 6][..p], &[0; 6][..q]]);
        let mut tape = [0; 20];
        for t in 0..tape.len() {
            tape[t] = open.tick(i128::from(t == 0), [1; 2]);
            let delayed = |k| {
                t.checked_sub(k)
                    .map_or(0, |i| tape[i] * 3_i128.pow(k as u32))
            };
            let product = 3 * tape[t] + delayed(p) + delayed(q) - delayed(p + q);
            let numerator = -i128::from(t == 0)
                + i128::from(t == p)
                + i128::from(t == q)
                + 3 * i128::from(t == p + q);
            assert_eq!(product, numerator * open.scale);
        }
    }
}

#[test]
fn scattering_timed_switch_loads_and_releases_dark_energy() {
    let mut switched = OpenJunction::new([&[0], &[0]]);
    assert_eq!(switched.tick(1, [1, -1]), -1); // reflected -1/3 while loading
    for _ in 0..12 {
        assert_eq!(switched.coast(), 0);
        assert_eq!(9 * switched.energy_numerator(), 8 * switched.scale.pow(2));
    }
    assert_eq!(switched.tick(0, [-1, 1]), 0); // one trip before the exterior sees the change
    let output = switched.coast();
    assert_eq!(9 * output, 8 * switched.scale);
    assert_eq!(81 * switched.energy_numerator(), 8 * switched.scale.pow(2));

    let mut unchanged = OpenJunction::new([&[0], &[0]]);
    for u in [1, 0, -2, 3, 0, 0] {
        unchanged.tick(u, [1; 2]);
        assert_eq!(unchanged.arms[0], unchanged.arms[1]);
    }
}

#[test]
fn scattering_equal_unit_arms_match_one_bright_memory() {
    let port = RotatingPort::new(1.0 / 3.0, 1.0).unwrap();
    for [a, b] in [[0, 0], [1, -1], [2, -1]] {
        let mut open = OpenJunction::new([&[a], &[b]]);
        let mut memory = [(a + b) as f64 * std::f64::consts::FRAC_1_SQRT_2, 0.0];
        for u in [1, 0, -2, 1, 3, 0, 0, -1] {
            let y = open.tick(u, [1; 2]) as f64 / open.scale as f64;
            let (opposite, next) = port.exchange(u as f64, memory);
            memory = next;
            assert!((y + opposite).abs() < 1e-14);
        }
    }
}

#[test]
fn scattering_weak_tilt_opens_the_dark_mode() {
    let r = 1.0_f64 / 3.0;
    for theta in [0.0_f64, 0.1, 0.05, 0.025] {
        let c = theta.cos();
        let port = RotatingPort::new(r, c).unwrap();
        let coast = |[bright, dark]: [f64; 2]| {
            let (opposite, next) = port.exchange(0.0, [bright, -dark]);
            (-opposite, next)
        };
        let (bright_out, _) = coast([1.0, 0.0]);
        assert!((bright_out - (1.0 - r * r).sqrt()).abs() < 1e-14);
        let (dark_out, next) = coast([0.0, 1.0]);
        assert_eq!(dark_out, 0.0); // the aperture reads before the tilt
        if theta == 0.0 {
            assert_eq!(next, [0.0, -1.0]);
            continue;
        }

        let h = (1.0 - r) * c / 2.0;
        let lambda = -h - (h * h + r).sqrt();
        let a = theta.sin() / (lambda - r * c);
        let norm = a.hypot(1.0);
        let mode = [a / norm, 1.0 / norm];
        let (out, next) = coast(mode);
        for (v, w) in next.into_iter().zip(mode) {
            assert!((v - lambda * w).abs() < 1e-14);
        }
        let loss = out * out;
        assert!((loss + lambda * lambda - 1.0).abs() < 1e-14);
        let lifetime = -1.0 / (-loss).ln_1p();
        let theta2 = theta * theta;
        assert!((loss / theta2 - 0.5).abs() < theta2);
        assert!((out.abs() / theta - std::f64::consts::FRAC_1_SQRT_2).abs() < theta2);
        assert!((lifetime * theta2 - 2.0).abs() < theta2);
    }
}

fn three_dark_phases(s: [i128; 3]) -> [i128; 9] {
    let negative = s.map(|v| -v);
    std::array::from_fn(|j| {
        if j / 3 == 1 {
            s[j % 3]
        } else {
            negative[j % 3]
        }
    })
}

#[test]
fn scattering_three_timed_switches_read_three_dark_phases() {
    let phases = [2, -1, 3];
    let mut b = three_dark_phases(phases);
    for mixed in [false, true] {
        if mixed {
            b[0] += 3;
        }
        let mut control = OpenJunction::new([&phases, &b]);
        let mut switched = OpenJunction::new([&phases, &b]);
        let mut unmodified_launches = [(0, 1); 3];
        for t in 0..6 {
            if t < 3 {
                let a = control.arms[0][0];
                let b = control.arms[1][0];
                unmodified_launches[t] = (2 * (a + b) - 3 * a, 3 * control.scale);
            }
            let baseline = control.coast();
            let sampled = switched.tick(0, [if t < 3 { -1 } else { 1 }, 1]);
            if !mixed {
                assert_eq!(baseline, 0);
            }
            let difference = sampled - baseline;
            if t < 3 {
                assert_eq!(difference, 0);
            } else {
                let (launch, scale) = unmodified_launches[t - 3];
                assert_eq!(-3 * difference * scale, 4 * launch * switched.scale);
                let expected = if mixed && t == 3 { 0 } else { phases[t - 3] };
                assert_eq!(3 * difference, 4 * expected * switched.scale);
            }
        }
    }
}

#[test]
fn scattering_two_switches_miss_the_third_dark_phase() {
    let a = [0, 0, 1];
    let b = three_dark_phases(a);
    let mut control = OpenJunction::new([&a, &b]);
    let mut missed = OpenJunction::new([&a, &b]);
    for _ in 0..2 {
        assert_eq!(control.coast(), 0);
        assert_eq!(missed.tick(0, [-1, 1]), 0);
    }
    // The two switched launches sent zero, so all future states agree with
    // the unswitched dark trajectory, not just these first two reads.
    assert_eq!(missed.arms, control.arms);
    for _ in 0..6 {
        assert_eq!(missed.coast(), 0);
        assert_eq!(missed.energy_numerator(), 4 * missed.scale.pow(2));
    }
}

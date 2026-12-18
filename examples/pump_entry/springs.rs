//! Equal masses on the unit-edge plastic star; displacements in millimetres.
use std::f64::consts::PI;

// m = 1 kg, edge stiffness = 1 N/m, ground stiffness = (4 - degree) N/m.
const BASE: f64 = 4.0;

// With a free graph tip (no neighbor beyond it), D_{n-1}/D_n is the
// nearest site's displacement for unit hub motion on an arm of n masses.
fn first(mu: f64, length: usize) -> f64 {
    (0..length).fold(0.0, |h, _| (mu - h).recip())
}

// A hub sector adds hub_gain times its own coordinate to the load.
fn upper_mode(long: usize, hub_gain: f64) -> Option<f64> {
    let band_edge = 1.0 / (long + 1) as f64 - 1.0 / 6.0;
    if hub_gain < band_edge {
        return None;
    }
    if hub_gain == band_edge {
        return Some(2.0);
    }
    let hi = 3.0 + hub_gain.max(0.0);
    Some(bisect(2.0, hi, |mu| {
        first(mu, 1) + first(mu, 2) + first(mu, long) + hub_gain > mu
    }))
}

// The last point of [lo, hi] where `below` still holds, to machine precision.
fn bisect(mut lo: f64, mut hi: f64, below: impl Fn(f64) -> bool) -> f64 {
    loop {
        let mid = lo.midpoint(hi);
        if mid == lo || mid == hi {
            return mid;
        }
        if below(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
}

fn arm(mu: f64, length: usize) -> impl Iterator<Item = f64> {
    std::iter::successors(Some((1.0, first(mu, length))), move |&(a, b)| {
        Some((b, mu * b - a))
    })
    .take(length)
    .map(|(_, x)| x)
}

#[cfg(test)]
fn displacement(mu: f64, length: usize, depth: usize) -> f64 {
    arm(mu, length).nth(depth - 1).unwrap()
}

pub(super) fn print() {
    let omega = |mu: f64| (BASE - mu).sqrt();
    println!(
        "Spring model: m=1 kg, edge=1 N/m, ground=(4-degree) N/m. Frequencies in rad/s; hub amplitude=1 mm."
    );
    println!("Infinite lead band [{:.6}, {:.6}]", omega(2.0), omega(-2.0));
    for long in [5, 32] {
        let rank = long + 4;
        let mu = upper_mode(long, 0.0).unwrap();
        let path = 2.0 * (PI / (rank + 1) as f64).cos();
        println!(
            "rank {rank}: same-mass plain path [{:.6}, {:.6}]",
            omega(path),
            omega(-path)
        );
        let sum_squares = 1.0
            + [1, 2, long]
                .into_iter()
                .flat_map(|l| arm(mu, l))
                .map(|x| x * x)
                .sum::<f64>();
        let fourth = arm(mu, long).nth(3).unwrap();
        for value in [mu, -mu] {
            let gap = if value > 0.0 {
                omega(2.0) - omega(value)
            } else {
                omega(value) - omega(-2.0)
            };
            println!(
                "  omega={:.6}; gap outside band={gap:.6}; tail[1]={:.6}, tail[4]={fourth:.6} mm; conserved energy={:.6} uJ",
                omega(value),
                first(value, long),
                0.5 * (BASE - value) * sum_squares
            );
        }
    }
}

#[cfg(test)]
#[path = "springs_snapshot.rs"]
mod snapshot;

#[cfg(test)]
fn joined_neighbors(p: usize, length: usize) -> [u64; 64] {
    let mut neighbors = [0_u64; 64];
    let mut join = |i: usize, j: usize| {
        neighbors[i] |= 1 << j;
        neighbors[j] |= 1 << i;
    };
    for i in 0..length {
        join(i, i + 1);
    }
    let left = length + 1;
    for (hub, tip) in [(0, left), (length, left + p)] {
        join(hub, tip);
        join(hub, tip + 1);
        for i in 2..p {
            join(tip + i - 1, tip + i);
        }
    }
    neighbors
}

#[cfg(test)]
mod tests {
    use super::*;
    use morph::experimental::rank::Residues;

    // Checks the finite adjacency equations on the three arms, the lead cut after
    // `long` sites, and returns their summed pull on a hub of amplitude `hub`.
    fn arm_load(mu: f64, hub: f64, long: usize) -> f64 {
        let mut load = 0.0;
        for len in [1, 2, long] {
            let from_tip = std::iter::successors(Some((0.0, 1.0)), |&(a, b)| Some((b, mu * b - a)))
                .map(|(a, _)| a);
            let scale = hub / from_tip.clone().nth(len + 1).unwrap();
            let mut left = 0.0;
            let mut site = scale;
            for right in from_tip.skip(2).take(len).map(|v| v * scale) {
                assert!((left + right - mu * site).abs() < 1e-12);
                (left, site) = (site, right);
            }
            load += left;
        }
        load
    }

    #[test]
    fn matched_spring_partners_hide_their_difference_at_every_phase() {
        use crate::exact::{Q, int};

        let center_mass = int(3);
        let amplitude = int(2);
        let opposed = [amplitude, int(0), int(0) - amplitude];
        for (k, ground, side_mass) in [(1, 2, 1), (3, 1, 2), (2, 5, 3)] {
            let (k, ground, side_mass) = (int(k), int(ground), int(side_mass));
            // Sum the actual edge and ground forces on each of the three masses.
            let accel = |[l, c, r]: [Q; 3], defect: Q| {
                [
                    (k * (c - l) - ground * l) / side_mass,
                    (k * (l - c) + k * (r - c) - int(4) * c) / center_mass,
                    (k * (c - r) - (ground + defect) * r) / side_mass,
                ]
            };
            let matched = |x| accel(x, int(0));
            let omega2 = (ground + k) / side_mass;
            assert_eq!(matched(opposed), opposed.map(|a| int(0) - omega2 * a));

            let mut left = [int(3), int(0), int(1)];
            let mut right = [int(1), int(0), int(3)];
            // A labeled branch sensor with ±1/2 displacement error separates
            // these starts immediately; even the moving center cannot.
            assert!(left[0] - right[0] > int(2) * Q::new(1, 2));
            assert_ne!(matched(left)[1], int(0));
            for _ in 0..6 {
                let [l, c, r] = left;
                assert_eq!(right, [r, c, l]);
                left = matched(left);
                right = matched(right);
            }
            for defect in [Q::new(-1, 100), Q::new(1, 100)] {
                let second = accel(opposed, defect);
                let fourth = accel(second, defect);
                assert_eq!([opposed[1], second[1]], [int(0); 2]);
                assert_eq!(
                    fourth[1],
                    k * defect * amplitude / (side_mass * center_mass)
                );
            }
        }
    }

    #[test]
    fn joined_spring_beat_waits_longer_across_two_more_edges() {
        // Shoot from the left hub through the entire bridge, without the
        // infinite-lead profile. A hub value of six clears both arm fractions at μ=2.
        let end = |mu: f64, length| {
            let mut left = 6.0;
            let mut site = left * mu - left * first(mu, 1) - left * first(mu, 2);
            for _ in 1..length {
                (left, site) = (site, mu * site - left);
            }
            site
        };
        // The odd target is −6: short of it, exactly there, then beyond it.
        assert_eq!([11, 12, 13].map(|l| end(2.0, l)), [-5.0, -6.0, -7.0]);

        let wait = |length| {
            let [even, odd] = [6.0, -6.0].map(|target| {
                let mu = bisect(2.0, 3.0, |m| end(m, length) < target);
                assert!((end(mu, length) - target).abs() < 1e-8);
                mu
            });
            assert!(even > odd && odd > 2.0);
            // The hub is still at zero, but its bridge and both short arms
            // already pull on it. A displacement confined to the left hub cannot.
            let bridge = (end(even, length - 1) + end(odd, length - 1)) / 12.0;
            let arms = |mu: f64| mu.recip() + mu / (mu * mu - 1.0);
            let acceleration = bridge + (arms(even) - arms(odd)) / 2.0;
            assert!((acceleration - (even - odd) / 2.0).abs() < 1e-8);
            assert!(acceleration > 0.0);

            let [low, high] = [even, odd].map(|mu| (BASE - mu).sqrt());
            let time = PI / (high - low);
            // Recombine the two phases, not their energies or just displacements.
            let (s, c) = (low * time).sin_cos();
            let (t, d) = (high * time).sin_cos();
            assert!((s + t).hypot(c + d) < 1e-8);
            assert!(((s - t).hypot(c - d) - 2.0).abs() < 1e-8);

            // Add an identical transverse coordinate. Measure the signed
            // sweep from position and velocity at each hub, with odd gain 1.
            let sweep = |a: f64, at: f64| {
                let (s, c) = (low * at).sin_cos();
                let (t, d) = (high * at).sin_cos();
                [1.0, -1.0].map(|sign| {
                    let (x, y) = (a * c + sign * d, a * s + sign * t);
                    let vx = -low * a * s - sign * high * t;
                    let vy = low * a * c + sign * high * d;
                    x * vy - y * vx
                })
            };
            let ratio = high / low;
            assert_eq!(sweep(1.0, 0.0)[1], 0.0);
            assert!(sweep(ratio, 0.0)[1].abs() < 1e-15);
            let a = ratio.sqrt();
            let [peak, back] = sweep(a, 0.0);
            assert!(back < 0.0 && peak > 0.0);
            let contrast = ((PI / time) / (low.sqrt() + high.sqrt()).powi(2)).powi(2);
            assert!((-back / peak / contrast - 1.0).abs() < 1e-7);
            let half = ((high - low) / (high + low)).asin() / (high - low);
            assert!(sweep(a, 0.99 * half)[1] < 0.0 && sweep(a, 1.01 * half)[1] > 0.0);
            let [left, right] = sweep(a, time);
            assert!((left - back).abs() < 1e-13 && (right - peak).abs() < 1e-13);
            let [left, right] = sweep(a, time / 3.0);
            assert!((left + right - peak - back).abs() < 1e-13);
            time
        };
        let rho = morph::ring::Plastic::RHO;
        for length in [13, 14] {
            assert!(wait(length + 2) > wait(length));
        }
        for length in [76, 77] {
            assert!((wait(length + 2) / wait(length) - rho).abs() < 1e-5);
        }
    }

    // Rank the actual walks, without diagonalizing. Each pivot mod 2 certifies
    // a real pivot count lower bound; the dark path sines give the upper bound.
    // Even and odd time derivatives see the same rows on position and velocity.
    #[test]
    fn joined_spring_hidden_motion_needs_an_independent_arm_read() {
        for (p, length, hidden) in [
            (3, 11, 0),
            (3, 12, 3),
            (3, 13, 0),
            (3, 14, 1),
            (3, 15, 2),
            (5, 10, 5),
            (7, 14, 7),
            (9, 6, 3),
            (9, 18, 9),
        ] {
            let n = length + 1 + 2 * p;
            let neighbors = joined_neighbors(p, length);
            let bit = |i: usize| 1_u64 << i;
            let left = length + 1;

            let mut basis = [0_u64; 64];
            let mut extend = |mut row: u64, steps| {
                for _ in 0..steps {
                    let mut reduced = row;
                    while reduced != 0 {
                        let pivot = &mut basis[reduced.trailing_zeros() as usize];
                        if *pivot == 0 {
                            *pivot = reduced;
                            break;
                        }
                        reduced ^= *pivot;
                    }
                    let mut next = 0;
                    while row != 0 {
                        next ^= neighbors[row.trailing_zeros() as usize];
                        row &= row - 1;
                    }
                    row = next;
                }
                basis.iter().filter(|&&r| r != 0).count()
            };
            assert_eq!(extend(bit(0), n - hidden), n - hidden);
            assert_eq!(extend(bit(length), n), n - hidden);
            assert_eq!(extend(bit(left) | bit(left + 1), hidden), n);
        }
    }

    #[test]
    fn joined_spring_product_has_one_common_hand_sample_interval() {
        use super::super::octonion::unit_product;

        // Half the bridge, reflected with opposite sign at its zero midpoint.
        // The triple lists the one-site arm and both sites on the two-site arm.
        for (mu, hub, [a, b, c], first) in [
            (2, 6, [3, 4, 2], 5),
            (1, 0, [0, -1, -1], 1),
            (0, 0, [-1, 0, 0], 1),
            (-1, 0, [0, -1, 1], 1),
        ] {
            assert_eq!(
                [mu * hub, mu * a, mu * b, mu * c],
                [a + b + first, hub, hub + c, b]
            );
            let (mut prev, mut x) = (hub, first);
            for _ in 1..6 {
                (prev, x) = (x, mu * x - prev);
            }
            assert_eq!(x, 0);
        }

        // Right multiplication by D = e3 acts as -i in each vector slot.
        // Compare the two orders on the real Wilson table, not a determinant.
        let defect = |angles: [f64; 3]| {
            let mut images = std::array::from_fn::<_, 8, _>(|i| [(i, 1.0), (0, 0.0)]);
            for (h, angle) in [1, 2, 4].into_iter().zip(angles) {
                let (hd, sign) = unit_product(h, 3);
                let (s, c) = angle.sin_cos();
                images[h] = [(h, c), (hd, sign as f64 * s)];
                images[hd] = [(hd, c), (h, -sign as f64 * s)];
            }
            let mut worst = 0.0_f64;
            for (i, left) in images.iter().enumerate() {
                for (j, right) in images.iter().enumerate() {
                    let mut error = [0.0; 8];
                    for &(a, x) in left {
                        for &(b, y) in right {
                            let (k, sign) = unit_product(a, b);
                            error[k] += sign as f64 * x * y;
                        }
                    }
                    let (k, sign) = unit_product(i, j);
                    for (a, x) in images[k] {
                        error[a] -= sign as f64 * x;
                    }
                    worst = worst.max(error.iter().map(|x| x * x).sum());
                }
            }
            worst
        };
        let omega = [BASE + 1.0, BASE, BASE - 1.0].map(f64::sqrt);
        let total = omega.iter().sum::<f64>();
        let period = 2.0 * PI / total;
        assert!(period * (BASE + 3.0).sqrt() < PI);
        assert!(2.0 * period * omega[0] > PI);
        let angles = omega.map(|w| period * w);
        assert!(defect(angles) < 1e-26);
        assert!(defect(angles.map(|x| -x)) < 1e-26);
        assert!((defect(angles.map(|x| x / 2.0)) - 4.0).abs() < 1e-12);
        for j in 0..3 {
            let mut mixed = angles;
            mixed[j] = -mixed[j];
            assert!(defect(mixed) > 1.0);
            let next = 2.0 * PI / (total - 2.0 * omega[j]);
            assert!(next * omega[0] > PI);
        }
    }

    #[test]
    fn spring_star_traps_two_modes_without_gaining_energy() {
        let rho = super::super::rest(1.0);
        let t = rho.sqrt().recip();
        for long in [5, 32] {
            let mu = upper_mode(long, 0.0).unwrap();
            if long == 5 {
                assert!((mu - 2.0).abs() < 1e-14);
            } else {
                assert!(mu > 2.0 && (mu - (t + t.recip())).abs() < 0.0001);
                assert!((displacement(mu, long, 4) - t.powi(4)).abs() < 0.001);
            }
            for value in [mu, -mu] {
                let mut squared = 1.0;
                let mut spring_energy = 0.5 * (BASE - 3.0); // grounded hub at 1 mm
                let mut hub_load = 0.0;
                for l in [1, 2, long] {
                    let mut previous = 1.0;
                    for j in 1..=l {
                        let x = displacement(value, l, j);
                        let next = if j == l {
                            0.0
                        } else {
                            displacement(value, l, j + 1)
                        };
                        assert!((value * x - previous - next).abs() < 1e-13);
                        let degree = if j == l { 1.0 } else { 2.0 };
                        spring_energy += 0.5 * ((x - previous).powi(2) + (BASE - degree) * x * x);
                        squared += x * x;
                        if j == 1 {
                            hub_load += x;
                        }
                        assert_eq!(x.is_sign_negative(), value < 0.0 && j % 2 == 1);
                        previous = x;
                    }
                }
                assert!((hub_load - value).abs() < 1e-13);
                // Release from rest: all spring energy becomes kinetic a quarter period later.
                let kinetic = 0.5 * (BASE - value) * squared;
                assert!(kinetic > 0.0 && (kinetic - spring_energy).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn coupled_plastic_hubs_lose_the_upper_doublet_at_the_band() {
        for long in [5, 11, 32] {
            let edge_load = 2.0 - first(2.0, 1) - first(2.0, 2) - first(2.0, long);
            assert!((edge_load - (1.0 / (long + 1) as f64 - 1.0 / 6.0)).abs() < 1e-14);
            for g in [1.0 / 12.0, 1.0 / 6.0, 0.25] {
                let common = upper_mode(long, 2.0 * g).unwrap();
                assert!(common > 2.0);
                let doublet = upper_mode(long, -g);
                match (long, g == 1.0 / 12.0) {
                    (11, true) => assert_eq!(doublet, Some(2.0)),
                    (32, true) => assert!(doublet.is_some_and(|mu| 2.0 < mu && mu < common)),
                    _ => assert_eq!(doublet, None),
                }
                println!("tail={long}, g={g:.6}: common={common:.9}, doublet={doublet:?}");
                for (mu, hubs) in [(common, [1.0, 1.0, 1.0])].into_iter().chain(
                    doublet
                        .into_iter()
                        .flat_map(|mu| [(mu, [1.0, -1.0, 0.0]), (mu, [0.0, 1.0, -1.0])]),
                ) {
                    let average = hubs.iter().sum::<f64>() / 3.0;
                    for (i, hub) in hubs.into_iter().enumerate() {
                        let load =
                            g * (hubs[(i + 1) % 3] + hubs[(i + 2) % 3]) + arm_load(mu, hub, long);
                        assert!((load - mu * hub).abs() < 1e-12);
                    }
                    if mu == common {
                        assert_eq!(average, 1.0);
                    } else {
                        assert_eq!(average, 0.0);
                        assert_eq!(hubs[0] - hubs[2], 1.0);
                        assert_ne!(hubs[1] - hubs[2], 0.0);
                    }
                }
            }
        }
    }

    #[test]
    fn coupled_plastic_hubs_keep_the_pitch_but_reverse_the_current() {
        // Two real solutions form the real and imaginary parts of one wave.
        // Changing one link leaves a residual in each; the next link repairs both.
        assert_eq!(upper_mode(4, 0.0), None);
        for rank in [9, 13, 20, 32] {
            let long = rank - 4;
            let mu = upper_mode(long, 0.0).unwrap();
            assert_eq!(mu > 2.0, rank > 9);
            for scale in [1, 6] {
                let links = [scale, scale, 1, 1];
                let x = [1, 0, -1, 0];
                for sign in [-1, 1] {
                    let y = [0, sign, 0, -scale * sign];
                    for j in 0..4 {
                        let next = (j + 1) % 4;
                        let prev = (j + 3) % 4;
                        for a in [x, y] {
                            let pull = links[prev] * a[prev] + links[j] * a[next];
                            let hub = f64::from(a[j]);
                            let load = f64::from(pull) + arm_load(mu, hub, long);
                            assert!((load - mu * hub).abs() < 1e-12);
                        }
                        let current = -2 * links[j] * (x[j] * y[next] - y[j] * x[next]);
                        assert_eq!(current, -2 * scale * sign);
                    }
                }
            }
        }

        // Solve at hubs 2 and 3 (unit outgoing links), then test closure
        // at 0 and 1. With only link 0 changed the residuals are
        // (5 a1, 5 a0), so over the reals both amplitudes must vanish.
        for (g, h, expected) in [(6, 1, 25), (6, 6, 625)] {
            let mut count = 0;
            let mut axes = [false; 2];
            for a2 in 0..25 {
                for a1 in 0..25 {
                    let a3 = -h * a1;
                    let a0 = -a2;
                    let residual = [a3 + g * a1, g * a0 + h * a2];
                    if g != h {
                        assert_eq!(residual, [5 * a1, 5 * a0]);
                    }
                    if residual.map(|r| r % 25) == [0, 0] {
                        count += 1;
                        let step = if g == h { 1 } else { 5 };
                        axes[0] |= (a0, a1) == (-step, 0);
                        axes[1] |= (a0, a1) == (0, step);
                        if g != h {
                            assert_eq!((a0 % 5, a1 % 5), (0, 0));
                        }
                    }
                }
            }
            assert_eq!(count, expected);
            assert_eq!(axes, [true; 2]);
        }
    }

    #[test]
    fn coupled_plastic_hubs_read_direction_from_two_snapshots_or_decline() {
        let (low, high) = (1.0, 3.0);
        let delay = PI / (low + high);
        let floor = (low * delay).sin();
        for omega in [low, 2.0, high] {
            for phase in [0.0, 0.7, PI] {
                for hand in [-1.0, 1.0] {
                    // Adjacent taps of the two conjugate square modes.
                    let read = |dt: f64| {
                        let (s, c) = (phase + omega * dt).sin_cos();
                        [c, hand * s]
                    };
                    let [a, b] = read(0.0);
                    let [c, d] = read(delay);
                    let area = a * d - b * c;
                    assert!((area - hand * (omega * delay).sin()).abs() < 1e-14);
                    assert!(area.abs() >= floor - 1e-14);
                    for k in 1..=4 {
                        let [e, f] = read(f64::from(k) * PI / omega);
                        let sign = if k % 2 == 0 { 1.0 } else { -1.0 };
                        assert!((a * sign - e).abs() + (b * sign - f).abs() < 1e-14);
                    }
                }
            }
        }

        // The area is affine in each entry separately. Independent unit
        // errors attain both extrema among the 16 corners of the box.
        for mut code in 0..5_i32.pow(4) {
            let [a, b, c, d] = std::array::from_fn(|_| {
                let x = code % 5 - 2;
                code /= 5;
                x
            });
            let area = a * d - b * c;
            let margin = ((a + c).abs() + (b + d).abs()).max((a - c).abs() + (b - d).abs());
            let certain = (0..16).all(|mask| {
                let shift = |i: i32| 2 * ((mask >> i) & 1) - 1;
                let corner = (a + shift(0)) * (d + shift(3)) - (b + shift(1)) * (c + shift(2));
                corner * area > 0
            });
            assert_eq!(area.abs() > margin, certain, "{a} {b} {c} {d}");
        }
    }

    #[test]
    fn coupled_plastic_hubs_buy_one_reading_to_fit_and_one_to_check() {
        let fit = |p: [f64; 2], v: [f64; 2], read: &dyn Fn(usize) -> f64| {
            let j = usize::from(v[1].abs() > v[0].abs());
            if v[j] == 0.0 {
                return (None, p.map(|x| -x));
            }
            let s = (read(j) + p[j]) / v[j];
            (Some(s), [s * v[0] - p[0], s * v[1] - p[1]])
        };
        let p = [1.0, 0.0];
        let v = [2.0, 3.0];
        for (cos, sin, current) in [(0.0, 1.0, -6.0), (0.6, 0.8, -7.5)] {
            // Generate the third snapshot by rotating both amplitudes twice.
            let at = |j: usize, c: f64, t: f64| p[j] * c + (v[j] - p[j] * cos) * t / sin;
            let third = |j| at(j, cos * cos - sin * sin, 2.0 * cos * sin);
            let (s, predicted) = fit(p, v, &|j| {
                assert_eq!(j, 1);
                third(j)
            });
            assert!((predicted[0] - third(0)).abs() < 1e-14);
            let area = p[0] * v[1] - p[1] * v[0];
            let inferred = -2.0 * area / (1.0 - s.unwrap().powi(2) / 4.0).sqrt();
            assert!((inferred - current).abs() < 1e-14);
        }
        // A tie attains the error bound, even with zero area.
        let line = [1.0, -1.0];
        assert_eq!(fit(line, line, &|_| 0.25).1, [0.25, -0.25]);
        assert_eq!(fit(p, [0.0; 2], &|_| unreachable!()), (None, [-1.0, 0.0]));

        let det = |[a, b]: [i32; 2], [c, d]: [i32; 2]| a * d - b * c;
        let (mut prev, mut now) = ([1, 0], [2, 3]);
        for s in [2, 3, 2] {
            let next = [s * now[0] - prev[0], s * now[1] - prev[1]];
            assert_eq!(det(now, next), 3);
            (prev, now) = (now, next);
        }
        let split = [2 * 2 - 1, 3 * 3];
        assert_eq!(fit(p, v, &|j| f64::from(split[j])).1, [5.0, 9.0]);
        assert_ne!(det([2, 3], split), 3);

        let pair = |s: i32| [(2 * s - 1).rem_euclid(6), 3 * s % 6];
        assert_eq!(pair(5), split.map(|x| x % 6));
        let sum = |[a, b]: [i32; 2]| (a + b) % 6;
        let all = Residues::all(6).unwrap();
        let left = all.observe(2, i64::from(split[0]) + 1).unwrap();
        assert!(left.values().eq([2, 5]));
        assert!(left.affine(3, 0).values().eq([0, 3]));
        assert_eq!(
            left.observe(3, i64::from(split[1])).unwrap().unique(),
            Some(5)
        );
        for s in 0..6 {
            let mixed = all.observe(5, i64::from(sum(pair(s))) + 1).unwrap();
            assert_eq!(mixed.affine(2, -1).unique(), Some(i64::from(pair(s)[0])));
            assert_eq!(mixed.affine(3, 0).unique(), Some(i64::from(pair(s)[1])));
            for t in 0..6 {
                assert_eq!(pair(s)[0] == pair(t)[0], s % 3 == t % 3);
                assert_eq!(pair(s)[1] == pair(t)[1], s % 2 == t % 2);
                assert_eq!(sum(pair(s)) == sum(pair(t)), s == t);
            }
        }
    }

    // Ports x+, x−, y+, y−, z+, z−. w[k] couples the two axes other than k.
    fn octahedral_load(w: [f64; 3], hubs: [f64; 6]) -> [f64; 6] {
        std::array::from_fn(|i| {
            (0..6)
                .filter(|j| j / 2 != i / 2)
                .map(|j| w[3 - i / 2 - j / 2] * hubs[j])
                .sum()
        })
    }

    const SIGN_BASIS: [[f64; 2]; 2] = {
        let r = std::f64::consts::FRAC_1_SQRT_2;
        [[r, -r], [r, r]]
    };

    fn axis_basis() -> [[f64; 3]; 2] {
        let r = std::f64::consts::FRAC_1_SQRT_2;
        let s = 6.0_f64.sqrt().recip();
        [[r, -r, 0.0], [s, s, -2.0 * s]]
    }

    fn analyzer<const N: usize>([u, v]: [[f64; N]; 2], angle: f64) -> [([f64; N], f64); 2] {
        let (sn, cs) = (angle / 2.0).sin_cos();
        [
            (std::array::from_fn(|j| cs * u[j] + sn * v[j]), 1.0),
            (std::array::from_fn(|j| sn * u[j] - cs * v[j]), -1.0),
        ]
    }

    fn axis_sign(axis: [f64; 3], sign: [f64; 2]) -> [f64; 6] {
        std::array::from_fn(|i| axis[i / 2] * sign[i % 2])
    }

    fn axis_sign_score(q: [f64; 6], quadrature: [f64; 6], beta: f64) -> f64 {
        let dot = |a: [f64; 6], b: [f64; 6]| a.into_iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
        let total = dot(q, q) + dot(quadrature, quadrature);
        let read = |axis_angle, sign_angle| {
            let mut signed = 0.0;
            for (axis, axis_signum) in analyzer(axis_basis(), axis_angle) {
                for (sign, sign_signum) in analyzer(SIGN_BASIS, sign_angle) {
                    let port = axis_sign(axis, sign);
                    let power = dot(port, q).powi(2) + dot(port, quadrature).powi(2);
                    signed += axis_signum * sign_signum * power;
                }
            }
            // The two common-axis outputs score zero, but their power stays in total.
            signed / total
        };
        read(0.0, beta) + read(0.0, -beta) + read(PI / 2.0, beta) - read(PI / 2.0, -beta)
    }

    #[test]
    fn octahedral_hubs_beat_between_product_and_maximal_axis_sign_correlation() {
        let [u, v] = axis_basis();
        let [odd, even] = SIGN_BASIS;
        let direction = axis_sign(u, odd);
        let imbalance = axis_sign(v, even);
        let (cut, g, h) = (32, 1.0 / 24.0, 0.5);
        let check = |actual: f64, expected: f64| {
            assert!((actual - expected).abs() < 1e-11, "{actual} != {expected}");
        };
        let center_pull = |q: [f64; 6]| h * q.into_iter().sum::<f64>();
        let frequency = |hub, gain| {
            let mu = upper_mode(cut, gain).unwrap();
            assert!(mu > 2.0);
            let pull = octahedral_load([g; 3], hub);
            check(center_pull(hub), 0.0);
            for i in 0..6 {
                check(pull[i] + arm_load(mu, hub[i], cut), mu * hub[i]);
            }
            (BASE - mu).sqrt()
        };
        let wd = frequency(direction, 0.0);
        let wi = frequency(imbalance, -2.0 * g);
        let beat = 2.0 * PI / (wi - wd);
        let hubs = |a: f64, b: f64| std::array::from_fn(|j| a * direction[j] + b * imbalance[j]);
        let fixed = |q, p| axis_sign_score(q, p, PI / 4.0);
        let zero = [0.0; 6];
        let maximal = 2.0 * 2.0_f64.sqrt();
        check(fixed(hubs(1.0, 1.0), zero), maximal);
        check(fixed(direction, zero), 2.0_f64.sqrt());
        check(axis_sign_score(direction, zero, 0.0), 2.0);
        let common = axis_sign([3.0_f64.sqrt().recip(); 3], even);
        let with_spectator =
            std::array::from_fn(|i| direction[i] + imbalance[i] + 2.0_f64.sqrt() * common[i]);
        check(fixed(with_spectator, zero), maximal / 2.0);
        for a in [0.0_f64, 0.3, 1.0] {
            for b in [0.0_f64, 0.4, 0.9] {
                let product = axis_sign(
                    std::array::from_fn(|j| a.cos() * u[j] + a.sin() * v[j]),
                    std::array::from_fn(|j| b.cos() * odd[j] + b.sin() * even[j]),
                );
                assert!(fixed(product, zero).abs() <= 2.0);
            }
        }

        // A directional or imbalance node is a product displacement snapshot.
        // The optimum at a real snapshot uses tan(beta) = 2ab/(a²+b²).
        for (t, at_node) in [
            (0.0, false),
            (PI / (2.0 * wi), true),
            (PI / (2.0 * wd), true),
        ] {
            let (a, b) = ((wd * t).cos(), (wi * t).cos());
            let q = hubs(a, b);
            let contrast = 2.0 * a * b / (a * a + b * b);
            check(center_pull(q), 0.0);
            check(fixed(q, zero), 2.0_f64.sqrt() * (1.0 + contrast));
            check(
                axis_sign_score(q, zero, contrast.atan()),
                if at_node { 2.0 } else { maximal },
            );
        }

        // Phase-resolved read of the same motion: quadrature is velocity divided
        // by the corresponding mode's frequency. Both components enter each power.
        for (fraction, expected) in [
            (0.0, maximal),
            ((2.0_f64.sqrt() - 1.0).acos() / (2.0 * PI), 2.0),
            (0.25, 2.0_f64.sqrt()),
            (0.5, 0.0),
            (1.0, maximal),
        ] {
            let t = fraction * beat;
            let (pd, ad) = (wd * t).sin_cos();
            let (pi, ai) = (wi * t).sin_cos();
            let (q, p) = (hubs(ad, ai), hubs(-pd, -pi));
            check(center_pull(q), 0.0);
            check(center_pull(p), 0.0);
            let score = fixed(q, p);
            check(score, expected);
            // Remove the relative phase on V before the coherent read; this is
            // an optimized analyzer setting, not an operation on the springs.
            let (sn, cs) = ((wi - wd) * t).sin_cos();
            check(
                fixed(hubs(ad, ai * cs + pi * sn), hubs(-pd, -pi * cs + ai * sn)),
                maximal,
            );
            println!("t={t:.3} s: fixed phase read {score:.6}, phase-adjusted {maximal:.6}");
        }
    }

    #[test]
    fn octahedral_hubs_keep_three_directions_after_the_pair_doublet_leaves() {
        let couple = octahedral_load;
        // One signed probe per port: common mean, opposite differences, pair-mean differences.
        let read = |p: [f64; 6]| {
            let pair = |a: usize| (p[2 * a] + p[2 * a + 1]) / 2.0;
            let mean = p.iter().sum::<f64>() / 6.0;
            let opposite = [p[0] - p[1], p[2] - p[3], p[4] - p[5]];
            (mean, opposite, [pair(0) - pair(1), pair(1) - pair(2)])
        };
        let near = |a: [f64; 6], b: [f64; 6]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-15);
        let common = [1.0; 6];
        let directions = [
            [1.0, -1.0, 0.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, -1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0, 1.0, -1.0],
        ];
        let imbalances = [
            [1.0, 1.0, -1.0, -1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 1.0, -1.0, -1.0],
        ];
        // Each sector appears only in its own readout block, and the blocks are
        // invertible (the pair block has determinant 3), so the sectors are 1 + 3 + 2.
        assert_eq!(read(common), (1.0, [0.0; 3], [0.0; 2]));
        for (a, v) in directions.into_iter().enumerate() {
            let mut opposite = [0.0; 3];
            opposite[a] = 2.0;
            assert_eq!(read(v), (0.0, opposite, [0.0; 2]));
        }
        assert_eq!(read(imbalances[0]), (0.0, [0.0; 3], [2.0, -1.0]));
        assert_eq!(read(imbalances[1]), (0.0, [0.0; 3], [-1.0, 2.0]));

        for long in [5, 11, 32] {
            for g in [1.0 / 24.0, 1.0 / 12.0, 0.25] {
                let w = [g; 3];
                assert!(near(couple(w, common), common.map(|x| 4.0 * g * x)));
                for v in directions {
                    assert_eq!(couple(w, v), [0.0; 6]);
                }
                for v in imbalances {
                    assert!(near(couple(w, v), v.map(|x| -2.0 * g * x)));
                }
                // The directional triplet sits at the uncoupled star's value for every g.
                let direction = upper_mode(long, 0.0).unwrap();
                let lifted = upper_mode(long, 4.0 * g).unwrap();
                let doublet = upper_mode(long, -2.0 * g);
                assert_eq!(direction == 2.0, long == 5);
                assert!(direction >= 2.0 && lifted > direction);
                match (long, g == 1.0 / 24.0) {
                    (11, true) => assert_eq!(doublet, Some(2.0)),
                    (32, true) => assert!(doublet.is_some_and(|mu| 2.0 < mu && mu < direction)),
                    _ => assert_eq!(doublet, None),
                }
                println!(
                    "tail={long}, g={g:.6}: common={lifted:.9}, directions={direction:.9}, pair doublet={doublet:?}"
                );
                // A center vertex with spokes h obeys mu c = h Σ hubs, adding 6h²/mu to the common gain.
                for h in [0.0, 0.5] {
                    let centered = bisect(2.0, 3.0 + 4.0 * g + 3.0 * h * h, |mu| {
                        first(mu, 1) + first(mu, 2) + first(mu, long) + 4.0 * g + 6.0 * h * h / mu
                            > mu
                    });
                    assert_eq!(centered == lifted, h == 0.0);
                    assert!(centered >= lifted);
                    let modes = [(centered, common)]
                        .into_iter()
                        .chain(directions.map(|v| (direction, v)))
                        .chain(
                            doublet
                                .into_iter()
                                .flat_map(|mu| imbalances.map(|v| (mu, v))),
                        );
                    for (mu, hubs) in modes {
                        let center = h * hubs.iter().sum::<f64>() / mu;
                        let pull = couple(w, hubs);
                        for i in 0..6 {
                            let load = pull[i] + arm_load(mu, hubs[i], long) + h * center;
                            assert!((load - mu * hubs[i]).abs() < 1e-12);
                        }
                        // The scalar center reading rejects both contrast sectors.
                        assert_eq!(center != 0.0, h > 0.0 && hubs == common);
                    }
                }
            }
        }

        // With unequal axis weights the opposite differences stay decoupled, but the
        // common drive leaks into the pair-mean differences.
        let rho = super::super::rest(1.0);
        let w = [0.1, 0.1 * rho, 0.1 * rho * rho];
        for v in directions {
            assert_eq!(couple(w, v), [0.0; 6]);
        }
        let (_, opposite, pairs) = read(couple(w, common));
        assert_eq!(opposite, [0.0; 3]);
        assert!(pairs.iter().all(|d| d.abs() > 0.06));
    }
}

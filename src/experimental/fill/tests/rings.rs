//! Laws of one discriminant as one ring: which whole number of the
//! heptagon's ring each law's rest is, which order of the ring's rests the
//! law deals, and the covers those orders give.

use super::bands::show;
use crate::cover::{Volume, accumulated};
use crate::{clocks, cover, turn};
use std::{format, println, string::String, vec::Vec};

mod layers;

/// A whole number of the heptagon's ring: the coefficients of `1, t, t²`,
/// where `t³ = 1 + 2t − t²`.
type Whole = [i64; 3];

fn times(x: Whole, y: Whole) -> Whole {
    let mut all = [0; 5];
    for (i, a) in x.into_iter().enumerate() {
        for (j, b) in y.into_iter().enumerate() {
            all[i + j] += a * b;
        }
    }
    for high in [4, 3] {
        let carry = all[high];
        all[high - 3] += carry;
        all[high - 2] += 2 * carry;
        all[high - 1] -= carry;
    }
    [all[0], all[1], all[2]]
}

/// The ring's turn of its rests: `t` goes to `t² − 2`, which carries each
/// rest of the heptagon's law to the next and the last to the first.
fn turned(whole: Whole) -> Whole {
    let next = [-2, 0, 1];
    let square = times(next, next);
    core::array::from_fn(|k| [1, 0, 0][k] * whole[0] + next[k] * whole[1] + square[k] * whole[2])
}

fn determinant([a, b, c]: [Whole; 3]) -> i64 {
    a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
        + a[2] * (b[0] * c[1] - b[1] * c[0])
}

/// A law `x³ + a·x² + b·x + c` as entered in the Lab.
type Law = [i64; 3];

fn in_box() -> impl Iterator<Item = Law> {
    (-8..=8).flat_map(|a| (-8..=8).flat_map(move |b| [-1, 1].map(|c| [a, b, c])))
}

/// The laws of discriminant 49 with `a, b` from −8 to 8 and `c = ±1`.
fn laws() -> impl Iterator<Item = Law> {
    in_box().filter(|&[a, b, c]| crate::cubic::discriminant([c, b, a]) == Some(49))
}

/// A whole number of the heptagon's ring that `law` sends to zero, and the
/// determinant of the change of basis from `1, t, t²` to its powers.
fn rest([a, b, c]: Law) -> Option<(Whole, i64)> {
    let side = || -5..=5;
    side()
        .flat_map(|i| side().flat_map(move |j| side().map(move |k| [i, j, k])))
        .find(|&u| {
            let square = times(u, u);
            let cube = times(square, u);
            (0..3).all(|k| cube[k] + a * square[k] + b * u[k] + c * [1, 0, 0][k] == 0)
        })
        .map(|u| (u, determinant([[1, 0, 0], u, times(u, u)])))
}

/// Which of the heptagon's rests reads `u` greatest, next and least.
/// The cubic changes sign in each of these three disjoint intervals.
/// Bound the linear and square terms separately, in millionths. None of
/// the intervals crosses zero, so each term is monotone on each interval.
fn dealt([a, b, c]: Whole) -> [usize; 3] {
    let bounds = [1246_i64, -446, -1802].map(|lo| {
        let hi = lo + 1;
        let cubic = |x: i64| ((x + 1000) * x - 2_000_000) * x - 1_000_000_000;
        assert_ne!(cubic(lo).signum(), cubic(hi).signum());
        let linear = |x: i64| 1000 * (1000 * a + b * x);
        let square = |x: i64| c * x * x;
        (
            linear(lo).min(linear(hi)) + square(lo).min(square(hi)),
            linear(lo).max(linear(hi)) + square(lo).max(square(hi)),
        )
    });
    let mut order = [0, 1, 2];
    order.sort_unstable_by_key(|&i| core::cmp::Reverse(bounds[i].0));
    for &[i, j] in order.array_windows() {
        assert!(bounds[i].0 > bounds[j].1, "overlapping rests: {bounds:?}");
    }
    order
}

/// Whether an order of the three rests is the first order turned.
fn even(order: [usize; 3]) -> bool {
    (order[1] + 3 - order[0]) % 3 == 1
}

/// The three real rests of a law, greatest first, each bisected between
/// neighbouring sixty-fourths where the law changes sign.
fn rests([a, b, c]: Law) -> Vec<f64> {
    let value = |x: f64| ((x + a as f64) * x + b as f64) * x + c as f64;
    let mut found: Vec<f64> = (-640..640)
        .map(|k| (f64::from(k) / 64., f64::from(k + 1) / 64.))
        .filter(|(low, high)| (value(*low) < 0.) != (value(*high) < 0.))
        .map(|(mut low, mut high)| {
            for _ in 0..64 {
                let middle = low + (high - low) / 2.;
                if (value(middle) < 0.) == (value(low) < 0.) {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            low
        })
        .collect();
    found.reverse();
    found
}

/// The first turn of `law` by powers, one over its greatest rest, as the
/// whole number of the heptagon's ring that reads so at the first rest.
fn first_turn(law: Law) -> Option<Whole> {
    let [a, b, c] = law;
    let (u, _) = rest(law)?;
    let mut top = u;
    for _ in 0..dealt(u)[0] {
        top = turned(top);
    }
    // `u (u² + a u + b) = −c`, and `c` is its own inverse.
    let square = times(top, top);
    Some(core::array::from_fn(|k| {
        -c * (square[k] + a * top[k] + b * [1, 0, 0][k])
    }))
}

/// The whole multiples of `basis` that sum to `of`, where they are whole.
fn combination(of: Whole, basis: [Whole; 3]) -> Option<Whole> {
    let whole = determinant(basis);
    let mut found = [0; 3];
    for k in 0..3 {
        let mut rows = basis;
        rows[k] = of;
        let part = determinant(rows);
        if whole == 0 || part % whole != 0 {
            return None;
        }
        found[k] = part / whole;
    }
    Some(found)
}

fn name([a, b, c]: Law) -> String {
    format!("{a} {b} {c}")
}

#[test]
fn a_law_of_discriminant_49_deals_the_order_its_determinant_signs() {
    let mut signs = [0, 0];
    for law in laws() {
        let (u, determinant) = rest(law).expect("a rest in the heptagon's ring");
        assert_eq!(determinant.abs(), 1, "{law:?}");
        let order = dealt(u);
        assert_eq!(determinant == 1, even(order), "{law:?}");
        let top = [u, turned(u), turned(turned(u))][order[0]];
        assert_eq!(times(top, first_turn(law).unwrap()), [1, 0, 0], "{law:?}");
        signs[usize::from(determinant == 1)] += 1;
    }
    assert_eq!(signs, [6, 6]);
}

const THREE: [Law; 3] = [[1, -2, -1], [-1, -2, 1], [-3, -4, -1]];

#[test]
fn the_three_top_turns_lie_on_one_wrapped_plane() {
    let [alpha, beta, gamma] = THREE.map(|law| first_turn(law).unwrap());
    assert_eq!(alpha, [-2, 1, 1]);
    assert_eq!(beta, [-1, 0, 1]);
    assert_eq!(
        combination(gamma, [[1, 0, 0], alpha, beta]),
        Some([0, 1, -1])
    );
}

/// The 14-gon's rest `s = 2cos(π/7)` in the heptagon's ring: its law, its
/// square, the reciprocals that turn a rest of one law into a rest of the
/// other moved by one, the turns by powers less whole turns, and its first
/// return on binary words.
#[test]
fn the_fourteen_gons_rest_is_the_heptagons_one_halving_down() {
    let add = |x: Whole, y: Whole| -> Whole { core::array::from_fn(|k| x[k] + y[k]) };
    let scaled = |by: i64, x: Whole| x.map(|part| by * part);
    let whole = |x: Whole| x[1] == 0 && x[2] == 0;
    let (one, t) = ([1, 0, 0], [0, 1, 0]);
    let (t2, t3) = (turned(t), turned(turned(t)));
    let s = scaled(-1, t3);
    let square = times(s, s);
    // s³ − s² − 2s + 1 = 0 and s² = 2 + t.
    let law = add(times(square, s), scaled(-1, square));
    assert_eq!(add(law, add(scaled(-2, s), one)), [0; 3]);
    assert_eq!(square, add(scaled(2, one), t));
    // 1/s = 1 + t₂, 1/t = −1 − t₃, and the long diagonal 1 + t = −1/t₂.
    let (alpha, beta) = (scaled(-1, add(one, t3)), add(one, t2));
    assert_eq!(times(t, alpha), one);
    assert_eq!(times(s, beta), one);
    assert_eq!(times(add(one, t), scaled(-1, t2)), one);
    // Less whole turns the heptagon's law turns by −t₃ and t₃ − t₂, and
    // the 14-gon's by t₂ and 2t₂ + t₃.
    let (p, q) = (times(alpha, alpha), times(beta, beta));
    assert!(whole(add(alpha, t3)));
    assert!(whole(add(p, add(t2, scaled(-1, t3)))));
    assert!(whole(add(beta, scaled(-1, t2))));
    assert!(whole(add(q, add(scaled(-2, t2), scaled(-1, t3)))));
    // Rows (−1, −1) and (−3, −2) carry the heptagon's two to the 14-gon's.
    assert!(whole(add(beta, add(alpha, p))));
    assert!(whole(add(q, add(scaled(3, alpha), scaled(2, p)))));
    // The 14-gon's law reversed turns by −t₂ and t₃: rows (1, 1) and (−1, 0).
    let (gamma, r) = (scaled(-1, t2), times(t2, t2));
    assert!(whole(add(r, scaled(-1, t3))));
    assert!(whole(add(gamma, scaled(-1, add(alpha, p)))));
    assert!(whole(add(r, alpha)));
    // The heptagon's law reversed, x³ + 2x² − x − 1, has no rest above one.
    assert!(cover::powers([-1, -1, 2]).is_none());
    for bits in 1..=12 {
        let reduced = |x: Whole| x.map(|part| part.rem_euclid(1 << bits));
        let mut power = reduced(s);
        let mut ticks = 1;
        while power != one {
            power = reduced(times(power, s));
            ticks += 1;
        }
        assert_eq!(ticks, 7 << (bits - 1), "{bits} bits");
    }
}

#[test]
fn the_heptagons_rests_turned_together_deal_the_same_whole_numbers() {
    let [a, b, c] = clocks::HEPTAGON;
    let opened = |rests: [f64; 3]| -> Vec<Whole> {
        (clocks::window_rests(rests, 4096).expect("a window"))
            .map(|(whole, _)| whole)
            .collect()
    };
    let first = opened([a, b, c]);
    let once: Vec<Whole> = opened([b, c, a]).into_iter().map(turned).collect();
    let twice: Vec<Whole> = (opened([c, a, b]).into_iter())
        .map(|whole| turned(turned(whole)))
        .collect();
    assert_eq!(once, first);
    assert_eq!(twice, first);
    // The reversed order, written the same way, is another set.
    let mut reversed: Vec<Whole> = (opened([c, b, a]).into_iter())
        .map(|whole| turned(turned(whole)))
        .collect();
    let mut first = first;
    reversed.sort_unstable();
    first.sort_unstable();
    assert_ne!(reversed, first);
}

/// Complete the finite part of the singular-value proof in nested-centres.
/// Columns are the images of the three basis vectors, forward and backward.
#[test]
fn unit_stretch_returns_only_on_the_third_plastic_step() {
    let squares = |cols: [[i128; 3]; 3]| cols.into_iter().flatten().map(|x| x * x).sum::<i128>();
    for [a, b, c] in [[1_i128, 1, 0], [1, 2, -1], [-1, 2, 1]] {
        let mut forward = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
        let mut backward = forward;
        for n in 1..40 {
            forward = forward.map(|[x, y, z]| [a * z, x + b * z, y + c * z]);
            backward = backward.map(|[x, y, z]| [y - b * a * x, z - c * a * x, a * x]);
            let gap = squares(forward) - squares(backward);
            match (b, n) {
                (_, 1) => assert_eq!(gap, 0),
                (1, 3) => {
                    assert_eq!(gap, 0);
                    assert_eq!(squares(forward), 7);
                }
                (1, 4..) => assert!(gap > 0),
                _ => assert!(gap < 0),
            }
        }
    }
}

#[test]
fn the_alternating_crystal_keeps_the_five_plane_offsets() {
    for s in [-1_i64, 1] {
        let encode = |[a, b, c]: Whole| [a, 2 * b + s * c, -s * b + 2 * c];
        let step = |[a, b, c]: Whole| [-s * c, a + 2 * c, b + s * c];
        let transpose = |[a, b, c]: Whole| [b, c, -s * a + 2 * b + s * c];
        // Include one representative of every pair of tail residues.
        for b in 0..5 {
            for c in 0..5 {
                let x = [1, b, c];
                let [a, u, h] = encode(x);
                assert_eq!((h - 2 * s * u).rem_euclid(5), 0);
                assert_eq!([2 * u - s * h, s * u + 2 * h], [5 * b, 5 * c]);
                let moved = encode(step(transpose(x)));
                assert_eq!(moved, [a - s * u, 6 * u - 5 * s * a, h]);
            }
        }
    }
}

/// Fourteen's basis change and the lift of plastic agree on the two
/// free bits. Past that, the reciprocal alone fails plastic's law.
#[test]
fn plastic_and_fourteen_give_the_same_first_split() {
    let one = [1, 0, 0];
    let t = [0, 1, 0];
    let s = [-1, 1, 1];
    let reciprocal = [-2, 1, 1];
    assert_eq!(times(t, reciprocal), one);
    let bits = |x: Whole| x.map(|a| a.rem_euclid(2));
    let fourth = |x| {
        let square = times(x, x);
        bits(times(square, square))
    };
    for k in 0..8 {
        let [a, b, c] = [k & 1, (k >> 1) & 1, k >> 2];
        let change = |root| {
            let square = times(root, root);
            let value = core::array::from_fn(|i| a * one[i] + b * root[i] + c * square[i]);
            bits(value)
        };
        assert_eq!(change(s), fourth([a, b, c]));
        assert_eq!(change(reciprocal)[1..], [b ^ c, b]);
    }

    // f(y) = y³ − y − 1. Modulo two its derivative has inverse 1/t.
    let residual = |y: Whole| -> Whole {
        let cube = times(times(y, y), y);
        core::array::from_fn(|i| cube[i] - y[i] - one[i])
    };
    let expected = times(reciprocal, reciprocal).map(|a| -2 * a);
    assert_eq!(residual(reciprocal), expected);
    let mut y = bits(reciprocal);
    for depth in 1..=16 {
        let m = 1 << depth;
        let f = residual(y);
        assert_eq!(f.map(|a| a.rem_euclid(m)), [0; 3]);
        let square = times(y, y).map(|a| a.rem_euclid(m));
        assert_eq!(determinant([one, y, square]).rem_euclid(2), 1);
        if depth == 2 {
            assert_eq!(y, [0, 3, 3]);
            assert_ne!(y, reciprocal.map(|a| a.rem_euclid(m)));
        }
        let correction = bits(times(reciprocal, bits(f.map(|a| a / m))));
        y = core::array::from_fn(|i| y[i] + m * correction[i]);
    }
}

/// Deal each parity separately in the heptagon basis, then merge by
/// climb. Fourteen exchanges reach and climb in that same basis.
#[test]
#[ignore = "measures all four address classes in each ball"]
fn split_by_address_and_join_by_climb() {
    let [a, b, c] = clocks::HEPTAGON;
    let forms = clocks::forms();
    let read = |[i, j]: [i64; 2]| forms.map(|[x, y]| x * i as f64 + y * j as f64);
    let tags = [[0, 0], [0, 1], [1, 0], [1, 1]];
    for n in [4096, 16_384] {
        let width = (7. * n as f64).sqrt();
        // Inverting the two strip forms bounds both coefficients by
        // (4.75 / 7) * (width + 1). Include negative odd addresses.
        let limit = (width / 2.).ceil() as i64;
        let mut seven = Vec::new();
        for (law, roots) in [(7, [a, b, c]), (14, [-c, -b, -a])] {
            let mut joined = Vec::new();
            for (tag, d) in tags.into_iter().enumerate() {
                let offset = read(d);
                for i in -limit..=limit {
                    for j in -limit..=limit {
                        let q = read([i, j]);
                        let [turn, mut reach, mut climb] =
                            core::array::from_fn(|k| 2. * q[k] + offset[k]);
                        if law == 14 {
                            core::mem::swap(&mut reach, &mut climb);
                        }
                        if (0.0..width).contains(&(reach + 0.5))
                            && (0.0..width + 1.).contains(&climb)
                        {
                            let address = [2 * i + d[0], 2 * j + d[1]];
                            joined.push((climb, tag, address, turn, reach));
                        }
                    }
                }
            }
            joined.sort_unstable_by(|x, y| x.0.total_cmp(&y.0));
            assert!(joined.len() >= n);
            joined.truncate(n);
            let mut walk = cover::rests(roots, n as u64).unwrap();
            let mut parent = Vec::with_capacity(n);
            let mut shared = [0; 4];
            for &(_, tag, address, angle, reach) in &joined {
                let [u, v] = walk.current_address();
                if law == 7 {
                    assert_eq!(address, [u, v]);
                    seven.push(address);
                } else {
                    assert_eq!(address, [u + v, u]);
                    shared[tag] += usize::from(seven.binary_search(&address).is_ok());
                }
                let point = walk.next().unwrap();
                let delta = angle - point[0];
                assert!((delta - delta.round()).abs() < 1e-12);
                assert!(((reach + 0.5) / width - point[1]).abs() < 1e-14);
                parent.push(point);
            }
            if law == 7 {
                seven.sort_unstable();
            } else {
                println!("{n} common: {shared:?}");
            }
            let report = |name: &str, points: &[[f64; 3]]| {
                let (pair, hole, _) = super::bands::Cover::new(points).extremes(|_| true);
                println!("{n} {law} {name} {}: {pair:.6} {hole:.6}", points.len());
            };
            report("all", &parent);
            let mut piece = Vec::new();
            for (tag, name) in ["00", "01", "10", "11"].into_iter().enumerate() {
                piece.clear();
                for (row, &point) in joined.iter().zip(&parent) {
                    if row.1 == tag {
                        piece.push(point);
                    }
                }
                report(name, &piece);
            }
        }
    }
}

const ORDERS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
    [1, 0, 2],
    [0, 2, 1],
];

/// Five distinct discriminants ensure five different rings. Prefer small
/// coefficients and the positive quadratic coefficient within each group.
#[test]
#[ignore = "measures all six at-rests orders of five rings in the ball"]
fn six_orders_beside_crystal() {
    let mut choices = Vec::new();
    for [a, b, c] in in_box() {
        // The only possible rational roots are ±1.
        if 1 + a + b + c == 0 || -1 + a - b + c == 0 {
            continue;
        }
        let d = crate::cubic::discriminant([c, b, a]).unwrap();
        if d > 0 && d.isqrt().pow(2) != d {
            choices.push((d, [a, b, c]));
        }
    }
    choices.sort_unstable_by_key(|&(d, [a, b, c])| (d, a.abs().max(b.abs()), a.abs(), -a, b, c));
    choices.dedup_by_key(|(d, _)| *d);
    let print = |d, law: Law, order: [usize; 3], shares: Vec<[f64; 3]>| {
        let (pair, hole, crowded) = super::bands::Cover::new(&shares).extremes(|_| true);
        let [g, m, l] = order.map(|i| ['g', 'm', 'l'][i]);
        println!(
            "{} {d} {} {g}{m}{l} {pair:.6} {hole:.6} {crowded}",
            shares.len(),
            name(law)
        );
    };
    println!("dots, discriminant, a b c, order, pair, hole, crowded");
    for count in [100_000, 1_048_576] {
        print(49, THREE[0], ORDERS[0], cover::crystal(count).collect());
        for &(d, law @ [a, b, c]) in &choices[..5] {
            let roots = cover::real_rests([c, b, a]).unwrap();
            for order in ORDERS {
                let dots = cover::rests(order.map(|i| roots[i]), count).unwrap();
                print(d, law, order, dots.collect());
            }
        }
    }
}

/// First turns for longitude and height. The last share is either
/// another turn or the midpoint of the dot's slot in volume.
fn indexed(count: u64, a: u64, b: u64, volume: Option<u64>) -> Vec<[f64; 3]> {
    (0..count)
        .map(|i| {
            let at = |step| turn::share(i.wrapping_mul(step));
            let radial = volume.map_or_else(|| turn::order(i, count), at);
            [at(a), at(b), radial]
        })
        .collect()
}

fn half_angle_steps() -> [u64; 4] {
    let [a, b, c] = THREE.map(|[a, b, c]| cover::powers([c, b, a]).unwrap().steps()[0]);
    // Substitute x² − 2 in the fourteen-gon's law. Its greatest root
    // becomes the square of the new greatest root less two.
    let d = cover::powers([-7, 0, 14, 0, -7, 0]).unwrap().steps()[0];
    [a, b, c, d]
}

fn twenty_one_step() -> u64 {
    // Substitute x³ − 3x in the heptagon's law and divide out that law.
    cover::powers([1, -8, 8, 6, -6, -1]).unwrap().steps()[0]
}

fn shortest_lag(count: u64, words: impl Fn(u64) -> [u64; 3]) -> u64 {
    // Each circular distance is at most 2^63, so all three squares fit.
    (1..count)
        .min_by_key(|&i| {
            words(i)
                .map(|w| u128::from(w.min(w.wrapping_neg())).pow(2))
                .into_iter()
                .sum::<u128>()
        })
        .unwrap()
}

#[test]
fn one_lag_crowds_four_fifths_of_the_twenty_eight_deal() {
    const COUNT: u64 = 16_384;
    const TURN: u128 = 1 << 64;
    let [a, b, _, d] = half_angle_steps();
    let words = |i: u64| [a, b, d].map(|step| i.wrapping_mul(step));
    let lag = shortest_lag(COUNT, words);
    assert_eq!(lag, 8361);
    let offset = words(lag);
    let millionths = offset.map(|w| (u128::from(w) * 1_000_000 + TURN / 2) / TURN);
    assert_eq!(millionths, [1409, 4942, 9347]);

    // The two index ranges are disjoint. Test the original words against
    // the exact hundredths, before truncating to the chart's 53 bits.
    let pairs = (0..COUNT - lag)
        .filter(|&i| {
            let [_, h, v] = words(i);
            (5 * TURN..=94 * TURN).contains(&(100 * u128::from(h)))
                && (5 * TURN..=99 * TURN).contains(&(100 * u128::from(v)))
                && h.checked_add(offset[1]).is_some()
                && v.checked_add(offset[2]).is_some()
        })
        .count();
    assert_eq!(pairs, 6711);
}

#[test]
fn twenty_one_returns_along_longitude_in_the_inner_ball() {
    const TURN: u128 = 1 << 64;
    let [a, b, ..] = half_angle_steps();
    let steps = [a, b, twenty_one_step()];
    let words = |i: u64| steps.map(|step| i.wrapping_mul(step));
    let inside = |i| {
        let [_, h, v] = words(i).map(u128::from);
        (TURN..=99 * TURN).contains(&(100 * h)) && 100 * v >= TURN && 3 * v <= TURN
    };
    for (count, expected) in [(4096, 238), (16384, 5201)] {
        let lag = shortest_lag(count, words);
        assert_eq!(lag, 3721);
        let [x, h, v] = words(lag).map(|word| i128::from(word as i64) * 1_000_000);
        let unit = TURN as i128;
        assert!((10314 * unit..10316 * unit).contains(&x));
        assert!((-792 * unit..-790 * unit).contains(&h));
        assert!((-266 * unit..-264 * unit).contains(&v));
        // Consecutive links can share a centre. Count their union, not twice the pairs.
        let centres = (0..count)
            .filter(|&i| (i + lag < count && inside(i)) || (i >= lag && inside(i - lag)))
            .count();
        assert_eq!(centres, expected);
    }
}

#[test]
#[ignore = "measures what survives the next halving after seven and fourteen"]
fn seven_fourteen_and_twenty_eight() {
    let [a, b, c, d] = half_angle_steps();
    let e = twenty_one_step();
    println!("steps: seven {a}, fourteen {b}, same ring {c}, twenty-eight {d}, twenty-one {e}");
    for n in [4096, 16384] {
        println!("{n}: band, dots, pair, crowded, median, hole, sheet");
        show("crystal", &cover::crystal(n).collect::<Vec<_>>());
        show("order", &indexed(n, a, b, None));
        for (name, step) in [("same ring", c), ("twenty-eight", d), ("twenty-one", e)] {
            // Residue of longitude − height − volume before printing
            // the top 53 bits. An odd word has full period on this circle.
            let residue = a.wrapping_sub(b).wrapping_sub(step) as i64;
            println!("{name}: plane residue per dot {residue}");
            show(name, &indexed(n, a, b, Some(step)));
        }
    }
}

#[test]
fn volume_choices_match_the_indexed_rays_through_both_short_returns() {
    let [a, b, _, d] = half_angle_steps();
    let count = 16_384;
    for (rule, step) in [
        (Volume::Order, None),
        (Volume::TwentyOne, Some(twenty_one_step())),
        (Volume::TwentyEight, Some(d)),
    ] {
        for (i, shares) in (0..count).zip(indexed(count, a, b, step)) {
            assert_eq!(rule.dot(i, count), shares);
        }
    }
}

#[test]
fn accumulated_turn_matches_running_difference_across_wraps() {
    let [a, b, ..] = half_angle_steps();
    let difference = a.wrapping_sub(b);
    let mut sum = 0_u64;
    for i in 0_u64..16_384 {
        let relative = i.wrapping_mul(a).wrapping_sub(i.wrapping_mul(b));
        sum = sum.wrapping_add(relative);
        assert_eq!(sum, accumulated(i, difference));
        assert_eq!(Volume::Accumulated.dot(i, 16_384)[2], turn::share(sum));
    }
    // Read the last labels backwards. The sum over a full circle is
    // zero because both clocks are permutations of the same words.
    let mut sum = 0_u64;
    for i in (u64::MAX - 16..=u64::MAX).rev() {
        assert_eq!(sum, accumulated(i, difference));
        let relative = i.wrapping_mul(a).wrapping_sub(i.wrapping_mul(b));
        sum = sum.wrapping_sub(relative);
    }
}

#[test]
#[ignore = "compares a label delay with a running sum on the same rays"]
fn delay_beside_accumulation() {
    let [a, b, ..] = half_angle_steps();
    let difference = a.wrapping_sub(b);
    for n in [4096, 16_384] {
        let report = |name: &str, shares: &[_]| {
            let (pair, hole, crowded) = super::bands::Cover::new(shares).extremes(|_| true);
            println!("{n} {name}: pair {pair:.6}, crowded {crowded}, hole {hole:.6}");
        };
        report("crystal", &cover::crystal(n).collect::<Vec<_>>());
        let mut shares = indexed(n, a, b, None);
        report("order", &shares);
        let mut replace = |name, volume: &dyn Fn(u64) -> u64| {
            for (i, point) in (0..n).zip(&mut shares) {
                point[2] = turn::share(volume(i));
            }
            report(name, &shares);
        };
        let delayed =
            |i: u64, lag: u64| i.wrapping_mul(difference).wrapping_add(lag.wrapping_mul(b));
        replace("difference", &|i| delayed(i, 0));
        replace("fixed", &|i| delayed(i, 1));
        replace("rocking", &|i| {
            let lag = if i % 2 == 0 { 1 } else { u64::MAX };
            delayed(i, lag)
        });
        replace("crossings", &|i| {
            let wraps = (u128::from(i) * u128::from(a)) >> 64;
            delayed(i, wraps as u64)
        });
        replace("accumulated", &|i| accumulated(i, difference));
    }
}

/// Replay: the laws of discriminant 49 in the heptagon's ring; the six
/// orders of the heptagon's rests and of the rests of `x³ + x² − 3x − 1`;
/// each law at its own rests; then covers dealt by index with turns from
/// the top rests of two and of three laws.
/// `cargo test --release --features experimental --lib
/// one_ring_prints_its_orders -- --ignored --nocapture`
#[test]
#[ignore = "prints tables; judges nothing"]
fn one_ring_prints_its_orders() {
    println!(
        "laws x³ + ax² + bx + c of discriminant 49, a and b from -8 to 8, c = ±1: a b c, a rest in the heptagon's ring, determinant, heptagon's rests in the order dealt"
    );
    for law in laws() {
        let (u, determinant) = rest(law).unwrap();
        println!("  {:<9}{u:?} {determinant:+} {:?}", name(law), dealt(u));
    }

    let columns =
        "band, dots, closest pair, dots crowded, median neighbour, largest hole, sheet gap";
    let rings = [
        ("the ring of 1 -2 -1", clocks::HEPTAGON.to_vec()),
        ("the ring of 1 -3 -1", rests([1, -3, -1])),
    ];
    for (ring, rests) in &rings {
        for count in [4096, 16384, 65536, 262_144] {
            println!("{ring} at {count} dots, its rests in each order: {columns}");
            for order in ORDERS {
                match cover::rests(order.map(|k| rests[k]), count) {
                    Some(dots) => show(&format!("{order:?}"), &dots.collect::<Vec<_>>()),
                    None => println!("  {order:?} refused"),
                }
            }
        }
    }

    for count in [4096, 16384] {
        println!("each law at its own rests, greatest first, {count} dots: {columns}");
        for law in laws() {
            let own: [f64; 3] = rests(law).try_into().expect("three real rests");
            match cover::rests(own, count) {
                Some(dots) => show(&name(law), &dots.collect::<Vec<_>>()),
                None => println!("  {} refused", name(law)),
            }
        }
    }

    // Each law with a rest above one: the step of its first turn by powers
    // and that turn as a whole number of the ring.
    let stepped: Vec<(Law, u64, Whole)> = laws()
        .filter(|[a, b, _]| a.abs().max(b.abs()) <= 4)
        .filter_map(|law| {
            let [a, b, c] = law;
            let step = cover::powers([c, b, a])?.steps()[0];
            Some((law, step, first_turn(law)?))
        })
        .collect();
    let of = |law: Law| *stepped.iter().find(|(other, ..)| *other == law).unwrap();
    let [(_, a, alpha), (_, b, beta), (_, c, _)] = THREE.map(of);
    println!(
        "first turn by powers: its share, its whole multiples of 1 and of the first turns of 1 -2 -1 and -1 -2 1, and its step less those multiples of their steps on the circle of 2^64"
    );
    for (law, step, turn) in &stepped {
        let [ones, first, second] = combination(*turn, [[1, 0, 0], alpha, beta]).expect("a basis");
        let carried = (first as u64)
            .wrapping_mul(a)
            .wrapping_add((second as u64).wrapping_mul(b));
        println!(
            "  {:<9}{:.6} {:?} {}",
            name(*law),
            turn::share(*step),
            [ones, first, second],
            step.wrapping_sub(carried) as i64
        );
    }
    for count in [16384_u64, 65536] {
        println!("two turns from two laws and the order, {count} dots: {columns}");
        for (first, a, _) in &stepped {
            for (second, b, _) in stepped.iter().filter(|(second, ..)| second != first) {
                let shares = indexed(count, *a, *b, None);
                show(&format!("{}; {}", name(*first), name(*second)), &shares);
            }
        }
    }

    for count in [4096_u64, 16384] {
        println!("three turns from 1 -2 -1; -1 -2 1; -3 -4 -1, no order, {count} dots: {columns}");
        show("three turns", &indexed(count, a, b, Some(c)));
    }
}

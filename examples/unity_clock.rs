//! Six measured scalar traces from each basis state; see FRAME.CLOCK.
use morph::experimental::frame::SixRegister;

#[cfg(test)]
#[path = "support/exact.rs"]
pub mod exact;

#[cfg(test)]
#[path = "unity_clock/cost.rs"]
mod cost;

fn step(x: SixRegister, gold: bool, plastic: bool, forward: bool) -> Option<SixRegister> {
    match (gold, plastic, forward) {
        (true, true, true) => x.mixed_step(),
        (true, true, false) => x.undo_mixed(),
        (true, false, true) => x.golden_step(),
        (true, false, false) => x.undo_golden(),
        (false, true, true) => x.plastic_step(),
        (false, true, false) => x.undo_plastic(),
        (false, false, _) => Some(x),
    }
}

/// Six trace readings of `x`, `stride` clock ticks apart.
fn readings(mut x: SixRegister, gold: bool, plastic: bool, stride: i32) -> [i128; 6] {
    std::array::from_fn(|sample| {
        if sample != 0 {
            for _ in 0..stride.abs() {
                x = step(x, gold, plastic, stride > 0).unwrap();
            }
        }
        x.total_trace()
    })
}

fn basis(column: usize) -> SixRegister {
    let mut x = SixRegister([[0; 3]; 2]);
    x.0[column / 3][column % 3] = 1;
    x
}

fn main() {
    for (name, gold, plastic) in [
        ("gold", true, false),
        ("plastic", false, true),
        ("mixed", true, true),
    ] {
        for stride in (-9_i32..=-1).chain(1..=9) {
            for column in 0..6 {
                print!("{name} {stride} {column}");
                for reading in readings(basis(column), gold, plastic, stride) {
                    print!(" {reading}");
                }
                println!();
            }
        }
    }
}

#[cfg(test)]
#[path = "unity_clock/chart.rs"]
mod chart;

#[cfg(all(test, target_has_atomic = "64"))]
#[path = "unity_clock/launch.rs"]
mod launch;

#[cfg(test)]
#[path = "support/receipt.rs"]
mod receipt;

#[cfg(test)]
mod planes {
    use super::{SixRegister, basis, readings, receipt};
    use morph::ring::Golden;

    const ROOTS: [Golden; 3] = [Golden([5, 0]), Golden([0, 2]), Golden([2, -2])];

    // Small representatives only. Reduce after each linear combination.
    fn sum(terms: &[(i64, SixRegister)]) -> SixRegister {
        let mut out = SixRegister([[0; 3]; 2]);
        for (weight, x) in terms {
            for (a, b) in out.0.iter_mut().flatten().zip(x.0.iter().flatten()) {
                *a += weight * b;
            }
        }
        SixRegister(out.0.map(|row| row.map(|a| a.rem_euclid(7))))
    }

    // Lagrange projectors at 5 and 2φ, then the remaining summand.
    fn split(x: SixRegister) -> [SixRegister; 3] {
        let p = x.plastic_step().unwrap();
        let pp = p.plastic_step().unwrap();
        let a = sum(&[(-1, x), (3, p), (2, pp)]);
        let t = sum(&[(2, x), (2, p), (-3, pp)]);
        let b = sum(&[(1, p), (4, pp), (1, t.golden_step().unwrap())]);
        [a, b, sum(&[(1, x), (-1, a), (-1, b)])]
    }

    fn advance(mut parts: [SixRegister; 3], live: u32) -> SixRegister {
        for (i, part) in parts.iter_mut().enumerate() {
            if live & (1 << i) != 0 {
                *part = part.plastic_step().unwrap();
            }
        }
        let [a, b, c] = parts;
        sum(&[(1, a), (1, b), (1, c)])
    }

    // Independent of the projector coefficients: substitute ρ = root.
    fn at(x: SixRegister, root: Golden) -> Golden {
        let [a, b] = x.0;
        let value = (0..3).rev().fold(Golden::default(), |v, i| {
            v.checked_mul(root)
                .unwrap()
                .checked_add(Golden([a[i], b[i]].map(i128::from)))
                .unwrap()
        });
        Golden(value.0.map(|v| v.rem_euclid(7)))
    }

    #[test]
    fn three_independent_moves_make_one_plastic_step() {
        for x in (0..6).map(basis) {
            let parts = split(x);
            for step in [SixRegister::golden_step, SixRegister::plastic_step] {
                let moved = parts.map(|p| sum(&[(1, step(p).unwrap())]));
                assert_eq!(split(step(x).unwrap()), moved);
            }
            let p = x.plastic_step().unwrap();
            assert_eq!(advance(parts, 0), x);
            assert_eq!(advance(parts, 7), p);
            for (i, root) in ROOTS.into_iter().enumerate() {
                for (j, part) in parts.into_iter().enumerate() {
                    let expected = if i == j {
                        at(x, root)
                    } else {
                        Golden::default()
                    };
                    assert_eq!(at(part, root), expected);
                }
                for mask in 0..8 {
                    let expected = if mask & (1 << i) == 0 { x } else { p };
                    assert_eq!(at(advance(parts, mask), root), at(expected, root));
                }
            }
        }
    }

    const ENTRY: SixRegister = SixRegister([[4, 0, 0], [0; 3]]);

    fn mixed(x: SixRegister) -> [i128; 6] {
        readings(x, true, true, 1).map(|v| v.rem_euclid(7))
    }

    fn golden(x: SixRegister) -> i128 {
        x.golden_step().unwrap().total_trace().rem_euclid(7)
    }

    #[test]
    fn the_golden_trace_reveals_the_third_contribution_hidden_by_mixed_reads() {
        let parts = split(ENTRY);
        let old = advance(parts, 0);
        let new = advance(parts, 1 << 2);
        let d = SixRegister([[3, 0, 1], [-1, -2, 1]]);
        assert_eq!(new, sum(&[(1, old), (1, d)]));
        assert_eq!(mixed(old), mixed(new));
        assert_eq!((golden(new) - golden(old)).rem_euclid(7), 1);
    }

    // Name each class by its first member. Each pass looks one event
    // further ahead; setting an already present bit includes retries.
    fn continuation_count<T: Eq>(output: &[T; 64]) -> usize {
        let mut class = [0; 64];
        loop {
            let next = std::array::from_fn(|i| {
                (0..i)
                    .find(|&j| {
                        output[i] == output[j]
                            && (0..6).all(|b| class[i | 1 << b] == class[j | 1 << b])
                    })
                    .unwrap_or(i)
            });
            if next == class {
                return (0..64).filter(|&i| class[i] == i).count();
            }
            class = next;
        }
    }

    #[test]
    fn the_next_probe_decides_which_history_to_keep() {
        let parts = split(ENTRY);
        let probes: [_; 8] = std::array::from_fn(|mask| {
            let point = advance(parts, mask as u32);
            (mixed(point), golden(point))
        });
        let delta = |i: usize, tick: usize| (probes[i].0[tick] - probes[0].0[tick]).rem_euclid(7);
        assert_eq!(delta(1, 0), 4);
        assert_eq!([delta(2, 0), delta(2, 1)], [0, 5]);

        // Pack the three posts and three withdrawals side by side only
        // for enumeration. Decode the same snapshots as the atomic host.
        let words: [u64; 64] = std::array::from_fn(|i| (i & 7) as u64 | ((i >> 3) as u64) << 32);
        let both = words.map(|word| &probes[receipt::live(word) as usize]);
        let mixed_only = both.map(|p| &p.0);

        // Fresh and withdrawn tie until a post. The third post remains
        // hidden for the mixed probe but not for the golden one.
        assert_eq!(both[0], both[8]);
        assert_ne!(mixed_only[1], mixed_only[8 | 1]);
        assert_eq!(mixed_only[0], mixed_only[4]);
        assert_ne!(both[0], both[4]);

        assert_eq!(continuation_count(&mixed_only), 9);
        assert_eq!(continuation_count(&both), 27);
        assert_eq!(continuation_count(&words), 64);
    }

    #[cfg(target_has_atomic = "64")]
    #[test]
    fn withdrawals_win_in_every_order_and_after_stale_retries() {
        use std::sync::atomic::AtomicU64;

        let parts = split(ENTRY);
        let moved = ENTRY.plastic_step().unwrap();
        let check = |word, seen: &[u64]| {
            let state = advance(parts, receipt::live(word));
            for (i, root) in ROOTS.into_iter().enumerate() {
                let post = 1_u64 << i;
                let active = seen.contains(&post) && !seen.contains(&(post << 32));
                assert_eq!(
                    at(state, root),
                    at(if active { moved } else { ENTRY }, root)
                );
            }
        };
        fn visit(events: &mut [u64], n: usize, snapshot: u64, check: &impl Fn(u64, &[u64])) {
            for i in n..events.len() {
                events.swap(n, i);
                let word = AtomicU64::new(snapshot);
                let (before, after) = receipt::record(&word, events[n]);
                assert_eq!(before, snapshot);
                // Distinct one-bit events: the sum records both sets,
                // even when a withdrawal beats the corresponding post.
                assert_eq!(after, events[..=n].iter().sum::<u64>());
                check(before, &events[..n]);
                check(after, &events[..=n]);
                for &retry in &events[..=n] {
                    assert_eq!(receipt::record(&word, retry), (after, after));
                }
                visit(events, n + 1, after, check);
                events.swap(n, i);
            }
        }
        visit(&mut [1, 2, 4, 1 << 32, 2 << 32, 4 << 32], 0, 0, &check);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use morph::experimental::frame::PhaseStep::{FromGolden, FromUnity};
    use morph::experimental::integer_lift::{IntegerImage, LiftError};
    use morph::ring::{Golden, Plastic};

    #[test]
    fn mixed_product_closes_on_six_coefficients() {
        let mixed = SixRegister([[3, -5, 7], [-1, 2, -4]]);
        for x in (0..6).map(basis).chain([mixed]) {
            let image = |j| {
                let mut y = x;
                if j >= 3 {
                    y = y.golden_step().unwrap();
                }
                for _ in 0..j % 3 {
                    y = y.plastic_step().unwrap();
                }
                y
            };
            for j in 0..6 {
                let moved = image(j);
                assert_eq!(x.checked_mul(basis(j)), Some(moved));
                assert_eq!(basis(j).checked_mul(x), Some(moved));
                assert_eq!(x.checked_pairing(basis(j)), Some(moved.0[0][0].into()));
            }
            let [a, b] = x.0.map(|row| Plastic(row.map(i128::from)));
            let u = a.checked_mul(a).unwrap();
            let v = b.checked_mul(b).unwrap();
            let sum = a.checked_add(b).unwrap();
            let w = sum.checked_mul(sum).unwrap();
            let square = x.checked_mul(x).unwrap();
            assert_eq!(square.0[0].map(i128::from), u.checked_add(v).unwrap().0);
            assert_eq!(square.0[1].map(i128::from), w.checked_sub(u).unwrap().0);
        }

        for n in [i64::MIN, i64::MAX] {
            let x = SixRegister([[n; 3]; 2]);
            assert_eq!(x.checked_mul(basis(0)), Some(x));
            assert_eq!(x.checked_mul(x), None);
            // (1 + φ)(2 − φ) = 1, even when intermediate rows exceed i64.
            let inverse = SixRegister([[2, 0, 0], [-1, 0, 0]]);
            assert_eq!(x.checked_mul(inverse), Some(SixRegister([[n; 3], [0; 3]])));
        }
        let min = SixRegister([[i64::MIN, 0, 0], [0; 3]]);
        assert_eq!(min.checked_mul(SixRegister([[-1, 0, 0], [0; 3]])), None);
    }

    #[test]
    fn a_scalar_can_fit_after_the_partial_sum_overflows() {
        let (min, max) = (i64::MIN, i64::MAX);
        let x = SixRegister([[min; 3]; 2]);
        // The first row contributes 3·2^126; the second almost cancels it.
        let lens = SixRegister([[min; 3], [max; 3]]);
        assert_eq!(x.checked_pairing(lens), Some(-3 * i128::from(min)));

        let y = SixRegister([[min, min, 1], [0; 3]]);
        let upper = |k| y.checked_pairing(SixRegister([[min, k, min], [0; 3]]));
        assert_eq!(upper(-1), Some(i128::MAX));
        assert_eq!(upper(0), None);
        let z = SixRegister([[min; 3], [1, 0, 0]]);
        let lower = |k| z.checked_pairing(SixRegister([[max, 2, max], [k, 0, 0]]));
        assert_eq!(lower(0), Some(i128::MIN));
        assert_eq!(lower(-1), None);
    }

    #[test]
    fn mixed_product_repairs_one_midpoint_child_with_one_digit() {
        let long = SixRegister([[-2, 0, 1], [1, 0, 0]]);
        let short = SixRegister([[4, 0, -1], [-1, 0, 0]]);
        let scale = |x: SixRegister, n| SixRegister(x.0.map(|row| row.map(|a| a * n)));
        let reduce = |x: SixRegister, m| SixRegister(x.0.map(|row| row.map(|a| a.rem_euclid(m))));
        let [left, right] = [long, short]
            .map(|child| std::array::from_fn::<_, 6, _>(|i| child.checked_mul(basis(i)).unwrap()));
        for i in 0..6 {
            let x = basis(i);
            let a = x.undo_golden().unwrap();
            let b = x.undo_plastic().unwrap();
            for j in 0..6 {
                let slot = |v: SixRegister| v.0[j / 3][j % 3];
                assert_eq!(slot(left[i]) + slot(right[i]), 2 * slot(x));
                assert_eq!(slot(left[i]), slot(a) + slot(b));
            }
        }
        // No even numerator from a register with any odd slot.
        for bits in 1_i64..64 {
            let row = |i: u32| [bits >> i & 1, bits >> (i + 1) & 1, bits >> (i + 2) & 1];
            let x = SixRegister([row(0), row(3)]);
            for child in [long, short] {
                let y = child.checked_mul(x).unwrap();
                assert_ne!(reduce(y, 2), SixRegister([[0; 3]; 2]));
            }
        }
        for (child, columns, sibling, p) in [(long, left, short, 5), (short, right, long, 211)] {
            let image = IntegerImage::<6, 6>::new(std::array::from_fn(|i| {
                columns.map(|x| i128::from(x.0[i / 3][i % 3]))
            }))
            .unwrap();
            let unit = [1, 0, 0, 0, 0, 0];
            assert_eq!(image.lift(unit), Err(LiftError::NotInImage));
            let lifted = image.lift(unit.map(|a| a * i128::from(p))).unwrap();
            let [a, b, c, d, e, f] = lifted.map(|n| i64::try_from(n).unwrap());
            let delta = SixRegister([[a, b, c], [d, e, f]]);
            assert_eq!(child.checked_mul(delta), Some(scale(basis(0), p)));
            for m in [5 * 211, p * p] {
                let mut seen = [false; 211];
                for k in 0..p {
                    let x = scale(delta, k * (m / p));
                    let y = reduce(child.checked_mul(x).unwrap(), m);
                    assert_eq!(y, SixRegister([[0; 3]; 2]));
                    let tap = reduce(sibling.checked_mul(x).unwrap(), m).0[1][2];
                    if m == p * p {
                        assert_eq!(tap % p, 0);
                    }
                    let digit = (tap / (m / p)) as usize;
                    assert!(!seen[digit]);
                    seen[digit] = true;
                }
            }
        }
    }

    const W: SixRegister = SixRegister([[5, 2, 0], [0, 4, 4]]);

    // The last coefficient chooses the direction even when X is not known
    // to be a power. Equality of the full register certifies membership.
    fn norm_kernel_exponent(x: SixRegister) -> Option<i32> {
        let target = x.0[1][2];
        let backward = target < 0;
        let step = if backward { W.checked_inverse()? } else { W };
        let mut power = basis(0);
        let mut n = 0;
        while power.0[1][2].unsigned_abs() < target.unsigned_abs() {
            power = power.checked_mul(step)?;
            n += 1;
        }
        (power == x).then_some(if backward { -n } else { n })
    }

    #[test]
    fn norm_kernel_exposes_signed_steps_in_one_slot() {
        let one = basis(0);
        let d = SixRegister([[0, -1, 0], [1, 0, 0]]).plastic_step().unwrap();
        let d3 = d.checked_mul(d).unwrap().checked_mul(d).unwrap();
        assert_eq!(d3.checked_mul(W), one.golden_step());
        let inverse = d3.undo_golden().unwrap();
        assert_eq!(inverse.checked_mul(W), Some(one));
        assert_eq!(W.0[0][0], inverse.0[0][0]);
        let lens = one.mixed_step().unwrap();
        assert_eq!(W.checked_pairing(lens), Some(4));
        assert_eq!(inverse.checked_pairing(lens), Some(-4));

        for (step, sign) in [(W, 1), (inverse, -1)] {
            let mut x = one;
            let mut n = 0;
            while let Some(next) = x.checked_mul(step) {
                assert!(next.0[1][2].unsigned_abs() > x.0[1][2].unsigned_abs());
                x = next;
                n += sign;
                assert_eq!(x.checked_pairing(lens), Some(x.0[1][2].into()));
                assert_eq!(norm_kernel_exponent(x), Some(n));
            }
        }
        assert_eq!(norm_kernel_exponent(one), Some(0));
        assert_eq!(norm_kernel_exponent(basis(1)), None);
        let mut impostor = W;
        impostor.0[0][0] += 1;
        assert_eq!(norm_kernel_exponent(impostor), None);
        impostor.0[1][2] = i64::MIN;
        assert_eq!(norm_kernel_exponent(impostor), None);
    }

    #[test]
    fn norm_kernel_step_has_no_square_or_cube_root() {
        let (p, g) = (6_i64, 5_i64);
        assert_eq!((p.pow(3) - p - 1) % 19, 0);
        assert_eq!((g.pow(2) - g - 1) % 19, 0);
        let [a, b] = W.0.map(|[i, j, k]| i + j * p + k * p * p);
        let residue = (a + g * b) % 19;
        assert_eq!(residue, 2);
        for r in 0_i64..19 {
            assert_ne!(r.pow(2) % 19, residue);
            assert_ne!(r.pow(3) % 19, residue);
        }
    }

    // Contract once. If a pair cannot be stored, move one factor to the
    // other side of the pairing. The final scalar is the same on all paths.
    fn triple(x: SixRegister, y: SixRegister, z: SixRegister) -> Option<i128> {
        if let Some(xy) = x.checked_mul(y) {
            xy.checked_pairing(z)
        } else if let Some(yz) = y.checked_mul(z) {
            yz.checked_pairing(x)
        } else {
            z.checked_mul(x)?.checked_pairing(y)
        }
    }

    #[test]
    fn moving_lens_direction_from_one_scalar_stream() {
        // Test the mixed recurrence in both orders. Only the samples enter.
        let fits = |samples: &[i128]| {
            [true, false].map(|forward| {
                samples.windows(7).all(|w| {
                    let y = |j: usize| w[if forward { j } else { 6 - j }];
                    y(6) == y(0) - y(1) - y(2) + 4 * y(3) + 3 * y(4)
                })
            })
        };
        let v = SixRegister([[203, 577, 341], [-391, -269, -252]]);
        for center in (0..6).map(basis).chain([v]) {
            let [plus, minus] = [true, false].map(|forward| {
                let tick = |x, direction| step(x, true, true, direction).unwrap();
                let (mut x, mut u) = (center, basis(0));
                for _ in 0..5 {
                    x = tick(x, !forward);
                    u = tick(u, forward);
                }
                let held = u;
                let mut cubic = [0; 12];
                let mut lag = [0; 12];
                for j in 0..12 {
                    if j != 0 {
                        x = tick(x, forward);
                        u = tick(u, !forward);
                    }
                    assert_eq!(u.checked_mul(x), Some(center));
                    cubic[j] = triple(u, u, x).unwrap();
                    lag[j] = held.checked_pairing(x).unwrap();
                }
                assert_eq!(fits(&cubic), [!forward, forward]);
                assert_eq!(fits(&lag), [forward, !forward]);
                (cubic, lag)
            });
            if center == v {
                assert_eq!(&plus.0[..11], &minus.0[..11]);
                assert_eq!([plus.0[11], minus.0[11]], [1323, -2002]);
                assert_eq!(&plus.1[..6], &minus.1[..6]);
                assert_ne!(plus.1[6], minus.1[6]);
            }
        }
        assert_eq!(fits(&[0; 12]), [true, true]);
    }

    #[test]
    fn moving_lens_reciprocal_tick_hides_direction_from_live_cubics() {
        let one = basis(0);
        let g = SixRegister([[0, 1, 0], [0, 0, 1]]);
        let inverse = SixRegister([[0, 1, 1], [0, 0, -1]]);
        assert_eq!(g.checked_mul(inverse), Some(one));
        let observe = |mut x: SixRegister, mut u: SixRegister, step, undo| {
            let held = u;
            std::array::from_fn::<_, 12, _>(|j| {
                if j != 0 {
                    x = x.checked_mul(step).unwrap();
                    u = u.checked_mul(undo).unwrap();
                }
                assert_eq!(u.checked_mul(x), Some(one));
                (triple(u, u, x).unwrap(), held.checked_pairing(x).unwrap())
            })
        };
        let plus = observe(one, one, g, inverse);
        let minus = observe(
            SixRegister([[2, 0, 0], [-1, 0, 0]]),
            basis(3).golden_step().unwrap(),
            inverse,
            g,
        );
        assert_eq!(plus.map(|r| r.0), minus.map(|r| r.0));
        assert_eq!([plus[2].1, minus[2].1], [0, 2]);
    }

    #[test]
    fn pairing_grid_moves_the_step_to_the_lens() {
        let large = SixRegister([[i64::MAX, 0, 1], [0; 3]]);
        let (rho, square) = (basis(1), basis(2));
        assert_eq!(large.plastic_step(), None);
        assert_eq!(large.checked_mul(square), None);
        // Only ρ·ρ² fits. Its pairing with the mark is 2^63.
        for [x, y, z] in [
            [large, rho, square],
            [rho, large, square],
            [rho, square, large],
        ] {
            assert_eq!(triple(x, y, z), Some(1_i128 << 63));
        }
        // The exact product is MAX³·ρ², but no pair fits in a register.
        let a = SixRegister([[i64::MAX, 0, 0], [0; 3]]);
        let b = a.plastic_step().unwrap();
        assert_eq!(triple(a, b, b), None);
    }

    #[test]
    fn pairing_grid_cancels_scales_across_a_product() {
        let one = basis(0);
        let rho = one.plastic_step().unwrap();
        assert_eq!(rho.checked_pairing(rho), Some(0));
        for x in (0..6).map(basis) {
            let moved = x.plastic_step().unwrap();
            for y in (0..6).map(basis) {
                assert_eq!(
                    moved.checked_pairing(y.undo_plastic().unwrap()),
                    x.checked_pairing(y)
                );
                let xy = x.checked_mul(y).unwrap();
                let shifted = moved.checked_mul(y.golden_step().unwrap()).unwrap();
                for z in (0..6).map(basis) {
                    let lens = z.undo_golden().unwrap().undo_plastic().unwrap();
                    assert_eq!(shifted.checked_pairing(lens), xy.checked_pairing(z));
                }
            }
        }
        let large = SixRegister([[i64::MAX, 0, 1], [0; 3]]);
        assert_eq!(large.plastic_step(), None);
        // With the same three scale labels, contract the unshifted words.
        let phi = basis(3);
        assert_eq!(triple(large, phi, phi), Some(i64::MAX.into()));
    }

    #[test]
    fn pairing_grid_shear_preserves_pairs_not_triples() {
        let shear = |SixRegister([[a, b, c], row])| {
            let first = [a - 2 * c, b + 2 * a - 2 * c, c];
            SixRegister([first, row])
        };
        let conjugate = |SixRegister([a, b])| {
            SixRegister([std::array::from_fn(|i| a[i] + b[i]), b.map(|v| -v)])
        };
        for x in (0..6).map(basis) {
            for y in (0..6).map(basis) {
                assert_eq!(shear(x).checked_pairing(shear(y)), x.checked_pairing(y));
                for z in (0..6).map(basis) {
                    let lens = conjugate(z).golden_step().unwrap().golden_step().unwrap();
                    assert_eq!(triple(conjugate(x), conjugate(y), lens), triple(x, y, z));
                }
            }
        }
        let one = basis(0);
        let axis = shear(one);
        assert_eq!(triple(one, one, one), Some(1));
        assert_eq!(triple(axis, axis, axis), Some(9));
        let phi = basis(3);
        assert_eq!(triple(phi, one, one), Some(0));
        assert_eq!(triple(conjugate(phi), one, one), Some(1));
        assert_eq!((6_i32.pow(3) - 6 - 1) % 19, 0);
        assert_eq!(5_i32.pow(2) % 19, 6);
        assert!((0_i32..19).all(|v| v.pow(3) % 19 != 6));
    }

    #[test]
    fn plastic_steps_check_each_row_at_both_limits() {
        for i in 0..2 {
            let register = |row| {
                let mut x = SixRegister([[0; 3]; 2]);
                x.0[i] = row;
                x
            };
            for (edge, sign) in [(i64::MAX, 1), (i64::MIN, -1)] {
                assert_eq!(register([edge, 0, sign]).plastic_step(), None);
                assert_eq!(register([-sign, edge, 0]).undo_plastic(), None);
                let start = register([0, 1, edge]);
                let moved = register([edge, edge, 1]);
                assert_eq!(start.plastic_step(), Some(moved));
                assert_eq!(moved.undo_plastic(), Some(start));
            }
        }
    }

    #[test]
    fn total_trace_covers_the_full_register_width() {
        for (column, weight) in [6, 0, 4, 3, 0, 2].into_iter().enumerate() {
            assert_eq!(basis(column).total_trace(), weight);
        }
        for edge in [i64::MIN, i64::MAX] {
            let x = SixRegister([[edge; 3]; 2]);
            assert_eq!(x.golden_trace(), None);
            assert_eq!(x.plastic_trace(), None);
            assert_eq!(readings(x, false, false, 1), [15 * i128::from(edge); 6]);
        }
    }

    #[test]
    fn equal_totals_can_separate_after_a_plastic_step() {
        let t = (1_i64 << 62) + 1;
        let entry = SixRegister([[t, 0, -t], [0, 0, -t]]);
        let zero = SixRegister([[0; 3]; 2]);
        assert_eq!(entry.golden_trace(), None);
        assert_eq!(entry.plastic_trace(), None);
        assert_eq!(entry.total_trace(), 0);
        assert_eq!(zero.total_trace(), 0);

        let moved = entry.plastic_step().unwrap();
        assert_eq!(moved.total_trace(), -9 * i128::from(t));
        assert_eq!(zero.plastic_step().unwrap().total_trace(), 0);
        assert_eq!(moved.undo_plastic(), Some(entry));
    }

    #[test]
    fn traces_narrow_only_after_cancellation() {
        let m = i64::MAX;
        let entry = SixRegister([[m, 0, -m], [-m, i64::MIN, m]]);
        assert_eq!(entry.golden_trace(), Some([m, -m]));
        assert_eq!(entry.plastic_trace(), Some([m, i64::MIN, -m]));

        let mut lower = entry;
        lower.0[1][0] -= 1;
        assert_eq!(lower.golden_trace(), None);
        assert_eq!(lower.plastic_trace(), Some([m - 1, i64::MIN, -m]));

        let mut left = entry;
        left.0[0][2] -= 1;
        assert_eq!(left.plastic_trace(), None);
        assert_eq!(left.golden_trace(), Some([m - 2, -m]));
    }

    #[test]
    fn joint_endpoints_can_fit_when_neither_middle_does() {
        let m = i64::MAX;
        let x = SixRegister([[m, 0, 1], [1, 0, -2]]);
        assert_eq!(x.golden_step(), None);
        assert_eq!(x.plastic_step(), None);
        let y = x.mixed_step().unwrap();
        assert_eq!(y.undo_golden(), None);
        assert_eq!(y.undo_plastic(), None);
        assert_eq!(y.undo_mixed(), Some(x));

        // Compare with full multiplication, including both refusal edges.
        let inverse = basis(0).undo_golden().unwrap().undo_plastic().unwrap();
        for n in [i64::MIN, -1, 0, 1, m] {
            for k in [-2, -1, 0, 1, 2] {
                let v = SixRegister([[n, k, 1], [1, 0, k]]);
                assert_eq!(v.mixed_step(), v.checked_mul(basis(4)));
                assert_eq!(v.undo_mixed(), v.checked_mul(inverse));
            }
        }
    }

    #[test]
    fn mixed_steps_unwind_in_reverse_order_at_the_width_limit() {
        let start = SixRegister([[i64::MAX, 0, 1], [0, 0, -1]]);
        let moved = start.golden_step().unwrap().plastic_step().unwrap();
        assert_eq!(start.mixed_step(), Some(moved));
        assert_eq!(start.plastic_step(), None);
        assert_eq!(admit(start, 1, 1), None);
        // Undoing golden first would require MAX + 1 in the first row.
        assert_eq!(moved.undo_golden(), None);
        assert_eq!(moved.undo_plastic().unwrap().undo_golden(), Some(start));
    }

    fn at_counts(x: SixRegister, golden: u32, plastic: u32) -> Option<SixRegister> {
        let x = (0..golden).try_fold(x, |x, _| x.golden_step())?;
        (0..plastic).try_fold(x, |x, _| x.plastic_step())
    }

    // Check both ends of each golden run before admitting any actor (FRAME.REG).
    // Success returns the register with all actors present.
    fn admit(x: SixRegister, golden: u32, plastic: u32) -> Option<SixRegister> {
        if golden != 0 {
            at_counts(x, 0, plastic)?;
        }
        at_counts(x, golden, plastic)
    }

    // For a changing roster, retain both golden ends at three plastic depths.
    #[derive(Debug, PartialEq, Eq)]
    struct Roster {
        g: u32,
        p: u32,
        base: [SixRegister; 2],
        first: [SixRegister; 2],
        last: [SixRegister; 2],
    }

    impl Roster {
        fn new(x: SixRegister) -> Self {
            Self {
                g: 0,
                p: 0,
                base: [x; 2],
                first: [x; 2],
                last: [x; 2],
            }
        }

        fn golden(&mut self, grow: bool) -> Option<SixRegister> {
            let g = self.g.checked_add_signed(if grow { 1 } else { -1 })?;
            let shift = |x| step(x, true, false, grow);
            let base = shift(self.base[1])?;
            let first = if self.p == 0 {
                base
            } else {
                shift(self.first[1])?
            };
            let last = if self.p <= 1 {
                first
            } else {
                shift(self.last[1])?
            };
            // Publish nothing until the entire new edge fits.
            [self.base[1], self.first[1], self.last[1]] = [base, first, last];
            self.g = g;
            Some(last)
        }

        fn plastic(&mut self, grow: bool) -> Option<SixRegister> {
            let p = self.p.checked_add_signed(if grow { 1 } else { -1 })?;
            let left = step(self.last[0], false, true, grow)?;
            let right = if self.g == 0 {
                left
            } else {
                step(self.last[1], false, true, grow)?
            };
            self.last = [left, right];
            if p <= 1 {
                self.first = self.last;
            }
            self.p = p;
            Some(right)
        }
    }

    #[test]
    fn four_corners_miss_a_refusal_at_the_first_plastic_step() {
        let h = 1_i64 << 62;
        let entry = SixRegister([[h / 2, -h, h / 2]; 2]);
        let mut roster = Roster::new(entry);
        assert_eq!(roster.golden(false), None);
        assert_eq!(roster.plastic(false), None);
        for _ in 0..4 {
            roster.plastic(true).unwrap();
        }
        assert_eq!(roster.base[1].golden_step().unwrap().0[1], [h, i64::MIN, h]);
        assert_eq!(roster.last[1].golden_step().unwrap().0[1], [-h, h, 0]);
        assert_eq!(roster.first[1].golden_step(), None);
        assert_eq!(roster.golden(true), None);
        // Extend the surviving roster, then shrink it without rebuilding.
        assert_eq!(Some(roster.plastic(true).unwrap()), admit(entry, 0, 5));
        for p in (0..=4).rev() {
            assert_eq!(Some(roster.plastic(false).unwrap()), admit(entry, 0, p));
        }
        assert_eq!(roster, Roster::new(entry));
    }

    #[test]
    fn contenders_can_withdraw_out_of_order_but_counts_cannot_identify_a_retry() {
        const ENTRY: SixRegister = SixRegister([[2, -1, -3], [1, 0, -2]]);
        // A coherent snapshot from the host: two golden actors and one plastic.
        fn resume(joined: u8, withdrawn: u8) -> SixRegister {
            let live = joined & !withdrawn;
            at_counts(ENTRY, (live & 3).count_ones(), (live & 4).count_ones()).unwrap()
        }

        // Follow every legal event order one actual step at a time.
        fn visit(x: SixRegister, joined: u8, withdrawn: u8) {
            assert_eq!(resume(joined, withdrawn), x);
            for bit in [1, 2, 4] {
                if withdrawn & bit != 0 {
                    continue;
                }
                let joining = joined & bit == 0;
                let next = step(x, bit != 4, bit == 4, joining).unwrap();
                if joining {
                    visit(next, joined | bit, withdrawn);
                } else {
                    visit(next, joined, withdrawn | bit);
                }
            }
        }

        let all = admit(ENTRY, 2, 1).unwrap();
        visit(ENTRY, 0, 0);
        let golden = resume(2, 0);
        let plastic = resume(4, 0);
        assert_eq!((golden.total_trace(), plastic.total_trace()), (-3, -28));
        assert_eq!(golden.plastic_step(), Some(resume(6, 0)));
        assert_eq!(plastic.golden_step(), Some(resume(6, 0)));

        assert_eq!(all.undo_golden(), Some(resume(7, 1)));
        assert_eq!(resume(7, 1), resume(6, 0));
        // After restart, actor 1 posts and actor 4 withdraws. The post is
        // a stale retry only in the first history.
        let read = |joined: u8, withdrawn| {
            resume(joined | 1, withdrawn)
                .undo_plastic()
                .unwrap()
                .total_trace()
        };
        assert_eq!((read(7, 1), read(6, 0)), (-3, -4));
    }

    #[test]
    fn the_near_return_loses_only_four_high_digits() {
        let p = 59;
        let x = (0..29).fold(basis(0), |v, _| v.plastic_step().unwrap());
        assert_eq!(x.0[0], [616, 1081, 816]);
        let mut d = x;
        d.0[0][0] -= 3480;
        let mut b = x.checked_mul(x).unwrap();
        b.0[0][0] -= 1;
        for v in b.0.iter_mut().flatten() {
            assert_eq!(*v % p, 0);
            *v /= p;
        }
        assert_eq!(b.checked_mul(d).unwrap().0, [[p, 0, 0], [0; 3]]);

        for h in [1, p, p * p] {
            let wrap = |v: SixRegister| SixRegister(v.0.map(|r| r.map(|n| n.rem_euclid(p * h))));
            let observe = |v| wrap(d.checked_mul(v).unwrap());
            let hidden = SixRegister([[0; 3], [-16 * h, 0, h]]);
            assert_eq!(observe(hidden).0, [[0; 3]; 2]);
            assert_eq!(step(hidden, true, true, true).unwrap().0[0][0], h);

            let entry = wrap(SixRegister([[h + 3, -1, 5 * h], [-h, 2 * h + 7, -9]]));
            let kept = entry.0.map(|[_, u, v]| [u / h, v / h]);
            let y = observe(entry);
            let mut z = wrap(b.checked_mul(y).unwrap());
            for n in z.0.iter_mut().flatten() {
                assert_eq!(*n % p, 0);
                *n /= p;
            }
            let low = observe(z);
            for (i, [u, v]) in kept.into_iter().enumerate() {
                let eval = |[a, b, c]: [i64; 3]| a + 4 * b + 16 * c;
                let delta = eval(y.0[i]) - eval(low.0[i]);
                assert_eq!(delta % h, 0);
                let a = (30 * (delta / h) - 4 * u - 16 * v).rem_euclid(p);
                for (n, digit) in z.0[i].iter_mut().zip([a, u, v]) {
                    *n += h * digit;
                }
            }
            assert_eq!(z, entry);
        }
    }

    // Independent multiplication in the wider rings for bounded fixtures.
    fn wide_plastic(rows: &mut [[i128; 3]; 2]) {
        for r in rows {
            *r = Plastic(*r).checked_mul(Plastic([0, 1, 0])).unwrap().0;
        }
    }

    fn wide_golden([a, b]: &mut [[i128; 3]; 2]) {
        for (u, v) in a.iter_mut().zip(b) {
            [*u, *v] = Golden([*u, *v]).checked_mul(Golden([0, 1])).unwrap().0;
        }
    }

    #[test]
    fn contender_admission_matches_every_cell_at_both_width_limits() {
        type Change = fn(&mut Roster, bool) -> Option<SixRegister>;
        fn replay(entry: SixRegister, path: [(Change, u32); 2]) -> Option<SixRegister> {
            let mut roster = Roster::new(entry);
            for (change, n) in path {
                for _ in 0..n {
                    change(&mut roster, true)?;
                }
            }
            let all = roster.last[1];
            // Remove the first group first, leaving the other group live.
            for (change, n) in path {
                for _ in 0..n {
                    let x = change(&mut roster, false).unwrap();
                    assert_eq!(Some(x), admit(entry, roster.g, roster.p));
                }
            }
            assert_eq!(roster, Roster::new(entry));
            Some(all)
        }

        let h = 1_i64 << 62;
        let widen = |x: SixRegister| x.0.map(|r| r.map(i128::from));
        let edges = [i64::MIN, -h, -1, 0, 1, h, i64::MAX];
        for a in edges {
            for b in edges {
                let entry = SixRegister([[a, b, 1], [b, a, -1]]);
                let mut left = widen(entry);
                // Accumulate the intersection of all row prefixes through p.
                let mut fits = [true; 5];
                for p in 0..=4 {
                    if p != 0 {
                        wide_plastic(&mut left);
                    }
                    let mut cell = left;
                    let mut prefix = true;
                    for (g, safe) in fits.iter_mut().enumerate() {
                        if g != 0 {
                            wide_golden(&mut cell);
                        }
                        prefix &= cell.iter().flatten().all(|&v| i64::try_from(v).is_ok());
                        *safe &= prefix;
                        let expected = safe.then_some(cell);
                        let g = g as u32;
                        assert_eq!(admit(entry, g, p).map(widen), expected);
                        let mut path: [(Change, u32); 2] =
                            [(Roster::golden, g), (Roster::plastic, p)];
                        assert_eq!(replay(entry, path).map(widen), expected);
                        path.reverse();
                        assert_eq!(replay(entry, path).map(widen), expected);
                    }
                }
            }
        }

        // A plastic row can leave the range and re-enter it.
        let entry = SixRegister([[h, i64::MIN, h], [0; 3]]);
        assert_eq!(entry.plastic_step(), None);
        let mut endpoint = widen(entry);
        for _ in 0..4 {
            wide_plastic(&mut endpoint);
        }
        assert_eq!(endpoint, widen(SixRegister([[-h, h, 0], [0; 3]])));
        assert_eq!(admit(entry, 0, 4), None);

        // A later escape may be followed by zero but cannot return to range.
        let entry = SixRegister([[i64::MIN, h, h], [0; 3]]);
        let mut last = widen(entry);
        for _ in 0..5 {
            wide_plastic(&mut last);
        }
        assert_eq!(last[0], [0, 2 * i128::from(h), i128::from(h)]);
        assert_eq!(admit(entry, 0, 5), None);
    }

    /// Rows are acquisitions, columns are runs from the six basis states.
    fn read_matrix(read: impl Fn(SixRegister) -> [i128; 6]) -> [[i128; 6]; 6] {
        let mut rows = [[0; 6]; 6];
        for c in 0..6 {
            for (row, value) in rows.iter_mut().zip(read(basis(c))) {
                row[c] = value;
            }
        }
        rows
    }

    fn rank_mod_p(gold: bool, plastic: bool, stride: i32) -> usize {
        let mut rows = read_matrix(|x| readings(x, gold, plastic, stride));
        exact::rank(&mut rows)
    }

    #[test]
    fn pure_clocks_read_their_own_degree_and_the_mixed_clock_reads_six() {
        for stride in (-9_i32..=-1).chain(1..=9) {
            assert_eq!(rank_mod_p(true, false, stride), 2, "golden {stride}");
            assert_eq!(rank_mod_p(false, true, stride), 3, "plastic {stride}");
            assert_eq!(rank_mod_p(true, true, stride), 6, "mixed {stride}");
        }
    }

    #[test]
    fn rational_blend_rank_tracks_the_reduced_denominator() {
        const Q: usize = 4;
        const N: usize = 6 * Q;
        for (gold, ranks) in [(true, [2, 24, 12, 24, 3]), (false, [1, 12, 6, 12, 3])] {
            for (p, expected) in ranks.into_iter().enumerate() {
                let command = if gold { FromGolden(p) } else { FromUnity(p) };
                let mut x = [SixRegister([[0; 3]; 2]); Q];
                x[0] = basis(0);
                // Read just the constant coefficient. Shifted copies of this
                // tape must distinguish every independent power of the step.
                let tape: [i128; 2 * N - 1] = std::array::from_fn(|_| {
                    let y = i128::from(x[0].0[0][0]);
                    command.advance(&mut x).unwrap();
                    y
                });
                let mut rows: [[i128; N]; N] =
                    std::array::from_fn(|i| std::array::from_fn(|j| tape[i + j]));
                assert_eq!(exact::rank(&mut rows), expected, "gold={gold} p={p}");
            }
        }
    }

    #[test]
    fn rational_blend_midpoint_hides_an_odd_phase_at_every_block_boundary() {
        let one = basis(0);
        let mut a = [one, SixRegister([[0; 3]; 2])];
        let mut b = [one, step(one, false, true, false).unwrap()]; // 1 + r/ρ
        assert_eq!(a[0], b[0]);
        FromGolden(1).advance(&mut a).unwrap();
        FromGolden(1).advance(&mut b).unwrap();
        assert_eq!((a[0].0[0][0], b[0].0[0][0]), (0, 1));
        FromGolden(1).advance(&mut a).unwrap();
        FromGolden(1).advance(&mut b).unwrap();
        assert_eq!(a[0], b[0]);
        assert_eq!(b[1], basis(3)); // φ
    }

    #[test]
    fn rational_blend_complementary_settings_advance_both_clocks_in_every_phase() {
        let start = [basis(0), basis(1), basis(4), basis(5)];
        let mut x = start;
        FromGolden(1).advance(&mut x).unwrap();
        FromGolden(3).advance(&mut x).unwrap();
        assert_eq!(x, start.map(|v| step(v, true, true, true).unwrap()));
        FromGolden(2).undo(&mut x).unwrap();
        FromGolden(2).undo(&mut x).unwrap();
        assert_eq!(x, start);
    }

    #[test]
    fn rational_blend_switch_keeps_the_next_signed_wrap_after_restart() {
        let start = [
            basis(0),
            SixRegister([[2, -1, -3], [1, 0, -2]]),
            basis(4),
            basis(2),
        ];
        let commands = [
            FromGolden(1),
            FromUnity(2),
            FromGolden(0),
            FromUnity(4),
            FromGolden(3),
            FromUnity(0),
            FromGolden(4),
        ];
        let mut bank = start;
        let mut checkpoint = None;
        for (tick, command) in commands.into_iter().enumerate() {
            let before = bank;
            command.advance(&mut bank).unwrap();
            // Follow each source, multiplying polynomials in the wider rings.
            let p = match command {
                FromUnity(p) | FromGolden(p) => p,
            };
            for (i, x) in before.into_iter().enumerate() {
                let mut rows = x.0.map(|row| row.map(i128::from));
                if i + p >= bank.len() {
                    wide_plastic(&mut rows);
                } else if matches!(command, FromGolden(_)) {
                    wide_golden(&mut rows);
                }
                let dest = (i + p) % bank.len();
                assert_eq!(bank[dest].0.map(|r| r.map(i128::from)), rows);
            }
            if tick == 0 {
                checkpoint = Some((tick + 1, bank.map(|x| x.0)));
            }
        }

        let (next, words) = checkpoint.unwrap();
        let mut resumed = words.map(SixRegister);
        commands[next].advance(&mut resumed).unwrap();
        assert_eq!(resumed[0].golden_trace(), Some([-6, -17]));
        for command in &commands[next + 1..] {
            command.advance(&mut resumed).unwrap();
        }
        assert_eq!(resumed, bank);
        for command in commands.into_iter().rev() {
            command.undo(&mut resumed).unwrap();
        }
        assert_eq!(resumed, start);
    }

    #[test]
    fn rational_blend_refusal_preserves_every_slot_and_its_position() {
        for command in [FromUnity(0), FromGolden(0), FromUnity(4), FromGolden(4)] {
            assert_eq!(command.advance(&mut []), None);
            assert_eq!(command.undo(&mut []), None);
        }
        let start = [basis(0), basis(1), basis(4)];
        for command in [FromUnity(usize::MAX), FromGolden(4)] {
            let mut bank = start;
            assert_eq!(command.advance(&mut bank), None);
            assert_eq!(bank, start);
            assert_eq!(command.undo(&mut bank), None);
            assert_eq!(bank, start);
        }

        // Fail on the final active destination, after earlier slots changed.
        for (edge, sign) in [(i64::MAX, 1), (i64::MIN, -1)] {
            let golden = SixRegister([[0, 0, edge], [0, 0, sign]]);
            let ungolden = SixRegister([[0, 0, -sign], [0, 0, edge]]);
            let plastic = SixRegister([[0; 3], [edge, 0, sign]]);
            let unplastic = SixRegister([[0; 3], [-sign, edge, 0]]);
            for (command, source, dest, forward, inverse) in [
                (FromGolden(1), 1, 2, golden, ungolden),
                (FromUnity(2), 2, 1, plastic, unplastic),
                (FromGolden(3), 2, 2, plastic, unplastic),
            ] {
                let mut entry = start;
                entry[source] = forward;
                let mut bank = entry;
                assert_eq!(command.advance(&mut bank), None);
                assert_eq!(bank, entry);

                let mut exit = start;
                exit[dest] = inverse;
                let mut bank = exit;
                assert_eq!(command.undo(&mut bank), None);
                assert_eq!(bank, exit);
            }
        }
    }

    #[test]
    fn unity_readings_grow_with_stride_but_the_rank_does_not() {
        let unity = basis(0);
        let largest = |stride| {
            readings(unity, true, true, stride)
                .map(i128::abs)
                .into_iter()
                .max()
                .unwrap()
        };
        assert_eq!(readings(unity, true, true, 1), [6, 0, 6, 12, 14, 55]);
        assert_eq!(largest(1), 55);
        assert_eq!(largest(8), 17_556_684_594_075);
        assert_eq!(largest(9), 794_324_323_112_452);
    }

    #[test]
    fn a_pure_reader_collision_separates_under_the_mixed_clock() {
        let hidden = SixRegister([[1, -1, 0], [0, 2, 0]]); // 1 + (2φ−1)ρ
        assert_eq!(readings(hidden, true, true, 1), [6, 10, 21, 32, 89, 180]);
        for (gold, plastic) in [(true, false), (false, true)] {
            assert_eq!(
                readings(hidden, gold, plastic, 1),
                readings(basis(0), gold, plastic, 1)
            );
        }
    }

    #[test]
    fn five_retained_readings_leave_unity_ambiguous_until_the_sixth() {
        let other = SixRegister([[-32, -126, 38], [46, 92, -46]]);
        assert_eq!(readings(other, true, true, 1), [6, 0, 6, 12, 14, 860]);
    }

    #[test]
    fn an_edited_sixth_reading_has_no_integer_entry() {
        let mut mixed = read_matrix(|x| readings(x, true, true, 1));
        let image = IntegerImage::new(mixed).unwrap();
        let det = morph::determinant_in_place(&mut mixed).unwrap();
        assert_eq!(det.abs(), 462_875); // Exactly one factor of seven.
        let mut tape = readings(basis(0), true, true, 1);
        assert_eq!(image.lift(tape), Ok([1, 0, 0, 0, 0, 0]));
        tape[5] += 1;
        assert_eq!(image.lift(tape), Err(LiftError::NotInImage));
    }

    // Read before each move. A second walker can hold, follow or counter it.
    const LOOP: [(bool, bool); 6] = [
        (false, true),
        (false, true),
        (true, true),
        (false, false),
        (false, false),
        (true, false),
    ];

    fn walk(entry: SixRegister) -> [i128; 6] {
        let mut x = entry;
        let tape = LOOP.map(|(gold, forward)| {
            let read = x.total_trace();
            x = step(x, gold, !gold, forward).unwrap();
            read
        });
        assert_eq!(x, entry);
        tape
    }

    fn scan(entry: SixRegister, lens: SixRegister, rates: [i8; 6]) -> [i128; 6] {
        let (mut x, mut u) = (entry, lens);
        let tape = std::array::from_fn(|i| {
            let value = x.checked_pairing(u).unwrap();
            let (gold, forward) = LOOP[i];
            x = step(x, gold, !gold, forward).unwrap();
            for _ in 0..rates[i].unsigned_abs() {
                u = step(u, gold, !gold, forward ^ (rates[i] < 0)).unwrap();
            }
            value
        });
        assert_eq!((x, u), (entry, lens));
        tape
    }

    #[test]
    fn a_moving_lens_can_hold_one_read_or_pass_all_six() {
        let one = basis(0);
        let trace = SixRegister([[6, 4, 0], [3, 2, 0]]);
        for i in 0..6 {
            let x = basis(i);
            let [[a, b, c], [d, e, f]] = x.0;
            assert_eq!(scan(x, one, [0; 6]), [a, c, b, e, f, d].map(i128::from));
            assert_eq!(scan(x, one, [-1; 6]), [i128::from(a); 6]);
            assert_eq!(scan(x, trace, [0; 6]), walk(x));
            for (speed, index) in [(0, 1), (1, 1), (2, 8)] {
                let mut rows = read_matrix(|v| scan(v, x, [speed; 6]));
                assert_eq!(morph::determinant_in_place(&mut rows).unwrap().abs(), index);
            }
        }
        for i in 3..6 {
            assert!(scan(basis(i), one, [2; 6]).iter().all(|n| n % 2 == 0));
        }
    }

    #[test]
    fn switching_between_two_exact_scans_can_hide_one_coordinate() {
        let one = basis(0);
        let pairs = [[0, 0], [0, 1], [1, 0], [1, 1]];
        for [a, b] in pairs {
            for [c, d] in pairs {
                if a + b != c + d {
                    continue; // Only closed walks of the lens.
                }
                for g in 0..=1 {
                    let rates = [a, b, g, c, d, g];
                    let mut rows = read_matrix(|x| scan(x, one, rates));
                    let lost = usize::from(a < b) + usize::from(c > d);
                    if lost == 0 {
                        assert_eq!(morph::determinant_in_place(&mut rows).unwrap().abs(), 1);
                    } else {
                        assert_eq!(exact::rank(&mut rows), 6 - lost);
                        let mut repaired = read_matrix(|x| {
                            let mut tape = scan(x, one, rates);
                            // Replace only redundant reads after returning.
                            let extra = x.undo_plastic().unwrap();
                            if a < b {
                                tape[2] = extra.0[0][0].into();
                            }
                            if c > d {
                                let advance = |v: SixRegister, _| v.golden_step().unwrap();
                                tape[3] = (0..=g).fold(extra, advance).0[0][0].into();
                            }
                            tape
                        });
                        let det = morph::determinant_in_place(&mut repaired).unwrap();
                        assert_eq!(det.abs(), 1);
                    }
                }
            }
        }
        let hidden = basis(1);
        assert_eq!(scan(hidden, one, [0, 1, 0, 0, 1, 0]), [0; 6]);
        let extra = hidden.plastic_step().unwrap().plastic_step().unwrap();
        assert_eq!(extra.0[0][0], 1);
    }

    #[test]
    fn the_product_suffices_until_one_mark_is_added_to_the_other() {
        let one = basis(0);
        let o = basis(1);
        let plus = |mut x: SixRegister, y: SixRegister| {
            for (a, b) in x.0.iter_mut().flatten().zip(y.0.into_iter().flatten()) {
                *a += b;
            }
            x
        };
        assert_eq!(scan(o, one, [1; 6]), scan(one, o, [1; 6]));
        let sum = plus(one, o);
        assert_ne!(scan(o, sum, [0; 6]), scan(one, sum, [0; 6]));
        // Only ask for the missing read if the first six could mean zero.
        for mask in 0_i64..64 {
            let row = |i: usize| std::array::from_fn(|j| (mask >> (i + j)) & 1);
            let x = SixRegister([row(0), row(3)]);
            let rates = [0, 1, 0, 0, 1, 0];
            let tape = scan(x, o, rates);
            assert_eq!(tape, scan(x.checked_mul(o).unwrap(), one, rates));
            let extra = || x.undo_plastic().unwrap().checked_mul(o).unwrap().0[0][0];
            let zero = tape.iter().all(|r| r % 2 == 0) && extra() % 2 == 0;
            assert_eq!(zero, mask == 0);
        }

        // Two normalized null points on the first axis, separated by two.
        let q = SixRegister([[2, 1, -2], [0; 3]]);
        let read = |x, u| scan(x, u, [0; 6]).map(|v| v.rem_euclid(4));
        assert_eq!(read(o, o), read(q, q));
        assert_eq!(read(o, plus(o, o)), read(q, plus(q, q)));
        assert_eq!(read(o, plus(o, o))[0], 0);
        assert_eq!(read(q, plus(q, o))[0], 2);
    }

    #[test]
    fn a_closed_walk_recovers_the_entry_for_a_different_command() {
        let mut rows = read_matrix(walk);
        let image = IntegerImage::new(rows).unwrap();
        assert_eq!(morph::determinant_in_place(&mut rows), Some(-66_125));

        let entry = SixRegister([[3, 1, 4], [1, 5, 9]]);
        let mut tape = walk(entry);
        assert_eq!(tape, [55, 65, 69, 122, 125, 80]);
        let [a, b, c, d, e, f] = image.lift(tape).unwrap().map(|x| i64::try_from(x).unwrap());
        let mut resumed = SixRegister([[a, b, c], [d, e, f]]);
        assert_eq!(resumed, entry);
        for _ in 0..3 {
            resumed = step(resumed, true, true, false).unwrap();
        }
        assert_eq!(resumed.total_trace(), -18);

        tape[5] += 1;
        assert_eq!(image.lift(tape), Err(LiftError::NotInImage));
        // A determinant multiple of any unit vector is in the image, but
        // solving the reduced rows can still exceed the arithmetic width.
        let huge = i128::MAX / 66_125 * 66_125;
        assert_eq!(image.lift([huge, 0, 0, 0, 0, 0]), Err(LiftError::Overflow));
    }

    #[test]
    fn the_second_walk_read_separates_a_permanent_mixed_collision_mod_seven() {
        let zero = SixRegister([[0; 3]; 2]);
        let hidden = SixRegister([[3, 0, 1], [-1, -2, 1]]);
        let tape = readings(hidden, true, true, 1);
        assert_eq!(tape, [21, 0, 0, 42, 0, 98]);
        // θ⁶ = 1 − θ − θ² + 4θ³ + 3θ⁴ propagates these six zeros mod 7.
        assert_eq!(tape.map(|v| v % 7), readings(zero, true, true, 1));
        let loop_tape = walk(hidden);
        assert_eq!((walk(zero)[1], loop_tape[1]), (0, 5));
        let selected = [1, 2, 5].map(|i| loop_tape[i]);
        let distance = |coefficients: &[i128], change: i128, modulus| {
            coefficients
                .iter()
                .map(|&x| {
                    let r = (change * x).rem_euclid(modulus);
                    r.min(modulus - r)
                })
                .max()
                .unwrap()
        };
        for change in 1..7 {
            // Radius one balls are disjoint; radius two balls overlap.
            assert_eq!(distance(&selected, change, 7), 3);
            assert!(distance(&tape[..1], change, 49) >= 7);
        }
    }

    // Signed readings in acquisition order. The loop visits the second row
    // backwards; the mixed checks are shifts of the surviving trace laws.
    fn loop_checks([a, b, c, f, e, d]: [i128; 6]) -> [i128; 5] {
        [
            (a - 2 * d).rem_euclid(5),
            (b - 2 * e).rem_euclid(5),
            (c - 2 * f).rem_euclid(5),
            (7 * a + 10 * b + c).rem_euclid(23),
            (7 * d + 10 * e + f).rem_euclid(23),
        ]
    }

    fn mixed_checks([a, b, c, d, e, f]: [i128; 6]) -> [i128; 6] {
        [
            (-2 * a + b + d).rem_euclid(5),
            (-2 * b + c + e).rem_euclid(5),
            (-2 * c + d + f).rem_euclid(5),
            (3 * a - b - 10 * c + 10 * d + e).rem_euclid(23),
            (3 * b - c - 10 * d + 10 * e + f).rem_euclid(23),
            (-4 * a - b + c + d - 2 * e + f).rem_euclid(7),
        ]
    }

    fn check_repairs<const N: usize>(
        read: fn(SixRegister) -> [i128; 6],
        checks: fn([i128; 6]) -> [i128; N],
        radius: i128,
        collisions: [(usize, i128); 2],
        next: fn(SixRegister) -> i128,
        expected: i128,
    ) {
        let image = IntegerImage::new(read_matrix(read)).unwrap();
        for i in 0..6 {
            assert_eq!(checks(read(basis(i))), [0; N]);
        }
        let lift = |tape| {
            let [a, b, c, d, e, f] = image.lift(tape).unwrap().map(|x| i64::try_from(x).unwrap());
            SixRegister([[a, b, c], [d, e, f]])
        };

        // Index only the error, not the source. Zero has no location.
        let mut corrections = std::collections::BTreeMap::new();
        corrections.insert([0; N], (0, 0));
        for slot in 0..6 {
            for size in 1..=radius {
                for error in [-size, size] {
                    let mut impulse = [0; 6];
                    impulse[slot] = error;
                    assert!(corrections.insert(checks(impulse), (slot, error)).is_none());
                }
            }
        }
        let entry = SixRegister([[3, 1, 4], [1, 5, 9]]);
        let clean = read(entry);
        for &(slot, error) in corrections.values() {
            let mut tape = clean;
            tape[slot] += error;
            if error != 0 {
                assert_eq!(image.lift(tape), Err(LiftError::NotInImage));
            }
            let (i, correction) = corrections[&checks(tape)];
            tape[i] -= correction;
            assert_eq!(lift(tape), entry);
        }

        // At radius + 1 the same damaged tape has two exact integer sources.
        let [(i, a), (j, b)] = collisions;
        assert_eq!(a.abs().max(b.abs()), radius + 1);
        let mut damaged = [0; 6];
        damaged[i] = a;
        let mut other = damaged;
        other[j] -= b;
        assert_eq!(checks(other), [0; N]);
        let first = lift([0; 6]);
        let second = lift(other);
        assert_eq!(read(first), [0; 6]);
        assert_eq!(read(second), other);
        assert_eq!(next(first), 0);
        assert_eq!(next(second), expected);
    }

    #[test]
    fn one_signed_trace_error_has_a_sharp_radius_for_each_walk() {
        check_repairs(
            walk,
            loop_checks,
            14,
            [(1, 15), (0, 5)],
            |x| x.total_trace(),
            -5,
        );
        check_repairs(
            |x| readings(x, true, true, 1),
            mixed_checks,
            114,
            [(2, 115), (3, 115)],
            |x| readings(step(x, true, true, true).unwrap(), true, true, 1)[5],
            -575,
        );
    }
}

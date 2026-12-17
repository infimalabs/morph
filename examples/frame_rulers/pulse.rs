use morph::{experimental::frame::SixRegister, ring};

const ZERO: SixRegister = SixRegister([[0; 3]; 2]);
const ONE: SixRegister = SixRegister([[1, 0, 0], [0; 3]]);
const START: SixRegister = SixRegister([[3, -2, 4], [1, -3, 2]]);

#[derive(Clone, Copy)]
enum Step {
    Golden,
    Ungolden,
    Plastic,
    Unplastic,
    Add,
    Subtract,
}
use Step::*;

// Execution order, right to left in [P, [G, T]] and [G, [P, T]].
const PLASTIC_OUTSIDE: [Step; 10] = [
    Ungolden, Subtract, Golden, Add, Unplastic, Subtract, Ungolden, Add, Golden, Plastic,
];
const GOLDEN_OUTSIDE: [Step; 10] = [
    Unplastic, Subtract, Plastic, Add, Ungolden, Subtract, Unplastic, Add, Plastic, Golden,
];

fn run(
    mut x: SixRegister,
    pulse: SixRegister,
    (golden, plastic): (usize, usize),
    word: &[Step],
) -> SixRegister {
    for &step in word {
        x = match step {
            Golden | Ungolden => {
                for _ in 0..golden {
                    x = match step {
                        Golden => x.golden_step(),
                        _ => x.undo_golden(),
                    }
                    .unwrap();
                }
                x
            }
            Plastic | Unplastic => {
                for _ in 0..plastic {
                    x = match step {
                        Plastic => x.plastic_step(),
                        _ => x.undo_plastic(),
                    }
                    .unwrap();
                }
                x
            }
            Add | Subtract => {
                for (row, change) in x.0.iter_mut().zip(pulse.0) {
                    for (slot, value) in row.iter_mut().zip(change) {
                        *slot = match step {
                            Add => slot.strict_add(value),
                            _ => slot.strict_sub(value),
                        };
                    }
                }
                x
            }
        };
    }
    x
}

// First undo multiplication by φ−1, then solve each plastic row.
fn pulse_for_four(delta: SixRegister) -> Option<SixRegister> {
    let mut pulse = [[0; 3]; 2];
    for (row, [u, v, w]) in pulse.iter_mut().zip(delta.golden_step()?.0) {
        let [u, v, w] = [u, v, w].map(i128::from);
        let n = v - 2 * u + 2 * w;
        if n % 5 != 0 {
            return None;
        }
        let a = n / 5;
        *row = [
            i64::try_from(a).ok()?,
            i64::try_from(w - a).ok()?,
            i64::try_from(u - w + 2 * a).ok()?,
        ];
    }
    Some(SixRegister(pulse))
}

#[test]
fn mixed_hidden_constant() {
    fn gcd(mut x: i64, mut y: i64) -> i64 {
        while y != 0 {
            (x, y) = (y, x % y);
        }
        x
    }
    let read = |x: SixRegister, m| {
        let [[_, b, c], [d, e, f]] = x.0;
        [b, c, d, e, f].map(|x| x.rem_euclid(m))
    };
    let other = run(START, ONE, (0, 0), &[Add]);
    let mut power = ONE;
    let mut pair = [START, other];
    for tick in 1..=21 {
        let middle = pair.map(|x| x.golden_step().unwrap());
        pair = middle.map(|x| x.plastic_step().unwrap());
        power = power.golden_step().unwrap().plastic_step().unwrap();
        let [[_, b, c], [d, e, f]] = power.0;
        let common = [b, c, d, e, f].into_iter().fold(0, gcd);
        if tick <= 16 {
            assert_eq!(common, if tick == 16 { 7 } else { 1 });
        }
        assert_eq!(common % 2 == 0, tick == 21);
        if tick == 1 {
            let [[a, _, c], [d, _, f]] = START.0;
            assert_eq!(pair[0].0[1][1] - c - d - f, a);
        }
        if tick == 16 || tick == 21 {
            let m = if tick == 16 { 7 } else { 2 };
            assert_eq!(read(START, m), read(other, m));
            assert_ne!(read(middle[0], m), read(middle[1], m));
            assert_eq!(read(pair[0], m), read(pair[1], m));
            assert_eq!(pair[1].0[0][0] - pair[0].0[0][0], power.0[0][0]);
            assert_eq!(power.0[0][0] % m, if tick == 16 { 2 } else { 1 });
        }
    }
}

#[test]
fn mixed_hidden_constant_or_any_binary_line() {
    // Each nonzero binary vector generates a different hidden line.
    let joint = |x: SixRegister| x.plastic_step().unwrap().golden_step().unwrap();
    for bits in 1_i64..64 {
        let mut start = ZERO;
        for (i, v) in start.0.iter_mut().flatten().enumerate() {
            *v = (bits >> i) & 1;
        }
        let mut x = start;
        for tick in 1..=21 {
            x = joint(x);
            let parity = x.0.map(|row| row.map(|v| v & 1));
            assert_eq!(parity == start.0, tick == 21);
        }
        // At the return, the next bit is neither zero nor the old line.
        let mut change = ZERO;
        for (row, (to, from)) in change.0.iter_mut().zip(x.0.into_iter().zip(start.0)) {
            *row = std::array::from_fn(|i| ((to[i] - from[i]) / 2) & 1);
        }
        assert_ne!(change, ZERO);
        assert_ne!(change, start);
    }
    // Unlike every binary line, one line is invisible from the start mod five.
    let k = SixRegister([[-3, 3, -1], [1, -1, 2]]);
    let reduce = |x: SixRegister| x.0.map(|row| row.map(|v| v.rem_euclid(5)));
    assert_eq!(reduce(joint(k)), reduce(k));
}

#[test]
fn mixed_signed_edit() {
    assert_eq!(run(START, ZERO, (1, 1), &PLASTIC_OUTSIDE), START);
    assert_eq!(
        run(START, ONE, (1, 1), &[Unplastic, Ungolden, Plastic, Golden]),
        START
    );
    for word in [
        [Subtract, Ungolden, Add, Golden],
        [Subtract, Unplastic, Add, Plastic],
    ] {
        assert_eq!(run(ZERO, ONE, (1, 1), &word).0[1][1], 0);
    }

    let delta = SixRegister([[1, -1, 0], [-1, 1, 0]]);
    let negative = SixRegister([[-1, 0, 0], [0; 3]]);
    for word in [&PLASTIC_OUTSIDE, &GOLDEN_OUTSIDE] {
        assert_eq!(
            run(START, ONE, (1, 1), word),
            run(START, delta, (1, 1), &[Add])
        );
        assert_eq!(
            run(START, negative, (1, 1), word),
            run(START, delta, (1, 1), &[Subtract])
        );
    }
    // φρ⁴ is the inverse of the one-tick loop's multiplier.
    let pulse = run(ONE, ZERO, (1, 4), &[Plastic, Golden]);
    assert_eq!(
        run(START, pulse, (1, 1), &PLASTIC_OUTSIDE),
        run(START, ONE, (1, 1), &[Add])
    );
}

#[test]
fn four_tick_edit_image() {
    assert_eq!(ring::Plastic([-1, 1, 1]).norm(), Some(5));
    for i in 0..2 {
        for j in 0..3 {
            let mut a = ZERO;
            a.0[i][j] = 1;
            let delta = run(ZERO, a, (1, 4), &PLASTIC_OUTSIDE);
            assert_eq!(delta, run(ZERO, a, (1, 4), &GOLDEN_OUTSIDE));
            for [u, v, w] in delta.0 {
                assert_eq!((u + 2 * v - w).rem_euclid(5), 0);
            }
            assert_eq!(pulse_for_four(delta), Some(a));
        }
    }
    assert_eq!(pulse_for_four(ONE), None);
    assert_eq!(pulse_for_four(SixRegister([[0; 3], [1, 0, 0]])), None);

    let five = SixRegister([[5, 0, 0], [0; 3]]);
    let pulse = pulse_for_four(five).unwrap();
    assert_eq!(pulse, SixRegister([[0; 3], [-2, 2, 1]]));
    assert_eq!(
        run(START, pulse, (1, 4), &PLASTIC_OUTSIDE),
        run(START, five, (1, 4), &[Add])
    );
}

fn tag_and_phase(SixRegister([[a, b, c], [d, e, f]]): SixRegister) -> (i64, i64) {
    let phase = (d + 2 * e + 4 * f).rem_euclid(5);
    ((a + 2 * b + 4 * c + 3 * phase).rem_euclid(5), phase)
}

#[test]
fn paired_strides_restrict_writes_even_when_each_axis_offers_one() {
    let specialize = |x| tag_and_phase(x).0;
    for strides in [(4, 1), (1, 4)] {
        for i in 0..2 {
            for j in 0..3 {
                let mut pulse = ZERO;
                pulse.0[i][j] = 1;
                assert_eq!(
                    specialize(run(START, pulse, strides, &PLASTIC_OUTSIDE)),
                    specialize(START)
                );
            }
        }
    }

    let target = SixRegister([[0, 1, 0], [1, 0, 0]]); // ρ + φ
    assert_eq!(specialize(target), 0);
    assert_eq!(pulse_for_four(target), None); // ρ→2 leaves a nonzero row.
    let SixRegister([a, b]) = target;
    assert!(a.into_iter().zip(b).any(|(a, b)| (a + 3 * b) % 5 != 0));

    let rho_plus_three = SixRegister([[3, 1, 0], [0; 3]]);
    let plastic_four = pulse_for_four(rho_plus_three).unwrap();
    let golden_four = SixRegister([[0, 3, 3], [0, -2, -2]]);
    let after_first = run(START, plastic_four, (1, 4), &PLASTIC_OUTSIDE);
    assert_eq!(after_first, run(START, rho_plus_three, (1, 1), &[Add]));
    let end = run(after_first, golden_four, (4, 1), &PLASTIC_OUTSIDE);
    assert_eq!(end, run(START, target, (1, 1), &[Add]));
    let reversed = run(START, golden_four, (4, 1), &GOLDEN_OUTSIDE);
    assert_eq!(end, run(reversed, plastic_four, (1, 4), &GOLDEN_OUTSIDE));

    let plus_one = run(START, ONE, (1, 1), &[Add]);
    assert_ne!(specialize(plus_one), specialize(START));
    let pulse = run(ONE, ZERO, (1, 4), &[Plastic, Golden]); // φρ⁴
    assert_eq!(run(START, pulse, (1, 1), &PLASTIC_OUTSIDE), plus_one);
}

#[test]
fn conserved_tag_moves_and_closed_writes_can_fake_its_phase() {
    let joint = |x| run(x, ZERO, (1, 1), &[Golden, Plastic]);
    let modulo = |SixRegister(rows)| SixRegister(rows.map(|row| row.map(|v| v.rem_euclid(5))));
    let z = SixRegister([[0, -5, 5], [1, 4, -3]]);
    let k = SixRegister([[-3, 3, -1], [1, -1, 2]]);
    let five = SixRegister([[5, 0, 0], [0; 3]]);
    assert_eq!(joint(z), run(z, k, (1, 1), &[Add]));
    assert_eq!(joint(k), run(k, five, (1, 1), &[Add]));

    let (mut exact, mut predicted) = (z, modulo(z));
    for t in 0..=5 {
        assert_eq!(modulo(exact), predicted);
        assert_eq!(modulo(exact) == modulo(z), t % 5 == 0);
        assert_eq!(tag_and_phase(exact), (1, (2 + 2 * t) % 5));
        if t != 5 {
            exact = joint(exact);
            predicted = modulo(run(predicted, k, (1, 1), &[Add]));
        }
    }
    assert_ne!(exact, z);

    let mut fixed = 0;
    for mut n in 0..5_i64.pow(6) {
        let state = SixRegister(std::array::from_fn(|_| {
            std::array::from_fn(|_| {
                let digit = n % 5;
                n /= 5;
                digit
            })
        }));
        if modulo(joint(state)) == state {
            assert_eq!(tag_and_phase(state).0, 0);
            fixed += 1;
        }
    }
    assert_eq!(fixed, 5);

    let diagonal = |x, a| {
        run(
            x,
            a,
            (1, 1),
            &[Subtract, Ungolden, Unplastic, Add, Plastic, Golden],
        )
    };
    let fake = diagonal(z, ONE);
    assert_eq!(tag_and_phase(fake), tag_and_phase(joint(z)));
    assert_ne!(modulo(fake), modulo(joint(z)));

    let admitted = diagonal(ZERO, ONE); // θ−1, so its tag is zero.
    assert_eq!(tag_and_phase(admitted), (0, 2));
    let edited = diagonal(z, admitted);
    assert_ne!(modulo(edited), modulo(z));
    assert_eq!(tag_and_phase(edited), tag_and_phase(z));
    for strides in [(4, 1), (1, 4)] {
        let edited = run(z, admitted, strides, &PLASTIC_OUTSIDE);
        assert_eq!(tag_and_phase(edited), tag_and_phase(z));
    }
}

//! A bounded integral-unit search; a multiplicative certificate excludes all powers.

use super::{HIDDEN, ONE, Six, ZERO, exact, small};

fn golden_sum(x: Six) -> Six {
    let [a, b] = x.golden_trace();
    Six([[a, 0, 0], [b, 0, 0]])
}

fn plastic_sum(x: Six) -> Six {
    Six([x.plastic_trace(), [0; 3]])
}

// Relative conjugate products from the first two/three sums of powers.
pub(super) fn norms(x: Six, square: Six, cube: Six) -> (Six, Six) {
    let p = plastic_sum(x);
    let into_plastic = exact(p.mul(p).sub(plastic_sum(square)), 2).unwrap();
    let g = golden_sum(x);
    let one = g.mul(g).mul(g);
    let two = g.mul(golden_sum(square));
    let three = golden_sum(cube);
    let into_golden = exact(one.sub(two).sub(two).sub(two).add(three).add(three), 6).unwrap();
    (into_golden, into_plastic)
}

// W = (ρ + φρ²)³/φ². Both relative norms are one.
const W: Six = Six([[5, 2, 0], [0, 4, 4]]);

fn conjugate(x: Six) -> Six {
    plastic_sum(x).sub(x)
}

fn quadratic(x: Six) -> Six {
    x.mul(conjugate(x))
}

// Keep W^k for the accepted low bits of k and square the next jump.
// Only the low word of a product is needed, including at width 64.
fn spiral(mask: u64, take: impl Fn(Six, u64) -> bool) -> (u64, Six) {
    let mul = |x: Six, y| {
        let z = x.product(y, i128::wrapping_add, i128::wrapping_mul);
        Six(z.0.map(|r| r.map(|v| v & i128::from(mask))))
    };
    let (mut k, mut x, mut jump) = (0, ONE, W);
    for i in 1..mask.count_ones() {
        if i > 1 {
            jump = mul(jump, jump);
        }
        let bit = 1 << (i - 1);
        if take(x, bit) {
            k |= bit;
            x = mul(x, jump);
        }
    }
    (k, x)
}

pub(super) fn spiral_mark(k: i64, mask: u64) -> Six {
    spiral(mask, |_, bit| k as u64 & bit != 0).1
}

pub(super) fn open_spiral([a, b]: [u64; 2], mask: u64) -> Option<(u64, u64)> {
    // Both references have P = 1. The difference is a linear reading
    // of W^k; changing bit i of k first changes bit i+1 of this reading.
    let delta = b.wrapping_sub(a);
    if delta & 1 != 0 {
        return None;
    }
    let change = super::observe::TURN.sub(ONE);
    let (k, x) = spiral(mask, |x, bit| {
        let predicted = x.mul(change).plastic_trace()[0] as u64;
        (predicted ^ delta) & (bit << 1) != 0
    });
    let base = 2 + x.plastic_trace()[0];
    Some((k, a.wrapping_sub(base as u64) & mask))
}

#[test]
fn spiral_recovery_needs_one_change_of_reference_not_a_round_trip() {
    // Direct quadratic reports on successive powers, not the decoder's
    // linear contrast or its repeated squaring. Test every byte phase.
    let reduce = |x: Six| Six(x.0.map(|r| r.map(|v| v & 255)));
    let mut x = ONE;
    for k in 0..128 {
        let read = |y| (quadratic(y).part(0) + 251) as u64 & 255;
        let a = read(ONE.add(x));
        let moved = super::observe::TURN.mul(x);
        let b = read(ONE.add(moved));
        assert_eq!(open_spiral([a, b], 255), Some((k, 251)));
        assert_eq!(read(super::observe::TURN.add(moved)), a);
        assert_eq!(moved.mul(conjugate(super::observe::TURN)), x);
        x = reduce(x.mul(W));
    }
    assert_eq!(x, ONE);

    // All 64 reference parities, with a step of W before the second read.
    for bits in 0_i128..64 {
        let r = Six(std::array::from_fn(|i| {
            std::array::from_fn(|j| (bits >> (3 * i + j)) & 1)
        }));
        let mut seen = [false; 256];
        for _ in 0..128 {
            let first = quadratic(x.add(ONE)).part(0);
            x = reduce(x.mul(W));
            let delta = quadratic(x.add(r)).part(0) - first;
            seen[delta as u8 as usize] = true;
        }
        assert_eq!(
            seen.into_iter().filter(|&v| v).count() == 128,
            bits >> 4 == 2
        );
    }

    // A held reference may get the best possible six bits per byte, but
    // however many W turns we buy the last bit never reaches the contrast.
    let fixed = Six([[0; 3], [0, 1, 0]]); // φρ
    let opposite = Six([[1, 128, 128], [0; 3]]); // W^64 mod 256
    let mut seen = [false; 256];
    let mut previous = quadratic(ONE.add(fixed)).part(0);
    for _ in 0..128 {
        x = reduce(x.mul(W));
        let next = quadratic(x.add(fixed)).part(0);
        let other = quadratic(x.mul(opposite).add(fixed)).part(0);
        assert_eq!((next - other) as u8, 128);
        seen[(next - previous) as u8 as usize] = true;
        previous = next;
    }
    assert_eq!(seen.into_iter().filter(|&v| v).count(), 64);
}

// Read the mark alone, then against the same unit before and after W.
pub(super) fn echo(x: Six) -> [[i128; 3]; 3] {
    [x, ONE.add(x), ONE.add(W.mul(x))].map(|v| quadratic(v).0[0])
}

pub(super) fn open_echo(report: [[i128; 3]; 3]) -> Option<Six> {
    // For i32 slots |WX+1| < 2^38 per slot, and the quadratic costs
    // at most 15 products with the conjugate (at most twice as wide).
    if report.iter().flatten().any(|n| n.unsigned_abs() >= 1 << 81) {
        return None;
    }
    let [base, first, next] = report.map(|r| Six([r, [0; 3]]));
    let common = base.add(ONE);
    let delta = next.sub(common).sub(conjugate(W).mul(first.sub(common)));
    // (W − W⁻¹)⁻¹ = (2φ − 1)(ρ − 1)/20.
    let x = exact(delta.mul(Six([[1, -1, 0], [-2, 2, 0]])), 20)?;
    if x.0.iter().flatten().any(|&n| i32::try_from(n).is_err()) {
        return None;
    }
    // The differences alone would accept a common bias on all three reads.
    (quadratic(x) == base).then_some(x)
}

#[test]
fn joint_norm_motion_needs_a_held_reference() {
    let both = |x: Six| {
        let square = x.mul(x);
        norms(x, square, square.mul(x))
    };
    let v = Six([[0, 1, 0], [0, 0, 1]]);
    assert_eq!(v.mul(v).mul(v), W.step(super::Golden).step(super::Golden));
    let back = conjugate(W);
    assert_eq!(W.mul(back), ONE);
    let mut x = ONE;
    for _ in 0..6 {
        x = x.mul(W);
        let y = conjugate(x);
        assert_ne!(x, y);
        assert_eq!(both(x), (ONE, ONE));
        assert_eq!(both(y), (ONE, ONE));
        assert_eq!(both(x.add(ONE)), both(y.add(ONE)));
        // Moving the reference too cannot separate this pair.
        assert_eq!(both(W.mul(x.add(ONE))), both(W.mul(y.add(ONE))));
        assert_ne!(echo(x)[2], echo(y)[2]);
        for mark in [x, y] {
            assert_eq!(open_echo(echo(mark)), Some(mark));
        }
    }
}

#[test]
fn joint_norm_echo_checks_the_baseline_and_the_input_box() {
    for x in (0..729)
        .map(small)
        .chain([Six([[i32::MIN.into(); 3], [i32::MAX.into(); 3]])])
    {
        let tape = echo(x);
        assert_eq!(open_echo(tape), Some(x));
        let biased = tape.map(|[a, b, c]| [a + 1, b, c]);
        assert_eq!(open_echo(biased), None);
    }
    assert_eq!(open_echo(echo(Six::whole(1 << 31))), None);
    assert_eq!(open_echo([[i128::MIN; 3]; 3]), None);
}

// For a product of powers of golden and plastic these two terms agree up to sign.
// Their quotient is multiplicative in the real field, whose only torsion is ±1.
fn certificate(x: Six) -> (Six, Six) {
    let square = x.mul(x);
    let cube = square.mul(x);
    let (g, p) = norms(x, square, cube);
    (cube.mul(cube), g.mul(g).mul(p.mul(p).mul(p)))
}

pub(super) fn print() {
    println!(
        "Search: u = φ+a+bρ+cρ², checking each coefficient in order 0,−1,+1; inverse candidates have all six entries in −1..1. Stop on the first certified independent pair."
    );
    for c in [0, -1, 1] {
        for b in [0, -1, 1] {
            for a in [0, -1, 1] {
                let u = Six([[a, b, c], [1, 0, 0]]);
                let (left, right) = certificate(u);
                if left == right || left == ZERO.sub(right) {
                    continue;
                }
                let Some(v) = (0..729).map(small).find(|&v| u.mul(v) == ONE) else {
                    continue;
                };
                println!("u={u}, inverse={v}; product={}", u.mul(v));
                println!("u^6 = {left}; N_g(u)^2 N_p(u)^3 = {right}; unequal even up to sign.");
                for (name, x) in [("one", ONE), ("blind h", HIDDEN[0]), ("blind k", HIDDEN[1])] {
                    let y = x.mul(u);
                    println!(
                        "  {name}: golden {:?} -> {:?}; plastic {:?} -> {:?}; moved state {y}",
                        x.golden_trace(),
                        y.golden_trace(),
                        x.plastic_trace(),
                        y.plastic_trace()
                    );
                }
                println!(
                    "Readings above are integer trace numerators; golden means divide by 3, plastic means by 2."
                );
                return;
            }
        }
    }
    println!("No independent unit and inverse found within both stated boxes.");
}

#[test]
fn cubic_selects_the_second_quadratic_reading() {
    use super::{GOLDEN, PLASTIC, Ungolden};

    fn read(x: Six) -> (Six, Six) {
        let square = x.mul(x);
        norms(x, square, square.mul(x))
    }

    fn choose(g: Six) -> Six {
        let [[a, _, _], [b, _, _]] = g.0;
        if b * (2 * a + b) > 0 { ONE } else { GOLDEN }
    }

    // Promised exact squares in these bounded fixtures. Either sign suffices.
    fn root(square: Six) -> Six {
        if square == ZERO {
            return ZERO;
        }
        if let Some(reduced) = exact(square, 9) {
            return root(reduced).mul(Six::whole(3));
        }
        let mut x = ZERO;
        let mut place = 1;
        while x.mul(x) != square {
            x = (0..27)
                .map(|i| x.add(Six([small(i).0[0].map(|d| d * place), [0; 3]])))
                .find(|y| exact(y.mul(*y).sub(square), 3 * place).is_some())
                .unwrap();
            place *= 3;
        }
        x
    }

    fn recover(p: Six, h: Six, shifted: Six) -> Six {
        let sign = if h == ONE { 1 } else { -1 };
        let q = exact(p, sign).unwrap();
        let t = exact(shifted.sub(p), sign).unwrap().sub(ONE);
        let b = root(exact(t.mul(t).sub(q.mul(Six::whole(4))), 5).unwrap());
        let delta = GOLDEN.add(GOLDEN).sub(ONE).mul(b);
        let first = h.mul(exact(t.add(delta), 2).unwrap());
        if choose(read(first).0) == h {
            first
        } else {
            h.mul(exact(t.sub(delta), 2).unwrap())
        }
    }

    let d = PLASTIC.mul(GOLDEN.sub(PLASTIC));
    let inverse = d.mul(d).mul(d).step(Ungolden);
    let w = plastic_sum(inverse).sub(inverse);
    assert_eq!(w.mul(inverse), ONE);
    assert_eq!(read(w), (ONE, ONE));
    for (s, t) in [(ZERO, ONE), (ZERO, GOLDEN), (GOLDEN, PLASTIC)] {
        let [x, y] = [w, inverse].map(|v| t.sub(s).mul(v).sub(s));
        assert_ne!(x, y);
        for offset in [s, t] {
            assert_eq!(read(x.add(offset)), read(y.add(offset)));
        }
    }
    let extra = [w, inverse, w.mul(Six::whole(9))];
    for x in (0..729).map(small).chain(extra) {
        let (g, p) = read(x);
        let h = choose(g);
        assert_eq!(recover(p, h, read(x.add(h)).1), x);

        // Independent fixed schedule: differences return the two linear rows.
        let t = read(x.add(ONE)).1.sub(p).sub(ONE);
        let u = read(x.add(GOLDEN)).1.sub(p).add(ONE);
        let a = exact(t.add(t).add(u), 5).unwrap();
        let b = exact(t.sub(u).sub(u), 5).unwrap();
        assert_eq!(a.add(GOLDEN.mul(b)), x);
    }

    // In the real extension the two complex factors can swap independently.
    for offset in [0, 1] {
        let read_split = |(z, w): (i32, i32)| {
            let (x, y) = (2 + offset, 1 + offset);
            let cubic = [x * (offset * offset + z * z), y * (offset * offset + w * w)];
            let quadratic = [x * y, offset * offset - z * w, offset * (z + w)];
            (cubic, quadratic)
        };
        assert_eq!(read_split((1, -1)), read_split((-1, 1)));
    }
}

#[cfg(all(test, feature = "experimental"))]
#[test]
fn balanced_grid_distinguishes_new_inputs_from_new_coordinates() {
    use morph::experimental::frame::SixRegister;

    let one = SixRegister([[1, 0, 0], [0; 3]]);
    let shift = one.undo_plastic().unwrap().undo_plastic().unwrap();
    let unshift = shift.checked_inverse().unwrap();
    let encode = |x: SixRegister| x.checked_mul(unshift).unwrap();
    let decode = |x: SixRegister| x.checked_mul(shift).unwrap();
    for bits in 0_i64..64 {
        let row = |i: usize| std::array::from_fn(|j| 1 - 2 * ((bits >> (i + j)) & 1));
        let x = SixRegister([row(0), row(3)]);
        let mut balanced = encode(one);
        let mut fixed = encode(one);
        let mut original = one;
        let changed = x.undo_plastic().unwrap().undo_plastic().unwrap();
        let factor = Six(changed.0.map(|r| r.map(i128::from)));
        let same = x.plastic_step().unwrap().plastic_step().unwrap();
        let mut wide = ONE;
        for n in 1..=22 {
            // Coordinates of the product are u times the coordinate product.
            balanced = balanced.checked_mul(changed).unwrap();
            wide = wide.mul(factor);
            let expected = wide.step(super::Plastic).step(super::Plastic);
            assert_eq!(Six(balanced.0.map(|r| r.map(i128::from))), expected);
            if n <= 15 {
                original = original.checked_mul(x).unwrap();
                fixed = fixed.checked_mul(decode(same)).unwrap();
                assert_eq!(decode(fixed), original);
            }
        }
    }
    let positive = SixRegister([[1; 3]; 2]);
    let alternating = SixRegister([[1, -1, 1]; 2]);
    let old = (0..20).try_fold(one, |x, _| x.checked_mul(positive));
    let new = (0..23).try_fold(encode(one), |x, _| x.checked_mul(decode(alternating)));
    assert_eq!((old, new), (None, None));
}

#[cfg(all(test, feature = "experimental"))]
#[test]
fn mixed_inverse_recovers_the_cut_gap_without_a_step_history() {
    use morph::experimental::frame::SixRegister;

    let one = SixRegister([[1, 0, 0], [0; 3]]);
    let gap = SixRegister([[0, 0, 1], [-1, 0, 0]]);
    let zoom = gap.checked_inverse().unwrap();
    assert_eq!(zoom, SixRegister([[1, 1, 0], [0, 1, 1]]));

    // Transpose the tower: three golden pairs instead of two plastic rows.
    // Compare all small inputs, including nonunits, without wrapped arithmetic.
    let narrow = |v: Six| SixRegister(v.0.map(|row| row.map(|n| i64::try_from(n).unwrap())));
    for i in 0..729 {
        let x = small(i);
        let square = x.mul(x);
        let (g, _) = norms(x, square, square.mul(x));
        let [[u, _, _], [v, _, _]] = g.0;
        let det = u * (u + v) - v * v;
        let inverse = narrow(x).checked_inverse();
        if det.abs() == 1 {
            let trace = golden_sum(x);
            let pairs = exact(trace.mul(trace).sub(golden_sum(square)), 2).unwrap();
            let adj = square.sub(trace.mul(x)).add(pairs);
            let conjugate = Six([[u + v, 0, 0], [-v, 0, 0]]);
            let expected = exact(adj.mul(conjugate), det).unwrap();
            assert_eq!(inverse, Some(narrow(expected)));
        } else {
            assert_eq!(inverse, None);
        }
    }

    // A 64-bit first norm can fail in either direction, not the inverse.
    for (x, n, large) in [(super::GOLDEN, 40, 0), (super::PLASTIC, 90, 1)] {
        let value = (0..n).fold(ONE, |v, _| v.mul(x));
        let square = value.mul(value);
        let (g, p) = norms(value, square, square.mul(value));
        assert!([g, p][large].bits() > 63);
        assert_eq!([g, p][1 - large], ONE);
        let entry = narrow(value);
        let inverse = entry.checked_inverse().unwrap();
        assert_eq!(entry.checked_mul(inverse), Some(one));
    }

    let mut forward = one;
    let mut back = one;
    for _ in 0..91 {
        forward = forward.golden_step().unwrap();
        back = back.undo_golden().unwrap();
        assert_eq!(forward.checked_inverse(), Some(back));
        assert_eq!(back.checked_inverse(), Some(forward));
    }

    // The wide example can still hold zoom^29. Its inverse fits the library,
    // but cannot be inverted there again.
    let wide = |x: SixRegister| Six(x.0.map(|row| row.map(i128::from)));
    let mut power = ONE;
    let mut shrink = one;
    for _ in 0..29 {
        power = power.mul(wide(zoom));
        shrink = shrink.checked_mul(gap).unwrap();
        assert_eq!(power.mul(wide(shrink)), ONE);
        let inverse = shrink.checked_inverse();
        if power.bits() <= 63 {
            let x = inverse.unwrap();
            assert_eq!(wide(x), power);
            assert_eq!(x.checked_mul(shrink), Some(one));
            assert_eq!(shrink.checked_mul(x), Some(one));
        } else {
            assert_eq!(inverse, None);
        }
    }
    assert!(power.bits() > 63);
    // The last nonunit has sixth power one mod 2^64, but not over Z.
    for n in [0, 2, i64::MIN + 1] {
        assert_eq!(SixRegister([[n, 0, 0], [0; 3]]).checked_inverse(), None);
    }
}

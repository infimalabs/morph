//! Compare native pulse refinements on held receivers, not simulated hardware.
use super::register_walk::{SIGN, SIXTH, divide, read};

type Tape = [i64; 8]; // last possible arrival is tick 6, plus the delay control
const UNIT: Tape = [1, 0, 0, 0, 0, 0, 0, 0];

fn refine(mut tape: Tape, at: usize, p: i64) -> Tape {
    assert!(tape[at] > 0);
    tape[at] -= 1;
    for _ in 0..p {
        tape[at + 1] += 1;
    }
    tape[at + 3] += 1;
    tape
}

fn sign(tape: &Tape) -> i64 {
    read(tape, SIGN)[0]
}

fn sixth(tape: &Tape) -> [i64; 2] {
    let [u, v, ..] = read(tape, SIXTH);
    [u, v]
}

fn reverse(mut poly: Tape) -> Tape {
    let degree = poly.iter().rposition(|&c| c != 0).unwrap();
    poly[..=degree].reverse();
    poly
}

fn check_spectra(first: [Tape; 2], p: i64) {
    let bare = [1, -p, 0, -1];
    let reciprocal = [-1, 0, -p, 1];
    for law in [bare, reciprocal] {
        assert_ne!(read(&law, SIGN)[0], 0);
        assert_ne!(read(&law, SIXTH), [0; 4]);
    }
    for (tape, lag) in first.into_iter().zip([1, 3]) {
        let denominator = std::array::from_fn(|t| UNIT[t] - tape[t]);
        let mut expected = UNIT;
        expected[lag] = 1;
        for (denominator, cubic) in [(denominator, bare), (reverse(denominator), reciprocal)] {
            let cofactor = divide(denominator, &cubic);
            assert_eq!(cofactor, expected);
            let after_sign = divide(cofactor, SIGN);
            if lag == 1 {
                assert_eq!(after_sign, UNIT);
            } else {
                assert_eq!(divide(after_sign, SIXTH), UNIT);
            }
        }
    }
}

fn pulse_replay(p: i64) {
    let native = refine(UNIT, 0, p);
    assert_eq!(native, [0, p, 0, 1, 0, 0, 0, 0]);
    let first = [1, 3].map(|at| refine(native, at, p));
    let crossed = [2, 3].map(|at| refine(first[0], at, p));
    assert_eq!(first[0], [0, p - 1, p, 1, 1, 0, 0, 0]);
    assert_eq!(first[1], [0, p, 0, 0, p, 0, 1, 0]);
    assert_eq!(crossed[0], [0, p - 1, p - 1, p + 1, 1, 1, 0, 0]);
    assert_eq!(crossed[1], [0, p - 1, p, 0, p + 1, 0, 1, 0]);

    let discounted = [1, -p, 0, -1];
    for (pair, count) in [(first, 2 * p + 1), (crossed, 3 * p + 1)] {
        for tape in pair {
            assert!(tape.iter().all(|&n| n >= 0));
            assert_eq!(tape.iter().sum::<i64>(), count);
            let difference: Tape = std::array::from_fn(|t| tape[t] - UNIT[t]);
            divide(difference, &discounted);

            let mut delayed = [0; 8];
            delayed[1..].copy_from_slice(&tape[..7]);
            let [u, v] = sixth(&tape);
            assert_eq!(sign(&delayed), -sign(&tape));
            assert_eq!(sixth(&delayed), [-v, u + v]);
        }
    }

    let compare = |a: &Tape, b: &Tape| {
        let [au, av] = sixth(a);
        let [bu, bv] = sixth(b);
        (sign(a) - sign(b), [au - bu, av - bv])
    };
    assert_eq!(compare(&first[0], &first[0]), (0, [0, 0]));
    assert_eq!(first.each_ref().map(sign), [1, 1]);
    assert_eq!(first.each_ref().map(sixth), [[-p - 1, 2 * p - 2], [1, 0]]);
    assert_eq!(compare(&first[0], &first[1]), (0, [-p - 2, 2 * p - 2]));
    assert_eq!(crossed.each_ref().map(sign), [-p - 1, p + 3]);
    check_spectra(first, p);

    println!(
        "p={p}: first counts {}, sign {:?}, sixth-turn {:?}; crossed counts {}, sign {:?}",
        2 * p + 1,
        first.each_ref().map(sign),
        first.each_ref().map(sixth),
        3 * p + 1,
        crossed.each_ref().map(sign),
    );
}

fn reciprocal_replay(p: i64, endpoint: [i64; 3]) {
    let seed = [2, -1, 3];
    let next = |[a, b, c]: [i64; 3]| [b, c, a + p * c];
    let previous = |[a, b, c]: [i64; 3]| [c - p * b, a, b];
    let reciprocal = |[a, b, c]: [i64; 3]| [b, c, a - p * b];
    let reverse_words = |[a, b, c]: [i64; 3]| [c, b, a];
    let mut direct = (0..4).fold(seed, |state, _| next(state));
    assert_eq!(direct, endpoint);
    let mut mirror = reverse_words(direct);
    for _ in 0..4 {
        direct = previous(direct);
        mirror = reciprocal(mirror);
        assert_eq!(mirror, reverse_words(direct));
    }
    assert_eq!(direct, seed);
}

pub(super) fn report() {
    for (p, endpoint) in [(1, [4, 7, 12]), (2, [15, 33, 74])] {
        pulse_replay(p);
        reciprocal_replay(p, endpoint);
    }
    println!("First refined renewal factors: Φ₂ versus Φ₂Φ₆, retained by reversal.");
    println!(
        "Both integer seeds restored; for z>1 each positive delayed pulse already exceeds one."
    );
    super::pulse_trees::report();
}

#[test]
fn super_ratio_pulses_separate_fixed_reads_from_free_modes() {
    for p in [1, 2] {
        pulse_replay(p);
    }
}

#[test]
fn super_ratio_mirror_clock_restores_signed_seed() {
    reciprocal_replay(1, [4, 7, 12]);
    reciprocal_replay(2, [15, 33, 74]);
}

#[test]
fn golden_pair_schedules() {
    type State = [i64; 3];
    let gate = |s: &mut State, i: usize, j: usize| {
        (s[i], s[j]) = (s[j], s[i] + s[j]);
    };
    let basis = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
    let permutations = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    let permute = |s: State, p: [usize; 3]| p.map(|i| s[i]);
    for (k, native) in [
        morph::experimental::joining::short_next as fn(State) -> Option<State>,
        |[a, b, c]| Some([b, c, a + c]),
        |[a, b, c]| Some([b, c, a + 2 * c]),
    ]
    .into_iter()
    .enumerate()
    {
        let target = basis.map(|v| native(v).unwrap());
        let mut one_gate = false;
        for p in permutations {
            assert_ne!(basis.map(|v| permute(v, p)), target);
            for q in permutations {
                one_gate |= basis.map(|v| {
                    let mut s = permute(v, p);
                    gate(&mut s, 0, 1);
                    permute(s, q)
                }) == target;
            }
        }
        assert_eq!(one_gate, k < 2);
        for seed in basis.into_iter().chain([[2, -1, 3]]) {
            let (mut s, mut expected) = (seed, seed);
            for _ in 0..8 {
                match k {
                    0 => {
                        gate(&mut s, 0, 1);
                        s.swap(1, 2);
                    }
                    1 => {
                        gate(&mut s, 0, 2);
                        s.swap(0, 1);
                    }
                    _ => {
                        gate(&mut s, 0, 2);
                        gate(&mut s, 2, 0);
                        s.rotate_left(1);
                    }
                }
                expected = native(expected).unwrap();
                assert_eq!(s, expected);
            }
        }
    }
}

#[test]
fn golden_pair_schedules_on_a_line_price_the_intermediate_read() {
    // Each row is one physical register evaluated on all three basis inputs.
    type Row = [u8; 3];
    type Wires = [Row; 3];
    const INPUT: Wires = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];

    fn reaches(w: Wires, target: Wires, reads: Option<&[Row]>, left: usize) -> bool {
        if left == 0 {
            return w == target && reads.is_none_or(<[Row]>::is_empty);
        }
        for i in 0..2 {
            let mut swapped = w;
            swapped.swap(i, i + 1);
            if reaches(swapped, target, reads, left - 1) {
                return true;
            }
            for (src, dst) in [(i, i + 1), (i + 1, i)] {
                let mut next = swapped;
                next[dst] = std::array::from_fn(|k| w[src][k] + w[dst][k]);
                let rest = match reads {
                    None => None,
                    Some([head, tail @ ..]) if *head == next[0] => Some(tail),
                    Some(_) => continue,
                };
                if reaches(next, target, rest, left - 1) {
                    return true;
                }
            }
        }
        false
    }

    let [_, b, c] = INPUT;
    for (last, trace, costs) in [
        ([1, 1, 0], &[b][..], [2, 2]),
        ([1, 0, 1], &[c][..], [2, 4]),
        ([1, 0, 2], &[c, [1, 0, 2]][..], [4, 6]),
    ] {
        let shortest = |reads| (0..=6).find(|&n| reaches(INPUT, [b, c, last], reads, n));
        assert_eq!([shortest(None), shortest(Some(trace))], costs.map(Some));
    }
}

// Determinant of multiplication by a + b z + c z², reducing z³ = 1 − 2z.
// Its sign is the real sign since the other two factors are conjugate.
#[cfg(test)]
fn norm([a, b, c]: [i64; 3]) -> i128 {
    let [a, b, c] = [a, b, c].map(i128::from);
    let d = a - 2 * c;
    let e = c - 2 * b;
    a * (d * d - b * e) - c * (b * d - c * e) + b * (b * b - c * d)
}

#[test]
fn supersilver_reading_separates_three_slots_at_inverse_square_spacing() {
    // Every positive gap occurs in the difference cube. Group by first
    // admissible cap, then take prefix minima instead of rescanning.
    let difference = |x: [i64; 3], y: [i64; 3]| std::array::from_fn(|i| x[i] - y[i]);
    let mut best = [[1, 0, 0]; 65];
    for a in -64_i64..=64 {
        for b in -64_i64..=64 {
            for c in -64_i64..=64 {
                let gap = [a, b, c];
                let height = a.abs().max(b.abs()).max(c.abs()) as usize;
                let n = norm(gap);
                assert_eq!(n == 0, height == 0);
                if n > 0 && norm(difference(gap, best[height])) < 0 {
                    best[height] = gap;
                }
            }
        }
    }
    for i in 1..=64 {
        if norm(difference(best[i - 1], best[i])) < 0 {
            best[i] = best[i - 1];
        }
        let cap = i as i64;
        let [a, b, c] = best[i];
        // Compare B² Δ_B / C to 1 in the cubic ring: multiply the gap
        // by B²(9 − z + 5z²). This finite check is not the liminf proof.
        let ratio = [9 * a + 5 * b - c, -a - b + 7 * c, 5 * a - b - c].map(|x| x * cap * cap);
        assert!(norm(difference(ratio, [1, 0, 0])) > 0);
        assert_eq!(
            norm(difference(ratio.map(|x| 100 * x), [112, 0, 0])) < 0,
            i == 12
        );
        let scaled = best[i].map(|x| x * ((cap + 1).pow(3) - 1));
        assert!(norm(difference([cap; 3], scaled)) >= 0);
    }

    // The unit z⁶ is the closest pair at B = 4: (1, 0, 4) against (0, 4, 0).
    let power = (0..6).fold([1, 0, 0], |[a, b, c], _| [c, a - 2 * c, b]);
    assert_eq!(power, [1, -4, 4]);
    assert_eq!(best[4], power);
    assert_eq!(best[12], [-7, 10, 12]); // z⁹
    assert_eq!(norm(power).abs(), 1);
    // Truncating to six fractional bits puts both in bucket 116.
    for point in [[1, 0, 4], [0, 4, 0]] {
        let scaled = point.map(|x| x * 64);
        assert!(norm(difference(scaled, [116, 0, 0])) > 0);
        assert!(norm(difference([117, 0, 0], scaled)) > 0);
    }

    // A promised complete cut is no message: split every leaf before depth
    // n and the three remaining slots are forced to s^n = (2a + b, c, a).
    let mut forced = [1, 0, 0];
    for n in 0..=12 {
        let mut leaves = [0_i64; 16];
        leaves[0] = 1;
        for depth in 0..n {
            let split = std::mem::take(&mut leaves[depth]);
            leaves[depth + 1] += 2 * split;
            leaves[depth + 3] += split;
        }
        assert!(
            leaves
                .iter()
                .enumerate()
                .all(|(t, &c)| c == 0 || (n..n + 3).contains(&t))
        );
        assert_eq!(leaves[n..n + 3], forced);
        let [a, b, c] = forced;
        forced = [2 * a + b, c, a];
    }

    // First aliases: four slots by the law itself, five slots when the
    // pulse count is kept too, by (1 − z) times the law.
    let law = [1, -2, 0, -1];
    let [one, split] = [[1, 0, 0, 0, 0], [0, 2, 0, 1, 0]];
    let [left, right] = [[1, 0, 2, 0, 1], [0, 3, 0, 1, 0]];
    divide::<5>(std::array::from_fn(|t| split[t] - one[t]), &law);
    let quotient = divide::<5>(std::array::from_fn(|t| right[t] - left[t]), &law);
    assert_eq!(quotient, [-1, 1, 0, 0, 0]);
    assert_ne!(one.iter().sum::<i64>(), split.iter().sum());
    assert_eq!(left.iter().sum::<i64>(), right.iter().sum());
}

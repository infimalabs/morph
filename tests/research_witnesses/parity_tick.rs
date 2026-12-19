//! Compare the two times to discard on matrix units, not just on a fixed state.

const MODULUS: usize = 4;
const ROOTS: [[i32; 2]; MODULUS] = [[1, 0], [0, 1], [-1, 0], [0, -1]];
type Point<const N: usize> = [usize; N];
type Tick<const N: usize> = fn(Point<N>) -> Point<N>;

fn advance<const N: usize>(mut x: Point<N>, tick: Tick<N>, steps: usize) -> Point<N> {
    for _ in 0..steps {
        x = tick(x);
    }
    x
}

fn parity<const N: usize>(x: Point<N>) -> Point<N> {
    x.map(|digit| digit % 2)
}

// The retained label is parity(x). Store the discarded amplitudes as powers
// of i, omitting 1/√D. A row pair determines the sole output matrix entry.
fn tag<const N: usize, const D: usize>(x: Point<N>, lifts: &[Point<N>; D]) -> [usize; D] {
    lifts.map(|k| k.iter().zip(x).map(|(a, b)| a * b).sum::<usize>() % MODULUS)
}

fn trace<const D: usize>(ket: [usize; D], bra: [usize; D]) -> [i32; 2] {
    let mut sum = [0, 0];
    for (a, b) in ket.into_iter().zip(bra) {
        let [re, im] = ROOTS[(a + MODULUS - b) % MODULUS];
        sum[0] += re;
        sum[1] += im;
    }
    sum
}

// Project the actual four outputs onto the coarse zero-sum ket times the
// uniform equal-tag ket. Their unit overlap certifies the entire pure output:
// isometry is checked separately, so there is no norm left in other tags.
fn check_joint<const N: usize, const D: usize>(rows: &[(Point<N>, [usize; D])]) {
    let mut overlap = [0, 0];
    for &(a, u) in rows {
        for &(b, v) in rows {
            for &(c, w) in rows {
                let fourth = (0..N).rev().fold(0, |index, i| {
                    let digit = (a[i] + b[i] + c[i]).wrapping_neg() % MODULUS;
                    index * MODULUS + digit
                });
                let z = rows[fourth].1;
                for j in 0..D {
                    let [re, im] = ROOTS[(u[j] + v[j] + w[j] + z[j]) % MODULUS];
                    overlap[0] += re;
                    overlap[1] += im;
                }
            }
        }
    }
    // Normalizers: D³ fine words (square root), D² gates, D² target.
    assert_eq!(overlap, [D.pow(7) as i32, 0]);
}

fn check<const N: usize, const D: usize>(
    tick: Tick<N>,
    lifts: [Point<N>; D],
    coarse_order: usize,
    expected_period: usize,
) {
    let mut rows = Vec::with_capacity(D * D);
    for mut index in 0..MODULUS.pow(N as u32) {
        let x = std::array::from_fn(|_| {
            let digit = index % MODULUS;
            index /= MODULUS;
            digit
        });
        let next = tick(x);
        assert_eq!(parity(next), parity(tick(parity(x))));
        rows.push((x, tag(x, &lifts)));
    }
    let mut stationary = true;
    let odd = |x| tag(advance(x, tick, coarse_order), &lifts);
    for &(x, u) in &rows {
        for &(y, v) in &rows {
            let before = trace(u, v);
            if parity(x) == parity(y) {
                assert_eq!(before, [if x == y { D as i32 } else { 0 }, 0]);
            }
            let after = trace(tag(tick(x), &lifts), tag(tick(y), &lifts));
            stationary &= before == after;
            assert_eq!(before, trace(odd(tick(x)), odd(tick(y))));
            assert_eq!(trace(odd(x), odd(y)), after);
        }
    }
    assert_eq!(if stationary { 1 } else { 2 }, expected_period);
    check_joint(&rows);
    for (x, u) in &mut rows {
        *u = odd(*x);
    }
    check_joint(&rows);
}

#[test]
fn negation_needs_a_phase_that_identity_does_not() {
    let lifts = [[0], [1]];
    let negate = |[x]: Point<1>| [x.wrapping_neg() % MODULUS];
    check(|x| x, lifts, 1, 1);
    check(negate, lifts, 1, 2);

    // On (|0> + |x>)/√2 with odd x, Y reads twice Im rho[1,0].
    // The input factor 1/2 cancels the two; the tag scale leaves 2⟨Y⟩.
    let twice_y = |x| trace(tag(x, &lifts), tag([0], &lifts))[1];
    let initial = [1];
    let moved = negate(initial);
    assert_eq!(parity(moved), parity(initial));
    assert_eq!(twice_y(initial), 1);
    assert_eq!(twice_y(moved), -1);
    assert_eq!(twice_y(negate(moved)), 1);
}

fn plastic([x, y, z]: Point<3>) -> Point<3> {
    [y, z, (x + y) % MODULUS]
}

#[test]
fn two_lifts_of_the_same_seven_step_cycle() {
    const ORDER: usize = 7;
    // Instead of averaging, follow a nonzero character around the orbit of
    // (T⁸)ᵀ. Its seven parities and the fixed zero give all tag labels.
    let transpose = |[x, y, z]: Point<3>| [z, (x + z) % MODULUS, y];
    let mut lifts = [[0; 3]; ORDER + 1];
    let seed = [1, 0, 0];
    let mut k = seed;
    for lift in &mut lifts[1..] {
        *lift = k;
        k = advance(k, transpose, ORDER + 1);
    }
    assert_eq!(k, seed);
    let other = |x| advance(x, plastic, ORDER + 1);
    for &x in &lifts {
        assert_eq!(parity(plastic(x)), parity(other(x)));
    }
    check(plastic, lifts, ORDER, 2);
    check(other, lifts, ORDER, 1);
}

use super::super::eisenstein::{conjugate, split, times};
use super::{Change, Feed, bands, degree, order, segment, wave};

fn contrasts(abc: &[i64]) -> Vec<[i128; 2]> {
    let (rows, rest) = abc.as_chunks::<3>();
    assert!(rest.is_empty());
    rows.iter().map(|&row| split(row).1).collect()
}

// Count unsplit modes and the two primitive classes over Q(ω) separately,
// for each order d with a present mode.
// At these scales each projected word is at most 40,000 in magnitude;
// Parseval sums are bounded by (60 * 40,000)^2, well within i64.
fn spectrum(z: &[[i128; 2]]) -> Vec<(usize, [usize; 3])> {
    let [u, v] = [0, 1].map(|j| {
        z.iter()
            .map(|w| i64::try_from(w[j]).unwrap())
            .collect::<Vec<_>>()
    });
    let mut present = Vec::new();
    let mut projected = vec![0; z.len()];
    for ((d, a, phi), (_, b, _)) in bands(&u).into_iter().zip(bands(&v)) {
        if a == 0 && b == 0 {
            continue;
        }
        let mut roots = [0; 3];
        if !d.is_multiple_of(3) {
            // ω is not in Q(ζ_d), so U + ωV can vanish only if both vanish.
            roots[0] = phi;
        } else {
            for j in [1, 2] {
                // Replace ω by x^(jd/3), folding modulo x^d - 1. On one
                // primitive class this equals ω. The other gives its conjugate
                // at the inverse root, so the integer test covers just one class.
                let tape = &mut projected[..d];
                tape.fill(0);
                for i in 0..z.len() {
                    tape[i % d] += u[i];
                    tape[(i + j * (d / 3)) % d] += v[i];
                }
                if bands(tape).last().unwrap().1 > 0 {
                    roots[j] = phi / 2;
                }
            }
        }
        if roots != [0; 3] {
            present.push((d, roots));
        }
    }
    present
}

fn support(z: &[[i128; 2]]) -> [usize; 3] {
    spectrum(z).into_iter().fold([0; 3], |sum, (_, roots)| {
        [0, 1, 2].map(|j| sum[j] + roots[j])
    })
}

// The shifts the whole tape of N rows is checked to obey, never assumed:
// each c with z[t + N/3] = ω^c z[t] for every t, and whether z[t + N/2] =
// -z[t] for every t. Writing z[t] as a sum of modes ẑ_k e^(2πikt/N), the
// first gives ω^k ẑ_k = ω^c ẑ_k, so only k ≡ c (mod 3) survives; the second
// gives (-1)^k = -1, so only odd k.
fn identities(z: &[[i128; 2]]) -> (Vec<usize>, bool) {
    const POWERS: [[i128; 2]; 3] = [[1, 0], [0, 1], [-1, -1]];
    let n = z.len();
    let obeys = |shift: usize, map: &dyn Fn([i128; 2]) -> [i128; 2]| {
        (0..n).all(|t| z[(t + shift) % n] == map(z[t]))
    };
    let third = if n.is_multiple_of(3) {
        (0..3)
            .filter(|&c| obeys(n / 3, &|w| times(w, POWERS[c])))
            .collect()
    } else {
        Vec::new()
    };
    let half = n.is_multiple_of(2) && obeys(n / 2, &|[u, v]| [-u, -v]);
    (third, half)
}

// The orders d the identities leave possible, each with how many modes of
// that order survive. A Galois conjugation over Q(ω) multiplies k by a unit
// that is 1 mod 3 and odd when N is even, so it keeps k mod 3 and k mod 2:
// the survivors are whole orbits, and their count bounds the frame order.
fn possible(n: usize, (third, half): &(Vec<usize>, bool)) -> Vec<(usize, usize)> {
    let gcd = |mut a: usize, mut b: usize| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    let mut bands: Vec<(usize, usize)> = Vec::new();
    for k in (0..n).filter(|&k| third.iter().all(|&c| k % 3 == c) && (!half || k % 2 == 1)) {
        let d = n / gcd(k, n);
        match bands.iter_mut().find(|(e, _)| *e == d) {
            Some(band) => band.1 += 1,
            None => bands.push((d, 1)),
        }
    }
    bands.sort_unstable();
    bands
}

// Each present order with the roots it needs, checked against what the
// identities allow.
fn within(z: &[[i128; 2]], allowed: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let needed: Vec<(usize, usize)> = (spectrum(z).into_iter())
        .map(|(d, roots)| (d, roots.iter().sum()))
        .collect();
    for &(d, need) in &needed {
        assert!(
            allowed.iter().any(|&(e, room)| e == d && need <= room),
            "{d}"
        );
    }
    needed
}

fn period(z: &[[i128; 2]]) -> usize {
    (1..=z.len())
        .find(|&d| z.len().is_multiple_of(d) && z[d..] == z[..z.len() - d])
        .unwrap()
}

#[test]
fn rounded_frame_orders() {
    for (n, cycles, ideal, rounded) in [
        (6, 1, 1, [1; 4]),
        (9, 1, 3, [3; 4]),
        (12, 1, 2, [2; 4]),
        (18, 1, 3, [3; 4]),
        (20, 1, 8, [10; 4]),
        (36, 1, 6, [6; 4]),
        (42, 1, 6, [7, 6, 7, 7]),
        (48, 1, 8, [8; 4]),
        (50, 3, 20, [25, 24, 25, 25]),
        (60, 1, 8, [10; 4]),
    ] {
        for (amplitude, expected) in [10, 100, 1000, 10000].into_iter().zip(rounded) {
            let rows = wave(n, cycles, amplitude);
            let abc = segment(Feed::Abc, &rows, Change::Clean);
            let a = bands(&segment(Feed::A, &rows, Change::Clean));
            let z = contrasts(&abc);
            let m = period(&z);
            assert_eq!(m, n);
            let phi = a.last().unwrap().2;
            let field = if m.is_multiple_of(3) { phi / 2 } else { phi };
            assert_eq!(field, ideal);
            let [whole, one, other] = support(&z);
            let frame = whole + one + other;
            println!(
                "{m}/{cycles} at {amplitude}: ideal {field}, A {}, ABC {}, frame {frame}",
                degree(&a),
                order(&abc)
            );
            assert_eq!(frame, expected);
            let reverse: Vec<_> = z.into_iter().map(conjugate).collect();
            assert_eq!(support(&reverse), [whole, other, one]);
        }
    }
}

#[test]
fn opposite_rotations_fill_both_halves() {
    let abc = segment(Feed::Abc, &wave(12, 2, 100), Change::Clean);
    let mut z = contrasts(&abc);
    assert_eq!(period(&z), 6);
    assert_eq!(support(&z).iter().sum::<usize>(), 1);
    for w in &mut z {
        let mirror = conjugate(*w);
        w[0] += mirror[0];
        w[1] += mirror[1];
    }
    assert_eq!(support(&z), [0, 1, 1]);
    assert_eq!(support(&[split([9; 3]).1; 12]), [0; 3]);
}

// Rounded rows at four amplitudes. The identities are checked on each tape;
// a band a scale cancels is listed by amplitude, and every other possible
// band is needed in full.
#[test]
fn shift_identities_bound_the_frame_order() {
    let both = (vec![2], true);
    let half = (vec![], true);
    for (n, cycles, shifts, allowed, cancelled) in [
        (20, 1, half.clone(), vec![(4, 2), (20, 8)], [None; 4]),
        (
            25,
            1,
            (vec![], false),
            vec![(1, 1), (5, 4), (25, 20)],
            [None, Some(1), None, None],
        ),
        (36, 1, both.clone(), vec![(36, 6)], [None; 4]),
        (
            42,
            1,
            both.clone(),
            vec![(6, 1), (42, 6)],
            [None, Some(6), None, None],
        ),
        (48, 1, both.clone(), vec![(48, 8)], [None; 4]),
        (
            50,
            3,
            half,
            vec![(2, 1), (10, 4), (50, 20)],
            [None, Some(2), None, None],
        ),
        (60, 1, both, vec![(12, 2), (60, 8)], [None; 4]),
    ] {
        for (amplitude, cancelled) in [10, 100, 1000, 10000].into_iter().zip(cancelled) {
            let z = contrasts(&segment(
                Feed::Abc,
                &wave(n, cycles, amplitude),
                Change::Clean,
            ));
            assert_eq!(identities(&z), shifts, "{n} at {amplitude}");
            assert_eq!(possible(n, &shifts), allowed, "{n} at {amplitude}");
            let mut expected = allowed.clone();
            expected.retain(|&(d, _)| Some(d) != cancelled);
            assert_eq!(within(&z, &allowed), expected, "{n} at {amplitude}");
        }
    }
}

#[test]
fn unverified_symmetry_is_not_applied() {
    let z = contrasts(&segment(Feed::Abc, &wave(42, 1, 100), Change::Clean));
    let (third, half) = identities(&z);
    assert_eq!((&third, half), (&vec![2], true));
    // Exchanging B and C conjugates the contrast and moves the third-turn
    // identity to the other power of ω; negating every row keeps both.
    let reversed: Vec<_> = z.iter().copied().map(conjugate).collect();
    let moved = third.iter().map(|c| (3 - c) % 3).collect();
    assert_eq!(identities(&reversed), (moved, half));
    let negated: Vec<_> = z.iter().map(|&[u, v]| [-u, -v]).collect();
    assert_eq!(identities(&negated), (third, half));
    // One damaged count breaks both identities, so every mode stays possible,
    // and the tape needs all 42 roots, not the symmetric ceiling of 7.
    let mut damaged = z.clone();
    damaged[0][0] += 1;
    let shifts = identities(&damaged);
    assert_eq!(shifts, (Vec::new(), false));
    let allowed = possible(42, &shifts);
    assert_eq!(within(&damaged, &allowed), allowed);
    assert_eq!(support(&damaged).iter().sum::<usize>(), 42);
    // Zero obeys every shift, so no mode survives.
    let zero = [[0; 2]; 12];
    assert_eq!(identities(&zero), (vec![0, 1, 2], true));
    assert_eq!(possible(12, &identities(&zero)), []);
    assert_eq!(spectrum(&zero), []);
}

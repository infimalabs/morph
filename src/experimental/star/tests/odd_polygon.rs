use super::{Vec, multiply, vec};

// Coefficients in increasing order. p is the diagonal ratio squared;
// h is the required squared adjacency radius y = x + 2 + 1/x.
const CASES: &[(usize, &[i64], &[i64])] = &[
    (3, &[-1, 1], &[-4, 1]),
    (5, &[1, -3, 1], &[-5, 1]),
    (7, &[-1, 5, -6, 1], &[-169, 94, -17, 1]),
    (9, &[-1, 6, -9, 1], &[-289, 138, -21, 1]),
    (
        11,
        &[-1, 9, -28, 35, -15, 1],
        &[-7921, 7164, -2516, 425, -34, 1],
    ),
    (
        13,
        &[1, -11, 45, -84, 70, -21, 1],
        &[54289, -58788, 25876, -5883, 720, -44, 1],
    ),
    (15, &[1, -9, 26, -24, 1], &[3721, -2276, 486, -41, 1]),
];

#[test]
fn polygon_laws_and_small_hub_rows() {
    let mut previous = vec![1];
    let mut path = vec![-1, 1];
    for &(n, p, h) in CASES {
        let factors = CASES.iter().filter(|(k, _, _)| n % k == 0);
        assert_eq!(path, factors.fold(vec![1], |a, (_, b, _)| multiply(&a, b)));
        let mut next = multiply(&path, &[-1, 2]);
        for (a, b) in next[2..].iter_mut().zip(previous) {
            *a -= b;
        }
        previous = path;
        path = next;

        let d = h.len() - 1;
        let mut lifted = vec![0; 2 * d + 1];
        let mut power = vec![1];
        for (i, &c) in h.iter().enumerate() {
            for (a, &b) in lifted[d - i..].iter_mut().zip(&power) {
                *a += c * b;
            }
            power = multiply(&power, &[1, 2, 1]);
        }
        let reverse: Vec<_> = p.iter().rev().map(|c| c * p[0]).collect();
        let expected = if n == 5 {
            p.to_vec()
        } else {
            multiply(p, &reverse)
        };
        assert_eq!(lifted, expected, "{n}-gon");

        let degrees: &[i64] = match n {
            5 => &[5],
            7 => &[5, 6, 6],
            9 => &[5, 10, 6],
            _ => continue,
        };
        let (mut prev, mut det) = (vec![0], vec![1]);
        for &degree in degrees {
            let mut next = multiply(&det, &[-degree, 1]);
            for (a, b) in next.iter_mut().zip(prev) {
                *a -= b;
            }
            prev = det;
            det = next;
        }
        assert_eq!(det, h);
    }
}

#[test]
fn polygon_fifteen_has_a_positive_tree_mode() {
    let rows = [
        (6, 3, 5, 3, 7),
        (6, 6, 5, 1, 6),
        (3, 1, 5, 2, 8),
        (1, 5, 4, 9, 5),
    ];
    let mut nodes = 1;
    let mut numerator = vec![0, 1];
    let mut denominator = vec![1];
    for (copies, u, a, v, b) in rows {
        nodes += copies * (1 + u * (1 + a) + v * (1 + b));
        let p = [a * b, -a - b, 1];
        let d = [a * b + u * b + v * a, -a - b - u - v, 1];
        // u/(y-a) + v/(y-b) < 1 for y >= 24; every branch weight is positive.
        assert!(a < 24 && b < 24 && u * (24 - b) + v * (24 - a) < (24 - a) * (24 - b));
        numerator = multiply(&numerator, &d);
        for (term, sub) in numerator.iter_mut().zip(multiply(&denominator, &p)) {
            *term -= copies * sub;
        }
        denominator = multiply(&denominator, &d);
    }
    let h = CASES.last().unwrap().2;
    let at = |y: i64| h.iter().rev().fold(0_i64, |s, c| s * y + c);
    assert_eq!((nodes, at(24), at(25)), (678, -5975, 571));
    assert_eq!(
        numerator,
        multiply(&multiply(h, &[71, -18, 1]), &[-700, 293, -32, 1])
    );
}

#[test]
fn polygon_radius_three_branch_parities() {
    // Bits are polynomial coefficients over F2. The common denominator is
    // L = y(y+1)(y²+y+1) = y⁴+y. Cancel only factors coprime to h.
    let l = 0b10010;
    // L times 1, y/(y+1), (y+1)/y, y(y+1)/(y²+y+1), respectively.
    let terms = [l, 0b11100, 0b11011, 0b10100];
    for &(n, _, h) in &CASES[4..] {
        let modulus = parity(h);
        assert_eq!(gcd2(modulus, l), 1);
        let hits: Vec<_> = (0..16)
            .filter(|mask| {
                let mut poly = l << 1;
                for (i, &term) in terms.iter().enumerate() {
                    if mask & (1 << i) != 0 {
                        poly ^= term;
                    }
                }
                divide2(poly, modulus).1 == 0
            })
            .collect();
        assert_eq!(hits, if n == 15 { &[12][..] } else { &[] });
    }
}

// Polynomials over F2 as bits, bit i the coefficient of y^i (or z^i).
fn parity(coefficients: &[i64]) -> u128 {
    coefficients
        .iter()
        .rev()
        .fold(0, |bits, c| (bits << 1) | (c & 1) as u128)
}

fn degree2(a: u128) -> u32 {
    127 - a.leading_zeros()
}

fn times2(mut a: u128, mut b: u128) -> u128 {
    assert!(a == 0 || b == 0 || degree2(a) + degree2(b) < 128);
    let mut product = 0;
    while b != 0 {
        if b & 1 != 0 {
            product ^= a;
        }
        a <<= 1;
        b >>= 1;
    }
    product
}

fn divide2(mut a: u128, b: u128) -> (u128, u128) {
    let mut quotient = 0;
    while a != 0 && degree2(a) >= degree2(b) {
        let shift = degree2(a) - degree2(b);
        quotient ^= 1 << shift;
        a ^= b << shift;
    }
    (quotient, a)
}

fn gcd2(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, divide2(a, b).1);
    }
    a
}

/// `y·d/(y·d + n)` for `s = n/d`: the reading of a branch whose top has
/// children summing to `s`, in lowest terms; also the pivot `y·d + n`.
fn reading2((n, d): (u128, u128)) -> ((u128, u128), u128) {
    let pivot = times2(0b10, d) ^ n;
    let (top, bottom) = (times2(0b10, d), pivot);
    let g = gcd2(top, bottom);
    ((divide2(top, g).0, divide2(bottom, g).0), pivot)
}

fn subset_sums2(readings: &[(u128, u128)]) -> Vec<(u128, u128)> {
    let mut sums = vec![(0, 1)];
    for &(n, d) in readings {
        for i in 0..sums.len() {
            let (m, e) = sums[i];
            let (top, bottom) = (times2(m, d) ^ times2(n, e), times2(e, d));
            let g = gcd2(top, bottom);
            sums.push((divide2(top, g).0, divide2(bottom, g).0));
        }
    }
    sums
}

#[test]
fn polygon_mod_two_pivots_have_bounded_degree() {
    // Irreducibles of degree at most five, by trial division.
    let mut irreducible: Vec<u128> = Vec::new();
    for p in 2..64_u128 {
        if irreducible.iter().all(|&q| divide2(p, q).1 != 0) {
            irreducible.push(p);
        }
    }
    let mut readings = vec![(1, 1)];
    let (mut pivot_degrees, mut passing) = (Vec::new(), Vec::new());
    for _height in 1..=3 {
        let mut next = Vec::new();
        let mut top = 0;
        for sum in subset_sums2(&readings) {
            // Every reading has numerator and denominator of one degree, so
            // a sum's numerator never outgrows its denominator.
            assert!(sum.0 == 0 || degree2(sum.0) <= degree2(sum.1));
            let (reading, mut pivot) = reading2(sum);
            assert_eq!(degree2(pivot), degree2(sum.1) + 1);
            top = top.max(degree2(pivot));
            for &q in &irreducible {
                while divide2(pivot, q).1 == 0 {
                    pivot = divide2(pivot, q).0;
                    passing.push(q);
                }
            }
            assert_eq!(pivot, 1);
            assert_eq!(degree2(reading.0), degree2(reading.1));
            next.push(reading);
        }
        next.sort_unstable();
        next.dedup();
        readings = next;
        pivot_degrees.push(top);
    }
    passing.sort_unstable();
    passing.dedup();
    // Radius one, two and three: pivots of degree at most 1, 2 and 5, and
    // exactly nine irreducible factors among them.
    assert_eq!(pivot_degrees, [1, 2, 5]);
    let expected = [
        0b10, 0b11, 0b111, 0b1011, 0b1101, 0b11001, 0b11111, 0b100101, 0b110111,
    ];
    assert_eq!(passing, expected);
    // The heptagon, nonagon and 15-gon pass; the 11-gon's quintic does not.
    assert!(passing.contains(&0b1101) && passing.contains(&0b11001));
    assert!(!passing.contains(&0b101001));
    // Sixteen readings at height three; their common denominator has degree
    // 31, so a radius-four pivot has degree at most 32.
    assert_eq!(readings.len(), 16);
    let lcm = readings
        .iter()
        .fold(1, |l, &(_, d)| divide2(times2(l, d), gcd2(l, d)).0);
    assert_eq!(degree2(lcm), 31);
}

fn times_mod2(a: u128, b: u128, modulus: u128) -> u128 {
    divide2(times2(a, b), modulus).1
}

fn inverse_mod2(a: u128, modulus: u128) -> u128 {
    let (mut r0, mut r1, mut s0, mut s1) = (modulus, a, 0, 1);
    while r1 != 0 {
        let (q, r) = divide2(r0, r1);
        (r0, r1) = (r1, r);
        (s0, s1) = (s1, s0 ^ times2(q, s1));
    }
    assert_eq!(r0, 1);
    divide2(s0, modulus).1
}

/// The least radius at which some tree's adjacency law, reduced mod two,
/// vanishes at `eta` in `F2[z]/modulus`, searched through radius `most`.
/// Readings stay finite below the first pass, so only spans are needed.
fn mod_two_radius(modulus: u128, eta: u128, most: usize) -> Option<usize> {
    let mut readings = vec![1];
    for radius in 1..=most {
        let mut basis: Vec<u128> = Vec::new();
        for &r in &readings {
            let r = basis.iter().fold(r, |r, &b| r.min(r ^ b));
            if r != 0 {
                basis.push(r);
                basis.sort_unstable_by(|a, b| b.cmp(a));
            }
        }
        if basis.iter().fold(eta, |e, &b| e.min(e ^ b)) == 0 {
            return Some(radius);
        }
        if radius == most {
            break;
        }
        let mut span = vec![0];
        for &b in &basis {
            for i in 0..span.len() {
                span.push(span[i] ^ b);
            }
        }
        readings = span
            .iter()
            .map(|&s| times_mod2(eta, inverse_mod2(eta ^ s, modulus), modulus))
            .collect();
    }
    None
}

#[test]
fn polygon_mod_two_radius_in_the_residue_field() {
    // Each reduced h is irreducible; y itself is the residue of y.
    let radii: Vec<_> = CASES[2..]
        .iter()
        .map(|&(n, _, h)| (n, mod_two_radius(parity(h), 0b10, 4)))
        .collect();
    let expected = [(7, 3), (9, 3), (11, 4), (13, 4), (15, 3)];
    assert_eq!(radii, expected.map(|(n, r)| (n, Some(r))));

    // 3^k sides: z is a primitive 3^k-th root of unity modulo the cyclotomic
    // z^(2m) + z^m + 1, m = 3^(k-1), and y reduces to t + 1/t, t = z + 1/z.
    for (k, radius) in [(2, Some(3)), (3, Some(4)), (4, None)] {
        let m = 3_usize.pow(k - 1);
        let modulus = (1 << (2 * m)) | (1 << m) | 1;
        let z = 0b10;
        let t = z ^ inverse_mod2(z, modulus);
        let eta = t ^ inverse_mod2(t, modulus);
        // z has 2m Frobenius conjugates (so the modulus is irreducible) and
        // eta has m: the reduced law of the 3^k-gon is irreducible of degree m.
        let orbit = |x: u128| {
            let mut c = times_mod2(x, x, modulus);
            let mut size = 1;
            while c != x {
                c = times_mod2(c, c, modulus);
                size += 1;
            }
            size
        };
        assert_eq!((orbit(z), orbit(eta)), (2 * m, m));
        if k == 2 {
            let h9 = CASES[3].2;
            let at = h9
                .iter()
                .rev()
                .fold(0, |s, &c| times_mod2(s, eta, modulus) ^ (c & 1) as u128);
            assert_eq!(at, 0);
        }
        // The 81-gon, of degree 27, fails through radius four.
        assert_eq!(mod_two_radius(modulus, eta, 4), radius, "3^{k}");
    }
}

#[test]
fn polygon_eighty_one_first_passes_mod_two_at_radius_five() {
    // Branch types by their children's types; type 0 is a leaf. The center
    // carries one branch of each listed type.
    const TYPES: [&[usize]; 19] = [
        &[],
        &[0],
        &[0, 1],
        &[0, 1, 2],
        &[1],
        &[4],
        &[0, 5],
        &[2],
        &[1, 7],
        &[0, 2],
        &[0, 9],
        &[0, 4, 5],
        &[0, 7],
        &[4, 2],
        &[1, 4],
        &[1, 14],
        &[5],
        &[0, 1, 4],
        &[0, 17],
    ];
    const CENTER: [usize; 14] = [1, 3, 4, 6, 8, 9, 10, 11, 12, 13, 14, 15, 16, 18];
    let modulus = (1 << 54) | (1 << 27) | 1;
    let z = 0b10;
    let t = z ^ inverse_mod2(z, modulus);
    let eta = t ^ inverse_mod2(t, modulus);
    // Squaring is a bijection of the finite field: 53 squarings take the
    // square root in degree 54.
    let mu = (0..53).fold(eta, |a, _| times_mod2(a, a, modulus));
    assert_eq!(times_mod2(mu, mu, modulus), eta);
    // (φ(T), φ(T − root)) at μ, by expanding the characteristic polynomial
    // at the root; signs vanish modulo two. Also vertices and height.
    let mut pairs: Vec<(u128, u128, usize, usize)> = Vec::new();
    let join = |children: &[usize], pairs: &[(u128, u128, usize, usize)]| {
        let product = |a, b| times_mod2(a, b, modulus);
        let (matched, below) = children.iter().fold((0, 1), |(matched, below), &c| {
            let (law, deleted, _, _) = pairs[c];
            (
                product(matched, law) ^ product(below, deleted),
                product(below, law),
            )
        });
        let law = product(mu, below) ^ matched;
        let nodes = 1 + children.iter().map(|&c| pairs[c].2).sum::<usize>();
        let height = children.iter().map(|&c| pairs[c].3 + 1).max().unwrap_or(0);
        (law, below, nodes, height)
    };
    for children in TYPES {
        let pair = join(children, &pairs);
        pairs.push(pair);
    }
    let (law, _, nodes, height) = join(&CENTER, &pairs);
    // The 81-gon's reduced law vanishes at η on this 95-vertex tree of
    // radius five; it fails through radius four in the residue-field test.
    assert_eq!((law, nodes, height), (0, 95, 5));
}

#[test]
fn polygon_radius_four_mod_two_passes_are_not_witnesses() {
    // The spider with legs 1, 2, 3, 4, and a 13-node tree with three
    // branches; parent links, the center first.
    let spider = [0, 0, 0, 2, 0, 4, 5, 0, 7, 8, 9];
    let thirteen = [0, 0, 1, 0, 3, 3, 5, 0, 7, 8, 7, 10, 11];
    for (tree, rest, n) in [
        (&spider[..], &[-3, 22, -44, 33, -10, 1][..], 11),
        (&thirteen[..], &[5, -38, 96, -103, 52, -12, 1][..], 13),
    ] {
        let law = super::tree_from_parents(tree.iter().copied())
            .squared_law()
            .unwrap();
        assert!(law.iter().copied().eq(rest.iter().copied().map(i128::from)));
        // Mod two the rest is h_n; over the integers it is another monic
        // polynomial of the same degree, so h_n does not divide the law.
        let h = CASES.iter().find(|c| c.0 == n).unwrap().2;
        assert_eq!(parity(rest), parity(h));
        assert_ne!(rest, h);
        // Shifted to y + 6 every coefficient is positive: all roots lie
        // below 6, while the polygon's y exceeds 6 since s > 2 for n ≥ 7.
        assert_below(rest, 6);
    }
}

/// Positive coefficients after shifting rule out roots at or above `bound`.
fn assert_below(law: &[i64], bound: i64) {
    let mut shifted = law.to_vec();
    for i in 0..shifted.len() {
        for j in (i..shifted.len() - 1).rev() {
            shifted[j] += bound * shifted[j + 1];
        }
    }
    assert!(shifted.iter().all(|&c| c > 0));
}

#[test]
fn polygon_radius_four_two_branch_shapes_and_leaves() {
    use std::collections::HashSet;
    const P: u64 = 1_000_003_577;
    const CAP: usize = 16;
    type Reading = [u64; 3];

    // Evaluate f = y/(y - sum) at three roots of h in the same field.
    fn branch(y: u64, sum: u64) -> u64 {
        let pivot = (y + P - sum) % P;
        let (mut inv, mut b, mut e) = (1, pivot, P - 2);
        while e > 0 {
            if e % 2 == 1 {
                inv = inv * b % P;
            }
            b = b * b % P;
            e /= 2;
        }
        assert_eq!(pivot * inv % P, 1, "pole: this evaluation cannot exclude");
        y * inv % P
    }

    // Each rooted shape is an unordered multiset of children. Reuse i
    // for repetitions; the child catalogue is ordered by size for the cut.
    fn multisets(
        previous: &[(usize, Reading)],
        first: usize,
        size: usize,
        sum: Reading,
        y: Reading,
        out: &mut Vec<(usize, Reading)>,
    ) {
        out.push((size, core::array::from_fn(|k| branch(y[k], sum[k]))));
        for i in first..previous.len() {
            let (nodes, f) = previous[i];
            if size + nodes > CAP {
                break;
            }
            let next = core::array::from_fn(|k| (sum[k] + f[k]) % P);
            multisets(previous, i, size + nodes, next, y, out);
        }
    }

    for (n, max_degree, y) in [
        (11, 14, [905271541, 487530692, 223723002]),
        (13, 19, [41342873, 256936092, 957308520]),
    ] {
        let h = CASES.iter().find(|c| c.0 == n).unwrap().2;
        for r in y {
            let at = h
                .iter()
                .rev()
                .fold(0, |v, &c| (v * r + c.rem_euclid(P as i64) as u64) % P);
            assert_eq!(at, 0);
        }
        assert_below(h, (max_degree + 1) as i64);

        let mut shapes = vec![(1, [1; 3])];
        for _ in 0..3 {
            let mut next = Vec::new();
            multisets(&shapes, 0, 1, [0; 3], y, &mut next);
            next.sort_unstable_by_key(|&(size, _)| size);
            shapes = next;
        }
        assert_eq!(shapes.len(), 12333);
        // Differences cancel any number of leaves. One entry accounts for
        // any permitted multiplicity of one shape; two entries need not be
        // distinct and their combined multiplicity need not respect the cap.
        let differences = |f: Reading| [(f[0] + P - f[2]) % P, (f[1] + P - f[2]) % P];
        let mut terms = HashSet::from([[0, 0]]);
        for (_, f) in shapes {
            let [a, b] = differences(f);
            for copies in 1..=max_degree {
                terms.insert([copies * a % P, copies * b % P]);
            }
        }
        let [u, v] = differences(y);
        assert!(
            terms
                .iter()
                .all(|&[a, b]| { !terms.contains(&[(u + P - a) % P, (v + P - b) % P]) })
        );
    }
}

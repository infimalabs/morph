//! Wilson §3 coordinates, doubled throughout. The twist changes the left
//! action, not the two right products defining the lattice.
use super::{Oct, S, add, code_roots, conj, dot, times, unit};

type Basis = [Oct; 8];

#[path = "bridge.rs"]
mod bridge;

#[path = "prefix.rs"]
mod prefix;

fn basis() -> Basis {
    std::array::from_fn(|i| match i {
        0 => S,
        7 => unit(7).map(|x| 4 * x),
        _ => std::array::from_fn(|j| 2 * (i64::from(j == i) - i64::from(j == i + 1))),
    })
}

fn wilson_roots() -> Vec<Oct> {
    code_roots().into_iter().map(|x| times(&x, &S)).collect()
}

fn twisted(mut lambda: Oct, mut x: Oct) -> Oct {
    lambda.swap(1, 2);
    x.swap(1, 2);
    let mut y = times(&lambda, &x);
    y.swap(1, 2);
    y
}

// L is self-dual. A = Ls and B = L conjugate(s) have duals A/2 and B/2.
fn contains(basis: &Basis, scale: i64, x: &Oct) -> bool {
    basis.iter().all(|b| dot(b, x) % (4 * scale) == 0)
}

fn preserves(lambda: Oct, basis: &Basis, scale: i64) -> bool {
    basis
        .iter()
        .all(|&x| contains(basis, scale, &twisted(lambda, x)))
}

fn even(lambda: Oct) -> bool {
    (lambda[1] + lambda[4] + lambda[5] + lambda[6]) % 4 == 0
}

#[test]
fn one_shortest_input_detects_the_entire_bad_coset() {
    let l = basis();
    let a = l.map(|x| times(&x, &S));
    let b = l.map(|x| times(&x, &conj(&S)));
    // These column additions and one doubling give the index-two kernel.
    let mut kernel = l;
    for i in [3, 6] {
        kernel[i] = add(&l[i], &l[1]);
    }
    kernel[1] = l[1].map(|x| 2 * x);
    for lambda in kernel {
        assert!(even(lambda));
        assert!(preserves(lambda, &l, 1));
        assert!(preserves(lambda, &a, 2));
        assert!(preserves(lambda, &b, 2));
    }

    // (s²,s,s) is a shortest Leech vector. Its total alone catches 1+e₁.
    let square = times(&S, &S);
    let pair = add(&square, &S);
    let total = add(&pair, &S);
    assert!(contains(&l, 1, &square) && contains(&l, 1, &S));
    assert!(contains(&b, 2, &pair) && contains(&b, 2, &add(&S, &S)));
    assert!(contains(&a, 2, &total));
    assert_eq!(dot(&square, &square) + 2 * dot(&S, &S), 8 * 4);
    let bad = [2, 2, 0, 0, 0, 0, 0, 0];
    assert!(!even(bad));
    let image = twisted(bad, total);
    let product = times(&image, &conj(&S));
    assert_eq!((product[0], product[2]), (4, 2));
    assert_eq!(image, [-6, -4, 2, 0, 0, 2, 0, 2]);
    assert!(!contains(&a, 2, &image));
    assert!(contains(&a, 2, &add(&image, &image)));
}

#[test]
fn a_rejected_multiplier_accepts_exactly_the_zero_total_class() {
    let l = basis();
    let a = l.map(|x| times(&x, &S));
    let b = l.map(|x| times(&x, &conj(&S)));
    let bad = [2, 2, 0, 0, 0, 0, 0, 0];
    assert!(preserves(bad, &l, 1) && preserves(bad, &b, 2));
    let mut seen = [false; 16];
    for mask in 0_usize..16 {
        // Build totals in A and test the resulting class in L/A by
        // four pairings with A. Inputs and probes are both doubled.
        let total = (0..4)
            .filter(|i| mask & (1 << i) != 0)
            .fold([0; 8], |v, i| add(&v, &a[i]));
        let out = twisted(bad, total);
        let bits = a[..4].iter().enumerate().fold(0_usize, |bits, (i, v)| {
            let pairing = dot(&out, v);
            assert_eq!(pairing % 4, 0);
            bits | (((pairing / 4).rem_euclid(2) as usize) << i)
        });
        if mask.is_power_of_two() {
            assert_eq!(bits, [14, 1, 9, 5][mask.trailing_zeros() as usize]);
        }
        assert!(!seen[bits]);
        seen[bits] = true;
        assert_eq!(contains(&a, 2, &out), mask == 0);
        assert_eq!(contains(&l, 2, &total), mask == 0);
    }
    // An actual shortest input (2s,0,0) has its nonzero block in 2L.
    let x = add(&S, &S);
    assert!(contains(&l, 2, &x));
    assert!(contains(&l, 2, &twisted(bad, x)));
}

// From doubled Wilson parameters to ordinary D8 coordinates: the
// Walsh normalization and undoing the doubling each divide by two.
fn d8_coordinates(lambda: Oct) -> Oct {
    let [a, b, c, d, e, f, g, h] = lambda;
    let mut out = [-a, c, d, h, b, e, f, g];
    for block in out.as_chunks_mut::<4>().0 {
        let [x, y, z, w] = *block;
        block.copy_from_slice(&[x + y + z + w, x - y + z - w, x + y - z - w, x - y - z + w]);
    }
    out.map(|v| {
        assert_eq!(v % 4, 0);
        v / 4
    })
}

#[test]
fn which_roots_give_half_steps() {
    let l = basis();
    let a = l.map(|x| times(&x, &S));
    let b = l.map(|x| times(&x, &conj(&S)));
    let total = add(&a[0], &add(&S, &S));
    let mut units = [false; 8];
    let mut counts = [0; 3];
    let mut seen = std::collections::BTreeSet::new();
    for lambda in wilson_roots() {
        assert!(preserves(lambda, &l, 1));
        assert!(preserves(lambda, &b, 2));
        let works = preserves(lambda, &a, 2);
        assert_eq!(works, even(lambda));
        assert_eq!(works, contains(&a, 2, &twisted(lambda, total)));
        if !works {
            counts[2] += 1;
            continue;
        }
        let image = d8_coordinates(lambda);
        let across = image[..4].iter().sum::<i64>().rem_euclid(2);
        assert_eq!(across, lambda[0].rem_euclid(2));
        counts[across as usize] += 1;
        assert!(seen.insert(image));
        if lambda[0] == 2
            && let Some(j) = lambda[1..].iter().position(|&x| x == 2)
        {
            units[j + 1] = true;
        }
        // Three identical blocks, up to a swap. Doubling the Gram in each
        // block multiplies the full Gram determinant by 2^24.
        let image = l.map(|x| twisted(lambda, x));
        for i in 0..8 {
            for j in 0..=i {
                assert_eq!(dot(&image[i], &image[j]), 2 * dot(&l[i], &l[j]));
            }
        }
    }
    for i in 0..8 {
        for j in 0..i {
            for a in [-1, 1] {
                for b in [-1, 1] {
                    let mut root = [0; 8];
                    (root[i], root[j]) = (a, b);
                    assert!(seen.remove(&root));
                }
            }
        }
    }
    assert!(seen.is_empty());
    assert_eq!(units, std::array::from_fn(|j| matches!(j, 2 | 3 | 7)));
    assert_eq!(counts, [48, 64, 128]);
}

fn j(i: usize, v: Oct) -> Oct {
    twisted(unit(i).map(|x| 2 * x), v)
}

#[test]
fn opposite_turns_reach_the_same_sublattice() {
    // Each operator acts identically on all three blocks. Composition is
    // associative even though the octonion product is not.
    let z = |v| j(2, j(3, v));
    let f = |sign: i64, v| add(&v, &j(2, v).map(|x| sign * x));
    let op = |[a, b, c]: [i64; 3], v| {
        let (x, y, z) = (j(2, v), j(3, v), z(v));
        std::array::from_fn(|i| a * x[i] + b * y[i] + c * z[i])
    };
    for i in 0..8 {
        let v = unit(i);
        let omega = if matches!(i, 0 | 2 | 3 | 7) { -1 } else { 1 };
        assert_eq!(z(j(7, v)), v.map(|x| omega * x));
        // The signed split is a fourth requirement, not a fourth
        // independent half step. Check the composition before reduction.
        let plus = add(&v, &z(j(7, v)));
        let after_j = add(&plus, &j(7, plus));
        let after_y = add(&after_j, &j(3, after_j));
        assert_eq!(f(1, after_y), add(&plus, &j(3, plus)).map(|c| 2 * c));
        assert_eq!(z(v), j(7, v).map(|x| -omega * x));
        assert_eq!(j(2, j(2, v)), v.map(|x| -x));
        assert_eq!(f(-1, v), f(1, j(2, v).map(|x| -x)));
        for sign in [-1, 1] {
            let moved = f(sign, v);
            assert_eq!(f(-sign, moved), v.map(|x| 2 * x));
            assert_eq!(f(sign, moved), j(2, v).map(|x| 2 * sign * x));
            assert_eq!(f(sign, j(3, v)) == j(7, moved), sign == -omega);
        }
        for [a, b, c] in [[1, 0, 0], [0, 1, 0], [0, 0, 1]] {
            let golden = [b, a + b, -c];
            let plastic = [b, c, a + b];
            assert_eq!(op(plastic, f(1, v)), f(1, op(golden, v)));
            assert_eq!(op(golden, f(-1, v)), f(-1, op(plastic, v)));
        }
    }
}

#[test]
fn reading_the_sign_between_half_steps_removes_interference() {
    // Real and imaginary numerators, in one of three identical blocks.
    let norm = |[r, s]: [Oct; 2]| dot(&r, &r) + dot(&s, &s);
    let half = |z: [Oct; 2]| z.map(|v| add(&v, &j(2, v))); // denominator √2
    let pauli = |axis, [r, s]: [Oct; 2]| [j(axis, s).map(|x| -x), j(axis, r)];
    let project = |sign: i64, z: [Oct; 2]| {
        let y = pauli(3, z);
        std::array::from_fn(|i| add(&z[i], &y[i].map(|x| sign * x))) // denominator 2
    };
    let mut counts = [0; 2];
    for i in 0..8 {
        let v = unit(i);
        let omega = dot(&v, &j(2, j(3, j(7, v))));
        assert_eq!(omega.abs(), 1);
        counts[usize::from(omega > 0)] += 1;

        // Start in the positive iY eigenspace. On this state and its
        // iX mate, iJ acts as omega times the second Pauli matrix.
        let start = [v, j(3, v)];
        let mate = pauli(2, start);
        assert_eq!(pauli(3, start), start);
        assert_eq!(pauli(3, mate), mate.map(|x| x.map(|t| -t)));
        assert_eq!(pauli(2, mate), start);
        assert_eq!(
            pauli(7, start),
            [mate[1].map(|x| -omega * x), mate[0].map(|x| omega * x)]
        );

        let once = half(start);
        let twice = half(once);
        assert_eq!([norm(start), norm(once), norm(twice)], [2, 4, 8]);
        assert_eq!(twice, start.map(|x| j(2, x).map(|t| 2 * t)));
        let signs = [1, -1];
        assert_eq!(signs.map(|s| norm(project(s, twice))), [0, 32]);
        for middle in signs {
            let branch = project(middle, once);
            assert_eq!(norm(branch), 8); // probability 8/16
            let last = half(branch);
            assert_eq!(signs.map(|s| norm(project(s, last))), [32, 32]); // joint, /128
        }
    }
    assert_eq!(counts, [4, 4]);
}

type Probe = [Oct; 3];
const WALK: [usize; 7] = [2, 3, 2, 7, 2, 3, 2];

fn walk_probes() -> [Probe; 3] {
    let w = [0, 2, 0, 0, 2, 0, 2, 2];
    let minus = w.map(|n| -n);
    [
        [times(&S, &S), S, S],
        [w, minus, [0; 8]],
        [[0; 8], w, minus],
    ]
}

/// L with the sublattices A = Ls and B = L conjugate(s).
fn sublattices() -> [Basis; 3] {
    let l = basis();
    [l, l.map(|x| times(&x, &S)), l.map(|x| times(&x, &conj(&S)))]
}

fn is_shortest([l, a, b]: &[Basis; 3], [x, y, z]: &Probe) -> bool {
    [x, y, z].iter().all(|v| contains(l, 1, v))
        && [add(x, y), add(y, z), add(z, x)]
            .iter()
            .all(|v| contains(b, 2, v))
        && contains(a, 2, &add(&add(x, y), z))
        && dot(x, x) + dot(y, y) + dot(z, z) == 32
}

fn check_shortest(probe: Probe) {
    assert!(is_shortest(&sublattices(), &probe), "{probe:?}");
}

fn pullback(probe: Probe, time: usize) -> [i64; 24] {
    // Inverse prefix: reverse order, negative turns.
    let pulled = probe.map(|block| {
        WALK[..time]
            .iter()
            .rev()
            .fold(block, |v, &axis| j(axis, v).map(|n| -n))
    });
    std::array::from_fn(|i| pulled[i / 8][i % 8])
}

fn pairing(x: &[i64; 24], y: &[i64; 24]) -> i128 {
    let entry: i64 = x.iter().zip(y).map(|(a, b)| a * b).sum();
    assert_eq!(entry % 8, 0);
    i128::from(entry / 8)
}

fn walk_rows() -> [[i64; 24]; 24] {
    let probes = walk_probes();
    std::array::from_fn(|r| pullback(probes[r % 3], r / 3))
}

/// The walk with `q, r` at instants 6 and 7 replaced by the shortest probes
/// `(a, −a, 0), (0, a, −b)`: unit Gram determinant, so a basis of Λ.
fn wilson_basis() -> [[i64; 24]; 24] {
    let a = [2, 2, 2, 0, 2, 0, 0, 0];
    let b = [-2, 2, -2, 0, 2, 0, 0, 0];
    let mut basis = walk_rows();
    for (slot, probe) in [
        (1, [a, a.map(|v| -v), [0; 8]]),
        (2, [[0; 8], a, b.map(|v| -v)]),
    ] {
        for t in [6, 7] {
            basis[3 * t + slot] = pullback(probe, t);
        }
    }
    let mut gram = basis
        .each_ref()
        .map(|x| basis.each_ref().map(|y| pairing(x, y)));
    let det = morph::determinant_in_place(&mut gram.each_mut().map(|row| &mut row[..]));
    assert_eq!(det.map(i128::abs), Some(1));
    basis
}

// Turyn columns in the cyclic Golay frame: seven hours, then the kind point.
const GOLAY_PLACES: [[usize; 8]; 3] = [
    [0, 1, 5, 7, 6, 11, 23, 9],
    [2, 13, 3, 17, 8, 4, 14, 16],
    [19, 22, 20, 21, 15, 18, 10, 12],
];

fn wilson_in_golay(blocks: Probe) -> [i32; 24] {
    let mut x = [0; 24];
    for ([r, a, b, c, d, e, f, g], row) in blocks.into_iter().zip(GOLAY_PLACES) {
        for (j, value) in row.into_iter().zip([a, g, f, e, d, c, b, -r]) {
            x[j] = i32::try_from(value).unwrap();
        }
    }
    x
}

#[test]
fn signed_wilson_blocks_land_on_the_first_golay_trio() {
    use morph::experimental::leech::{Trio, contains_golay_coordinates};

    let trio = Trio::first();
    assert_eq!(
        GOLAY_PLACES.map(|row| row.into_iter().fold(0_u32, |bits, j| bits | 1 << j)),
        trio.octads()
    );

    // The basis has Gram determinant one. Inclusion and equal covolume give equality.
    let lattices = sublattices();
    for w in wilson_basis() {
        let blocks = std::array::from_fn(|i| w[8 * i..8 * i + 8].try_into().unwrap());
        assert!(is_shortest(&lattices, &blocks));
        let x = wilson_in_golay(blocks);
        assert!(contains_golay_coordinates(&x));
        let energies = blocks.map(|v| u8::try_from(dot(&v, &v) / 8).unwrap());
        assert_eq!(trio.read(&x), Some(energies));
    }

    // Cancel just the real sign on the odd probe or the hour reversal on the even one.
    let [mut odd, mut even, _] = walk_probes();
    for probe in [odd, even] {
        assert!(contains_golay_coordinates(&wilson_in_golay(probe)));
    }
    for block in &mut odd {
        block[0] = -block[0];
    }
    for block in &mut even {
        block[2..].reverse();
    }
    assert!(!contains_golay_coordinates(&wilson_in_golay(odd)));
    assert!(!contains_golay_coordinates(&wilson_in_golay(even)));
}

#[test]
fn three_shortest_probes_read_a_closed_walk_at_every_binary_precision() {
    for probe in walk_probes() {
        check_shortest(probe);
    }
    for i in 0..8 {
        let end = WALK.iter().fold(unit(i), |v, &axis| j(axis, v));
        assert_eq!(j(7, end).map(|n| -n), unit(i));
    }
    let rows = walk_rows();
    let mut gram = rows
        .each_ref()
        .map(|x| rows.each_ref().map(|y| pairing(x, y)));
    let det = morph::determinant_in_place(&mut gram.each_mut().map(|row| &mut row[..])).unwrap();
    assert_eq!(det, 3969_i128.pow(2));
    println!("Wilson reading index {}", det.isqrt());
    // At odd primes a row and its Ω mate separate by adding and
    // subtracting. Reduce the two 12-slot sections independently.
    let mut factors = [1; 24];
    for (axes, prime, count) in [([1, 4, 5, 6], 3, 4), ([0, 2, 3, 7], 7, 2)] {
        let section: [[i64; 12]; 12] =
            std::array::from_fn(|r| std::array::from_fn(|i| rows[r][8 * (i / 4) + axes[i % 4]]));
        let smith = morph::experimental::bridge::smith(12, &section).unwrap();
        assert_eq!(smith.rank(), 12);
        for (i, &n) in smith.factors().iter().enumerate() {
            let odd = n >> n.trailing_zeros();
            assert_eq!(odd, if i < 12 - count { 1 } else { prime });
            factors[12 + i] *= odd;
        }
    }
    assert_eq!(factors[..20], [1; 20]);
    assert_eq!(factors[20..], [3, 3, 21, 21]);
    println!("Smith: 20 ones then {:?}", &factors[20..]);
}

#[path = "walk_repairs.rs"]
mod walk_repairs;

#[path = "replacement.rs"]
mod replacement;

#[path = "rotations.rs"]
mod rotations;

#[path = "transport.rs"]
mod transport;

#[path = "planes.rs"]
mod planes;

#[test]
fn signed_sections_share_six_parity_tests_with_the_half_step() {
    let l = basis();
    let a = l.map(|x| times(&x, &S));
    let b = l.map(|x| times(&x, &conj(&S)));
    let in_leech = |v: &[Oct; 3]| {
        v.iter().all(|x| contains(&l, 1, x))
            && (0..3).all(|i| contains(&b, 2, &add(&v[i], &v[(i + 1) % 3])))
            && contains(&a, 2, &add(&add(&v[0], &v[1]), &v[2]))
    };
    let mut split_det = 1_i128;
    for (axes, odd_sum) in [([0, 2, 3, 7], 2), ([1, 4, 5, 6], 0)] {
        // Restrict Wilson's three tests to a four-space. Since 4Z^8
        // lies in 2L, these 256 residue classes exhaust the integer inputs.
        for mask in 0_i64..256 {
            let mut v = [0; 8];
            for (i, &axis) in axes.iter().enumerate() {
                v[axis] = 2 * ((mask >> (2 * i)) & 3);
            }
            let sum = v.iter().sum::<i64>() / 2;
            let even = axes.iter().all(|&i| v[i] % 4 == 0);
            let odd = axes.iter().all(|&i| v[i] % 4 == 2);
            assert_eq!(contains(&l, 1, &v), sum % 2 == 0);
            assert_eq!(contains(&b, 2, &v), even);
            assert_eq!(
                contains(&a, 2, &v),
                (even && sum % 4 == 0) || (odd && sum % 4 == odd_sum)
            );
        }

        // Embed ordinary section coordinates into the doubled blocks.
        let embed = |u: [i64; 12]| {
            let mut v = [[0; 8]; 3];
            for (i, x) in u.into_iter().enumerate() {
                v[i / 4][axes[i % 4]] = 2 * x;
            }
            v
        };
        let mut shortest = 0;
        for i in 0..12 {
            for k in 0..i {
                for x in [-2, 2] {
                    for y in [-2, 2] {
                        let mut u = [0; 12];
                        (u[i], u[k]) = (x, y);
                        shortest += usize::from(in_leech(&embed(u)));
                    }
                }
            }
        }
        assert_eq!(shortest, 264);

        // A spinor steps coordinate zero by one. The remaining columns
        // generate twice the even-sum lattice on the other eleven slots.
        let columns = std::array::from_fn::<_, 12, _>(|i| {
            let mut u = [0; 12];
            match i {
                0 => {
                    u.fill(1);
                    u[0] -= odd_sum;
                }
                11 => u[11] = 4,
                _ => (u[i], u[i + 1]) = (2, -2),
            }
            embed(u)
        });
        assert!(columns.iter().all(in_leech));
        let mut gram = columns.each_ref().map(|x| {
            columns.each_ref().map(|y| {
                let raw = (0..3).map(|i| dot(&x[i], &y[i])).sum::<i64>();
                assert_eq!(raw % 8, 0);
                i128::from(raw / 8)
            })
        });
        let det = morph::determinant_in_place(&mut gram.each_mut().map(|r| &mut r[..])).unwrap();
        assert_eq!(det, 1 << 12);
        split_det *= det;

        // Either section represents S/2Λ exactly once modulo its double.
        // Membership in FΛ means Fv/2 is in Λ, since F² = 2X.
        let halves = columns.map(|v| v.map(|x| add(&x, &j(2, x)).map(|c| c / 2)));
        let mut shared = 0;
        let mut joint_kernel = 0;
        for mask in 0..1 << 12 {
            let mut sum = [[0; 8]; 3];
            for (i, column) in halves.iter().enumerate() {
                if mask & (1 << i) != 0 {
                    for (x, y) in sum.iter_mut().zip(column) {
                        *x = add(x, y);
                    }
                }
            }
            shared += usize::from(in_leech(&sum));
            // Test (I+Y)(I+X) on S modulo 2Λ. The opposite order
            // differs by twice an integral operator.
            joint_kernel += usize::from(in_leech(&sum.map(|x| add(&x, &j(3, x)))));
        }
        assert_eq!(shared, 1 << 6);
        assert_eq!(joint_kernel, 1 << 9);
        if odd_sum == 0 {
            let spinor = columns[0].map(|v| {
                let y = add(&v, &j(3, v));
                add(&y, &j(2, y))
            });
            assert_eq!(spinor, embed([2, 2, -2, 2, 2, 2, -2, 2, 2, 2, -2, 2]));
        }
    }
    assert_eq!(split_det, 4096_i128.pow(2)); // Λ is unimodular.

    let root = [4, 0, 0, 4, 0, 0, 0, 0];
    assert!(in_leech(&[root, [0; 8], [0; 8]]));
    let preimage = add(&root, &j(2, root).map(|x| -x)).map(|x| x / 2);
    assert_eq!(preimage, [2, 0, -2, 2, 0, 0, 0, -2]);
    assert!(!in_leech(&[preimage, [0; 8], [0; 8]]));
    let w = [0, 2, 0, 0, 2, 0, 2, 2];
    assert!(in_leech(&[w, w.map(|x| -x), [0; 8]]));
    let image = add(&w, &j(2, w));
    assert_eq!([0, 2, 3, 7].map(|i| image[i]), [0, 0, -2, 2]);
}

#[path = "split.rs"]
mod split;

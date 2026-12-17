//! The same split action on each Wilson block. Words run left to right.
use super::{Basis, Oct, S, contains, dot, sublattices};
use crate::cross;
use std::array::from_fn;
use std::collections::VecDeque;

type Matrix = [[i64; 3]; 3];
const I: Matrix = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
const T: Matrix = [[0, 1, 0], [0, 0, 1], [1, 1, 0]];
const G: Matrix = [[0, 1, 0], [1, 1, 0], [0, 0, -1]];

fn apply(w: Matrix, [x, y, z]: [i64; 3]) -> [i64; 3] {
    w.map(|[a, b, c]| a * x + b * y + c * z)
}

fn product(w: Matrix, v: Matrix) -> Matrix {
    w.map(|[a, b, c]| from_fn(|j| a * v[0][j] + b * v[1][j] + c * v[2][j]))
}

fn word(ticks: &[u8]) -> Matrix {
    ticks.iter().fold(I, |w, tick| match tick {
        b'T' => product(T, w),
        b'G' => product(G, w),
        _ => unreachable!(),
    })
}

fn dual([a, b, c]: Matrix) -> Matrix {
    [cross(b, c), cross(c, a), cross(a, b)]
}

fn inverse(w: Matrix) -> Matrix {
    let v = dual(w);
    from_fn(|i| from_fn(|j| v[j][i]))
}

// Doubled Wilson input → integral split coordinates → quadrupled Wilson output.
fn split([r, h, i, d, j, t, u, s]: Oct) -> Oct {
    [r + d, s - h, t - i, -u - j, s + h, t + i, -u + j, r - d].map(|x| {
        assert_eq!(x % 2, 0);
        x / 2
    })
}

fn wilson([r, a, b, c, x, y, z, d]: Oct) -> Oct {
    [r + d, x - a, y - b, r - d, z - c, y + b, -z - c, x + a].map(|v| 2 * v)
}

fn paired(w: Matrix) -> impl Fn(Oct) -> Oct {
    let v = dual(w);
    move |[r, a, b, c, x, y, z, d]| {
        let [a, b, c] = apply(w, [a, b, c]);
        let [x, y, z] = apply(v, [x, y, z]);
        [r, a, b, c, x, y, z, d]
    }
}

fn keeps(base: &Basis, scale: i64, action: impl Fn(Oct) -> Oct) -> bool {
    base.iter()
        .all(|&x| contains(base, 2 * scale, &wilson(action(split(x)))))
}

fn returns([l, a, b]: &[Basis; 3], action: impl Fn(Oct) -> Oct) -> bool {
    keeps(l, 1, &action) && keeps(a, 2, &action) && keeps(b, 2, action)
}

#[test]
fn split_clocks_return_the_additive_wilson_lattice_but_not_its_shortest_shell() {
    let [l, a, b] = sublattices();
    for (tick, half) in [(T, 7), (G, 3)] {
        let mut w = I;
        for n in 0..=2 * half {
            for (base, scale, period) in [(&l, 1, half), (&a, 2, 2 * half), (&b, 2, half)] {
                assert_eq!(keeps(base, scale, paired(w)), n % period == 0);
            }
            // The same total fails at both maximal proper divisors.
            let image = wilson(paired(w)(split(a[0])));
            if n == 2 {
                assert_eq!(dot(&image, &a[0]).rem_euclid(16), 12);
            }
            if n == half {
                assert_eq!(dot(&image, &a[1]).rem_euclid(16), 8);
            }
            if n == 2 * half {
                assert!(energy(w) > energy(I));
            }
            w = product(tick, w);
        }
    }
}

// Energy of the image of (2s, 0, 0), clearing the chart scale and metric factor.
fn energy(w: Matrix) -> i64 {
    let x = wilson(paired(w)(split(S.map(|v| 2 * v))));
    let square = dot(&x, &x);
    assert_eq!(square % 32, 0);
    square / 32
}

fn key(w: Matrix) -> usize {
    w.iter().flatten().fold(0, |n, x| 4 * n + (x & 3) as usize)
}

// Wh and W send the lattice to the same position. Mark the whole coset but
// expand and test just one representative. Inverse edges price forward repair.
fn distances(steps: [Matrix; 2], expected: [usize; 15]) -> Vec<u8> {
    let bases = sublattices();
    let j = word(b"GGTTTGTTTGGG");
    let stabilizer: [Matrix; 16] = from_fn(|bits| {
        let [a, b, c] = [1_usize, 2, 4].map(|mask| 2 * i64::from(bits & mask != 0));
        let k = [
            [1 + (a ^ b), a, b],
            [a, 1 + (a ^ c), c],
            [b, c, 1 + (b ^ c)],
        ];
        let h = if bits < 8 { k } else { product(j, k) };
        assert!(returns(&bases, paired(h)));
        assert_eq!(h.iter().flatten().all(|x| x & 3 != 2), bits == 0);
        h
    });
    let mut distance = vec![u8::MAX; 1 << 18];
    let mut counts = [0_usize; 15];
    let mut queue = VecDeque::from([(I, 0)]);
    while let Some((w, d)) = queue.pop_front() {
        if distance[key(w)] != u8::MAX {
            continue;
        }
        assert_eq!(returns(&bases, paired(w)), d == 0);
        counts[d as usize] += 1;
        for h in stabilizer {
            let slot = &mut distance[key(product(w, h))];
            assert_eq!(*slot, u8::MAX);
            *slot = d;
        }
        for step in steps {
            queue.push_back((product(step, w), d + 1));
        }
    }
    assert_eq!(counts.iter().sum::<usize>() * 16, 168 * 256);
    assert_eq!(counts, expected);
    distance
}

#[test]
fn fourteen_forward_ticks_repair_every_known_wilson_position() {
    let bases = sublattices();
    let out = distances(
        [T, G],
        [
            1, 2, 4, 8, 16, 32, 61, 114, 200, 344, 524, 638, 513, 211, 20,
        ],
    );
    let distance = distances(
        [T, G].map(inverse),
        [
            1, 2, 4, 8, 15, 30, 58, 111, 207, 339, 522, 638, 531, 205, 17,
        ],
    );
    for (w, there, back) in [
        (&b"TTTTTT"[..], 6, 8),
        (b"TTGTGG", 6, 10),
        (b"GGGTGTTGTTTGT", 13, 14),
        (b"TTTTGGTTTGGTTT", 14, 13),
    ] {
        let i = key(word(w));
        assert_eq!((out[i], distance[i]), (there, back));
    }
    for (there, &back) in out.into_iter().zip(&distance) {
        if there != u8::MAX {
            assert!(there + back <= 27);
        }
    }
    assert_eq!(distance[key(T)], 8);
    assert_eq!(distance[key(word(b"TGTGTTTG"))], 14);
    assert!(returns(&bases, paired(word(b"TGGTTGGTG"))));
    for n in 1..=6 {
        for bits in 0..1 << n {
            // Low bit first: the mixed return is GGTGGT.
            let w = (0..n).fold(I, |w, i| {
                product(if bits & (1 << i) == 0 { G } else { T }, w)
            });
            assert_eq!(
                distance[key(w)] == 0,
                n == 6 && matches!(bits, 0 | 0b100100)
            );
        }
    }
    assert_eq!(energy(I), 4);
    assert_eq!(energy(word(b"GGTGGT")), 28);
}

fn conjugate([a, u, v, w, x, y, z, b]: Oct) -> Oct {
    [b, -u, -v, -w, -x, -y, -z, a]
}

fn norm([a, u, v, w, x, y, z, b]: Oct) -> i64 {
    a * b - u * x - v * y - w * z
}

// Alternativity gives (pX)p = tr(pX)p − conjugate(X) for N(p) = 1.
// For residue tests only N(p) ≡ 1 is needed: the formula holds modulo four.
fn sandwich(p: Oct) -> impl Fn(Oct) -> Oct {
    assert_eq!(norm(p).rem_euclid(4), 1);
    move |x| {
        let [a, u, v, w, f, g, h, b] = x;
        let trace = dot(&p, &[a, f, g, h, u, v, w, b]);
        let bar = conjugate(x);
        from_fn(|i| trace * p[i] - bar[i])
    }
}

#[test]
fn a_trace_two_probe_keeps_the_marking_but_no_odd_trace_can() {
    let bases = sublattices();
    let p = [0, 4, 3, 2, 4, -3, -4, 2];
    assert_eq!(norm(p), 1);
    let probe = sandwich(p);
    assert!(returns(&bases, &probe));
    for x in bases[0].map(split) {
        assert_eq!(sandwich(conjugate(p))(probe(x)), x);
    }
    // The home probe fails on the moved lattice; the uniform probe survives.
    let uniform = [5, 4, 0, 0, -4, 0, 0, -3];
    assert_eq!(norm(uniform), 1);
    for w in [T, word(b"TTTTTT"), word(b"TTGTGG")] {
        let pull = paired(inverse(w));
        assert!(!returns(&bases, sandwich(pull(p))));
        assert!(returns(&bases, sandwich(pull(uniform))));
    }

    let s = split(S);
    assert_eq!(s[0] + s[7], -1);
    let mut residues = std::collections::BTreeSet::new();
    for bits in 0..256 {
        let mut x = [0; 8];
        for (i, &v) in bases[0].iter().enumerate() {
            if bits & (1 << i) != 0 {
                x = super::add(&x, &split(v));
            }
        }
        assert_eq!(norm(x) % 2, 0);
        residues.insert(x.map(|v| v & 1));
    }
    assert_eq!(residues.len(), 16);
    assert!(!residues.contains(&[1, 0, 0, 0, 0, 0, 0, 1]));
}

#[test]
fn only_scalar_residues_mod_four_preserve_every_switched_marking() {
    let bases = sublattices();
    let pull = paired(inverse(T));
    for bits in 0_i64..1 << 16 {
        let p = from_fn(|i| (bits >> (2 * i)) & 3);
        if norm(p).rem_euclid(4) != 1 {
            continue;
        }
        let mut q = p;
        let keeps_six = (0..6).all(|_| {
            let kept = returns(&bases, sandwich(q));
            q = pull(q);
            kept
        });
        let scalar = matches!(p, [1, 0, 0, 0, 0, 0, 0, 1] | [3, 0, 0, 0, 0, 0, 0, 3]);
        assert_eq!(keeps_six, scalar, "{p:?}");
    }
}

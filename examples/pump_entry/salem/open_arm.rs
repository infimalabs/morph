//! The descending reflection order matters for the reset, not just the law.
use morph::experimental::cartan::{Cartan, characteristic, determinant};

#[path = "choices.rs"]
mod choices;

fn lap<const N: usize>(c: &[Vec<i64>], x: [i64; N]) -> [i64; N] {
    std::array::from_fn(|i| c[i].iter().zip(x).map(|(a, b)| a * b).sum())
}

fn open([h, s, m, n]: [i64; 4]) -> [i64; 4] {
    [2 * h - s - n, h - s, h - n, m - n]
}

// Interleave the two entries, one pair per coefficient 1, L, J, JL.
// For the second entry y, (1+J)y has coefficients (a-c,b-d,a,b).
// Multiplication by (1-L) sends each golden pair (p,q) to (p-q,-p).
fn joint_lap([x, a, y, b, z, c, w, d]: [i64; 8]) -> [i64; 8] {
    [
        a - c,
        x - c + d,
        b - d,
        y + c,
        a,
        z + a - c - b + d,
        b,
        w - a + c,
    ]
}

#[test]
fn same_closed_lap_has_two_different_integer_resets() {
    let c = Cartan::star([1, 2, 4]).unwrap().coxeter_element().unwrap();
    let power = |n, v| (0..n).fold(v, |x, _| lap(&c, x));
    let column = |j: usize| std::array::from_fn::<_, 8, _>(|i| i64::from(i == j));
    let golden = |x| {
        let (a, b) = (power(3, x), power(27, x));
        std::array::from_fn(|i| a[i] + b[i])
    };
    let third = |x| power(10, x);
    let sum = |x: [i64; 8], y: [i64; 8]| std::array::from_fn(|i| x[i] + y[i]);
    let u = sum(column(0), column(1));
    let v = sum(u, column(2));
    assert_eq!(golden(u), sum(column(0), column(4)));
    assert_eq!(third(v), column(4));
    let minor = |chart: &dyn Fn([i64; 8]) -> [i64; 8]| {
        // The first four columns are the identity, so only this minor remains.
        let bottom: Vec<_> = (0..4).map(|j| chart(column(j))[4..].to_vec()).collect();
        determinant(&bottom)
    };
    assert_eq!(minor(&golden), Some(1));
    assert_eq!(minor(&third), Some(-1));
    // The connected fork 0124 cannot serve instead: two omitted rows agree.
    for j in [0, 1, 2, 4] {
        let image = golden(column(j));
        assert_eq!(image[6], image[7]);
    }
    for j in 0..4 {
        let z = column(j);
        let mut p = [0; 8];
        p[..4].copy_from_slice(&open(z[..4].try_into().unwrap()));
        let mut a = p;
        a[0] -= z[0];
        let closed = lap(&c, z);
        assert_eq!(closed, sum(a, golden(u).map(|x| x * z[0])));
        assert_eq!(closed, sum(p, third(v).map(|x| x * z[0])));
    }

    let expand = |basis: &[Vec<i64>], v: [i64; 8]| {
        std::array::from_fn(|i| basis.iter().zip(v).map(|(b, a)| b[i] * a).sum::<i64>())
    };
    for seed in 0..8 {
        let e = column(seed);
        let f = lap(&c, e);
        let (g, h) = (golden(e), golden(f));
        // Store the eight columns as rows. Transposing preserves the sign.
        let mut basis = [e, f, g, h, third(e), third(f), third(g), third(h)].map(Vec::from);
        assert_eq!(determinant(&basis), Some(-1));
        let mut rhs = vec![0; 8];
        for j in 0..8 {
            // Cramer with determinant -1. Restore each column before reuse.
            let root = column(j);
            rhs.copy_from_slice(&root);
            let pair = std::array::from_fn(|i| {
                std::mem::swap(&mut basis[i], &mut rhs);
                let value = -determinant(&basis).unwrap();
                std::mem::swap(&mut basis[i], &mut rhs);
                value
            });
            assert_eq!(expand(&basis, pair), root);
            assert_eq!(expand(&basis, joint_lap(pair)), lap(&c, root));
        }
        if seed == 0 {
            let mixed = [1, 0, 0, 0, 0, 0, 0, 1];
            let before = expand(&basis, mixed);
            assert_eq!(before, [8, 4, 5, 3, 6, 5, 4, 2]);
            assert_eq!(joint_lap(mixed), [0, 2, -1, 0, 0, 1, 0, 0]);
            let after = expand(&basis, joint_lap(mixed));
            assert_eq!(after, [7, 4, 5, 2, 6, 4, 3, 2]);
            assert_eq!(lap(&c, before), after);
        }
    }
}

type JointFrame = [[i64; 8]; 4];

fn check_root_pairs(paths: &[[JointFrame; 5]; 8]) {
    let labels = [
        (0, 4),
        (4, 1),
        (1, 4),
        (0, 1),
        (4, 1),
        (1, 0),
        (2, 0),
        (1, 2),
    ];
    let mut rows = std::array::from_fn::<_, 8, _>(|_| vec![0; 8]);
    for (&(a, b), first) in labels.iter().zip(paths) {
        for (dst, src) in rows[..4].iter_mut().zip(&first[0]) {
            dst.copy_from_slice(src);
        }
        let mut counts = [0; 4];
        for (&(u, v), second) in labels.iter().zip(paths) {
            // Remove the common lap; C^5 is a coefficient unit.
            for (k, frame) in second.iter().enumerate() {
                let (p, q) = ((u + k) % 5, (v + k) % 5);
                let class = if (a, b) == (p, q) {
                    0
                } else if a == p || b == q {
                    1
                } else if (a, b) == (q, p) {
                    2
                } else {
                    3
                };
                for (dst, src) in rows[4..].iter_mut().zip(frame) {
                    dst.copy_from_slice(src);
                }
                assert_eq!(determinant(&rows).unwrap().abs(), [0, 4, 9, 1][class]);
                counts[class] += 6;
            }
        }
        assert_eq!(counts, [12, 72, 12, 144]);
    }
}

#[test]
fn every_root_supplies_a_joint_basis_unless_the_skip_is_a_multiple_of_five() {
    let c = Cartan::star([1, 2, 4]).unwrap().coxeter_element().unwrap();
    let mut roots = std::collections::BTreeSet::new();
    let mut simples = 0;
    let mut paths = [[[[0; 8]; 4]; 5]; 8];
    // One path sum from the hub to every endpoint, including the hub.
    let mut path = [0; 8];
    for end in 0..8 {
        if matches!(end, 2 | 4) {
            path[1..end].fill(0);
        }
        path[end] = 1;
        let mut x = path;
        let orbit: [[i64; 8]; 30] = std::array::from_fn(|_| {
            let now = x;
            x = lap(&c, x);
            assert!(roots.insert(now));
            now
        });
        assert_eq!(x, orbit[0]);
        let simple = |v: &[i64; 8]| v.iter().map(|a| a.abs()).sum::<i64>() == 1;
        if orbit.iter().any(simple) {
            simples += 1;
        }
        let at = |k: usize| orbit[k % 30];
        let golden = |k| std::array::from_fn::<_, 8, _>(|i| at(k + 3)[i] + at(k + 27)[i]);
        paths[end] = std::array::from_fn(|k| [at(k), golden(k), at(k + 10), golden(k + 10)]);
        let mut basis = [
            at(0),
            at(1),
            golden(0),
            golden(1),
            at(10),
            at(11),
            golden(10),
            golden(11),
        ]
        .map(Vec::from);
        for k in 1..=30 {
            if k % 5 == 0 {
                // C^k = (-J²)^(k/5); no second generator. The first
                // four independent translates are certified by k=1.
                let sign = if k % 10 == 0 { 1 } else { -1 };
                assert_eq!(at(k), at(20 * (k / 5)).map(|a| sign * a));
            } else {
                for (j, column) in [at(k), golden(k), at(k + 10), golden(k + 10)]
                    .into_iter()
                    .enumerate()
                {
                    basis[2 * j + 1].copy_from_slice(&column);
                }
                assert_eq!(determinant(&basis), Some(-1));
            }
        }
        // Undo a two-lap skip: Ce = -LJe - LJ² C²e.
        let (a, b) = (golden(10), golden(22));
        assert_eq!(at(1), std::array::from_fn(|i| -a[i] - b[i]));
    }
    assert_eq!((roots.len(), simples), (240, 4));
    check_root_pairs(&paths);
}

#[test]
fn short_site_counts_ordered_maximal_gaps() {
    let mut z = [1, 1, 0, 0];
    for length in 0_u32..=16 {
        // Occupy both endpoints. A legal word has neither adjacent ones
        // nor a run of three zeros (the middle zero would be insertable).
        let count = (0..1_u32 << (length + 1))
            .filter(|&w| w & 1 != 0 && w >> length == 1 && w & (w >> 1) == 0)
            .filter(|&w| (0..length.saturating_sub(1)).all(|i| w >> i & 7 != 0))
            .count();
        let [h, s, m, n] = z;
        assert_eq!(h, s + m);
        assert_eq!(s, count as i64);
        z = open(z);
        assert_eq!([z[1], z[2] - z[3], z[3]], [m, s, m - n]);
    }
}

fn first_echo<const N: usize>() {
    let length = N - 4;
    let star = Cartan::star([1, 2, length]).unwrap();
    let mut c = star.coxeter_element().unwrap();
    // All basis inputs, including a loaded tip, check the signed feedback.
    for j in 0..N {
        let x = std::array::from_fn::<_, N, _>(|i| i64::from(i == j));
        let y = lap(&c, x);
        let mut core = open(x[..4].try_into().unwrap());
        core[0] -= x[N - 1];
        assert_eq!(y[..4], core);
        for i in 4..N {
            assert_eq!(y[i], x[if i == 4 { 0 } else { i - 1 }] - x[N - 1]);
        }
        // Invert the native sweep from its output, including the loaded tip.
        let tip = y[1] + y[2] - y[0];
        let hub = y[4] + tip;
        let far = hub - y[2];
        assert_eq!(x[..4], [hub, hub - y[1], far + y[3], far]);
        assert_eq!(x[N - 1], tip);
        for i in 5..N {
            assert_eq!(x[i - 1], y[i] + tip);
        }
    }

    // Use 2C_g throughout: tick t carries denominator 2^t, and coefficient
    // k of the monic characteristic polynomial gains a factor 2^(N-k).
    for entry in c.iter_mut().flatten() {
        *entry *= 2;
    }
    let outbound = super::mul(&[0, -1, -1, 0, 1], &[1; N][..=length]);
    let cofactor = [1, 2, 2, 1];
    for twice_gain in [0, 1, 2] {
        c[0][N - 1] = -twice_gain;
        let law = characteristic(&c).unwrap();
        for (k, &coefficient) in law.iter().enumerate() {
            let feedback = twice_gain * cofactor.get(k).copied().unwrap_or(0);
            let expected = 2 * outbound[k] + i128::from(feedback);
            assert_eq!(2 * i128::from(coefficient), expected << (N - k));
        }

        for seed in [1, -3] {
            let mut z = [seed, 1, 0, 0];
            let mut x = [0; N];
            x[..4].copy_from_slice(&z);
            for t in 0..=length {
                assert_eq!(x[..4], z.map(|a| a << t));
                assert_eq!(x[N - 1], if t == length { seed << t } else { 0 });
                x = lap(&c, x);
                z = open(z);
            }
            let mut core = z.map(|a| a << (length + 1));
            core[0] -= (twice_gain * seed) << length;
            assert_eq!(x[..4], core);
            let short = (2 * open(z)[1] - twice_gain * seed) << (length + 1);
            assert_eq!(lap(&c, x)[1], short);
        }
    }
}

#[test]
fn the_tip_returns_one_lap_before_the_gap_count_changes() {
    first_echo::<5>();
    first_echo::<8>();
    first_echo::<9>();
    first_echo::<10>();
}

#[test]
fn outgoing_history_recovers_the_bins_but_a_constant_return_is_invisible() {
    let c = Cartan::star([1, 2, 4]).unwrap().coxeter_element().unwrap();
    let advance = |x| lap::<8>(&c, x);
    let bins = |x: [i64; 8]| [x[3], x[2] - x[3], x[1]];
    let decode = |a, b, c| [b - a + c, a - c, c];
    let error = |x: [i64; 8]| x[0] - x[1] - x[2];

    // Every basis launch, including off-plane cores and preloaded arms.
    for j in 0..8 {
        let mut x = std::array::from_fn(|i| i64::from(i == j));
        let mut past = [0; 4];
        for e in past.iter_mut().rev() {
            *e = error(x);
            x = advance(x);
        }
        let [f, d, s] = bins(x);
        for (i, b) in [d + s, f + d, s, d].into_iter().enumerate() {
            assert_eq!(x[4 + i] - b, error(x) - past[i]);
        }
    }

    // A six-site arm agrees with the open ray through the sixth lap.
    let ray = Cartan::star([1, 2, 6]).unwrap().coxeter_element().unwrap();
    for [f, d, s] in [[1, 0, 0], [0, 1, 0], [0, 0, 1]] {
        let mut x = [f + d + s, s, f + d, f, 0, 0, 0, 0, 0, 0];
        for _ in 0..5 {
            x = lap(&ray, x);
        }
        let now = [x[8], x[7], x[6]];
        assert_eq!(now, [x[3], x[2] - x[3], x[1]]);
        let next = lap(&ray, x);
        assert_eq!([next[9], next[8], next[7]], now);
        assert_eq!(
            [next[8], next[7], next[6]],
            [now[1], now[2], now[0] + now[1]]
        );
    }

    let [a, b] = [[1, 0, 1], [0, 1, 0]].map(|[f, d, s]| {
        let h = f + d + s;
        let mut x = [h, s, f + d, f, 0, 0, 0, 0];
        for k in 1..=4 {
            let old = bins(x);
            x = advance(x);
            let [p, q, r] = bins(x);
            assert_eq!([r - p, p, q], old);
            if k >= 3 {
                assert_eq!(decode(x[4], x[5], x[6]), bins(x));
            }
        }
        let echo = advance(x);
        let [_, _, _, _, y1, y2, y3, y4] = echo;
        let lost = y1 - y3 - y4;
        assert_eq!(lost, h);
        assert_eq!(decode(y1 + lost, y2 + lost, y3 + lost), bins(echo));
        assert_eq!(bins(advance(echo)), [y1 - y3, y3, y2]);
        echo
    });
    assert_eq!(a[4..], [3, 2, 1, 0]);
    assert_eq!(b[4..], [3, 2, 1, 1]);
    assert_ne!(bins(a), bins(b));
    assert_eq!(bins(advance(a)), bins(advance(b)));
    assert_eq!([a, b].map(|x| advance(advance(x))[1]), [3, 2]);

    let mut loaded = [4, 2, 3, 2, 4, 3, 2, 1];
    for _ in 0..4 {
        assert_eq!(error(loaded), -1);
        loaded = advance(loaded);
    }
    assert_eq!(loaded, [-1, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!([loaded, [0; 8]].map(|x| advance(x)[1]), [-1, 0]);
}

#[test]
fn partial_feedback_keeps_only_the_common_turns_and_the_unity_crossing() {
    for length in 1..=6 {
        let mut lap = Cartan::star([1, 2, length])
            .unwrap()
            .coxeter_element()
            .unwrap();
        let n = lap.len();
        let d = (length + 1) as i128;
        for entry in lap.iter_mut().flatten() {
            *entry *= 12;
        }
        for gain in 0..=12 {
            lap[0][n - 1] = -gain;
            // Recover 12χ_g(x) from det(12xI − 12C_g), g = gain/12.
            let scaled = characteristic(&lap).unwrap();
            let mut law = [0_i128; 11];
            let law = &mut law[..=n];
            for (k, &a) in scaled.iter().enumerate() {
                let numerator = 12 * i128::from(a);
                let divisor = 12_i128.pow((n - k) as u32);
                assert_eq!(numerator % divisor, 0);
                law[k] = numerator / divisor;
            }
            let g = i128::from(gain);
            let (at_one, value) = super::divide(law, 1);
            assert_eq!(value, 6 * g - 12 * d);
            if value == 0 {
                let (again, slope) = super::divide(&at_one, 1);
                assert_eq!(slope, 6 * d * (6 - d));
                if slope == 0 {
                    // Closed affine arm: (x−1)² Φ₂ Φ₃ Φ₅.
                    assert_eq!(super::divide(&again, 1).1, 12 * 2 * 3 * 5);
                }
            }
            let (at_flip, flip) = super::divide(law, -1);
            assert_eq!(flip == 0, d % 2 == 0);
            if flip == 0 {
                assert_eq!(super::divide(&at_flip, -1).1, 6 * d + g);
            }

            // Coefficients of 1 and ω after reducing modulo ω² + ω + 1.
            let third = |derivative: bool| {
                let mut sums = [0; 3];
                for (k, &a) in law.iter().enumerate() {
                    sums[k % 3] += if derivative { k as i128 * a } else { a };
                }
                [sums[0] - sums[2], sums[1] - sums[2]]
            };
            assert_eq!(third(false) == [0, 0], d % 3 == 0);
            if d % 3 == 0 {
                // ωχ′(ω) = (−1 − 2ω)(d/3 + g).
                let factor = 4 * d + g;
                assert_eq!(third(true), [-factor, -2 * factor]);
            }
        }
    }
}

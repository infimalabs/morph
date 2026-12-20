//! Doubled dot products keep the ordered pair and triangle sums integral.

#[derive(Clone, Copy)]
enum Frame {
    Equilateral,
    Axes(i64),
}

impl Frame {
    fn dot2(self, i: i64, j: i64) -> i64 {
        match self {
            Self::Equilateral => {
                if i % 3 == j % 3 {
                    2
                } else {
                    -1
                }
            }
            Self::Axes(d) => 2 * i64::from(i % d == j % d),
        }
    }
}

fn ordered(n: i64, dot2: impl Fn(i64, i64) -> i64) -> (i64, i64) {
    let (mut pairs, mut triangles) = (0, 0);
    for i in 0..n {
        for j in 0..n {
            if j == i {
                continue;
            }
            let ij = dot2(i, j);
            pairs += ij * ij;
            for k in 0..n {
                if k != i && k != j {
                    triangles += ij * dot2(j, k) * dot2(k, i);
                }
            }
        }
    }
    (pairs, triangles)
}

fn check_spectrum(n: i64, r: i64, (pairs, triangles): (i64, i64)) {
    // Compare literal distinct sums plus repeated indices to the separate
    // spectral prediction: r eigenvalues each equal to n/r for G.
    assert_eq!(r * (4 * n + pairs), 4 * n * n);
    assert_eq!(r * r * (8 * n + 6 * pairs + triangles), 8 * n * n * n);
}

fn target_slack(n: i64, d_num: i64, d_den: i64, k: i64) -> i64 {
    // Scale the lower-line slack by (N*d_num)^2. Here p=1/D, t=1/D².
    let den = n * d_num;
    let u = d_num + (n - 1) * d_den;
    let v = d_num * d_num + 3 * (n - 1) * d_num * d_den + (n - 1) * (n - 2) * d_den * d_den;
    den * den - (2 * k + 1) * u * den + k * (k + 1) * v
}

#[test]
fn overlap_population_last_size_at_five_halves() {
    const N: i64 = 33;
    let frames = [
        Frame::Equilateral,
        Frame::Axes(3),
        Frame::Axes(1),
        Frame::Axes(N),
    ];
    let sums = frames.map(|frame| ordered(N, |i, j| frame.dot2(i, j)));
    for (r, sums) in [2, 3, 1, N].into_iter().zip(sums) {
        check_spectrum(N, r, sums);
    }

    let pair_den = 4 * N * (N - 1);
    let triangle_den = 8 * N * (N - 1) * (N - 2);
    // Put the two alternative mixtures at equal total weight (55) and
    // compare their actual triangle readings, not just their frame ranks.
    let low = (
        28 * sums[0].0 + 27 * sums[1].0,
        28 * sums[0].1 + 27 * sums[1].1,
    );
    let high = (
        22 * sums[2].0 + 33 * sums[3].0,
        22 * sums[2].1 + 33 * sums[3].1,
    );
    assert_eq!(low.0 * 5, 55 * pair_den * 2);
    assert_eq!(high.0, low.0);
    assert_eq!(high.1 * 5, 55 * triangle_den * 2);
    let target_above_low = 55 * triangle_den * 4 - 25 * low.1;
    assert!(target_above_low > 0);
    assert_eq!(1985 * target_above_low, 25 * (high.1 - low.1));

    // Uniformly remove one label after permuting: retain both expectations
    // without pretending the truncated configurations are still tight.
    let weights = [1984 * 28, 1984 * 27, 22, 33];
    let (mut pairs, mut triangles) = (0, 0);
    for (frame, weight) in frames.into_iter().zip(weights) {
        for omit in 0..N {
            let keep = |i| i + i64::from(i >= omit);
            let (p, t) = ordered(N - 1, |i, j| frame.dot2(keep(i), keep(j)));
            pairs += weight * p;
            triangles += weight * t;
        }
    }
    let draws = weights.iter().sum::<i64>() * N;
    assert_eq!(5 * pairs, draws * 4 * (N - 1) * (N - 2) * 2);
    assert_eq!(25 * triangles, draws * 8 * (N - 1) * (N - 2) * (N - 3) * 4);

    assert!((1..N).all(|k| target_slack(N, 5, 2, k) > 0));
    assert_eq!(target_slack(N, 5, 2, 2), 18);
    assert_eq!(target_slack(N + 1, 5, 2, 2), -16);
}

#[test]
fn overlap_population_small_and_integer_controls() {
    let signed = ordered(3, |i, j| Frame::Equilateral.dot2(i, j));
    assert_eq!(signed, (6, -6)); // p=1/4, t=-1/8, on the lower edge.
    check_spectrum(3, 2, signed);
    check_spectrum(4, 2, ordered(4, |i, j| Frame::Axes(2).dot2(i, j)));

    // Independent uniformly drawn integer basis directions (a discrete
    // isotropic control). The three labels stay distinct even when their
    // drawn directions coincide. Enumerate all draws rather than traces.
    for d in [1_i64, 2, 3, 5] {
        let (mut pairs, mut triangles) = (0, 0);
        for i in 0..d {
            for j in 0..d {
                for k in 0..d {
                    let labels = [i, j, k];
                    let (p, t) = ordered(3, |a, b| {
                        2 * i64::from(labels[a as usize] == labels[b as usize])
                    });
                    pairs += p;
                    triangles += t;
                }
            }
        }
        assert_eq!(pairs, 24 * d * d);
        assert_eq!(triangles, 48 * d);
        for n in [3, 34, 128] {
            assert!((1..n).all(|k| target_slack(n, d, 1, k) >= 0));
        }
    }
}

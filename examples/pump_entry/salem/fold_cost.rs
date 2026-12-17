//! Timings on bounded lattice points, not a general-purpose E8 arithmetic API.
use super::{Poly, apply, basis, cartan, coxeter_element, inverse};
use std::{array::from_fn, hint::black_box, time::Instant};

type State = [i64; 8];
type Matrix = [State; 8];

fn read(m: &Matrix, x: State) -> State {
    m.map(|row| row.into_iter().zip(x).map(|(a, b)| a * b).sum())
}

fn matrix(rows: &[Poly]) -> Matrix {
    from_fn(|i| from_fn(|j| i64::try_from(rows[i][j]).unwrap()))
}

// Reflect in simple roots 7 through 0, retaining only the incident edges.
fn native(mut x: State) -> State {
    x[7] = x[2] - x[7];
    x[6] = x[5] - x[6];
    for j in (3..6).rev() {
        x[j] = x[j - 1] + x[j + 1] - x[j];
    }
    x[2] = x[1] + x[3] + x[7] - x[2];
    x[1] = x[0] + x[2] - x[1];
    x[0] = x[1] - x[0];
    x
}

// Pair (a,b) represents a+bω, ω=C^10. C/(-ω) has order five,
// hence C^4 = -ω + C - ω² C² + ω C³. Only the last pair wraps.
fn folded([a, b, c, d, e, f, g, h]: State) -> State {
    [h, h - g, a + g, b + h, c + g - h, d + g, e - h, f + g - h]
}

fn tenth(mut x: State, turns: usize) -> State {
    for pair in x.chunks_exact_mut(2) {
        let [a, b] = crate::packet_turn([pair[0], pair[1]], turns, 0);
        pair.copy_from_slice(&[a, b]);
    }
    x
}

fn jump(mut x: State, horizon: usize) -> State {
    let n = horizon % 30;
    x = tenth(x, n / 10);
    (0..n % 10).fold(x, |v, _| folded(v))
}

fn chart() -> (Matrix, Matrix) {
    let c = coxeter_element(&cartan(8));
    let orbit: Vec<_> = std::iter::successors(Some(basis(8, 0)), |x| Some(apply(&c, x)))
        .take(14)
        .collect();
    let cols: Vec<Poly> = (0..8)
        .map(|row| (0..8).map(|j| orbit[10 * (j % 2) + j / 2][row]).collect())
        .collect();
    (matrix(&inverse(&cols)), matrix(&cols))
}

fn cache() -> [Matrix; 30] {
    let mut cols: Matrix = from_fn(|j| from_fn(|i| i64::from(i == j)));
    from_fn(|_| {
        let rows = from_fn(|i| from_fn(|j| cols[j][i]));
        cols = cols.map(native);
        rows
    })
}

fn compare(encode: &Matrix, decode: &Matrix, powers: &[Matrix; 30]) {
    let c = matrix(&coxeter_element(&cartan(8)));
    for i in 0..8 {
        let root = from_fn(|j| i64::from(i == j));
        let mut expected = root;
        for (n, power) in powers.iter().enumerate() {
            assert_eq!(read(power, root), expected);
            let x = read(encode, root);
            assert_eq!(read(decode, jump(x, n)), expected);
            assert_eq!(
                read(decode, folded(read(encode, expected))),
                read(&c, expected)
            );
            expected = read(&c, expected);
        }
        assert_eq!(expected, root);
    }
}

fn measure<T>(label: &str, count: usize, mut op: impl FnMut(usize) -> T) {
    let mut run = || {
        let start = Instant::now();
        for i in 0..count {
            black_box(op(i));
        }
        start.elapsed().as_secs_f64() * 1e9 / count as f64
    };
    run();
    let mut samples: [f64; 9] = from_fn(|_| run());
    samples.sort_by(f64::total_cmp);
    println!(
        "{label:34} {:9.1} [{:.1}, {:.1}]",
        samples[4], samples[0], samples[8]
    );
}

#[test]
#[ignore = "release timing replay; no hardware-dependent pass criterion"]
fn e8_fold_cost() {
    let (encode, decode) = chart();
    let powers = cache();
    compare(&encode, &decode, &powers);
    // Vary the state independently of the horizon; all 32 × 30 cases recur.
    let inputs: [State; 32] =
        from_fn(|i| from_fn(|j| ((i * 13 + j * 17 + i * j) % 23) as i64 - 11));
    let encoded = inputs.map(|x| read(&encode, x));
    for (&root, &x) in inputs.iter().zip(&encoded) {
        let (mut v, mut f) = (root, x);
        for (t, m) in powers.iter().enumerate() {
            assert_eq!(read(m, root), v);
            assert_eq!(read(&decode, f), v);
            assert_eq!(jump(x, 900 + t), f);
            v = native(v);
            f = folded(f);
        }
    }
    let get = |i: usize| black_box(inputs[i % 32]);
    let resident = |i: usize| black_box(encoded[i % 32]);
    let n = 32 * 30 * 64;
    let horizon = |i: usize| black_box(900 + (i / 32) % 30);
    println!(
        "Median [min,max] ns per full eight-coordinate result, 9 samples after warmup; {n} calls/sample (setup: 1 build/sample)"
    );
    measure("prepare root power cache", 1, |_| cache());
    measure("prepare integral chart", 1, |_| chart());
    measure("encode roots", n, |i| read(&encode, get(i)));
    measure("decode folded", n, |i| read(&decode, resident(i)));
    measure("1 tick / sparse native", n, |i| native(get(i)));
    measure("1 tick / folded resident", n, |i| folded(resident(i)));
    measure("1 tick / encode-update-decode", n, |i| {
        read(&decode, folded(read(&encode, get(i))))
    });
    // Issue each state, as the trace does, so release builds cannot replace
    // ten steps with one composed map.
    measure("10 ticks / sparse native", n, |i| {
        let mut x = get(i);
        for _ in 0..10 {
            x = native(x);
            black_box(x);
        }
        x
    });
    measure("10 ticks / cached native", n, |i| read(&powers[10], get(i)));
    measure("10 ticks / folded resident", n, |i| tenth(resident(i), 1));
    measure("10 ticks / encode-update-decode", n, |i| {
        read(&decode, tenth(read(&encode, get(i)), 1))
    });
    measure("horizon / cached native", n, |i| {
        read(&powers[horizon(i) % 30], get(i))
    });
    measure("horizon / folded resident", n, |i| {
        jump(resident(i), horizon(i))
    });
    measure("horizon / encode-update-decode", n, |i| {
        read(&decode, jump(read(&encode, get(i)), horizon(i)))
    });
    println!(
        "Consecutive trace: ns per 30 issued states; {} traces/sample",
        n / 30
    );
    measure("trace / sparse native", n / 30, |i| {
        let mut x = get(i);
        for _ in 0..30 {
            x = native(x);
            black_box(x);
        }
    });
    measure("trace / folded resident", n / 30, |i| {
        let mut x = resident(i);
        for _ in 0..30 {
            x = folded(x);
            black_box(x);
        }
    });
    measure("trace / encode + 30 root reads", n / 30, |i| {
        let mut x = read(&encode, get(i));
        for _ in 0..30 {
            x = folded(x);
            black_box(read(&decode, x));
        }
    });
}

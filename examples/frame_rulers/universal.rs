//! One selector for every modulus. Only the lower triple and phase feed the writer.
use super::{State, prime_kernel};
use crate::exact::{Q, int};
use std::array::from_fn;

fn tick([a, b, c, d, e, f]: State, m: i64) -> State {
    let ([a, b, c], [d, e, f]) = super::super::step(([a, b, c], [d, e, f])).unwrap();
    [a, b, c, d, e, f].map(|x| x % m)
}

fn record<const N: usize>(mut x: State, phase: usize, m: i64) -> [i64; N] {
    from_fn(|t| {
        let y = x[[0, 0, 1, 2][(phase + t) % 4]];
        x = tick(x, m);
        y
    })
}

fn bit(v: [i64; 3], phase: usize, m: i64) -> bool {
    let scaled = v.map(|x| 35 * x);
    if scaled.iter().any(|x| x % m != 0) {
        return false;
    }
    let [d, e, f] = scaled.map(|x| x / m);
    let (a, b) = ((e + 3 * d) % 5, (f + 3 * e) % 5);
    let hand = if (a, b) != (0, 0) {
        [0, 3, 2, 0, 1][((3 * a * a + 2 * a * b + b * b) % 5) as usize]
    } else {
        let (a, b) = ((e + 2 * d) % 7, (f + 2 * e) % 7);
        if (a, b) == (0, 0) {
            return false;
        } else if b == 0 || b == 3 * a % 7 {
            0
        } else if a == 0 || b == a {
            1
        } else if b == 2 * a % 7 || b == 6 * a % 7 {
            2
        } else {
            3
        }
    };
    (hand + 4 - phase % 4) % 4 >= 2
}

fn saved(x: State, phase: usize, m: i64) -> bool {
    bit([x[3], x[4], x[5]], phase, m)
}

type Joined = [[i64; 12]; 13];
type Left = [[i128; 13]; 12];

// Solve over the rationals during setup, never divide in the receiver's ring.
fn scaled_inverse(rows: &Joined, omit: usize, scale: i128) -> Left {
    let mut a: [[Q; 25]; 12] = from_fn(|i| {
        let t = i + usize::from(i >= omit);
        from_fn(|j| {
            if j < 12 {
                int(rows[t][j].into())
            } else {
                int(i128::from(j == 12 + t))
            }
        })
    });
    for c in 0..12 {
        let pivot = (c..12).find(|&i| a[i][c] != int(0)).unwrap();
        a.swap(c, pivot);
        let unit = a[c].map(|x| x / a[c][c]);
        for row in &mut a {
            *row = from_fn(|j| row[j] - row[c] * unit[j]);
        }
        a[c] = unit;
    }
    a.map(|row| {
        from_fn(|t| {
            let (n, d) = (row[12 + t] * int(scale)).parts();
            assert_eq!(d, 1);
            n
        })
    })
}

fn certificate(rows: &Joined, other: usize, a: i128, b: i128, factor: i128) -> Left {
    let mut x = scaled_inverse(rows, 0, a);
    let mut y = scaled_inverse(rows, other, b);
    let (mut a, mut b) = (a, b);
    while b != 0 {
        let q = a / b;
        (a, b) = (b, a % b);
        (x, y) = (y, from_fn(|i| from_fn(|t| x[i][t] - q * y[i][t])));
    }
    assert_eq!(a, factor);
    for (i, row) in x.iter().enumerate() {
        for (j, _) in rows[0].iter().enumerate() {
            let value: i128 = (0..13).map(|t| row[t] * i128::from(rows[t][j])).sum();
            assert_eq!(value, factor * i128::from(i == j));
        }
    }
    x
}

// All pairs, including silence so either factor can vanish in a composite tie.
fn ties(rows: Joined, p: i64) -> impl Iterator<Item = [i64; 12]> {
    let basis = prime_kernel(rows, p);
    (0..p.pow(basis.len() as u32)).map(move |mut n| {
        let mut pair = [0; 12];
        for v in &basis {
            pair = from_fn(|i| (pair[i] + (n % p) * v[i]) % p);
            n /= p;
        }
        pair
    })
}

#[test]
fn every_phase_has_an_integer_reader_and_every_tie_has_opposite_bits() {
    let columns: [[[i64; 13]; 6]; 4] =
        from_fn(|i| from_fn(|c| record(from_fn(|k| i64::from(k == c)), i, i64::MAX)));
    let mut readers = [[[0i128; 13]; 6]; 4];
    let mut pairs = Vec::new();
    for (i, j, other, a, b, factor) in [
        (0, 1, 1, 5425, 58920, 5),
        (0, 2, 1, 1137351, 280960, 1),
        (0, 3, 2, 22475, 112080, 5),
        (1, 2, 1, 11375, 17780, 35),
        (1, 3, 1, 592837, 113272, 1),
        (2, 3, 3, 1085, 7700, 35),
    ] {
        let rows = from_fn(|t| {
            from_fn(|c| {
                if c < 6 {
                    columns[i][c][t]
                } else {
                    -columns[j][c - 6][t]
                }
            })
        });
        let left = certificate(&rows, other, a, b, factor);
        if factor == 1 {
            readers[i].copy_from_slice(&left[..6]);
            readers[j] = from_fn(|k| left[6 + k].map(|x| -x));
        }
        let seven: Vec<_> = ties(rows, 7).collect();
        for x in ties(rows, 5) {
            for y in &seven {
                let z: [i64; 12] = from_fn(|k| (21 * x[k] + 15 * y[k]) % 35);
                if z != [0; 12] {
                    pairs.push((i, j, z));
                }
            }
        }
    }
    assert_eq!(pairs.len(), 356);
    for (i, j, z) in pairs {
        for scale in [1, 5, 7, 35, 66] {
            let m = 35 * scale;
            let x = from_fn(|k| z[k] * scale);
            let y = from_fn(|k| z[k + 6] * scale);
            let tape = record::<13>(x, i, m);
            assert_eq!(tape, record(y, j, m));
            assert_ne!(saved(x, i, m), saved(y, j, m));
            for (state, phase) in [(x, i), (y, j)] {
                let answer = saved(state, phase, m);
                let mut matches = readers.iter().enumerate().filter_map(|(p, reader)| {
                    let candidate = reader.map(|r| {
                        let dot: i128 = r.iter().zip(tape).map(|(a, b)| a * i128::from(b)).sum();
                        dot.rem_euclid(m.into()) as i64
                    });
                    (record(candidate, p, m) == tape && saved(candidate, p, m) == answer)
                        .then_some((candidate, p))
                });
                assert_eq!(matches.next(), Some((state, phase)));
                assert_eq!(matches.next(), None);
            }
        }
    }
}

#[test]
fn the_lower_hand_and_the_selector_advance_together() {
    for n in 0..35 * 35 * 35 {
        let v = [n % 35, n / 35 % 35, n / 1225];
        let next = super::super::step(([0; 3], v)).unwrap().1.map(|x| x % 35);
        for i in 0..4 {
            assert_eq!(bit(v, i, 35), bit(next, i + 1, 35));
        }
    }
}

#[test]
fn an_unmarked_old_phase_or_one_fewer_word_loses_a_return() {
    let x = [1, 3, 3, 4, 0, 1];
    let y = (0..95).fold(x, |s, _| tick(s, 5));
    let a = record::<19>(x, 1, 5);
    let b = record::<19>(y, (3 + 95) % 4, 5);
    assert_eq!(a[..18], b[..18]);
    assert_eq!((a[18], b[18]), (0, 2));
    assert_ne!(saved(x, 1, 5), saved(x, 3, 5));
    assert_eq!(saved(x, 3, 5), saved(y, 2, 5));

    let x = [15, 14, 1, 28, 1, 17];
    let y = (0..26129).fold(x, |s, _| tick(s, 29));
    let a = record::<13>(x, 0, 29);
    let b = record::<13>(y, 26129 % 4, 29);
    assert_eq!(a[..12], b[..12]);
    assert_eq!((a[12], b[12]), (2, 1));
}

// Omitting a row lets the two starts disagree there. Keep a triangular
// basis for the integer span of all rows accepted on this branch.
type Row = [i128; 12];
type Basis = [Row; 12];

fn reduce(row: &mut Row, pivot: &Row, i: usize) {
    if pivot[i] != 0 && row[i] != 0 {
        let q = row[i].div_euclid(pivot[i]);
        for j in i..12 {
            row[j] -= q * pivot[j];
        }
    }
}

fn insert(basis: &mut Basis, mut row: Row) {
    for i in 0..12 {
        if row[i] == 0 {
            continue;
        }
        // Reduce the tail before Euclid to keep intermediate products small.
        for (j, pivot) in basis.iter().enumerate().skip(i + 1) {
            reduce(&mut row, pivot, j);
        }
        let pivot = &mut basis[i];
        while row[i] != 0 {
            let q = pivot[i] / row[i];
            for j in i..12 {
                (pivot[j], row[j]) = (row[j], pivot[j] - q * row[j]);
            }
        }
        if pivot[i] < 0 {
            *pivot = pivot.map(|x| -x);
        }
    }
    for i in 0..12 {
        let (above, rest) = basis.split_at_mut(i);
        for row in above {
            reduce(row, &rest[0], i);
        }
    }
}

fn omissions(mut basis: Basis, rows: &[Row], skip: usize, hit: &mut impl FnMut(i64, Basis)) {
    for (t, &row) in rows.iter().enumerate() {
        if rows.len() - t < skip {
            return;
        }
        if skip > 0 {
            omissions(basis, &rows[t + 1..], skip - 1, hit);
        }
        insert(&mut basis, row);
        if (0..12).all(|i| basis[i][i] == 1) {
            return; // Further rows cannot undo an integer left inverse.
        }
    }
    if skip == 0 {
        let index = (0..12).map(|i| basis[i][i]).product::<i128>();
        hit(index.try_into().unwrap(), basis);
    }
}

#[test]
fn one_bit_matches_the_entire_past_even_with_damaged_words() {
    let columns: [[[i64; 28]; 6]; 4] =
        from_fn(|i| from_fn(|c| record(from_fn(|k| i64::from(k == c)), i, i64::MAX)));
    let mut latest = [[0; 8]; 2];
    let mut waits = [0; 3];
    let mut ambiguous = std::collections::BTreeSet::new();
    for (n, skip, expected) in [
        (19, 0, [0; 4]),
        (24, 2, [0, 0, 7, 0]),
        (28, 4, [168, 9, 171, 6]),
    ] {
        let mut counts = [0; 4];
        for i in 0..4 {
            for j in i..4 {
                // At equal phase solve for the difference, fixing the
                // second state to zero. Otherwise join the two maps.
                let mut basis = [[0; 12]; 12];
                if i == j {
                    for (k, row) in basis.iter_mut().enumerate().skip(6) {
                        row[k] = 1;
                    }
                }
                let rows: [Row; 28] = from_fn(|t| {
                    from_fn(|k| {
                        if k < 6 {
                            i128::from(columns[i][k][t])
                        } else {
                            -i128::from(columns[j][k - 6][t])
                        }
                    })
                });
                omissions(basis, &rows[..n], skip, &mut |p, b| {
                    assert_ne!(i, j);
                    counts[[2, 3, 5, 7].iter().position(|&v| v == p).unwrap()] += 1;
                    let rows = b.map(|r| r.map(|x| x.rem_euclid(p.into()) as i64));
                    let kernel = prime_kernel(rows, p);
                    assert_eq!(kernel.len(), 1);
                    let x = from_fn(|k| kernel[0][k]);
                    let y = from_fn(|k| kernel[0][k + 6]);
                    let a = record::<56>(x, i, p);
                    let b = record::<56>(y, j, p);
                    let mut disputes = (1..=56).filter(|&t| a[t - 1] != b[t - 1]);
                    if n == 28 {
                        let first: [_; 8] = from_fn(|_| disputes.next().unwrap());
                        let d = first.partition_point(|&t| t <= 28);
                        assert!((3..=4).contains(&d));
                        for (t, u) in latest[d - 3].iter_mut().zip(first) {
                            *t = u.max(*t);
                        }
                        if d == 4 {
                            return;
                        }
                    }
                    assert_eq!(p, 5);
                    for g in 1..p {
                        let scale = |x: State| x.map(|v| v * g % p);
                        assert_ne!(saved(scale(x), i, p), saved(scale(y), j, p));
                        if n == 24 {
                            let mut ds = disputes.clone();
                            let [u, v, w] = from_fn(|_| ds.next().unwrap());
                            assert!(v <= 23 && (25..=27).contains(&w));
                            for t in [u, v] {
                                let mut tape = record::<24>(scale(x), i, p);
                                tape[t - 1] = b[t - 1] * g % p;
                                assert!(ambiguous.insert(tape));
                                waits[w - 25] += 1;
                            }
                        }
                    }
                });
            }
        }
        assert_eq!(counts, expected);
    }
    assert_eq!(ambiguous.len(), 56);
    assert_eq!(waits, [24, 16, 16]);
    assert_eq!(
        latest,
        [
            [11, 16, 27, 31, 35, 36, 39, 40],
            [15, 23, 27, 28, 40, 48, 52, 56]
        ]
    );
}

#[test]
fn the_same_shutdown_can_hide_four_disagreements_every_28_ticks() {
    for (x, i, gap, m, expected) in [
        ([0, 0, 0, 1, 0, 0], 1, 129, 3, &[12, 23][..]),
        ([0, 0, 0, 1, 1, 1], 0, 26, 2, &[12, 20, 24, 28]),
    ] {
        let y = (0..gap).fold(x, |s, _| tick(s, m));
        let a = record::<28>(x, i, m);
        let b = record::<28>(y, i + gap, m);
        let n = *expected.last().unwrap();
        let ds = (1..=n).filter(|&t| a[t - 1] != b[t - 1]);
        assert!(ds.eq(expected.iter().copied()));
        if m == 2 {
            assert_eq!((0..28).fold(x, |s, _| tick(s, m)), x);
        }
    }
    // Without the bit this pair delays both the third and fourth dispute.
    let a = record::<31>([0, 2, 2, 3, 1, 4], 1, 5);
    let b = record::<31>([2, 0, 2, 1, 3, 1], 2, 5);
    assert!(
        (1..=31)
            .filter(|&t| a[t - 1] != b[t - 1])
            .eq([11, 16, 27, 31])
    );
}

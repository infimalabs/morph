use super::*;
use crate::experimental::reflections::{arm_launches, word};

#[test]
fn a_unit_can_add_a_direction_close_or_contradict() {
    for w in -2i128..=2 {
        let rows = cusp_pivots(&[1, 1, 2 + w]).unwrap();
        assert_eq!(rows[1].correlation, w);
        assert_eq!(
            rows[1].square,
            [(2, 1), (3, 2), (0, 1)][w.unsigned_abs() as usize]
        );
    }
    for last in [-1, 5] {
        assert_eq!(cusp_pivots(&[1, 1, last]), Err(Contradiction { lag: 1 }));
    }
    // Closure fixes all later lags. A new direction cannot rescue a miss.
    assert_eq!(cusp_pivots(&[1, 1, 4, 9]).unwrap()[2].square, (0, 1));
    assert_eq!(cusp_pivots(&[1, 1, 4, 8]), Err(Contradiction { lag: 2 }));
    assert!(
        cusp_pivots(&[1, 0, 1, 0, 1])
            .unwrap()
            .iter()
            .all(|r| r.square == (0, 1))
    );
    assert_eq!(cusp_pivots(&[1, 0, 2]), Err(Contradiction { lag: 1 }));
    assert_eq!(cusp_pivots(&[1, -1]), Err(Contradiction { lag: 0 }));
}

#[test]
fn a_refused_return_is_not_a_geometric_contradiction() {
    assert_eq!(cusp_pivots(&[1]), Err(Window));
    assert_eq!(cusp_pivots(&[0, 1]), Err(Window));
    assert_eq!(cusp_pivots(&[1, i128::MAX]), Err(Overflow));
    let h = 1i128 << 63;
    // The first two correlations fit (2h, 0), but the second determinant does not.
    assert_eq!(cusp_pivots(&[1, h, h * h + 1]), Err(Overflow));
}

fn native_returns(m: usize) -> [i128; 20] {
    let n = 9 + m;
    let mut e = vec![0; n];
    e[..8].copy_from_slice(&[2, 4, 6, 5, 4, 3, 2, 1]);
    e[n - 1] = 3;
    let labels: Vec<_> = (0..n).rev().collect();
    core::array::from_fn(|_| {
        word(&mut e, &labels).unwrap();
        i128::from(e[8])
    })
}

#[test]
fn native_arm_first_shortfall_still_adds_a_direction() {
    let long = native_returns(8);
    assert_eq!(long[..8], [1, 2, 3, 4, 5, 6, 7, 9]);
    assert_eq!(cusp_pivots(&long).unwrap()[6].correlation, 1);
    for (m, rank) in (1..=7).zip([8, 8, 8, 10, 8, 10, 14]) {
        let u = native_returns(m);
        assert_eq!(u[..m], long[..m]);
        assert_eq!(u[m] + 1, long[m]);
        let rows = cusp_pivots(&u).unwrap();
        let last = rows[m - 1];
        if m == 7 {
            assert_eq!((last.correlation, last.square), (0, (16, 7)));
        } else {
            let m = m as i128;
            assert_eq!(last.square.0 * 2 * m, last.square.1 * (3 * m + 1));
        }
        assert_eq!(rows.iter().position(|r| r.square.0 == 0), Some(rank));
        assert!(rows[rank..].iter().all(|r| r.square == (0, 1)));
    }
}

fn paid_bank(table: &[u64], cost: u32) -> [[i64; 8]; 3] {
    let mut launches = arm_launches(&[], table, 8).unwrap();
    let masks: [u64; 8] = core::array::from_fn(|_| launches.next().unwrap());
    assert_eq!(masks.iter().map(|w| w.count_ones()).sum::<u32>(), cost);
    [4, 2, 1].map(|bit| masks.map(|w| i64::from(w & bit != 0)))
}

#[test]
fn native_arm_delay_survives_unknown_preloads() {
    let schedule = |base: i64, code: &'static [i64], cost| {
        let mut drive = [0; 10];
        for (v, w) in drive.iter_mut().zip(code.windows(2)) {
            *v = (w[1] - w[0] + 1).rem_euclid(base) - 1;
        }
        assert_eq!(drive.iter().map(|x| x * x).sum::<i64>(), cost);
        (base, code, drive)
    };
    let codes = [
        schedule(2, &[0, 0, 0, 1, 0, 1, 1, 1, 0, 0, 0], 4),
        schedule(3, &[0, 0, 1, 1, 2, 2, 1, 0, 2, 2], 5),
    ];
    let binary = [0, 1, 2, 3, 4, 5, 6, 7_u64];
    let gray = binary.map(|i| i ^ (i >> 1));
    let banks = [
        (binary, paid_bank(&binary, 11)),
        (gray, paid_bank(&gray, 7)),
    ];

    let serial = serial_launches(binary, gray);
    for m in 1..=8 {
        let labels: Vec<_> = (0..9 + m).rev().collect();
        let mut x = vec![0; 9 + m];
        let energy = |x: &[i64]| {
            let tail = &x[8..8 + m];
            tail.windows(2).map(|w| (w[0] - w[1]).pow(2)).sum::<i64>() + tail[m - 1].pow(2)
        };
        // Constant differences hide every length from the reply alone.
        for i in 0..m {
            x[8 + i] = (m - i) as i64;
        }
        x[7] = x[8] + 1;
        let before = x[7];
        word(&mut x, &labels).unwrap();
        assert_eq!(before - x[8], 1);
        assert_eq!(x[8], m as i64);

        for preload in 0..1 << m {
            let mut run =
                |launch: &[i64]| arm_reply_tape(&mut x, &labels, preload, m, energy, launch);
            assert_eq!(run(&[1; 8])[7], m as i64);
            let tape = run(&[1, 0, 0, 0, 0, 0, 0, 0]);
            assert_eq!(tape[..8].iter().rposition(|x| x & 1 != 0), Some(m - 1));
            for (table, drives) in &banks {
                let mut mask = 0;
                for drive in drives {
                    mask = (mask << 1) | (run(drive)[7] & 1) as u64;
                }
                assert_eq!(mask, table[m - 1]);
            }
            // One pulse before the half report, one after. Only the read date adapts.
            let tape = run(&[0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0]);
            let upper = (tape[7] & 1) as usize;
            let split = (tape[10 - upper] & 1) as usize;
            assert_eq!(2 * upper + (split ^ upper), (m - 1) / 2);

            let tape = run(&serial);
            let [a, b, c] = [7, 9, 14].map(|i| (tape[i] & 1) as usize);
            let half = a ^ 1;
            let quarter = (half << 1) | (a ^ b);
            assert_eq!(half, (m - 1) / 4);
            assert_eq!(quarter, (m - 1) / 2);
            assert_eq!((quarter << 1) | (a ^ b ^ c), m - 1);

            for &(base, code, ref drive) in &codes {
                let raw = run(&drive[..code.len() - 1]);
                let mut seen = [0; 3];
                let seen = &mut seen[..code.len() - 8];
                for (i, v) in seen.iter_mut().enumerate() {
                    *v = (code[8 + i] - raw[7 + i]).rem_euclid(base);
                }
                let start = code.windows(seen.len()).take(8).position(|w| w == seen);
                assert_eq!(start, Some(8 - m));
            }
        }
    }
}

fn serial_launches(binary: [u64; 8], gray: [u64; 8]) -> [i64; 15] {
    // Reuse a single arm. Invert the first two outputs by launching,
    // not by complementing the bits at the receiver.
    let high = binary.map(|i| i >> 2);
    let low = high.map(|v| 1 ^ v);
    let outer = gray.map(|v| 1 ^ ((v >> 1) & 1));
    let last = gray.map(|v| v & 1);
    assert!(arm_launches(&[], &low, 7).is_none());
    let middle = outer.map(|v| 1 ^ v);
    for d in 1..7 {
        assert!(arm_launches(&high, &middle, d).is_none());
    }
    let later = arm_launches(&high, &middle, 7).unwrap();
    assert!(later.eq([1, 0, 0, 0, 1, 0, 0]));
    assert!(arm_launches(&low, &outer, 1).is_none());
    for d in 1..5 {
        assert!(arm_launches(&outer, &last, d).is_none());
    }
    let mut plan = arm_launches(&[], &low, 8)
        .unwrap()
        .chain(arm_launches(&low, &outer, 2).unwrap())
        .chain(arm_launches(&outer, &last, 5).unwrap());
    let serial: [i64; 15] = core::array::from_fn(|_| plan.next().unwrap() as i64);
    assert_eq!(serial.iter().sum::<i64>(), 5);
    serial
}

fn arm_reply_tape(
    x: &mut [i64],
    labels: &[usize],
    preload: i64,
    m: usize,
    energy: impl Fn(&[i64]) -> i64,
    launch: &[i64],
) -> [i64; 15] {
    x.fill(0);
    for i in 0..m {
        x[8 + i] = (preload >> i) & 1;
    }
    let mut tape = [0; 15];
    let mut stored = energy(x);
    for (t, &value) in launch.iter().enumerate() {
        x[7] = x[8] + value;
        let before = x[7];
        word(x, labels).unwrap();
        stored += value.pow(2) - (before - x[8]).pow(2);
        assert_eq!(energy(x), stored);
        if t >= m {
            assert_eq!(before - x[8], launch[t - m]);
        }
        tape[t] = x[8];
    }
    tape
}

// Compare the forecast with a direct pivot at every integer inside
// the interval and at the first integer outside on each side.
fn agrees_with_pivots(prefix: &[i128]) -> CuspNext {
    let next = cusp_next(prefix).unwrap();
    let CuspNext::Between { low, high } = next else {
        panic!("{prefix:?} is closed");
    };
    let ints = next.integers();
    let ((ln, ld), (hn, hd)) = (low, high);
    let width = hn * ld - ln * hd;
    let lag = prefix.len() - 1;
    let mut u = prefix.to_vec();
    u.push(0);
    for x in ints.start() - 1..=ints.end() + 1 {
        u[lag + 1] = x;
        let direct = cusp_pivots(&u).map(|rows| rows[lag].square);
        if !ints.contains(&x) {
            assert_eq!(direct, Err(Contradiction { lag }), "{x}");
            continue;
        }
        // New square = 2(x-low)(high-x)/(high-low), also the next half-width.
        let (n, d) = direct.unwrap();
        assert_eq!(n * width, d * 2 * (x * ld - ln) * (hn - x * hd), "{x}");
        match cusp_next(&u).unwrap() {
            CuspNext::Between {
                low: (a, b),
                high: (c, e),
            } => assert_eq!((c * b - a * e) * d, 2 * n * b * e, "{x}"),
            CuspNext::Forced(_) => assert_eq!(n, 0, "{x}"),
        }
    }
    next
}

#[test]
fn the_next_return_stays_within_the_last_square_of_the_best() {
    assert_eq!(agrees_with_pivots(&[1, 1]).integers(), 0..=4);
    // Gram determinant 56 + 2w - 4w² >= 0 for w = u4 - 16.
    assert_eq!(
        agrees_with_pivots(&[1, 2, 6]),
        CuspNext::Between {
            low: (25, 2),
            high: (20, 1)
        }
    );
    // A24 orders 11 and 12 read 234 and 233 after this common prefix. The
    // table squares 3/2 and 2 put the zero inner product at 233 with last
    // square 2, so the limits are 233 ± 2.
    let common = [1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144];
    assert_eq!(
        agrees_with_pivots(&common),
        CuspNext::Between {
            low: (231, 1),
            high: (235, 1)
        }
    );
    for (x, square) in [(233, (2, 1)), (234, (3, 2))] {
        let u: Vec<_> = common.iter().copied().chain([x]).collect();
        assert_eq!(cusp_pivots(&u).unwrap()[11].square, square);
    }
}

#[test]
fn real_future_volume_counts_width_not_integer_returns() {
    let width = |next: CuspNext| match next {
        CuspNext::Between {
            low: (a, b),
            high: (c, d),
        } => (b * c - a * d, b * d),
        CuspNext::Forced(_) => (0, 1),
    };
    let next = cusp_next(&[1, 1]).unwrap();
    assert_eq!(width(next), (4, 1));
    let mut pairs = 0;
    let widths = [0, 1, 2, 3, 4].map(|x| {
        let slice = cusp_next(&[1, 1, x]).unwrap();
        pairs += slice.integers().count();
        let (n, d) = width(slice);
        assert_eq!(n % d, 0);
        n / d
    });
    assert_eq!(pairs, 15);
    // Boole's rule on [0,4] integrates the quadratic width and its
    // quartic square exactly. Each two-return slice has area 2w²/3.
    let integral_times_45 = |values: [i128; 5]| {
        values
            .into_iter()
            .zip([7, 32, 12, 32, 7])
            .map(|(v, weight)| 2 * weight * v)
            .sum::<i128>()
    };
    assert_eq!(integral_times_45(widths), 45 * 32 / 3);
    assert_eq!(
        2 * integral_times_45(widths.map(|w| w * w)),
        3 * 128 * 2_i128.pow(3)
    );
    let (n, d) = width(cusp_next(&[1, 2, 6]).unwrap());
    assert_eq!(4 * n * n, 3 * 75 * d * d);
}

#[test]
fn a_closed_prefix_forces_the_next_return() {
    // The kernel (1, -1/2, 1) of lags 8, 2, -7 gives w3 = -7/2 - 2 = -11/2.
    let closed = [1, 4, 19, 81];
    assert_eq!(cusp_pivots(&closed).unwrap()[2].square, (0, 1));
    let next = cusp_next(&closed).unwrap();
    assert_eq!(next, CuspNext::Forced((695, 2)));
    assert!(next.integers().is_empty());
    for x in [347, 348] {
        assert_eq!(
            cusp_pivots(&[1, 4, 19, 81, x]),
            Err(Contradiction { lag: 3 })
        );
    }
    // After 1, 1, 4 every lag stays 2: the squared Fibonacci numbers.
    let mut u = vec![1, 1, 4];
    for value in [9, 25, 64] {
        assert_eq!(cusp_next(&u), Ok(CuspNext::Forced((value, 1))));
        u.push(value);
        assert!(
            cusp_pivots(&u).unwrap()[1..]
                .iter()
                .all(|r| r.square == (0, 1))
        );
    }
    // The zero translation closes at once.
    assert_eq!(cusp_next(&[1, 0]), Ok(CuspNext::Forced((1, 1))));
    assert_eq!(cusp_next(&[1, 0, 1]), Ok(CuspNext::Forced((0, 1))));
}

#[test]
fn a_refused_prefix_gives_no_bound() {
    assert_eq!(cusp_next(&[1]), Err(Window));
    assert_eq!(cusp_next(&[1, -1]), Err(Contradiction { lag: 0 }));
    assert_eq!(cusp_next(&[1, 1, 5]), Err(Contradiction { lag: 1 }));
    assert_eq!(cusp_next(&[1, 1, 4, 8]), Err(Contradiction { lag: 2 }));
    // The prefix fits, but 1 + h² of the next return does not.
    let h = 1i128 << 64;
    assert!(cusp_pivots(&[1, h]).is_ok());
    assert_eq!(cusp_next(&[1, h]), Err(Overflow));
}

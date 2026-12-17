use super::coxeter;
use crate::companion::{extend, tick};
use morph::credit::{Credit, Share};
use morph::experimental::star::plastic::{History, filter_next, residual, residual_from_counts};

#[test]
fn every_companion_basis_history_runs_both_ways_across_a_wrap() {
    for n in 3..=24 {
        let e = coxeter(n);
        for col in 0..n {
            let mut seed = Vec::with_capacity(n + 1);
            seed.resize(n, 0);
            seed[col] = 1;
            let mut dense = extend(seed, &e, n + 1);
            let mut words: Vec<_> = dense.iter().map(|&x| x as i64).collect();
            let seed = words.clone();
            let mut ring = History::new(&mut words).unwrap();
            let matches = |ring: &History<'_>, want: &[i128]| {
                let (first, second) = ring.as_slices();
                assert!(
                    first
                        .iter()
                        .chain(second)
                        .map(|&x| i128::from(x))
                        .eq(want.iter().copied())
                );
            };
            for _ in 0..n + 2 {
                dense = tick(&e, dense);
                assert_eq!(i128::from(ring.advance().unwrap()), dense[n]);
                matches(&ring, &dense);
            }
            for _ in 0..n + 2 {
                let before = -e[1..].iter().zip(&dense).map(|(a, b)| a * b).sum::<i128>() / e[0];
                assert_eq!(i128::from(ring.retreat().unwrap()), before);
                dense.rotate_right(1);
                dense[0] = before;
                matches(&ring, &dense);
            }
            assert_eq!(words, seed);
        }
    }
}

#[test]
fn dirty_residuals_project_at_eight_but_not_always_at_eleven_or_nine() {
    for n in [8, 11] {
        let mut w = vec![0; n + 1];
        w[n] = 1;
        let h = residual(&w).unwrap();
        assert_eq!(h, 1);
        assert!(History::new(&mut w).is_none());
        let next = filter_next(&w).unwrap();
        w.rotate_left(1);
        w[n] = next;
        assert_eq!(residual(&w), Some(h));
        if n == 8 {
            for x in &mut w {
                *x -= 1;
            }
        } else {
            // The required offset is −1/2. Double the history to clear its denominator.
            for x in &mut w {
                *x = 2 * *x + 1;
            }
        }
        let mut ring = History::new(&mut w).unwrap();
        assert_eq!(ring.advance(), Some(if n == 8 { 0 } else { 3 }));
    }
    let triangle = |j: i64| j * (j - 1) / 2;
    let mut w = [0; 10];
    for (j, x) in w.iter_mut().enumerate() {
        *x = triangle(j as i64);
    }
    for j in 10..31 {
        assert_eq!(residual(&w), Some(30));
        assert_eq!(residual(&w.map(|x| x - 7)), Some(30));
        assert!(History::new(&mut w).is_none());
        let y = filter_next(&w).unwrap();
        assert_eq!(y, triangle(j));
        w.rotate_left(1);
        w[9] = y;
    }
}

#[test]
fn the_first_pascal_column_with_a_residual_repairs_the_whole_tape() {
    for p in [2_i64, 3, 5, 7, 11, 23] {
        let h = |w: &[i64]| residual(w).unwrap().rem_euclid(i128::from(p)) as i64;
        for n in 3..=64 {
            let m = match p {
                _ if (n as i64 - 9) % p != 0 => 0,
                2 => match n % 8 {
                    1 => 3,
                    5 => 5,
                    _ => 1,
                },
                3 if n % 9 == 0 => 4,
                5 if n % 25 == 9 => 6,
                5 => 4,
                _ => 2,
            };
            let mut period = 1;
            while period <= m {
                period *= p as usize;
            }

            // Form the integer columns first: at rank 13 modulo 2, 5! is zero.
            let mut column = vec![1; n + 1 + period];
            for j in 0..m as i64 {
                assert_eq!(h(&column[..=n]), 0, "rank {n} mod {p}, column {j}");
                for (t, b) in column.iter_mut().enumerate() {
                    *b = *b * (t as i64 - j) / (j + 1);
                }
            }
            let gain = h(&column[..=n]);
            let scale = (1..p).find(|c| c * gain % p == 1).unwrap();
            for b in &mut column {
                *b = *b * scale % p;
            }
            let start = &column[..=n];
            assert_eq!(&column[period..], start);
            assert!(column[..m].iter().all(|&b| b == 0));
            assert_ne!(column[m], 0);
            // Decode every phase from m samples, then use one more for the scale.
            for t in 0..period {
                let mut row = [0; 7]; // The greatest unity order is six.
                row[..=m].copy_from_slice(&column[t..=t + m]);
                let mut place = period / p as usize;
                let mut phase = 0;
                for j in (1..=m).rev() {
                    if j == place {
                        phase += place * ((row[0] * gain) % p) as usize;
                        place /= p as usize;
                    }
                    for i in 0..j {
                        row[i] = (row[i + 1] - row[i]).rem_euclid(p);
                    }
                }
                assert_eq!((phase, row[0]), (t, scale));
            }
            if (n, p) == (13, 2) {
                // The raw tape is the correction, so the intended output is all zeros.
                let live = &column[4..=n + 4];
                let reset: Vec<_> = live.iter().zip(start).map(|(x, b)| x ^ b).collect();
                assert_eq!((h(live), h(&reset)), (1, 0));
                assert_eq!(&reset[..2], &[0, 1]);
                check_live_queries(&column);
            }

            // Advance both windows independently, never resetting the correction.
            let mut raw = vec![0; n + 1];
            raw[n] = 1;
            let mut clean: Vec<_> = raw.iter().zip(start).map(|(x, b)| x - b).collect();
            for &offset in &column[n + 1..] {
                assert_eq!((h(&raw), h(&clean)), (1, 0));
                for w in [&mut raw, &mut clean] {
                    let next = filter_next(w).unwrap().rem_euclid(p);
                    w.rotate_left(1);
                    w[n] = next;
                }
                assert_eq!((raw[n] - clean[n]).rem_euclid(p), offset);
            }
        }
    }
}

fn check_live_queries(column: &[i64]) {
    for phase in 0..8 {
        let hit = |t: usize| column[phase + t] != 0;
        let guess = match [0, 3, 4].into_iter().find(|&t| hit(t)) {
            Some(t) => (if hit(t + 2) { 5 } else { 7 }) - t,
            None if hit(5) => 0,
            None => 6,
        };
        assert_eq!(guess, phase);
    }

    // Can any earlier choice of live queries do as well? Bit i names phase i.
    fn possible(phases: u8, dates: &[u8], budget: u32) -> bool {
        if phases.count_ones() <= 1 {
            return true;
        }
        if phases.count_ones() > 1 << budget {
            return false;
        }
        dates.iter().enumerate().any(|(t, &hits)| {
            let rest = &dates[t + 1..];
            possible(phases & hits, rest, budget - 1) && possible(phases & !hits, rest, budget - 1)
        })
    }
    let hits = (0..8).fold(0_u8, |mask, i| mask | ((column[i] as u8) << i));
    let dates = [0, 1, 2, 3, 4, 5, 6].map(|t| hits.rotate_right(t));
    assert!(!possible(u8::MAX, &dates[..4], 4));
    assert!(possible(u8::MAX, &dates[..5], 5));
    assert!(!possible(u8::MAX, &dates[..6], 4));
    assert!(possible(u8::MAX, &dates, 4));
}

#[test]
fn one_gap_of_two_and_one_of_three_date_the_same_rank_nine_signal() {
    let offset = |t: i64| {
        let choose_three = t * (t - 1) * (t - 2) / 6;
        t * choose_three % 6
    };
    let read = |phase, dates: [i64; 3]| dates.map(|d| offset(phase + d));
    for t in 0..36 {
        let w: [i64; 10] = std::array::from_fn(|i| offset(t + i as i64));
        assert_eq!(residual(&w).unwrap().rem_euclid(6), 1);
        assert_eq!(filter_next(&w).unwrap().rem_euclid(6), offset(t + 10));
        assert_eq!(offset(t), offset(t + 36));
        assert_eq!(offset(2 * t), offset(2 * t + 18));
        assert_eq!(offset(3 * t), offset(3 * t + 12));
        for dates in [[0, 2, 5], [0, 3, 5], [0, 1, 3]] {
            let replies = read(t, dates);
            assert!((0..t).all(|other| read(other, dates) != replies));
        }
    }
    assert_eq!(read(0, [0, 1, 2]), read(28, [0, 1, 2]));
    assert_ne!(offset(3), offset(31));
}

#[test]
fn only_the_uncancelled_prefix_counts_are_needed() {
    let half = Share::of(1, 1).unwrap();
    let alternating = |k| Credit::EVEN.grant(k, half).0;
    for n in 3..=64 {
        let e = coxeter(n);
        // On an alternating tape, swapping neighbours changes only the
        // prefix at their boundary. Flipping the last bit changes only the total.
        let h: i128 = e.iter().step_by(2).sum();
        let mut last = 0;
        let mut reads = 0;
        let got = residual_from_counts(n as u64, |k| {
            if k <= last {
                return None;
            }
            last = k;
            reads += 1;
            Some(alternating(k))
        });
        assert_eq!(got, Some(h));
        assert_eq!(reads, [3, 1, 3].get(n - 3).copied().unwrap_or(5));
        for k in 1..=n + 1 {
            let jump = e[k - 1] - e.get(k).copied().unwrap_or(0);
            let got = residual_from_counts(n as u64, |i| (i != k as u64).then(|| alternating(i)));
            assert_eq!(got, (jump == 0).then_some(h));
        }
    }
    for n in [0, 1, 2, u64::MAX] {
        assert_eq!(residual_from_counts(n, |_| unreachable!()), None);
    }
    let n = u64::MAX - 1;
    assert_eq!(residual_from_counts(n, Some), Some(9 - i128::from(n)));
}

#[test]
fn a_pulse_separates_admission_even_when_every_raw_check_agrees() {
    for phase in 0..23 {
        let w: [i64; 34] = std::array::from_fn(|i| i64::from(i % 23 == phase));
        let raw = |n: usize| w[n + 1] - filter_next(&w[..=n]).unwrap();
        assert_eq!(raw(9), raw(32));
        let small = residual(&w[..=9]).unwrap();
        let large = residual(&w[..=32]).unwrap();
        assert_eq!(large - small, -1);
        if phase == 22 {
            assert_eq!((small, large), (0, -1));
        }
        if phase == 0 {
            assert_eq!(large, 0); // Unmarked phase can mimic the smaller rank.
        }
    }
    let mut column = [1_i64; 33];
    for j in 0..=22 {
        let delta = residual(&column).unwrap() - residual(&column[..=9]).unwrap();
        assert_eq!(delta.rem_euclid(23), if j == 22 { 22 } else { 0 });
        // Prefix sums turn binomial column j into column j+1.
        let mut sum = 0;
        for x in &mut column {
            let next = (sum + *x) % 23;
            *x = sum;
            sum = next;
        }
    }
}

#[test]
fn admission_parities_recover_one_more_rank_bit_per_period() {
    let start = Credit::from_bits(0);
    let mut replies = [0_u64; 259]; // 256 consecutive ranks starting at three.
    for bit in 0..8 {
        let period = 1_u64 << bit;
        let share = Share::of(1, period - 1).unwrap();
        let pulse: [i64; 259] =
            std::array::from_fn(|i| i64::from((i as u64 + 1).is_multiple_of(period)));
        for (n, code) in replies.iter_mut().enumerate().skip(3) {
            let h = residual(&pulse[..=n]).unwrap();
            let count = |k| Some(start.grant(k, share).0);
            assert_eq!(residual_from_counts(n as u64, count), Some(h));
            *code |= (h.rem_euclid(2) as u64) << bit;
            let rank = match *code % 4 {
                0 => *code + 5,
                2 => code.wrapping_sub(3),
                _ => *code - 1,
            };
            assert_eq!(rank % (2 * period), n as u64 % (2 * period));
        }
    }
    assert_eq!((replies[9], replies[17], replies[32]), (4, 12, 33));

    // A represented 1/23 falls short at the very first exact pulse.
    let share = Share::of(1, 22).unwrap();
    assert_eq!(residual_from_counts(22, |k| Some(k / 23)), Some(1));
    let count = |k| Some(start.grant(k, share).0);
    assert_eq!(residual_from_counts(22, count), Some(0));
}

#[test]
fn coincident_taps_and_signed_boundaries_are_exact_and_atomic() {
    // n=3 cancels the tap at index 2. n=4 cancels both internal pairs.
    assert_eq!(filter_next(&[-3, 5, i64::MIN, 1]), Some(1));
    let m = i64::MAX;
    let mut w = [m, i64::MIN, 0, m, 1 - m];
    assert_eq!(History::new(&mut w).unwrap().advance(), Some(m));
    let forward = [m, -m, i64::MIN, 0, 0, 0];
    for backwards in [false, true] {
        let mut w = forward;
        if backwards {
            w.reverse();
        }
        let seed = w;
        let mut ring = History::new(&mut w).unwrap();
        assert_eq!(
            if backwards {
                ring.retreat()
            } else {
                ring.advance()
            },
            None
        );
        assert_eq!(ring.as_slices(), (&seed[..], &[][..]));
    }
    let mut small = [-1; 3];
    assert_eq!(residual(&small), None);
    assert_eq!(filter_next(&small), None);
    assert!(History::new(&mut small).is_none());
}

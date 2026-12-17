//! Induction for the plain caps and the earlier stopping test at 64 owners.
//! All ordinates are in tenths of a roster tick. No simulated share sequence.
use super::B;

// Is there a z in [10,high/a] making all six affine excesses strictly positive?
// Intersect the half-lines by cross multiplication. A wide spread forces z > 10.
fn possible(high: i64, a: i64, excess: impl Fn(i64) -> [[i64; 2]; 3]) -> bool {
    let (mut lo, mut hi) = ((10, 1), (high, a));
    for (&base, &next) in excess(0).iter().flatten().zip(excess(1).iter().flatten()) {
        let slope = next - base;
        if slope == 0 && base <= 0 {
            return false;
        }
        if slope > 0 && -base * lo.1 > lo.0 * slope {
            lo = (-base, slope);
        } else if slope < 0 && base * hi.1 < hi.0 * -slope {
            hi = (base, -slope);
        }
    }
    lo.0 * hi.1 < hi.0 * lo.1
}

fn bounds(n: i64, g: i64, guarded: bool) -> [i64; 69] {
    let base = [
        0, 67, 133, 197, 259, 321, 380, 436, 489, 0, 594, 644, 693, 740, 785, 827, 867, 905, 940,
        973, 1004, 1033, 1059, 1083, 1106, 1128, 1150, 1173, 1202, 1242, 1265, 1287, 1307, 1326,
        1344, 1360, 1376,
    ];
    let mut bounds = [0; 69];
    let mut harmonic = 0;
    for k in (1..=n).rev() {
        bounds[k as usize] = if guarded {
            10 * B[k as usize]
        } else if k > 36 {
            // Round each reciprocal upwards before rounding the whole bound.
            10 * ((n * k * harmonic + 999_999_999) / 1_000_000_000)
        } else if k != 9 {
            10 * (base[k as usize] - (68 - n) * k)
        } else if g == 9 {
            5400
        } else if n == 68 {
            5356
        } else {
            10 * (8 * n - 9)
        };
        harmonic += (1_000_000_000 + k - 1) / k;
    }
    bounds
}

fn check(n: i64, g: i64, guarded: bool) {
    let unit = 10 * n;
    let bounds = bounds(n, g, guarded);
    let b = |k: i64| bounds[k as usize];
    let fixed = (n, g) == (68, 8);
    let refine = g == 8 && !guarded;
    assert_eq!(b(1), unit - 10);
    assert!(fixed || b(g + 1) <= (g + 1) * (unit - 10) - unit);
    if refine {
        let threshold = 100 * (n - 10);
        for a in 1..=6 {
            assert!(b(a) + unit <= 8 * unit - 100 * a);
        }
        assert!(threshold > b(9) && threshold - b(8) >= b(2) - unit);
        assert!(90 * (n - 10) + 2 * n <= b(9));
    }
    if guarded {
        for k in 31..64 {
            assert!((k + 1) * b(k) >= k * (b(k + 1) + unit));
        }
    }
    // Rank one follows directly by counting crossings before issuance.
    for k in 2..=if guarded { 30 } else { 36 } {
        // The ordinary cases at 68 prove the stronger whole-part target too.
        let target = if fixed && k == 9 { 5355 } else { b(k) };
        assert!(10 * k * (n - k) <= target);
        assert!(!guarded || 400 * k <= target);
        for a in 1..=g {
            check_crossings(n, g, guarded, k, a, target, b);
        }
    }
}

fn check_crossings(
    n: i64,
    g: i64,
    guarded: bool,
    k: i64,
    a: i64,
    target: i64,
    b: impl Fn(i64) -> i64,
) {
    let unit = 10 * n;
    let refine = g == 8 && !guarded;
    let high = b(a) + unit * (1 - g + a);
    if high <= 10 * a {
        return;
    }
    for v in 0..=k.min(g - 1) {
        let extra = refine && v == 0 && (11..=15).contains(&k);
        for u in 0..=a.min(k - v) {
            if u > v && !extra {
                continue;
            }
            let m = k - u - v;
            let r = a + m;
            let outside = g - 1 - v;
            let d = n - r - outside;
            assert!(d >= v && d > 0);
            if refine && (k, r, v) == (9, 10, 7) {
                assert_eq!((a, u, m), (8, 0, 2)); // ten high scores, checked separately
                continue;
            }
            let prove = |cap, top: i64, low| {
                let fails = possible(high, a, |z| {
                    let h = (a - u) * z + (g - a + u) * unit;
                    let c = if u == 0 { 0 } else { b(u) + (1 - u) * unit };
                    [m * z + c, (m + u) * z, top + unit - h].map(|p| {
                        let rest = unit - p - h - outside * low;
                        [d * v * z, v * (unit * d + rest)].map(|dq| d * (p - cap) + dq)
                    })
                });
                assert!(!fails, "n={n} g={g} k={k} a={a} u={u} v={v}");
            };
            if extra {
                prove(b(k - 1) + 140, b(r), 10 - unit);
            }
            if u > v {
                continue;
            }
            if refine && k == 9 && (11..=15).contains(&r) {
                // Bin n + minimum. Charge the two endpoints against us.
                for w in [1, 14, 26, 35, 41, 46, 48, 49, n].windows(2) {
                    prove(target, b(r).min(b(r - 1) + 10 * w[1]), 10 * w[0] - unit);
                }
            } else {
                prove(target, b(r), if guarded { -560 } else { 10 - unit });
            }
        }
    }
}

#[test]
fn seven_transfers_preserve_all_top_sums() {
    assert_eq!((B[1], B[9], B[64]), (63, 503, 0));
    check(64, 8, true);
    for n in 53..=68 {
        // With six transfers, two turns on the nine empty owners force eight payments.
        assert!(n * 11 > 8 * 8 * 9);
        check(n, 8, false);
    }
    check(68, 9, false);
}

#[test]
fn rounding_the_seven_smallest_donors_saves_one_part() {
    // Balance a fixed integer total as evenly as possible to maximize the
    // smallest k. Check every offset inside the two linear bounds at h=16.
    let smallest = |sum: i64, len: i64, k: i64| k * (sum / len) + (sum % len + k - len).max(0);
    let peak = (-8..=39)
        .map(|t| {
            let p = smallest(10368 + t, 10, 2);
            let q = if t <= 0 {
                smallest(58 * 928 - t, 58, 7)
            } else {
                smallest(52 * 928 - t - 6 * ((t + 9) / 10), 52, 7)
            };
            p + q
        })
        .max()
        .unwrap();
    assert_eq!(peak, 8568);
    for h in 1..=19 {
        let forced = 2 * (68 * h / 10) >= 13 * h + 9;
        let top = if h == 16 { peak } else { 2678 * h / 5 };
        assert_eq!(forced, top > 535 * h + 8);
        assert_eq!(forced, h == 15 || h >= 17);
    }
}

#[cfg(feature = "experimental-grants")]
#[test]
fn changing_only_the_admissible_widths_breaks_the_transfer_promise() {
    use morph::{
        credit::serve,
        experimental::grants::{Error, Owner, repair},
        partition::Partition,
    };

    // Parts per tick before and after, cost of nine crossings less supply.
    for (h, next, gap) in [
        (14, 14, 1),
        (14, 16, -1),
        (16, 14, 1),
        (16, 16, 1),
        (15, 15, 0),
        (17, 17, 0),
    ] {
        let scale = if h == next { h } else { 112 };
        let (unit, band) = (68 * scale, 67 * scale);
        let mut owed = [0i64; 68];
        let mut earned = [0i64; 68];
        let mut held = [0u64; 68];
        for turn in 1..=59 {
            let mut end = 0;
            let ends = std::array::from_fn::<_, 68, _>(|i| {
                let width = if turn < 59 {
                    scale
                } else if i < 58 {
                    0
                } else {
                    (68 * h / 10 + i64::from(i as i64 - 58 < 68 * h % 10)) * (scale / h)
                };
                earned[i] += width;
                end += width;
                end as u64
            });
            assert_eq!(end, unit);
            held[serve(&mut owed, Partition::from_ends(&ends).unwrap()).unwrap()] += 1;
            for _ in 0..7 {
                let hi = (0..68).rev().max_by_key(|&i| owed[i]).unwrap();
                let lo = (0..68).min_by_key(|&i| owed[i]).unwrap();
                if owed[hi] - owed[lo] <= unit {
                    break;
                }
                held[lo] -= 1;
                held[hi] += 1;
                owed[lo] += unit;
                owed[hi] -= unit;
            }
            for i in 0..68 {
                assert_eq!(owed[i], earned[i] - unit * held[i] as i64);
                assert!(owed[i].abs() <= band);
            }
        }
        // Fill the nine smallest gaps strictly past the edge. Put any
        // surplus (or shortfall) on the ninth and ask for an independent plan.
        let step = scale / next;
        let mut ids = std::array::from_fn::<_, 68, _>(|i| i);
        ids.sort_unstable_by_key(|&i| -owed[i]);
        let mut shares = [0; 68];
        for &i in &ids[..9] {
            assert_eq!(held[i], 0);
            shares[i] = (band - owed[i]) / step + 1;
        }
        assert_eq!(shares.iter().sum::<i64>() - 68 * next, gap);
        shares[ids[8]] -= gap;
        let owners = std::array::from_fn::<_, 68, _>(|i| {
            let e = earned[i] + step * shares[i];
            Owner {
                assigned: held[i],
                locked: (earned[i] / unit) as u64,
                min: ((e - band + unit - 1) / unit) as u64,
                max: ((e + band) / unit) as u64,
            }
        });
        let minimum = if gap > 0 { 7 } else { 8 };
        let mut after = [0; 68];
        assert_eq!(repair(&owners, 60, minimum, Some(&mut after)), Ok(minimum));
        assert_eq!(after.iter().sum::<u64>(), 60);
        for i in 0..68 {
            assert!((earned[i] + step * shares[i] - unit * after[i] as i64).abs() <= band);
        }
        assert_eq!(
            repair(&owners, 60, minimum - 1, None),
            Err(Error::BudgetExceeded { minimum })
        );
        let (before, after) = (68 * h, 68 * next);
        println!("{before} -> {after}: gap {gap:+}, {minimum} transfers");
    }
}

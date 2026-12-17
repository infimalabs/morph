use morph::experimental::{
    joining::{short_next, short_prev},
    rank::{Certificate, Clock, certify},
};

type Word = [i64; 3];

#[cfg(test)]
#[path = "outage.rs"]
mod outage;

fn combine(a: Word, b: Word, op: fn(i64, i64) -> Option<i64>) -> Option<Word> {
    Some([op(a[0], b[0])?, op(a[1], b[1])?, op(a[2], b[2])?])
}

fn step((u, v): (Word, Word)) -> Option<(Word, Word)> {
    Some((
        short_next(combine(u, v, i64::checked_add)?)?,
        short_next(v)?,
    ))
}

fn undo((upper, lower): (Word, Word)) -> Option<(Word, Word)> {
    let v = short_prev(lower)?;
    Some((combine(short_prev(upper)?, v, i64::checked_sub)?, v))
}

// Six consecutive upper readings; only the small exact fixtures below use this.
fn tape(mut state: (Word, Word), taps: [usize; 6]) -> [i64; 6] {
    std::array::from_fn(|tick| {
        if tick != 0 {
            state = step(state).unwrap();
        }
        state.0[taps[tick]]
    })
}

fn native_tape(state: (Word, Word)) -> [i64; 6] {
    tape(state, [0; 6])
}

fn residual(s: [i64; 6]) -> Word {
    std::array::from_fn(|i| s[i + 3] - s[i + 1] - s[i])
}

// The source forms this combination before discarding the second digit.
fn trace_carry([a, b, c]: Word) -> i64 {
    let numerator = (7 * a + 10 * b + c).rem_euclid(529);
    assert_eq!(numerator % 23, 0);
    numerator / 23
}

// Both instruments supply the first five oldest readings and the same linear
// form h of the drive, either exactly or modulo 23.
fn recover([x, y, z, s, t, _]: [i64; 6], h: i64) -> (Word, Word) {
    let a = s - y - x;
    let b = t - z - y;
    let v = [
        -a - 2 * b + 4 * h,
        2 * a + 3 * b - 6 * h,
        -3 * a - 4 * b + 9 * h,
    ];
    ([x, y - v[1], z - 2 * v[2]], v)
}

fn switched(s: [i64; 6]) -> (Word, Word) {
    let [a, b, _] = residual(s);
    let [x, y, z, _, _, middle] = s;
    recover(s, 2 * (a + b) - (middle - x - 2 * y - z))
}

fn six_words(driven: (Word, Word), free: (Word, Word)) {
    use morph::experimental::cartan::determinant;

    const SWITCH: [usize; 6] = [0, 0, 0, 0, 0, 1];
    const WEIGHTS: [i64; 6] = [-7, -17, -11, 6, 10, 1];
    // Store the six basis responses as rows (the transpose has the same determinant).
    let basis: [_; 6] = std::array::from_fn(|i| {
        let unit = |j| i64::from(i == j);
        (
            std::array::from_fn(unit),
            std::array::from_fn(|j| unit(j + 3)),
        )
    });
    let det = |columns: [[i64; 6]; 6]| determinant(&columns.map(Vec::from)).unwrap();
    for tap in 0..3 {
        assert_eq!(det(basis.map(|state| tape(state, [tap; 6]))), 23);
    }
    let moved = basis.map(|state| tape(state, SWITCH));
    assert_eq!(det(moved), -1);
    assert_eq!(moved.map(switched), basis);

    let oldest = basis.map(native_tape);
    for (i, weight) in WEIGHTS.into_iter().enumerate() {
        let replaced = oldest.map(|mut s| {
            s[i] = trace_carry(residual(s));
            s
        });
        assert_eq!(det(replaced), weight);
    }
    let wrap = |x: i64| x.rem_euclid(23);
    for state in [driven, free, ([-9, 40, 13], [-24, 49, 533])] {
        assert_eq!(switched(tape(state, SWITCH)), state);
        let s = native_tape(state);
        let h = trace_carry(residual(s));
        for (i, weight) in WEIGHTS.into_iter().enumerate() {
            // The receiver has only five ordinary residues and h. The missing
            // residue makes the weighted sum zero modulo 23.
            let mut received = s.map(wrap);
            received[i] = 0;
            let sum: i64 = WEIGHTS.iter().zip(received).map(|(w, x)| w * x).sum();
            let inverse = (1..23).find(|k| wrap(k * weight) == 1).unwrap();
            received[i] = wrap(-inverse * sum);
            let (u, v) = recover(received, h);
            assert_eq!(
                (u.map(wrap), v.map(wrap)),
                (state.0.map(wrap), state.1.map(wrap))
            );
        }
    }
    assert_ne!(tape(driven, SWITCH).map(wrap), tape(free, SWITCH).map(wrap));

    // Unlabelled alternation: both states scale by 10, and their two taps swap.
    let a = ([1, 10, 8], [0; 3]);
    let b = ([10, 1, 9], [3, 7, 1]);
    for state in [a, b] {
        let scale = |x| wrap(10 * x);
        let (u, v) = step(state).unwrap();
        assert_eq!(
            (u.map(wrap), v.map(wrap)),
            (state.0.map(scale), state.1.map(scale))
        );
    }
    assert_eq!(
        tape(a, [0, 1, 0, 1, 0, 1]).map(wrap),
        tape(b, [1, 0, 1, 0, 1, 0]).map(wrap)
    );
}

fn native_read() {
    let drive = [1, 10, 8];
    let driven = ([0; 3], drive);
    let free = ([0, 10, 16], [0; 3]);
    six_words(driven, free);
    let exact = native_tape(driven);
    assert_eq!((exact[3], native_tape(free)[3]), (33, 10));
    assert_eq!(residual(exact), [23, 46, 46]);

    // A full returning joint state makes this a collision for arbitrarily long tapes.
    let mut pair = [driven, free];
    for _ in 0..506 {
        assert_eq!(pair[0].0[0], pair[1].0[0]);
        pair = pair.map(|s| {
            let (u, v) = step(s).unwrap();
            (u.map(|x| x.rem_euclid(23)), v.map(|x| x.rem_euclid(23)))
        });
    }
    assert_eq!(pair, [driven, free]);

    // The columns of D are those of the trace matrix, in order 0, 2, 1.
    let t = [3, 0, 2]; // Tr(1), Tr(ρ), Tr(ρ²)
    let t1 = short_next(t).unwrap();
    let trace = [t, t1, short_next(t1).unwrap()];
    for v in [[1, 0, 0], [0, 1, 0], [0, 0, 1], drive, [-24, 49, 533]] {
        let s = native_tape(([-9, 40, 13], v));
        let r = residual(s);
        let recovered = recover(s, trace_carry(r)).1;
        assert_eq!(
            recovered.map(|x| x.rem_euclid(23)),
            v.map(|x| x.rem_euclid(23))
        );
        assert_eq!(r, trace.map(|[a, b, c]| a * v[0] + c * v[1] + b * v[2]));
        for m in [8, 529] {
            let [a, b, c] = residual(s.map(|x| x.rem_euclid(m)));
            // adj(D) r = 23 v. Reduce before dividing a wrapped numerator.
            let n = [
                5 * a - 6 * b + 4 * c,
                4 * a + 9 * b - 6 * c,
                -6 * a - 2 * b + 9 * c,
            ]
            .map(|x| x.rem_euclid(m));
            if m == 529 {
                assert!(n.iter().all(|x| x % 23 == 0));
                assert_eq!(n.map(|x| x / 23), v.map(|x| x.rem_euclid(23)));
            } else {
                // 7 is the inverse of 23 modulo 8.
                assert_eq!(n.map(|x| 7 * x % 8), v.map(|x| x.rem_euclid(8)));
            }
        }
    }
    for t in 0..23 {
        let s = native_tape(([0, -10 * t, -16 * t], drive.map(|x| t * x)));
        assert_eq!(s.map(|x| x.rem_euclid(23)), [0; 6]);
        assert_eq!(trace_carry(residual(s)), 6 * t % 23);
    }
    println!(
        "At one read per tick, drive {drive:?} and a free upper clock agree forever modulo 23. \
         Tick 3 before wrapping: 33 versus 10. Six readings modulo 529 recover the drive modulo 23.\n\
         With one pre-wrap carry, 23 drives that sound like silence give 23 distinct answers."
    );
}

pub(super) fn run() {
    let start: (Word, Word) = ([1, 2, 3], [1, 0, 0]);
    let mut coupled = start;
    let mut independent = start;
    let mut exact = [0; 11];
    let mut control = [0; 11];
    for tick in 0..=20 {
        // Reading the lower copy alone never sees the coupling.
        assert_eq!(coupled.1, independent.1);
        if tick % 2 == 0 {
            exact[tick / 2] = coupled.0[0];
            control[tick / 2] = independent.0[0];
            assert_eq!(
                coupled.0.map(|x| x.rem_euclid(2)),
                independent.0.map(|x| x.rem_euclid(2))
            );
        }
        if tick == 3 {
            assert_eq!((coupled.0[0], independent.0[0]), (6, 3));
        }
        let next = step(coupled).expect("fixture fits i64");
        assert_eq!(undo(next), Some(coupled));
        coupled = next;
        independent = (
            short_next(independent.0).unwrap(),
            short_next(independent.1).unwrap(),
        );
    }
    assert_eq!(exact[..4], [1, 3, 5, 14]);
    assert_eq!(control[..4], [1, 3, 5, 8]);
    let coarse = Clock::from_traces(0, -1).stride(2).unwrap();
    for w in control.windows(4) {
        assert_eq!(coarse.step([w[0], w[1], w[2]]), Some([w[1], w[2], w[3]]));
    }
    let Certificate::AtLeast {
        order: 6,
        determinant,
    } = certify(&exact, 0).unwrap()
    else {
        panic!("expected a nonsingular six-by-six Hankel minor");
    };
    println!(
        "Exact oldest word every two ticks: coupled {:?}, independent {:?}.\nEleven exact coupled readings certify order at least six (Hankel determinant {determinant}).\nEven-tick parity cannot see the coupling. At tick three the same tap reads 6 versus 3; the lower copy stays identical.",
        &exact[..4],
        &control[..4]
    );
    native_read();
}

#[test]
fn old_taps_at_integer_and_wrapped_plastic_strides() {
    let plastic = Clock::from_traces(0, -1);
    for (n, gain) in [(1, 0), (7, 7), (11, 22), (29, 3480)] {
        let coarse = plastic.stride(n).unwrap();
        assert_eq!(coarse, Clock::from_traces(gain, -1));
        for seed in [[1, 0, 0], [0, 1, 0], [0, 0, 1]] {
            let mut x = seed;
            let [u, v, w, z] = std::array::from_fn(|_| {
                let reading = x[0];
                x = (0..n).fold(x, |s, _| short_next(s).unwrap());
                reading
            });
            assert_eq!(z - gain * w, u + v);
        }
    }

    // Fix the middle reading at 1. Advance to -n, n and 2n independently,
    // so a wrong middle coefficient cannot hide behind an even multiplier.
    let advance = |s| short_next(s).unwrap().map(|v| v.rem_euclid(512));
    let mut gain = [3, 0, 2];
    let mut past = [1, 0, 0];
    let mut now = past;
    let mut next = past;
    for n in 1_i64..=896 {
        gain = advance(gain);
        past = short_prev(past).unwrap().map(|v| v.rem_euclid(512));
        now = advance(now);
        next = advance(advance(next));
        let error = (past[0] + 1 + gain[0] * now[0] - next[0]).rem_euclid(512);
        let t = n / 14;
        let entry = match n % 14 {
            0 => 4,
            1 => 8 * t * (2 - t),
            7 => 24 * t,
            11 => -20 * t,
            2 | 4 | 8 | 9 => 2,
            _ => 1,
        };
        assert_eq!(
            error.trailing_zeros().min(9),
            entry.trailing_zeros().min(9),
            "stride {n}"
        );
        if n == 455 {
            assert_eq!(error, 256);
        }
    }
}

#[test]
fn delayed_ratio_can_hide_three_positive_steps() {
    fn det([a, b, _]: Word, [x, y, _]: Word) -> i128 {
        morph::determinant_in_place(&mut [[a, b], [x, y]].map(|row| row.map(i128::from))).unwrap()
    }

    for a in 1..=5 {
        for b in 1..=5 {
            // Clear the first denominator. No calibration survives to the second read.
            let mut boundary = [a, b, a];
            let mut hidden = [0, 0, 1];
            let mut minors = [0, b, -a - b];
            let mut frames: [Word; 12] = std::array::from_fn(|i| [a, b, i as i64 + 1]);
            for delay in 1..=30 {
                boundary = short_next(boundary).unwrap();
                hidden = short_next(hidden).unwrap();
                let d = det(boundary, hidden);
                assert_eq!(d, i128::from(minors[1]));
                let [x, y, z] = minors;
                minors = [y, z, x - z];
                if delay <= 10 {
                    assert_eq!(d == 0, delay == 9 && a == b);
                }
                for (c, frame) in (1..).zip(&mut frames) {
                    let start = [a, b, c];
                    *frame = short_next(*frame).unwrap();
                    let [p, q, _] = *frame;
                    let read = [7 * p, 7 * q, 0];
                    let side = det(boundary, read);
                    if d == 0 {
                        assert_eq!(side, 0);
                    } else {
                        let prev = short_prev(start).unwrap();
                        assert_eq!(side * d > 0, prev.iter().all(|&v| v > 0));
                        assert_eq!(side, i128::from(c - a) * det(read, hidden));
                    }
                    if a == b && delay == 9 {
                        assert_eq!(3 * q, 4 * p);
                    }
                    if a == b && delay == 10 {
                        let predicted = if 3 * q >= 4 * p {
                            0
                        } else if 16 * q > 21 * p {
                            3
                        } else {
                            1
                        };
                        let depth = std::iter::successors(short_prev(start), |&s| short_prev(s))
                            .take_while(|s| s.iter().all(|&v| v > 0))
                            .count();
                        assert_eq!(predicted, depth);
                    }
                }
            }
        }
    }
}

#[test]
fn delayed_ratio_handoff_before_or_after_rounding() {
    use morph::experimental::evidence::ratio_probe;

    // Independent checks: all ordered slot pairs, then all ordered products
    // of two slots. The latter is what the receiver cannot build after rounding.
    let mut frames = [[1, 1, 1], [1, 1, 2]];
    for _ in 0..9 {
        frames = frames.map(|s| short_next(s).unwrap());
    }
    assert_eq!(frames, [[9, 12, 16], [12, 16, 21]]);
    for delay in 9..=30 {
        let [x, y] = frames.map(|s| s.map(|v| u64::try_from(v).unwrap()));
        let probe = ratio_probe(&x, &y).unwrap();
        let (n, d) = probe.contrast;
        for i in 0..3 {
            for j in 0..3 {
                let cross = |i: usize, j: usize| u128::from(x[i] * y[j]);
                assert!(cross(i, j) * d <= cross(j, i) * n);
            }
        }
        assert!(63 * n <= 64 * d);
        // A single constant reply fits both histories with absolute error 1/96.
        for [p, q, _] in frames {
            assert!((96 * q - 127 * p).abs() <= p);
        }
        if delay == 9 {
            let tensor = |s: [u64; 3]| std::array::from_fn::<_, 9, _>(|i| s[i / 3] * s[i % 3]);
            let square = ratio_probe(&tensor(x), &tensor(y)).unwrap();
            assert_eq!(square.contrast, (n * n, d * d));
            assert!(n * 64 * 64 <= d * 65 * 65);
            assert!(square.contrast.0 * 64 * 64 > square.contrast.1 * 65 * 65);
            let scaled = ratio_probe(&x.map(|v| 7 * v), &y.map(|v| 3 * v)).unwrap();
            assert_eq!((scaled.numerator, scaled.denominator), (2, 0));
            assert_eq!(63 * scaled.contrast.0, 64 * scaled.contrast.1);
        }
        frames = frames.map(|s| short_next(s).unwrap());
    }
}

#[test]
fn ratio_probe_keeps_a_one_unit_difference_at_full_width() {
    use morph::experimental::evidence::ratio_probe;

    let m = u64::MAX;
    let probe = ratio_probe(&[m, m - 1], &[m - 1, m - 2]).unwrap();
    assert_eq!((probe.numerator, probe.denominator), (1, 0));
    assert_eq!(probe.contrast.0 - probe.contrast.1, 1);
    let same = ratio_probe(&[3, 6], &[5, 10]).unwrap();
    assert_eq!(same.numerator, same.denominator);
    assert_eq!(same.contrast.0, same.contrast.1);
    assert_eq!(ratio_probe(&[], &[]), None);
    assert_eq!(ratio_probe(&[1], &[1, 2]), None);
    assert_eq!(ratio_probe(&[1, 0], &[2, 3]), None);
    assert_eq!(ratio_probe(&[2, 3], &[1, 0]), None);
}

#[test]
fn spiral_ratio_reopens_a_blind_meter_only_on_the_live_frame() {
    use morph::experimental::joining::positive_step;

    for a in 1..=8 {
        for c in 1..=32 {
            let live = (0..9).fold([a, a, c], |s, _| short_next(s).unwrap());
            assert_eq!(3 * live[1], 4 * live[0]);
            let (changed, shift) = positive_step(live).unwrap();
            assert_eq!(shift, -4);
            let [p, q, _] = changed;
            // z = p/(q-p) - 2. No common unit is needed across readings.
            assert!(q > p);
            assert_eq!(a * p, (2 * a + c) * (q - p));
            assert_eq!((0..4).fold(changed, |s, _| short_next(s).unwrap()), live);
        }
    }
    assert_eq!(short_prev([1; 3]), Some([0, 1, 1]));
    assert_eq!(positive_step([1; 3]), Some(([2, 2, 3], 3)));
    assert_eq!(positive_step([5, 7, 9]), Some(([2, 2, 3], -4)));
}

#[test]
fn spiral_ratio_precision_tracks_the_turn_even_below_a_float_ulp() {
    use morph::{experimental::evidence::ratio_probe, ring::Plastic};

    let r = Plastic::RHO;
    // q = -1/2 + i b. The longest edge joins 1 and q.
    let b = (r.powi(-3) - 0.25).sqrt();
    let diameter = 1.5_f64.hypot(b);
    let altitude = diameter * b;
    let floor = 0.5 / (1.0 + r + r * r);
    let chart = |s: Word| {
        let [a, b0, c] = s.map(|v| v as f64);
        let y = a + r * r * b0 + r * c;
        let re = a + (0.25 - b * b) * r * r * b0 - 0.5 * r * c;
        let im = b * (r * c - r * r * b0);
        (re / y, im / y)
    };
    for mut pair in [
        [[1, 1, 1], [1, 1, 2]],
        [[1, 2, 3], [3, 2, 1]],
        [[9, 1, 1], [1, 8, 1]],
    ] {
        let [(x, y), (u, v)] = pair.map(chart);
        let distance = (x - u).hypot(y - v);
        let sum = combine(pair[0], pair[1], i64::checked_add).unwrap();
        let (p, t) = chart(sum);
        assert!((p - (x + u) / 2.0).hypot(t - (y + v) / 2.0) > 1e-6);
        let (p, t) = chart(short_next(pair[0]).unwrap());
        assert!((p + x / 2.0 + b * y).hypot(t + y / 2.0 - b * x) < 1e-14);
        for delay in 1..=140 {
            pair = pair.map(|s| short_next(s).unwrap());
            if delay < 5 {
                continue;
            }
            let [a, c] = pair.map(|s| s.map(|v| u64::try_from(v).unwrap()));
            let (n, d) = ratio_probe(&a, &c).unwrap().contrast;
            // Subtract on the exact grid before converting to binary64.
            let log_h = ((n - d) as f64 / d as f64).ln_1p();
            let gap = distance * r.powf(-1.5 * f64::from(delay));
            assert!(4.0 * gap / diameter <= log_h);
            assert!(log_h <= 2.0 * gap / (floor * altitude));
            if delay == 140 {
                assert!(n > d && log_h < f64::EPSILON);
            }
        }
    }
}

#[test]
fn spiral_ratio_mixed_means_commute_with_both_clocks() {
    use morph::experimental::frame::{PhaseStep, SixRegister};

    const ZERO: SixRegister = SixRegister([[0; 3]; 2]);
    let axes: [_; 6] = std::array::from_fn(|i| {
        let mut v = ZERO;
        v.0.as_flattened_mut()[i] = 1;
        v
    });
    for (i, axis) in axes.iter().enumerate() {
        assert_eq!(axis.checked_mul(axes[5 - i]), Some(axes[5]));
    }
    let golden = PhaseStep::FromGolden(0);
    let plastic = PhaseStep::FromUnity(6);
    let path = [plastic, golden, plastic, golden];
    for mask in 1_u32..64 {
        let select = |mut points: [SixRegister; 6]| {
            for (i, point) in points.iter_mut().enumerate() {
                if mask & (1 << i) == 0 {
                    *point = ZERO;
                }
            }
            points.reverse();
            points
        };
        let mut columns = select(axes);
        let mut points = axes;
        for step in path {
            step.advance(&mut columns).unwrap();
            points = points.map(|x| match step {
                PhaseStep::FromUnity(_) => x.plastic_step().unwrap(),
                PhaseStep::FromGolden(_) => x.golden_step().unwrap(),
            });
            assert_eq!(columns, select(points));
        }
        for step in path.into_iter().rev() {
            step.undo(&mut columns).unwrap();
        }
        assert_eq!(columns, select(axes));
    }

    // The one-sided move fits. Rebuilding from the moved axes on both
    // indices would require a second golden step on the transposed bank.
    let mut wide = axes.map(|v| SixRegister(v.0.map(|row| row.map(|n| n * i64::MAX))));
    wide.reverse();
    golden.advance(&mut wide).unwrap();
    let mut transpose = [ZERO; 6];
    for (i, col) in wide.iter().enumerate() {
        for (j, &v) in col.0.as_flattened().iter().enumerate() {
            transpose[j].0.as_flattened_mut()[i] = v;
        }
    }
    let before = transpose;
    assert_eq!(golden.advance(&mut transpose), None);
    assert_eq!(transpose, before);
}

#[test]
fn spiral_ratio_midpoint_ignores_independent_units() {
    use morph::experimental::frame::{PhaseStep, SixRegister};

    let x = SixRegister([[1, 0, 2], [1, 3, 0]]);
    let y = SixRegister([[0, 1, 3], [0, 2, 1]]);
    let scale = |v: SixRegister, k| SixRegister(v.0.map(|r| r.map(|n| k * n)));
    let midpoint = |a: SixRegister, b: SixRegister| {
        let a = a.0.as_flattened();
        let b = b.0.as_flattened();
        std::array::from_fn::<_, 6, _>(|j| {
            SixRegister(std::array::from_fn(|r| {
                std::array::from_fn(|c| {
                    let i = 3 * r + c;
                    a[i] * b[j] + b[i] * a[j]
                })
            }))
        })
    };
    let m = midpoint(x, y);
    assert_eq!(midpoint(scale(x, 7), scale(y, 3)), m.map(|v| scale(v, 21)));
    // Here x+y weights the first two slots 1:1 instead of Y(y):Y(x).
    // The first two columns of the midpoint are the opposite endpoints.
    assert_eq!([m[0], m[1]], [y, x]);
    let mut moved = m;
    PhaseStep::FromGolden(0).advance(&mut moved).unwrap();
    PhaseStep::FromUnity(6).advance(&mut moved).unwrap();
    let forward = |v: SixRegister| v.golden_step().unwrap().plastic_step().unwrap();
    assert_eq!([moved[0], moved[1]], [forward(y), forward(x)]);
}

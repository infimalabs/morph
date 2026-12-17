//! Recover one tick of each charge history, not just its positive real mode.

const CHARGES: [i64; 5] = [-2, -1, 0, 1, 2];

// Each forward factor E³ - pE - 1 shortens the live window by three.
// On the q component this factor instead acts as (q-p)E.
fn component(mut window: [i64; 13], q: i64) -> Option<i64> {
    let mut live = window.len();
    let mut divisor = 1;
    for p in CHARGES.into_iter().filter(|&p| p != q) {
        live -= 3;
        for i in 0..live {
            window[i] = window[i + 3] - p * window[i + 1] - window[i];
        }
        divisor *= q - p;
    }
    (window[0] % divisor == 0).then(|| window[0] / divisor)
}

// Bounded fixtures only. Generate reciprocal streams in chronological order,
// independently of the decoder, using x[n+3] = x[n] - q*x[n+2].
fn tape(q: i64, seeds: [i64; 3], reciprocal: bool) -> [i64; 13] {
    let mut x = [0; 13];
    x[..3].copy_from_slice(&seeds);
    for n in 0..10 {
        x[n + 3] = if reciprocal {
            x[n] - q * x[n + 2]
        } else {
            x[n] + q * x[n + 1]
        };
    }
    x
}

pub(super) fn run() {
    for reciprocal in [false, true] {
        let tick = if reciprocal { 8 } else { 4 };
        // Basis streams exercise all 15 independent seed coordinates; last
        // case superposes five nonzero histories with signed initial values.
        for case in 0..=15 {
            let sources = CHARGES.map(|q| {
                let seed = core::array::from_fn(|j| {
                    if case == 15 {
                        q + j as i64 - 1
                    } else {
                        i64::from((q + 2) as usize * 3 + j == case)
                    }
                });
                tape(q, seed, reciprocal)
            });
            let mut sum = core::array::from_fn(|i| sources.iter().map(|x| x[i]).sum());
            if reciprocal {
                sum.reverse();
            }
            let values = CHARGES.map(|q| component(sum, q).unwrap());
            assert_eq!(values, sources.map(|x| x[tick]));
            if case == 15 {
                println!(
                    "five charges, reciprocal={reciprocal}: tick {tick} from ticks 0..12 = {values:?}"
                );
            }
        }
    }
    // A unit impulse at the last word leaves numerator 1 for q=0, divisor 4.
    let mut invalid = [0; 13];
    invalid[12] = 1;
    assert_eq!(component(invalid, 0), None);
    // No decoder can assign this observation to one of the two orientations.
    let alternating = core::array::from_fn(|i| if i % 2 == 0 { 1 } else { -1 });
    for reciprocal in [false, true] {
        assert_eq!(tape(2, [1, -1, 1], reciprocal), alternating);
    }
}

#[test]
fn normalized_leg_keeps_the_join_but_not_always_a_positive_split() {
    use morph::cubic::{CubicStep, Orientation};

    let flat = tape(0, [1; 3], false);
    for q in CHARGES {
        for direction in [Orientation::Forward, Orientation::Reciprocal] {
            let reverse = direction == Orientation::Reciprocal;
            let step = CubicStep::new(q as f64, direction).unwrap();
            let m = step.scale().factor().unwrap();
            let h = m.powi(-3);
            let forward_h = if reverse { h.recip() } else { h };
            assert_eq!(forward_h < 0.25, q == 2);
            for seed in [[1, 0, 0], [0, 1, 0], [0, 0, 1]] {
                let raw = tape(q, seed, reverse);
                let [x, y, z, end] = [0, 1, 2, 3].map(|n| raw[n] as f64 / m.powi(n as i32));
                let other = if reverse { z } else { y };
                let join = h * (x + 3.) + (1. - h) * (other + 3.);
                assert!((join - (end + 3.)).abs() < 1e-12);
                if x != other {
                    let inside = (x.min(other)..=x.max(other)).contains(&end);
                    assert_eq!(inside, m >= 1.);
                }
                let (a, b) = (y - x, z - y);
                let change = if reverse { -h * (a + b) } else { -b - h * a };
                assert!((z + change - end).abs() < 1e-12);
            }
            // Two records with zero differences at unity diverge on re-expression.
            let d = flat[1] as f64 / m - flat[0] as f64;
            assert_eq!(d == 0., q == 0);
        }
    }
}

// The same frozen raw window, expressed at a different positive scale.
#[cfg(test)]
fn reframe([x, a, b]: [f64; 3], r: f64) -> [f64; 3] {
    let first = r * a + (r - 1.) * x;
    [x, first, r * first + r * (r * b - a)]
}

#[test]
fn normalized_leg_switch_uses_the_first_informative_sample() {
    use morph::cubic::{CubicStep, Orientation};

    let legs: [_; 10] = std::array::from_fn(|i| {
        let direction = [Orientation::Forward, Orientation::Reciprocal][i % 2];
        let q = CHARGES[i / 2];
        let scale = CubicStep::new(q as f64, direction).unwrap().scale();
        let reverse = direction == Orientation::Reciprocal;
        (q, reverse, scale.factor().unwrap())
    });
    for (_, _, m) in legs {
        for (q, reverse, n) in legs {
            let j = q as f64;
            let r = m / n;
            let h = n.powi(-3);
            for seed in [[1, 0, 0], [0, 1, 0], [0, 0, 1], [-2, 3, -1]] {
                let raw = tape(q, seed, reverse);
                let [x, y, z] = seed.map(|v| v as f64);
                let a = y / m - x;
                let b = z / (m * m) - y / m;
                let [mut first, mut second] = if m == n {
                    [a, b]
                } else {
                    let (tick, gain, known) = match (m == 1., reverse, q) {
                        (true, false, -1) => (5, 1., 2. * a + b),
                        (true, true, 1) => (4, 1., 2. * a + b),
                        (_, false, _) => (3, 1. + j * m, j * m * a),
                        (_, true, _) => (3, 1. - j * m * m, -j * m * m * (a + b)),
                    };
                    let anchor = (raw[tick] as f64 - known) / gain;
                    let [_, u, v] = reframe([anchor, a, b], r);
                    assert!((anchor - x).abs() < 1e-12);
                    [u, v]
                };
                // Compare every change, including those before the read,
                // to the integer tape in the original tick units.
                let mut unit = 1.;
                for &[l, u] in raw.array_windows() {
                    let direct = u as f64 / n - l as f64;
                    assert!((first * unit - direct).abs() < 1e-9);
                    let next = if reverse {
                        -h * (first + second)
                    } else {
                        -second - h * first
                    };
                    (first, second) = (second, next);
                    unit *= n;
                }
            }
        }
    }
}

#[test]
fn normalized_leg_alarm_can_require_waiting() {
    for (q, reverse, first) in [(-1, false, 5), (1, true, 4)] {
        let high = tape(q, [1; 3], reverse);
        let low = tape(q, [-1; 3], reverse);
        assert_eq!(high[3..first], low[3..first]);
        assert!(high[first] > 0 && low[first] < 0);
    }

    // One read with error at most 0.1, before the sign decision at tick 5.
    use morph::cubic::{CubicStep, Orientation};
    let m = CubicStep::new(-1., Orientation::Forward)
        .unwrap()
        .scale()
        .factor()
        .unwrap();
    let [a, b, c] = [1., m, m * m];
    let x = a - 2. * c;
    let y = b - 2. * x;
    assert!(x.abs() <= 0.1);
    assert!(y > 0.1 && c - 2. * y < 0.);
}

#[test]
fn normalized_leg_one_noisy_read_can_settle_the_alarm_only_in_the_middle() {
    // Unity changes (1, 0), then forward -2. Buy one read with error <= 1.
    let gain = tape(-2, [1; 3], false);
    let due = 7;
    let buy = (3..due).max_by_key(|&i| gain[i].abs()).unwrap();
    assert_eq!(buy, 5);

    // With margin 7, the nearest opposing histories touch at every other offer.
    let on = tape(-2, [-1, 0, 0], false);
    let off = tape(-2, [1, 2, 2], false);
    assert_eq!((on[due], off[due]), (-4, -18));
    for i in 3..due {
        assert_eq!(on[i].abs_diff(off[i]), if i == buy { 6 } else { 2 });
    }

    // Apply one row to different records (a, b, report). Scale by |gain[i]|
    // so that both extremes can be replayed with integer histories.
    let u = tape(-2, [0, 1, 1], false);
    let v = tape(-2, [0, 0, 1], false);
    for i in 3..due {
        let unit = gain[i].abs();
        let wy = gain[i].signum() * gain[due];
        let wa = unit * u[due] - wy * u[i];
        let wb = unit * v[due] - wy * v[i];
        let limit = -11 * unit;
        let radius = wy.abs();
        if i == buy {
            assert_eq!([wa, wb, wy], [2, -5, -7]);
        }

        // Each of these histories lands exactly on the same alarm boundary.
        for seed @ [x, y, z] in [[0, 1, 1], [1, 1, 2], [4, 5, -2]] {
            let at_cut = tape(-2, seed, false);
            assert_eq!(at_cut[due], -11);
            for shift in -2..=2 {
                let report = at_cut[i] + shift;
                let center = wa * (y - x) + wb * (z - y) + wy * report;
                let mut ends = [-1, 1].map(|error| {
                    let start = seed.map(|s| unit * s + gain[i].signum() * (shift + error));
                    let raw = tape(-2, start, false);
                    assert_eq!(raw[i], unit * (report + error));
                    raw[due]
                });
                ends.sort_unstable();
                assert_eq!(ends, [center - radius, center + radius]);
                // Equality turns the alarm on, but cannot certify off.
                let signed = shift * wy.signum();
                assert_eq!(center >= limit + radius, signed >= 1);
                assert_eq!(center < limit - radius, signed < -1);
            }
        }
    }
}

#[test]
fn normalized_leg_one_spatial_contrast_answers_two_deadlines() {
    // Direct histories in thirds, giving tick-5 reports 4 and 6.
    let records = [[1, 0, 4], [0, 1, 6]];
    let [left, right] = [[-1, 2, 2], [5, 5, 8]].map(|seed| tape(-2, seed, false));
    let contrast: [i64; 3] = core::array::from_fn(|i| records[0][i] - records[1][i]);
    for (due, [u, v, gain]) in [(6, [-5, 11, 1]), (7, [2, -5, -7])] {
        let forecast = |[a, b, y]: [i64; 3]| u * a + v * b + gain * y;
        let field = records.map(forecast);
        assert_eq!(field, [left[due], right[due]]);
        let difference = forecast(contrast);
        assert_eq!(difference, field[0] - field[1]);
        let radius = 2 * gain.abs();
        if due == 6 {
            assert!(difference + radius < 0);
        } else {
            assert!(difference - radius > 0);
            // Both alarms are certainly off, so swapping sites is invisible.
            assert!(field.into_iter().all(|score| score + gain.abs() < 0));
        }
    }
}

#[test]
fn normalized_leg_shared_report_cancels_before_the_alarm() {
    // Tick-5 reports 4, 5, 6. Work in thirds; independently choose either
    // error endpoint for each record, but reuse the middle one.
    let mut minima = [i64::MAX; 3];
    let mut maxima = [i64::MIN; 3];
    for mask in 0_i64..8 {
        let [a, b, c] = [0, 1, 2].map(|k| {
            let report = 4 + k;
            let error = 2 * ((mask >> k) & 1) - 1;
            let x = report + error - 5;
            let raw = tape(-2, [x, x + 3, x + 3], false);
            assert_eq!(raw[5], 3 * (report + error));
            raw[7]
        });
        for (i, value) in [a - b, b - c, a - c].into_iter().enumerate() {
            minima[i] = minima[i].min(value);
            maxima[i] = maxima[i].max(value);
        }
    }
    // Adding the separate worst cases would wrongly refuse the comparison.
    assert_eq!([minima[0] + minima[1], maxima[0] + maxima[1]], [-14, 42]);
    assert_eq!([minima[2], maxima[2]], [0, 28]);
}

#[test]
fn normalized_leg_lines_cross_infinity_but_need_the_anchor_to_switch() {
    let h = morph::ring::Plastic::RHO.powi(-3);
    let size = |[a, b]: [f64; 2]| (b + a / 2.).powi(2) + (h - 0.25) * a * a;
    let separation = |u: [f64; 2], v: [f64; 2]| {
        (h - 0.25) * (u[0] * v[1] - u[1] * v[0]).powi(2) / (size(u) * size(v))
    };
    let step = |[a, b]: [f64; 2]| [b, -b - h * a];
    let ordinary = |[w, a, b]: [f64; 3]| (w != 0.).then(|| [a / w, b / w]);
    assert_eq!(ordinary([-2., 0., 0.]), Some([0., 0.]));
    assert_eq!(ordinary([0., 0., 1.]), None);
    let signed = ordinary([-2., -2., 2.]).unwrap();
    assert_eq!(step(signed), [-1., 1. - h]);
    let (u, v) = ([1., 0.], [1., -1.]);
    let angle = separation(u, v);
    assert_eq!(step(u), [0., -h]);
    assert!((separation(step([-2., 0.]), step([3., -3.])) - angle).abs() < 1e-12);
    assert!((separation(step(step(u)), step(step(v))) - angle).abs() < 1e-12);
    assert_eq!(size([0., 0.]), 0.);

    let line = |[_, a, b]: [f64; 3]| [a, b];
    let first = [0., 0., 1.];
    let second = [1., 0., 1.];
    let r = morph::ring::Plastic::RHO.recip();
    let lift = |w| line(reframe(w, r));
    assert_eq!(separation(line(first), line(second)), 0.);
    assert!(separation(lift(first), lift(second)) > 0.);
    // When the contrast vanishes the line is fixed unless both changes vanish.
    assert_eq!(lift([0.; 3]), [0.; 2]);
    for pair in [lift([1., 0., 0.]), lift([0., r, 1.])] {
        assert_ne!(pair[0], 0.);
        assert_eq!(pair[1], r * pair[0]);
    }
    for w in [first, second, [-2., 1., -1.]] {
        let via = reframe(reframe(w, r), 2.);
        let direct = reframe(w, 2. * r);
        let back = reframe(via, (2. * r).recip());
        for i in 0..3 {
            assert!((via[i] - direct[i]).abs() < 1e-12);
            assert!((back[i] - w[i]).abs() < 1e-12);
        }
    }
}

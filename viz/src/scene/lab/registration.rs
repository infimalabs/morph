//! Two plastic frames report one signed coordinate each. The experiment
//! checks that the chosen mark spans space; only reports enter the solve.
//! See `docs/math/recurrences/rulers.md`, “What can one outside mark tell
//! two moving observers?”

use morph::ring::Plastic;

type Vector = [f64; 3];
type Basis = [Vector; 3];

/// A mark along this direction never probes the turning plane.
pub const GROWTH: Vector = [1., Plastic::RHO, Plastic::RHO * Plastic::RHO];

/// Starting position of the shared mark in world coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Beacon {
    /// The mark stays put while the frames move.
    Fixed(Vector),
    /// The same tick moves the frames and the mark together.
    Carried(Vector),
}

/// What the two report streams establish about the challenge arrow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Estimate {
    /// Two compatible maps, applied to this arrow. They can agree at zero.
    Rivals([Vector; 2]),
    /// The two sets of three reports determine a common change of frame.
    Located(Vector),
    /// A moving mark gives constant reports, not three independent readings.
    Carried,
    /// The fixed mark fails to resolve a whole frame at this precision.
    Unresolved,
}

/// One capture, including the prefix that led to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Registration {
    /// Both current bases, indexed by station, column, then coordinate.
    pub frames: [Basis; 2],
    /// Current world position of the beacon.
    pub mark: Vector,
    /// One pair per capture, with future readings absent rather than zero.
    pub reports: [Option<[f64; 2]>; 3],
    /// Destination inferred without access to the hidden bases.
    pub estimate: Estimate,
    /// Reusable calibration, available only for a located destination.
    pub transfer: Option<Transfer>,
    /// Destination using the same basis coefficients in the second frame.
    pub actual: Vector,
}

fn tick([x, y, z]: Vector) -> Vector {
    [y, z, x + y]
}

pub(crate) fn basis(s: Vector) -> Basis {
    let t = tick(s);
    [s, t, tick(t)]
}

pub(crate) fn dot(a: Vector, b: Vector) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn cross([a, b, c]: Vector, [x, y, z]: Vector) -> Vector {
    [b * z - c * y, c * x - a * z, a * y - b * x]
}

pub(crate) fn apply([a, b, c]: Basis, [x, y, z]: Vector) -> Vector {
    std::array::from_fn(|i| x * a[i] + y * b[i] + z * c[i])
}

fn norm_squared(m: Basis) -> f64 {
    m.into_iter().map(|v| dot(v, v)).sum()
}

// Compare volume to a cube of the same scale, not an absolute cutoff:
// changing the beacon's units cannot add information.
fn resolved(m: Basis, det: f64) -> bool {
    det * det > f64::EPSILON * norm_squared(m).powi(3)
}

// Keep both sixth powers in `resolved` in range, even if the two
// stations use very different units. Keep the scale to recover the gain.
fn normalized(m: Basis) -> Option<(Basis, f64)> {
    let scale = m.iter().flatten().fold(0_f64, |s, x| s.max(x.abs()));
    (scale > 0.).then(|| (m.map(|v| v.map(|x| x / scale)), scale))
}

// Rows of the inverse.
fn dual(m @ [a, b, c]: Basis) -> Option<Basis> {
    let rows = [cross(b, c), cross(c, a), cross(a, b)];
    let det = dot(a, rows[0]);
    resolved(m, det).then(|| rows.map(|row| row.map(|x| x / det)))
}

// A completion P assumes a possible station P⁻¹a with an invertible
// basis. If [a,Ta,T²a] is singular, no invertible P can give one.
fn spans_space(mark: Vector) -> bool {
    let scale = mark.into_iter().fold(0_f64, |m, x| m.max(x.abs()));
    if scale == 0. {
        return false;
    }
    let m @ [a, b, c] = basis(mark.map(|x| x / scale));
    resolved(m, dot(a, cross(b, c)))
}

// For reports i,j,k the mark's coordinates were (j,j+k,i). The operator
// jI + bT + iT², b=j+k, takes the station seed to the mark. Its first
// column is (j,i,b); T takes e1 to e3 to e2, and commutes with the operator.
fn operator(i: f64, j: f64, b: f64) -> Basis {
    let first = [j, i, b];
    let third = tick(first);
    [first, tick(third), third]
}

// The unseen k leaves b free. Pick two well-conditioned completions, not
// two guesses at a hidden station. Each invertible P is realized by the
// seed P⁻¹a for the same cyclic beacon a. The two b values differ by a
// nonzero multiple of T in the operator, so the maps are distinct.
fn completions(i: f64, j: f64) -> [Basis; 2] {
    let mut choices = [0., 1., -1.].map(|b| {
        let m = operator(i, j, b);
        (dual(m).map_or(f64::INFINITY, norm_squared), m)
    });
    choices.sort_by(|a, b| a.0.total_cmp(&b.0));
    [choices[0].1, choices[1].1]
}

/// The linear change of channels inferred from three paired reports.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transfer {
    forward: Basis,
    reciprocal: Basis,
}

impl Transfer {
    /// Calibrate a fixed linear mix from three independent paired samples.
    /// Each `received[i]` corresponds to `sent[i]`. No plastic clock required.
    /// Reject a numerically deficient span or mix, or a nonfinite map in
    /// either direction. Test on a *fourth* pair before trusting the model.
    /// This is not a fit for noisy samples or offsets.
    ///
    /// ```
    /// use morph_viz::scene::registration::Transfer;
    /// let sent = [[1., 1., 0.], [0., 1., 0.], [1., 0., 1.]];
    /// let received = [[2., 0., 1.], [1., 0., 1.], [1., 1., 0.]];
    /// let map = Transfer::from_pairs(sent, received).unwrap();
    /// assert_eq!(map.sample([-1., 3., 2.]), [2., 2., 3.]); // held out
    /// assert_eq!(map.weights([1., 0., 0.]), [1., 0., -1.]);
    /// assert!(Transfer::from_pairs([sent[0]; 3], received).is_none());
    /// assert!(Transfer::from_pairs(sent, [received[0]; 3]).is_none());
    /// ```
    pub fn from_pairs(sent: Basis, received: Basis) -> Option<Self> {
        let (sent, input) = normalized(sent)?;
        let (received, output) = normalized(received)?;
        let rows = dual(sent)?;
        let forward = std::array::from_fn(|i| apply(received, rows.map(|row| row[i])));
        let reciprocal = dual(forward)?;
        let gain = output / input;
        let forward = forward.map(|v| v.map(|x| x * gain));
        let reciprocal = reciprocal.map(|v| v.map(|x| x / gain));
        forward
            .iter()
            .chain(&reciprocal)
            .flatten()
            .all(|x| x.is_finite())
            .then_some(Self {
                forward,
                reciprocal,
            })
    }

    /// Each row contains the last coordinate reported by S and R at one
    /// tick, oldest first. Both stations must use the known plastic step
    /// and observe the **same fixed mark**. Reports alone cannot certify
    /// that promise. Reject singular or poorly resolved calibrations.
    ///
    /// ```
    /// use morph_viz::scene::registration::Transfer;
    /// let map = Transfer::from_reports([[0., 0.], [1., 1.], [0., -1.]]).unwrap();
    /// let rule = map.weights([0., 0., 1.]);
    /// assert_eq!(rule, [-1., 0., 1.]);
    /// for sample in [[1., 0., 0.], [0., 1., 0.5], [-2., 3., 1.]] {
    ///     let received = map.sample(sample);
    ///     let score: f64 = rule.iter().zip(received).map(|(w, x)| w * x).sum();
    ///     assert_eq!(score >= 0.5, sample[2] >= 0.5);
    /// }
    /// assert!(Transfer::from_reports([[0.; 2]; 3]).is_none());
    /// ```
    pub fn from_reports(reports: [[f64; 2]; 3]) -> Option<Self> {
        let scale = reports.iter().flatten().fold(0_f64, |m, x| m.max(x.abs()));
        if scale == 0. {
            return None;
        }
        let [source, target] = [0, 1].map(|station| {
            let [i, j, k] = reports.map(|pair| pair[station] / scale);
            operator(i, j, j + k)
        });
        // P_R A = P_S. Both operators are polynomials in T, so they
        // commute and A maps each column of P_R to its mate in P_S.
        Self::from_pairs(target, source)
    }

    /// Express a sample from S in the receiving channels at R.
    pub fn sample(&self, sample: Vector) -> Vector {
        apply(self.forward, sample)
    }

    /// Carry a linear score. If y = Ax, then (A⁻ᵀw)·y = w·x.
    /// Keep any bias, threshold or scalar postprocessing unchanged.
    ///
    /// Suppose R loses the middle channel **after** calibration. For
    /// unrestricted samples, a nonzero weight there rules out deciding
    /// this alarm from the other two. Both endpoints work; halfway fails.
    /// The zeros at the endpoints are exact for this mark and these mixes;
    /// don't infer a zero from a rounded display or a noisy fit.
    ///
    /// ```
    /// use morph_viz::scene::registration::{Beacon, observe};
    ///
    /// fn alarm([a, b, c]: [f64; 3], [x, z]: [f64; 2]) -> Option<bool> {
    ///     (b == 0.).then(|| a * x + c * z >= 0.5)
    /// }
    ///
    /// let mark = Beacon::Fixed([2., 2., 3.]);
    /// for percent in 0..=100 {
    ///     let m = f64::from(percent) / 100.;
    ///     let map = observe(mark, [1., 0., 0.], 3, m).transfer.unwrap();
    ///     let rule @ [a, b, c] = map.weights([0., 0., 1.]);
    ///     // Held-out samples through I + mT, independent of the fitted map.
    ///     for [x, y, z] in [[-1., 2., 0.], [1., -2., 1.]] {
    ///         let rx = x + m * y;
    ///         let ry = y + m * z;
    ///         let rz = z + m * (x + y);
    ///         assert!((a * rx + b * ry + c * rz - z).abs() < 1e-10);
    ///         let expected = matches!(percent, 0 | 100).then_some(z >= 0.5);
    ///         assert_eq!(alarm(rule, [rx, rz]), expected);
    ///         // If we can combine channels before the erasure, two suffice.
    ///         let combined = rx + (1. - m) * ry;
    ///         assert_eq!(a * combined + c * rz >= 0.5, z >= 0.5);
    ///         if percent == 50 {
    ///             assert_eq!([rx, rz], [0., 0.5]); // same pair, opposite alarms
    ///         }
    ///     }
    /// }
    /// ```
    pub fn weights(&self, weights: Vector) -> Vector {
        apply(self.reciprocal, weights)
    }
}

fn infer(reports: [[f64; 2]; 3], reads: usize, challenge: Vector) -> (Estimate, Option<Transfer>) {
    if reads == 3 {
        return match Transfer::from_reports(reports) {
            Some(map) => (Estimate::Located(map.sample(challenge)), Some(map)),
            None => (Estimate::Unresolved, None),
        };
    }
    let reports = &reports[..reads];
    let scale = reports.iter().flatten().fold(0_f64, |m, x| m.max(x.abs()));
    let normalize = |row: [f64; 2]| row.map(|x| if scale == 0. { 0. } else { x / scale });
    let [i, u] = normalize(reports[0]);
    // With only one report, zero is a possible second report, not a receipt.
    let [j, v] = reports.get(1).copied().map_or([0.; 2], normalize);
    let [target, _] = completions(u, v);
    let rows = dual(target).unwrap();
    let pair = completions(i, j).map(|source| {
        let image = apply(source, challenge);
        rows.map(|row| dot(row, image))
    });
    (Estimate::Rivals(pair), None)
}

// Independent check against the simulated stations, not the inferred transfer.
pub(crate) fn direct(frames: &[Basis; 2], challenge: Vector) -> Vector {
    let coordinates = dual(frames[0]).unwrap().map(|row| dot(row, challenge));
    apply(frames[1], coordinates)
}

/// Take `reads` synchronized reports (1 through 3). The receiver starts
/// at s + mix Ts, s = (1,1,1). Only the simulator knows `mix` (0 to 1).
/// The challenge is a world vector; it does not affect the observations.
pub fn observe(beacon: Beacon, challenge: Vector, reads: usize, mix: f64) -> Registration {
    assert!((1..=3).contains(&reads));
    assert!((0.0..=1.0).contains(&mix));
    let mut seeds = [[1., 1., 1.], [1. + mix, 1. + mix, 1. + 2. * mix]];
    let (Beacon::Fixed(mut mark) | Beacon::Carried(mut mark)) = beacon;
    let carried = matches!(beacon, Beacon::Carried(_));
    let mut pairs = [[0.; 2]; 3];
    for (index, pair) in pairs[..reads].iter_mut().enumerate() {
        if index != 0 {
            seeds = seeds.map(tick);
            if carried {
                mark = tick(mark);
            }
        }
        *pair = seeds.map(|s| dot(dual(basis(s)).unwrap()[2], mark));
    }
    let frames = seeds.map(basis);
    let (estimate, transfer) = if carried {
        (Estimate::Carried, None)
    } else if !spans_space(mark) {
        (Estimate::Unresolved, None)
    } else {
        infer(pairs, reads, challenge)
    };
    Registration {
        frames,
        mark,
        reports: std::array::from_fn(|i| pairs[..reads].get(i).copied()),
        estimate,
        transfer,
        actual: direct(&frames, challenge),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use morph::experimental::frame::FrameStep;

    fn close(a: Vector, b: Vector) {
        for (x, y) in a.into_iter().zip(b) {
            assert!((x - y).abs() < 1e-10, "{a:?} != {b:?}");
        }
    }

    #[test]
    fn the_third_read_rules_out_identity() {
        let beacon = Beacon::Fixed([2., 2., 3.]);
        for arrow in [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]] {
            let two = observe(beacon, arrow, 2, 1.);
            assert_eq!(two.reports, [Some([0., 0.]), Some([1., 1.]), None]);
            let three = observe(beacon, arrow, 3, 1.);
            assert_eq!(three.reports[2], Some([0., -1.]));
            assert_eq!(two.estimate, Estimate::Rivals([arrow, three.actual]));
            assert_eq!(three.estimate, Estimate::Located(three.actual));
        }
    }

    #[test]
    fn port_the_filter_not_just_the_sample() {
        let beacon = Beacon::Fixed([2., 2., 3.]);
        for reads in 1..=2 {
            assert!(observe(beacon, [1., 0., 0.], reads, 1.).transfer.is_none());
        }
        let map = observe(beacon, [0.; 3], 3, 1.).transfer.unwrap();
        let z = [0., 0., 1.];
        let image = map.sample([1., 0., 0.]);
        assert!(dot(z, image) >= 0.5);
        assert!(dot(map.weights(z), image) < 0.5);
        assert_eq!(dot(map.weights(z), map.sample([2., -1., 0.5])), 0.5);

        // A different calibration: S reports I, R reports T. A = T⁻¹.
        let reverse = Transfer::from_reports([[0., 0.], [1., 0.], [-1., 1.]]).unwrap();
        for input in [[1., 2., 3.], [-2., 0., 1.], [4., 1., -5.]] {
            let received = reverse.sample(input);
            assert_eq!(tick(received), input);
            for rule in [z, [2., -3., 0.25]] {
                assert_eq!(dot(reverse.weights(rule), received), dot(rule, input));
            }
        }
    }

    #[test]
    fn two_channel_alarm_returns_at_tick_three_without_settling_tick_two() {
        let step = |v| FrameStep::Plastic.vector(v).unwrap();
        let mark = Beacon::Fixed([2., 2., 3.]);
        let rivals = [[-1, 1, 0], [1, -1, 0]];
        for percent in 0..=100 {
            let m = f64::from(percent) / 100.;
            let map = observe(mark, [0.; 3], 3, m).transfer.unwrap();
            let receive = |v: [i64; 3]| map.sample(v.map(|x| x as f64));
            let saved = |v| {
                let [x, y, z] = receive(v);
                [x + (1. - m) * y, z]
            };
            for v in rivals {
                let [u, z] = saved(v);
                close([u, z, 0.], [0.; 3]);
            }
            for v in [[1, 0, 0], [0, 1, 0], [-2, 3, 4], rivals[0], rivals[1]] {
                let [u, z] = saved(v);
                let now = (z - m * u) / (1. - m * m * (1. - m));
                let next = u - m * (1. - m) * now;
                let one = step(v);
                let two = step(one);
                close(
                    [now, next, now + next],
                    [v[2], one[2], step(two)[2]].map(|x| x as f64),
                );

                // One new scalar, not a replay of the calibration mark.
                let fresh = receive(one)[0];
                let third = fresh + (1. - m) * now;
                close(
                    [fresh, third, third + next],
                    [receive(v)[1], two[2] as f64, step(step(two))[2] as f64],
                );
            }
        }
        let mut states = rivals;
        for n in 0..=12 {
            let alarms = states.map(|v| v[2] > 0);
            assert_eq!(alarms, [n == 2 || n >= 4, false]);
            states = states.map(step);
        }
    }

    // Evolve the growth projection and the two quadratures independently.
    fn score(v: Vector, t: f64) -> f64 {
        let p = Plastic::RHO;
        let r = p.sqrt().recip();
        let theta = (-p / (2. * r)).acos();
        let [z0, z1, z2] = basis(v).map(|x| x[2]);
        let growth = (z2 + p * z1 + z0 / p) / (3. * p * p - 1.);
        let a = z0 - growth;
        let b = ((z1 - p * growth) / r - a * theta.cos()) / theta.sin();
        let (sin, cos) = (t * theta).sin_cos();
        growth * p.powf(t) + r.powf(t) * (a * cos + b * sin)
    }

    #[test]
    fn two_channel_alarm_returns_on_both_sides_of_the_present() {
        let p = Plastic::RHO;
        let r = p.sqrt().recip();
        let theta = (-p / (2. * r)).acos();
        let lost = [-1., 1., 0.];
        assert!(score(lost, 0.5) < -0.5);
        assert!(score(lost.map(|x| -x), 0.5) > 0.5);
        // One extra winding reverses just the spiral at the half tick.
        let pole = p.sqrt() / (3. * p * p - 1.);
        assert!(2. * pole - score(lost, 0.5) > 0.5);
        // Even a unit transfer cannot correct a 0.01 error at this delay.
        assert!(score(lost, 3.01).abs() < 0.01);
        let crossing = |mut negative: f64, mut positive: f64| {
            assert!(score(lost, negative) < 0. && score(lost, positive) > 0.);
            for _ in 0..48 {
                let mid = (negative + positive) / 2.;
                if score(lost, mid) < 0. {
                    negative = mid;
                } else {
                    positive = mid;
                }
            }
            positive
        };
        let rows = basis([1., 0., 0.]);
        let check = |t: f64, pair_only: bool| {
            let (sin, cos) = (t * theta).sin_cos();
            let b = r.powf(t - 1.) * sin / theta.sin();
            let a = r.powf(t) * cos + p * b / 2.;
            let c = (p.powf(t) - a - p * b) / (3. * p * p - 1.);
            for start in [-0.5, 0., 1.25] {
                let direct = rows.map(|v| score(v, start + t));
                let forecast = rows.map(|v| {
                    let now = score(v, start);
                    let next = score(v, start + 1.);
                    let pair = a * now + b * next;
                    if pair_only {
                        assert!(c.abs() < 1e-12);
                        return pair;
                    }
                    pair + c * (score(v, start + 2.) + p * next + now / p)
                });
                close(direct, forecast);
            }
            // Endpoint order matters: a negative coefficient reverses it.
            let signed_width = score([0., 1., 0.], t) - score([1., 0., 0.], t);
            assert!((signed_width - c).abs() < 1e-10);
        };
        let extra = crossing(3.01, 4.);
        println!("extra principal-power crossing near {extra:.10}");
        for t in [0., 1., 3., extra, -4.] {
            check(t, true);
        }
        for t in [0.5, 2., 5.25, -3.] {
            check(t, false);
        }
        let period = std::f64::consts::TAU / theta;
        for turn in [1, 2, 5] {
            let centre = -f64::from(turn) * period;
            for side in [-0.5, 0.5] {
                let t = crossing(centre, centre + side * period);
                check(t, true);
                assert!(score(lost, t + period).abs() > 1e-6);
            }
        }
    }

    #[test]
    fn two_channel_alarm_keeps_one_label_across_overlapping_readings() {
        // Quarter units. Each cap is a closed upper bound at one past tick.
        let possible = |cap_x, cap_y| {
            let mut alarms = [false; 2];
            for w in 0..=4 {
                let mut past = [4 - w, w, 0];
                let [y, x, earlier, known] = [(); 4].map(|_| {
                    past = FrameStep::Plastic.undo_vector(past).unwrap();
                    past[2]
                });
                assert_eq!([y, x, earlier, known], [w, 4 - w, w - 4, 4]);
                if x <= cap_x && y <= cap_y {
                    alarms[usize::from(y >= 2)] = true;
                }
            }
            alarms
        };
        assert_eq!(possible(4, 2), [true, true]);
        assert_eq!(possible(2, 2), [false, true]);
        assert_eq!(possible(4, 1), [true, false]);
        assert_eq!(possible(1, 1), [false, false]);
    }

    #[test]
    fn two_channel_alarm_sum_and_difference_walk_the_same_clock() {
        let at = |s: f64| [s - 2., s - 1., s].map(|t| score([1., 0., 0.], t));
        for t in [-2.5, 0., 1.25] {
            let here = at(t);
            let (past, future) = (at(t - 5.), at(t + 2.));
            close(here, std::array::from_fn(|i| (past[i] + future[i]) / 2.));
            for path in 0..128_u32 {
                let mut v = here;
                for j in 0..7 {
                    let next = tick(v);
                    let sign = if path & (1 << j) == 0 { 1. } else { -1. };
                    v = std::array::from_fn(|i| next[i] + sign * v[i]);
                }
                close(v, at(t + 21. - 7. * f64::from(path.count_ones())));
            }
        }
    }

    #[test]
    fn two_channel_alarm_can_choose_any_pair_but_not_read_all_three() {
        for (omitted, mut state) in [[1., -1., 1.], [1., 0., 0.], [-1., 1., 0.]]
            .into_iter()
            .enumerate()
        {
            for t in 0..3 {
                let z = state[2];
                assert_eq!(z, if t == omitted { 1. } else { 0. });
                state = tick(state);
            }
        }
    }

    #[test]
    fn two_channel_alarm_rejoins_normalized_samples_without_an_origin() {
        let p = Plastic::RHO;
        for t in [-2.5, 0., 1.25] {
            let position = |s: f64| {
                let gain = p.powf(-s);
                [s - 2., s - 1., s].map(|u| 3. + gain * score([1., 0., 0.], u))
            };
            let join = |s: f64, a: i32, b: i32| -> Vector {
                let (x, y) = (position(s - f64::from(a)), position(s - f64::from(b)));
                std::array::from_fn(|i| x[i] / p.powi(a) + y[i] / p.powi(b))
            };
            let left = join(t - 2., 1, 5);
            let right = join(t - 3., 2, 3);
            close(join(t, 1, 5), position(t));
            let short = std::array::from_fn(|i| left[i] / p.powi(2) + right[i] / p.powi(3));
            close(short, position(t));
        }
    }

    #[test]
    fn two_channel_alarm_can_shift_changes_but_needs_a_position_to_restart() {
        let p = Plastic::RHO;
        let h = p.powi(-3);
        let position = |t| score([1., 0., 0.], t) * p.powf(-t);
        let size = |a: f64, b: f64| (b + a / 2.).powi(2) + (h - 0.25) * a * a;
        let k = (h - 0.25).sqrt();
        let phase = |a, b| (b + a / 2., k * a);
        for t in [-3.5, 0., 1.25] {
            let [u, v, w, end] = [t, t + 1., t + 2., t + 3.].map(position);
            let (a, b, c) = (v - u, w - v, end - w);
            assert!((size(b, c) - h * size(a, b)).abs() < 1e-10);
            let (x, y) = phase(a, b);
            let (next_x, next_y) = phase(b, c);
            assert!((next_x + x / 2. + k * y).abs() < 1e-10);
            assert!((next_y + y / 2. - k * x).abs() < 1e-10);
            for origin in [0., 5.] {
                let forward = w + origin - b - h * a;
                let backward = v + origin + (b + c) / h;
                assert!((forward - (end + origin)).abs() < 1e-10);
                assert!((backward - (u + origin)).abs() < 1e-10);
            }
        }
        // Normalized positions 0, 1, 2 give two changes of the same sign.
        let z2 = 2. * p * p;
        let seed = [p - z2, z2, 0.];
        let first = [0., 1., 2.].map(|s| score(seed, s) * p.powf(-s));
        close(first, [0., 1., 2.]);
    }

    #[test]
    fn two_channel_alarm_late_read_loses_a_bounded_move() {
        // Step the sample itself, independently of the scalar forecast.
        let play = |mut v: [i64; 3], [a, b, c, d]: [i64; 4]| {
            [a, b, c, d, 0].map(|amount| {
                assert!(amount.abs() <= 1);
                v[0] -= amount;
                v[1] += amount;
                v = FrameStep::Plastic.vector(v).unwrap();
                v[2]
            })
        };
        for sign in [-1, 1] {
            let v = [-sign, sign, 0];
            // Y at the start and X one tick later equal the unmixed
            // coordinates here: the next component in each mix is zero.
            let fresh = FrameStep::Plastic.vector(v).unwrap()[0];
            for last in -1..=1 {
                assert_eq!(
                    play(v, [0, 1, -fresh, last]),
                    [0, sign, 1, 0, sign + 1 + last]
                );
            }
            assert_eq!(play(v, [-v[1], 1, 0, -1]), [0, 0, 1, 0, 0]);
        }
    }

    #[test]
    fn two_channel_alarm_can_spend_less_than_resetting_first() {
        // The state is a window of three successive scores. Carry the
        // transfer direction by the same half tick as the sample.
        let half = |v| [-1.5, -0.5, 0.5].map(|t| score(v, t));
        let direction = half([-1., 1., 0.]);
        for (sign, moves, effort) in [
            (1., [-1., 1., 0., -1.], 3.),
            (-1., [1., 1., 0., -1.], 3.),
            (-1., [0., 1., 1., 0.], 2.),
            (-1., [1. / 3., 1., 2. / 3., -1. / 3.], 5. / 3.),
        ] {
            // Same total transfer, either spread evenly or all in the last half.
            for (share, cost) in [(0.5, effort), (0., 2. * effort)] {
                let mut v = [-sign, sign, 0.];
                let mut energy = 0.;
                let scores = moves.map(|d: f64| {
                    assert!(d.abs() <= 1.);
                    let first = share * d;
                    let last = d - first;
                    energy += 2. * (first * first + last * last);
                    let [x, y, z] = v;
                    let mid = half([x - first, y + first, z]);
                    v = half(std::array::from_fn(|i| mid[i] + last * direction[i]));
                    close(v, tick([x - d, y + d, z]));
                    (mid[2], v[2])
                });
                v = tick(v);
                // Waiting to transfer crosses the half-tick alarm from -h.
                if sign < 0. && moves[0] > 0. {
                    assert_eq!(scores[0].0 >= 0.5, share == 0.);
                }
                close([scores[2].1, scores[3].1, v[2]], [1., 0., 0.]);
                close(v, [1., 0., 0.]);
                assert!((energy - cost).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn calibration_units_cancel_but_receiver_gain_survives() {
        let x = [-2., 3., 4.];
        let w = [1., -2., 0.25];
        // Three plastic ticks are I + T, also on this held-out sample.
        let y: Vector = std::array::from_fn(|i| x[i] + tick(x)[i]);
        for unit in [2_f64.powi(-200), 1., 2_f64.powi(200)] {
            let sent = basis([unit; 3]);
            let identity = Transfer::from_pairs(sent, sent).unwrap();
            close(identity.sample(x), x);
            close(identity.weights(w), w);

            let received = sent.map(|v| tick(tick(tick(v))));
            assert!(Transfer::from_pairs([sent[0]; 3], received).is_none());
            assert!(Transfer::from_pairs(sent, [received[0]; 3]).is_none());
            for gain in [1., unit] {
                let samples = received.map(|v| v.map(|z| z * gain));
                let map = Transfer::from_pairs(sent, samples).unwrap();
                close(map.sample(x).map(|z| z / gain), y);
                let score = dot(map.weights(w), y.map(|z| z * gain));
                assert!((score - dot(w, x)).abs() < 1e-10);
            }
        }
        let tiny = basis([f64::from_bits(1), 0., 0.]);
        let normal = basis([1., 0., 0.]);
        assert!(Transfer::from_pairs(normal, tiny).is_none());
        assert!(Transfer::from_pairs(tiny, normal).is_none());
    }

    #[test]
    fn the_beacon_cancels_but_the_challenge_does_not() {
        for mark in [
            [1., 0., 0.],
            [3., 0., 2.],
            [-0.8, 1.1, 0.2],
            [0., 0., 1e-50],
        ] {
            for arrow in [[0, 0, 0], [2, -3, 4], [-1, 5, 2]] {
                let expected = (0..3)
                    .fold(arrow, |v, _| FrameStep::Plastic.vector(v).unwrap())
                    .map(|x| x as f64);
                let capture = observe(Beacon::Fixed(mark), arrow.map(|x| x as f64), 3, 1.);
                let Estimate::Located(destination) = capture.estimate else {
                    panic!("{capture:?}");
                };
                close(destination, expected);
                close(capture.actual, expected);
            }
        }
    }

    #[test]
    fn rival_stations_reproduce_the_prefix_at_a_common_mark() {
        let mark = [2., 2., 3.];
        for [i, j] in [[0., 0.], [1., 0.], [-0.5, 1.], [1., -0.25]] {
            let [first, second] = completions(i, j);
            assert_ne!(first, second);
            for operator in [first, second] {
                let seed = dual(operator).unwrap().map(|row| dot(row, mark));
                let report = |s| dot(dual(basis(s)).unwrap()[2], mark);
                close([report(seed), report(tick(seed)), 0.], [i, j, 0.]);
            }
        }
    }

    #[test]
    fn new_reports_retune_the_rule_without_using_the_simulator_mix() {
        for mix in [0., 0.125, 0.5, 0.9, 1.] {
            let fixed = observe(Beacon::Fixed([2., 2., 3.]), [1., 2., 3.], 3, mix);
            let map = fixed.transfer.unwrap();
            close(map.sample([1., 2., 3.]), fixed.actual);
            let x = [-2., 3., 4.];
            let y = std::array::from_fn(|i| x[i] + mix * tick(x)[i]);
            close(map.sample(x), y);
            let w = [1., -2., 0.25];
            assert!((dot(w, x) - dot(map.weights(w), y)).abs() < 1e-10);
        }
    }

    #[test]
    fn a_blind_or_attached_mark_cannot_register_the_frames() {
        let arrow = [1., 2., 3.];
        let mut near = GROWTH;
        near[1] += 1e-12;
        for mark in [[0.; 3], GROWTH, near, [Plastic::RHO, 0., -1.]] {
            for reads in 1..=3 {
                let capture = observe(Beacon::Fixed(mark), arrow, reads, 1.);
                assert_eq!(capture.estimate, Estimate::Unresolved);
                assert!(capture.transfer.is_none());
            }
        }
        let mut mark = [1., 0., 0.];
        let attached = Beacon::Carried(mark);
        let mut frames = observe(attached, arrow, 1, 1.).frames;
        for count in 1..=3 {
            let capture = observe(attached, arrow, count, 1.);
            assert_eq!(capture.estimate, Estimate::Carried);
            assert!(capture.transfer.is_none());
            assert_eq!(capture.frames, frames);
            assert_eq!(capture.mark, mark);
            assert_eq!(capture.reports[count - 1], capture.reports[0]);
            frames = frames.map(|columns| columns.map(tick));
            mark = tick(mark);
        }
    }
}

use super::exact::{Arithmetic, Q, int};
use morph::cubic::{CubicStep, Orientation};
use morph::experimental::pump::tick_at;

// The same scalar Newton maps as tick_at, here on small exact fixtures.
fn newton(x: Q, q: Q, family: Orientation) -> Result<Q, Arithmetic> {
    let sq = x.try_mul(x)?;
    let cube = sq.try_mul(x)?;
    let slope = int(3).try_mul(sq)?;
    let (f, df) = match family {
        Orientation::Forward => (cube.try_sub(q.try_mul(x)?)?, slope.try_sub(q)?),
        Orientation::Reciprocal => (
            cube.try_add(q.try_mul(sq)?)?,
            slope.try_add(int(2).try_mul(q)?.try_mul(x)?)?,
        ),
    };
    x.try_sub(f.try_sub(int(1))?.try_div(df)?)
}

// A phase stores two successive samples d ticks apart. Swapping their roles
// before and after the same kick gives the inverse, not a future observation.
fn advance(
    pair: &mut [Q; 2],
    q: i128,
    family: Orientation,
    inverse: bool,
) -> Result<Q, Arithmetic> {
    let [other, x] = if inverse { [pair[1], pair[0]] } else { *pair };
    let y = newton(x, int(q), family)?.try_add(x.try_sub(other)?)?;
    *pair = if inverse { [y, x] } else { [x, y] };
    Ok(y)
}

#[test]
fn signed_delay_distinguishes_phase_reversal_and_finite_stretch() {
    use Orientation::{Forward, Reciprocal};
    for family in [Forward, Reciprocal] {
        for q in [-3, -2, 2, 3] {
            let command = CubicStep::new(q as f64, family);
            for x in [int(-1), int(0), Q::new(1, 2), int(1)] {
                let kick = newton(x, int(q), family).map(Q::f64);
                if let Some(command) = command {
                    assert_eq!(kick, tick_at(x.f64(), command).ok_or(Arithmetic::Pole));
                } else if family == Forward {
                    assert_eq!(kick, super::tick(x.f64(), q as f64).ok_or(Arithmetic::Pole));
                } else if x == int(0) || int(3) * x == int(-2 * q) {
                    assert_eq!(kick, Err(Arithmetic::Pole));
                } else {
                    assert!(kick.is_ok());
                }
                let mut pair = [int(-3), x];
                let original = pair;
                match advance(&mut pair, q, family, false) {
                    Ok(_) => assert_eq!(advance(&mut pair, q, family, true), Ok(int(-3))),
                    Err(error) => assert_eq!(error, Arithmetic::Pole),
                }
                assert_eq!(pair, original); // including pole refusal without a write
            }
        }
    }
    fn replay<const D: usize>(commands: [i128; 4]) -> Q {
        let start = [[int(-3), int(0)]; D];
        let mut state = start;
        let mut m = [int(1), int(0), int(0), int(1)];
        for (t, q) in commands.into_iter().enumerate() {
            let y = advance(&mut state[t % D], q, Forward, false).unwrap();
            m = morph::experimental::pump::carrier_append(m, y, |y, v, old| y * v - old);
        }
        for (t, q) in commands.into_iter().enumerate().rev() {
            advance(&mut state[t % D], q, Forward, true).unwrap();
        }
        assert_eq!(state, start);
        let [a, b, c, d] = m;
        assert_eq!(a * d - b * c, int(1));
        a + d
    }
    for cmds in [[3, -3, 3, -3], [3; 4], [-3; 4]] {
        let traces = [replay::<2>(cmds), replay::<3>(cmds)];
        assert!(traces[0] > traces[1] && traces[1] > int(2));
        let native = cmds
            .into_iter()
            .try_fold(int(0), |x, q| newton(x, int(q), Forward))
            .unwrap();
        println!(
            "{cmds:?}, four ticks: d=2/3 carrier traces {:?}, native undelayed endpoint {:.8}",
            traces.map(Q::f64),
            native.f64()
        );
    }
}

#[test]
fn signed_delay_refuses_poles_and_word_exhaustion_without_a_write() {
    use Orientation::Forward;
    for (state, charge, expected) in [
        ([int(0), int(1)], 3, Arithmetic::Pole), // 3x²−q vanishes at 1
        ([int(i128::MIN), int(1)], 2, Arithmetic::WordExhausted), // 1−MIN is too wide
        ([int(0), int(i128::MAX)], 2, Arithmetic::WordExhausted), // x² is too wide
    ] {
        let mut phase = state;
        assert_eq!(advance(&mut phase, charge, Forward, false), Err(expected));
        assert_eq!(phase, state);
        phase.swap(0, 1);
        assert_eq!(advance(&mut phase, charge, Forward, true), Err(expected));
        assert_eq!(phase, [state[1], state[0]]);
    }
}

#[test]
fn carrier_length_can_grow_on_an_exactly_repeating_elliptic_lap() {
    let a = Q::new(5, 4);
    let b = Q::new(4, 5);
    let charges = [Q::new(-185, 128), Q::new(188, 625)];
    for start in [[int(1), int(0)], [int(0), int(1)]] {
        let mut state = start;
        let mut trace = a;
        for lap in 0..3 {
            for (q, next) in charges.into_iter().zip([b, a]) {
                let [v, old] = state;
                state = [trace * v - old, v];
                trace = newton(trace, q, Orientation::Forward).unwrap();
                assert_eq!(trace, next);
            }
            if lap == 0 && start == [int(1), int(0)] {
                let [v, old] = state;
                assert_eq!(v * v + old * old, Q::new(25, 16));
            }
        }
        assert_eq!(state, start);
    }
}

#[test]
fn signed_delay_reciprocal_rest_has_a_salem_gain() {
    // At a reciprocal +3 rest x=−t, P(t)=0. Derive the reciprocal polynomial
    // by Laurent substitution, independently of the sign-changing brackets.
    let p = |t: i128| t * t * (t - 3) + 1;
    assert_eq!([-1, 0, 1, 2, 3].map(p), [-3, 1, -1, -3, 1]);
    let mut coeff = [0i32; 7];
    let mut power = [0; 7];
    power[3] = 1;
    for c in [1, 0, -3, 1] {
        for (a, b) in coeff.iter_mut().zip(power) {
            *a += c * b;
        }
        let old = power;
        power = std::array::from_fn(|i| {
            if i == 0 {
                old[1]
            } else if i == 6 {
                old[5]
            } else {
                old[i - 1] + old[i + 1]
            }
        });
    }
    assert_eq!(coeff, [1, -3, 3, -5, 3, -3, 1]);
}

#[test]
fn signed_delay_period_three_center_fails_the_salem_unit_test() {
    // v=(1/q)/2^(−1/3); integer coefficients in descending order.
    let p = [2i32, -3, 0, -2, 2];
    for a in 0..5 {
        assert_ne!(p.iter().fold(0, |r, c| (a * r + c).rem_euclid(5)), 0);
        for b in 0..5 {
            // Remainder modulo X²+aX+b by Horner.
            let remainder = p.iter().fold((0, 0), |(s, t), k| {
                ((k - b * t).rem_euclid(5), (s - a * t).rem_euclid(5))
            });
            assert_ne!(remainder, (0, 0));
        }
    }
    let norm = Q::new(i128::from(p.iter().fold(0, |r, c| c - r)), i128::from(p[0]));
    assert_eq!(norm * norm * norm / int(16), Q::new(729, 128));
}

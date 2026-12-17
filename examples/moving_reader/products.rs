use super::window;
use morph::ring::Plastic;

// Small fixtures only. Count products between the two inputs, not additions
// or fixed linear changes of coordinates. Compare in ascending powers of ρ.
type Row = [i128; 3];

fn six_integer([a, b, c]: Row, [d, e, f]: Row) -> Row {
    let (x, y, z) = (a * d, b * e, c * f);
    let ab = (a + b) * (d + e) - x - y;
    let ac = (a + c) * (d + f) - x - z;
    let bc = (b + c) * (e + f) - y - z;
    [x + bc, ab + bc + z, ac + y + z]
}

fn five_rational([a, b, c]: Row, [d, e, f]: Row) -> Row {
    let at = |t: i128| (a + t * (b + t * c)) * (d + t * (e + t * f));
    let [p0, plus, minus, two] = [0, 1, -1, 2].map(at);
    let p4 = c * f;
    let exact = |x: i128, n: i128| {
        assert_eq!(x % n, 0);
        x / n
    };
    let p2 = exact(plus + minus, 2) - p0 - p4;
    let odd = exact(plus - minus, 2);
    let p3 = exact(two - p0 - 2 * odd - 4 * p2 - 16 * p4, 6);
    [p0 + p3, odd + p4, p2 + p4]
}

fn four_real(x: Row, y: Row) -> [f64; 3] {
    let r = Plastic::RHO;
    let re = -r / 2.0;
    let im = (r.recip() - re * re).sqrt();
    // At the complex root λ, replace λ² with −ρλ − 1/ρ.
    let embed = |row: Row| {
        let [a, b, c] = row.map(|v| v as f64);
        let slope = b - r * c;
        [a + r * (b + r * c), a - c / r + slope * re, slope * im]
    };
    let [a, b, c] = embed(x);
    let [d, e, f] = embed(y);
    let (real, bd, cf, sum) = (a * d, b * e, c * f, (b + c) * (e + f));
    let slope = (sum - bd - cf) / im;
    let intercept = bd - cf - slope * re;
    let p2 = (real - intercept - r * slope) / (2.0 * r * r + r.recip());
    [intercept + p2 / r, slope + r * p2, p2]
}

#[test]
fn plastic_window_is_one_product_in_three_arithmetic_models() {
    // The nine basis pairs determine the bilinear maps; also check signs and cancellation.
    let inputs = [[1, 0, 0], [0, 1, 0], [0, 0, 1], [1, 2, 5], [-3, 1, -2]];
    for x in inputs {
        for f in inputs {
            let [before, now, after] = window(x, f).map(i128::from);
            let [a, b, c] = x.map(i128::from);
            let (left, right) = ([c - a, b, a], f.map(i128::from));
            let expected = [before, after, now];
            let checked = Plastic(left).checked_mul(Plastic(right));
            assert_eq!(checked, Some(Plastic(expected)));
            assert_eq!(six_integer(left, right), expected);
            assert_eq!(five_rational(left, right), expected);
            for (actual, exact) in four_real(left, right).into_iter().zip(expected) {
                assert!((actual - exact as f64).abs() < 1e-12);
            }
        }
    }
}

#[test]
fn plastic_window_needs_the_crossed_legs_of_a_split_edge() {
    let tick = morph::experimental::frame::FrameStep::Plastic;

    let edge = |p: [i64; 3], q: [i64; 3]| std::array::from_fn::<_, 3, _>(|i| q[i] - p[i]);
    let x = edge([2, -3, 4], [3, -1, 9]);
    let f = [1, 0, 0];
    let saved = window(x, f);
    assert_eq!(saved, window(edge([-3, 0, -5], [-2, 2, 0]), f));
    let rewind = |v, n| (0..n).fold(v, |v, _| tick.undo_vector(v).unwrap());
    for left in [[2, 3], [1, 5]] {
        for right in [[2, 3], [1, 5]] {
            let mut total = [0; 3];
            let mut matched = 0;
            for (i, a) in left.into_iter().enumerate() {
                let leg = rewind(x, a);
                for (j, b) in right.into_iter().enumerate() {
                    let reader = (0..b).fold(f, |v, _| tick.reader(v).unwrap());
                    let part = window(leg, reader);
                    assert_eq!(part, rewind(saved, a + b));
                    for (sum, s) in total.iter_mut().zip(part) {
                        *sum += s;
                    }
                    if i == j {
                        matched += part[1];
                    }
                }
            }
            assert_eq!(total, saved);
            if left == [2, 3] && right == left {
                assert_eq!((matched, total[1]), (7, 1));
            }
        }
    }
}

#[test]
fn plastic_window_visits_both_lags_without_rewinding_either_clock() {
    let tick = morph::experimental::frame::FrameStep::Plastic;
    let (mut x, mut f) = ([1, 2, 5], [1, 0, 0]);
    let saved = window(x, f);
    for (state, expected) in [(true, 2), (false, 1), (false, 4), (true, 1)] {
        if state {
            x = tick.vector(x).unwrap();
        } else {
            f = tick.reader(f).unwrap();
        }
        assert_eq!(super::score(x, f), expected);
    }
    assert_ne!(x, [1, 2, 5]);
    assert_eq!(window(x, f), saved);

    // Check the two-step residual on the actual scalar orbit in exact Z[ρ].
    let residual = |a: i64, b: i64| Plastic([i128::from(b), -i128::from(a), 0]);
    let [a, b, c] = saved;
    let (mut u, mut v) = (residual(a, b), residual(b, c));
    let mut w = saved;
    for _ in 0..16 {
        w = tick.vector(w).unwrap();
        let next = residual(w[1], w[2]);
        let growth = v.checked_mul_rho().unwrap();
        let decay = u.checked_div_rho().unwrap();
        let sum = next.checked_add(growth).unwrap().checked_add(decay);
        assert_eq!(sum, Some(Plastic::default()));
        (u, v) = (v, next);
    }
}

#[test]
fn a_wrapped_window_can_return_before_the_clocks_meet() {
    let tick = morph::experimental::frame::FrameStep::Plastic;
    let (x, f) = ([1, 2, 5], [1, 0, 0]);
    let tie = [1, 1, 0];
    let later = tick.vector(tie).unwrap();
    assert_eq!(super::score(tie, f), super::score(later, f));
    assert_ne!(window(tie, f), window(later, f));
    let start = window(x, f);
    let mut state = x;
    let mut reader = f;
    for n in 1..=14 {
        state = tick.vector(state).unwrap();
        reader = tick.reader(reader).unwrap();
        assert_eq!(window(state, reader), start);
        for w in [window(state, f), window(x, reader)] {
            assert_ne!(w, start);
            for modulus in [2, 4] {
                let wrap = |v: i64| v.rem_euclid(modulus);
                assert_eq!(w.map(wrap) == start.map(wrap), n % (7 * modulus / 2) == 0);
            }
        }
        if n == 7 {
            assert_eq!(window(state, f), [10, 15, 18]);
        }
        assert_eq!(window(state, [0; 3]), [0; 3]);
    }
}

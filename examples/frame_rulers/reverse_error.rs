//! Errors are oldest-first, on a fixed regularly sampled law. Bounded replay only.
use super::{SixRegister, golden_step};
use morph::experimental::joining::{short_next, short_prev};

fn back<const D: usize>(mut s: [i64; D]) -> [i64; D] {
    let prev = match D {
        2 => s[1] - s[0],
        3 => short_prev([s[0], s[1], s[2]]).unwrap()[0],
        _ => unreachable!(),
    };
    s.rotate_right(1);
    s[0] = prev;
    s
}

fn row<const D: usize>(h: usize) -> [i64; D] {
    std::array::from_fn(|j| {
        (0..h).fold(std::array::from_fn(|i| i64::from(i == j)), |s, _| {
            back::<D>(s)
        })[0]
    })
}

fn boundary<const D: usize>(root: f64, cross: usize, forward: impl Fn([i64; D]) -> [i64; D]) {
    let mut first = None;
    for h in 0..=12 {
        let r = row::<D>(h);
        for sign in [-1, 1] {
            let mut exact: [i64; D] = std::array::from_fn(|i| 2 * i as i64 - 3);
            let old = exact[0];
            for _ in 0..h {
                exact = forward(exact);
            }
            let mut bad = exact;
            bad[D - 1] += sign;
            for _ in 0..h {
                exact = back(exact);
                bad = back(bad);
            }
            assert_eq!(exact[0], old);
            assert_eq!(bad[0] - old, sign * r[D - 1]);
        }
        if r[D - 1].abs() > 1 {
            first.get_or_insert(h);
        }
        // Calibration vector proportional to the positive-root mode, not an integer impulse.
        let recovered: f64 = r
            .iter()
            .enumerate()
            .map(|(i, &c)| c as f64 * root.powi(i as i32))
            .sum();
        assert!((recovered - root.powi(-(h as i32))).abs() < 1e-10);
    }
    assert_eq!(first, Some(cross));
}

#[test]
fn reverse_error_boundary_vs_retained_oldest() {
    boundary::<2>((1.0 + 5.0f64.sqrt()) / 2.0, 3, |s| {
        golden_step(s.map(i128::from)).unwrap().map(|v| v as i64)
    });
    boundary::<3>(morph::ring::Plastic::RHO, 6, |s| short_next(s).unwrap());
    // Exact modular refusal, not a large reverse-time amplitude or a rounding error.
    let [a, b, c, d, e] = [0, 0, 0, 0, 1];
    assert_eq!(
        SixRegister::from_plastic_pair([d - b + a, 0, 0], [e - c + b, 0, 0]),
        None
    );
}

// Twice-value integer coordinates for an offset grid Z+1/2. After subtracting
// two grid samples the computed value is integral, exactly between two codes.
fn quantized<const D: usize>(even: bool) {
    let mut s: [i64; D] = std::array::from_fn(|i| 2 * i as i64 + 1);
    let mut exact = s;
    let mut innovations = Vec::new();
    for h in 1..=12 {
        exact = back(exact);
        s = back(s);
        let lower = s[0].div_euclid(2) - 1;
        let code = lower + i64::from(even && lower.rem_euclid(2) != 0);
        let encoded = 2 * code + 1;
        innovations.push(encoded - s[0]);
        assert_eq!((encoded - s[0]).abs(), 1);
        s[0] = encoded;
        let error = s[0] - exact[0];
        let predicted: i64 = innovations
            .iter()
            .rev()
            .enumerate()
            .map(|(j, &e)| row::<D>(j)[0] * e)
            .sum();
        assert_eq!(error, predicted);
        assert!(error.abs() <= (0..h).map(|j| row::<D>(j)[0].abs()).sum());
    }
}

#[test]
fn reverse_error_repeated_quantization_is_not_boundary_noise() {
    for even in [true, false] {
        quantized::<2>(even);
        quantized::<3>(even);
    }
}

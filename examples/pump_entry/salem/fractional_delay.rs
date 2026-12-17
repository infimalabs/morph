//! Invert the expanding scalar branch, not the dimension of its state.
use super::{increasing_zero, weighted_rank_blend, weighted_rank_top};

// Return the range of s in x^s F(x)+R(x)=0 for a wholly admitted bracket.
// The model uncertainty is in x; this binary64 example does not round outward.
fn delay(q: f64, [lo, hi]: [f64; 2]) -> Option<[f64; 2]> {
    let invert = |x: f64| {
        if x <= 1.0 {
            return None;
        }
        let t = x.ln();
        let h = 2.0 * (1.5 * t).sinh();
        let margin = q - h * (0.5 * t).exp();
        (margin > 0.0).then(|| 1.0 + (2.0 * h * (0.5 * t).cosh() / margin).ln_1p() / t)
    };
    Some([invert(lo)?, invert(hi)?])
}

fn multiplier(m: usize, q: f64) -> f64 {
    (2.0 * (weighted_rank_top(m, q) / 2.0).acosh()).exp()
}

#[test]
fn fractional_delay_inverts_integer_rungs_and_refuses_boundary_brackets() {
    let q = 1.0;
    let r = increasing_zero(1.0, 2.0, |x| x * x * x - q * x - 1.0);
    for m in [7, 8, 13, 29] {
        let x = multiplier(m, q);
        let n = m + 3;
        let residual = weighted_rank_blend(n, 1, 1)
            .iter()
            .rev()
            .fold(0.0, |y, &c| y * x + c as f64);
        assert!(residual.abs() < 2e-10);
        let predicted = (n - 2) as f64;
        let radii = delay(q, [x - 1e-10, x + 1e-10]).unwrap();
        assert!(radii[0] < predicted && predicted < radii[1]);
        assert!(radii[1] - radii[0] < 1e-5);
    }
    let x = multiplier(29, q);
    let gap = q * r * (r + 1.0) / ((3.0 * r * r - q) * r.powi(30));
    assert!(((r - x) / gap - 1.0).abs() < 0.01);
    assert_eq!(delay(q, [r - 1e-8, r + 1e-8]), None);
    assert_eq!(delay(q, [1.0, 1.000001]), None);
    let near = delay(q, [1.000001; 2]).unwrap()[0];
    assert!((7.0..7.000000001).contains(&near));
    // At one fixed small radius, an entire narrow fitted range straddles
    // two integer delays once the gap becomes smaller than the read error.
    let x = multiplier(43, q);
    let s = delay(q, [x - 2e-6, x + 2e-6]).unwrap();
    assert!(s[0] < 43.0 && s[1] > 45.0);
}

#[test]
fn fractional_delay_shrinking_charge_and_half_tick_filter_controls() {
    for m in [128, 512] {
        let q = 9.0 / m as f64;
        let x = multiplier(m, q);
        let detected = delay(q, [x; 2]).unwrap()[0];
        assert!((detected - (m + 1) as f64).abs() < 1e-6);
        let u = x.ln() * m as f64;
        assert!((3.0 * u / (0.5 * u).tanh() - 9.0).abs() < 20.0 / m as f64);
    }

    // A direct FIR and a one-state all-pass: equal DC gain and equal first
    // impulse moment, but different Nyquist response. Replay their updates.
    let mut recent = 0.0;
    let mut previous_out = 0.0;
    let mut dc = [0.0_f64; 2];
    let mut slope = [0.0_f64; 2];
    let mut nyquist = [0.0_f64; 2];
    for n in 0..64 {
        let x = f64::from(n == 0);
        let all_pass = (x - previous_out) / 3.0 + recent;
        let fir = (x + recent) / 2.0;
        for (i, y) in [fir, all_pass].into_iter().enumerate() {
            dc[i] += y;
            slope[i] += y * f64::from(n);
            nyquist[i] += if n % 2 == 0 { y } else { -y };
        }
        recent = x;
        previous_out = all_pass;
    }
    for i in 0..2 {
        assert!((dc[i] - 1.0).abs() < 1e-14);
        assert!((slope[i] / dc[i] - 0.5).abs() < 1e-14);
    }
    assert_eq!(nyquist[0], 0.0);
    assert!((nyquist[1] + 1.0).abs() < 1e-14);
}

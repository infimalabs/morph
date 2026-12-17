//! What survives replacing two samples by the same midpoint twice?
use morph::{
    LogScale,
    cubic::{CubicStep, Orientation},
    split::{self, Weights},
};

fn first(weights: [f64; 2]) -> u64 {
    Weights::of(&weights).unwrap().ends(100).next().unwrap()
}

fn pair(label: &str, r: LogScale) {
    let s = r.inverse();
    let a = (r.factor().unwrap() + s.factor().unwrap()) / 2.0;
    let g = r.compose(s).unwrap().fraction(0.5).unwrap();
    let [p, q] = split::shares(r);
    let [v, w] = split::shares(s);
    let mixed = first([(p + v) / 2.0, (q + w) / 2.0]);
    let odds = first([a, 1.0]);
    let log_odds = first([g.factor().unwrap(), 1.0]);
    println!(
        "{label:8} {a:.6} {:.6} {:.6} {mixed:3} {odds:3} {log_odds:3}",
        g.factor().unwrap(),
        a * a
    );
}

fn main() {
    println!(
        "pair     mean-factor arithmetic/geometric; arithmetic repeated twice; first slots of 100: pooled-shares/arithmetic-odds/geometric-odds"
    );
    for (label, q) in [("unity", 0.0), ("plastic", 1.0), ("golden", 2.0)] {
        pair(
            label,
            CubicStep::new(q, Orientation::Forward).unwrap().scale(),
        );
    }
    pair("two", LogScale::from_factor(2.0).unwrap());
    // Two complementary real shares of one budget. Replacing both by g is not pooling.
    let (p, q) = (0.25_f64, 0.75_f64);
    println!(
        "1:3 split: twice arithmetic {}, twice geometric {:.6}",
        p + q,
        2.0 * (p * q).sqrt()
    );
    let (x, y) = (4.0_f64, 0.5_f64);
    println!(
        "common dial: same weights 1/4, 3/4, arithmetic {:.6}, geometric {:.6}",
        0.25 * x + 0.75 * y,
        (0.25 * x.ln() + 0.75 * y.ln()).exp()
    );
    let (left, right, old) = (1_i64, 9_i64, 1_i64);
    let sum = left + right;
    let quadratic = |x| x * x - sum * x;
    let additive = sum - old;
    let geometric = 2 * (left * right).isqrt() - old;
    println!(
        "neighbors 1,9 old {old}: additive -> {additive}, geometric -> {geometric}; local quadratic {}/{}/{} (old/additive/geometric)",
        quadratic(old),
        quadratic(additive),
        quadratic(geometric)
    );
    println!(
        "width [0,1]: first slots {}; positive scale accepts zero: {}, negative: {}",
        first([0.0, 1.0]),
        LogScale::from_factor(0.0).is_some(),
        LogScale::from_factor(-1.0).is_some()
    );
}

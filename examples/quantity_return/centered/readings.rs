//! Finite observations, not tests of equality between unknown real inputs.
use super::super::{CubicStep, LogScale, Orientation, quarter_trip};
use morph::split::shares;

fn signed(scale: LogScale) -> f64 {
    let [a, b] = shares(scale);
    (a - b) / 2.0
}

fn compose(u: f64, v: f64) -> f64 {
    (u + v) / (1.0 + 4.0 * u * v)
}

// Input IDs are consecutive in the printed order. A flat run and a fiber
// need not have the same size: nonadjacent IDs can produce the same output.
pub(super) fn census<const B: usize>(outputs: impl Iterator<Item = usize>) {
    let mut counts = [0_u16; B];
    let (mut first, mut prev, mut size, mut runs) = (0, B, 0, 0);
    let mut close = |first, stop, value| {
        if stop - first > 1 {
            print!(" {first}..{stop}=>{value}");
            runs += 1;
        }
    };
    for (i, value) in outputs.enumerate() {
        counts[value] += 1;
        if value != prev {
            close(first, i, prev);
            (first, prev) = (i, value);
        }
        size = i + 1;
    }
    close(first, size, prev);
    if runs == 0 {
        print!(" none");
    }
    let distinct = counts.iter().filter(|&&v| v != 0).count();
    let pairs: u32 = counts
        .iter()
        .map(|&v| u32::from(v) * u32::from(v.saturating_sub(1)) / 2)
        .sum();
    println!(
        "; {distinct}/{size} outputs, {} largest fiber, {pairs} indistinguishable pairs",
        counts.into_iter().max().unwrap()
    );
}

// Bracket the positive root by adjacent multiples of 1/1024 and certify
// whether du/dq exceeds 1/10. r/(1+r) increases, 1/(1+2r^3) decreases.
fn above_tenth(q: i32, r: f64) -> bool {
    let d = 1024_i128;
    let lo = (r * d as f64).floor() as i128;
    let hi = lo + 1;
    let residual = |k: i128| k.pow(3) - i128::from(q) * k * d.pow(2) - d.pow(3);
    assert!(residual(lo) <= 0 && residual(hi) >= 0);
    let compare =
        |x: i128, y: i128| 10 * x.pow(2) * d.pow(3) - (d + x).pow(2) * (d.pow(3) + 2 * y.pow(3));
    if compare(lo, hi) > 0 {
        true
    } else {
        assert!(compare(hi, lo) < 0);
        false
    }
}

pub(super) fn print() {
    let dirs = [Orientation::Forward, Orientation::Reciprocal];
    let charges = [-8, -4, -2, -1, 0, 1, 2, 4, 8]; // four times actual charge
    println!("composition: (u+v)/(1+4uv), u = (first share - second share)/2");
    // u=(m-1)/(2m+2). The denominator is linear and has one root;
    // the numerator does not vanish there. The selected scale is positive.
    let pole = -1_i64;
    let (num, den, cubic) = (pole - 1, 2 * (pole + 1), pole.pow(3) - 2 * pole - 1);
    assert_eq!((num, den, cubic), (-2, 0, 0));
    println!(
        "extended chart at m={pole}: numerator {num}, denominator {den}, q=2 cubic residual {cubic}; unity is not the pole"
    );
    for q in -2..=2 {
        let [a, b] = dirs.map(|d| CubicStep::new(f64::from(q), d).unwrap().scale());
        assert_eq!(signed(a), -signed(b));
        let [left, right] = shares(a);
        assert_eq!(shares(b), [right, left]);
        assert_eq!(left == right, q == 0);
        assert_eq!(signed(a) == 0.0, q == 0);
        let r = a.factor().unwrap();
        let rate = (r / (1.0 + r)).powi(2) / (1.0 + 2.0 * r.powi(3));
        assert_eq!(above_tenth(q, r), q == -1);
        println!(
            "q={q:+} signed share forward {:+.9} reverse {:+.9}; du/dq {rate:+.9}/{:+.9}; swap changes widths {}",
            signed(a),
            signed(b),
            -rate,
            left != right
        );
    }
    println!(
        "largest absolute du/dq among named actions: q=-1, both orientations (only rates above 1/10 in magnitude)"
    );
    let g = CubicStep::new(2.0, dirs[0]).unwrap().scale();
    let p = CubicStep::new(1.0, dirs[0]).unwrap().scale();
    println!(
        "golden then plastic: {:+.9}; golden then reciprocal: {:+.9}",
        compose(signed(g), signed(p)),
        compose(signed(g), signed(g.inverse()))
    );
    println!(
        "command IDs 0..18: q=-2,-1,-.5,-.25,0,.25,.5,1,2; forward then reciprocal per q. Display code = 32 + roundEven(16*reading). Ranges are half-open."
    );
    let rows = charges.map(|k| {
        let q = f64::from(k) / 4.0;
        dirs.map(|d| {
            let action = CubicStep::new(q, d).unwrap().scale();
            let small = CubicStep::new(q / 4.0, d).unwrap().scale();
            [
                q / 4.0,
                action.factor().unwrap(),
                small.factor().unwrap(),
                action.fraction(0.25).unwrap().factor().unwrap(),
                signed(action),
            ]
        })
    });
    for (i, name) in [
        "charge label q/4",
        "factor at q",
        "factor at q/4",
        "quarter power",
        "signed share",
    ]
    .into_iter()
    .enumerate()
    {
        print!("{name} flat runs:");
        census::<96>(
            rows.iter()
                .flatten()
                .map(|row| (32.0 + (16.0 * row[i]).round_ties_even()) as usize),
        );
    }
    println!("whole-count return: input IDs = counts 0..=32, output = returned count");
    for k in charges {
        let q = f64::from(k) / 4.0;
        for d in dirs {
            let action = CubicStep::new(q, d).unwrap().scale();
            print!("q={q} {d:?} flat runs:");
            census::<40>((0..=32).map(|n| quarter_trip(n, k.into(), d, action).1 as usize));
        }
    }
}

#[test]
fn opposing_and_unequal_signed_steps_agree_with_multiplication() {
    // Factors 3 and 1/2 correspond to signed shares 1/4 and -1/6.
    assert_eq!(compose(0.25, -0.25), 0.0);
    assert!((compose(0.25, -1.0 / 6.0) - 0.1).abs() < 1e-15);
    for i in -2..=2 {
        for j in -2..=2 {
            for d in [Orientation::Forward, Orientation::Reciprocal] {
                let a = CubicStep::new(f64::from(i), Orientation::Forward)
                    .unwrap()
                    .scale();
                let b = CubicStep::new(f64::from(j), d).unwrap().scale();
                let c = compose(signed(a), signed(b));
                assert!(c.abs() < 0.5);
                assert!((c - signed(a.compose(b).unwrap())).abs() < 2e-16);
            }
        }
    }
}

//! Offline charge display only. The odds describe attention, not two budget grants.
use morph::{LogScale, experimental::dial, split};

fn main() {
    println!("charge profile odds left right x y");
    for q in -3..=3 {
        let rest = dial::at(f64::from(q)).unwrap().rest;
        let direct = LogScale::from_factor(rest).unwrap();
        for (profile, odds) in [("direct", direct), ("reciprocal", direct.inverse())] {
            let [left, right] = split::shares(odds);
            let t = split::margin(odds);
            // The unit-direction readout of (1 + t e2 e1) e1 (1 + t e2 e1)^-1.
            let denom = 1.0 + t * t;
            let (x, y) = ((1.0 - t * t) / denom, 2.0 * t / denom);
            println!(
                "{q} {profile} {} {left} {right} {x} {y}",
                odds.factor().unwrap()
            );
        }
    }
}

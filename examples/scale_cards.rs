//! Machine-readable rows for the independent Cl(1,1) comparison.
use morph::{
    cubic::{CubicStep, Orientation},
    cut, split,
};

fn main() {
    println!("q orientation factor scaled_negative_three first second margin cut_at_one_half");
    for q in -2..=2 {
        for direction in [Orientation::Forward, Orientation::Reciprocal] {
            let scale = CubicStep::new(f64::from(q), direction).unwrap().scale();
            let [first, second] = split::shares(scale);
            println!(
                "{q} {direction:?} {} {} {first} {second} {} {}",
                scale.factor().unwrap(),
                scale.apply(-3.0).unwrap(),
                split::margin(scale),
                cut::transport(0.5, scale).unwrap()
            );
        }
    }
}

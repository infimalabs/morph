//! Which differences survive swapping the two reader levels on one frozen tree?
//! Run `cargo run --locked --offline --example ordered_readers`.

use morph::cubic::{CubicStep, Orientation};
use morph::split::shares;

fn tree_read<T>(
    remaining: usize,
    costs: [usize; 2],
    depth: usize,
    leaves: &mut impl Iterator<Item = T>,
    mean: &impl Fn(usize, T, T) -> T,
) -> T {
    if remaining == 0 {
        return leaves.next().unwrap();
    }
    let [left, right] = costs.map(|cost| {
        tree_read(
            remaining.saturating_sub(cost),
            costs,
            depth + 1,
            leaves,
            mean,
        )
    });
    mean(depth, left, right)
}

fn read(a: f64, b: f64, values: [f64; 4]) -> f64 {
    tree_read(
        2,
        [1, 1],
        0,
        &mut values.into_iter(),
        &|depth, left, right| {
            let share = [a, b][depth];
            share * left + (1.0 - share) * right
        },
    )
}

#[cfg(all(test, feature = "experimental"))]
#[path = "ordered_readers/kernel.rs"]
mod kernel;

// Solve the two same-child readings for their left and right values.
fn unmix(a: f64, b: f64, u: f64, v: f64) -> (f64, f64) {
    let contrast = (u - v) / (a - b);
    (u + (1.0 - a) * contrast, u - a * contrast)
}

fn witness(name: &str, a: f64, b: f64) {
    let root = |leaves| {
        [
            read(a, a, leaves),
            read(a, b, leaves),
            read(b, a, leaves),
            read(b, b, leaves),
        ]
    };
    let tol = 1e-12; // only for the bounded binary64 examples below
    let signal = [0.0, 1.0, -1.0, 0.0];
    let [aa, ab, ba, bb] = root(signal);
    assert!(aa.abs() < tol && bb.abs() < tol);
    assert!((ab - (a - b)).abs() < tol && (ba + ab).abs() < tol);
    let contrast = ab - ba;
    let [_, scaled_ab, scaled_ba, _] = root(signal.map(|v| 100.0 * v));
    assert!((scaled_ab - scaled_ba - 100.0 * contrast).abs() < tol);
    println!(
        "{name}: AB {ab:.9}, BA {ba:.9}; distance from zero {:.9}, in hundredths {:.9}",
        contrast.abs(),
        (scaled_ab - scaled_ba).abs()
    );

    // These unequal endpoint values cancel in both mixed rows, not in all four.
    let blind = [(1.0 - a) * (1.0 - b), 0.0, 0.0, -a * b];
    let [aa, ab, ba, bb] = root(blind);
    assert!(ab.abs() < tol && ba.abs() < tol);
    assert!(aa.abs().max(bb.abs()) > tol);
    println!(
        "  blind endpoints vs zero: mixed max {:.3e}; all four max {:.9}",
        ab.abs().max(ba.abs()),
        aa.abs().max(bb.abs())
    );

    // Check the contrast and invert both levels on the same four readings.
    for mut n in 0..625 {
        let x = std::array::from_fn(|_| {
            let leaf = f64::from(n % 5 - 2);
            n /= 5;
            leaf
        });
        let [aa, ab, ba, bb] = root(x);
        assert!((ab - ba - (a - b) * (x[1] - x[2])).abs() < tol);
        let (la, ra) = unmix(a, b, aa, ba);
        let (lb, rb) = unmix(a, b, ab, bb);
        let (x0, x1) = unmix(a, b, la, lb);
        let (x2, x3) = unmix(a, b, ra, rb);
        for (got, want) in [x0, x1, x2, x3].into_iter().zip(x) {
            assert!((got - want).abs() < tol);
        }
    }
}

#[path = "ordered_readers/residual.rs"]
mod residual;

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--residual") {
        return residual::run();
    }
    let small = |q| shares(CubicStep::new(q, Orientation::Forward).unwrap().scale())[1];
    let (p, g) = (small(1.0), small(2.0));
    witness("plastic/golden", p, g);
    witness("quarters", 0.25, 0.75);

    // Rounding each named root to a whole count merges the 01 impulse with zero.
    for a in [p, g] {
        for b in [p, g] {
            let impulse = read(a, b, [0.0, 1.0, 0.0, 0.0]);
            assert!(impulse > 0.0 && impulse.round() == 0.0);
        }
    }
    println!(
        "625 four-leaf states recovered per pair before rounding; all four rounded named readings miss the unit impulse at 01."
    );
}

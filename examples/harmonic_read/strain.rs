//! Uniaxial incompressible stretch read by native zero-charge ticks and by the
//! two pure Mooney endpoints. Static identities only, at positive stretch.
use morph::{
    cubic::{
        CubicStep,
        Orientation::{Forward, Reciprocal},
    },
    experimental::pump::tick_at,
};

fn close(x: f64, y: f64) {
    assert!((x - y).abs() < 1e-12 * (1.0 + y.abs()), "{x} vs {y}");
}

// Principal stretches (λ, λ^−1/2, λ^−1/2): I₁ = tr C, I₂ = tr C⁻¹.
fn invariants(stretch: f64) -> (f64, f64) {
    let lateral = stretch.recip();
    (
        stretch * stretch + 2.0 * lateral,
        (stretch * stretch).recip() + 2.0 * lateral.recip(),
    )
}

// Normalized axial Cauchy stress of W = C₁(I₁ − 3) + C₂(I₂ − 3), μ = 2(C₁ + C₂).
fn stress(stretch: f64, c1: f64, c2: f64) -> f64 {
    let l = stretch;
    (c1 * (l * l - l.recip()) + c2 * (l - (l * l).recip())) / (c1 + c2)
}

fn energy(stretch: f64, c1: f64, c2: f64) -> f64 {
    let (i1, i2) = invariants(stretch);
    c1 * (i1 - 3.0) + c2 * (i2 - 3.0)
}

fn rest(family: CubicStep) -> f64 {
    let mut x = 2.0;
    for _ in 0..64 {
        x = tick_at(x, family).unwrap();
    }
    x
}

#[test]
fn zero_charge_ticks_read_both_invariants() {
    for family in [Forward, Reciprocal] {
        let neutral = CubicStep::new(0.0, family).unwrap();
        for stretch in [0.25_f64, 0.5, 1.0, 2.0, 3.0] {
            let (i1, i2) = invariants(stretch);
            close(tick_at(stretch, neutral).unwrap(), i2 / 3.0);
            close(tick_at(stretch.recip(), neutral).unwrap(), i1 / 3.0);
        }
    }
    // λ = 2 and 1/2 swap the labelled invariants and share the product 85/36.
    assert_eq!(invariants(2.0), (5.0, 4.25));
    assert_eq!(invariants(0.5), (4.25, 5.0));
    let neutral = CubicStep::new(0.0, Forward).unwrap();
    let pair = |l: f64| {
        (
            tick_at(l, neutral).unwrap(),
            tick_at(l.recip(), neutral).unwrap(),
        )
    };
    let (a, b) = pair(2.0);
    let (c, d) = pair(0.5);
    close(a * b, 85.0 / 36.0);
    close(c * d, 85.0 / 36.0);
    assert!(a < b && c > d);
}

#[test]
fn pure_endpoints_hold_the_native_rests() {
    for q in [-2.0, -1.0, -0.25, 0.0, 0.5, 1.0, 2.0] {
        let forward = rest(CubicStep::new(q, Forward).unwrap());
        close(stress(forward, 1.0, 0.0), q);
        // The pure-I₂ solid holds the reciprocal rest under the opposite charge.
        let reciprocal = rest(CubicStep::new(-q, Reciprocal).unwrap());
        close(stress(reciprocal, 0.0, 1.0), q);
    }
    // The unity rest is the unloaded state of every Mooney solid.
    close(stress(1.0, 0.3, 0.7), 0.0);
}

#[test]
fn equal_coefficients_forget_direction_in_energy_not_stress() {
    for stretch in [0.5_f64, 0.9, 1.1, 2.0, 3.0] {
        let inverse = stretch.recip();
        close(energy(stretch, 1.0, 1.0), energy(inverse, 1.0, 1.0));
        close(stress(inverse, 1.0, 1.0), -stress(stretch, 1.0, 1.0));
        // W(λ) − W(1/λ) = (C₁ − C₂)(λ − 1/λ)(λ + 1/λ − 2).
        let gap = (stretch - inverse) * (stretch + inverse - 2.0);
        close(
            energy(stretch, 3.0, 1.0) - energy(inverse, 3.0, 1.0),
            2.0 * gap,
        );
    }
    close(stress(2.0, 1.0, 1.0), 21.0 / 8.0);
    // Cubic near unity: halving the strain cuts the gap about eightfold.
    let gap = |e: f64| energy(1.0 + e, 3.0, 1.0) - energy((1.0 + e).recip(), 3.0, 1.0);
    let ratio = gap(1e-3) / gap(5e-4);
    assert!((ratio - 8.0).abs() < 0.02, "{ratio}");
    // Paired energies cannot fix (C₁, C₂) at unity: the determinant vanishes.
    let (i1, i2) = invariants(1.0);
    close((i1 - i2) * (i1 + i2 - 6.0), 0.0);
}

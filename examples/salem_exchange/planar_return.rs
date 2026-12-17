// The plastic pair turn returns exactly on a strip of the torus; its square cut
// does not. The golden turn on a circle patch is the one-dimensional control.
use morph::ring;
use std::array::from_fn;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::ops::{Add, Mul, Neg, Sub};

#[path = "planar_return/tile.rs"]
mod tile;

// The infallible operators are local to this bounded replay. Out-of-range
// arithmetic is a failed witness, not a different return.
const WIDTH: &str = "planar return exceeded the exact ring word";

/// Element of a real ring of algebraic integers whose sign is decided exactly.
trait Exact:
    Copy
    + Eq
    + Debug
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Neg<Output = Self>
{
    fn int(n: i128) -> Self;
    fn signum(self) -> i128;
    fn approx(self) -> f64;

    fn below(self, other: Self) -> bool {
        (self - other).signum() < 0
    }

    // Binary64 only proposes the integer; exact signs settle it.
    fn floor(self) -> i128 {
        let mut k = self.approx().floor() as i128;
        while self.below(Self::int(k)) {
            k -= 1;
        }
        while !self.below(Self::int(k + 1)) {
            k += 1;
        }
        k
    }

    fn frac(self) -> Self {
        self - Self::int(self.floor())
    }
}

/// a + bφ with φ² = φ + 1.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Golden(i128, i128);

impl Add for Golden {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        let [a, b] = ring::Golden([self.0, self.1])
            .checked_add(ring::Golden([o.0, o.1]))
            .expect(WIDTH)
            .0;
        Self(a, b)
    }
}

impl Sub for Golden {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        let [a, b] = ring::Golden([self.0, self.1])
            .checked_sub(ring::Golden([o.0, o.1]))
            .expect(WIDTH)
            .0;
        Self(a, b)
    }
}

impl Neg for Golden {
    type Output = Self;
    fn neg(self) -> Self {
        Self::int(0) - self
    }
}

impl Mul for Golden {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        let [a, b] = ring::Golden([self.0, self.1])
            .checked_mul(ring::Golden([o.0, o.1]))
            .expect(WIDTH)
            .0;
        Self(a, b)
    }
}

impl Exact for Golden {
    fn int(n: i128) -> Self {
        Self(n, 0)
    }

    fn signum(self) -> i128 {
        ring::Golden([self.0, self.1]).signum()
    }

    fn approx(self) -> f64 {
        ring::Golden([self.0, self.1]).value()
    }
}

/// a + bρ + cρ² with ρ³ = ρ + 1.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Plastic([i128; 3]);

impl Add for Plastic {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self(from_fn(|i| self.0[i].checked_add(o.0[i]).expect(WIDTH)))
    }
}

impl Sub for Plastic {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self(from_fn(|i| self.0[i].checked_sub(o.0[i]).expect(WIDTH)))
    }
}

impl Neg for Plastic {
    type Output = Self;
    fn neg(self) -> Self {
        Self::int(0) - self
    }
}

impl Mul for Plastic {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Self(
            ring::Plastic(self.0)
                .checked_mul(ring::Plastic(o.0))
                .expect(WIDTH)
                .0,
        )
    }
}

impl Exact for Plastic {
    fn int(n: i128) -> Self {
        Self([n, 0, 0])
    }

    fn signum(self) -> i128 {
        ring::Plastic(self.0).signum()
    }

    fn approx(self) -> f64 {
        ring::Plastic(self.0).value()
    }
}

/// ρ^-k, starting from ρ^-1 = ρ² − 1.
fn shrink(k: u32) -> Plastic {
    (0..k).fold(Plastic::int(1), |x, _| x * Plastic([-1, 0, 1]))
}

fn apply<F: Exact, const D: usize>(m: &[[F; D]; D], y: [F; D]) -> [F; D] {
    m.map(|row| row.iter().zip(&y).fold(F::int(0), |s, (&a, &b)| s + a * b))
}

fn compose<F: Exact>(a: [[F; 2]; 2], b: [[F; 2]; 2]) -> [[F; 2]; 2] {
    from_fn(|i| from_fn(|j| a[i][0] * b[0][j] + a[i][1] * b[1][j]))
}

/// A first return: steps taken, then integer wraps of each coordinate.
type Lift<const D: usize> = (u32, [i128; D]);
/// Piece of the cut unit cube (wraps of one step) against piece of the return.
type Meetings<const D: usize> = BTreeMap<([i128; D], Lift<D>), usize>;

/// Turn by `turn` on the unit torus, induced on the strip 0 ≤ y₀ < turn₀.
struct Case<F, const D: usize> {
    turn: [F; D],
    /// 1/turn₀.
    stretch: F,
    /// The proposed rescaling L, by rows.
    rescale: [[F; D]; D],
}

impl<F: Exact, const D: usize> Case<F, D> {
    fn step(&self, y: [F; D]) -> ([F; D], [i128; D]) {
        let z: [F; D] = from_fn(|i| y[i] + self.turn[i]);
        let wraps = z.map(F::floor);
        (from_fn(|i| z[i] - F::int(wraps[i])), wraps)
    }

    fn first_return(&self, mut y: [F; D]) -> ([F; D], Lift<D>) {
        let mut lift = (0, [0; D]);
        loop {
            let (next, wraps) = self.step(y);
            lift.0 += 1;
            for (total, w) in lift.1.iter_mut().zip(wraps) {
                *total += w;
            }
            y = next;
            if y[0].below(self.turn[0]) {
                return (y, lift);
            }
        }
    }

    /// Representative of z modulo Λ = ⟨e₂, …, turn⟩ inside the strip.
    fn reduce(&self, z: [F; D]) -> [F; D] {
        let laps = F::int((z[0] * self.stretch).floor());
        from_fn(|i| {
            let s = z[i] - laps * self.turn[i];
            if i == 0 { s } else { s.frac() }
        })
    }

    /// The proposed conjugacy y ↦ Ly mod Λ from the whole torus onto the strip.
    fn conjugate(&self, y: [F; D]) -> [F; D] {
        self.reduce(apply(&self.rescale, y))
    }

    /// Checks the lattice facts behind the conjugacy, then at every sample
    /// that the first return of the image is the image of one turn and that
    /// its lift follows `rule`.
    fn replay(&self, samples: &[[F; D]], rule: impl Fn([F; D]) -> Lift<D>) -> Meetings<D> {
        let zero = [F::int(0); D];
        for j in 0..D {
            let unit: [F; D] = from_fn(|i| F::int((i == j).into()));
            assert_eq!(self.conjugate(unit), zero, "L sends ℤ^D into Λ");
        }
        let mut image = apply(&self.rescale, self.turn);
        image[0] = image[0] + F::int(1);
        assert_eq!(self.reduce(image), zero, "L·turn ≡ −e₁ mod Λ");
        let mut meetings = BTreeMap::new();
        for &y in samples {
            let (next, wraps) = self.step(y);
            let start = self.conjugate(y);
            let (back, lift) = self.first_return(start);
            assert_eq!(back, self.conjugate(next));
            assert_eq!(lift, rule(start));
            *meetings.entry((wraps, lift)).or_insert(0) += 1;
        }
        meetings
    }
}

fn one_to_one<const D: usize>(meetings: &Meetings<D>) -> bool {
    let cuts: BTreeSet<_> = meetings.keys().map(|k| k.0).collect();
    let returns: BTreeSet<_> = meetings.keys().map(|k| k.1).collect();
    cuts.len() == meetings.len() && returns.len() == meetings.len()
}

fn print_meetings<const D: usize>(meetings: &Meetings<D>) {
    for ((wraps, (steps, lift)), count) in meetings {
        println!(
            "    cut piece wraps {wraps:?} -> return {steps} step(s), wraps {lift:?}: {count}"
        );
    }
}

fn golden() {
    let turn = Golden(-1, 1); // φ⁻¹ = φ − 1
    let case = Case {
        turn: [turn],
        stretch: Golden(0, 1),
        rescale: [[-turn]],
    };
    // L = −φ⁻¹ is φ' = 1 − φ, the other root of x² − x − 1.
    assert_eq!(Golden(0, 1) - turn, Golden(1, 0));
    assert_eq!(Golden(0, 1) * -turn, Golden(-1, 0));
    let corner = Golden(1, 0) - turn; // φ⁻² = 1 − φ⁻¹
    let samples: Vec<[Golden; 1]> = (1..=4096).map(|m| [Golden(-3 * m, 3 * m).frac()]).collect();
    let meetings = case.replay(&samples, |[y]| (if y.below(corner) { 2 } else { 1 }, [1]));
    assert!(one_to_one(&meetings));
    // The reflection reverses the ownership of both cut endpoints.
    for (y, wrap, turns) in [
        (Golden::int(0), 0, 2),
        (corner * turn, 0, 1),
        (corner, 1, 1),
        (turn, 1, 2),
    ] {
        let (next, wraps) = case.step([y]);
        let (back, lift) = case.first_return(case.conjugate([y]));
        assert_eq!((wraps, lift), ([wrap], (turns, [1])));
        assert_eq!(back, case.conjugate(next));
    }
    assert_eq!(turn + corner, Golden(1, 0)); // mean steps (φ⁻¹ + φ⁻²)/φ⁻¹ = φ
    println!("Golden control: turn the circle by 1/phi, induce on [0, 1/phi).");
    println!("  L = -1/phi = phi' sends 1 to Lambda = (1/phi)Z and the turn to -1 mod Lambda.");
    println!(
        "  {} orbit points: first return of L(y) = L(turn(y)); 2 steps below 1/phi^2, else 1; one wrap each.",
        samples.len()
    );
    print_meetings(&meetings);
    println!(
        "  Interior wrap 0/1 predicts 1/2 turns; at y=0 and y=1/phi^2 it predicts incorrectly: the returns take 2 and 1. The conjugacy still holds."
    );
}

fn plastic_frame() -> ([Plastic; 2], [[Plastic; 2]; 2]) {
    let one = Plastic::int(1);
    let turn = [shrink(1), shrink(2)];
    let rescale = [[-turn[0], -turn[0]], [one - turn[1], -turn[1]]];
    (turn, rescale)
}

fn plastic() {
    let one = Plastic::int(1);
    let rho = Plastic([0, 1, 0]);
    let (turn, rescale) = plastic_frame();
    let case = Case {
        turn,
        stretch: rho,
        rescale,
    };
    let [[a, b], [c, d]] = rescale;
    let (trace, det) = (a + d, a * d - b * c);
    // (x − ρ)(x² − trace·x + det) = x³ − x − 1 exactly when these three hold.
    assert_eq!(trace, -rho);
    assert_eq!(det, rho * rho - one);
    assert_eq!(rho * det, one);
    assert!((trace * trace - Plastic::int(4) * det).signum() < 0);
    assert_eq!(apply(&rescale, turn), [-one, Plastic::int(0)]);
    let mut power = rescale;
    for _ in 1..=30 {
        let [[a, b], [c, d]] = power;
        let (trace, det) = (a + d, a * d - b * c);
        assert!((trace * trace - Plastic::int(4) * det).signum() < 0);
        power = compose(power, rescale);
    }

    let corner = shrink(5); // 1 − ρ⁻¹
    assert_eq!(shrink(1) + corner, one); // so mean steps per return is ρ
    let (low, high) = (shrink(3), shrink(3) + shrink(3)); // 1 − ρ⁻², 2(1 − ρ⁻²)
    assert_eq!(one - shrink(2), low);
    // Area-weighted second-coordinate wraps equal ρ⁻¹ per return, i.e. ρ⁻² over the strip.
    assert_eq!(
        (shrink(1) - corner) * shrink(2) + corner * (Plastic::int(2) - high),
        shrink(2)
    );
    let rule = |[y0, y1]: [Plastic; 2]| {
        if y0.below(corner) {
            (2, [1, if y1.below(high) { 1 } else { 2 }])
        } else {
            (1, [1, if y1.below(low) { 0 } else { 1 }])
        }
    };
    let (g, h) = ([shrink(3), -shrink(6)], [shrink(4), shrink(3)]);
    let samples: Vec<[Plastic; 2]> = (1..=64_i128)
        .flat_map(|i| {
            (1..=64_i128)
                .map(move |j| from_fn(|k| (Plastic::int(i) * g[k] + Plastic::int(j) * h[k]).frac()))
        })
        .collect();
    let meetings = case.replay(&samples, rule);
    assert!(!one_to_one(&meetings));

    // A specific mismatch: one square piece, two return pieces.
    let inverse = [[-shrink(1), one], [-shrink(2), -one]];
    assert_eq!(
        compose(rescale, inverse),
        [[one, Plastic::int(0)], [Plastic::int(0), one]]
    );
    let nudge = shrink(12);
    let witness = [-1, 1].map(|s| {
        let p = [corner + Plastic::int(s) * nudge, shrink(7)];
        let q = apply(&inverse, p).map(Plastic::frac);
        assert_eq!(case.conjugate(q), p);
        (p, q, case.step(q).1, case.first_return(p).1)
    });
    assert_eq!(witness[0].2, witness[1].2);
    assert_eq!((witness[0].3.0, witness[1].3.0), (2, 1));

    println!();
    println!(
        "Plastic pair turn: v = (1/rho, 1/rho^2) on the unit torus, induce on the strip 0 <= y1 < 1/rho."
    );
    println!(
        "  L = [[-1/rho, -1/rho], [1-1/rho^2, -1/rho^2]]: trace -rho, det 1/rho, eigenvalues the complex conjugates of rho."
    );
    println!(
        "  L sends Z^2 to Lambda = <e2, v> and v to exactly -e1; L^k has no real eigenvector for k = 1..30."
    );
    println!(
        "  {} points: first return of L(y) mod Lambda = L(turn(y)) mod Lambda; one wrap of y1 each time.",
        samples.len()
    );
    print_meetings(&meetings);
    println!(
        "  {} meetings between the square's 4 pieces and the return's 4: the cut does not follow L.",
        meetings.len()
    );
    for (p, q, wraps, (steps, _)) in witness {
        println!(
            "  P = ({:.6}, {:.6}) returns in {steps} step(s); its preimage ({:.6}, {:.6}) wraps {wraps:?} on one turn.",
            p[0].approx(),
            p[1].approx(),
            q[0].approx(),
            q[1].approx()
        );
    }
}

pub(super) fn print() {
    golden();
    plastic();
    tile::print();
}

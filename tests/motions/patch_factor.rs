//! Closed rational intervals for the two all-count hole bounds. Round out
//! to the grid after every product, reciprocal and square root.
use std::ops::{Add, Div, Mul, Sub};

const GRID: i128 = 100_000_000_000_000;

#[derive(Clone, Copy)]
struct I(i128, i128);

fn int(x: i128) -> I {
    I(x * GRID, x * GRID)
}

impl Add for I {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1)
    }
}

impl Sub for I {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.1, self.1 - b.0)
    }
}

impl Mul for I {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        let p = [self.0, self.1].map(|x| [b.0, b.1].map(|y| x.checked_mul(y).unwrap()));
        let lo = *p.iter().flatten().min().unwrap();
        let hi = *p.iter().flatten().max().unwrap();
        Self(lo.div_euclid(GRID), -(-hi).div_euclid(GRID))
    }
}

impl Div for I {
    type Output = Self;
    fn div(self, b: Self) -> Self {
        assert!(b.0 > 0);
        let scale = GRID * GRID;
        self.mul(Self(scale / b.1, (scale + b.0 - 1) / b.0))
    }
}

impl I {
    fn sqrt(self) -> Self {
        let root = |x: i128| x.checked_mul(GRID).unwrap().isqrt();
        Self(root(self.0), root(self.1) + 1)
    }

    fn below(self, name: &str, millionths: i128) {
        println!("{name} <= {}.{:014}", self.1 / GRID, self.1 % GRID);
        assert!(self.1 < millionths * (GRID / 1_000_000), "{name}");
    }
}

const PI: I = I(314_159_265_358_979, 314_159_265_358_980);

// Consecutive partial sums bound sin (start at x) and cos (start at 1)
// on [0,π/12]. Both are monotone there, so only endpoints are needed.
fn series(x: i128, odd: bool) -> I {
    let x = I(x, x);
    let mut term = if odd { x } else { int(1) };
    let mut sum = term;
    for k in 1..=6 {
        let n = 2 * k + i128::from(odd);
        term = term * x * x / int(n * (n - 1));
        if k == 6 {
            return I(sum.0, (sum + term).1);
        }
        sum = if k % 2 == 0 { sum + term } else { sum - term };
    }
    unreachable!()
}

fn stretch() -> I {
    let p = PI / int(12);
    let r = int(2).sqrt();
    let mut top = 0;
    for k in 0..4000 {
        let w = I(k * p.1 / 4000, ((k + 1) * p.1 + 3999) / 4000);
        let s = I(series(w.0, true).0, series(w.1, true).1);
        let c = I(series(w.1, false).0, series(w.0, false).1);
        let q = r - c;
        let gg = int(4) - r / q;
        let gd = r * s / (int(2) * q * q);
        let dd = r * (int(2) / q - r * s * s / (int(2) * q * q) - s * s / (int(4) * q * q * q));
        let frobenius = gg - int(2) * w * gd + (w * w + p * p) * dd;
        top = top.max(frobenius.1);
    }
    let f = I(top, top);
    f.below("squared Frobenius norm", 1_151_930);
    let det = PI / int(6);
    let largest = (f + (f * f - int(4) * det * det).sqrt()) / int(2);
    largest.below("squared singular value", 815_920);
    let k = (largest * int(2) / (int(1) + int(1) / int(3).sqrt())).sqrt();
    k.below("stretch", 1_017_200);
    (int(6) * k / PI).below("inverse stretch", 1_942_600);
    k
}

fn box_constant() -> I {
    let rho = I(132_471_795_724_470, 132_471_795_724_480);
    let law = |n| {
        let x = I(n, n);
        x * x * x - x - int(1)
    };
    assert!(law(rho.0).1 < 0 && law(rho.1).0 > 0);
    let alpha = int(1) / rho;
    // Conjugate reciprocals of the complex roots are rho times the roots.
    let re = (int(0) - rho * rho) / int(2);
    let im = rho * (int(4) * alpha - rho * rho).sqrt() / int(2);
    let a = int(2) * (alpha - re);
    let b = int(2) * im;
    let c = int(2) * (alpha * alpha - re * re + im * im);
    let d = int(4) * re * im;
    let f = a * a + b * b + c * c + d * d;
    let det = a * d - b * c;
    let least = (f - (f * f - int(4) * det * det).sqrt()) / int(2);
    let bound = (int(2) / least).sqrt();
    bound.below("A", 537_620);
    let miss = int(1) / (bound * (int(23) * (int(1) + bound)).sqrt());
    assert!(miss.0 >= 31_278 * (GRID / 100_000));
    let kappa = int(27) / (miss * miss * miss * miss);
    kappa.below("kappa", 2_821_000_000);
    kappa
}

#[test]
fn patch_factor_enclosures() {
    let k = stretch();
    let kappa = box_constant();
    for (hundredths, diagonal2, side, factor) in [
        (2084, 52, 272_900, 62_536_000),
        (2335, 73, 230_100, 70_022_000),
    ] {
        let t = int(hundredths) / int(100);
        let room = int(4) * PI * t / int(3) - int(3) / (t * t);
        (kappa / (room * t * t)).sqrt().below("box side", side);
        (t + int(diagonal2).sqrt() * k * (kappa / room).sqrt()).below("hole factor", factor);
    }
}

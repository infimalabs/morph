//! A small dense Clifford algebra over binary64, enough to evaluate each
//! card's geometric-algebra statement on the same coordinates as its plain
//! one. A multivector is one coefficient per basis blade; bit `i` of the blade
//! index says whether basis vector `i` is a factor, in increasing order.

/// An algebra with orthogonal basis vectors squaring to the listed scalars
/// (+1, −1 or 0).
pub struct Alg {
    squares: Vec<f64>,
}

pub type Mv = Vec<f64>;

impl Alg {
    pub fn new(squares: &[f64]) -> Self {
        Self {
            squares: squares.to_vec(),
        }
    }

    pub fn scalar(&self, value: f64) -> Mv {
        let mut out = vec![0.0; 1 << self.squares.len()];
        out[0] = value;
        out
    }

    /// The grade-one vector with the given coordinates.
    pub fn vector(&self, coordinates: &[f64]) -> Mv {
        let mut out = self.scalar(0.0);
        for (i, &c) in coordinates.iter().enumerate() {
            out[1 << i] = c;
        }
        out
    }

    /// One basis blade, named by its bit mask.
    pub fn blade(&self, mask: usize) -> Mv {
        let mut out = self.scalar(0.0);
        out[mask] = 1.0;
        out
    }

    // Sign from sorting the factors of blade `a` followed by blade `b`.
    fn reorder(a: usize, b: usize) -> f64 {
        let (mut swaps, mut rest) = (0, a >> 1);
        while rest != 0 {
            swaps += (rest & b).count_ones();
            rest >>= 1;
        }
        if swaps % 2 == 0 { 1.0 } else { -1.0 }
    }

    fn product(&self, a: &Mv, b: &Mv, outer: bool) -> Mv {
        let mut out = self.scalar(0.0);
        for (i, &x) in a.iter().enumerate().filter(|(_, x)| **x != 0.0) {
            for (j, &y) in b.iter().enumerate().filter(|(_, y)| **y != 0.0) {
                if outer && i & j != 0 {
                    continue;
                }
                let metric: f64 = (0..self.squares.len())
                    .filter(|k| i & j & (1 << k) != 0)
                    .map(|k| self.squares[k])
                    .product();
                out[i ^ j] += Self::reorder(i, j) * metric * x * y;
            }
        }
        out
    }

    /// The geometric product.
    pub fn gp(&self, a: &Mv, b: &Mv) -> Mv {
        self.product(a, b, false)
    }

    /// The outer product; it ignores the metric.
    pub fn wedge(&self, a: &Mv, b: &Mv) -> Mv {
        self.product(a, b, true)
    }

    /// The outer product of several vectors, left to right.
    pub fn wedge_all(&self, vectors: &[Mv]) -> Mv {
        vectors
            .iter()
            .fold(self.scalar(1.0), |acc, v| self.wedge(&acc, v))
    }

    /// Reversion: the factors of every blade in the opposite order.
    pub fn rev(&self, a: &Mv) -> Mv {
        a.iter()
            .enumerate()
            .map(|(i, &x)| {
                let k = i.count_ones();
                if k * k.saturating_sub(1) / 2 % 2 == 0 {
                    x
                } else {
                    -x
                }
            })
            .collect()
    }

    /// `r x r̃`, the action of a versor on a multivector.
    pub fn sandwich(&self, r: &Mv, x: &Mv) -> Mv {
        self.gp(&self.gp(r, x), &self.rev(r))
    }

    /// The scalar part of `a b`; for two vectors, their inner product.
    pub fn dot(&self, a: &Mv, b: &Mv) -> f64 {
        self.gp(a, b)[0]
    }

    /// The coefficient of the top blade.
    pub fn top(&self, a: &Mv) -> f64 {
        a[a.len() - 1]
    }
}

pub fn add(a: &Mv, b: &Mv) -> Mv {
    a.iter().zip(b).map(|(x, y)| x + y).collect()
}

pub fn times(a: &Mv, s: f64) -> Mv {
    a.iter().map(|x| x * s).collect()
}

pub fn close(a: &Mv, b: &Mv, tolerance: f64) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() <= tolerance)
}

pub fn near(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() <= tolerance
}

/// The highest grade with a coefficient above the tolerance, or `None` for
/// the zero multivector.
pub fn grade(a: &Mv, tolerance: f64) -> Option<u32> {
    a.iter()
        .enumerate()
        .filter(|(_, x)| x.abs() > tolerance)
        .map(|(i, _)| i.count_ones())
        .max()
}

/// The plane of signature (1,1): `e₁² = 1`, `e₂² = −1`, so `B = e₁e₂` has
/// `B² = +1`. `boost(x) = cosh(x/2) + B sinh(x/2)` multiplies the null vector
/// `e₁ − e₂` by `eˣ` and `e₁ + e₂` by `e⁻ˣ`.
pub fn hyperbolic() -> Alg {
    Alg::new(&[1.0, -1.0])
}

pub fn boost(h: &Alg, x: f64) -> Mv {
    add(
        &h.scalar((x / 2.0).cosh()),
        &times(&h.blade(0b11), (x / 2.0).sinh()),
    )
}

/// The projective line: `e₀² = 0`, `e₁² = 1`. The point at coordinate `x` is
/// `e₁ + x e₀`, and `translator(a) = 1 + (a/2) e₀e₁` moves it to `x + a`.
pub fn line() -> Alg {
    Alg::new(&[0.0, 1.0])
}

pub fn point(l: &Alg, x: f64) -> Mv {
    l.vector(&[x, 1.0])
}

pub fn translator(l: &Alg, a: f64) -> Mv {
    add(&l.scalar(1.0), &times(&l.blade(0b11), a / 2.0))
}

/// The Euclidean plane. `rotor(θ) = cos(θ/2) − e₁e₂ sin(θ/2)` rotates a
/// vector counterclockwise by `θ` under the sandwich action.
pub fn plane() -> Alg {
    Alg::new(&[1.0, 1.0])
}

pub fn rotor(p: &Alg, angle: f64) -> Mv {
    add(
        &p.scalar((angle / 2.0).cos()),
        &times(&p.blade(0b11), -(angle / 2.0).sin()),
    )
}

/// Euclidean space of the given dimension.
pub fn euclid(dimension: usize) -> Alg {
    Alg::new(&vec![1.0; dimension])
}

/// Determinant of a linear map given by the images of the basis vectors: the
/// top coefficient of their outer product.
pub fn det(images: &[Vec<f64>]) -> f64 {
    let alg = euclid(images.len());
    let vectors: Vec<Mv> = images.iter().map(|v| alg.vector(v)).collect();
    alg.top(&alg.wedge_all(&vectors))
}

/// Trace of the action of a linear map on blades of one grade: the sum, over
/// sets of that many basis vectors, of the coefficient of their own blade in
/// the wedge of their images.
pub fn grade_trace(images: &[Vec<f64>], grade: u32) -> f64 {
    let alg = euclid(images.len());
    (0..1_usize << images.len())
        .filter(|mask| mask.count_ones() == grade)
        .map(|mask| {
            let chosen: Vec<Mv> = (0..images.len())
                .filter(|i| mask >> i & 1 == 1)
                .map(|i| alg.vector(&images[i]))
                .collect();
            alg.wedge_all(&chosen)[mask]
        })
        .sum()
}

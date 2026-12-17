use super::Star;
use crate::experimental::dial;

/// Unit steps of a star's leading Coxeter mode on the [dial conic](dial::Chart::place).
/// The two step eigenvalues are `ρ` and `1/ρ`; the conic coordinates are the
/// generalized sine and versine of the step count, not coordinates of a root
/// vector in the original lattice. In particular the affine mode has linear
/// first coordinate and quadratic second coordinate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoxeterWalk {
    curvature: f64,
}

impl Star {
    /// Prepare the walk once for any number of steps. For a bipartite tree,
    /// the largest adjacency eigenvalue `μ` and the leading reciprocal pair
    /// of the Coxeter law satisfy `ρ + 1/ρ = μ² − 2`. Thus `μ/2` is the
    /// cosine (or hyperbolic cosine) of half a step angle. The continuation
    /// of four times its squared arccosine is the signed curvature; no
    /// period, Salem factor or regime label is an input.
    #[must_use]
    pub fn coxeter_walk(&self) -> CoxeterWalk {
        // Evaluate the factored law: D_j = det(μI − A_j) on a path of j
        // nodes. The hub contributes μ − Σ D_(j−1)/D_j. Its product with
        // the three D_j is the tree determinant. A nonpositive proper pivot
        // puts μ below the tree's top root by strict interlacing with each
        // arm. Above all arm roots the hub pivot is strictly increasing.
        let side = |mu: f64| {
            let (mut det, mut product) = (mu, 1.0);
            for arm in self.arms {
                let (mut prev, mut path) = (0.0, 1.0);
                for _ in 0..arm {
                    (prev, path) = (path, mu.mul_add(path, -prev));
                    if path <= 0.0 {
                        return -1.0;
                    }
                }
                det = det.mul_add(path, -product * prev);
                product *= path;
            }
            det
        };
        // Maximum degree 3 bounds μ. Start at 2 so the affine determinant
        // (small integer arithmetic there, D_j = j+1) is exactly zero.
        let (mut low, mut high, mut mu) = (0.0, 3.0, 2.0);
        loop {
            let sign = side(mu);
            if sign == 0.0 {
                break;
            } else if sign < 0.0 {
                low = mu;
            } else {
                high = mu;
            }
            mu = low.midpoint(high);
            if mu == low || mu == high {
                break;
            }
        }
        let half = mu / 2.0;
        let curvature = if half > 1.0 {
            -(2.0 * half.acosh()).powi(2)
        } else {
            (2.0 * half.acos()).powi(2)
        };
        CoxeterWalk { curvature }
    }
}

impl CoxeterWalk {
    /// The coefficient κ in `x² + κy² = 2y`.
    #[must_use]
    pub fn curvature(&self) -> f64 {
        self.curvature
    }

    /// Place step `n`, starting at the origin. A growing mode advances by
    /// `log(ρ)` in hyperbolic angle per step, so the count inside Euclidean
    /// radius `R` grows as `log(R)/log(ρ)`. Returns an error if the point is
    /// outside binary64 range, rather than moving it to a finite endpoint.
    pub fn place(&self, n: u32) -> Result<[f64; 2], dial::Error> {
        dial::conic_point(self.curvature, f64::from(n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::experimental::star::StarLadder;

    #[test]
    fn the_same_steps_close_balance_and_escape_on_the_e_ladder() {
        let ladder = StarLadder::new(1, 2).unwrap();
        for c in 2..=7 {
            let walk = Star::new(1, 2, c).unwrap().coxeter_walk();
            let k = walk.curvature();
            assert_eq!(k.partial_cmp(&0.0).unwrap(), ladder.unity(c).cmp(&0));
            for n in 0..=200 {
                let [x, y] = walk.place(n).unwrap();
                // Backward error relative to the terms: on a hyperbola the
                // squared terms nearly cancel at large n.
                let (xx, ky, yy) = (x * x, k * y * y, 2.0 * y);
                assert!((xx + ky - yy).abs() <= 1e-12 * (xx + ky.abs() + yy));
                if c == 5 {
                    let n = f64::from(n);
                    assert_eq!([x, y], [n, n * n / 2.0]);
                }
            }
            if c < 5 {
                let h = [12, 18, 30][(c - 2) as usize];
                let radius = |n| {
                    let [x, y] = walk.place(n).unwrap();
                    x.hypot(y)
                };
                assert!(radius(h) < 1e-9 && (1..h).all(|i| radius(i) > 1e-9));
            } else if let Some(stretch) = ladder.stretch(c) {
                let log_r = |n| {
                    let [x, y] = walk.place(n).unwrap();
                    x.hypot(y).ln()
                };
                assert!((log_r(200) - log_r(199) - stretch.ln()).abs() < 1e-6);
                assert_eq!(walk.place(u32::MAX), Err(dial::Error::Unrepresentable));
            }
        }
    }
}

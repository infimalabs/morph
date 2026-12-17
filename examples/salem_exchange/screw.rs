// The shared quartic's integer rule as a Lorentz screw: an integral form it
// keeps, the spin-trace law it carries, and four ticks on the celestial sphere.
use std::array::from_fn;

type Mat = [[i64; 4]; 4];
pub(super) type Cx = (f64, f64);

/// Quartic Salem polynomials x⁴ − ax³ − bx² − ax + 1 with 1 ≤ a ≤ `top`.
/// With y = x + 1/x the quartic is x²·g(y), g = y² − ay − (b + 2). Salem means
/// g(2) < 0 < g(−2): one root above 2 and one in (−2, 2). Irreducible means the
/// discriminant a² + 4b + 8 of g is not a square.
fn salem_quartics(top: i64) -> Vec<(i64, i64)> {
    (1..=top)
        .flat_map(|a| (3 - 2 * a..2 + 2 * a).map(move |b| (a, b)))
        .filter(|&(a, b)| {
            let d = a * a + 4 * b + 8;
            d.isqrt().pow(2) != d
        })
        .collect()
}

/// Multiplication by x on coefficient vectors (1, x, x², x³) modulo the quartic.
fn companion(a: i64, b: i64) -> Mat {
    [[0, 0, 0, -1], [1, 0, 0, a], [0, 1, 0, b], [0, 0, 1, a]]
}

/// Bᵢⱼ = p_|i−j|, the power sums of the four roots. As a form, uᵀBv is the sum
/// of u(r)·v(1/r) over the roots r. The roots are closed under r ↦ 1/r, so
/// multiplying both arguments by x keeps it.
fn form(a: i64, b: i64) -> Mat {
    let p = [4, a, a * a + 2 * b, a * a * a + 3 * a * b + 3 * a];
    from_fn(|i| from_fn(|j| p[i.abs_diff(j)]))
}

fn mul(x: &Mat, y: &Mat) -> Mat {
    from_fn(|i| from_fn(|j| (0..4).map(|k| x[i][k] * y[k][j]).sum()))
}

fn transpose(x: &Mat) -> Mat {
    from_fn(|i| from_fn(|j| x[j][i]))
}

/// The quadratic form u ↦ 2·uᵀXu as a symmetric matrix.
fn doubled(x: &Mat) -> Mat {
    from_fn(|i| from_fn(|j| x[i][j] + x[j][i]))
}

fn combine(x: &Mat, s: i64, y: &Mat, t: i64) -> Mat {
    from_fn(|i| from_fn(|j| s * x[i][j] + t * y[i][j]))
}

fn scaled(x: &Mat, s: i64) -> Mat {
    x.map(|row| row.map(|v| s * v))
}

/// Coefficients c₀…c₄ of det(tI − X) by Faddeev–LeVerrier; each division is exact.
fn characteristic(x: &Mat) -> [i64; 5] {
    let mut c = [0, 0, 0, 0, 1];
    let mut m = [[0; 4]; 4];
    for k in 1..=4 {
        m = mul(x, &m);
        for (i, row) in m.iter_mut().enumerate() {
            row[i] += c[5 - k];
        }
        let xm = mul(x, &m);
        let trace: i64 = (0..4).map(|i| xm[i][i]).sum();
        assert_eq!(trace % k as i64, 0);
        c[4 - k] = -trace / k as i64;
    }
    c
}

/// Positive eigenvalues of a nonsingular symmetric integer matrix. Its
/// characteristic polynomial has only real roots, so Descartes' count is exact.
fn positive_eigenvalues(x: &Mat) -> usize {
    let c = characteristic(x);
    assert_ne!(c[0], 0, "singular form");
    let signs: Vec<i64> = c.iter().map(|v| v.signum()).filter(|&s| s != 0).collect();
    signs.windows(2).filter(|w| w[0] != w[1]).count()
}

/// Gram constants of the null cone: on every u with uᵀBu = 0,
/// B(u, M²u) = a·B(u, Mu) and B(u, M³u) = (a² + b − 1)·B(u, Mu),
/// because the two differences are exact integer multiples of B.
fn null_cone_identities(a: i64, b: i64) -> bool {
    let (m, form) = (companion(a, b), form(a, b));
    let once = doubled(&mul(&form, &m));
    let twice = doubled(&mul(&form, &mul(&m, &m)));
    let thrice = doubled(&mul(&form, &mul(&m, &mul(&m, &m))));
    combine(&twice, 1, &once, -a) == scaled(&form, b)
        && combine(&thrice, 1, &once, -(a * a + b - 1)) == scaled(&form, a * (b + 2))
}

pub(super) fn cmul((a, b): Cx, (c, d): Cx) -> Cx {
    (a * c - b * d, a * d + b * c)
}

pub(super) fn cdiv((a, b): Cx, (c, d): Cx) -> Cx {
    let n = c * c + d * d;
    ((a * c + b * d) / n, (b * c - a * d) / n)
}

pub(super) fn csub((a, b): Cx, (c, d): Cx) -> Cx {
    (a - c, b - d)
}

/// C = (z₃ − z₁)(z₄ − z₂) / ((z₃ − z₂)(z₄ − z₁)).
fn cross_ratio([z1, z2, z3, z4]: [Cx; 4]) -> Cx {
    cdiv(
        cmul(csub(z3, z1), csub(z4, z2)),
        cmul(csub(z3, z2), csub(z4, z1)),
    )
}

/// The celestial sphere of B: B = L·D·Lᵀ in monomial order, Y = √|D|·Lᵀu,
/// time τ the one negative pivot, (x, y, z) the rest in order, and
/// ζ = (x + iy)/(τ − z). Swapping y for −y conjugates every reading.
struct Chart {
    lower: [[f64; 4]; 4],
    pivot: [f64; 4],
    time: usize,
}

impl Chart {
    fn new(form: &Mat) -> Self {
        let mut lower = [[0.0_f64; 4]; 4];
        let mut pivot = [0.0_f64; 4];
        for j in 0..4 {
            pivot[j] =
                form[j][j] as f64 - (0..j).map(|k| lower[j][k].powi(2) * pivot[k]).sum::<f64>();
            assert!(pivot[j].abs() > 1e-9, "leading minor vanishes");
            lower[j][j] = 1.0;
            for i in j + 1..4 {
                let known: f64 = (0..j).map(|k| lower[i][k] * lower[j][k] * pivot[k]).sum();
                lower[i][j] = (form[i][j] as f64 - known) / pivot[j];
            }
        }
        let negative: Vec<usize> = (0..4).filter(|&j| pivot[j] < 0.0).collect();
        assert_eq!(negative.len(), 1);
        Self {
            lower,
            pivot,
            time: negative[0],
        }
    }

    fn frame(&self, u: [f64; 4]) -> [f64; 4] {
        from_fn(|r| {
            self.pivot[r].abs().sqrt() * (r..4).map(|c| self.lower[c][r] * u[c]).sum::<f64>()
        })
    }

    /// The vector whose frame coordinates are (τ, x, y, z).
    fn vector(&self, [tau, x, y, z]: [f64; 4]) -> [f64; 4] {
        let mut space = [x, y, z].into_iter();
        let frame: [f64; 4] = from_fn(|r| {
            if r == self.time {
                tau
            } else {
                space.next().unwrap()
            }
        });
        let mut u = [0.0; 4];
        for r in (0..4).rev() {
            let w = frame[r] / self.pivot[r].abs().sqrt();
            u[r] = w - (r + 1..4).map(|c| self.lower[c][r] * u[c]).sum::<f64>();
        }
        u
    }

    fn point(&self, u: [f64; 4]) -> Cx {
        let y = self.frame(u);
        let space: Vec<f64> = (0..4).filter(|&r| r != self.time).map(|r| y[r]).collect();
        cdiv((space[0], space[1]), (y[self.time] - space[2], 0.0))
    }
}

/// Cross-ratios of consecutive four-tick windows along one null ray. The seed
/// (τ, x, y, z) = (1, 0.6, 0.8, 0) is null and on neither fixed ray.
fn windows(a: i64, b: i64, ticks: usize) -> Vec<Cx> {
    let (m, chart) = (companion(a, b), Chart::new(&form(a, b)));
    let mut u = chart.vector([1.0, 0.6, 0.8, 0.0]);
    let mut points = Vec::with_capacity(ticks);
    for _ in 0..ticks {
        points.push(chart.point(u));
        u = from_fn(|i| (0..4).map(|k| m[i][k] as f64 * u[k]).sum());
    }
    points
        .windows(4)
        .map(|w| cross_ratio([w[0], w[1], w[2], w[3]]))
        .collect()
}

/// x + yω in ℤ[ω], ω² = −1 − ω.
type Eisenstein = (i64, i64);

fn emul((a, b): Eisenstein, (c, d): Eisenstein) -> Eisenstein {
    (a * c - b * d, a * d + b * c - b * d)
}

fn eadd((a, b): Eisenstein, (c, d): Eisenstein) -> Eisenstein {
    (a + c, b + d)
}

type EMat = [[Eisenstein; 2]; 2];

fn emat_mul(x: &EMat, y: &EMat) -> EMat {
    from_fn(|i| from_fn(|j| eadd(emul(x[i][0], y[0][j]), emul(x[i][1], y[1][j]))))
}

fn edet(x: &EMat) -> Eisenstein {
    let (p, q) = (emul(x[0][0], x[1][1]), emul(x[0][1], x[1][0]));
    (p.0 - q.0, p.1 - q.1)
}

/// z ↦ (z + 1)/(ωz): determinant −ω, a unit of ℤ[ω].
const SCREW: EMat = [[(1, 0), (1, 0)], [(0, 1), (0, 0)]];

pub(super) fn print() {
    let (m, b1) = (companion(1, 1), form(1, 1));
    assert_eq!(mul(&mul(&transpose(&m), &b1), &m), b1);
    println!(
        "x⁴−x³−x²−x+1 keeps B = Toeplitz(4, 1, 3, 7) exactly: {} positive directions, \
         det B = {}.",
        positive_eigenvalues(&b1),
        characteristic(&b1)[0]
    );
    let all = salem_quartics(5);
    assert!(all.iter().all(|&(a, b)| null_cone_identities(a, b)));
    println!(
        "{} quartic Salem polynomials with 1 ≤ a ≤ 5: on every null ray, \
         B(u,M²u) = a·B(u,Mu) and B(u,M³u) = (a²+b−1)·B(u,Mu).",
        all.len()
    );
    println!("unit spin trace, a = 1 (window cross-ratio C in the stated chart):");
    println!(" b    stretch   turn      C                      C/(C−1) = tr²A");
    for b in 1..=3 {
        // y² − y − (b + 2) has roots (1 ± √(4b + 9))/2.
        let y = (1.0 + ((4 * b + 9) as f64).sqrt()) / 2.0;
        let low = 1.0 - y;
        let stretch = (y + (y * y - 4.0).sqrt()) / 2.0;
        let c = windows(1, b, 8)[0];
        let j = cdiv(c, csub(c, (1.0, 0.0)));
        println!(
            " {b}    {stretch:.7} {:.3}°  {:+.9}{:+.9}i  {:+.6}{:+.6}i",
            (low / 2.0).acos().to_degrees(),
            c.0,
            c.1,
            j.0,
            j.1
        );
    }
    let square = emat_mul(&SCREW, &SCREW);
    let lifted = square.map(|row| row.map(|x| emul(x, (-1, -1))));
    println!(
        "Eisenstein witness z ↦ (z+1)/(ωz): det {:?}, square times ω² has det {:?} and trace {:?} \
         (as x + yω).",
        edet(&SCREW),
        edet(&lifted),
        eadd(lifted[0][0], lifted[1][1])
    );
}

#[cfg(test)]
#[path = "screw/bundles.rs"]
mod bundles;

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT3: f64 = 1.732_050_807_568_877_2;

    #[test]
    fn the_shared_quartic_is_a_lorentz_map_of_an_integral_form() {
        let (m, form) = (companion(1, 1), form(1, 1));
        assert_eq!(
            form,
            [[4, 1, 3, 7], [1, 4, 1, 3], [3, 1, 4, 1], [7, 3, 1, 4]]
        );
        assert_eq!(mul(&mul(&transpose(&m), &form), &m), form);
        // Three positive directions and one negative: signature (3, 1).
        assert_eq!(positive_eigenvalues(&form), 3);
        assert_eq!(characteristic(&form)[0], -507);
        assert_eq!(-507, -3 * 13 * 13);
        // The rule's own polynomial: boost λ, 1/λ and turn e^{±iθ}.
        assert_eq!(characteristic(&m), [1, -1, -1, -1, 1]);
    }

    #[test]
    fn every_small_quartic_salem_clock_obeys_the_null_cone_trace_law() {
        let all = salem_quartics(5);
        assert_eq!(all.len(), 46);
        assert_eq!(&all[..3], &[(1, 1), (1, 2), (1, 3)]);
        for &(a, b) in &all {
            let (m, form) = (companion(a, b), form(a, b));
            assert_eq!(mul(&mul(&transpose(&m), &form), &m), form, "({a},{b})");
            assert_eq!(positive_eigenvalues(&form), 3, "({a},{b})");
            assert!(null_cone_identities(a, b), "({a},{b})");
        }
    }

    #[test]
    fn det_form_has_the_square_class_of_the_trace_field() {
        let squarefree = |n: i64| {
            let (mut n, mut out) = (n, 1);
            let mut f = 2;
            while f * f <= n.abs() {
                while n % (f * f) == 0 {
                    n /= f * f;
                }
                if n % f == 0 {
                    out *= f;
                    n /= f;
                }
                f += 1;
            }
            out * n
        };
        for (a, b) in salem_quartics(5) {
            let field = (2 - b) * (2 - b) - 4 * a * a;
            assert_eq!(
                squarefree(characteristic(&form(a, b))[0]),
                squarefree(field),
                "({a},{b})"
            );
        }
    }

    #[test]
    fn four_ticks_of_the_shared_quartic_are_equianharmonic() {
        let ticks = windows(1, 1, 12);
        // Every window reads e^{−iπ/3} in this chart; its mirror reads e^{iπ/3}.
        for c in &ticks {
            assert!(
                (c.0 - 0.5).abs() < 1e-9 && (c.1 + ROOT3 / 2.0).abs() < 1e-9,
                "{c:?}"
            );
        }
        // tr²A = C/(C−1) is the root e^{iπ/3} = 1 + ω of Φ6, the class of SCREW.
        let j = cdiv(ticks[0], csub(ticks[0], (1.0, 0.0)));
        assert!((j.0 - 0.5).abs() < 1e-9 && (j.1 - ROOT3 / 2.0).abs() < 1e-9);
        // The seed is on neither fixed ray: consecutive points differ.
        let chart = Chart::new(&form(1, 1));
        let seed = chart.vector([1.0, 0.6, 0.8, 0.0]);
        let next: [f64; 4] =
            from_fn(|i| (0..4).map(|k| companion(1, 1)[i][k] as f64 * seed[k]).sum());
        let gap = csub(chart.point(next), chart.point(seed));
        assert!(gap.0.hypot(gap.1) > 1e-3);
    }

    #[test]
    fn the_other_unit_trace_clocks_draw_other_windows() {
        for b in 2..=3 {
            for c in windows(1, b, 12) {
                // a = 1 gives Re C = 1/2 and |C|² = |1 − C|² = 1/b.
                assert!((c.0 - 0.5).abs() < 1e-9, "b={b} {c:?}");
                assert!(
                    (c.0 * c.0 + c.1 * c.1 - 1.0 / b as f64).abs() < 1e-9,
                    "b={b} {c:?}"
                );
                let j = cdiv(c, csub(c, (1.0, 0.0)));
                let residual = eval_law(j, (2 - b) as f64);
                assert!(residual.0.hypot(residual.1) < 1e-9, "b={b} {j:?}");
            }
        }
    }

    /// z² − (2 − b)z + 1 at a = 1.
    fn eval_law(z: Cx, linear: f64) -> Cx {
        let square = cmul(z, z);
        (square.0 - linear * z.0 + 1.0, square.1 - linear * z.1)
    }

    #[test]
    fn the_screw_class_lies_in_the_extended_eisenstein_bianchi_group() {
        // det −ω is a unit, and tr²/det = 1/(−ω) = −ω² = 1 + ω.
        assert_eq!(edet(&SCREW), (0, -1));
        assert_eq!(emul((0, -1), (1, 1)), (1, 0));
        // 1 + ω is a root of Φ6 = z² − z + 1: the shared quartic's tr²A.
        let z = (1, 1);
        assert_eq!(eadd(eadd(emul(z, z), (-1, -1)), (1, 0)), (0, 0));
        // Square times ω² = −1 − ω lies in SL(2, ℤ[ω]) with trace 1 − ω.
        let lifted = emat_mul(&SCREW, &SCREW).map(|row| row.map(|x| emul(x, (-1, -1))));
        assert_eq!(edet(&lifted), (1, 0));
        assert_eq!(eadd(lifted[0][0], lifted[1][1]), (1, -1));
        // No unit u of ℤ[ω] has u² a root of Φ6, so the lift itself, of trace
        // modulus one, is not conjugate into PSL(2, ℤ[ω]).
        let units = [(1, 0), (-1, 0), (0, 1), (0, -1), (-1, -1), (1, 1)];
        for u in units {
            let s = emul(u, u);
            assert_ne!(
                eadd(eadd(emul(s, s), (-s.0, -s.1)), (1, 0)),
                (0, 0),
                "{u:?}"
            );
        }
    }
}

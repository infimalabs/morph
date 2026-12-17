//! The identities sheet's rational displays, decided in their free variables.
//!
//! Each check computes both sides of a display exactly at the points of a grid.
//! Beside each value it carries, per variable, a bound on the degrees of the
//! numerator and the denominator of the expression as written. Over a common
//! denominator, `left - right` has a numerator polynomial within the bound
//! carried by the difference, and that denominator is nonzero wherever no
//! division met zero. The numerator then vanishes at every grid point, so one
//! more point than a bound on its degree in each variable makes it the zero
//! polynomial. Every check states that bound and asserts the carried one stays
//! within it.
//! For a radical w, keep w free and factor the cleared gap by its defining
//! polynomial. This proves the identity on the stated branch without rounding
//! or squaring away a sign. A variable exponent such as `x^a` becomes a free
//! variable once each geometric sum is closed by `x − 1`.
//! Replay: `cargo test --locked --offline --test sheet_interpolation`.
use std::ops::{Add, Div, Mul, Neg, Sub};

/// A reduced fraction with a positive denominator.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Q(i128, i128);

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.abs()
}

fn wide(a: i128, b: i128) -> i128 {
    a.checked_mul(b).expect("the product fits in i128")
}

impl Q {
    fn new(n: i128, d: i128) -> Q {
        assert_ne!(d, 0, "a division met zero");
        let g = gcd(n, d) * d.signum();
        Q(n / g, d / g)
    }
}

/// A value at a grid point and, per variable, degree bounds for the
/// numerator (`top`) and denominator (`bottom`) of the expression behind it.
#[derive(Clone, Copy, Debug)]
struct E {
    at: Q,
    top: [u32; 4],
    bottom: [u32; 4],
}

fn c(n: i128) -> E {
    frac(n, 1)
}

fn frac(n: i128, d: i128) -> E {
    E {
        at: Q::new(n, d),
        top: [0; 4],
        bottom: [0; 4],
    }
}

fn plus(a: [u32; 4], b: [u32; 4]) -> [u32; 4] {
    std::array::from_fn(|i| a[i] + b[i])
}

impl Add for E {
    type Output = E;
    fn add(self, b: E) -> E {
        let Q(n, d) = self.at;
        let n = wide(n, b.at.1)
            .checked_add(wide(b.at.0, d))
            .expect("the sum fits in i128");
        let [x, y] = [plus(self.top, b.bottom), plus(b.top, self.bottom)];
        E {
            at: Q::new(n, wide(d, b.at.1)),
            top: std::array::from_fn(|i| x[i].max(y[i])),
            bottom: plus(self.bottom, b.bottom),
        }
    }
}

impl Neg for E {
    type Output = E;
    fn neg(self) -> E {
        E {
            at: Q(-self.at.0, self.at.1),
            ..self
        }
    }
}

impl Sub for E {
    type Output = E;
    fn sub(self, b: E) -> E {
        self + -b
    }
}

impl Mul for E {
    type Output = E;
    fn mul(self, b: E) -> E {
        E {
            at: Q::new(wide(self.at.0, b.at.0), wide(self.at.1, b.at.1)),
            top: plus(self.top, b.top),
            bottom: plus(self.bottom, b.bottom),
        }
    }
}

impl Div for E {
    type Output = E;
    fn div(self, b: E) -> E {
        E {
            at: Q::new(wide(self.at.0, b.at.1), wide(self.at.1, b.at.0)),
            top: plus(self.top, b.bottom),
            bottom: plus(self.bottom, b.top),
        }
    }
}

impl E {
    fn pow(self, k: u32) -> E {
        (0..k).fold(c(1), |power, _| power * self)
    }
}

/// A polynomial from its coefficients, lowest power first.
fn horner(coefficients: &[E], x: E) -> E {
    let (&lead, rest) = coefficients.split_last().expect("a coefficient");
    rest.iter().rev().fold(lead, |sum, &k| sum * x + k)
}

fn derivative(coefficients: &[E]) -> Vec<E> {
    coefficients
        .iter()
        .enumerate()
        .skip(1)
        .map(|(i, &k)| c(i as i128) * k)
        .collect()
}

/// `L_{a,b}(x) = x³ + ax² + bx − 1`, the signed family.
fn law(a: E, b: E) -> [E; 4] {
    [c(-1), b, a, c(1)]
}

fn l(a: E, b: E, x: E) -> E {
    horner(&law(a, b), x)
}

/// `F_q = L_{0,−q}` forward and `R_q = L_{q,0}` reciprocal.
fn forward(q: E, x: E) -> E {
    l(c(0), -q, x)
}

fn reciprocal(q: E, x: E) -> E {
    l(q, c(0), x)
}

/// The ticks `N_q = x − F_q/m_F` and `D_q = x − R_q/m_R`.
fn newton(q: E, x: E) -> E {
    x - forward(q, x) / (c(3) * x.pow(2) - q)
}

fn mirror(q: E, x: E) -> E {
    x - reciprocal(q, x) / (x * (c(3) * x + c(2) * q))
}

/// Distinct nodes. Primes other than 3 keep the sheet's denominators, such as
/// `3x² − q`, `3 − q`, `3 − qz²` and `x(3x + 2q)`, away from zero at every grid
/// point; a division that met zero would fail the check.
const NODES: [i128; 18] = [
    2, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67,
];

/// Decides `left = right` from `degrees[v] + 1` nodes in each variable `v`.
fn decide<const V: usize>(display: &str, degrees: [u32; V], sides: impl Fn([E; V]) -> [E; 2]) {
    assert!(V <= 4);
    let count: usize = degrees.iter().map(|&d| d as usize + 1).product();
    for index in 0..count {
        let mut rest = index;
        let point: [E; V] = std::array::from_fn(|v| {
            let nodes = degrees[v] as usize + 1;
            let node = NODES[rest % nodes];
            rest /= nodes;
            let mut top = [0; 4];
            top[v] = 1;
            E {
                at: Q(node, 1),
                top,
                bottom: [0; 4],
            }
        });
        let [left, right] = sides(point);
        assert_eq!(
            left.at,
            right.at,
            "{display} at {:?}",
            point.map(|p| p.at.0)
        );
        let gap = left - right;
        for (v, (&carried, &stated)) in gap.top.iter().zip(&degrees).enumerate() {
            assert!(
                carried <= stated,
                "{display}: degree {carried} in variable {v}"
            );
        }
    }
}

fn equal(display: &str, value: E, expected: Q) {
    assert_eq!(value.at, expected, "{display}");
}

fn mirror_slope(q: E, x: E) -> E {
    x * (c(3) * x + c(2) * q)
}

fn reciprocal_sum(x: E) -> E {
    x + c(1) / x
}

fn fold(a: E, b: E) -> [E; 4] {
    let constant = -((a + c(1)).pow(2) + (c(1) - b).pow(2));
    [constant, -a * b - a + b - c(3), a - b, c(1)]
}

fn hessian(a: E, b: E) -> [E; 3] {
    [b.pow(2) + c(3) * a, c(9) + a * b, a.pow(2) - c(3) * b]
}

fn slope(a: E, b: E, x: E) -> E {
    horner(&derivative(&law(a, b)), x)
}

#[test]
fn the_sheets_rational_displays_hold_in_their_free_variables() {
    check_stations();
    check_reset_collisions();
    check_shared_landings();
    check_paired_ticks();
    check_inverse_landings();
    check_tick_transport();
    check_trace_cubics();
    check_hessian();
    check_laguerre();
    check_short_arms();
}

fn check_stations() {
    // Read a reciprocal station at the same charge.
    decide("R_q(x) = −x³F_q(1/x) = L_{q,0}(x)", [1, 6], |[q, x]| {
        [-x.pow(3) * forward(q, c(1) / x), reciprocal(q, x)]
    });
    let rest = |r: E| r.pow(2) - c(1) / r;
    decide("F_q(r) = 0 at q = r² − 1/r", [4], |[r]| {
        [forward(rest(r), r), c(0)]
    });
    decide("R_q(1/r) = 0 at q = r² − 1/r", [4], |[r]| {
        [reciprocal(rest(r), c(1) / r), c(0)]
    });

    // Take one Newton step toward a held rest.
    decide(
        "N_q(x) = x − F_q(x)/m_F = (2x³+1)/m_F",
        [2, 5],
        |[q, x]| {
            [
                newton(q, x),
                (c(2) * x.pow(3) + c(1)) / (c(3) * x.pow(2) - q),
            ]
        },
    );
    decide(
        "m_F[N_q(x) − r] = (x−r)²(2x+r) at F_q(r) = 0",
        [8, 5],
        |[r, x]| {
            let q = rest(r);
            [
                (c(3) * x.pow(2) - q) * (newton(q, x) - r),
                (x - r).pow(2) * (c(2) * x + r),
            ]
        },
    );

    // Drive a mirror station or read the reciprocal tick.
    decide(
        "D_q(x) = x − R_q(x)/m_R = (2x³+qx²+1)/m_R",
        [2, 5],
        |[q, x]| {
            let m = x * (c(3) * x + c(2) * q);
            [mirror(q, x), (c(2) * x.pow(3) + q * x.pow(2) + c(1)) / m]
        },
    );
    let tick = |q: E, z: E| c(1) / newton(q, c(1) / z);
    decide(
        "C_q(z) = 1/N_q(1/z) = (3z − qz³)/(2 + z³)",
        [2, 9],
        |[q, z]| [tick(q, z), (c(3) * z - q * z.pow(3)) / (c(2) + z.pow(3))],
    );
    equal("D_{−1}(1) = 2", mirror(c(-1), c(1)), Q(2, 1));
    equal("D_{−2}(1) = −1", mirror(c(-2), c(1)), Q(-1, 1));
    equal("C_{−1}(1) = 4/3", tick(c(-1), c(1)), Q(4, 3));
    equal("C_{−2}(1) = 5/3", tick(c(-2), c(1)), Q(5, 3));
}

fn check_reset_collisions() {
    // Name an unknown native law from two resets.
    let k = |x: E| c(2) * x.pow(3) + c(1);
    let s = |x: E| x.pow(4) + c(2) * x;
    decide(
        "(N_q(x) − D_p(x))(3x²−q)x(3x+2p) = p(s+qx²) + qk",
        [9, 2, 2],
        |[x, p, q]| {
            let cleared = (c(3) * x.pow(2) - q) * x * (c(3) * x + c(2) * p);
            [
                (newton(q, x) - mirror(p, x)) * cleared,
                p * (s(x) + q * x.pow(2)) + q * k(x),
            ]
        },
    );
    // Both resets collide when both right sides above vanish. Their
    // combination below then makes `q` times the display's difference zero.
    let collision = |x: E, p: E, q: E| p * (s(x) + q * x.pow(2)) + q * k(x);
    decide(
        "collision of two resets, eliminating p",
        [4, 4, 1, 2],
        |[x1, x2, p, q]| {
            let [one, two] = [collision(x1, p, q), collision(x2, p, q)];
            let (k1, k2, s1, s2) = (k(x1), k(x2), s(x1), s(x2));
            [
                (s1 + q * x1.pow(2)) * two - (s2 + q * x2.pow(2)) * one,
                q * (k2 * s1 - k1 * s2 - q * (k1 * x2.pow(2) - k2 * x1.pow(2))),
            ]
        },
    );
    decide(
        "k₁/(9x₁⁴)·(−s₂/(9x₂⁴)) − k₂/(9x₂⁴)·(−s₁/(9x₁⁴))",
        [12, 12],
        |[x1, x2]| {
            let (k1, k2, s1, s2) = (k(x1), k(x2), s(x1), s(x2));
            let [w1, w2] = [c(9) * x1.pow(4), c(9) * x2.pow(4)];
            [
                k1 / w1 * (-s2 / w2) - k2 / w2 * (-s1 / w1),
                (k2 * s1 - k1 * s2) / (c(81) * x1.pow(4) * x2.pow(4)),
            ]
        },
    );
    let charge = |x1: E, x2: E| {
        let (k1, k2, s1, s2) = (k(x1), k(x2), s(x1), s(x2));
        (k2 * s1 - k1 * s2) / (k1 * x2.pow(2) - k2 * x1.pow(2))
    };
    equal("q* = 379/67 at (2, 3)", charge(c(2), c(3)), Q(379, 67));
    let q = charge(c(1), c(2));
    let p = -q * k(c(1)) / (s(c(1)) + q);
    equal("q* = 9/5 at (1, 2)", q, Q(9, 5));
    equal("p* = −9/8 at (1, 2)", p, Q(-9, 8));
    for x in [c(1), c(2)] {
        equal("both resets collide", newton(q, x) - mirror(p, x), Q(0, 1));
    }
}

fn check_shared_landings() {
    // Find a shared landing at known charge.
    decide(
        "N_q(x) − D_q(x) = qx²[(u+1)² + q − 3]/(m_F m_R)",
        [4, 11],
        |[q, x]| {
            let ms = (c(3) * x.pow(2) - q) * x * (c(3) * x + c(2) * q);
            [
                newton(q, x) - mirror(q, x),
                q * x.pow(2) * ((reciprocal_sum(x) + c(1)).pow(2) + q - c(3)) / ms,
            ]
        },
    );
    let landing = |x: E| c(3) - (reciprocal_sum(x) + c(1)).pow(2);
    decide("N_q(x) = x²/(2x+1) at q = 3 − (u+1)²", [8], |[x]| {
        [newton(landing(x), x), x.pow(2) / (c(2) * x + c(1))]
    });
    decide("D_q(x) = x²/(2x+1) at q = 3 − (u+1)²", [9], |[x]| {
        [mirror(landing(x), x), x.pow(2) / (c(2) * x + c(1))]
    });
    equal("N_2(−1) = −1", newton(c(2), c(-1)), Q(-1, 1));
    equal("D_2(−1) = −1", mirror(c(2), c(-1)), Q(-1, 1));
    decide("N_0(x) = D_0(x)", [5], |[x]| {
        [newton(c(0), x), mirror(c(0), x)]
    });

    // Balance two residuals at a repeated root.
    let half = |q: E, x: E| frac(1, 2) * (forward(q, x) + reciprocal(q, x));
    decide(
        "½(F_q + R_q) = (x−1)[x² + (1+q/2)x + 1]",
        [1, 3],
        |[q, x]| {
            [
                half(q, x),
                (x - c(1)) * (x.pow(2) + (c(1) + q / c(2)) * x + c(1)),
            ]
        },
    );
    decide("H_2(x) = (x−1)(x+1)²", [3], |[x]| {
        [half(c(2), x), (x - c(1)) * (x + c(1)).pow(2)]
    });
}

fn check_paired_ticks() {
    // Multiply two landings or keep their labels.
    decide(
        "N_q(x)·D_q(1/x) − 1 = 2F_q(x)²/(x(3x²−q)(3+2qx))",
        [4, 13],
        |[q, x]| {
            let cleared = x * (c(3) * x.pow(2) - q) * (c(3) + c(2) * q * x);
            [
                newton(q, x) * mirror(q, c(1) / x) - c(1),
                c(2) * forward(q, x).pow(2) / cleared,
            ]
        },
    );
    for (q, a, b) in [(c(1), Q(3, 2), Q(4, 5)), (frac(-3, 4), Q(4, 5), Q(3, 2))] {
        equal("A at x = 1", newton(q, c(1)), a);
        equal("B at x = 1", mirror(q, c(1)), b);
        equal(
            "P = 6/5 at x = 1",
            newton(q, c(1)) * mirror(q, c(1)),
            Q(6, 5),
        );
    }
    decide("q = 3 − 3/A at x = 1", [2], |[q]| {
        [c(3) - c(3) / newton(q, c(1)), q]
    });

    // Return to unity. At w = √15, a > 1 and q > 0; for b > 1 the
    // second charge lies in (−3/2, 0). Neither trip meets a pole.
    let first_charge = |a: E| c(3) - c(3) / a;
    let second_charge = |b: E| c(3) * (c(1) - b) / (c(2) * b - c(1));
    decide("N_q(1) = a", [3], |[a]| [newton(first_charge(a), c(1)), a]);
    decide("D_q(a) = 1 modulo w² − 15", [8], |[w]| {
        let a = (w - c(1)) / c(2);
        let q = first_charge(a);
        [
            mirror_slope(q, a) * (mirror(q, a) - c(1)),
            (w.pow(2) - c(15)) * (a - c(1)) / c(2),
        ]
    });
    decide("D_q(1) = b", [3], |[b]| [mirror(second_charge(b), c(1)), b]);
    decide("N_q(b) = 1 modulo 4b³ − 4b² − b − 2", [9], |[b]| {
        let q = second_charge(b);
        let m = c(3) * b.pow(2) - q;
        let cubic = c(4) * b.pow(3) - c(4) * b.pow(2) - b - c(2);
        [
            (c(2) * b - c(1)) * m * (newton(q, b) - c(1)),
            cubic * (b - c(1)),
        ]
    });
}

fn check_inverse_landings() {
    // List possible starts of a known tick.
    decide(
        "m_F(N_q(x) − y) = 2x³ − 3yx² + 1 + qy",
        [2, 5, 1],
        |[q, x, y]| {
            let m = c(3) * x.pow(2) - q;
            [
                m * (newton(q, x) - y),
                c(2) * x.pow(3) - c(3) * y * x.pow(2) + c(1) + q * y,
            ]
        },
    );
    decide(
        "m_R(D_q(x) − y) = 2x³ + (q−3y)x² − 2qyx + 1",
        [2, 5, 1],
        |[q, x, y]| {
            let m = x * (c(3) * x + c(2) * q);
            let right = c(2) * x.pow(3) + (q - c(3) * y) * x.pow(2) - c(2) * q * y * x + c(1);
            [m * (mirror(q, x) - y), right]
        },
    );

    // Factor the entire landing cubic, not just three evaluations. For
    // w = √33 > 5 the outer roots straddle 0 and 1, avoiding both 0 and 2/3.
    decide("all starts of D_{−1}(x) = 2", [3, 2], |[x, w]| {
        let cubic = c(2) * x.pow(3) - c(7) * x.pow(2) + c(4) * x + c(1);
        let factors = (x - (c(5) - w) / c(4)) * (x - (c(5) + w) / c(4));
        [
            cubic - c(2) * (x - c(1)) * factors,
            (w.pow(2) - c(33)) * (x - c(1)) / c(8),
        ]
    });
}

fn check_tick_transport() {
    // Change origin and scale. The positive scales on the sheet have
    // nonzero cubes. The slope identities transport the excluded poles.
    let reduce = |q: E, h: E| q.pow(2) / (c(3) * h.pow(2));
    let t = |q: E, h: E, x: E| -q / c(3) + h * x;
    let h_gap = |q: E, h: E| h.pow(3) + frac(2, 27) * q.pow(3) - c(1);
    decide("R_q(T) − h³F_Q", [3, 5, 3], |[q, h, x]| {
        let gap = reciprocal(q, t(q, h, x)) - h.pow(3) * forward(reduce(q, h), x);
        [gap, h_gap(q, h)]
    });
    decide("R'_q(T) = h²F'_Q", [2, 4, 2], |[q, h, x]| {
        [
            mirror_slope(q, t(q, h, x)),
            h.pow(2) * (c(3) * x.pow(2) - reduce(q, h)),
        ]
    });
    decide("D_q(T) − T(N_Q)", [7, 9, 7], |[q, h, x]| {
        let y = t(q, h, x);
        let gap = mirror(q, y) - t(q, h, newton(reduce(q, h), x));
        [mirror_slope(q, y) * gap, -h_gap(q, h)]
    });
    let shift = |q: E, k: E, z: E| k * (z + frac(2, 3) * q);
    let k_gap = |q: E, k: E| k.pow(3) * (c(1) - frac(4, 27) * q.pow(3)) - c(1);
    decide("R_{−kq}(B) − k³R_q", [3, 3, 3], |[q, k, z]| {
        let gap = reciprocal(-k * q, shift(q, k, z)) - k.pow(3) * reciprocal(q, z);
        [gap, k_gap(q, k)]
    });
    decide("R'_{−kq}(B) = k²R'_q", [2, 2, 2], |[q, k, z]| {
        [
            mirror_slope(-k * q, shift(q, k, z)),
            k.pow(2) * mirror_slope(q, z),
        ]
    });
    decide("D_{−kq}(B) − B(D_q)", [6, 5, 7], |[q, k, z]| {
        let y = shift(q, k, z);
        let gap = mirror(-k * q, y) - shift(q, k, mirror(q, z));
        [mirror_slope(-k * q, y) * gap, -k_gap(q, k)]
    });
    // At the positive endpoint q = 6/∛59, k = ∛59/3 gives −kq = −2.
    decide("reciprocal pairing edge", [6], |[w]| {
        [k_gap(c(6) / w, w / c(3)), (w.pow(3) - c(59)) / c(27)]
    });
}

fn check_trace_cubics() {
    // Close the dual pump laws into one trace cubic.
    let trace = |q: E| [-(q.pow(2) + c(2) * q + c(2)), -(q + c(3)), q, c(1)];
    decide("F_q(x)R_q(x) = x³T_q(x + 1/x)", [2, 9], |[q, x]| {
        [
            forward(q, x) * reciprocal(q, x),
            x.pow(3) * horner(&trace(q), reciprocal_sum(x)),
        ]
    });
    decide(
        "[X:Z] ↦ [2X³+Z³ : 3X²Z − qZ³] fixes [1:0]",
        [1],
        |[q]| {
            let (big, zero) = (c(1), c(0));
            let image = [
                c(2) * big.pow(3) + zero.pow(3),
                c(3) * big.pow(2) * zero - q * zero.pow(3),
            ];
            assert_ne!(image[0].at, Q(0, 1));
            [image[1], c(0)]
        },
    );

    // Fold a cubic with its reversal.
    decide(
        "x³L_{a,b}(1/x) = −L_{−b,−a}(x)",
        [1, 1, 6],
        |[a, b, x]| [x.pow(3) * l(a, b, c(1) / x), -l(-b, -a, x)],
    );
    decide(
        "L_{a,b}L_{−b,−a} = x³T(x + 1/x)",
        [2, 2, 9],
        |[a, b, x]| {
            [
                l(a, b, x) * l(-b, -a, x),
                x.pow(3) * horner(&fold(a, b), reciprocal_sum(x)),
            ]
        },
    );
    decide("T(2) = −(a+b)²", [2, 2], |[a, b]| {
        [horner(&fold(a, b), c(2)), -(a + b).pow(2)]
    });
    decide("T'(2) = (a+3)(3−b)", [1, 1], |[a, b]| {
        [
            horner(&derivative(&fold(a, b)), c(2)),
            (a + c(3)) * (c(3) - b),
        ]
    });
    decide("T(−2) = −(a−b−2)²", [2, 2], |[a, b]| {
        [horner(&fold(a, b), c(-2)), -(a - b - c(2)).pow(2)]
    });
    decide(
        "L_{a,−a}(x) = (x−1)(x² + (a+1)x + 1)",
        [1, 3],
        |[a, x]| [l(a, -a, x), (x - c(1)) * (x.pow(2) + (a + c(1)) * x + c(1))],
    );
    decide("T = (y−2)(y+a+1)² at b = −a", [2, 3], |[a, y]| {
        [horner(&fold(a, -a), y), (y - c(2)) * (y + a + c(1)).pow(2)]
    });
}

fn check_hessian() {
    // Read the cubic through its Hessian.
    let bend = |a: E, b: E, x: E| horner(&derivative(&derivative(&law(a, b))), x);
    decide("4L'² − 6LL'' = 4H", [2, 2, 4], |[a, b, x]| {
        let left = c(4) * slope(a, b, x).pow(2) - c(6) * l(a, b, x) * bend(a, b, x);
        [left, c(4) * horner(&hessian(a, b), x)]
    });
    decide(
        "x²H_{a,b}(1/x) = H_{−b,−a}(x)",
        [2, 2, 4],
        |[a, b, x]| {
            [
                x.pow(2) * horner(&hessian(a, b), c(1) / x),
                horner(&hessian(-b, -a), x),
            ]
        },
    );
    decide("H(r) = L'(r)² at L(r) = 0", [2, 10], |[a, r]| {
        let b = (c(1) - r.pow(3) - a * r.pow(2)) / r;
        assert_eq!(l(a, b, r).at, Q(0, 1));
        [horner(&hessian(a, b), r), slope(a, b, r).pow(2)]
    });
    decide("H(1) = P² − PQ + Q²", [2, 2], |[a, b]| {
        let (p, q) = (a + c(3), c(3) - b);
        [horner(&hessian(a, b), c(1)), p.pow(2) - p * q + q.pow(2)]
    });
    // `x² + x + 1` is not the zero polynomial, so the left side vanishes
    // identically exactly when `a − b = 3`.
    decide(
        "(1+x)³L(−1/(1+x)) + L(x) = (a−b−3)(x²+x+1)",
        [1, 1, 6],
        |[a, b, x]| {
            let turned = (c(1) + x).pow(3) * l(a, b, -c(1) / (c(1) + x));
            [turned + l(a, b, x), (a - b - c(3)) * (x.pow(2) + x + c(1))]
        },
    );
    decide(
        "H = (a²−3a+9)(x²+x+1) at a − b = 3",
        [2, 2],
        |[a, x]| {
            let hessian = horner(&hessian(a, a - c(3)), x);
            [
                hessian,
                (a.pow(2) - c(3) * a + c(9)) * (x.pow(2) + x + c(1)),
            ]
        },
    );
    decide("H(1) = T'(2) − T(2)", [2, 2], |[a, b]| {
        let tick = horner(&derivative(&fold(a, b)), c(2)) - horner(&fold(a, b), c(2));
        [horner(&hessian(a, b), c(1)), tick]
    });
}

fn check_laguerre() {
    // Fixed-plus Laguerre. For x > 0 the nonnegative root w transports
    // to w/x. The tick is n/d; reversal swaps the pair up to x² even for
    // free w. Applying the same involution twice gives the other equality.
    let d = |a: E, b: E, x: E, w: E| slope(a, b, x) + c(2) * w;
    let n = |a: E, b: E, x: E, w: E| x * d(a, b, x, w) - c(3) * l(a, b, x);
    decide("transport w² − H", [2, 2, 6, 2], |[a, b, x, w]| {
        let reversed = horner(&hessian(-b, -a), c(1) / x);
        [
            x.pow(2) * ((w / x).pow(2) - reversed),
            w.pow(2) - horner(&hessian(a, b), x),
        ]
    });
    decide("x²d*(1/x,w/x) = n(x,w)", [1, 1, 6, 1], |[a, b, x, w]| {
        [x.pow(2) * d(-b, -a, c(1) / x, w / x), n(a, b, x, w)]
    });
    decide("Λ(1) is the unity square", [3, 3, 3], |[a, b, r]| {
        let (p, q) = (a + c(3), c(3) - b);
        let root_gap = r.pow(2) - (p.pow(2) - p * q + q.pow(2));
        let top = n(a, b, c(1), r);
        let square = (c(2) * q - p + c(2) * r).pow(2);
        [
            top * (p + q + r).pow(2) - d(a, b, c(1), r) * square,
            -c(3) * top * root_gap,
        ]
    });
}

fn check_short_arms() {
    // Grow golden into plastic: the fixed laws.
    let plastic = |x: E| x.pow(3) - x - c(1);
    decide("x⁴ − R = (x−1)F", [4], |[x]| {
        [
            x.pow(4) - (x.pow(3) + x.pow(2) - c(1)),
            (x - c(1)) * plastic(x),
        ]
    });
    decide("(x−1)(x³−x−1) = x²(x²−x−1) + 1", [4], |[x]| {
        [
            (x - c(1)) * plastic(x),
            x.pow(2) * (x.pow(2) - x - c(1)) + c(1),
        ]
    });

    // Grow golden into plastic: the short-arm laws for every arm, with
    // `xa = x^a` and `xb = x^b` free. Then `(x−1)³C` is affine in each of
    // `x^a`, `x^b` and `x^r`, as the leaf recursion makes `C` itself.
    let sum = |x: E, power: E| (power - c(1)) / (x - c(1));
    let knacci = |x: E, xa: E| x * xa - sum(x, x * xa);
    let short = |x: E, xa: E, xb: E| (xb * knacci(x, xa) + sum(x, xa)) / (x - c(1));
    decide(
        "(x−1)P = x^b M_{a+1} + 1 + … + x^{a−1} gives (x−1)²P = x^{a+b+2} − 2x^{a+b+1} + x^a + x^b − 1",
        [5, 1, 1],
        |[x, xa, xb]| {
            [
                (x - c(1)).pow(2) * short(x, xa, xb),
                x.pow(2) * xa * xb - c(2) * x * xa * xb + xa + xb - c(1),
            ]
        },
    );
    decide(
        "(x−1)² x^{a+b} P(1/x) = 1 − 2x + x²(x^a + x^b − x^{a+b})",
        [7, 4, 2],
        |[x, xa, xb]| {
            let one = c(1);
            [
                (x - one).pow(2) * xa * xb * short(one / x, one / xa, one / xb),
                one - c(2) * x + x.pow(2) * (xa + xb - xa * xb),
            ]
        },
    );
}

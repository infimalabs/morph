//! FRAME.NULL: the null-chart coefficient α=a/2+(9a+6b)√69/138 of X=ah+bk,
//! enclosed with a b-bit square-root bracket. Division by α is refused unless
//! the enclosure excludes zero. The tests also check, exactly over ℚ(√69)[ρ],
//! that the null pair is the plastic law's Hessian pair and Cardano's two cube
//! roots of ρ.
use crate::exact::{Q, int};

/// `276·2^bits·α` lies in the returned closed integer interval, using
/// `n/2^bits ≤ √69 < (n+1)/2^bits` with `n = ⌊√(69·4^bits)⌋`.
fn alpha_enclosure([a, b]: [i128; 2], bits: u32) -> (i128, i128) {
    let n = (69_u128 << (2 * bits)).isqrt() as i128;
    let (base, c) = ((138 * a) << bits, 2 * (9 * a + 6 * b));
    let (x, y) = (base + c * n, base + c * (n + 1));
    (x.min(y), x.max(y))
}

fn separates(x: [i128; 2], bits: u32) -> bool {
    let (lo, hi) = alpha_enclosure(x, bits);
    lo > 0 || hi < 0
}

#[test]
fn the_bracket_is_tight() {
    for bits in [0, 8, 32] {
        let n = (69_u128 << (2 * bits)).isqrt();
        assert!(n * n <= 69 << (2 * bits) && (n + 1) * (n + 1) > 69 << (2 * bits));
    }
}

#[test]
fn a_near_null_vector_needs_more_precision_to_divide() {
    let x = [17, -49];
    assert!(!separates(x, 0), "zero fractional bits must refuse");
    assert!(separates(x, 32), "32 fractional bits separate α from zero");
    // α is small but positive: 17/2 − 141√69/138 ≈ 0.0128.
    let (lo, hi) = alpha_enclosure(x, 32);
    assert!(lo > 0 && hi > lo);
}

#[test]
fn basis_vectors_divide_at_any_precision() {
    for x in [[1, 0], [0, 1]] {
        assert!(separates(x, 0));
    }
}

/// a + b√69.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Root69(Q, Q);

impl Root69 {
    fn add(self, o: Self) -> Self {
        Self(self.0 + o.0, self.1 + o.1)
    }
    fn mul(self, o: Self) -> Self {
        Self(
            self.0 * o.0 + int(69) * self.1 * o.1,
            self.0 * o.1 + self.1 * o.0,
        )
    }
    fn conjugate(self) -> Self {
        Self(self.0, int(0) - self.1)
    }
}

fn rational(n: i128, d: i128) -> Root69 {
    Root69(Q::new(n, d), int(0))
}

/// c₀ + c₁ρ + c₂ρ² with ρ³ = ρ + 1.
type Cubic = [Root69; 3];

fn times(a: Cubic, b: Cubic) -> Cubic {
    let mut c = [rational(0, 1); 5];
    for i in 0..3 {
        for j in 0..3 {
            c[i + j] = c[i + j].add(a[i].mul(b[j]));
        }
    }
    // ρ⁴ = ρ² + ρ, then ρ³ = ρ + 1.
    for d in [4, 3] {
        c[d - 2] = c[d - 2].add(c[d]);
        c[d - 3] = c[d - 3].add(c[d]);
    }
    [c[0], c[1], c[2]]
}

fn scale(s: Root69, x: Cubic) -> Cubic {
    x.map(|c| s.mul(c))
}

fn cube(x: Cubic) -> Cubic {
    times(times(x, x), x)
}

/// Trace of multiplication by x on the basis 1, ρ, ρ².
fn trace(x: Cubic) -> Root69 {
    let one = rational(1, 1);
    let zero = rational(0, 1);
    let basis = [[one, zero, zero], [zero, one, zero], [zero, zero, one]];
    (0..3).fold(zero, |sum, i| sum.add(times(x, basis[i])[i]))
}

/// f_xx·f_yy − f_xy² of the binary cubic Σ aᵢ x^(3−i) yⁱ, as the coefficients of
/// x², xy and y².
fn hessian(a: [i128; 4]) -> [i128; 3] {
    let (fxx, fxy, fyy) = (
        [6 * a[0], 2 * a[1]],
        [2 * a[1], 2 * a[2]],
        [2 * a[2], 6 * a[3]],
    );
    let product =
        |u: [i128; 2], v: [i128; 2]| [u[0] * v[0], u[0] * v[1] + u[1] * v[0], u[1] * v[1]];
    let (p, s) = (product(fxx, fyy), product(fxy, fxy));
    [p[0] - s[0], p[1] - s[1], p[2] - s[2]]
}

// The blind plane is √5 times span(ρ, 3ρ² − 2); the golden factor contributes
// Tr(5) = 10 to the trace form.
const H: [(i128, i128); 3] = [(0, 1), (1, 1), (0, 1)];
const K: [(i128, i128); 3] = [(-2, 1), (0, 1), (3, 1)];

fn plane(v: [(i128, i128); 3]) -> Cubic {
    v.map(|(n, d)| rational(n, d))
}

// x± = ρ + r±(3ρ² − 2) with r± = (−9 ± √69)/6.
fn null(sign: i128) -> Cubic {
    let r = Root69(Q::new(-9, 6), Q::new(sign, 6));
    let (h, k) = (plane(H), plane(K));
    [0, 1, 2].map(|i| h[i].add(r.mul(k[i])))
}

#[test]
fn the_trace_form_on_the_blind_plane_is_minus_five_times_the_hessian() {
    let (h, k) = (plane(H), plane(K));
    let ten = rational(10, 1);
    // B(h + rk) as the coefficients of r², r and 1.
    let form = [
        ten.mul(trace(times(k, k))),
        ten.mul(trace(times(h, k))).mul(rational(2, 1)),
        ten.mul(trace(times(h, h))),
    ];
    // x³ − xy² − y³ is the plastic law with x/y the slope r.
    let expected = hessian([1, 0, -1, -1]).map(|c| rational(-5 * c, 1));
    assert_eq!(form, expected);
}

#[test]
fn the_null_vectors_have_scalar_cubes() {
    let zero = rational(0, 1);
    for sign in [1, -1] {
        let x = null(sign);
        assert_eq!(trace(x), zero);
        assert_eq!(trace(times(x, x)), zero);
        let c = Root69(Q::new(-529, 2), Q::new(575 * sign, 18));
        assert_eq!(cube(x), [c, zero, zero]);
    }
}

// Cardano: ρ = ∛((9 + √69)/18) + ∛((9 − √69)/18), whose product is 1/3.
#[test]
fn the_null_pair_is_cardanos_cube_roots_of_plastic() {
    let zero = rational(0, 1);
    let x = null(1);
    let beta = Root69(Q::new(1, 2), Q::new(3, 46));
    let gamma = Root69(Q::new(9, 46), Q::new(1, 46));
    let (u, v) = (scale(beta, x), scale(gamma, times(x, x)));
    let sum = [0, 1, 2].map(|i| u[i].add(v[i]));
    assert_eq!(sum, [zero, rational(1, 1), zero]);
    assert_eq!(cube(u), [Root69(Q::new(1, 2), Q::new(1, 18)), zero, zero]);
    assert_eq!(cube(v), [Root69(Q::new(1, 2), Q::new(-1, 18)), zero, zero]);
    assert_eq!(times(u, v), [rational(1, 3), zero, zero]);
    // The swap √69 ↦ −√69 exchanges the two cube roots, so the null pair is
    // canonical only as a pair.
    assert_eq!(u.map(Root69::conjugate), v);
    // So v lies on the other null line: v = β̄·x₋.
    assert_eq!(scale(beta.conjugate(), null(-1)), v);
}

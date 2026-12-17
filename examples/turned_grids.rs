//! Two finer grids on the hexagonal plane ℤ[ω]: θ = 1 + 2ω (index 3, cells
//! turned 30°) and 2 (index 4, aligned). Each grid is read by its nearest
//! point, so its cells are Voronoi hexagons. Their intersections are clipped
//! exactly over ℚ in the basis 1, ω and counted per common period 2θ. Areas
//! are in units of one ℤ[ω] cell; multiply by √3/2 for Euclidean area.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt;
use std::ops::{Add, Div, Mul, Sub};

/// A reduced rational with a positive denominator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Q(i128, i128);

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl Q {
    fn new(n: i128, d: i128) -> Self {
        assert_ne!(d, 0, "zero denominator");
        let g = gcd(n, d) * d.signum();
        Q(n / g, d / g)
    }
    fn int(n: i64) -> Self {
        Q(n.into(), 1)
    }
    fn fract(self) -> Self {
        Q(self.0.rem_euclid(self.1), self.1)
    }
    fn f64(self) -> f64 {
        self.0 as f64 / self.1 as f64
    }
}

impl Add for Q {
    type Output = Q;
    fn add(self, o: Q) -> Q {
        Q::new(self.0 * o.1 + o.0 * self.1, self.1 * o.1)
    }
}
impl Sub for Q {
    type Output = Q;
    fn sub(self, o: Q) -> Q {
        Q::new(self.0 * o.1 - o.0 * self.1, self.1 * o.1)
    }
}
impl Mul for Q {
    type Output = Q;
    fn mul(self, o: Q) -> Q {
        Q::new(self.0 * o.0, self.1 * o.1)
    }
}
impl Div for Q {
    type Output = Q;
    fn div(self, o: Q) -> Q {
        Q::new(self.0 * o.1, self.1 * o.0)
    }
}
impl Ord for Q {
    fn cmp(&self, o: &Q) -> Ordering {
        (self.0 * o.1).cmp(&(o.0 * self.1))
    }
}
impl PartialOrd for Q {
    fn partial_cmp(&self, o: &Q) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl fmt::Display for Q {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.1 {
            1 => write!(f, "{}", self.0),
            d => write!(f, "{}/{d}", self.0),
        }
    }
}

/// A point a + bω.
type V = [Q; 2];
/// Two generators of a sublattice, each a + bω with integer a, b.
type Basis = [[i64; 2]; 2];

const ZERO: Q = Q(0, 1);
/// θ·1 and θ·ω = -2 - ω.
const THETA: Basis = [[1, 2], [-2, -1]];
const TWO: Basis = [[2, 0], [0, 2]];
/// 2θ·1 and 2θ·ω: the intersection θℤ[ω] ∩ 2ℤ[ω].
const PERIOD: Basis = [[2, 4], [-4, -2]];

fn norm([a, b]: [i64; 2]) -> i64 {
    a * a - a * b + b * b
}

fn det(basis: &Basis) -> i64 {
    let [[a, b], [c, d]] = *basis;
    (a * d - b * c).abs()
}

fn point(basis: &Basis, i: i64, j: i64) -> [i64; 2] {
    [0, 1].map(|k| i * basis[0][k] + j * basis[1][k])
}

/// The coordinates of `x` in `basis`, by Cramer's rule.
fn coordinates(basis: &Basis, [x, y]: [i64; 2]) -> [Q; 2] {
    let [[a, b], [c, d]] = basis.map(|v| v.map(i128::from));
    let (x, y) = (i128::from(x), i128::from(y));
    let det = a * d - b * c;
    [Q::new(x * d - y * c, det), Q::new(a * y - b * x, det)]
}

fn cross(u: V, w: V) -> Q {
    u[0] * w[1] - u[1] * w[0]
}

fn minus(u: V, w: V) -> V {
    [u[0] - w[0], u[1] - w[1]]
}

/// Shoelace area of a counterclockwise polygon, positive. Orientation
/// and area ratios are the same in the oblique basis 1, ω.
fn area(polygon: &[V]) -> Q {
    let n = polygon.len();
    (0..n).fold(ZERO, |sum, i| sum + cross(polygon[i], polygon[(i + 1) % n])) / Q::int(2)
}

/// Sutherland–Hodgman: keep the part of a convex polygon where `side` ≥ 0,
/// for an affine `side`.
fn clip(polygon: &[V], side: impl Fn(V) -> Q) -> Vec<V> {
    let mut out: Vec<V> = Vec::with_capacity(polygon.len() + 1);
    for i in 0..polygon.len() {
        let (p, q) = (polygon[i], polygon[(i + 1) % polygon.len()]);
        let (sp, sq) = (side(p), side(q));
        if sp >= ZERO {
            out.push(p);
        }
        if (sp > ZERO && sq < ZERO) || (sp < ZERO && sq > ZERO) {
            let t = sp / (sp - sq);
            out.push([p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])]);
        }
    }
    out.dedup();
    if out.len() > 1 && out.first() == out.last() {
        out.pop();
    }
    out
}

/// The Voronoi cell at 0: x with ⟨x, v⟩ ≤ N(v)/2 for every nearby nonzero v.
/// In the basis 1, ω that bisector reads (2v₀ − v₁)x₀ + (2v₁ − v₀)x₁ ≤ N(v).
fn cell(basis: &Basis) -> Vec<V> {
    let far = Q::int(16);
    let mut polygon = vec![
        [ZERO - far, ZERO - far],
        [far, ZERO - far],
        [far, far],
        [ZERO - far, far],
    ];
    for i in -3..=3 {
        for j in -3..=3 {
            if (i, j) == (0, 0) {
                continue;
            }
            let v @ [v0, v1] = point(basis, i, j);
            let a = [Q::int(2 * v0 - v1), Q::int(2 * v1 - v0)];
            polygon = clip(&polygon, |x| Q::int(norm(v)) - (a[0] * x[0] + a[1] * x[1]));
        }
    }
    assert_eq!(
        area(&polygon),
        Q::int(det(basis)),
        "one cell per lattice point"
    );
    polygon
}

fn shift(polygon: &[V], [a, b]: [i64; 2]) -> Vec<V> {
    polygon
        .iter()
        .map(|&[x, y]| [x + Q::int(a), y + Q::int(b)])
        .collect()
}

/// The part of `a` inside the convex, counterclockwise `b`.
fn intersect(a: &[V], b: &[V]) -> Vec<V> {
    (0..b.len()).fold(a.to_vec(), |polygon, i| {
        let (s, t) = (b[i], b[(i + 1) % b.len()]);
        clip(&polygon, |x| cross(minus(t, s), minus(x, s)))
    })
}

/// One point of `lattice` per class modulo `period`, the shortest first.
fn representatives(lattice: &Basis, period: &Basis) -> Vec<[i64; 2]> {
    let mut points: Vec<[i64; 2]> = (-4..=4)
        .flat_map(|i| (-4..=4).map(move |j| point(lattice, i, j)))
        .collect();
    points.sort_by_key(|&p| (norm(p), p));
    let mut seen = Vec::new();
    let mut reps = Vec::new();
    for p in points {
        let class = coordinates(period, p).map(Q::fract);
        if !seen.contains(&class) {
            seen.push(class);
            reps.push(p);
        }
    }
    assert_eq!(reps.len() as i64, det(period) / det(lattice));
    reps
}

/// For each cell of `first` in one period, the areas of its positive-area
/// intersections with cells of `second`, ascending.
fn pieces(first: &Basis, second: &Basis, period: &Basis) -> Vec<Vec<Q>> {
    for v in period {
        for lattice in [first, second] {
            assert!(
                coordinates(lattice, *v).iter().all(|c| c.1 == 1),
                "the period lies in both grids"
            );
        }
    }
    let (home, other) = (cell(first), cell(second));
    representatives(first, period)
        .into_iter()
        .map(|p| {
            let home = shift(&home, p);
            let mut areas: Vec<Q> = (-8..=8)
                .flat_map(|i| (-8..=8).map(move |j| (i, j)))
                .map(|(i, j)| area(&intersect(&home, &shift(&other, point(second, i, j)))))
                .filter(|&a| a > ZERO)
                .collect();
            areas.sort();
            let total = areas.iter().fold(ZERO, |s, &a| s + a);
            assert_eq!(total, Q::int(det(first)), "the pieces fill the cell");
            areas
        })
        .collect()
}

fn classes(cells: &[Vec<Q>]) -> BTreeMap<Q, usize> {
    let mut out = BTreeMap::new();
    for &a in cells.iter().flatten() {
        *out.entry(a).or_insert(0) += 1;
    }
    out
}

/// Bits a uniformly placed point yields when only its piece is read.
fn bits(cells: &[Vec<Q>]) -> f64 {
    let total = cells.iter().flatten().fold(ZERO, |s, &a| s + a).f64();
    cells
        .iter()
        .flatten()
        .map(|a| {
            let p = a.f64() / total;
            p * (1.0 / p).log2()
        })
        .sum()
}

fn report(name: &str, first: &Basis, second: &Basis, period: &Basis) -> Vec<Vec<Q>> {
    let cells = pieces(first, second, period);
    let total = cells.iter().flatten().fold(ZERO, |s, &a| s + a);
    assert_eq!(total, Q::int(det(period)), "the pieces fill the period");
    let counts: Vec<String> = cells.iter().map(|c| c.len().to_string()).collect();
    let shapes: Vec<String> = classes(&cells)
        .iter()
        .map(|(a, n)| format!("{a} x{n}"))
        .collect();
    println!(
        "{name}: pieces per period {} ({} per cell), areas {}, total {total}, {:.3} bits",
        cells.iter().map(Vec::len).sum::<usize>(),
        counts.join(" + "),
        shapes.join(", "),
        bits(&cells)
    );
    cells
}

fn main() {
    let (m, n) = (det(&PERIOD) / det(&THETA), det(&PERIOD) / det(&TWO));
    println!(
        "Period 2θ: {} ℤ[ω] cells, {m} θ cells, {n} 2 cells. Areas in ℤ[ω] cells.",
        det(&PERIOD)
    );
    let by_theta = report("θ cells cut by 2 cells", &THETA, &TWO, &PERIOD);
    let by_two = report("2 cells cut by θ cells", &TWO, &THETA, &PERIOD);
    assert_eq!(classes(&by_theta), classes(&by_two));
    println!(
        "Compare: {} equal ℤ[ω] cells give {:.3} bits; θ alone {:.3}, 2 alone {:.3}; the 1D rule m + n − gcd gives {}.",
        det(&PERIOD),
        (det(&PERIOD) as f64).log2(),
        (m as f64).log2(),
        (n as f64).log2(),
        i128::from(m + n) - gcd(m.into(), n.into())
    );
    report("control, 2 cells cut by 2 cells", &TWO, &TWO, &TWO);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turned_and_an_aligned_grid_cut_thirteen_pieces_per_period() {
        let by_theta = pieces(&THETA, &TWO, &PERIOD);
        let by_two = pieces(&TWO, &THETA, &PERIOD);
        assert_eq!(
            by_theta.iter().map(Vec::len).collect::<Vec<_>>(),
            [1, 4, 4, 4]
        );
        assert_eq!(by_two.iter().map(Vec::len).collect::<Vec<_>>(), [7, 3, 3]);
        let expected = BTreeMap::from([(Q::new(1, 6), 6), (Q::new(4, 3), 6), (Q::int(3), 1)]);
        assert_eq!(classes(&by_theta), expected);
        assert_eq!(classes(&by_two), expected);
        // Fewer bits than the 12 equal cells, more than either grid alone.
        let b = bits(&by_theta);
        assert!(2.0 < b && b < 12f64.log2());
    }

    #[test]
    fn equal_grids_leave_one_piece_of_the_whole_cell() {
        assert_eq!(pieces(&TWO, &TWO, &TWO), [vec![Q::int(4)]]);
    }
}

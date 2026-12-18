//! Which integer filters commute with a law's clock, and which laws read one
//! another as pure delays. The state of law P is Z[x]/P with the clock acting
//! as x, so a filter that commutes with the clock is u(E) for some polynomial u;
//! it is reversible on integer states exactly when det u(T) = ±1, the resultant
//! of u and P. Irreducible laws admit only signed delays, the two split golden
//! cubics add a flip of one mode, and the triple root at 1 adds a curvature shear.
use core::ops::RangeInclusive;
use morph::determinant_in_place;
use morph::ring::Plastic;

/// Square integer matrix acting on a law's state, oldest word first.
type Matrix = Vec<Vec<i64>>;

/// A monic law with constant term ±1, coefficients from the leading one down.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Law {
    name: &'static str,
    poly: &'static [i64],
}

const fn law(name: &'static str, poly: &'static [i64]) -> Law {
    Law { name, poly }
}

/// Forward laws x³ − qx − 1 and reciprocal laws x³ + qx² − 1 for q = −2..=2,
/// the two integer repeated-root stations and the quadratic golden law.
const LAWS: [Law; 12] = [
    law("1/supersilver", &[1, 0, 2, -1]),
    law("1/supergolden", &[1, 0, 1, -1]),
    law("unity", &[1, 0, 0, -1]),
    law("plastic", &[1, 0, -1, -1]),
    law("golden cubic", &[1, 0, -2, -1]),
    law("supersilver", &[1, -2, 0, -1]),
    law("supergolden", &[1, -1, 0, -1]),
    law("1/plastic", &[1, 1, 0, -1]),
    law("1/golden cubic", &[1, 2, 0, -1]),
    law(DRIFT, &[1, -3, 3, -1]),
    law(ALTERNATING, &[1, 1, -1, -1]),
    law("golden", &[1, -1, -1]),
];
/// The split golden cubics and the integer filter flipping their alternating
/// mode alone: 1 − 2e for the idempotent e of the factor x + 1.
const FLIPS: [(&str, &[i64]); 2] = [
    ("golden cubic", &[-2, 2, 3]),
    ("1/golden cubic", &[2, 2, -1]),
];
/// The station with a triple root at 1, where Δ = E − 1 is nilpotent.
const DRIFT: &str = "drift (-3,3)";
const ALTERNATING: &str = "station (1,-1)";
/// The largest mutually exact set, each member read through the product of the
/// others: (s, k, c) for s·Eᵏ·(1 + cΔ²), with c = 0 off the drift station.
const QUARTET: [(&str, [i64; 3]); 4] = [
    ("plastic", [1, -17, 0]),
    ("supergolden", [-1, -10, 0]),
    (DRIFT, [-1, -4, -11]),
    ("golden", [1, -3, 0]),
];
/// Seeds of the worked quartet sum, in `QUARTET` order: Perrin, Narayana, t², Fibonacci.
const SEEDS: [&[i64]; 4] = [&[3, 0, 2], &[1, 1, 1], &[0, 1, 4], &[0, 1]];
/// The member swapped out for the control, and its replacement.
const SWAP: (&str, &str) = ("supergolden", "1/plastic");
/// Plastic read on the drift station: −E⁻²(1 − 6Δ²).
const PLASTIC_ON_DRIFT: [i64; 3] = [-1, -2, -6];
/// Largest delay searched; a miss alone proves nothing.
const RADIUS: i64 = 40;
/// Coefficients of the small filters checked against the classification.
const BOX: RangeInclusive<i64> = -3..=3;
/// Ticks of every worked history.
const TICKS: usize = 40;
/// Reversible quartics that extend the quartet: x⁴ − x − 1 and x⁴ − x³ − 1.
const QUARTICS: [Law; 2] = [
    law("x^4-x-1", &[1, 0, 0, -1, -1]),
    law("x^4-x^3-1", &[1, -1, 0, 0, -1]),
];
/// The quartet's check row, oldest word first: the product of its four laws.
const CHECK: [i64; 12] = [1, -1, -2, 1, 1, 4, -4, -1, -3, 8, -5, 1];
/// The quartet's product modulo 2: (x + 1)(x³ + 1)(x⁷ + 1).
const BINARY: [&[i64]; 3] = [&[1, 1], &[1, 0, 0, 1], &[1, 0, 0, 0, 0, 0, 0, 1]];
/// Seeds of the two quartic histories added to the worked quartet sum.
const QUARTIC_SEEDS: [i64; 4] = [0, 0, 0, 1];
/// Fewest words at which every named hole refills, one ±1 fault is fixed, and
/// one fault of any size is fixed: on the quartet, then on the ladder.
const QUARTET_READINGS: [usize; 3] = [12, 13, 14];
const LADDER_READINGS: [usize; 3] = [22, 22, 23];
/// Holes the ladder cannot refill from 20 and from 21 words.
const LADDER_BLIND: [&[usize]; 2] = [&[1, 3, 4, 8], &[4]];
/// Integer tones whose periods 1, 6, 10, 15 have no prime-power ratio.
const TONES: [(usize, Law); 4] = [
    (1, law("Φ1", &[1, -1])),
    (6, law("Φ6", &[1, -1, 1])),
    (10, law("Φ10", &[1, -1, 1, -1, 1])),
    (15, law("Φ15", &[1, -1, 0, 1, -1, 1, 0, -1, 1])),
];
/// The other tones of period dividing 30: the comb E³⁰ − 1 removes them too.
const PASSED: [(usize, Law); 4] = [
    (2, law("Φ2", &[1, 1])),
    (3, law("Φ3", &[1, 1, 1])),
    (5, law("Φ5", &[1, 1, 1, 1, 1])),
    (30, law("Φ30", &[1, 1, 0, -1, -1, -1, 0, 1, 1])),
];
/// Seeds of the worked tone sum, in `TONES` order.
const TONE_SEEDS: [&[i64]; 4] = [&[3], &[1, 2], &[0, 1, -1, 0], &[1, 0, 0, 0, 0, 0, 0, 0]];

#[cfg(test)]
#[path = "aggregate.rs"]
mod aggregate;
#[path = "coupling.rs"]
mod coupling;
#[path = "symmetry/forms.rs"]
mod forms;
#[cfg(test)]
#[path = "late_word.rs"]
mod late_word;
#[path = "symmetry/orbits.rs"]
mod orbits;
#[path = "symmetry/separation.rs"]
mod separation;
#[cfg(test)]
#[path = "symmetry/tests.rs"]
mod tests;

use forms::{adjugate, cube, fixed_form, hankel, local_rulers, power_sums, transpose, versors};
#[cfg(test)]
use forms::{forms, krylov, krylov_columns, quadratic};
use orbits::{modular_periods, volume_classes};
use separation::{ladder, others, tones};

fn get(name: &str) -> Law {
    LAWS.into_iter().find(|law| law.name == name).unwrap()
}

fn identity(n: usize) -> Matrix {
    (0..n)
        .map(|i| (0..n).map(|j| i64::from(i == j)).collect())
        .collect()
}

fn product(a: &Matrix, b: &Matrix) -> Matrix {
    let column = |j: usize| -> Vec<i64> { b.iter().map(|row| row[j]).collect() };
    let columns: Vec<Vec<i64>> = (0..b[0].len()).map(column).collect();
    a.iter()
        .map(|row| {
            columns
                .iter()
                .map(|c| row.iter().zip(c).map(|(x, y)| x * y).sum())
                .collect()
        })
        .collect()
}

fn scale(m: &Matrix, s: i64) -> Matrix {
    m.iter()
        .map(|row| row.iter().map(|v| s * v).collect())
        .collect()
}

fn degree(law: Law) -> usize {
    law.poly.len() - 1
}

/// One tick forward and one back on the state (s_t, …, s_{t+n−1}); the step
/// back is integral because the constant term is ±1.
fn clock(law: Law) -> (Matrix, Matrix) {
    let (c, n) = (law.poly, degree(law));
    let mut ahead = vec![vec![0; n]; n];
    let mut behind = vec![vec![0; n]; n];
    for i in 1..n {
        ahead[i - 1][i] = 1;
        behind[i][i - 1] = 1;
    }
    ahead[n - 1] = (0..n).map(|j| -c[n - j]).collect();
    behind[0] = (0..n).map(|j| -c[n] * c[n - 1 - j]).collect();
    assert_eq!(product(&ahead, &behind), identity(n));
    (ahead, behind)
}

/// The filter f(E), coefficients from the leading one down, on the states of `on`.
fn filter(f: &[i64], on: Law) -> Matrix {
    let (ahead, _) = clock(on);
    let n = ahead.len();
    f.iter().fold(vec![vec![0; n]; n], |m, &c| {
        let mut next = product(&m, &ahead);
        next.iter_mut().enumerate().for_each(|(i, row)| row[i] += c);
        next
    })
}

/// Exact determinant by fraction-free elimination.
fn determinant(m: &Matrix) -> i128 {
    let mut wide: Vec<Vec<i128>> = m
        .iter()
        .map(|row| row.iter().map(|&v| i128::from(v)).collect())
        .collect();
    determinant_in_place(&mut wide).unwrap()
}

/// |Resultant| of f and `on`: the index of f(E)'s image among integer states.
fn resultant(f: &[i64], on: Law) -> i128 {
    determinant(&filter(f, on)).abs()
}

/// The signed delay (s, k) with u = s·Eᵏ on the states of `on`, if |k| ≤ RADIUS.
fn delay(u: &Matrix, on: Law) -> Option<(i64, i64)> {
    let (ahead, behind) = clock(on);
    let n = ahead.len();
    let (mut late, mut early) = (identity(n), identity(n));
    for k in 0..=RADIUS {
        for (power, k) in [(&late, k), (&early, -k)] {
            for s in [1, -1] {
                if scale(power, s) == *u {
                    return Some((s, k));
                }
            }
        }
        late = product(&late, &ahead);
        early = product(&early, &behind);
    }
    None
}

fn multiply(a: &[i64], b: &[i64]) -> Vec<i64> {
    let mut out = vec![0; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] += x * y;
        }
    }
    out
}

fn binomial(n: usize, j: usize) -> i64 {
    (0..j as i64).fold(1, |c, i| c * (n as i64 - i) / (i + 1))
}

/// A reversible filter on the drift station as s·Eᵏ·(1 + cΔ²): expand u at
/// x = 1 + Δ through Δ², then match s(1 + Δ)ᵏ(1 + cΔ²).
fn shear(u: &[i64]) -> [i64; 3] {
    let d = u.len() - 1;
    let [p0, p1, p2]: [i64; 3] = core::array::from_fn(|j| {
        u.iter()
            .enumerate()
            .map(|(i, &c)| c * binomial(d - i, j))
            .sum()
    });
    assert_eq!(p0.abs(), 1, "not reversible on the drift station");
    let k = p0 * p1;
    [p0, k, p0 * p2 - k * (k - 1) / 2]
}

/// The matrix of s·Eᵏ·(1 + cΔ²) on the drift station's states.
fn sheared([s, k, c]: [i64; 3]) -> Matrix {
    let drift = get(DRIFT);
    let (ahead, behind) = clock(drift);
    let step = if k < 0 { &behind } else { &ahead };
    let power = (0..k.abs()).fold(identity(3), |m, _| product(&m, step));
    scale(&product(&power, &filter(&[c, -2 * c, 1 + c], drift)), s)
}

/// Every filter with coefficients in `BOX` that is reversible on the law's states.
fn small_units(law: Law) -> Vec<Vec<i64>> {
    (0..degree(law))
        .fold(vec![vec![]], |acc: Vec<Vec<i64>>, _| {
            acc.iter()
                .flat_map(|u| BOX.map(move |c| [u.as_slice(), &[c]].concat()))
                .collect()
        })
        .into_iter()
        .filter(|u| resultant(u, law) == 1)
        .collect()
}

/// How the law's small reversible filters exceed signed delays: not at all, by
/// its mode flip, or by curvature shears. Each excess is checked to be exactly that.
fn excess(law: Law) -> &'static str {
    let flip = FLIPS
        .into_iter()
        .find(|&(name, _)| name == law.name)
        .map(|(_, f)| filter(f, law));
    let mut exceeds = false;
    for u in small_units(law) {
        let m = filter(&u, law);
        if law.name == DRIFT {
            assert_eq!(m, sheared(shear(&u)));
        }
        if delay(&m, law).is_none() {
            exceeds = true;
            if let Some(j) = &flip {
                assert!(delay(&product(j, &m), law).is_some());
            } else {
                assert_eq!(law.name, DRIFT);
            }
        }
    }
    match (exceeds, flip) {
        (false, _) => "signed delays only",
        (true, Some(_)) => "signed delays and one mode flip",
        (true, None) => "signed delays times curvature shears",
    }
}

/// `len` words of the law's history from `seeds`.
fn history(law: Law, seeds: &[i64], len: usize) -> Vec<i64> {
    let (c, n) = (law.poly, degree(law));
    let mut s = seeds.to_vec();
    while s.len() < len {
        let t = s.len();
        s.push(-(1..=n).map(|j| c[j] * s[t - j]).sum::<i64>());
    }
    s
}

/// (f(E)s)_t for every tick t whose window lies inside `s`.
fn stencil(f: &[i64], s: &[i64]) -> Vec<i64> {
    s.windows(f.len())
        .map(|w| f.iter().zip(w.iter().rev()).map(|(c, v)| c * v).sum())
        .collect()
}

/// Maps the seeds of every law in `set` to the first words of their sum.
fn window(set: &[Law]) -> Matrix {
    let words = set.iter().map(|&law| degree(law)).sum();
    let columns: Vec<Vec<i64>> = set
        .iter()
        .flat_map(|&law| {
            identity(degree(law))
                .into_iter()
                .map(move |e| history(law, &e, words))
        })
        .collect();
    (0..words)
        .map(|t| columns.iter().map(|c| c[t]).collect())
        .collect()
}

/// Product of |resultant| over the set's pairs: the index of its integer split.
fn index(set: &[Law]) -> i128 {
    set.iter()
        .enumerate()
        .flat_map(|(i, &a)| set[i + 1..].iter().map(move |&b| resultant(a.poly, b)))
        .product()
}

/// Every set of mutually exact laws of the largest size.
fn largest_cliques() -> Vec<Vec<Law>> {
    let cliques: Vec<Vec<Law>> = (1u32..1 << LAWS.len())
        .map(|mask| {
            (0..LAWS.len())
                .filter(|&i| mask >> i & 1 == 1)
                .map(|i| LAWS[i])
                .collect()
        })
        .filter(|set: &Vec<Law>| index(set) == 1)
        .collect();
    let size = cliques.iter().map(Vec::len).max().unwrap();
    cliques
        .into_iter()
        .filter(|set| set.len() == size)
        .collect()
}

#[test]
fn mixed_lift_crosses_two_signed_eights() {
    use morph::experimental::{cartan::Cartan, frame::SixRegister};

    let e8 = Cartan::e_series(8).unwrap();
    let a = e8.rows().to_vec();
    let mut gap = identity(8);
    for (row, lap) in gap.iter_mut().zip(e8.coxeter_element().unwrap()) {
        for (v, c) in row.iter_mut().zip(lap) {
            *v -= c;
        }
    }
    let d = product(&a, &gap);
    assert_eq!(determinant(&d), 1);
    // Compute D⁻¹ once by Cramer's rule. All following crossings are integral.
    let mut inverse = identity(8);
    for (i, row) in inverse.iter_mut().enumerate() {
        let mut replaced = d.clone();
        for (j, entry) in row.iter_mut().enumerate() {
            for (k, r) in replaced.iter_mut().enumerate() {
                r[i] = i64::from(k == j);
            }
            *entry = determinant(&replaced).try_into().unwrap();
        }
    }
    let apply = |m: &Matrix, v: [i64; 8]| -> [i64; 8] {
        std::array::from_fn(|i| m[i].iter().zip(v).map(|(x, y)| x * y).sum())
    };
    let lengths = |state: SixRegister, lens: SixRegister| {
        let [[p, q, r], [s, t, u]] = state.0;
        let [[h, i, j], [k, l, m]] = lens.0;
        let v = [p, q, r, s, t, u, 2, -1];
        let w = [h, j, i, k, m, l, 3, 4];
        let b = apply(&inverse, w);
        let mut cb = b;
        e8.lap(&mut cb).unwrap();
        let x: [i64; 8] = std::array::from_fn(|i| v[i] + b[i]);
        let y: [i64; 8] = std::array::from_fn(|i| v[i] + cb[i]);
        let read = apply(&a, std::array::from_fn(|i| x[i] - y[i]));
        let back = apply(&inverse, read);
        assert_eq!(read, w);
        assert_eq!(std::array::from_fn(|i| x[i] - back[i]), v);
        let norms = [quadratic(&a, &x), quadratic(&a, &y)];
        let value = state.checked_pairing(lens).unwrap();
        assert_eq!(i128::from(norms[0] - norms[1]), 2 * (value + 2 * 3 - 4));
        norms
    };
    let axes: [_; 6] = std::array::from_fn(|i| {
        let mut x = SixRegister([[0; 3]; 2]);
        x.0.as_flattened_mut()[i] = 1;
        x
    });
    let plastic: Matrix = axes
        .iter()
        .map(|x| x.plastic_step().unwrap().0.as_flattened().to_vec())
        .collect();
    assert_eq!(forms(&transpose(&plastic), 1), 0);
    let mut changed = false;
    for x in axes {
        for y in axes {
            let before = lengths(x, y);
            let mut pair = (x, y);
            for golden in [false, true] {
                pair = if golden {
                    (pair.0.golden_step().unwrap(), pair.1.undo_golden().unwrap())
                } else {
                    (
                        pair.0.plastic_step().unwrap(),
                        pair.1.undo_plastic().unwrap(),
                    )
                };
                assert_eq!(pair.0.checked_mul(pair.1), x.checked_mul(y));
                changed |= lengths(pair.0, pair.1) != before;
            }
        }
    }
    assert!(changed);
}

#[test]
fn mixed_lift_balances_three_factors_before_overflow() {
    use morph::experimental::frame::SixRegister;

    let one = SixRegister([[1, 0, 0], [0; 3]]);
    let max = SixRegister([[i64::MAX, 0, 0], [0; 3]]);
    let x = max.golden_step().unwrap().golden_step().unwrap();
    let y = one.golden_step().unwrap().plastic_step().unwrap();
    let mut z = one.undo_plastic().unwrap();
    for _ in 0..3 {
        z = z.undo_golden().unwrap();
    }
    assert_eq!(x.checked_mul(y), None);
    let tail = y.checked_mul(z).unwrap();
    assert_eq!(x.checked_mul(tail), Some(max));
    assert_eq!(x.checked_pairing(tail), Some(i128::from(i64::MAX)));
    assert_eq!(x.checked_pairing(tail.plastic_step().unwrap()), Some(0));
}

const RHO: Plastic = Plastic([0, 1, 0]);
const RHO2: Plastic = Plastic([0, 0, 1]);

/// One plastic tick of a state whose counts are plastic numbers.
fn tick([a, b, c]: [Plastic; 3]) -> [Plastic; 3] {
    [
        b,
        c,
        Plastic(std::array::from_fn(|k| a.0[k].strict_add(b.0[k]))),
    ]
}

/// f(T)s for f(x) = x² + ρx + ρ² − 1, the cofactor of x − ρ in x³ − x − 1: it
/// removes the spiral modes and multiplies growth by f(ρ) = 3ρ² − 1.
fn unspiral(s: [Plastic; 3]) -> [Plastic; 3] {
    let one = tick(s);
    let two = tick(one);
    std::array::from_fn(|i| {
        let rho = RHO
            .checked_mul(one[i])
            .expect("plastic coefficient overflow");
        let rho2 = RHO2
            .checked_mul(s[i])
            .expect("plastic coefficient overflow");
        Plastic(std::array::from_fn(|k| {
            two[i].0[k]
                .strict_add(rho.0[k])
                .strict_add(rho2.0[k])
                .strict_sub(s[i].0[k])
        }))
    })
}

/// Zero exactly on the integral growth-split lattice; also s_n − s_{n+22} mod 23.
fn trace_defect([a, b, c]: [i64; 3]) -> i64 {
    (7 * a + 10 * b + c).rem_euclid(23)
}

/// Integer states split into growth and spiral over Z[ρ]. On growth states the
/// clock step is multiplication by ρ; the exact split divides by 3ρ² − 1, whose
/// norm is 23, and needs no denominator exactly on the trace lattice.
fn plastic_numbers() {
    let plastic = get("plastic");
    let back = transpose(&clock(plastic).0);
    let by_rho = |x| RHO.checked_mul(x).expect("plastic coefficient overflow");
    for x in cube(3) {
        let x = [x[0], x[1], x[2]].map(i128::from);
        let image = [0, 1, 2].map(|i| back[i].iter().zip(x).map(|(&a, b)| i128::from(a) * b).sum());
        assert_eq!(by_rho(Plastic(x)).0, image);
    }
    assert_eq!(by_rho(Plastic([5, -2, 7])).0, [7, 12, -2]);
    // (3ρ² − 1)(4 + 9ρ − 6ρ²) = 23.
    let inverse = Plastic([4, 9, -6]);
    assert_eq!(
        Plastic([-1, 0, 3]).checked_mul(inverse),
        Some(Plastic([23, 0, 0]))
    );
    let growth = [Plastic([1, 0, 0]), RHO, RHO2];
    assert_eq!(tick(growth), growth.map(by_rho));

    let embed = |s: &[i64]| std::array::from_fn(|i| Plastic([i128::from(s[i]), 0, 0]));
    let times23 = |s: [Plastic; 3]| {
        s.map(|x| {
            x.checked_mul(Plastic([23, 0, 0]))
                .expect("plastic coefficient overflow")
        })
    };
    // 23 times the growth and spiral parts.
    let split = |s: &[i64]| {
        let whole = times23(embed(s));
        let part = unspiral(embed(s)).map(|x| {
            x.checked_mul(inverse)
                .expect("plastic coefficient overflow")
        });
        let rest = std::array::from_fn(|i| {
            Plastic(std::array::from_fn(|k| {
                whole[i].0[k].strict_sub(part[i].0[k])
            }))
        });
        (part, rest)
    };
    let pure = [[-1, 0, 1], [1, 0, 0], [0, 1, 0]].map(Plastic);
    assert_eq!(unspiral(embed(&[1, 0, 0])), pure);
    assert_eq!(tick(pure), pure.map(by_rho));
    assert_eq!(
        split(&[1, 0, 0]).0,
        [[5, -6, 4], [4, 9, -6], [-6, -2, 9]].map(Plastic)
    );
    let spiral = [[2, 0, 0], [0, -1, 0], [2, 0, -1]].map(Plastic);
    assert_eq!(split(&[3, 0, 2]), (times23(growth), times23(spiral)));

    // s_t = Tr(γρ^t) with γ in Z[ρ] means s = [p_{i+j}]γ, a lattice of index 23.
    let p = power_sums(plastic);
    let traces = adjugate(&(0..3).map(|i| p[i..i + 3].to_vec()).collect());
    let at22 = [[1, 0, 0], [0, 1, 0], [0, 0, 1]].map(|s| history(plastic, &s, 23)[22]);
    let states = cube(11);
    let mut whole = 0;
    for s in &states {
        let (part, rest) = split(s);
        assert_eq!(tick(part), part.map(by_rho));
        assert_eq!(unspiral(rest), [Plastic::default(); 3]);
        let integral = part.iter().flat_map(|x| x.0).all(|v| v % 23 == 0);
        let traced = traces
            .iter()
            .all(|row| row.iter().zip(s).map(|(a, b)| a * b).sum::<i64>() % 23 == 0);
        assert_eq!(integral, traced);
        let r = trace_defect([s[0], s[1], s[2]]);
        let later: i64 = at22
            .iter()
            .zip(s)
            .map(|(weight, count)| weight * count)
            .sum();
        assert_eq!((s[0] - later).rem_euclid(23), r);
        assert_eq!(integral, r == 0);
        whole += usize::from(integral);
    }
    assert_eq!(23 * whole, states.len());
    println!(
        "plastic numbers: times rho is (a,b,c) -> (c,a+c,b); (1,rho,rho^2) ticks by it; growth part \
         of (1,0,0) has denominator 23; Perrin splits into (1,rho,rho^2) + (2,-rho,2-rho^2); \
         {whole} of {} states split integrally: their counts agree modulo 23 across 22 ticks",
        states.len()
    );
}

#[test]
fn fixed_mark_recovers_the_relative_plastic_frame_on_the_third_read() {
    let law = get("plastic");
    let p = [1, 1, 1];
    let r = [2, 2, 3];
    let read = |s: &[i64; 3], mark: &[i64; 3]| {
        // Solve each window independently. These frames have unit determinant in magnitude.
        let tape = history(law, s, 5);
        let det = hankel(law, s);
        assert_eq!(det.abs(), 1);
        std::array::from_fn(|j| {
            let w = krylov(law, &tape[j..j + 3], mark).unwrap();
            i64::try_from(w[2] / det).unwrap()
        })
    };
    assert_eq!(read(&p, &r), [0, 1, 0]);
    assert_eq!(read(&r, &r), [0, 1, -1]);

    let recover = |[a, b, c]: [i64; 3]| filter(&[a, b + c, b], law);
    let shift = filter(&[1, 0, 0, 0], law);
    let frame = krylov_columns(law, &p);
    for mark in [r, [1, 0, 0], [3, 0, 2]] {
        let from_p = recover(read(&p, &mark));
        let from_r = recover(read(&r, &mark));
        assert_ne!(determinant(&from_r), 0);
        assert_eq!(product(&from_r, &shift), from_p);
        assert_eq!(product(&from_p, &frame), krylov_columns(law, &mark));
    }

    // A mark on the growth line: adding (T−ρI)e₀ is invisible to the cofactor.
    let one = Plastic([1, 0, 0]);
    let zero = Plastic([0; 3]);
    let mark = unspiral([one, zero, zero]);
    assert_ne!(mark, [zero; 3]);
    assert_eq!(unspiral([Plastic([1, -1, 0]), zero, one]), mark);
}

#[test]
fn plastic_box_ratios_need_two_reads_and_survive_a_chart_pole() {
    let plastic = get("plastic");
    // Both boxes end with the ratio 2/1. Their next ratios are 2/2 and 3/2.
    for (seed, next) in [([1, 1, 2], 2), ([2, 1, 2], 3)] {
        let tape = history(plastic, &seed, 9);
        assert_eq!(tape[3], next);
        for w in tape.windows(4) {
            let (a, b, c, d) = (w[0], w[1], w[2], w[3]);
            let (u, v) = (b as f64 / a as f64, c as f64 / b as f64);
            assert!(((1.0 + 1.0 / u) / v - d as f64 / c as f64).abs() < 1e-12);
        }
    }

    // Signed counts, not physical side lengths. 1/0 is undefined although the tick is not.
    let signed = history(plastic, &[1, -1, 2], 7);
    assert_eq!(signed, [1, -1, 2, 0, 1, 2, 1]);
    let back = history(get("1/plastic"), &[1, 2, 1], 7);
    assert!(back.iter().eq(signed.iter().rev()));
}

/// The growth coordinate y(s) = s₀/ρ + ρs₁ + s₂ as a plastic number, using
/// 1/ρ = ρ² − 1; the same triple read at λ is the spiral coordinate z(s).
fn pole(s: &[i64]) -> Plastic {
    let (a, b, c) = (i128::from(s[0]), i128::from(s[1]), i128::from(s[2]));
    Plastic([c - a, b, a])
}

#[test]
fn plastic_cubic_cassini() {
    for a in -6_i128..=6 {
        for b in -6_i128..=6 {
            for c in -6_i128..=6 {
                let u = Plastic([a, b, c]);
                let n = a.pow(3) + 2 * a * a * c - a * b * b - 3 * a * b * c + a * c * c + b.pow(3)
                    - b * c * c
                    + c.pow(3);
                assert_eq!(u.norm(), Some(n));
                assert_eq!(RHO.checked_mul(u).unwrap().norm(), Some(n));
            }
        }
    }
    for (seed, n) in [([1, 1, 1], 1), ([3, 0, 2], 23)] {
        for s in history(get("plastic"), &seed, 63).windows(3) {
            assert_eq!(pole(s).norm(), Some(n));
        }
    }
    let rho = Plastic::RHO;
    let (re, im) = (-rho / 2.0, -(3.0 * rho * rho - 4.0).sqrt() / 2.0);
    assert!((re.hypot(im) - 1.0 / rho.sqrt()).abs() < 1e-12);
    assert!((im.atan2(re).to_degrees() + 139.671_923_191_730).abs() < 1e-12);
}

#[test]
fn plastic_chords_cross_the_volume_level() {
    let plastic = get("plastic");
    for (seed, volume) in [([0, 0, 1], 1_i128), ([3, 0, 2], 23)] {
        let orbit = history(plastic, &seed, 17);
        for (step, middle, end, m, h) in [(4, 5, 7, 1, 2), (9, 13, 14, 3, 4)] {
            // Parameter in units of T^step A, not a fraction of the chord.
            let at = |t: i64| [0, 1, 2].map(|i| seed[i] + t * orbit[step + i]);
            assert_eq!(at(m), orbit[middle..middle + 3]);
            assert_eq!(at(h), orbit[end..end + 3]);
            for t in -1..=5 {
                let s = at(t);
                let expected = volume * (1 + i128::from(t * (t - m) * (t - h)));
                assert_eq!(pole(&s).norm(), Some(expected));
                assert_eq!(hankel(plastic, &s), -expected);
            }
        }
    }
}

#[test]
fn plastic_sign_is_not_in_the_finite_distances() {
    // Divide oriented area by Im λ. The three basis wedges in order
    // (1,λ), (1,λ²), (λ,λ²) are 1, -ρ, 1/ρ. The norm preserves sign
    // at the real place because the other two factors are conjugates.
    let turn = |Plastic([a, b, c]), Plastic([d, e, f])| {
        let last = b * f - c * e;
        Plastic([a * e - b * d - last, c * d - a * f, last])
            .norm()
            .unwrap()
            .signum()
    };
    let one = Plastic([1, 0, 0]);
    let cube = RHO2.checked_mul(RHO).unwrap();
    let mut scale = one;
    for _ in 0..=12 {
        for (last, signs) in [(RHO2, [1, 1, 1]), (cube, [1, -1, -1])] {
            let [x, y, z] = [one, RHO, last].map(|p| scale.checked_mul(p).unwrap());
            let points = [Plastic([0; 3]), x, y, z];
            for (i, p) in points.iter().enumerate() {
                for q in &points[..i] {
                    let gap = Plastic(std::array::from_fn(|j| p.0[j] - q.0[j]));
                    assert_eq!(gap.norm().unwrap().abs(), 1);
                }
            }
            // Nonzero wedges exclude opposing pairs. Equal signs put
            // the origin inside the triangle; mixed signs leave it out.
            assert_eq!([turn(x, y), turn(y, z), turn(z, x)], signs);
        }
        scale = scale.checked_mul(RHO).unwrap();
    }
    assert_eq!(Plastic([1, 0, 1]).norm(), Some(5));
}

/// a + bλ + cλ² at λ = re + i·im, as (re, im).
fn at(Plastic([a, b, c]): Plastic, (re, im): (f64, f64)) -> (f64, f64) {
    let (a, b, c) = (a as f64, b as f64, c as f64);
    let square = (re * re - im * im, 2.0 * re * im);
    (a + b * re + c * square.0, b * im + c * square.1)
}

#[test]
fn plastic_mesh_refines_one_reading_at_a_time() {
    let r = Plastic::RHO;
    let l = (-r / 2.0, (1.0 / r - r * r / 4.0).sqrt());
    let real = |x| at(x, (r, 0.0)).0;
    let one = Plastic([1, 0, 0]);
    let (mut forward, mut back) = (one, one);
    for n in 0..=16 {
        assert_eq!(forward.checked_mul(back), Some(one));
        for unit in [forward, back] {
            let (x, y) = at(unit, l);
            assert_eq!(unit.norm(), Some(1));
            assert!((real(unit) * (x * x + y * y) - 1.0).abs() < 1e-10);
        }

        // Choose in the scaled frame, then evaluate the actual integer triple.
        let scale = r.powi(n);
        let (s, c) = (n as f64 * l.1.atan2(l.0)).sin_cos();
        for sign in [-1., 1.] {
            for target in [0., 0.5, 1., 3.25].map(|v| sign * v) {
                let m = (target * scale).round() as i128;
                let x = back.checked_mul(Plastic([m, 0, 0])).unwrap();
                assert!((real(x) - target).abs() <= 0.5 / scale + 1e-11);
                if n == 0 && target.abs() == 0.5 {
                    assert_eq!(real(x), sign);
                }
            }
            let (x, y) = (sign * 1.25, -sign * 0.625);
            let v = (c * y - s * x) * scale.sqrt() / l.1;
            let u = (c * x + s * y) * scale.sqrt() - v * l.0;
            let pair = Plastic([u.round() as i128, v.round() as i128, 0]);
            let (a, b) = at(forward.checked_mul(pair).unwrap(), l);
            assert!((a - x).hypot(b - y) <= (1. + l.0.hypot(l.1)) / (2. * scale.sqrt()) + 1e-11);
        }
        forward = forward.checked_mul(RHO).unwrap();
        back = back.checked_mul(Plastic([-1, 0, 1])).unwrap();
    }

    // Joint target (1/2,0): the quadratic vanishing at both conjugates,
    // normalized at the real root. No integer address beats zero here.
    let miss = |p, d: f64| {
        let (x, y) = at(p, l);
        (real(p) / d - 0.5).abs().max(x.hypot(y) / d)
    };
    assert_eq!(miss(Plastic::default(), 1.), 0.5);
    for s in cube(3) {
        assert!(miss(pole(&s), 1.) >= 0.5);
    }
    for k in [4, 8, 16] {
        let d = 2.0_f64.powi(k);
        let scale = d * 0.5 / (3. * r * r - 1.);
        let p = Plastic([r * r - 1., r, 1.].map(|v| (v * scale).round() as i128));
        assert!(miss(p, d) <= (1. + r + r * r) / (2. * d));
    }
}

#[test]
fn plastic_chords_change_with_the_reading() {
    // History (0,0,1) has address 1. Read each tick from the integer history,
    // independently of the powers used to predict its projected position.
    let orbit = history(get("plastic"), &[0, 0, 1], 17);
    let address = |j: usize| pole(&orbit[j..j + 3]);
    let rho = Plastic::RHO;
    let lambda = (-rho / 2.0, (1.0 / rho - rho * rho / 4.0).sqrt());
    let axis = |j| at(address(j), (rho, 0.0)).0;
    let screen = |j| {
        let (x, y) = at(address(j), lambda);
        [x / axis(j), y / axis(j)]
    };
    let check = |j, end, fraction: f64| {
        let [a, b, c] = [0, j, end].map(screen);
        for i in 0..2 {
            assert!((b[i] - a[i] - fraction * (c[i] - a[i])).abs() < 1e-12);
        }
    };
    // The three addresses form a triangle, but their projections lie on a line.
    assert_eq!(
        [0, 1, 3].map(|j| address(j).0),
        [[1, 0, 0], [0, 1, 0], [1, 1, 0]]
    );
    check(3, 1, rho / (1.0 + rho));

    let count = |j: usize| 1000.0 * rho.powf(1.5 * j as f64);
    for (m, h, k) in [(5, 7, 1), (13, 14, 3)] {
        let [a, b, c] = [0, m, h].map(address);
        for i in 0..3 {
            assert_eq!((1 + k) * b.0[i], a.0[i] + k * c.0[i]);
        }
        let weight = k as f64 * rho.powi(h as i32);
        check(m, h, weight / (1.0 + weight));
        let residual = |n: f64| {
            axis(0) / count(0) + k as f64 * axis(h) / count(h) - (1 + k) as f64 * axis(m) / n
        };
        let keep = (1.0 + weight) / (1.0 / count(0) + weight / count(h));
        assert!(residual(keep).abs() < 1e-12);
        assert!(residual(count(m)) > 0.0003);
        for j in [0, m, h] {
            let (x, y) = at(address(j), lambda);
            let scale = (count(j) / count(0)).cbrt();
            assert!((scale * x.hypot(y) - 1.0).abs() < 1e-12);
            assert!((scale * axis(j) * count(0) / count(j) - 1.0).abs() < 1e-12);
        }
    }
}

/// The plastic step about its growth pole: y ↦ ρy and z ↦ λz with F = −y|z|²,
/// so the screen w = z/y turns by arg λ and shrinks by ρ^(−3/2) each tick.
fn pole_screw() {
    let plastic = get("plastic");
    for s in cube(3) {
        let y = pole(&s);
        assert_eq!(
            Some(pole(&history(plastic, &s, 4)[1..])),
            RHO.checked_mul(y)
        );
        assert_eq!(
            hankel(plastic, &s),
            y.norm().expect("plastic norm overflow").strict_neg()
        );
        assert_eq!(y == Plastic::default(), s == [0; 3]);
    }

    let rho = (0..40).fold(1.3_f64, |x, _| {
        x - (x.powi(3) - x - 1.0) / (3.0 * x * x - 1.0)
    });
    let lambda = (-rho / 2.0, (1.0 / rho - rho * rho / 4.0).sqrt());
    let size = |(re, im): (f64, f64)| re.hypot(im);
    let arg = |(re, im): (f64, f64)| im.atan2(re).to_degrees();
    let thousandths = |x: f64| format!("{x:.3}");
    let (turn, shrink) = (arg(lambda), rho.powf(-1.5));
    assert!((turn - 139.67).abs() < 0.005 && (shrink - 0.6559).abs() < 5e-5);
    let orbit = history(plastic, &[1, 0, 0], 53);
    let modes: Vec<(f64, (f64, f64))> = (0..=50)
        .map(|t| pole(&orbit[t..t + 3]))
        .map(|y| (at(y, (rho, 0.0)).0, at(y, lambda)))
        .collect();
    for &(y, z) in &modes {
        assert!((y * size(z).powi(2) - 1.0).abs() < 1e-6);
    }
    let screen: Vec<(f64, f64)> = modes[..13]
        .iter()
        .map(|&(y, z)| (z.0 / y, z.1 / y))
        .collect();
    for (v, w) in screen.iter().zip(&screen[1..]) {
        let angle = (arg(*w) - arg(*v)).rem_euclid(360.0);
        assert!((size(*w) / size(*v) - shrink).abs() < 1e-9 && (angle - turn).abs() < 1e-9);
    }
    let spiral = [0, 10, 50].map(|t| thousandths(size(modes[t].1)));
    assert_eq!(spiral, ["1.151", "0.282", "0.001"]);
    let distances = [0, 1, 2, 3].map(|t| thousandths(size(screen[t])));
    assert_eq!(distances, ["1.525", "1.000", "0.656", "0.430"]);

    // Perrin minus ρⁿ is λⁿ + λ̄ⁿ, at most 2ρ^(−n/2).
    let perrin = history(plastic, &[3, 0, 2], 61);
    let mut miss = 0;
    for (n, &p) in perrin.iter().enumerate() {
        let power = rho.powi(n as i32);
        assert!((p as f64 - power).abs() <= 2.0 * rho.powf(-(n as f64) / 2.0) + 1e-6);
        if power.round() as i64 != p {
            miss = n;
        }
    }
    assert_eq!((perrin[20], miss), (277, 9));
    assert!((rho.powi(20) - 276.9928).abs() < 5e-5);

    // The golden cubic factors, so integer filters split it.
    let golden = history(get("golden cubic"), &[1, 0, 0], 12);
    assert_eq!(golden, [1, 0, 0, 1, 0, 2, 1, 4, 4, 9, 12, 22]);
    // E+1 reads the Fibonacci component two ticks ahead; I-(E²-E-1)
    // reads it without that advance. Compare both with an independent replay.
    let fibonacci = history(get("golden"), &[2, -1], golden.len() + 1);
    assert_eq!(stencil(&[1, 1], &golden), fibonacci[2..]);
    let aligned = stencil(&[-1, 1, 2], &golden);
    assert_eq!(aligned, fibonacci[..aligned.len()]);
    let flip = stencil(&[1, -1, -1], &golden);
    assert!(flip.iter().enumerate().all(|(t, &v)| v == [-1, 1][t % 2]));
    for (t, (&f, &a)) in aligned.iter().zip(&flip).enumerate() {
        assert_eq!(f + a, golden[t]);
    }
    println!(
        "pole screw: y -> rho y, z -> lambda z, F = -y|z|^2; screen shrinks {shrink:.4} and turns \
         {turn:.2} deg per tick; |z| of (1,0,0) at ticks 0, 10, 50: {spiral:?}; Perrin is the nearest \
         integer to rho^n after n = {miss}; golden cubic splits into Fibonacci and flip-flop"
    );
}

pub(super) fn run() {
    for kind in [
        "signed delays only",
        "signed delays and one mode flip",
        "signed delays times curvature shears",
    ] {
        let laws: Vec<&str> = LAWS
            .into_iter()
            .filter(|&law| excess(law) == kind)
            .map(|law| law.name)
            .collect();
        println!("reversible commuting filters, {kind}: {}", laws.join(", "));
    }
    assert_eq!(shear(get("plastic").poly), PLASTIC_ON_DRIFT);
    println!("plastic read on the drift station: -E^-2(1 - 6Δ²); t² becomes 8 + 4t - t²");

    let exact = |a: Law, b: Law| a != b && resultant(a.poly, b) == 1;
    let meets = |a: Law| LAWS.into_iter().filter(|&b| exact(a, b)).count();
    let pairs = LAWS.into_iter().map(meets).sum::<usize>() / 2;
    let plastic = get("plastic");
    assert!(
        LAWS.into_iter()
            .all(|law| law == plastic || meets(law) < meets(plastic))
    );
    println!(
        "{pairs} exact pairs among {} laws; plastic is in {}, more than any other law",
        LAWS.len(),
        meets(plastic)
    );
    let [quartet] = <[Vec<Law>; 1]>::try_from(largest_cliques()).unwrap();
    assert_eq!(quartet, QUARTET.map(|(name, _)| get(name)).to_vec());
    let words = window(&quartet).len();
    assert_eq!(determinant(&window(&quartet)).abs(), 1);
    let control: Vec<Law> = quartet
        .iter()
        .map(|&l| if l.name == SWAP.0 { get(SWAP.1) } else { l })
        .collect();
    assert_eq!(determinant(&window(&control)).abs(), index(&control));
    println!(
        "only largest exact set: plastic, supergolden, {DRIFT}, golden; any {words} integer \
         words split into their histories; with {} for {} only an index-{} sublattice does",
        SWAP.1,
        SWAP.0,
        index(&control)
    );
    let parts: Vec<Vec<i64>> = quartet
        .iter()
        .zip(SEEDS)
        .map(|(&law, seeds)| history(law, seeds, TICKS))
        .collect();
    let sum: Vec<i64> = (0..TICKS)
        .map(|t| parts.iter().map(|p| p[t]).sum())
        .collect();
    for ((name, [s, k, c]), part) in QUARTET.into_iter().zip(&parts) {
        let target = get(name);
        let read = stencil(&others(&quartet, target), &sum);
        if name == DRIFT {
            assert_eq!(shear(&others(&quartet, target)), [s, k, c]);
            for (t, &r) in (0..).zip(&read) {
                assert_eq!(r, s * ((t + k) * (t + k) + 2 * c));
            }
            println!("{name} read through the other three: {s}·E^{k}·(1 {c:+}Δ²)");
        } else {
            assert_eq!(
                delay(&filter(&others(&quartet, target), target), target),
                Some((s, k))
            );
            for (t, &r) in (0..).zip(&read) {
                if let Ok(at) = usize::try_from(t + k) {
                    assert_eq!(r, s * part[at]);
                }
            }
            println!("{name} read through the other three: {s}·E^{k}");
        }
    }
    ladder(&quartet, &sum);
    tones(&quartet);
    versors();
    local_rulers();
    fixed_form();
    plastic_numbers();
    pole_screw();
    volume_classes();
    modular_periods();
}

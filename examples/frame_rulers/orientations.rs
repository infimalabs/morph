//! Which laws split a summed integer history exactly?
//! At (a, b) the law is x³ + ax² + bx − 1. Forward drive q selects
//! (0, −q) and reciprocal drive r selects (r, 0).
use core::ops::RangeInclusive;
use morph::determinant_in_place;

type Matrix = [[i64; 3]; 3];

const CHARGES: [i64; 5] = [-2, -1, 0, 1, 2];
/// Positive roots of the forward laws, in charge order.
const FORWARD: [&str; 5] = [
    "1/supersilver",
    "1/supergolden",
    "unity",
    "plastic",
    "golden",
];
/// Positive roots of the reciprocal laws, in charge order.
const RECIPROCAL: [&str; 5] = [
    "supersilver",
    "supergolden",
    "unity",
    "1/plastic",
    "1/golden",
];
const IDENTITY: Matrix = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
/// Search radius for positive shift witnesses. A missed match proves nothing.
const SHIFTS: i32 = 15;
/// Signed coefficients tried on each axis when checking the resultant form.
const PLANE: RangeInclusive<i64> = -3..=3;
/// Half-width of the square searched for unit values of each law's form.
const BOX: i64 = 200;

fn law(a: i64, b: i64) -> [i64; 4] {
    [1, a, b, -1]
}

fn forward(q: i64) -> [i64; 4] {
    law(0, -q)
}

fn reciprocal(r: i64) -> [i64; 4] {
    law(r, 0)
}

/// The law's cubic made homogeneous: X³ + aX²Y + bXY² − Y³.
fn form([_, c1, c2, c3]: [i64; 4], x: i64, y: i64) -> i64 {
    x.pow(3) + c1 * x * x * y + c2 * x * y * y + c3 * y.pow(3)
}

fn product(a: Matrix, b: Matrix) -> Matrix {
    core::array::from_fn(|i| core::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
}

fn determinant(matrix: Matrix) -> i64 {
    let mut matrix = matrix.map(|row| row.map(i128::from));
    determinant_in_place(&mut matrix)
        .unwrap()
        .try_into()
        .unwrap()
}

/// One tick of a law's three-word register, (s₀, s₁, s₂) to (s₁, s₂, s₃), and
/// its inverse, integral because every constant term is −1.
fn shifts([_, c1, c2, c3]: [i64; 4]) -> (Matrix, Matrix) {
    let ahead = [[0, 1, 0], [0, 0, 1], [-c3, -c2, -c1]];
    let behind = [[c2, c1, 1], [1, 0, 0], [0, 1, 0]];
    assert_eq!(product(ahead, behind), IDENTITY);
    (ahead, behind)
}

/// Law `f` run as a filter over the integer states of law `on`. Its determinant
/// is their resultant: ±1 exactly when the filter is invertible on integer states.
fn filter(f: [i64; 4], on: [i64; 4]) -> Matrix {
    let (e, _) = shifts(on);
    f[1..].iter().fold(IDENTITY, |m, &c| {
        let mut next = product(m, e);
        (0..3).for_each(|i| next[i][i] += c);
        next
    })
}

/// A witnessed signed shift ±Eᵏ by which `f` acts on histories of `on`.
fn signed_shift(f: [i64; 4], on: [i64; 4]) -> Option<String> {
    let target = filter(f, on);
    let (ahead, behind) = shifts(on);
    let (mut late, mut early) = (IDENTITY, IDENTITY);
    for k in 0..=SHIFTS {
        for (power, k) in [(late, k), (early, -k)] {
            if power == target {
                return Some(format!("E^{k}"));
            }
            if power.map(|row| row.map(|v| -v)) == target {
                return Some(format!("-E^{k}"));
            }
        }
        late = product(late, ahead);
        early = product(early, behind);
    }
    None
}

/// Rule out *every* signed shift using both factors of the full golden law.
/// Reversing both cubics preserves signed-shift membership: g*(x) = −x³g(1/x).
fn golden_obstruction(g: [i64; 4], on: [i64; 4]) -> bool {
    let (a, b) = if on == forward(2) {
        (g[1], g[2])
    } else if on == reciprocal(2) {
        (-g[2], -g[1])
    } else {
        return false;
    };
    // g(φ) = a + (2+a+b)φ. If this is sφ⁵ = s(3+5φ), the sign
    // and exponent are forced. At −1 that shift gives −s, not g(−1)=s.
    let s = -2 + a - b;
    s.abs() == 1 && (a, 2 + a + b) == (3 * s, 5 * s)
}

pub(super) fn run() {
    // Two laws share their outer coefficients, so f − g = x(Δb + Δa·x) and
    // their resultant is ± f's form at (Δb, −Δa).
    let plane: Vec<[i64; 4]> = PLANE.flat_map(|a| PLANE.map(move |b| law(a, b))).collect();
    for &f in &plane {
        for &g in &plane {
            let resultant = determinant(filter(g, f)).abs();
            assert_eq!(resultant, form(f, f[2] - g[2], g[1] - f[1]).abs());
        }
    }
    let mut exact = Vec::new();
    for (q, f_name) in CHARGES.into_iter().zip(FORWARD) {
        let row: [i64; 5] = core::array::from_fn(|j| {
            let (r, g_name) = (CHARGES[j], RECIPROCAL[j]);
            let (f, g) = (forward(q), reciprocal(r));
            let resultant = determinant(filter(f, g)).abs();
            if resultant == 1 {
                let (on_g, on_f) = (signed_shift(f, g).unwrap(), signed_shift(g, f).unwrap());
                exact.push(format!("{f_name} on {g_name} {on_g}, back {on_f}"));
            }
            resultant
        });
        println!("forward {f_name} against reciprocal charges -2..=2: |resultant| {row:?}");
    }
    println!("exact mixed pairs: {}", exact.join("; "));
    // A law's exact partners are the unit values of its form. Plastic's five
    // meet the Delone–Nagell bound for negative discriminant, so its list is complete.
    let forwards = CHARGES
        .into_iter()
        .zip(FORWARD)
        .map(|(q, n)| (n, forward(q)));
    let reciprocals = CHARGES.into_iter().zip(RECIPROCAL).filter(|&(r, _)| r != 0);
    let mut counts = Vec::new();
    for (name, f) in forwards.chain(reciprocals.map(|(r, n)| (n, reciprocal(r)))) {
        let units: Vec<(i64, i64)> = (-BOX..=BOX)
            .flat_map(|x| (-BOX..=BOX).map(move |y| (x, y)))
            .filter(|&(x, y)| form(f, x, y) == 1)
            .collect();
        let mut partners: Vec<((i64, i64), Option<String>)> = units
            .iter()
            .flat_map(|&(x, y)| [(x, y), (-x, -y)])
            .map(|(x, y)| {
                let (a, b) = (f[1] + y, f[2] - x);
                let g = law(a, b);
                let shift = signed_shift(g, f);
                assert!(shift.is_some() || golden_obstruction(g, f));
                ((a, b), shift)
            })
            .collect();
        partners.sort();
        let others = partners.iter().filter(|(_, shift)| shift.is_none()).count();
        if name == "plastic" {
            assert_eq!(units.len(), 5);
            let shown: Vec<String> = partners
                .iter()
                .map(|((a, b), shift)| format!("({a}, {b}) {}", shift.as_deref().unwrap()))
                .collect();
            println!(
                "plastic's exact partners at (a, b), acting on plastic: {}",
                shown.join(", ")
            );
        }
        counts.push(match others {
            0 => format!("{name} {}", units.len()),
            _ => format!("{name} {} ({others} partners not a shift)", units.len()),
        });
    }
    println!(
        "F(X,Y)=+1 solutions within ±{BOX} (double for partners of either sign): {}",
        counts.join(", ")
    );
}

#[cfg(test)]
mod pair_sum {
    use morph::experimental::rank::Clock;

    // Only the first transition uses the specified coefficients; the receiver
    // never changes its meter, and later transitions are all golden.
    fn tape<const N: usize>(mut state: [i64; 3], a: i64, b: i64) -> [i64; N] {
        std::array::from_fn(|t| {
            let sum = state[0] + state[1];
            let clock = if t == 0 {
                Clock::from_traces(-a, b)
            } else {
                Clock::from_traces(0, -2)
            };
            state = clock.step(state).unwrap();
            sum
        })
    }

    #[test]
    fn marked_law_lifts_the_hidden_word() {
        let seed = [7, -3, 2];
        let [x, y, z] = seed;
        for a in -2..=3 {
            for b in -3..=2 {
                let [u, v, w] = tape(seed, a, b);
                assert_eq!(w - u - (1 - a) * v, (a - b - 2) * y);
                assert_eq!(tape::<3>(seed, a, b - 1)[2] - w, y);
                assert_eq!(tape::<3>(seed, a + 1, b)[2] - w, -z);
                if a - b == 2 {
                    assert_eq!(tape::<12>([x + 5, y - 5, z + 5], a, b), tape(seed, a, b));
                    assert_eq!([u - y, y, v - y], seed);
                } else {
                    let middle = (w - u - (1 - a) * v) / (a - b - 2);
                    assert_eq!([u - middle, middle, v - middle], seed);
                }
            }
        }
        assert_eq!(tape::<12>([1, -1, 1], 0, -2), [0; 12]);
        assert_eq!(tape::<3>([1, -1, 1], 0, -1), [0, 0, 1]);
        // Without the law label even the golden continuation ties.
        assert_eq!(tape::<12>([2, -2, 2], 0, -1), tape([1, -1, 1], 0, 0));
    }

    #[test]
    fn near_wall_pair_sum_attains_the_three_read_error_bound() {
        for d in [2_i64, 8, 128] {
            // Linear coefficient −2 ∓ 1/d at a = 0. All products are exact for these seeds.
            for sign in [-1, 1] {
                let b = sign * 3 * d;
                let (a, c) = (-1 - b, -1 - b);
                let next = a + 2 * b + sign * (b / d);
                assert_eq!([a + b, b + c, c + next], [-1, -1, 1]);
                assert_eq!(b.abs(), 3_i64 * d);
            }
        }
    }
}

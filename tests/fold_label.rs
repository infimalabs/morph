//! What a fold does to the label of a pair. On the forward line
//! `x³ − q·x − 1` plastic's handedness and golden's root five are one sign,
//! the square root of `4q³ − 27`, read on either side of the charge where two
//! rests meet. The label is carried round that charge, not through it. Then
//! what the golden reading of rank eight's lap becomes on rank nine's, and
//! which of its halves becomes the drift there. Last, the three signs the
//! rank-eight clock holds as whole matrices, of which only the real one
//! tells its two 600-cells apart, and the same three in golden's turn.

use core::f64::consts::{PI, TAU};
use morph::experimental::cartan::{Cartan, characteristic};

type Complex = [f64; 2];
type Matrix = Vec<Vec<i64>>;

const ONE: Complex = [1.0, 0.0];

/// Steps along each path of charges. One step moves a rest by far less than
/// the distance to the next rest, so Newton's method stays with it.
const STEPS: usize = 4000;

fn minus(a: Complex, b: Complex) -> Complex {
    [a[0] - b[0], a[1] - b[1]]
}

fn times(a: Complex, b: Complex) -> Complex {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

fn over(a: Complex, b: Complex) -> Complex {
    let size = b[0] * b[0] + b[1] * b[1];
    [
        (a[0] * b[0] + a[1] * b[1]) / size,
        (a[1] * b[0] - a[0] * b[1]) / size,
    ]
}

/// The point of the unit circle this many turns round.
fn unit(turns: f64) -> Complex {
    [(TAU * turns).cos(), (TAU * turns).sin()]
}

fn near(a: Complex, b: Complex) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9
}

/// `x³ − q·x − 1` and its slope `3x² − q`.
fn law(x: Complex, q: Complex) -> [Complex; 2] {
    let square = times(x, x);
    [
        minus(minus(times(square, x), times(q, x)), ONE),
        minus([3.0 * square[0], 3.0 * square[1]], q),
    ]
}

/// The rest of `x³ − q·x − 1` that Newton's method reaches from `x`.
fn rest(mut x: Complex, q: Complex) -> Complex {
    for _ in 0..8 {
        let [value, slope] = law(x, q);
        x = minus(x, over(value, slope));
    }
    x
}

/// The rests carried along `path` as its parameter runs from 0 to 1.
fn carried(mut rests: [Complex; 3], path: impl Fn(f64) -> Complex) -> [Complex; 3] {
    for k in 0..=STEPS {
        let q = path(k as f64 / STEPS as f64);
        rests = rests.map(|x| rest(x, q));
    }
    rests
}

fn reversed(path: impl Fn(f64) -> Complex) -> impl Fn(f64) -> Complex {
    move |t| path(1.0 - t)
}

/// The arc of charges from 1 to 2 that rises to `height` over the midpoint:
/// above the fold if positive, below it if negative, and half a circle at a
/// half.
fn arc(height: f64) -> impl Fn(f64) -> Complex {
    move |t| {
        let angle = PI * (1.0 - t);
        [1.5 + 0.5 * angle.cos(), height * angle.sin()]
    }
}

/// The real charge at which two rests meet: `4q³ = 27`.
fn fold() -> f64 {
    6.75f64.cbrt()
}

/// From charge zero straight toward the fold `fold()·ω^k`, once round it at
/// three tenths of its distance, and straight back.
fn trip(k: usize) -> impl Fn(f64) -> Complex {
    let fold = times([fold(), 0.0], unit(k as f64 / 3.0));
    move |t| {
        let reach = (4.0 * t.min(1.0 - t)).min(1.0);
        let round = unit((2.0 * t - 0.5).clamp(0.0, 1.0));
        let at = minus(fold, times([0.3 * fold[0], 0.3 * fold[1]], round));
        [reach * at[0], reach * at[1]]
    }
}

/// The oriented volume of three rests in this order. Its square is the
/// discriminant, and exchanging two rests negates it.
fn volume(r: [Complex; 3]) -> Complex {
    times(
        times(minus(r[0], r[1]), minus(r[1], r[2])),
        minus(r[2], r[0]),
    )
}

/// Plastic's rests at charge 1: the stretch, the upper spiral rest and its
/// mirror image.
fn plastic() -> [Complex; 3] {
    let stretch = rest([1.3, 0.0], ONE);
    let spiral = rest([-0.7, 0.6], ONE);
    [stretch, spiral, [spiral[0], -spiral[1]]]
}

fn golden() -> f64 {
    (1.0 + 5f64.sqrt()) / 2.0
}

fn identity(size: usize) -> Matrix {
    (0..size)
        .map(|i| (0..size).map(|j| i64::from(i == j)).collect())
        .collect()
}

fn product(a: &Matrix, b: &Matrix) -> Matrix {
    a.iter()
        .map(|row| {
            (0..b.len())
                .map(|j| row.iter().zip(b).map(|(x, other)| x * other[j]).sum())
                .collect()
        })
        .collect()
}

/// `a + weight·b`.
fn blend(a: &Matrix, b: &Matrix, weight: i64) -> Matrix {
    a.iter()
        .zip(b)
        .map(|(row, other)| row.iter().zip(other).map(|(x, y)| x + weight * y).collect())
        .collect()
}

fn trace(a: &Matrix) -> i64 {
    a.iter().enumerate().map(|(i, row)| row[i]).sum()
}

fn is_zero(a: &Matrix) -> bool {
    a.iter().flatten().all(|&x| x == 0)
}

fn power(a: &Matrix, exponent: usize) -> Matrix {
    (0..exponent).fold(identity(a.len()), |total, _| product(&total, a))
}

fn transposed(a: &Matrix) -> Matrix {
    (0..a.len())
        .map(|j| a.iter().map(|row| row[j]).collect())
        .collect()
}

/// `x·(m·x)`.
fn square(m: &Matrix, x: &[i64]) -> i64 {
    m.iter()
        .zip(x)
        .map(|(row, &xi)| xi * row.iter().zip(x).map(|(a, b)| a * b).sum::<i64>())
        .sum()
}

/// Every root in root coordinates: the simple roots and all their images
/// under the reflections.
fn roots(cartan: &Cartan) -> Vec<Vec<i64>> {
    let rank = cartan.rank();
    let mut seen = std::collections::BTreeSet::new();
    let mut queue: Vec<Vec<i64>> = identity(rank);
    while let Some(root) = queue.pop() {
        if seen.insert(root.clone()) {
            for node in 0..rank {
                let mut image = root.clone();
                cartan.reflect(&mut image, node).unwrap();
                queue.push(image);
            }
        }
    }
    seen.into_iter().collect()
}

/// The lap `C` of rank `rank` and its reading `C³ + C⁻³`.
fn lap_and_reading(rank: usize) -> (Matrix, Matrix) {
    let cartan = Cartan::e_series(rank).unwrap();
    let lap = cartan.coxeter_element().unwrap();
    let law = cartan.coxeter_law().unwrap();
    // The law is monic with constant term 1, so C⁻¹ = −(c₁ + c₂C + ⋯ + Cⁿ⁻¹).
    assert_eq!(law[0], 1);
    let mut inverse = vec![vec![0; rank]; rank];
    let mut power = identity(rank);
    for &c in &law[1..] {
        inverse = blend(&inverse, &power, -c);
        power = product(&power, &lap);
    }
    assert_eq!(product(&lap, &inverse), identity(rank));
    let cube = |m: &Matrix| product(m, &product(m, m));
    let reading = blend(&cube(&lap), &cube(&inverse), 1);
    (lap, reading)
}

/// `det(μ − A)` for the adjacency matrix `A` of rank `rank`, lowest power
/// first.
fn adjacency_law(rank: usize) -> Vec<i64> {
    let cartan = Cartan::e_series(rank).unwrap();
    let adjacency: Matrix = cartan
        .rows()
        .iter()
        .enumerate()
        .map(|(i, row)| {
            row.iter()
                .enumerate()
                .map(|(j, &a)| if i == j { 0 } else { -a })
                .collect()
        })
        .collect();
    characteristic(&adjacency).unwrap()
}

fn value(law: &[i64], x: f64) -> f64 {
    law.iter().rev().fold(0.0, |total, &c| total * x + c as f64)
}

/// Where `f`, of opposite signs at `low` and `high`, vanishes.
fn crossing(f: impl Fn(f64) -> f64, mut low: f64, mut high: f64) -> f64 {
    let rising = f(high) > 0.0;
    for _ in 0..80 {
        let mid = (low + high) / 2.0;
        if (f(mid) > 0.0) == rising {
            high = mid;
        } else {
            low = mid;
        }
    }
    (low + high) / 2.0
}

/// The values strictly between 0 and 2.05 where `f` changes sign, largest
/// first.
fn positive_roots(f: impl Fn(f64) -> f64) -> Vec<f64> {
    const CELLS: usize = 4096;
    let at = |k: usize| 2.05 * (k as f64 + 0.5) / CELLS as f64;
    (1..CELLS)
        .rev()
        .filter(|&k| (f(at(k - 1)) > 0.0) != (f(at(k)) > 0.0))
        .map(|k| crossing(&f, at(k - 1), at(k)))
        .collect()
}

/// The law's coefficients about 2 in place of 0, lowest power first.
fn about_two(law: &[i64]) -> Vec<i64> {
    let mut c = law.to_vec();
    let top = c.len() - 1;
    for i in 0..top {
        for j in (i..top).rev() {
            c[j] += 2 * c[j + 1];
        }
    }
    c
}

/// How many roots of a law with only real roots exceed 2: by Descartes' rule,
/// exact for such a law, the sign changes of its coefficients about 2.
fn above_two(law: &[i64]) -> usize {
    let signs: Vec<i64> = about_two(law)
        .into_iter()
        .filter(|&c| c != 0)
        .map(i64::signum)
        .collect();
    signs.windows(2).filter(|pair| pair[0] != pair[1]).count()
}

#[test]
fn plastics_handedness_and_goldens_root_five_are_one_sign_either_side_of_a_fold() {
    let phi = golden();
    let [stretch, spiral, mirror] = plastic();
    assert!(near(rest(mirror, ONE), mirror));
    let rests_at_two = [[phi, 0.0], [-1.0 / phi, 0.0], [-1.0, 0.0]];
    for x in rests_at_two {
        assert!(near(rest(x, [2.0, 0.0]), x));
    }

    // The squared volume is the discriminant 4q³ − 27: −23 at charge 1 and
    // +5 at charge 2. The volume itself carries the sign.
    assert!(near(volume(plastic()), [0.0, -(23f64.sqrt())]));
    assert!(near(volume(rests_at_two), [-(5f64.sqrt()), 0.0]));

    // Below the fold the pair has one size, the inverse root of the stretch,
    // and differs only by hand. Above it the two differ in size.
    let size = spiral[0].hypot(spiral[1]);
    assert!(spiral[1] > 0.0 && (size * size - 1.0 / stretch[0]).abs() < 1e-12);
    assert!((1.0 / phi - 1.0).abs() > 0.3);

    // At the fold the pair meets at −√(q/3) = −2^(−1/3), a double rest, and
    // the third rest is twice as far on the other side.
    let fold = fold();
    assert!(1.0 < fold && fold < 2.0);
    let meeting = -(fold / 3.0).sqrt();
    assert!((meeting + 0.5f64.cbrt()).abs() < 1e-12);
    let [value, slope] = law([meeting, 0.0], [fold, 0.0]);
    assert!(near(value, [0.0; 2]) && near(slope, [0.0; 2]));
    assert!(near(law([-2.0 * meeting, 0.0], [fold, 0.0])[0], [0.0; 2]));
}

/// Keep the labels when taking reciprocals; do not sort the new roots.
fn reciprocal_station(roots: [Complex; 3], q: f64) -> [Complex; 3] {
    let inverse = roots.map(|x| over(ONE, x));
    for (x, y) in roots.into_iter().zip(inverse) {
        assert!(near(law(x, [q, 0.0])[0], [0.0; 2]));
        // The reversed cubic is y³ + q y² − 1.
        assert!(near(times(times(y, y), [y[0] + q, y[1]]), ONE));
    }
    assert!(near(volume(inverse), times([-1.0, 0.0], volume(roots))));
    inverse
}

#[test]
fn carried_round_the_fold_plastics_spiral_rests_arrive_exchanged_and_return_mirrored() {
    let phi = golden();
    // At −2 the single real root lies in (0,1); the other two have
    // sum −r and product 1/r. Start with the upper one second.
    let r = crossing(|x| x * x * x + 2.0 * x - 1.0, 0.0, 1.0);
    let im = (1.0 / r - r * r / 4.0).sqrt();
    let mut roots = [[r, 0.0], [-r / 2.0, im], [-r / 2.0, -im]];
    for (q, abs_disc) in [(-2, 59_f64), (-1, 31.0), (0, 27.0), (1, 23.0)] {
        if q > -2 {
            roots = carried(roots, |t| [f64::from(q - 1) + t, 0.0]);
        }
        assert!(near(volume(roots), [0.0, -abs_disc.sqrt()]));
        let inverse = reciprocal_station(roots, f64::from(q));
        assert!(roots[1][1] > 0.0 && inverse[1][1] < 0.0);
        if q == 0 {
            assert!(near(roots[0], ONE) && near(inverse[1], roots[2]));
        }
    }
    let [stretch, spiral, mirror] = roots;
    let (above, below) = (arc(0.5), arc(-0.5));

    let over_the_fold = carried(roots, &above);
    let under_the_fold = carried(roots, &below);
    for (arrived, expected) in over_the_fold.into_iter().zip([phi, -1.0 / phi, -1.0]) {
        assert!(near(arrived, [expected, 0.0]));
    }
    for (arrived, expected) in under_the_fold.into_iter().zip([phi, -1.0, -1.0 / phi]) {
        assert!(near(arrived, [expected, 0.0]));
    }
    assert!(near(volume(over_the_fold), [-(5f64.sqrt()), 0.0]));
    assert!(near(volume(under_the_fold), [5f64.sqrt(), 0.0]));
    assert!(near(reciprocal_station(over_the_fold, 2.0)[1], [-phi, 0.0]));
    assert!(near(
        reciprocal_station(under_the_fold, 2.0)[1],
        [-1.0, 0.0]
    ));

    // No rest is real while the charge is not, so each keeps its half plane
    // all the way over: the mirror image alone stays below.
    let mut rests = plastic();
    for k in 1..STEPS {
        let q = above(k as f64 / STEPS as f64);
        rests = rests.map(|x| rest(x, q));
        assert!(rests[0][1] > 0.0 && rests[1][1] > 0.0 && rests[2][1] < 0.0);
    }
    // At charge 2 only the rest −1 moves against the charge, so it is the
    // one arrival from below.
    let slope = |x: f64| x / (3.0 * x * x - 2.0);
    assert!(slope(phi) > 0.0 && slope(-1.0 / phi) > 0.0 && slope(-1.0) < 0.0);

    // Out one way and back the other mirrors the pair and negates the
    // volume. Out and back the same way changes nothing.
    let mirrored = carried(over_the_fold, reversed(&below));
    assert!(near(mirrored[0], stretch) && near(mirrored[1], mirror) && near(mirrored[2], spiral));
    let volume_before = volume(plastic());
    assert!(near(
        volume(mirrored),
        [-volume_before[0], -volume_before[1]]
    ));
    let retraced = carried(over_the_fold, reversed(&above));
    for (returned, start) in retraced.into_iter().zip(plastic()) {
        assert!(near(returned, start));
    }

    // The side decides the arrival, not the shape: an arc three times as
    // high arrives the same way.
    for (height, same) in [(1.5, over_the_fold), (-1.5, under_the_fold)] {
        for (arrived, expected) in carried(plastic(), arc(height)).into_iter().zip(same) {
            assert!(near(arrived, expected));
        }
    }
}

#[test]
fn a_trip_round_a_fold_exchanges_the_pair_that_meets_there_and_two_trips_make_the_third_turn() {
    // The three folds are the real one times the cube roots of unity, and
    // the pair meets at the real meeting point times their squares.
    let meeting = -(fold() / 3.0).sqrt();
    for k in 0..3 {
        let q = times([fold(), 0.0], unit(k as f64 / 3.0));
        let x = times([meeting, 0.0], unit(2.0 * k as f64 / 3.0));
        let [value, slope] = law(x, q);
        assert!(near(value, [0.0; 2]) && near(slope, [0.0; 2]));
    }

    // At charge zero the law is x³ − 1 and the rests are 1, ω and ω².
    let base: [Complex; 3] = core::array::from_fn(|i| unit(i as f64 / 3.0));
    for k in 0..3 {
        let kept = 2 * k % 3;
        let after = carried(base, trip(k));
        for (i, &arrived) in after.iter().enumerate() {
            let expected = if i == kept { i } else { 3 - kept - i };
            assert!(near(arrived, base[expected]), "fold {k}, rest {i}");
        }
    }

    // Round the real fold and then the next moves every rest one place on,
    // which at charge zero is multiplication by ω. The other order moves
    // every rest one place back.
    let turned = carried(carried(base, trip(0)), trip(1));
    let returned = carried(carried(base, trip(1)), trip(0));
    for (i, (&on, &back)) in turned.iter().zip(&returned).enumerate() {
        assert!(near(on, base[(i + 1) % 3]) && near(back, base[(i + 2) % 3]));
        assert!(near(on, times(base[1], base[i])));
    }
}

#[test]
fn at_a_fold_the_turn_squares_to_zero_and_sends_every_state_to_the_rest_where_the_pair_met() {
    // At (a, b) = (1, −1) the law x³ + a·x² + b·x − 1 is (x + 1)²(x − 1).
    let (a, b) = (1i64, -1i64);
    let law = |x: i64| x.pow(3) + a * x * x + b * x - 1;
    let slope = |x: i64| 3 * x * x + 2 * a * x + b;
    assert_eq!([law(-1), slope(-1), law(1)], [0; 3]);
    assert_ne!(slope(1), 0);
    assert_eq!(morph::cubic::discriminant([-1, b, a]), Some(0));

    // With the root of the discriminant zero the turn is a whole matrix.
    let turn = |a: i64, b: i64| {
        let (h2, h1, h0) = (a * a - 3 * b, 9 + a * b, b * b + 3 * a);
        [[-h1, -2 * h0], [2 * h2, h1]]
    };
    let m = turn(a, b);
    assert_eq!(m, [[-8, -8], [8, 8]]);
    assert_eq!(m[0][0] + m[1][1], 0);
    assert_eq!(m[0][0] * m[1][1] - m[0][1] * m[1][0], 0);
    let square: [[i64; 2]; 2] =
        core::array::from_fn(|i| core::array::from_fn(|j| m[i][0] * m[0][j] + m[i][1] * m[1][j]));
    assert_eq!(square, [[0; 2]; 2]);
    // Every state but the double rest is sent to the double rest, −1.
    for x in (-9..=9).filter(|&x| x != -1) {
        let (above, below) = (m[0][0] * x + m[0][1], m[1][0] * x + m[1][1]);
        assert!(below != 0 && above == -below);
    }

    // Where all three rests meet the matrix vanishes.
    assert_eq!(morph::cubic::discriminant([-1, 3, -3]), Some(0));
    assert_eq!(turn(-3, 3), [[0; 2]; 2]);
}

#[test]
fn at_rank_nine_the_golden_reading_keeps_root_five_only_on_the_five_beat() {
    let (_, eight) = lap_and_reading(8);
    assert_eq!(product(&eight, &eight), blend(&eight, &identity(8), 1));
    assert_eq!(trace(&eight), 4);

    let (lap, reading) = lap_and_reading(9);
    let one = identity(9);
    let square = product(&reading, &reading);
    let drift = blend(&reading, &one, -2);
    let half = blend(&reading, &one, 2);
    let golden = blend(&blend(&square, &reading, 1), &one, -1);
    let rational = product(&drift, &half);
    assert!(is_zero(&product(&rational, &golden)));
    // Each of the three factors is needed.
    assert!(!is_zero(&rational));
    assert!(!is_zero(&product(&drift, &golden)));
    assert!(!is_zero(&product(&half, &golden)));
    // With a values 2, b values −2 and c each of −φ and 1/φ, these give
    // 2a − 2b − c = 4 and 4a + 4b + 3c = 26 beside a + b + 2c = 9, so
    // (a, b, c) = (4, 1, 2).
    assert_eq!([trace(&reading), trace(&square)], [4, 26]);

    // The five-beat is where 1 + C + C² + C³ + C⁴ vanishes, which is the
    // image of (C² − 1)(C³ − 1). Root five lives there and nowhere else, and
    // there C⁻³ = C², so the reading is C² + C³.
    let powers: Vec<Matrix> =
        core::iter::successors(Some(one.clone()), |power| Some(product(power, &lap)))
            .take(5)
            .collect();
    let beat = powers[1..]
        .iter()
        .fold(one.clone(), |sum, power| blend(&sum, power, 1));
    let others = product(&blend(&powers[2], &one, -1), &blend(&powers[3], &one, -1));
    assert!(is_zero(&product(&beat, &others)));
    assert!(is_zero(&product(&golden, &others)));
    assert!(is_zero(&product(&rational, &beat)));
    let short = blend(&powers[2], &powers[3], 1);
    assert!(is_zero(&product(&blend(&reading, &short, -1), &others)));
}

#[test]
fn weighting_the_ninth_edge_carries_the_golden_half_to_the_drift_and_the_third_turn() {
    let phi = golden();
    let [seven, eight, nine, ten] = [7, 8, 9, 10].map(adjacency_law);
    // The ninth node hangs from one node of rank eight, and without that
    // node rank eight is rank seven: the law is μ·P₈ − P₇.
    let joined: Vec<i64> = (0..10)
        .map(|k: usize| {
            k.checked_sub(1).map_or(0, |j| eight[j]) - seven.get(k).copied().unwrap_or(0)
        })
        .collect();
    assert_eq!(nine, joined);

    let weighted = |s: f64| positive_roots(|x| x * value(&eight, x) - s * s * value(&seven, x));
    // An adjacency value μ is a turn of 2·arccos(μ/2), on which the reading
    // C³ + C⁻³ is twice the cosine of three times that.
    let degrees = |x: f64| 2.0 * (x / 2.0).min(1.0).acos().to_degrees();
    let reads = |x: f64| 2.0 * (3.0 * degrees(x)).to_radians().cos();
    let agree = |values: &[f64], expected: [f64; 4], read: &dyn Fn(f64) -> f64| {
        values.len() == 4
            && values
                .iter()
                .zip(expected)
                .all(|(&x, e)| (read(x) - e).abs() < 1e-4)
    };

    let poles = weighted(0.0);
    assert!(agree(&poles, [12.0, 84.0, 132.0, 156.0], &degrees));
    assert!(agree(&poles, [phi, -1.0 / phi, phi, -1.0 / phi], &reads));
    // Ranks seven and eight share no value, so every value of rank eight
    // feels the ninth node.
    assert!(eight[0] != 0 && poles.iter().all(|&x| value(&seven, x).abs() > 1e-3));

    // Each positive value moves up as the weight grows and stays between
    // the two values of rank eight that bound it at the start.
    let mut last = poles.clone();
    for step in 1..=8 {
        let roots = weighted(step as f64 / 8.0);
        assert_eq!(roots.len(), 4);
        for (k, &root) in roots.iter().enumerate() {
            assert!(root > last[k] && root > poles[k]);
            assert!(k == 0 || root < poles[k - 1]);
        }
        last = roots;
    }
    assert!(agree(&last, [0.0, 72.0, 120.0, 144.0], &degrees));
    assert!(agree(&last, [2.0, -phi, 2.0, 1.0 / phi], &reads));

    // Values above 2: none at ranks eight and nine, one at rank ten. Rank
    // nine has the value 2 itself, once.
    assert_eq!([&eight, &nine, &ten].map(|law| above_two(law)), [0, 0, 1]);
    let flat = about_two(&nine);
    assert!(flat[0] == 0 && flat[1] != 0);

    // That one value of rank ten is the stretching pair: μ² − 2 = λ + 1/λ
    // for the root λ > 1 of the lap's law.
    let top = crossing(|x| value(&ten, x), 2.0, 2.1);
    let lap_law = Cartan::e_series(10).unwrap().coxeter_law().unwrap();
    let stretch = crossing(|x| value(&lap_law, x), 1.1, 1.3);
    assert!((top * top - 2.0 - stretch - 1.0 / stretch).abs() < 1e-12);
}

#[test]
fn the_rank_eight_clock_holds_three_signs_and_only_the_real_one_tells_its_two_600_cells_apart() {
    let cartan = Cartan::e_series(8).unwrap();
    let form: Matrix = cartan.rows().to_vec();
    let (lap, golden) = lap_and_reading(8);
    let one = identity(8);
    let zero = vec![vec![0; 8]; 8];
    let multiple = |m: &Matrix, k: i64| blend(&zero, m, k);
    let third = power(&lap, 10);
    assert_eq!(power(&third, 3), one);

    // Whole matrices in the lap for the square roots of 5, −3 and −15.
    let five = blend(&multiple(&golden, 2), &one, -1);
    let three = blend(&third, &product(&third, &third), -1);
    let fifteen = product(&five, &three);
    assert_eq!(product(&five, &five), multiple(&one, 5));
    assert_eq!(product(&three, &three), multiple(&one, -3));
    assert_eq!(product(&fifteen, &fifteen), multiple(&one, -15));
    assert_eq!(fifteen, product(&three, &five));
    for sign in [&five, &three, &fifteen] {
        assert_eq!(product(sign, &lap), product(&lap, sign));
    }

    // The lap keeps the form. In it the real sign is self-adjoint, so it
    // reads a number on a state, and the imaginary two are skew, so they
    // read zero on every state.
    assert_eq!(product(&transposed(&lap), &product(&form, &lap)), form);
    let [real, first, second] = [&five, &three, &fifteen].map(|sign| product(&form, sign));
    assert_eq!(real, transposed(&real));
    assert!(is_zero(&blend(&first, &transposed(&first), 1)));
    assert!(is_zero(&blend(&second, &transposed(&second), 1)));

    // On a root the real sign reads +2 or −2, 120 roots each: which
    // 600-cell. It is twice the page's shell label C⁶ + C⁻⁶, plus one.
    let shell = blend(&power(&lap, 6), &power(&lap, 24), 1);
    assert_eq!(five, blend(&multiple(&shell, 2), &one, 1));
    let roots = roots(&cartan);
    assert_eq!(roots.len(), 240);
    let mut larger = 0;
    for root in &roots {
        assert_eq!(square(&form, root), 2);
        let reading = square(&real, root);
        assert!(reading == 2 || reading == -2);
        larger += usize::from(reading == 2);
    }
    assert_eq!(larger, 120);

    // The third sign is the root of −15 in the norm form a² + ab + 4b² with
    // a = x⁴ − 2x² + x + 1 and b = x³ − x: one of its two halves vanishes
    // on the lap.
    let powers: Vec<Matrix> = (0..5).map(|k| power(&lap, k)).collect();
    let a = blend(
        &blend(&blend(&powers[4], &powers[2], -2), &powers[1], 1),
        &one,
        1,
    );
    let b = blend(&powers[3], &powers[1], -1);
    let norm = blend(
        &blend(&product(&a, &a), &product(&a, &b), 1),
        &product(&b, &b),
        4,
    );
    assert!(is_zero(&norm));
    let whole = blend(&multiple(&a, 2), &b, 1);
    let part = product(&b, &fifteen);
    let halves = [blend(&whole, &part, 1), blend(&whole, &part, -1)];
    assert_eq!(halves.iter().filter(|half| is_zero(half)).count(), 1);

    // The clock's whole copy of golden's turn, whose cube is −40 roots of 5.
    let turn = blend(&five, &fifteen, 1);
    assert_eq!(turn, multiple(&product(&five, &power(&lap, 20)), -2));
    assert_eq!(power(&turn, 3), multiple(&five, -40));
}

#[test]
fn the_turn_is_a_root_of_the_discriminant_plus_a_whole_part_that_squares_to_minus_three_of_it() {
    type Pair = [[i64; 2]; 2];
    const ONE: Pair = [[1, 0], [0, 1]];
    let times = |a: Pair, b: Pair| -> Pair {
        core::array::from_fn(|i| core::array::from_fn(|j| a[i][0] * b[0][j] + a[i][1] * b[1][j]))
    };
    let plus = |a: Pair, b: Pair, weight: i64| -> Pair {
        core::array::from_fn(|i| core::array::from_fn(|j| a[i][j] + weight * b[i][j]))
    };
    let scaled = |k: i64| plus([[0; 2]; 2], ONE, k);
    // The discriminant of x³ + a·x² + b·x − 1 and the whole part of its turn.
    let law = |a: i64, b: i64| -> (i64, Pair) {
        let (h2, h1, h0) = (a * a - 3 * b, 9 + a * b, b * b + 3 * a);
        let discriminant = i64::try_from(morph::cubic::discriminant([-1, b, a]).unwrap()).unwrap();
        (discriminant, [[-h1, -2 * h0], [2 * h2, h1]])
    };
    for a in -6..=6 {
        for b in -6..=6 {
            let (discriminant, whole) = law(a, b);
            assert_eq!(whole[0][0] + whole[1][1], 0);
            assert_eq!(times(whole, whole), scaled(-3 * discriminant));
            // A pair (x, y) stands for x + s·y with s² the discriminant.
            // The turn is (whole, 1), and its cube is −8·s³.
            let by_turn = |(x, y): (Pair, Pair)| {
                (
                    plus(times(x, whole), y, discriminant),
                    plus(x, times(y, whole), 1),
                )
            };
            let cube = by_turn(by_turn((whole, ONE)));
            assert_eq!(cube, ([[0; 2]; 2], scaled(-8 * discriminant)));
        }
    }
    // Plastic's three signs are the roots of −23, 69 and −3; golden's are
    // the roots of 5, −15 and −3, those of the rank-eight clock.
    assert_eq!([law(0, -1).0, law(0, -2).0], [-23, 5]);
    assert_eq!(times(law(0, -1).1, law(0, -1).1), scaled(69));
    assert_eq!(times(law(0, -2).1, law(0, -2).1), scaled(-15));
}

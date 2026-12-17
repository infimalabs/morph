//! Two turn steps from one cubic ring that are not a reciprocal and its
//! square: the ring's lattice under another shear.

use super::super::{Point, ball, deal, sextic::figures, spacing};
use super::{
    CIRCLE, FOURTEEN, GRID, PLASTIC, SEVEN, basis, ladder, middle, minima, reduced, square, steps,
    stretch, stretched,
};
use crate::cover;
use core::{array::from_fn, f64::consts::PI};
use std::{format, println, string::String, vec::Vec};

mod bounded;
mod flat;
mod order;

/// The two turns of a deal as whole combinations of `α`, the reciprocal of
/// a law's greatest rest, and `α²`: turn `k` of dot `i` is
/// `i · (pair[k][0]·α + pair[k][1]·α²)` modulo one.
type Pair = [[i64; 2]; 2];

/// A law by powers.
const POWERS: Pair = [[1, 0], [0, 1]];
/// Fourteen by powers with both turns reversed, in the heptagon's `α`: its
/// step is `1/(1 + α) = 2 − α − α²`, whose square is `4 − 3α − 2α²`.
const MIRRORED: Pair = [[1, 1], [3, 2]];
/// A law by powers with its two turns exchanged.
const SWAPPED: Pair = [[0, 1], [1, 0]];
/// The heptagon's least crowded pair: longitude by `α²` and height by
/// `α − 4α²`.
const LEADER: Pair = [[0, 1], [1, -4]];
/// The search takes every coefficient from `−BOUND` to `BOUND`.
const BOUND: i64 = 6;

/// The library's dealer for the pair, each step the odd whole number
/// nearest `2⁶⁴` times its turn.
fn dealer(law: [i64; 3], pair: Pair) -> cover::Powers<3> {
    let turns = pair.map(|turn| turn.map(|by| i32::try_from(by).expect("a small coefficient")));
    cover::combinations(law, turns).expect("independent turns with certified steps")
}

/// The pair's two steps on the `2⁶⁴` circle.
fn turns(law: [i64; 3], pair: Pair) -> [u64; 2] {
    let dealer = dealer(law, pair);
    [dealer.steps()[0], dealer.steps()[1]]
}

/// How many times the whole combinations of one and the two turns fit in
/// the ring: one when they are the whole ring, zero when the turns are
/// multiples of one number.
fn index(pair: Pair) -> u64 {
    (pair[0][0] * pair[1][1] - pair[0][1] * pair[1][0]).unsigned_abs()
}

/// Every pair of independent turns with coefficients within [`BOUND`].
/// Reversing a turn preserves every stretched lattice length, so keep one
/// sign per row. In the finite deal height zero stays at the same pole.
fn searched() -> Vec<Pair> {
    let turns: Vec<[i64; 2]> = (0..=BOUND)
        .flat_map(|a| (-BOUND..=BOUND).map(move |b| [a, b]))
        .filter(|&[a, b]| a > 0 || b > 0)
        .collect();
    (turns.iter())
        .flat_map(|&first| turns.iter().map(move |&second| [first, second]))
        .filter(|&pair| index(pair) != 0)
        .collect()
}

/// The stretch reading at each doubling from 1,000 to 16,384,000: the share
/// of the ball where the chart's stretch brings a step of the pair's
/// lattice under 0.75 spacings.
fn readings(law: [i64; 3], pair: Pair) -> Vec<f64> {
    let turns = turns(law, pair);
    ladder()
        .step_by(16)
        .map(|count| stretched(basis(turns, count), count))
        .collect()
}

fn worst(readings: &[f64]) -> f64 {
    readings.iter().fold(0., |worst, &next| worst.max(next))
}

fn mean(readings: &[f64]) -> f64 {
    readings.iter().sum::<f64>() / readings.len() as f64
}

/// The shares of the pair's deal of `count`: two turns and the order.
fn shares(law: [i64; 3], pair: Pair, count: u64) -> Vec<Point> {
    let dealer = dealer(law, pair);
    (0..count).map(|dot| dealer.dot(dot, count)).collect()
}

/// The sum of the reciprocals of `law`'s three rests, the sum of their
/// products in pairs and their product: whole, because the rests are
/// units.
fn symmetric([constant, linear, square]: [i64; 3]) -> [i64; 3] {
    assert_eq!(constant.abs(), 1, "the rests are units");
    [-linear * constant, square * constant, -constant]
}

/// The law's discriminant: 49 for the heptagon and −23 for plastic.
fn discriminant([r, q, p]: [i64; 3]) -> i64 {
    p * p * q * q - 4 * q.pow(3) - 4 * p.pow(3) * r - 27 * r * r + 18 * p * q * r
}

/// The whole number `θ = x + yα` of the ring that a turn `aα + bα²` reads
/// across by: `[x, y] = [a + sb, −b]` with `s` the sum of the three
/// reciprocals. The turn's readings at two rests differ by the difference
/// of the two reciprocals times `θ` read at the third, because two
/// reciprocals sum to `s` less the third.
fn across(law: [i64; 3], [a, b]: [i64; 2]) -> [i64; 2] {
    [a + symmetric(law)[0] * b, -b]
}

/// `x + yα` read at each reciprocal.
fn read([x, y]: [i64; 2], at: [f64; 3]) -> [f64; 3] {
    at.map(|reciprocal| x as f64 + y as f64 * reciprocal)
}

/// The product of the three readings of `x + yα`, a whole number. One or
/// minus one marks a unit.
fn norm(law: [i64; 3], [x, y]: [i64; 2]) -> i64 {
    let [sum, pairs, product] = symmetric(law);
    x.pow(3) + sum * x * x * y + pairs * x * y * y + product * y.pow(3)
}

/// A complex number, real part first.
type Complex = [f64; 2];

fn times([a, b]: Complex, [c, d]: Complex) -> Complex {
    [a * c - b * d, a * d + b * c]
}

/// The plane product of two complex numbers: the real part of one times
/// the other's conjugate.
fn along([a, b]: Complex, [c, d]: Complex) -> f64 {
    a * c + b * d
}

/// The reciprocals of the rests of a law with one real rest: the real one,
/// read back from the dealer's first step, and the one of the complex pair
/// above the real line, from the three's sum and product.
fn reciprocals(law: [i64; 3]) -> (f64, Complex) {
    let [sum, _, product] = symmetric(law).map(|whole| whole as f64);
    let real = steps(law)[0] as f64 / CIRCLE;
    let half = (sum - real) / 2.;
    (real, [half, (product / real - half * half).sqrt()])
}

/// `x + yα` read at a complex reciprocal.
fn read_at([x, y]: [i64; 2], [real, imaginary]: Complex) -> Complex {
    [x as f64 + y as f64 * real, y as f64 * imaginary]
}

/// The long and the short axis of the ellipse that the unit circle becomes
/// under the plane's map to `(u · z, v · z)`.
fn axes(u: Complex, v: Complex) -> (f64, f64) {
    let (sum, cross) = (along(u, u) + along(v, v), u[0] * v[1] - u[1] * v[0]);
    let spread = (sum * sum - 4. * cross * cross).max(0.).sqrt();
    (((sum + spread) / 2.).sqrt(), ((sum - spread) / 2.).sqrt())
}

/// The two numbers a pair from a ring with a complex pair of readings
/// reads across by, read at the complex reciprocal. With `z` the complex
/// reading of a step times the difference of the real and the complex
/// reciprocal, the step's two turns are twice the plane products of `z`
/// with these two.
fn crossings(law: [i64; 3], pair: Pair) -> [Complex; 2] {
    let at = reciprocals(law).1;
    pair.map(|turn| read_at(across(law, turn), at))
}

/// The residual squeeze of such a pair where the chart stretches the
/// second turn `ratio` times as much as the first: the long axis over the
/// short of the ellipse that a circle of the complex reading becomes. It
/// is one only where the two crossings are square to each other and
/// `ratio` is the first's size over the second's.
fn residual([theta, eta]: [Complex; 2], ratio: f64) -> f64 {
    let (long, short) = axes(theta, eta.map(|part| part * ratio));
    long / short
}

/// The floor in spacings that the ring's lattice keeps under every squeeze
/// of its readings that keeps their product: `√3 / |D|^(1/6)`, by the
/// inequality of the arithmetic and geometric means on the squares of a
/// step's three readings, whose product is a whole number that is not
/// zero.
fn floor(law: [i64; 3]) -> f64 {
    3f64.sqrt() / (discriminant(law).unsigned_abs() as f64).powf(1. / 6.)
}

/// The share of the ball's heights where a pair that is the whole ring is
/// held from crowding by its floor: where the floor over the cube root of
/// the residual squeeze is 0.75 spacings or more. Read at the middles of
/// the [`GRID`] cells of height.
fn held(law: [i64; 3], pair: Pair) -> f64 {
    let crossings = crossings(law, pair);
    let even = (0..GRID).map(middle).filter(|&height| {
        let [longitude, upward, _] = stretch(height, 1.);
        floor(law) / residual(crossings, upward / longitude).cbrt() >= 0.75
    });
    even.count() as f64 / GRID as f64
}

/// How near its floor a ring with a complex pair of readings comes: the
/// least, over `pairs` that are the whole ring, four counts, twenty heights
/// and four radii, of the shortest stretched step over the floor less the
/// residual squeeze there. Panics if a step is under that bound. The step
/// is given the slack of its order, which is the index over the count:
/// the first reading over the count plus twice the complex reading's real
/// part over the count.
fn margin(law: [i64; 3], pairs: &[Pair]) -> f64 {
    let (real, complex) = reciprocals(law);
    let apart = (real - complex[0]).hypot(complex[1]);
    let mut closest = f64::INFINITY;
    for &pair in pairs {
        assert_eq!(index(pair), 1);
        let [theta, eta] = crossings(law, pair);
        for count in [1000, 100_000, 1_048_576, 16_384_000] {
            let steps = basis(turns(law, pair), count);
            for height in (0..GRID).step_by(8).map(middle) {
                for radius in [0.2, 0.5, 0.8, 1.] {
                    let stretch = stretch(height, radius);
                    let local = steps.map(|step| from_fn(|k| step[k] * stretch[k]));
                    let shortest = reduced(local)[0] / spacing(count as usize);
                    let squeeze = residual([theta, eta], stretch[1] / stretch[0]);
                    let (_, short) = axes(
                        theta.map(|part| 2. * stretch[0] * part),
                        eta.map(|part| 2. * stretch[1] * part),
                    );
                    let slack = 2. * stretch[2] / (count as f64 * short * apart);
                    let bound = floor(law) / squeeze.cbrt();
                    assert!(
                        shortest * (1. + slack) >= bound * (1. - 1e-9),
                        "{law:?} {pair:?} {count} {height} {radius}: {shortest} {bound} {slack}"
                    );
                    closest = closest.min(shortest * (1. + slack) / bound);
                }
            }
        }
    }
    closest
}

/// Where the pair's lattice lies against the chart's two turns. With three
/// real rests, where the readings at the second and third rests fall in
/// the plane of the two turns, in degrees from the first turn. With a
/// complex pair, the angle between the two crossings, the first's size
/// over the second's, and for a pair that is the whole ring its [`held`]
/// share.
fn lie(law: [i64; 3], pair: Pair) -> String {
    let Some(rests) = cover::real_rests(law) else {
        let [theta, eta] = crossings(law, pair);
        let (first, second) = (along(theta, theta).sqrt(), along(eta, eta).sqrt());
        let angle = (along(theta, eta) / (first * second)).acos().to_degrees();
        let held = match index(pair) {
            1 => format!("{:5.1}", 100. * held(law, pair)),
            _ => String::from("    -"),
        };
        return format!(
            "square {angle:6.1} ratio {:7.3} held {held}",
            first / second
        );
    };
    let at = rests.map(|rest| 1. / rest);
    let [first, second] = pair.map(|turn| read(across(law, turn), at));
    let axes = [second[2].atan2(first[2]), second[1].atan2(first[1])].map(f64::to_degrees);
    format!("axes {:6.1} {:6.1}", axes[0], axes[1])
}

fn name(pair: Pair) -> String {
    let [[a, b], [c, d]] = pair;
    format!("({a},{b}) ({c},{d})")
}

#[test]
fn fourteen_by_powers_is_a_pair_of_the_search_with_both_turns_reversed() {
    // Each step is the odd number nearest its own turn, and the turns are
    // each other's reverse, so the steps are too.
    let [fourteen, mirrored] = [steps(FOURTEEN), turns(SEVEN, MIRRORED)];
    for k in 0..2 {
        assert_eq!(fourteen[k].wrapping_add(mirrored[k]), 0, "turn {k}");
    }
    assert!(searched().contains(&POWERS) && searched().contains(&MIRRORED));
}

/// The crowded dots of [`LEADER`] dealt by the library at 100,000 in the
/// ball, and those of them in the caps.
#[test]
fn the_least_crowded_pair_dealt_by_the_library_crowds_740_of_100_000() {
    let (_, _, crowded, caps) = figures(ball(&shares(SEVEN, LEADER, 100_000)));
    assert_eq!([crowded, caps], [740, 739]);
}

/// The crowded dots of plastic's exchanged turns dealt by the library at
/// 100,000 in the ball, every one of them in the caps.
#[test]
fn plastics_exchanged_turns_dealt_by_the_library_crowd_1_610_of_100_000() {
    let (_, _, crowded, caps) = figures(ball(&shares(PLASTIC, SWAPPED, 100_000)));
    assert_eq!([crowded, caps], [1_610, 1_610]);
}

#[test]
fn no_turn_of_the_search_lies_along_a_reading() {
    let at = cover::real_rests(SEVEN)
        .expect("three real rests")
        .map(|rest| 1. / rest);
    for turn in searched().into_iter().flatten() {
        let reads = at.map(|x| turn[0] as f64 * x + turn[1] as f64 * x * x);
        let theta = read(across(SEVEN, turn), at);
        // The shear's two entries for this turn.
        assert!((reads[0] - reads[1] - (at[0] - at[1]) * theta[2]).abs() < 1e-12);
        assert!((reads[0] - reads[2] - (at[0] - at[2]) * theta[1]).abs() < 1e-12);
        // A reading of θ is zero only if the whole product is.
        let whole = norm(SEVEN, across(SEVEN, turn));
        assert_ne!(whole, 0);
        let product: f64 = theta.iter().product();
        assert!((product - whole as f64).abs() < 1e-9 * product.abs().max(1.));
    }
}

#[test]
fn the_square_and_the_step_less_four_squares_read_across_by_units() {
    let rests = cover::real_rests(SEVEN).expect("three real rests");
    let at = rests.map(|rest| 1. / rest);
    // α² reads across by −(2 + α) and α − 4α² by 9 + 4α.
    let [theta, eta] = LEADER.map(|turn| across(SEVEN, turn));
    assert_eq!([theta, eta], [[-2, -1], [9, 4]]);
    assert_eq!([norm(SEVEN, theta), norm(SEVEN, eta)], [1, 1]);
    // In the rest r these are −(1 + 2r)/r and (1 + 2r)².
    let reads = [theta, eta].map(|number| read(number, at));
    for (k, rest) in rests.into_iter().enumerate() {
        let unit = 1. + 2. * rest;
        assert!((reads[0][k] + unit / rest).abs() < 1e-12);
        assert!((reads[1][k] - unit * unit).abs() < 1e-12);
    }
}

#[test]
fn the_shortest_step_of_a_pair_is_the_closest_pair_of_its_dealt_dots() {
    let count = 2000;
    for (law, pair) in [
        (SEVEN, MIRRORED),
        (SEVEN, [[1, -4], [3, 2]]),
        (SEVEN, [[2, 1], [1, -1]]),
        (PLASTIC, SWAPPED),
        (PLASTIC, [[2, 1], [1, -3]]),
    ] {
        let dots = shares(law, pair, count);
        let round = |turn: f64| turn - turn.round();
        let mut closest = f64::INFINITY;
        for (at, p) in dots.iter().enumerate() {
            for q in &dots[..at] {
                let step = [round(p[0] - q[0]), round(p[1] - q[1]), p[2] - q[2]];
                closest = closest.min(step.iter().map(|x| x * x).sum());
            }
        }
        let dealt = closest.sqrt() * (count as f64).cbrt();
        let shortest = minima(turns(law, pair), count)[0].length(count);
        assert!(
            (dealt - shortest).abs() < 1e-9,
            "{pair:?}: {dealt} {shortest}"
        );
    }
}

#[test]
fn plastics_turns_read_across_by_one_complex_number_each_never_square() {
    assert!(cover::real_rests(PLASTIC).is_none());
    assert_eq!(symmetric(PLASTIC), [-1, 0, 1]);
    assert_eq!([discriminant(SEVEN), discriminant(PLASTIC)], [49, -23]);
    let (real, complex) = reciprocals(PLASTIC);
    // Both reciprocals are rests of y³ + y² − 1.
    let cube = times(times(complex, complex), complex);
    let squared = times(complex, complex);
    assert!((real.powi(3) + real * real - 1.).abs() < 1e-12);
    assert!((cube[0] + squared[0] - 1.).hypot(cube[1] + squared[1]) < 1e-12);
    let apart = [real - complex[0], -complex[1]];
    let mut nearest = f64::INFINITY;
    for pair in searched() {
        for [a, b] in pair {
            let number = across(PLASTIC, [a, b]);
            assert_eq!(number, [a - b, -b]);
            // The turn at the real reciprocal less the turn at the complex
            // one is their difference times θ at the conjugate.
            let turn = |x: Complex| -> Complex {
                let square = times(x, x);
                from_fn(|k| a as f64 * x[k] + b as f64 * square[k])
            };
            let (here, there) = (turn([real, 0.]), turn(complex));
            let theta = read_at(number, complex);
            let across = times(apart, [theta[0], -theta[1]]);
            assert!((here[0] - there[0] - across[0]).hypot(here[1] - there[1] - across[1]) < 1e-12);
            // The whole product is the real reading times the complex
            // one's size squared, and is not zero.
            let whole = norm(PLASTIC, number);
            assert_ne!(whole, 0);
            let product = (number[0] as f64 + number[1] as f64 * real) * along(theta, theta);
            assert!((product - whole as f64).abs() < 1e-9 * product.abs().max(1.));
        }
        let [theta, eta] = crossings(PLASTIC, pair);
        let cosine = along(theta, eta) / (along(theta, theta) * along(eta, eta)).sqrt();
        nearest = nearest.min(cosine.abs());
    }
    // Never square to each other.
    assert!(nearest > 1e-6, "{}", nearest.asin().to_degrees());
    println!(
        "nearest to square: {:.4} degrees",
        nearest.asin().to_degrees()
    );
}

#[test]
fn a_pair_from_plastics_ring_keeps_its_floor_less_the_residual_squeeze() {
    assert!((floor(SEVEN) - 0.905_4).abs() < 1e-4 && (floor(PLASTIC) - 1.027_1).abs() < 1e-4);
    // At the equator the chart stretches height 1/π times as much as
    // longitude. By powers the residual squeeze there is past what the
    // floor can take, (floor / 0.75)³ = 2.568; with the turns exchanged
    // it is within, and stays so over every height outside the caps.
    let equator = |pair| residual(crossings(PLASTIC, pair), 1. / PI);
    assert!((equator(POWERS) - 4.224).abs() < 1e-3 && (equator(SWAPPED) - 2.417).abs() < 1e-3);
    assert!((equator([[0, 1], [1, 1]]) - 2.582).abs() < 1e-3);
    assert_eq!(
        [held(PLASTIC, POWERS), held(PLASTIC, SWAPPED)],
        [0.325, 0.9125]
    );
    // The bound is not idle: somewhere a step comes within a tenth of it.
    let closest = margin(
        PLASTIC,
        &[POWERS, SWAPPED, [[1, 1], [1, 2]], [[2, 1], [1, 1]]],
    );
    assert!(closest < 1.1, "{closest}");
}

#[test]
fn three_more_rings_with_a_complex_pair_keep_the_floor_their_discriminant_gives() {
    // x³ − x² − 1, x³ − x² − x − 1 and x³ − 2x² − 1.
    for (law, whole, least) in [
        ([-1, 0, -1], -31, 0.977_2),
        ([-1, -1, -1], -44, 0.921_8),
        ([-1, 0, -2], -59, 0.877_8),
    ] {
        assert!(cover::real_rests(law).is_none());
        assert_eq!(discriminant(law), whole);
        assert!((floor(law) - least).abs() < 1e-4, "{}", floor(law));
        // The floor is not idle for these rings either: a step comes
        // within half a per cent of it.
        let closest = margin(law, &[POWERS, SWAPPED]);
        assert!(closest < 1.005, "{closest}");
        println!(
            "{whole}: floor {:.4}, nearest step {closest:.4} of it",
            floor(law)
        );
    }
}

#[test]
fn the_crystal_reads_under_a_twentieth_of_a_per_cent_at_every_doubling() {
    let readings: Vec<f64> = ladder()
        .step_by(16)
        .map(|count| stretched(square(count as f64), count))
        .collect();
    println!("the crystal's readings: {readings:?}");
    assert!(worst(&readings) < 0.000_5, "{readings:?}");
}

/// One ring's search.
struct Search<'a> {
    /// The ring's law, read at its greatest rest.
    law: [i64; 3],
    /// Pairs listed whatever their rank.
    listed: &'a [Pair],
    /// Pairs dealt beside the leaders.
    dealt: &'a [Pair],
    /// Laws dealt by powers beside every row.
    powers: &'a [(&'a str, [i64; 3])],
    /// Pairs of another ring dealt beside every row.
    others: &'a [(&'a str, [i64; 3], Pair)],
}

impl Search<'_> {
    /// Prints both rankings of every pair of the search by its stretch
    /// readings, then the leaders and the rows beside them dealt in the
    /// ball.
    fn run(&self) {
        let law = self.law;
        let [first, second] = steps(law).map(|step| step as f64 / CIRCLE);
        match cover::real_rests(law) {
            Some(rests) => println!(
                "alpha {first:.12}, alpha squared {second:.12}; reciprocals at the three rests {:.6?}",
                rests.map(|rest| 1. / rest)
            ),
            None => println!(
                "alpha {first:.12}, alpha squared {second:.12}; the complex reciprocal {:.6?}; floor {:.4}; the chart's stretch of height over longitude runs from {:.4} at the equator",
                reciprocals(law).1,
                floor(law),
                1. / PI
            ),
        }
        let pairs = searched();
        println!(
            "{} pairs with coefficients within {BOUND}, {} of them the whole ring",
            pairs.len(),
            pairs.iter().filter(|&&pair| index(pair) == 1).count()
        );
        let rows: Vec<(Pair, Vec<f64>)> = (pairs.iter())
            .map(|&pair| (pair, readings(law, pair)))
            .collect();
        let line = |rank: usize, (pair, readings): &(Pair, Vec<f64>)| {
            let [theta, eta] = pair.map(|turn| across(law, turn));
            let each: Vec<_> = readings
                .iter()
                .map(|share| format!("{:.1}", 100. * share))
                .collect();
            println!(
                "  {rank:>4} {:>14} index {:>2} norms {:>4} {:>4} worst {:5.1} mean {:5.1} {} | {}",
                name(*pair),
                index(*pair),
                norm(law, theta),
                norm(law, eta),
                100. * worst(readings),
                100. * mean(readings),
                lie(law, *pair),
                each.join(" ")
            );
        };
        let mut dealt = self.dealt.to_vec();
        let mut hardest = 0;
        for (which, (title, score)) in [
            ("by worst reading", worst as fn(&[f64]) -> f64),
            ("by mean reading", mean),
        ]
        .into_iter()
        .enumerate()
        {
            let mut ranked: Vec<_> = rows.iter().collect();
            ranked.sort_by(|a, b| score(&a.1).total_cmp(&score(&b.1)));
            if !dealt.contains(&ranked[0].0) {
                dealt.push(ranked[0].0);
            }
            if which == 0 {
                // The doubling where the best pair by worst reading reads
                // worst.
                let readings = &ranked[0].1;
                let at = (0..readings.len())
                    .max_by(|&a, &b| readings[a].total_cmp(&readings[b]))
                    .expect("a reading");
                hardest = ladder().step_by(16).nth(at).expect("a doubling");
            }
            println!("best pairs {title}, per cent crowded at each doubling from 1,000");
            for (rank, row) in ranked.iter().enumerate() {
                if rank < 12 || self.listed.contains(&row.0) {
                    line(rank + 1, row);
                }
            }
            let whole = ranked
                .iter()
                .position(|row| index(row.0) == 1)
                .expect("a pair spanning the ring");
            println!("  the best pair that is the whole ring:");
            line(whole + 1, ranked[whole]);
            let under: Vec<usize> = [0.01, 0.05, 0.1]
                .map(|limit| ranked.iter().filter(|row| score(&row.1) < limit).count())
                .to_vec();
            println!("  pairs under 1, 5 and 10 per cent: {under:?}");
        }

        println!(
            "dealt in the ball: stretch reading | crowded and its share, of them in the caps, closest pair, largest hole"
        );
        for count in [100_000, 1_048_576, hardest] {
            let show = |name: &str, model: f64, points: Vec<Point>| {
                let (pair, hole, crowded, caps) = figures(points);
                println!(
                    "  {count:>9} {name:>22}: {:6.2}% | {crowded:>7} {:.3}%, caps {caps:>6}, pair {pair:.4}, hole {hole:.4}",
                    100. * model,
                    100. * crowded as f64 / count as f64
                );
            };
            show(
                "crystal",
                stretched(square(count as f64), count),
                ball(&deal(None, count)),
            );
            for &(name, law) in self.powers {
                let model = stretched(basis(steps(law), count), count);
                show(name, model, ball(&deal(Some(law), count)));
            }
            for &(name, law, pair) in self.others {
                let model = stretched(basis(turns(law, pair), count), count);
                show(name, model, ball(&shares(law, pair, count)));
            }
            for &pair in &dealt {
                let model = stretched(basis(turns(law, pair), count), count);
                show(&name(pair), model, ball(&shares(law, pair, count)));
            }
        }
    }
}

/// Run with:
/// `cargo test --release --features experimental --lib -- --ignored two_turn_steps_from_one_ring --nocapture --test-threads=1`
#[test]
#[ignore = "survey: searches pairs of turn steps and deals the best in the ball"]
fn two_turn_steps_from_one_ring() {
    Search {
        law: SEVEN,
        listed: &[POWERS, MIRRORED],
        dealt: &[MIRRORED, SWAPPED],
        powers: &[("seven by powers", SEVEN), ("fourteen by powers", FOURTEEN)],
        others: &[],
    }
    .run();
}

/// Run with:
/// `cargo test --release --features experimental --lib -- --ignored two_turn_steps_from_plastics_ring --nocapture --test-threads=1`
#[test]
#[ignore = "survey: searches pairs of turn steps and deals the best in the ball"]
fn two_turn_steps_from_plastics_ring() {
    Search {
        law: PLASTIC,
        listed: &[POWERS, SWAPPED],
        dealt: &[SWAPPED],
        powers: &[("plastic by powers", PLASTIC)],
        others: &[("seven (0,1) (1,-4)", SEVEN, LEADER)],
    }
    .run();
}

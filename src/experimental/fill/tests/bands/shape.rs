//! A deal by powers as a lattice in the cube of shares, against the count.

use super::{Point, ball, cross, crowded_count, deal, dot, spacing};
use crate::cover;
use core::{array::from_fn, f64::consts::PI};
use std::{format, println, vec::Vec};

mod midpoint;
mod pairs;

/// The heptagon's law `x³ + x² − 2x − 1`.
const SEVEN: [i64; 3] = [-1, -2, 1];
/// The 14-gon's law `x³ − x² − 2x + 1`.
const FOURTEEN: [i64; 3] = [1, -2, -1];
/// Plastic's law `x³ − x − 1`.
const PLASTIC: [i64; 3] = [-1, -1, 0];
/// `2⁶⁴`, the dealer's circle.
const CIRCLE: f64 = 18_446_744_073_709_551_616.;

/// The dealer's two turn steps on the `2⁶⁴` circle.
fn steps(law: [i64; 3]) -> [u64; 2] {
    let dealer = cover::powers(law).expect("a rest above one");
    [dealer.steps()[0], dealer.steps()[1]]
}

/// The difference of two dots `index` apart: each turn's on the `2⁶⁴`
/// circle, taken the short way round.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Step {
    index: u64,
    turns: [i64; 2],
}

impl Step {
    fn of(steps: [u64; 2], index: u64) -> Self {
        let turns = steps.map(|step| index.wrapping_mul(step) as i64);
        Self { index, turns }
    }

    /// The squared length in the cube of shares times `(2⁶⁴ · count)²`, as
    /// a 128-bit high part and a 64-bit low part. Exact below `2²⁵`.
    fn size(self, count: u64) -> (u128, u64) {
        assert!(count < 1 << 25 && self.index < 1 << 25);
        let flat: u128 = (self.turns.iter())
            .map(|turn| u128::from(turn.unsigned_abs()).pow(2))
            .sum();
        let square = u128::from(count).pow(2);
        let low = (flat & u128::from(u64::MAX)) * square;
        let high = (flat >> 64) * square + (low >> 64) + (u128::from(self.index).pow(2) << 64);
        (high, low as u64)
    }

    /// The length with the cube root of one dot's share of the cube as the
    /// unit.
    fn length(self, count: u64) -> f64 {
        let (high, low) = self.size(count);
        let size = high as f64 * CIRCLE + low as f64;
        size.sqrt() / CIRCLE / count as f64 * (count as f64).cbrt()
    }

    /// The whole numbers behind the step: its index and the whole turns
    /// taken off each turn.
    fn whole(self, steps: [u64; 2]) -> [i128; 3] {
        let off = |k: usize| {
            (i128::from(self.index) * i128::from(steps[k]) - i128::from(self.turns[k])) >> 64
        };
        [i128::from(self.index), off(0), off(1)]
    }

    fn shares(self, count: u64) -> Point {
        let [first, second] = self.turns.map(|turn| turn as f64 / CIRCLE);
        [first, second, self.index as f64 / count as f64]
    }
}

/// Whether `next` lies outside the span of the independent `kept`.
fn free(kept: &[[i128; 3]], next: [i128; 3]) -> bool {
    let across = |u: [i128; 3], v: [i128; 3]| {
        [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ]
    };
    match *kept {
        [] => true,
        [u] => across(u, next) != [0; 3],
        [u, v] => {
            (across(u, v).iter().zip(next))
                .map(|(a, b)| a * b)
                .sum::<i128>()
                != 0
        }
        _ => false,
    }
}

/// The three shortest independent steps between dots of the deal of
/// `count`, shortest first, decided in whole numbers. A step of index `k`
/// is at least `k / count` long, so the search ends where that alone
/// exceeds the third. Only the short way round is tried for an index, the
/// others being over half a share long, so the third must be under that;
/// and the three stand for pairs of dots only while its index is below
/// `count`.
fn minima(steps: [u64; 2], count: u64) -> [Step; 3] {
    let mut best: Vec<Step> = Vec::with_capacity(4);
    for index in 1.. {
        if best.len() == 3 {
            let third = best[2].size(count);
            if (u128::from(index).pow(2) << 64, 0) > third {
                break;
            }
            if Step::of(steps, index).size(count) >= third {
                continue;
            }
        }
        best.push(Step::of(steps, index));
        best.sort_by_key(|step| step.size(count));
        let mut kept: Vec<[i128; 3]> = Vec::with_capacity(3);
        best.retain(|step| {
            let whole = step.whole(steps);
            let keep = free(&kept, whole);
            if keep {
                kept.push(whole);
            }
            keep
        });
    }
    assert!(best[2].index < count && best[2].size(count).0 < u128::from(count).pow(2) << 62);
    [best[0], best[1], best[2]]
}

fn lengths(steps: [u64; 2], count: u64) -> [f64; 3] {
    minima(steps, count).map(|step| step.length(count))
}

fn basis(steps: [u64; 2], count: u64) -> [Point; 3] {
    minima(steps, count).map(|step| step.shares(count))
}

/// The counts `1000 · 2^(j/16)` to the nearest whole number, from 1,000 to
/// 17,109,382.
fn ladder() -> impl Iterator<Item = u64> {
    (0..=225).map(|j| (1000. * 2f64.powf(f64::from(j) / 16.)).round() as u64)
}

/// Shorten each basis step by the others until none can be shortened.
fn shorten(mut basis: [Point; 3]) -> [Point; 3] {
    let moves = [-1., 0., 1.];
    loop {
        let mut shorter = false;
        for i in 0..3 {
            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
            for (a, b) in moves.iter().flat_map(|a| moves.iter().map(move |b| (a, b))) {
                let next: Point = from_fn(|m| basis[i][m] + a * basis[j][m] + b * basis[k][m]);
                if dot(next, next) < dot(basis[i], basis[i]) * (1. - 1e-12) {
                    basis[i] = next;
                    shorter = true;
                }
            }
        }
        if !shorter {
            break;
        }
    }
    basis
}

/// Lengths of the three shortest independent steps, shortest first.
fn reduced(basis: [Point; 3]) -> [f64; 3] {
    let mut lengths = shorten(basis).map(|step| dot(step, step).sqrt());
    lengths.sort_by(f64::total_cmp);
    lengths
}

/// The three shortest independent steps of the lattice on `basis`, with
/// the cube root of one dot's room as the unit.
fn shape(basis: [Point; 3]) -> [f64; 3] {
    let room = dot(cross(basis[0], basis[1]), basis[2]).abs().cbrt();
    reduced(basis).map(|length| length / room)
}

/// The two turns of a deal by powers as combinations of the readings at
/// the law's two other rests, where all three are real: turn `k` of the
/// whole numbers read `ξ` is `Σ ξⱼ (r₁⁻ᵏ − rⱼ⁻ᵏ)`.
fn shear(rests: [f64; 3]) -> [[f64; 2]; 2] {
    let [top, one, other] = rests.map(|rest| 1. / rest);
    [
        [top - one, top - other],
        [top * top - one * one, top * top - other * other],
    ]
}

/// The same where the two other rests are a complex pair `s`, `s̄`: the
/// turns as combinations of the real and imaginary parts of one reading
/// `z`, the first `2 Re z` and the second `2 Re(z · (1/r + 1/s))`. The real
/// rest is read back from the dealer's first step, and the pair from the
/// law's sum and product of rests.
fn paired(law: [i64; 3], steps: [u64; 2]) -> [[f64; 2]; 2] {
    let turn = steps[0] as f64 / CIRCLE;
    let real = (-(law[2] as f64) - 1. / turn) / 2.;
    let square = -(law[0] as f64) * turn;
    let imaginary = (square - real * real).sqrt();
    [
        [2., 0.],
        [2. * (turn + real / square), 2. * imaginary / square],
    ]
}

/// Undo the turn shear but keep k/n, not the ideal first reading divided by n.
fn framed(basis: [Point; 3], shear: [[f64; 2]; 2]) -> [f64; 3] {
    let [[a, b], [c, d]] = shear;
    let size = a * d - b * c;
    shape(basis.map(|[first, second, order]| {
        [
            (d * first - b * second) / size,
            (a * second - c * first) / size,
            order,
        ]
    }))
}

/// The lattice of a deal at rests in the cube of shares: the turn at the
/// first rest, and the readings at the two others, each less the turn,
/// across windows `wide`.
fn at_rests(rests: [f64; 3], wide: [f64; 2]) -> [Point; 3] {
    let read = |power: i32| {
        let [turn, reach, climb] = rests.map(|rest| rest.powi(power));
        [turn, (reach - turn) / wide[0], (climb - turn) / wide[1]]
    };
    [read(1), read(2), [1., 0., 0.]]
}

/// How many cells of height, and of order, the stretch reading takes.
const GRID: usize = 160;

/// What the ball's chart does to the three shares at a height share
/// `height` and a radius `radius` of the unit ball. It sends a turn, a
/// height and an order to longitude, height along the axis and radius
/// cubed, so at height `μ = 2·height − 1` of the unit sphere and radius `ρ`
/// it stretches them by `2πρ√(1 − μ²)`, `2ρ / √(1 − μ²)` and `1 / (3ρ²)`.
fn stretch(height: f64, radius: f64) -> Point {
    let ring = (4. * height * (1. - height)).sqrt();
    [
        2. * PI * radius * ring,
        2. * radius / ring,
        1. / (3. * radius * radius),
    ]
}

/// The middle of cell `cell` of [`GRID`], as a share.
fn middle(cell: usize) -> f64 {
    (cell as f64 + 0.5) / GRID as f64
}

/// The share of the ball where the chart's [`stretch`] brings some step of
/// the lattice under 0.75 spacings. Read at the middles of a [`GRID`] by
/// [`GRID`] grid of height and order, each cell an equal volume.
fn stretched(basis: [Point; 3], count: u64) -> f64 {
    let limit = 0.75 * spacing(count as usize);
    let mut crowded = 0;
    for height in (0..GRID).map(middle) {
        for radius in (0..GRID).map(|cell| middle(cell).cbrt()) {
            let stretch = stretch(height, radius);
            let local = basis.map(|step| from_fn(|k| step[k] * stretch[k]));
            crowded += usize::from(reduced(local)[0] < limit);
        }
    }
    crowded as f64 / (GRID * GRID) as f64
}

/// The share of the dealt dots whose nearest neighbour in the ball is
/// under 0.75 spacings.
fn crowded(shares: &[Point]) -> f64 {
    let count = shares.len();
    crowded_count(&ball(shares), 0.75 * spacing(count)) as f64 / count as f64
}

/// The largest change of any of the three lengths `read` gives between a
/// ladder count and its rounded multiple, for products below 17 million.
fn change(read: impl Fn(u64) -> [f64; 3], factor: f64) -> f64 {
    ladder()
        .filter(|&count| count as f64 * factor < 1.7e7)
        .map(|count| {
            let (here, there) = (read(count), read((count as f64 * factor).round() as u64));
            (0..3).fold(0f64, |worst, k| worst.max((there[k] / here[k] - 1.).abs()))
        })
        .fold(0., f64::max)
}

/// The logarithms of the sizes of the heptagon's number `c` at its three
/// rests, and of its mate `c² − 2`, which reads at each rest what `c`
/// reads at the next.
fn unit_logs() -> [[f64; 3]; 2] {
    let rests = cover::real_rests(SEVEN).expect("three real rests");
    let own = rests.map(|rest| rest.abs().ln());
    let mate = rests.map(|rest| (rest * rest - 2.).abs().ln());
    [own, mate]
}

/// The factor of the count that squeezes the top reading against the mean
/// of the two others as much as the unit `c^own · (c² − 2)^mate` does: the
/// unit's shrink of the top reading to the power 3/2. Seven and fourteen
/// by powers nearly repeat at the unit `c · (c² − 2)⁴`, which
/// shrinks the top reading by `e^−3.0176` and grows the two others by
/// `e^1.5459` and `e^1.4718`.
fn squeeze(own: i32, mate: i32) -> f64 {
    let [c, other] = unit_logs();
    (-1.5 * (f64::from(own) * c[0] + f64::from(mate) * other[0])).exp()
}

/// The heptagon's lattice at rests with its two windows grown `times` by
/// the mate's two outer readings over its top one, from 40 each, and the
/// count that fills them.
fn grown(times: i32) -> ([Point; 3], f64) {
    let rests = cover::real_rests(SEVEN).expect("three real rests");
    let [_, mate] = unit_logs();
    let wide = [1, 2].map(|k| 40. * (f64::from(times) * (mate[k] - mate[0])).exp());
    let room = (rests[0] - rests[1]) * (rests[0] - rests[2]) * (rests[1] - rests[2]);
    (at_rests(rests, wide), wide[0] * wide[1] / room.abs())
}

/// The same lattice with equal windows that hold `count` dots.
fn square(count: f64) -> [Point; 3] {
    let rests = cover::real_rests(SEVEN).expect("three real rests");
    let room = (rests[0] - rests[1]) * (rests[0] - rests[2]) * (rests[1] - rests[2]);
    at_rests(rests, [(count * room.abs()).sqrt(); 2])
}

fn apart(u: [f64; 3], v: [f64; 3]) -> f64 {
    (0..3).fold(0f64, |worst, k| worst.max((u[k] - v[k]).abs()))
}

#[test]
fn the_shortest_step_is_the_closest_pair_of_the_dealt_dots() {
    let count = 2000;
    for law in [SEVEN, FOURTEEN, PLASTIC] {
        let dealer = cover::powers(law).expect("a rest above one");
        let dots: Vec<Point> = (0..count).map(|i| dealer.dot(i, count)).collect();
        let round = |turn: f64| turn - turn.round();
        let mut closest = f64::INFINITY;
        for (at, p) in dots.iter().enumerate() {
            for q in &dots[..at] {
                let step = [round(p[0] - q[0]), round(p[1] - q[1]), p[2] - q[2]];
                closest = closest.min(dot(step, step));
            }
        }
        let dealt = closest.sqrt() * (count as f64).cbrt();
        let shortest = minima(steps(law), count)[0].length(count);
        assert!(
            (dealt - shortest).abs() < 1e-9,
            "{law:?}: {dealt} {shortest}"
        );
    }
}

#[test]
fn the_ideal_heptagon_has_matching_shapes_without_a_period() {
    let rests = cover::real_rests(SEVEN).unwrap();
    let alpha = rests.map(f64::recip);
    // Trace-dual columns up to their common determinant, not the dealer's
    // k/n approximation. The common factor drops out of shape.
    let rows = [[1.; 3], alpha, alpha.map(|x| x * x)];
    let dual: [Point; 3] = from_fn(|i| cross(rows[(i + 1) % 3], rows[(i + 2) % 3]));
    let ideal = |n: f64| shape(dual.map(|[x, y, z]| [x / n, y, z]));
    let [a, b, d] = rests.map(|x| (x * x - 2.).recip().abs());
    let (n, m) = (d / b, a / d);
    assert!(1. < n && n < m);
    for j in [1, 2, 4] {
        assert!(apart(ideal(n.powi(j)), ideal(m.powi(j))) < 1e-10);
    }
    assert!(apart(ideal(2. * n), ideal(2. * m)) > 1e-3);
}

#[test]
fn seven_and_fourteen_are_one_lattice_in_the_frame_of_their_ring() {
    for count in [1000, 100_000, 1_048_576] {
        let [seven, fourteen] = [SEVEN, FOURTEEN].map(|law| {
            let rests = cover::real_rests(law).expect("three real rests");
            framed(basis(steps(law), count), shear(rests))
        });
        assert!(
            apart(seven, fourteen) < 1e-9,
            "{count}: {seven:?} {fourteen:?}"
        );
    }
    let [seven, fourteen] = [SEVEN, FOURTEEN].map(|law| lengths(steps(law), 1_048_576));
    assert!(apart(seven, fourteen) > 0.05, "{seven:?} {fourteen:?}");
}

#[test]
fn plastic_repeats_at_each_return_in_the_frame_of_its_ring_and_not_in_shares() {
    let turns = steps(PLASTIC);
    let back = (CIRCLE / turns[0] as f64).powf(1.5);
    let again = (1000. * back).round() as u64;
    let frame = paired(PLASTIC, turns);
    let ring = [1000, again].map(|count| framed(basis(turns, count), frame));
    let flat = [1000, again].map(|count| lengths(turns, count));
    assert!(apart(ring[0], ring[1]) < 2e-3, "{ring:?}");
    assert!(apart(flat[0], flat[1]) > 3e-2, "{flat:?}");
}

#[test]
fn windows_grown_along_a_unit_settle_on_one_shape() {
    let [(third, count), (fourth, more)] = [3, 4].map(grown);
    assert!(apart(shape(third), shape(fourth)) < 2e-3);
    assert!(apart(shape(square(count)), shape(square(more))) > 2e-2);
}

/// Run with:
/// `cargo test --release --features experimental --lib -- --ignored by_powers_against_the_count --nocapture --test-threads=1`
#[test]
#[ignore = "survey: under a minute in release"]
fn by_powers_against_the_count() {
    let laws = [
        ("seven", SEVEN),
        ("fourteen", FOURTEEN),
        ("plastic", PLASTIC),
    ];
    let turns = laws.map(|(_, law)| steps(law));
    println!("steps on the 2^64 circle");
    for ((name, _), steps) in laws.iter().zip(turns) {
        println!("  {name:>8} {:#018x} {:#018x}", steps[0], steps[1]);
    }
    let row = |count: u64| {
        let read = turns.map(|steps| {
            let [a, b, c] = lengths(steps, count);
            format!("{a:.4} {b:.4} {c:.4}")
        });
        println!("  {count:>9} | {}", read.join(" | "));
    };

    println!("three shortest independent steps in spacings: seven | fourteen | plastic");
    ladder().for_each(row);
    println!("named counts");
    [100_000, 1_048_576].into_iter().for_each(row);
    println!("least and greatest over the ladder, shortest step first");
    for ((name, _), steps) in laws.iter().zip(turns) {
        let mut range = [(f64::INFINITY, 0f64); 3];
        for count in ladder() {
            for (k, length) in lengths(steps, count).into_iter().enumerate() {
                range[k] = (range[k].0.min(length), range[k].1.max(length));
            }
        }
        let [a, b, c] = range.map(|(least, greatest)| format!("{least:.4} to {greatest:.4}"));
        println!("  {name:>8} {a} | {b} | {c}");
    }

    println!("largest change of a step between a count and a multiple of it");
    let back = (CIRCLE / turns[2][0] as f64).powf(1.5);
    let frame = paired(PLASTIC, turns[2]);
    for (name, factor) in [("one return", back), ("nine returns", back.powi(9))] {
        let flat = change(|count| lengths(turns[2], count), factor);
        let ring = change(|count| framed(basis(turns[2], count), frame), factor);
        println!(
            "  plastic x{factor:.4} ({name}): shares {:.2}% ring {:.2}%",
            100. * flat,
            100. * ring
        );
    }
    let [own, mate] = unit_logs();
    println!("  unit logs {own:.4?} and {mate:.4?}");
    let factors = [(1, 4), (0, 2), (1, 2)].map(|(own, mate)| squeeze(own, mate));
    for (law, (name, _)) in laws.iter().enumerate().take(2) {
        let rests = cover::real_rests(laws[law].1).expect("three real rests");
        let [[a, b], [c, d]] = shear(rests);
        let axes = [c.atan2(a), d.atan2(b)].map(f64::to_degrees);
        println!("  {name} reads its two other rests along {axes:.1?} degrees from the first turn");
        for factor in factors {
            let flat = change(|count| lengths(turns[law], count), factor);
            let ring = change(
                |count| framed(basis(turns[law], count), shear(rests)),
                factor,
            );
            println!(
                "  {name} x{factor:.4}: shares {:.2}% ring {:.2}%",
                100. * flat,
                100. * ring
            );
        }
    }
    for factor in [2., 10., 50.] {
        let read = turns.map(|steps| 100. * change(|count| lengths(steps, count), factor));
        println!(
            "  control x{factor}: seven {:.2}% fourteen {:.2}% plastic {:.2}%",
            read[0], read[1], read[2]
        );
    }

    println!("crowded in the ball, per cent: lattice under the chart's stretch | dealt dots");
    let rests = cover::real_rests(SEVEN).expect("three real rests");
    for count in [100_000u64, 1_048_576] {
        for ((name, law), steps) in laws.iter().zip(turns) {
            let model = stretched(basis(steps, count), count);
            let dealt = crowded(&deal(Some(*law), count));
            println!(
                "  {count:>9} {name:>8} {:.2} | {:.2}",
                100. * model,
                100. * dealt
            );
        }
        let model = stretched(square(count as f64), count);
        let dealt = crowded(&deal(None, count));
        println!(
            "  {count:>9}  crystal {:.2} | {:.2}",
            100. * model,
            100. * dealt
        );
    }
    println!(
        "crowded by the chart's stretch at each doubling: seven | fourteen | plastic | crystal"
    );
    for count in ladder().step_by(16) {
        let read = turns.map(|steps| 100. * stretched(basis(steps, count), count));
        let crystal = 100. * stretched(square(count as f64), count);
        println!(
            "  {count:>9} | {:.1} | {:.1} | {:.1} | {crystal:.1}",
            read[0], read[1], read[2]
        );
    }

    println!("the heptagon at rests, windows grown along the mate | equal windows");
    println!("  rests {rests:.6?}");
    for times in 0..=4 {
        let (lattice, count) = grown(times);
        let [a, b, c] = shape(lattice);
        let [d, e, f] = shape(square(count));
        println!("  {count:>9.0} | {a:.4} {b:.4} {c:.4} | {d:.4} {e:.4} {f:.4}");
    }
}

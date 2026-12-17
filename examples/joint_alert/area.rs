//! An order-sensitive read of four already acquired pairs, not another sensor.
use super::{DAY, READ_PRICE_DENOMINATOR, RECORDED_TRAIN};

type Point = [i64; 2];
type Path = [Point; 4];
const BLOCK: usize = DAY / 4;
const BLOCKS: usize = 5 * DAY / BLOCK;
const BASE: usize = 36; // two zero flags and two three-way increments

fn minus(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

fn wedge(a: Point, b: Point) -> i128 {
    i128::from(a[0]) * i128::from(b[1]) - i128::from(a[1]) * i128::from(b[0])
}

fn area([a, b, c, d]: Path) -> i128 {
    wedge(minus(c, a), minus(d, b))
}

fn shoelace(p: Path) -> i128 {
    (0..4).map(|i| wedge(p[i], p[(i + 1) % 4])).sum()
}

fn witness() {
    for [x, y] in [[0, 0], [43, -19]] {
        let a = [x, y];
        let b = [x + 2, y];
        let c = [x, y + 3];
        for (p, expected) in [([a, b, c, a], 6), ([a, c, b, a], -6), ([a, b, c, b], 0)] {
            assert_eq!(area(p), expected);
            assert_eq!(shoelace(p), expected);
            assert_eq!(area(p.map(|[x, y]| [y, x])), -expected);
        }
    }
}

// Tie preference is the index order: flat, down, up.
fn sign(n: i128) -> usize {
    usize::from(n < 0) + 2 * usize::from(n > 0)
}

fn mode(count: [u32; 3], fallback: usize) -> usize {
    let peak = *count.iter().max().unwrap();
    if peak == 0 {
        fallback
    } else {
        count.iter().position(|&x| x == peak).unwrap()
    }
}

fn keys([a, b, c, d]: Path) -> (usize, [usize; 3]) {
    let base = ((2 * usize::from(d[0] == 0) + usize::from(d[1] == 0)) * 3
        + sign(i128::from(d[0] - a[0])))
        * 3
        + sign(i128::from(d[1] - a[1]));
    let p = [a, b, c, d];
    let extra = [area(p), i128::from(c[0] - b[0]), shoelace(p)];
    assert_eq!(extra[0], extra[2]);
    (base, extra.map(|x| 3 * base + sign(x)))
}

// Partition by target time first. Each score uses only four strictly earlier rows
// from its own partition. Swapping interior points never changes today's target.
fn cases(rows: &[Point], start: usize, swap: bool) -> impl Iterator<Item = (usize, Path, usize)> {
    rows.windows(5).enumerate().map(move |(i, w)| {
        let tick = start + i + 4;
        let mut p = [w[0], w[1], w[2], w[3]];
        let hash = (tick as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        if swap && (hash ^ (hash >> 32)) >> 63 != 0 {
            p.swap(1, 2);
        }
        (tick, p, sign(i128::from(w[4][0] - p[3][0])))
    })
}

#[derive(Default, Clone, Copy)]
struct Score {
    n: u32,
    errors: [u32; 3], // endpoints, +area, +ordinary lag
}

#[path = "../replay/paired_bill.rs"]
mod paired_bill;

fn trial(points: &[Point], swap: bool) {
    let (train, test) = points.split_at(RECORDED_TRAIN);
    let mut total = [0; 3];
    let mut base = [[0; 3]; BASE];
    let mut refined = [[[0; 3]; BASE * 3]; 3];
    for (_, path, truth) in cases(train, 0, swap) {
        let (b, k) = keys(path);
        total[truth] += 1;
        base[b][truth] += 1;
        for (table, key) in refined.iter_mut().zip(k) {
            table[key][truth] += 1;
        }
    }
    let global = mode(total, 0);
    let base = base.map(|v| mode(v, global) as u8);
    let refined = refined.map(|t| {
        std::array::from_fn::<_, { BASE * 3 }, _>(|i| mode(t[i], usize::from(base[i / 3])) as u8)
    });
    let mut blocks = [[Score::default(); 2]; BLOCKS];
    for (tick, path, truth) in cases(test, RECORDED_TRAIN, swap) {
        let (b, k) = keys(path);
        let guesses = [base[b], refined[0][k[0]], refined[1][k[1]]];
        assert_eq!(guesses[1], refined[2][k[2]]);
        let score = &mut blocks[(tick - RECORDED_TRAIN) / BLOCK][usize::from(truth != 0)];
        score.n += 1;
        for (error, guess) in score.errors.iter_mut().zip(guesses) {
            *error += u32::from(usize::from(guess) != truth);
        }
    }
    // Charge one new pair per target and the three warm-up pairs to block zero.
    let block_bills: [[u64; 3]; BLOCKS] = std::array::from_fn(|i| {
        let [flat, change] = blocks[i];
        let reads = 2 * (u64::from(flat.n + change.n) + 3 * u64::from(i == 0));
        std::array::from_fn(|k| {
            reads + READ_PRICE_DENOMINATOR * u64::from(flat.errors[k] + change.errors[k])
        })
    });
    let bills: [u64; 3] = std::array::from_fn(|k| block_bills.iter().map(|r| r[k]).sum());
    let reference = if bills[0] <= bills[2] { 0 } else { 2 };
    let mut both_strata_stressed = true;
    for (s, label) in ["steady", "change"].into_iter().enumerate() {
        let rows = blocks.map(|r| r[s]);
        let n = rows.iter().map(|r| r.n).sum::<u32>();
        let errors: [u32; 3] = std::array::from_fn(|a| rows.iter().map(|r| r.errors[a]).sum());
        if n == 0 {
            both_strata_stressed = false;
            println!("  {label}: n=0; no comparison");
            continue;
        }
        let gain = f64::from(errors[2]) / f64::from(n) - f64::from(errors[1]) / f64::from(n);
        let ss: f64 = rows
            .iter()
            .map(|r| {
                (f64::from(r.errors[2]) - f64::from(r.errors[1]) - gain * f64::from(r.n)).powi(2)
            })
            .sum();
        let half = 2.0 * (ss * BLOCKS as f64 / (BLOCKS - 1) as f64).sqrt() / f64::from(n);
        let stressed = errors[1..]
            .iter()
            .all(|&e| (0.2..=0.8).contains(&(f64::from(e) / f64::from(n))));
        both_strata_stressed &= n >= 100
            && [1, reference]
                .iter()
                .all(|&k| (0.2..=0.8).contains(&(f64::from(errors[k]) / f64::from(n))));
        println!(
            "  {label}: n={n} errors={errors:?}; lag minus area {:+.3} ± {:.3} pp; stressed={stressed}",
            100.0 * gain,
            100.0 * half
        );
    }
    let reads = 2 * (test.len() - 1);
    println!(
        "  scalar reads/arm={reads}; bills in 1/{READ_PRICE_DENOMINATOR} mistake units={bills:?}"
    );
    let (excess, half) = paired_bill::relative(block_bills.iter().map(|r| (r[1], r[reference])));
    let precise = half <= 1.0;
    println!(
        "  full track vs {}: excess={excess:+.3}% ± {half:.3} pp; observed within5={} within1={} ahead={}; precision1pp={precise} both_strata_stressed={both_strata_stressed} supported_within5={}",
        ["endpoints", "area", "lag"][reference],
        excess <= 5.0,
        excess <= 1.0,
        excess < 0.0,
        both_strata_stressed && precise && excess + half <= 5.0
    );
}

pub(super) fn run(rows: &[[u64; 4]]) {
    witness();
    assert_eq!(rows.len(), 7 * DAY);
    for i in [0, 2] {
        let points: Vec<_> = rows
            .iter()
            .map(|r| [r[i], r[i + 1]].map(|n| i64::from(u32::try_from(n).unwrap())))
            .collect();
        for (swap, label) in [(false, "ordered"), (true, "interior swap")] {
            println!("Google ({i},{}), {label}: endpoints / +area / +lag", i + 1);
            trial(&points, swap);
        }
    }
}

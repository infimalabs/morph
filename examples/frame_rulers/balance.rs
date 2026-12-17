//! Where in a window the golden part of a golden + plastic sum is quietest.
//! Least squares fits every seed, so each read has unit response to the golden
//! part and none to plastic. With unit white noise per word, the golden part at
//! tick k has variance −det[[G, c], [cᵀ, 0]] / det G: G is the Gram matrix of
//! the seed histories and c the golden part's row at tick k. A modeled result:
//! it says nothing about recorded noise, which need not be white or follow a law.
use morph::determinant_in_place;

/// Window lengths. Every elimination product through the longest fits in i128.
const WINDOWS: [usize; 5] = [5, 9, 13, 17, 21];
/// Seed words of the golden law; its histories come first among the columns.
const GOLDEN: usize = 2;
/// Seed words of the plastic law.
const PLASTIC: usize = 3;

type Next = fn(&[i128]) -> i128;

fn golden(h: &[i128]) -> i128 {
    h[h.len() - 1] + h[h.len() - 2]
}

fn plastic(h: &[i128]) -> i128 {
    h[h.len() - 2] + h[h.len() - 3]
}

/// One history per unit seed of each law, `len` words each.
fn columns(len: usize, laws: &[(usize, Next)]) -> Vec<Vec<i128>> {
    let mut columns = Vec::new();
    for &(order, next) in laws {
        for i in 0..order {
            let mut h: Vec<i128> = (0..order).map(|j| i128::from(i == j)).collect();
            while h.len() < len {
                h.push(next(&h));
            }
            columns.push(h);
        }
    }
    columns
}

/// Variance of the golden part at `tick`, as (numerator, denominator).
fn variance(columns: &[Vec<i128>], tick: usize) -> (i128, i128) {
    let dot = |a: &[i128], b: &[i128]| a.iter().zip(b).map(|(x, y)| x * y).sum();
    let mut gram: Vec<Vec<i128>> = columns
        .iter()
        .map(|a| columns.iter().map(|b| dot(a, b)).collect())
        .collect();
    let row: Vec<i128> = columns
        .iter()
        .enumerate()
        .map(|(i, h)| if i < GOLDEN { h[tick] } else { 0 })
        .collect();
    let mut bordered: Vec<Vec<i128>> = gram
        .iter()
        .zip(&row)
        .map(|(g, &c)| g.iter().copied().chain([c]).collect())
        .collect();
    bordered.push(row.into_iter().chain([0]).collect());
    (
        -determinant_in_place(&mut bordered).unwrap(),
        determinant_in_place(&mut gram).unwrap(),
    )
}

fn ratio((n, d): (i128, i128)) -> f64 {
    n as f64 / d as f64
}

pub(super) fn run() {
    let both: [(usize, Next); 2] = [(GOLDEN, golden), (PLASTIC, plastic)];
    let fibonacci = columns(WINDOWS[WINDOWS.len() - 1] + 2, &[(GOLDEN, golden)])[1].clone();
    let mut middle = f64::INFINITY;
    println!("golden-part variance per unit word noise at the newest | middle | oldest word");
    for len in WINDOWS {
        let ticks = [len - 1, len / 2, 0];
        let reads = |laws: &[(usize, Next)]| {
            let columns = columns(len, laws);
            ticks.map(|t| variance(&columns, t))
        };
        let [summed, alone] = [reads(&both), reads(&both[..1])];
        let [newest, centered, oldest] = summed.map(ratio);
        assert!(centered < oldest && oldest < newest && centered < middle);
        middle = centered;
        // Golden alone: both edges read F(N)/F(N+1), which tends to 1/φ.
        for (n, d) in [alone[0], alone[2]] {
            assert_eq!(n * fibonacci[len + 1], d * fibonacci[len]);
        }
        let expected = match len {
            5 => Some([(19, 1), (3, 1), (4, 1)]),
            9 => Some([(35716, 3471), (955, 3471), (5371, 3471)]),
            _ => None,
        };
        if let Some(expected) = expected {
            for ((n, d), (en, ed)) in summed.into_iter().zip(expected) {
                assert_eq!(n * ed, d * en);
            }
        }
        let [a, b, c] = alone.map(ratio);
        let late = len - 1 - len / 2;
        println!(
            "{len} words, latency 0 | {late} | {}: golden+plastic {newest:.4} | {centered:.4} | {oldest:.4}; golden alone {a:.4} | {b:.4} | {c:.4}",
            len - 1
        );
    }
}

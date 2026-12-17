//! Read the verified Rennes CSV on stdin, keeping its five decimal places.
use super::ordered::{fresh, sweep};
use std::io::BufRead;

mod bend;
mod cycle;
mod rays;

fn units(field: &str) -> i64 {
    let unsigned = field.strip_prefix('-').unwrap_or(field);
    let (whole, fraction) = unsigned.split_once('.').unwrap();
    assert_eq!(fraction.len(), 5);
    let magnitude = whole.parse::<i64>().unwrap() * 100_000 + fraction.parse::<i64>().unwrap();
    if field.starts_with('-') {
        -magnitude
    } else {
        magnitude
    }
}

fn samples(input: impl BufRead) -> Vec<[i64; 3]> {
    let mut lines = input.lines().skip(2).map(Result::unwrap);
    assert_eq!(
        lines.next().as_deref(),
        Some("t_sec,V1,V2,V3"),
        "Rennes input changed: unexpected header"
    );
    lines
        .zip(-2500..)
        .map(|(line, tick)| {
            let mut fields = line.split(',').map(units);
            // This replay requires uninterrupted adjacency. Never fill a
            // missing tick with zero or take a sweep across it.
            assert_eq!(
                fields.next(),
                Some(tick),
                "Rennes input changed: missing or misplaced tick"
            );
            let row = std::array::from_fn(|_| fields.next().unwrap());
            assert!(fields.next().is_none());
            row
        })
        .collect()
}

/// Every test in one run shares the single copy of stdin.
pub(super) fn recording() -> Vec<[i64; 3]> {
    static ROWS: std::sync::LazyLock<Vec<[i64; 3]>> =
        std::sync::LazyLock::new(|| samples(std::io::stdin().lock()));
    let rows = &*ROWS;
    assert_eq!(rows.len(), 5000, "Rennes input changed: wrong row count");
    rows.clone()
}

// The viewer's declared row form reads the same file into three strands,
// value for value against this loader's exact five-place columns.
#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn rennes_rows_read_as_three_strands() {
    use super::{RowForm, Rows, Settings, Strands};
    use std::io::Read;

    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).unwrap();
    let columns = samples(text.as_bytes());
    let form = RowForm::parse("clock 1 channels 2 3 4 scale 100000").unwrap();
    let mut rows = Rows::new(form.clone());
    let ticks = rows.text(&text);
    assert_eq!(
        rows.describe(),
        "rows 5000 · 3 lines not rows · 0 off the clock · 100000 counts per unit"
    );
    let mut strands = Strands::new(&Settings::default(), &form, &[1.0], 1, Vec::new()).unwrap();
    for row in ticks.chunks_exact(3) {
        strands.push(row);
    }
    assert_eq!(strands.ticks(), 5000);
    for (k, strand) in strands.strands().iter().enumerate() {
        let column: Vec<i64> = columns.iter().map(|row| row[k]).collect();
        assert_eq!((strand.words(), strand.missed()), (&column[..], 0));
    }
}

// Measured on the verified Rennes capture: at full resolution neither
// the serialized feed nor any one position supplied an exact forecast.
#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn rennes_recursive_chain() {
    use morph::experimental::stream::{Chain, Event};

    let rows = recording();
    // Same ceiling as the level plus three interleaved sixth turns.
    let score = |words: &mut dyn Iterator<Item = i64>| {
        let mut chain = Chain::new(9, 0).unwrap();
        let mut counts = [0; 3];
        for word in words {
            counts[0] += 1;
            counts[1] += usize::from(chain.forecast().is_some());
            counts[2] += usize::from(chain.push(word) == Event::Admitted);
        }
        println!("words, forecasts, admitted widths: {counts:?}");
        counts
    };
    assert_eq!(score(&mut rows.iter().flatten().copied()), [15_000, 0, 0]);
    for i in 0..3 {
        assert_eq!(score(&mut rows.iter().map(|row| row[i])), [5000, 0, 0]);
    }
}

#[test]
fn simultaneous_volts_preserve_zero_order_and_sign() {
    let csv = b"title\nrate\nt_sec,V1,V2,V3\n-0.02500,0.00000,-0.00001,1.00002\n";
    assert_eq!(samples(&csv[..]), [[0, -1, 100002]]);
}

#[test]
#[should_panic(expected = "missing or misplaced tick")]
fn missing_clock_is_not_a_zero_reading() {
    let csv = b"title\nrate\nt_sec,V1,V2,V3\n-0.02500,1.00000,2.00000,3.00000\n\
               -0.02498,1.00000,2.00000,3.00000\n";
    samples(&csv[..]);
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn rennes_ordered_voltages() {
    let rows = recording();
    let swap = |[a, b, c]: [i64; 3]| [a, c, b];
    let mut readers = [[fresh(), fresh(), fresh()], [fresh(), fresh(), fresh()]];
    let mut scores = [[[0; 3]; 3]; 2];
    let mut signs = [0; 3];
    for (i, &row) in rows.iter().enumerate() {
        if i > 0 {
            let previous = rows[i - 1];
            let area = sweep(previous, row);
            assert_eq!(sweep(swap(previous), swap(row)), -area);
            signs[(area.signum() + 1) as usize] += 1;
        }
        for ((bank, counts), words) in readers.iter_mut().zip(&mut scores).zip([row, swap(row)]) {
            for ((reader, count), word) in bank.iter_mut().zip(counts).zip(words) {
                match reader.pending {
                    Some((_, value)) if value == word => count[0] += 1,
                    Some(_) => count[1] += 1,
                    None => count[2] += 1,
                }
                reader.push(word);
            }
        }
        assert_eq!(readers[0][0].pending, readers[1][0].pending);
        assert_eq!(readers[0][0].tally, readers[1][0].tally);
    }
    println!("original and B/C swapped, right/wrong/withheld: {scores:?}");
    println!("missing ticks 0; original negative/zero/positive {signs:?}");
    let [a, b, c] = scores[0];
    assert_eq!(scores[1], [a, c, b]);
    assert_eq!(scores[0], [[0, 0, 5000]; 3]);
    assert_eq!(signs, [0, 0, 4999]);
}

// Negative, zero and positive sweeps between rows `lag` apart, and their sum.
fn sweeps(rows: &[[i64; 3]], lag: usize) -> ([usize; 3], i128) {
    let mut signs = [0; 3];
    let mut total = 0;
    for (&old, &new) in rows.iter().zip(&rows[lag..]) {
        let area = sweep(old, new);
        signs[(area.signum() + 1) as usize] += 1;
        total += area;
    }
    (signs, total)
}

// Right, wrong and withheld forecasts of one reader for each of V1, V2, V3
// and their sum, each scored before its word.
fn scores(rows: &[[i64; 3]]) -> [[usize; 3]; 4] {
    let mut readers = [fresh(), fresh(), fresh(), fresh()];
    let mut scores = [[0; 3]; 4];
    for &[a, b, c] in rows {
        for ((reader, count), word) in readers
            .iter_mut()
            .zip(&mut scores)
            .zip([a, b, c, a + b + c])
        {
            match reader.pending {
                Some((_, value)) if value == word => count[0] += 1,
                Some(_) => count[1] += 1,
                None => count[2] += 1,
            }
            reader.push(word);
        }
    }
    scores
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn rennes_reversed_voltages() {
    let rows = recording();
    let exchange = |&[a, b, c]: &[i64; 3]| [a, c, b];
    let backward: Vec<_> = rows.iter().rev().copied().collect();
    let exchanged: Vec<_> = rows.iter().map(exchange).collect();
    let both: Vec<_> = backward.iter().map(exchange).collect();
    let rotated: Vec<_> = rows.iter().map(|&[a, b, c]| [b, c, a]).collect();
    for (lag, [negative, zero, positive]) in [
        (1, [0, 0, 4999]),
        (500, [0, 0, 4500]),
        (1000, [1283, 0, 2717]),
        (1500, [3500, 0, 0]),
        (2000, [3000, 0, 0]),
    ] {
        let (signs, total) = sweeps(&rows, lag);
        assert_eq!(signs, [negative, zero, positive]);
        // One reversal exchanges the counts and negates the sum. Two
        // restore both, and so does passing the columns round.
        let reversed = ([positive, zero, negative], -total);
        assert_eq!(sweeps(&backward, lag), reversed);
        assert_eq!(sweeps(&exchanged, lag), reversed);
        assert_eq!(sweeps(&both, lag), ([negative, zero, positive], total));
        assert_eq!(sweeps(&rotated, lag), ([negative, zero, positive], total));
        println!("lag {lag}: negative/zero/positive {negative}/{zero}/{positive}");
    }
    // No reader finds a law to forecast from in either direction.
    let forward = scores(&rows);
    println!("V1, V2, V3, sum right/wrong/withheld both ways {forward:?}");
    assert_eq!(forward, [[0, 0, 5000]; 4]);
    assert_eq!(scores(&backward), forward);
}

// Each rounding error is at most half a count. The absolute coefficients
// of the three errors in one row sum to twice the other row's range.
fn certified_sweep(a: [i64; 3], b: [i64; 3]) -> Option<i128> {
    let range = |row: [i64; 3]| {
        i128::from(*row.iter().max().unwrap()) - i128::from(*row.iter().min().unwrap())
    };
    let area = sweep(a, b);
    (area.abs() > range(a) + range(b) + 1).then_some(area.signum())
}

// Half a count in each raw channel, independently. A line through
// the origin can meet both cells iff the strict test below fails.
fn strict_sweep(a: [i64; 3], b: [i64; 3]) -> Option<i128> {
    let area = sweep(a, b);
    let strict = [(0, 1), (1, 2), (2, 0)].into_iter().all(|(i, j)| {
        area.abs() > i128::from(a[i].abs_diff(a[j])) + i128::from(b[i].abs_diff(b[j]))
    });
    strict.then_some(area.signum())
}

// The determinant is affine in each of the six raw counts separately.
// Double the measured rows to make all 64 corners integral (area × 4).
fn sweep_extrema(a: [i64; 3], b: [i64; 3]) -> (i128, i128) {
    let corners = |row: [i64; 3]| {
        std::array::from_fn::<_, 8, _>(|mask| {
            std::array::from_fn(|j| 2 * row[j] + if mask & (1 << j) == 0 { -1 } else { 1 })
        })
    };
    let right = corners(b);
    let mut lo = i128::MAX;
    let mut hi = i128::MIN;
    for x in corners(a) {
        for &y in &right {
            let d = sweep(x, y);
            lo = lo.min(d);
            hi = hi.max(d);
        }
    }
    (lo, hi)
}

// A row's raw counts, doubled, at the six corners of their half-count cube
// that differ in contrast. Only differences enter a sweep, and the two
// diagonal corners land inside the hexagon of the other six; so any sum of
// sweeps linear in each row takes its extremes among these.
fn hexagon(row: [i64; 3]) -> [[i64; 3]; 6] {
    std::array::from_fn(|m| {
        std::array::from_fn(|j| 2 * row[j] + if (m + 1) & (1 << j) == 0 { -1 } else { 1 })
    })
}

// Nearest counts with ties away from zero keep a nonzero count's half step
// towards zero and drop its other end; zero drops both. Then no touch ties.
// Say every corner is at least zero and a feasible point sweeps zero. The
// sweep is u·(v × 1), linear in each row. At that minimum each coordinate's
// slope is zero inside its cell and points inwards at a kept end, which lies
// on its count's side of zero; zero counts stay inside. So every term of
// u·(v × 1) is at least zero and they sum to zero: v × 1 = 0, likewise
// u × 1 = 0. Constant doubled rows are feasible only for constant counts, as
// 2n − sgn n is one to one, and one error in each row then gives either sign.
// A straddle keeps both signs inside the box, so a zero there by continuity.
fn away_sweep(a: [i64; 3], b: [i64; 3]) -> Option<i128> {
    let (lo, hi) = sweep_extrema(a, b);
    (lo >= 0 || hi <= 0).then_some((lo + hi).signum())
}

// Separately, every face of the doubled box: each count at its low end, its
// high end or free. With one corner sign, a feasible zero zeroes every corner
// of its smallest face, and that face fixes only ends the rule keeps.
fn face_tie(a: [i64; 3], b: [i64; 3]) -> bool {
    let counts = [a, b].concat();
    (0..3_usize.pow(6)).any(|face| {
        let place = |j: usize| face / 3_usize.pow(j as u32) % 3;
        let kept = (0..6).all(|j| match place(j) {
            0 => counts[j] > 0,
            1 => counts[j] < 0,
            _ => true,
        });
        let free: Vec<usize> = (0..6).filter(|&j| place(j) == 2).collect();
        kept && (0..1 << free.len()).all(|mask: usize| {
            let end = |j: usize| match place(j) {
                0 => -1,
                1 => 1,
                _ => {
                    let bit = free.iter().position(|&f| f == j).unwrap();
                    if mask & (1 << bit) == 0 { -1 } else { 1 }
                }
            };
            let row = |r: usize| std::array::from_fn(|i| 2 * counts[3 * r + i] + end(3 * r + i));
            sweep(row(0), row(1)) == 0
        })
    })
}

#[test]
fn a_known_rounding_rule_leaves_no_tie_at_a_touch() {
    let rows: Vec<[i64; 3]> = (0..125)
        .map(|i| [i / 25, i / 5 % 5, i % 5].map(|d| d - 2))
        .collect();
    let kept = |row: [i64; 3]| row.map(|n| 2 * n - n.signum());
    let mut touches = 0;
    for &a in &rows {
        for &b in &rows {
            let (lo, hi) = sweep_extrema(a, b);
            if lo < 0 && hi > 0 {
                assert_eq!(away_sweep(a, b), None);
                continue;
            }
            assert!(!face_tie(a, b), "{a:?} {b:?}");
            // So does the one point every feasible face holds: each count
            // moved half a step towards zero.
            assert_ne!(sweep(kept(a), kept(b)), 0);
            if lo == 0 || hi == 0 {
                touches += 1;
                assert_eq!(strict_sweep(a, b), None);
                assert_eq!(away_sweep(a, b), Some((lo + hi).signum()));
            } else {
                assert_eq!(away_sweep(a, b), strict_sweep(a, b));
            }
        }
    }
    assert_eq!(touches, 2448);
    for (a, b, sign, zero) in [
        // Only at one corner, where three zero counts and b's first 2 sit at
        // ends the rule drops.
        ([2, 0, 0], [2, 2, 0], 1, [0, 1, 0, 1, 0, 1]),
        // On the face where a's zero counts sit at their dropped low ends.
        ([-1, 0, 0], [0, -1, 1], 1, [1, 0, 0, 2, 2, 2]),
    ] {
        assert_eq!(away_sweep(a, b), Some(sign));
        let doubled = |r: usize, i: usize| {
            let at = zero[3 * r + i];
            2 * [a, b][r][i] + [-1, 1, 0][at]
        };
        let row = |r: usize| std::array::from_fn(|i| doubled(r, i));
        assert_eq!(sweep(row(0), row(1)), 0);
    }
}

#[test]
fn half_count_sweeps_separate_strict_touch_and_both_signs() {
    for (a, b, extrema, sign) in [
        ([2, 0, 0], [3, 3, 0], (4, 48), Some(1)),
        ([2, 0, 0], [2, 2, 0], (0, 36), None),
        ([1, 0, 0], [1, 1, 0], (-4, 16), None),
        ([7; 3], [-5; 3], (-4, 4), None),
    ] {
        assert_eq!(certified_sweep(a, b), None);
        assert_eq!(sweep_extrema(a, b), extrema);
        assert_eq!(strict_sweep(a, b), sign);
        assert_eq!(strict_sweep(b, a), sign.map(|s| -s));
    }
}

fn rounded(row: [i64; 3], scale: i64) -> [i64; 3] {
    let step = 100_000 / scale;
    row.map(|x| x.signum() * ((x.abs() + step / 2) / step))
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn rennes_sweep_precision() {
    let full = recording();
    for scale in [1, 10, 100, 100_000] {
        for lag in [1, 10, 1000] {
            let mut signs = [0; 3];
            let mut strict = [0; 2];
            let mut touch = [0; 2];
            let mut both = 0;
            let mut rescued = 0;
            for (i, (&a, &b)) in full.iter().zip(&full[lag..]).enumerate() {
                let (u, v) = (rounded(a, scale), rounded(b, scale));
                signs[(1 - sweep(u, v).signum()) as usize] += 1;
                let exact = strict_sweep(u, v);
                let (lo, hi) = sweep_extrema(u, v);
                let corner_sign = if lo > 0 {
                    Some(1)
                } else if hi < 0 {
                    Some(-1)
                } else {
                    None
                };
                assert_eq!(exact, corner_sign);
                if let Some(sign) = certified_sweep(u, v) {
                    assert_eq!(exact, Some(sign));
                } else if exact.is_some() {
                    rescued += 1;
                    println!(
                        "rows {i}, {}: {u:?} {v:?}; doubled extrema {lo}..{hi}",
                        i + lag
                    );
                }
                if let Some(sign) = exact {
                    assert_eq!(sign, sweep(a, b).signum());
                    strict[usize::from(sign < 0)] += 1;
                } else if lo < 0 && hi > 0 {
                    assert_eq!(away_sweep(u, v), None);
                    both += 1;
                } else {
                    // The original row rounds to these counts, so it lies in
                    // the nearest-away box and must share the touch's sign.
                    let sign = away_sweep(u, v).unwrap();
                    assert_eq!(sign, sweep(a, b).signum());
                    touch[usize::from(sign < 0)] += 1;
                }
                if i == 0 && lag == 1 {
                    match scale {
                        10 => assert!(lo < 0 && hi > 0),
                        100 => assert!(lo > 0),
                        _ => {}
                    }
                }
            }
            let uncertain = touch[0] + touch[1] + both + rescued;
            println!(
                "{scale} counts/V, lag {lag}: +/0/− {signs:?}, conservative refusals {uncertain}, strict +/− {strict:?}, touch +/− {touch:?}, both {both}, rescued {rescued}"
            );
            assert_eq!(rescued, usize::from((scale, lag) == (10, 1000)));
            match (scale, lag) {
                (10, 1) => assert_eq!((signs, uncertain), ([4223, 763, 13], 4999)),
                (10, 10) => assert_eq!((signs, uncertain), ([4990, 0, 0], 0)),
                (10, 1000) => assert_eq!((strict, touch, both), ([685, 78], [336, 106], 2795)),
                (100, 1) => assert_eq!((signs, uncertain), ([4999, 0, 0], 0)),
                (100_000, 1000) => assert_eq!((signs, uncertain), ([2717, 0, 1283], 0)),
                _ => {}
            }
        }
    }
}

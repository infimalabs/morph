//! Rows are powers of one unit w, columns powers of another, each obeying
//! w³ = 1 + p w² for a charge p in −2..=2. Every one of the nine positive
//! gains is the positive root w or its reciprocal 1/w = w² − p w.
//! The fixture is small and signed; this is not a fixed-width field API.
type Row = [i32; 3];
type Table = [Row; 3];

/// X = S²V² − S + V when rows are supergolden and columns supersilver.
const MIXED: Table = [[0, 1, 0], [-1, 0, 0], [0, 0, 1]];
/// Evaluation checks agree within this fraction of the summed magnitudes.
const TOLERANCE: f64 = 1e-12;

// Multiply or divide by w on (1,w,w²), where w³=1+p w².
fn advance([a, b, c]: Row, p: i32) -> Row {
    [c, a, b + p * c]
}

fn undo([u, v, w]: Row, p: i32) -> Row {
    [v, w - p * u, u]
}

/// Step the row unit, at charge `p`, down each column.
fn down(m: Table, p: i32, step: fn(Row, i32) -> Row) -> Table {
    let columns: Table = std::array::from_fn(|j| step(m.map(|row| row[j]), p));
    std::array::from_fn(|i| columns.map(|col| col[i]))
}

/// Step the column unit, at charge `p`, along each row.
fn along(m: Table, p: i32, step: fn(Row, i32) -> Row) -> Table {
    m.map(|row| step(row, p))
}

/// The positive root of w³ − p w² − 1. Its coefficient signs change once,
/// so the root is unique; f(0) = −1 and f(3) = 26 − 9p > 0 bracket it.
fn root(p: i32) -> f64 {
    let f = |w: f64| w * w * w - f64::from(p) * w * w - 1.0;
    let (mut low, mut high) = (0.0, 3.0);
    for _ in 0..200 {
        let mid = (low + high) / 2.0;
        if f(mid) < 0.0 {
            low = mid;
        } else {
            high = mid;
        }
    }
    low
}

/// The table's value at row unit `w` and column unit `v`, and the sum of
/// its terms' magnitudes, which scales the rounding error.
fn value(m: Table, w: f64, v: f64) -> (f64, f64) {
    let mut sums = (0.0, 0.0);
    for (i, row) in m.iter().enumerate() {
        for (j, &c) in row.iter().enumerate() {
            let term = f64::from(c) * w.powi(i as i32) * v.powi(j as i32);
            sums = (sums.0 + term, sums.1 + term.abs());
        }
    }
    sums
}

/// Coefficients of w³ − p w² − 1, constant term first.
fn law(p: i32) -> [i32; 4] {
    [-1, 0, -p, 1]
}

/// Product of two integer polynomials, constant terms first.
fn times(a: &[i32], b: &[i32]) -> Vec<i32> {
    let mut out = vec![0; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] += x * y;
        }
    }
    out
}

#[test]
fn two_mirror_units_move_and_restore_a_mixed_state() {
    // X = S²V² − S + V. Multiplying by SV makes S³V³ − S²V + SV²;
    // expand (1+S²)(1+2V²) independently of the coefficient updates.
    let x = MIXED;
    let product = [[1, 0, 2], [0, 0, 1], [1, -1, 2]];
    assert_eq!(along(down(x, 1, advance), 2, advance), product);
    assert_eq!(down(along(x, 2, advance), 1, advance), product);
    assert_eq!(along(down(product, 1, undo), 2, undo), x);
    assert_eq!(down(along(product, 2, undo), 1, undo), x);

    // Dropping the mixed coefficient leaves the same two univariate margins.
    // After the same moves it even changes the constant coefficient (1 to 0).
    let mut unmixed = x;
    unmixed[2][2] = 0;
    assert_eq!(along(down(unmixed, 1, advance), 2, advance)[0][0], 0);
}

#[test]
fn every_pair_of_axis_laws_commutes_and_restores() {
    for p in -2..=2 {
        for p2 in -2..=2 {
            let product = along(down(MIXED, p, advance), p2, advance);
            let pair = format!("rows at p={p}, columns at p={p2}");
            assert_eq!(
                down(along(MIXED, p2, advance), p, advance),
                product,
                "{pair}"
            );
            assert_eq!(along(down(product, p, undo), p2, undo), MIXED, "{pair}");
            assert_eq!(down(along(product, p2, undo), p, undo), MIXED, "{pair}");

            // The integer moves multiply the value by both positive roots.
            let (w, v) = (root(p), root(p2));
            let ((before, size), (after, after_size)) = (value(MIXED, w, v), value(product, w, v));
            let slack = TOLERANCE * (after_size + w * v * size);
            assert!((after - w * v * before).abs() <= slack, "{pair}");
        }
    }
}

#[test]
fn reducible_laws_collapse_registers_at_the_positive_root() {
    // p = −2: w³ + 2w² − 1 = (w + 1)(w² + w − 1), and the register
    // (−1, 1, 1) is that quadratic factor. The step multiplies it by −1,
    // the root of the other factor, not by the positive gain.
    let golden: Row = [-1, 1, 1];
    assert_eq!(times(&[1, 1], &golden), law(-2));
    assert_eq!(advance(golden, -2), golden.map(|c| -c));

    // p = 0: w³ − 1 = (w − 1)(w² + w + 1). Both registers are multiples of
    // w − 1, and one step carries the first to the second.
    assert_eq!(times(&[-1, 1], &[1, 1, 1]), law(0));
    let unity: [Row; 2] = [[1, -1, 0], [0, 1, -1]];
    assert_eq!(times(&[-1, 0], &[-1, 1]), unity[0]);
    assert_eq!(times(&[0, -1], &[-1, 1]), unity[1]);
    assert_eq!(advance(unity[0], 0), unity[1]);

    // The positive roots are inverse golden and unity, and each register
    // evaluates to zero there within the stated tolerance.
    let inverse_golden = (5f64.sqrt() - 1.0) / 2.0;
    assert!((root(-2) - inverse_golden).abs() <= TOLERANCE);
    assert!((root(0) - 1.0).abs() <= TOLERANCE);
    let at = |c: Row, w: f64| value([c, [0; 3], [0; 3]], 1.0, w);
    for (register, w) in [(golden, root(-2)), (unity[0], root(0)), (unity[1], root(0))] {
        let (sum, size) = at(register, w);
        assert!(sum.abs() <= TOLERANCE * size, "{register:?} at {w}");
    }
}

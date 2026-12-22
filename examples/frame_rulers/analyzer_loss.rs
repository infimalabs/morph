//! Two erased labels, not corrupt readings. Integer directions are twice the unit axes.
type Row = [i64; 4];
type Readings = [Option<i64>; 12];
const AXES: [Row; 12] = [
    [2, 0, 0, 0],
    [0, 2, 0, 0],
    [0, 0, 2, 0],
    [0, 0, 0, 2],
    [1, 1, 1, 1],
    [1, 1, -1, -1],
    [1, -1, 1, -1],
    [1, -1, -1, 1],
    [1, -1, -1, -1],
    [1, -1, 1, 1],
    [1, 1, -1, 1],
    [1, 1, 1, -1],
];

fn weight(x: Row, h: Row) -> i64 {
    x.into_iter().zip(h).map(|(a, b)| a * b).sum::<i64>().pow(2)
}

fn recover(seen: &Readings, h: Row) -> Option<i64> {
    // At least one intact frame supplies four times the trace.
    let total = seen
        .chunks_exact(4)
        .find_map(|f| f.iter().copied().sum::<Option<i64>>())?;
    let norm = h.into_iter().map(|x| x * x).sum::<i64>();
    let mut answer = -2 * total * norm;
    for (frame, axes) in seen.chunks_exact(4).zip(AXES.chunks_exact(4)) {
        let mut residual = total;
        let mut missing_weight = None;
        for (&reading, &axis) in frame.iter().zip(axes) {
            let w = weight(axis, h);
            if let Some(y) = reading {
                answer += y * w;
                residual -= y;
            } else if missing_weight.replace(w).is_some_and(|old| old != w) {
                return None;
            }
        }
        answer += residual * missing_weight.unwrap_or(0);
    }
    // Each energy and each squared overlap carries a factor of four.
    assert_eq!(answer % 16, 0);
    Some(answer / 16)
}

fn direct(rows: &[Row], h: Row) -> i64 {
    rows.iter().map(|&x| weight(x, h)).sum()
}

fn observe(rows: &[Row], i: usize, j: usize) -> Readings {
    std::array::from_fn(|k| (k != i && k != j).then(|| direct(rows, AXES[k])))
}

fn same_frame(i: usize, j: usize) {
    let (u, v) = (AXES[i], AXES[j]);
    // Two copies per axis, then move one copy in opposite directions.
    let mut left: [Row; 8] = std::array::from_fn(|k| AXES[i / 4 * 4 + k / 2]);
    let mut right = left;
    left[2 * (j % 4)] = u;
    right[2 * (i % 4)] = v;
    let seen = observe(&left, i, j);
    assert_eq!(seen, observe(&right, i, j));
    for sign in [-1, 1] {
        let equal = std::array::from_fn(|k| u[k] + sign * v[k]);
        assert_eq!(direct(&left, equal), 64);
        assert_eq!(direct(&right, equal), 64);
        assert_eq!(recover(&seen, equal), Some(64));
        let unequal = std::array::from_fn(|k| equal[k] + u[k]);
        assert_eq!(direct(&left, unequal), 208);
        assert_eq!(direct(&right, unequal), 112);
        assert_eq!(recover(&seen, unequal), None); // opposite sides of 160
    }
}

#[test]
fn two_analyzer_losses_leave_all_or_only_selected_energies() {
    let rows = [[1, 2, -3, 4], [2, 0, 1, 1], [-1, 3, 1, 2], [1, -1, 2, 0]];
    let mut full = 0;
    let mut partial = 0;
    for (i, &u) in AXES.iter().enumerate() {
        for (j, &v) in AXES.iter().enumerate().skip(i + 1) {
            if weight(u, v) == 0 {
                same_frame(i, j);
                partial += 1;
            } else {
                let seen = observe(&rows, i, j);
                // Coordinate and pair energies determine all ten symmetric entries.
                for a in 0..4 {
                    for b in a..4 {
                        let mut h = [0; 4];
                        h[a] = 1;
                        h[b] = 1;
                        assert_eq!(recover(&seen, h), Some(direct(&rows, h)));
                    }
                }
                full += 1;
            }
        }
    }
    assert_eq!((full, partial), (48, 18));
}

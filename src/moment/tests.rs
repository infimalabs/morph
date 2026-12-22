use super::{CaptureError, Gram, Pair, Transitions};

fn capture(rows: &[Pair]) -> Transitions {
    Transitions::capture(rows.iter().copied().map(Ok::<_, ()>)).unwrap()
}

fn dot((x, y): Pair, (u, v): Pair) -> i128 {
    i128::from(x) * i128::from(u) + i128::from(y) * i128::from(v)
}

fn distance_squared((x, y): Pair, (u, v): Pair) -> i128 {
    (i128::from(x) - i128::from(u)).pow(2) + (i128::from(y) - i128::from(v)).pow(2)
}

fn check_against_raw(summary: &Transitions, rows: &[Pair]) {
    assert_eq!(
        summary.endpoints(),
        rows.first().copied().zip(rows.last().copied())
    );
    for (u, v) in [(1, 0), (0, 1), (1, 1), (1, -1), (-2, 3), (0, 0)] {
        let expected = rows
            .windows(2)
            .map(|w| (dot(w[1], (u, v)) - dot(w[0], (u, v))).pow(2))
            .sum();
        assert_eq!(summary.project(u, v), Some(expected));
    }
    let peak = rows
        .windows(2)
        .map(|w| u128::try_from(distance_squared(w[1], w[0])).unwrap())
        .max();
    assert_eq!(summary.peak_squared_step(), peak);
    assert_eq!(4 * summary.signed_sweep(), raw_turn_advantage(rows));
}

fn raw_turn_advantage(rows: &[Pair]) -> i128 {
    // Compare the squared errors of the two quarter-turn predictions.
    let (plus, minus) = rows.windows(2).fold((0, 0), |(plus, minus), w| {
        let (x, y) = w[0];
        (
            plus + distance_squared(w[1], (-y, x)),
            minus + distance_squared(w[1], (y, -x)),
        )
    });
    minus - plus
}

#[test]
fn reordered_rows_change_steps_not_energy() {
    let rows = [(1, 2), (-1, -2), (2, 1), (-2, -1)];
    let reordered = [rows[0], rows[2], rows[1], rows[3]];
    let reversed = [rows[3], rows[2], rows[1], rows[0]];
    let energy = |rows: [Pair; 4]| Gram::capture(rows.map(Ok::<_, ()>)).unwrap();
    assert_eq!(energy(rows), energy(reordered));
    for (path, peak, sweep) in [(rows, 20, 3), (reordered, 18, -9), (reversed, 20, -3)] {
        let summary = capture(&path);
        check_against_raw(&summary, &path);
        assert_eq!(summary.peak_squared_step(), Some(peak));
        assert_eq!(summary.signed_sweep(), sweep);
    }

    let summary = capture(&rows);
    let (start, end) = summary.endpoints().unwrap();
    let dx = i128::from(end.0) - i128::from(start.0);
    let dy = i128::from(end.1) - i128::from(start.1);
    let saved = summary.signed_sweep();
    for (x, y, expected) in [(2_i64, 0_i64, -3), (-2, 0, 9)] {
        let rebased = || {
            let correction = i128::from(x)
                .checked_mul(dy)?
                .checked_sub(i128::from(y).checked_mul(dx)?)?;
            saved.checked_add(correction)
        };
        let shifted = rows.map(|(u, v)| (u + x, v + y));
        assert_eq!(rebased(), Some(expected));
        assert_eq!(4 * expected, raw_turn_advantage(&shifted));
        let recaptured = capture(&shifted);
        assert_eq!(recaptured.signed_sweep(), expected);
        assert_eq!(summary.peak_squared_step(), recaptured.peak_squared_step());
        assert_eq!(summary.project(1, 0), recaptured.project(1, 0));
    }
}

#[test]
fn every_partition_counts_each_seam_once() {
    let rows = [(3, 0), (3, 0), (0, 4), (0, 4)];
    let first = capture(&rows[..2]);
    let second = capture(&rows[2..]);
    assert_eq!(first.peak_squared_step(), Some(0));
    assert_eq!(second.peak_squared_step(), Some(0));
    let joined = first.join(&second).unwrap();
    assert_eq!(joined.peak_squared_step(), Some(25));
    assert_eq!(joined.signed_sweep(), 12);
    for i in 0..=rows.len() {
        for j in i..=rows.len() {
            let (a, b, c) = (
                capture(&rows[..i]),
                capture(&rows[i..j]),
                capture(&rows[j..]),
            );
            check_against_raw(&a.join(&b).unwrap().join(&c).unwrap(), &rows);
            check_against_raw(&a.join(&b.join(&c).unwrap()).unwrap(), &rows);
        }
    }
}

#[test]
fn reported_gaps_differ_from_empty_blocks_and_zero_steps() {
    for path in [&[][..], &[(1, 1)][..]] {
        let summary = capture(path);
        assert_eq!(summary.peak_squared_step(), None);
        check_against_raw(&summary, path);
    }
    let stationary = capture(&[(1, 1), (1, 1)]);
    assert_eq!(stationary.peak_squared_step(), Some(0));
    let cancellation = capture(&[(1, 0), (0, 1), (1, 0)]);
    assert_eq!(cancellation.signed_sweep(), 0);
    assert_eq!(cancellation.endpoints(), Some(((1, 0), (1, 0))));
    assert_eq!(cancellation.peak_squared_step(), Some(2));
    for samples in [[Err("missing"), Ok((1, 1))], [Ok((1, 1)), Err("missing")]] {
        assert_eq!(
            Transitions::capture(samples),
            Err(CaptureError::Pair("missing"))
        );
    }
}

#[test]
fn widened_steps_and_checked_arithmetic_are_distinct() {
    let (lo, hi, origin) = ((i64::MIN, i64::MIN), (i64::MAX, 0), (0, 0));
    let wide = capture(&[lo, origin]);
    assert_eq!(wide.endpoints(), Some((lo, origin)));
    assert_eq!(wide.project(1, 0), Some(1_i128 << 126));
    assert_eq!(wide.peak_squared_step(), Some(1_u128 << 127));
    assert_eq!(wide.project(1, 1), None);

    for rows in [&[lo, hi][..], &[lo, origin, lo][..]] {
        assert_eq!(
            Transitions::capture(rows.iter().copied().map(Ok::<_, ()>)),
            Err(CaptureError::Overflow)
        );
        assert_eq!(
            capture(&rows[..rows.len() - 1]).join(&capture(&rows[rows.len() - 1..])),
            None
        );
    }
}

#[test]
fn sweep_overflow_is_not_wrapped_or_returned_as_partial() {
    let h = 1_i64 << 62;
    let rows = [
        (0, -h),
        (h, -h),
        (h, 0),
        (h, h),
        (0, h),
        (-h, h),
        (-h, 0),
        (-h, -h),
    ];
    let partial = capture(&rows);
    assert_eq!(partial.signed_sweep(), 7 * i128::from(h).pow(2));
    assert_eq!(partial.join(&capture(&[(0, -h)])), None);
    assert_eq!(
        Transitions::capture(rows.into_iter().chain([(0, -h)]).map(Ok::<_, ()>)),
        Err(CaptureError::Overflow)
    );
}

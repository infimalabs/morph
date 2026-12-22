use morph::moment::{CaptureError, Gram};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Binding {
    calibration: u64,
    first_tick: usize,
    count: usize,
}

type Pair = (i64, i64);
type Sample = (usize, i64);
type Row = (Option<Sample>, Option<Sample>);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Refusal {
    Missing,
    Misaligned,
}

struct Sealed {
    binding: Binding,
    gram: Gram,
}

impl Sealed {
    fn capture(binding: Binding, rows: &[Row]) -> Result<Self, CaptureError<Refusal>> {
        if rows.len() != binding.count {
            return Err(CaptureError::Pair(Refusal::Missing));
        }
        let gram = Gram::capture(rows.iter().enumerate().map(|(i, &row)| {
            let (Some((tx, x)), Some((ty, y))) = row else {
                return Err(Refusal::Missing);
            };
            if tx != ty || Some(tx) != binding.first_tick.checked_add(i) {
                return Err(Refusal::Misaligned);
            }
            Ok((x, y))
        }))?;
        Ok(Self { binding, gram })
    }

    fn above(&self, current: Binding, (u, v): Pair, (num, den): (i128, i128)) -> Option<bool> {
        if current != self.binding || den <= 0 || (u, v) == (0, 0) {
            return None;
        }
        let (uu, vv) = (i128::from(u).pow(2), i128::from(v).pow(2));
        let norm = uu.checked_add(vv)?;
        Some(self.gram.project(u, v)?.checked_mul(den)? > num.checked_mul(norm)?)
    }
}

const WINDOW: Binding = Binding {
    calibration: 1,
    first_tick: 0,
    count: 2,
};

fn row(tick: usize, (x, y): Pair) -> Row {
    (Some((tick, x)), Some((tick, y)))
}

fn raw_bill(pairs: &[Pair], (u, v): Pair) -> i128 {
    pairs
        .iter()
        .map(|&(x, y)| (i128::from(u) * i128::from(x) + i128::from(v) * i128::from(y)).pow(2))
        .sum()
}

#[test]
fn changed_projection_after_expiry() {
    let directions = [(1, 1), (1, -1), (-2, 3)];
    let (sealed, bills) = {
        let pairs = [(1, 2), (-3, -4)];
        let rows = [row(0, pairs[0]), row(1, pairs[1])];
        let bills = directions.map(|direction| raw_bill(&pairs, direction));
        (Sealed::capture(WINDOW, &rows).unwrap(), bills)
    };
    assert_eq!(bills, [58, 2, 52]);
    for (direction, bill) in directions.into_iter().zip(bills) {
        assert_eq!(sealed.gram.project(direction.0, direction.1), Some(bill));
    }
    assert_eq!(sealed.above(WINDOW, (1, 1), (5, 2)), Some(true));
    assert_eq!(sealed.above(WINDOW, (1, -1), (5, 2)), Some(false));
    assert_eq!(sealed.above(WINDOW, (1, -1), (1, 1)), Some(false));
    assert_eq!(sealed.above(WINDOW, (0, 0), (1, 1)), None);
    assert_eq!(sealed.above(WINDOW, (1, 1), (1, 0)), None);
    let recalibrated = Binding {
        calibration: 2,
        ..WINDOW
    };
    assert_eq!(sealed.above(recalibrated, (1, 1), (5, 2)), None);
}

#[test]
fn incomplete_or_overflowed_window_cannot_decide() {
    let first = row(0, (1, 2));
    for (rows, expected) in [
        ([first, (Some((1, 3)), None)], Refusal::Missing),
        ([first, (Some((1, 3)), Some((2, 4)))], Refusal::Misaligned),
        ([first, row(0, (3, 4))], Refusal::Misaligned),
    ] {
        assert_eq!(
            Sealed::capture(WINDOW, &rows).err(),
            Some(CaptureError::Pair(expected))
        );
    }
    assert_eq!(
        Sealed::capture(WINDOW, &[first]).err(),
        Some(CaptureError::Pair(Refusal::Missing))
    );
    let min = i64::MIN;
    assert_eq!(
        Sealed::capture(WINDOW, &[row(0, (min, 0)), row(1, (min, 0))]).err(),
        Some(CaptureError::Overflow)
    );
    let one = Binding { count: 1, ..WINDOW };
    let sealed = Sealed::capture(one, &[row(0, (0, min))]).unwrap();
    assert_eq!(sealed.gram.project(1, 2), None);
    assert_eq!(sealed.above(one, (1, 2), (1, 1)), None);
    assert_eq!(sealed.above(one, (0, 1), (1, 2)), None);

    // Raw projection cancels before squaring. The doubled mixed term overflows.
    let big = i64::MAX;
    let cancelling = Sealed::capture(WINDOW, &[row(0, (big, big)), row(1, (big, big))]).unwrap();
    assert_eq!(raw_bill(&[(big, big); 2], (1, -1)), 0);
    assert_eq!(cancelling.gram.project(1, -1), None);
}

fn jerk([a, b, c, d]: [i64; 4]) -> i64 {
    d - 3 * c + 3 * b - a
}

#[test]
fn equal_acceleration_energies_can_hide_sampled_jerk() {
    // Each column holds signed positions of one component at four unit ticks.
    let (a, b, direct) = {
        let positions_a = [[0, 0, -1, -2], [0, 0, 0, 2]];
        let positions_b = [[0, 0, 1, 4], [0, 0, 0, 0]];
        let direct =
            [positions_a, positions_b].map(|p| p.map(jerk).map(|j| j * j).iter().sum::<i64>());
        let capture = |positions: [[i64; 4]; 2]| {
            let rows = positions.map(|[a, b, c, d]| (c - 2 * b + a, d - 2 * c + b));
            Sealed::capture(WINDOW, &[row(0, rows[0]), row(1, rows[1])]).unwrap()
        };
        (capture(positions_a), capture(positions_b), direct)
    };
    for model in [&a, &b] {
        assert_eq!(model.gram.project(1, 0), Some(1));
        assert_eq!(model.gram.project(0, 1), Some(4));
    }
    assert_eq!(direct, [5, 1]);
    assert_eq!(
        [a.gram.project(-1, 1), b.gram.project(-1, 1)],
        direct.map(|bill| Some(i128::from(bill)))
    );
    assert_eq!(
        [a.gram.project(1, 1), b.gram.project(1, 1)],
        [Some(5), Some(9)]
    );
    // The raw limit is 3; for (-1, 1) the normalized limit is 3/2.
    assert_eq!(a.above(WINDOW, (-1, 1), (3, 2)), Some(true));
    assert_eq!(b.above(WINDOW, (-1, 1), (3, 2)), Some(false));
}

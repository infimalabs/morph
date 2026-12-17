use super::{recording, rounded, strict_sweep};
use std::cmp::Ordering;

type Row = [i64; 3];

// Slopes y/x of the rounded recording and its half-count corners. Keep the
// positive denominator, so comparison needs no division or sign correction.
#[derive(Clone, Copy, Debug)]
struct Slope(i128, i128);

impl Slope {
    fn compare(self, other: Self) -> Ordering {
        (self.0 * other.1).cmp(&(other.0 * self.1))
    }
}

fn slopes([a, b, c]: Row) -> Option<(Slope, Slope)> {
    let x = i128::from(a) - i128::from(b);
    let y = i128::from(b) - i128::from(c);
    if x <= 1 {
        return None;
    }
    let mut lo = Slope(y, x);
    let mut hi = lo;
    for (dx, dy) in [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)] {
        let s = Slope(y + dy, x + dx);
        if s.compare(lo).is_lt() {
            lo = s;
        }
        if s.compare(hi).is_gt() {
            hi = s;
        }
    }
    Some((lo, hi))
}

#[derive(Debug)]
enum Reading {
    Common(Slope),
    // Two bounds in time order, not a claim about which adjacent pair moved.
    Forced { from: usize, to: usize, sign: i128 },
    NoChart,
    Gap,
}

fn read(rows: &[Option<Row>]) -> Reading {
    if rows.iter().any(Option::is_none) {
        return Reading::Gap;
    }
    // Cyclic permutations preserve orientation. Exchanging the first two
    // channels negates it. Never switch chart partway through a window.
    for [a, b, c] in [[0, 1, 2], [1, 2, 0], [2, 0, 1]] {
        'chart: for (order, parity) in [([a, b, c], 1), ([b, a, c], -1)] {
            let mut cells = rows
                .iter()
                .flatten()
                .map(|row| slopes(order.map(|j| row[j])));
            let Some(Some((mut lo, mut hi))) = cells.next() else {
                continue;
            };
            let (mut low_at, mut high_at) = (0, 0);
            for (i, cell) in cells.enumerate() {
                let Some((l, h)) = cell else { continue 'chart };
                if l.compare(lo).is_gt() {
                    (lo, low_at) = (l, i + 1);
                }
                if h.compare(hi).is_lt() {
                    (hi, high_at) = (h, i + 1);
                }
            }
            return if lo.compare(hi).is_le() {
                Reading::Common(lo)
            } else {
                Reading::Forced {
                    from: high_at.min(low_at),
                    to: high_at.max(low_at),
                    sign: if high_at < low_at { parity } else { -parity },
                }
            };
        }
    }
    Reading::NoChart
}

// A half count in each raw channel moves the contrast (A−B, B−C) within
// the hexagon with these vertices. It is symmetric about its centre.
const HEXAGON: [(i128, i128); 6] = [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)];

fn contrast([a, b, c]: Row) -> (i128, i128) {
    (i128::from(a) - i128::from(b), i128::from(b) - i128::from(c))
}

// The line through zero with integer normal (p, q) meets the cell centred
// at (x, y) iff the central projection is at most the hexagon's support.
fn meets((p, q): (i128, i128), (x, y): (i128, i128)) -> bool {
    (p * x + q * y).abs() <= p.abs().max(q.abs()).max((q - p).abs())
}

fn holds_zero(&(x, y): &(i128, i128)) -> bool {
    x.abs() <= 1 && y.abs() <= 1 && (x + y).abs() <= 1
}

// Lines through zero meeting one cell form a closed arc of directions, all
// of them if the cell holds zero. A nonempty intersection of arcs ends on
// a tangent, which passes through a vertex. So the lines through every
// vertex suffice; a vertex at zero gives none, and parallel ones repeat.
fn common(cells: &[(i128, i128)]) -> Option<(i128, i128)> {
    let mut normals = cells.iter().flat_map(|&(x, y)| {
        HEXAGON
            .iter()
            .map(move |&(dx, dy)| (-(y + dy), x + dx))
            .filter(|&n| n != (0, 0))
    });
    normals.find(|&n| cells.iter().all(|&cell| meets(n, cell)))
}

#[derive(Debug, PartialEq)]
enum Tie {
    // Every reading on one unoriented line through zero, by its normal.
    Line((i128, i128)),
    // No one line, but reading zero in the box at `at` (the first that
    // holds it) and in each such box lets the lines between them differ.
    Zero { at: usize },
    // Some adjacent sweep is nonzero for every choice of readings.
    Forced,
    Gap,
}

// Readings tie throughout iff each neighbour pair is collinear with zero.
// Away from zero that is one line; a zero reading ties with anything, and
// choosing zero wherever a box holds it only removes constraints.
fn tie(rows: &[Option<Row>]) -> Tie {
    if rows.iter().any(Option::is_none) {
        return Tie::Gap;
    }
    let cells: Vec<_> = rows.iter().flatten().map(|&row| contrast(row)).collect();
    if let Some(normal) = common(&cells) {
        return Tie::Line(normal);
    }
    let Some(at) = cells.iter().position(holds_zero) else {
        return Tie::Forced;
    };
    let apart = cells
        .split(holds_zero)
        .all(|run| run.is_empty() || common(run).is_some());
    if apart { Tie::Zero { at } } else { Tie::Forced }
}

#[test]
fn joint_sweeps_require_the_same_middle_reading() {
    let rows = [0, 1, 3].map(|y| [4, 0, -y]);
    for pair in rows.windows(2) {
        assert_eq!(strict_sweep(pair[0], pair[1]), None);
        assert!(matches!(
            read(&[Some(pair[0]), Some(pair[1])]),
            Reading::Common(_)
        ));
    }
    assert!(slopes(rows[0]).unwrap().1.compare(Slope(1, 3)).is_eq());
    assert!(slopes(rows[2]).unwrap().0.compare(Slope(2, 5)).is_eq());
    for (input, direction) in [(rows, 1), (rows.map(|[a, b, c]| [b, a, c]), -1)] {
        let Reading::Forced {
            from: 0,
            to: 2,
            sign,
        } = read(&input.map(Some))
        else {
            panic!()
        };
        assert_eq!(sign, direction);
    }
    // The only shared slope here touches the first and last cells.
    let touching = [[4, 0, 0], [4, 0, -1], [5, 0, -3]];
    let Reading::Common(edge) = read(&touching.map(Some)) else {
        panic!()
    };
    assert!(edge.compare(Slope(1, 3)).is_eq());
    assert!(matches!(
        read(&[Some(rows[0]), None, Some(rows[2])]),
        Reading::Gap
    ));
    assert!(matches!(
        read(&[Some(rows[0]), Some([1, 0, 0]), Some(rows[2])]),
        Reading::NoChart
    ));

    // All three raw boxes contain a reading of contrast (4,1). Show the
    // actual half-count perturbations, not just three separate pair tests.
    let compatible = [0, 1, 2].map(|y| [4, 0, -y]);
    let Reading::Common(s) = read(&compatible.map(Some)) else {
        panic!()
    };
    for (row, offset) in compatible.into_iter().zip([1, 0, -1]) {
        let (lo, hi) = slopes(row).unwrap();
        assert!(lo.compare(s).is_le() && s.compare(hi).is_le());
        let [a, b, c] = row.map(|v| 2 * v);
        assert_eq!(
            [a + offset - (b + offset), b + offset - (c - offset)],
            [8, 2]
        );
    }
}

#[test]
fn an_unoriented_line_needs_no_positive_coordinate() {
    // Contrasts (4,1), (−4,−1), (8,2): every channel difference changes
    // sign, so no chart exists, yet one line through zero holds them all.
    let antipodal = [[5, 1, 0], [0, 4, 5], [10, 2, 0]].map(Some);
    assert!(matches!(read(&antipodal), Reading::NoChart));
    assert!(matches!(tie(&antipodal), Tie::Line(_)));

    // (4,1) then (1,4) cannot share a line. A middle box holding zero
    // ties with both; a middle (2,2) box does not.
    let pivot = [[5, 1, 0], [1, 0, 1], [5, 4, 0]].map(Some);
    assert_eq!(tie(&pivot), Tie::Zero { at: 1 });
    assert_eq!(tie(&[pivot[0], pivot[2]]), Tie::Forced);
    assert_eq!(tie(&[pivot[0], Some([4, 2, 0]), pivot[2]]), Tie::Forced);
    assert_eq!(tie(&[pivot[0], None, pivot[2]]), Tie::Gap);

    // Where a chart exists the two tests agree.
    let forced = [0, 1, 3].map(|y| Some([4, 0, -y]));
    assert!(matches!(read(&forced), Reading::Forced { .. }));
    assert_eq!(tie(&forced), Tie::Forced);
    for common in [
        [0, 1, 2].map(|y| [4, 0, -y]),
        [[4, 0, 0], [4, 0, -1], [5, 0, -3]],
    ] {
        let common = common.map(Some);
        assert!(matches!(read(&common), Reading::Common(_)));
        assert!(matches!(tie(&common), Tie::Line(_)));
    }
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn rennes_joint_sweeps() {
    let rows: Vec<_> = recording()
        .into_iter()
        .map(|row| Some(rounded(row, 10)))
        .collect();
    assert!(
        rows.windows(2)
            .all(|w| strict_sweep(w[0].unwrap(), w[1].unwrap()).is_none())
    );
    for width in [3, 11] {
        let mut counts = [0; 4];
        for window in rows.windows(width) {
            match read(window) {
                Reading::Common(_) => counts[0] += 1,
                Reading::Forced { from, to, sign } => {
                    assert!(to > from + 1);
                    assert_eq!(
                        strict_sweep(window[from].unwrap(), window[to].unwrap()),
                        Some(sign)
                    );
                    counts[if sign > 0 { 1 } else { 2 }] += 1;
                }
                Reading::NoChart => counts[3] += 1,
                Reading::Gap => unreachable!(),
            }
        }
        println!("{width} rows, common / forced positive / forced negative / no chart {counts:?}");
        if width == 11 {
            assert_eq!(counts, [0, 4990, 0, 0]);
        }
    }

    // Windows of readings `stride` rows apart. In a chart, a line through
    // zero meets a cell in the positive half plane exactly at a slope
    // within its interval, and no box holds zero: the two tests agree.
    // Eleven readings a hundred rows apart span about half a turn about zero.
    for (stride, width, expected) in [
        (1, 3, [[3291, 0, 0], [0, 0, 1707], [0, 0, 0]]),
        (1, 11, [[0, 0, 0], [0, 0, 4990], [0, 0, 0]]),
        (50, 11, [[0, 0, 0], [0, 0, 90], [0, 0, 0]]),
        (100, 11, [[0, 0, 0], [0, 0, 0], [0, 0, 40]]),
    ] {
        let thinned: Vec<_> = rows.iter().copied().step_by(stride).collect();
        let mut counts = [[0; 3]; 3];
        for window in thinned.windows(width) {
            let line = tie(window);
            let row = match read(window) {
                Reading::Common(_) => 0,
                Reading::Forced { .. } => 1,
                _ => 2,
            };
            let column = match line {
                Tie::Line(_) => 0,
                Tie::Zero { .. } => 1,
                _ => 2,
            };
            counts[row][column] += 1;
        }
        println!(
            "{width} rows {stride} apart: chart common / forced / none × line / zero / forced {counts:?}"
        );
        assert_eq!(counts, expected);
    }
}

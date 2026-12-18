//! The same word can mean a tight bound, an exact read, or no integer fit.

use morph::experimental::integer_lift::{IntegerImage, LiftError};

type Span = (usize, usize);
const CELLS: usize = 4;
const PREFIXES: usize = CELLS + 1;
const OVERLAPS: [Span; 3] = [(0, 2), (1, 3), (2, 4)];
const UNREACHED: i32 = i32::MAX / 2;
type Bounds = [[i32; PREFIXES]; PREFIXES];

fn close_intervals(totals: [i32; 3]) -> Option<Bounds> {
    let mut distance = [[UNREACHED; PREFIXES]; PREFIXES];
    for i in 0..PREFIXES {
        distance[i][i] = 0;
        if i < CELLS {
            distance[i][i + 1] = 1;
            distance[i + 1][i] = 0;
        }
    }
    for ((a, b), sum) in OVERLAPS.into_iter().zip(totals) {
        distance[a][b] = sum;
        distance[b][a] = -sum;
    }
    for k in 0..PREFIXES {
        for i in 0..PREFIXES {
            for j in 0..PREFIXES {
                let (left, right) = (distance[i][k], distance[k][j]);
                if left != UNREACHED && right != UNREACHED {
                    distance[i][j] = distance[i][j].min(left + right);
                }
            }
        }
    }
    (0..PREFIXES)
        .all(|i| distance[i][i] >= 0)
        .then_some(distance)
}

fn bound(distance: &Bounds, (a, b): Span) -> (i32, i32) {
    (-distance[b][a], distance[a][b])
}

fn interval_sum(cells: &[i32; CELLS], (a, b): Span) -> i32 {
    cells[a..b].iter().sum()
}

#[test]
fn report_compatibility_interval_closure_matches_all_binary_histories() {
    let histories: Vec<[i32; CELLS]> = (0..1 << CELLS)
        .map(|mask| std::array::from_fn(|i| (mask >> i) & 1))
        .collect();
    let pairs = 0..=2;
    for a in pairs.clone() {
        for b in pairs.clone() {
            for c in pairs.clone() {
                let totals = [a, b, c];
                let fits: Vec<_> = histories
                    .iter()
                    .filter(|cells| OVERLAPS.map(|span| interval_sum(cells, span)) == totals)
                    .collect();
                let closed = close_intervals(totals);
                assert_eq!(closed.is_some(), !fits.is_empty(), "{totals:?}");
                if let Some(closed) = closed {
                    for start in 0..CELLS {
                        for end in start + 1..=CELLS {
                            let span = (start, end);
                            let values = fits.iter().map(|cells| interval_sum(cells, span));
                            let direct = (values.clone().min().unwrap(), values.max().unwrap());
                            assert_eq!(bound(&closed, span), direct, "{totals:?}, {span:?}");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn report_compatibility_overlap_can_force_a_total_but_not_a_cell() {
    let closed = close_intervals([1; 3]).unwrap();
    assert_eq!(bound(&closed, (0, CELLS)), (2, 2));
    assert_eq!(bound(&closed, (0, 1)), (0, 1));
    // Increase just the middle read from the compatible all-zero transcript.
    assert!(close_intervals([0, 1, 0]).is_none());
}

#[test]
fn report_compatibility_sparse_total_needs_both_bits() {
    let mut possible = [false; 4];
    for a in [0usize, 2] {
        for b in [0usize, 1] {
            let word = a + b;
            possible[word] = true;
            assert_eq!((word & !1, word & 1), (a, b));
        }
    }
    assert_eq!(possible, [true; 4]);
    // Relaxing {0,2} to its enclosing integer interval invents another fit.
    let relaxed: Vec<_> = (0..=1).map(|b| (1 - b, b)).collect();
    assert_eq!(relaxed, [(1, 0), (0, 1)]);
    let mut admitted = relaxed.into_iter().filter(|&(a, _)| [0, 2].contains(&a));
    assert_eq!(admitted.next(), Some((0, 1)));
    assert_eq!(admitted.next(), None);
}

const COORDINATES: [(usize, usize); 3] = [(0, 0), (1, 2), (2, 1)];
const RECTANGLES: [(Span, Span); 3] = [((0, 1), (0, 2)), ((1, 2), (1, 2)), ((0, 2), (0, 1))];

fn rectangle_sums(cells: [i128; 3]) -> [i128; 3] {
    RECTANGLES.map(|((x0, x1), (y0, y1))| {
        COORDINATES
            .into_iter()
            .zip(cells)
            .filter_map(|((x, y), value)| {
                ((x0..=x1).contains(&x) && (y0..=y1).contains(&y)).then_some(value)
            })
            .sum()
    })
}

#[test]
fn report_compatibility_rectangles_distinguish_image_from_word_width() {
    let image = IntegerImage::new([[1, 1, 0], [0, 1, 1], [1, 0, 1]]).unwrap();
    let cells = [-2, 3, 4];
    assert_eq!(image.lift(rectangle_sums(cells)), Ok(cells));
    assert_eq!(image.lift([1; 3]), Err(LiftError::NotInImage)); // All halves over Q.
    for a in -2..=2 {
        for b in -2..=2 {
            for c in -2..=2 {
                let reads = [a, b, c];
                match image.lift(reads) {
                    Ok(cells) => {
                        assert_eq!((a + b + c) % 2, 0);
                        assert_eq!(rectangle_sums(cells), reads);
                    }
                    Err(error) => {
                        assert_eq!(error, LiftError::NotInImage);
                        assert_ne!((a + b + c) % 2, 0);
                    }
                }
            }
        }
    }
    const MODULUS: i128 = 4;
    let cells = [1, 2, 3];
    let shifted = cells.map(|x| (x + MODULUS / 2) % MODULUS);
    assert_ne!(cells, shifted);
    assert_ne!(rectangle_sums(cells), rectangle_sums(shifted));
    assert_eq!(
        rectangle_sums(cells).map(|r| r % MODULUS),
        rectangle_sums(shifted).map(|r| r % MODULUS)
    );
}

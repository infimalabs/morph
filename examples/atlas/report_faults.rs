//! Replacement positions are acquisitions, not source labels or fetches.

type Span = (usize, usize);
const FIXED: usize = 1;
const KNOWN: i64 = 7;
const QUERY: Span = (2, 3);
const FIRST: [i64; 4] = [2, KNOWN, -1, 4];
const CUT_SHIFT: [i64; 4] = [2, KNOWN, 0, 3];
const SAME_TARGET: [i64; 4] = [3, KNOWN, -1, 4];

fn cell_choices() -> impl Iterator<Item = [i64; 4]> {
    (0..8).map(|bits| [2 + (bits & 1), KNOWN, -1 + (bits >> 1 & 1), 3 + (bits >> 2)])
}
// The fixed cell's own report becomes a loop. The other reports give a
// direct path and detours through a boundary on either side of the query.
const BANK: [Span; 6] = [(1, 2), (2, 3), (0, 1), (0, 3), (1, 4), (3, 4)];
const PATHS: [&[usize]; 3] = [&[1], &[2, 3], &[4, 5]];

fn contracted(boundary: usize) -> usize {
    boundary - usize::from(boundary > FIXED)
}

fn offset((a, b): Span) -> i128 {
    if (a..b).contains(&FIXED) {
        i128::from(KNOWN)
    } else {
        0
    }
}

fn path_total(received: &[i64; 6], path: &[usize]) -> i128 {
    let mut vertex = contracted(QUERY.0);
    let mut total = 0;
    for &edge in path {
        let (a, b) = BANK[edge];
        let sum = i128::from(received[edge]) - offset((a, b));
        let (a, b) = (contracted(a), contracted(b));
        if vertex == a {
            vertex = b;
            total += sum;
        } else {
            assert_eq!(vertex, b);
            vertex = a;
            total -= sum;
        }
    }
    assert_eq!(vertex, contracted(QUERY.1));
    total + offset(QUERY)
}

fn majority(mut totals: [i128; 3]) -> i128 {
    totals.sort_unstable();
    totals[1]
}

// The referee never contracts or traverses a path: it builds the original
// interval sums from the cells and compares the entire received word.
fn sum(cells: &[i64], (a, b): Span) -> i64 {
    cells[a..b].iter().sum()
}

fn fits(cells: &[i64], spans: &[Span], received: &[i64]) -> bool {
    spans
        .iter()
        .zip(received)
        .filter(|&(span, value)| sum(cells, *span) != *value)
        .take(2)
        .count()
        <= 1
}

#[test]
fn report_faults_three_paths_correct_where_two_cannot() {
    for cells in cell_choices() {
        let word = BANK.map(|span| sum(&cells, span));
        for (position, value) in word.into_iter().enumerate() {
            for replacement in [value, value - 1, value + 1, i64::MIN, i64::MAX] {
                let mut received = word;
                received[position] = replacement;
                let target = sum(&cells, QUERY);
                assert_eq!(
                    majority(PATHS.map(|path| path_total(&received, path))),
                    i128::from(target)
                );
                for candidate in cell_choices().filter(|c| fits(c, &BANK, &received)) {
                    assert_eq!(sum(&candidate, QUERY), target);
                }
            }
        }
    }

    // Shift raw prefix 3 by one. Of the retained reports, only (2,3)
    // and (0,3) cross that cut. Take one report from each truth.
    let two_paths = &BANK[..4];
    let mut received = BANK.map(|span| sum(&FIRST, span));
    received[1] = sum(&CUT_SHIFT, BANK[1]);
    assert!(fits(&FIRST, two_paths, &received[..4]));
    assert!(fits(&CUT_SHIFT, two_paths, &received[..4]));
    assert_ne!(sum(&FIRST, QUERY), sum(&CUT_SHIFT, QUERY));
    assert!(!fits(&CUT_SHIFT, &BANK, &received));
    // Fetching the first receipt twice gives two copies of the same wrong
    // value, not a third independently acquired path.
    let votes = PATHS.map(|path| path_total(&received, path));
    assert_ne!(
        majority([votes[0], votes[0], votes[1]]),
        i128::from(sum(&FIRST, QUERY))
    );
}

#[test]
fn report_faults_one_target_leaves_two_fault_locations() {
    let mut received = BANK.map(|span| sum(&FIRST, span));
    received[2] = sum(&SAME_TARGET, BANK[2]);
    for (cells, fault) in [(FIRST, 2), (SAME_TARGET, 3)] {
        let mut corrected = received;
        corrected[fault] = sum(&cells, BANK[fault]);
        assert_eq!(corrected, BANK.map(|span| sum(&cells, span)));
        assert_ne!(corrected[fault], received[fault]);
    }
    assert_eq!(
        majority(PATHS.map(|path| path_total(&received, path))),
        i128::from(sum(&FIRST, QUERY))
    );
    assert_eq!(sum(&FIRST, QUERY), sum(&SAME_TARGET, QUERY));
}

#[test]
fn report_faults_holes_can_make_a_small_cut_sufficient() {
    const CELLS: [[i64; 2]; 4] = [[0, 0], [0, 1], [2, 0], [2, 1]];
    // Three distinct acquisitions of the whole; the cut isolating vertex 1
    // still crosses only the two singleton reports.
    const SPANS: [Span; 5] = [(0, 2), (0, 2), (0, 2), (0, 1), (1, 2)];
    for cells in CELLS {
        let word = SPANS.map(|span| sum(&cells, span));
        for position in 0..word.len() {
            for replacement in -1..=4 {
                let mut received = word;
                received[position] = replacement;
                let whole = majority([received[0], received[1], received[2]].map(i128::from));
                assert_eq!(whole & 2, i128::from(cells[0]));
                assert!(
                    CELLS
                        .iter()
                        .filter(|c| fits(*c, &SPANS, &received))
                        .eq([&cells])
                );
            }
        }
    }
}

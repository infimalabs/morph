fn word<const K: usize>(mut index: usize, marks: usize) -> [usize; K] {
    let mut digits = [0; K];
    for digit in digits.iter_mut().rev() {
        *digit = index % marks;
        index /= marks;
    }
    digits
}

fn multiplicities<const K: usize>(word: [usize; K]) -> [usize; K] {
    let mut sizes = std::array::from_fn(|i| {
        if word[..i].contains(&word[i]) {
            0
        } else {
            word.iter().filter(|&&value| value == word[i]).count()
        }
    });
    sizes.sort_unstable();
    sizes
}

fn symmetric_relations<const K: usize>(marks: usize) -> Vec<Vec<bool>> {
    // A permutation of slots and a global renaming reach exactly the
    // words with the same multiset of block sizes in the equality partition.
    let mut patterns = Vec::new();
    let classes: Vec<_> = (0..marks.pow(K as u32))
        .map(|i| {
            let sizes = multiplicities(word::<K>(i, marks));
            if let Some(class) = patterns.iter().position(|pattern| *pattern == sizes) {
                class
            } else {
                let class = patterns.len();
                patterns.push(sizes);
                class
            }
        })
        .collect();
    (0..(1usize << patterns.len()))
        .filter_map(|mask| {
            let table: Vec<_> = classes
                .iter()
                .map(|class| mask & (1 << class) != 0)
                .collect();
            // Slot symmetry lets us fix the first K-1 slots only.
            table
                .chunks_exact(marks)
                .all(|completions| completions.iter().filter(|&&legal| legal).count() == 1)
                .then_some(table)
        })
        .collect()
}

fn ternary([a, b, c]: [usize; 3]) -> bool {
    matches!(
        (a == b, b == c, c == a),
        (true, true, true) | (false, false, false)
    )
}

fn binary([a, b, c]: [usize; 3]) -> bool {
    a ^ b ^ c == 0
}

#[test]
fn unnamed_marks_need_one_or_three_at_three_slots() {
    for marks in 1..=6usize {
        let relations = symmetric_relations::<3>(marks);
        if matches!(marks, 1 | 3) {
            let expected: Vec<_> = (0..marks.pow(3)).map(|i| ternary(word(i, marks))).collect();
            assert_eq!(relations, [expected]);
        } else {
            assert!(relations.is_empty(), "{marks} marks");
        }
    }

    // The anchored rule still completes every pair. Only its renaming
    // symmetry fails: flipping all three bits changes the parity.
    for a in 0..2 {
        for b in 0..2 {
            let mut completions = (0..2).filter(|&c| binary([a, b, c]));
            let c = completions.next().expect("binary pair has a completion");
            assert_eq!(completions.next(), None, "binary pair {a},{b}");
            assert!(!binary([1 - a, 1 - b, 1 - c]));
        }
    }
    assert!(
        symmetric_relations::<2>(2)
            .iter()
            .any(|table| table.as_slice() == [false, true, true, false])
    );
    for marks in [2usize, 4] {
        let four_slot_rule: Vec<_> = (0..marks.pow(4))
            .map(|i| {
                matches!(
                    multiplicities(word::<4>(i, marks)),
                    [0, 0, 0, 4] | [0, 0, 2, 2] | [1, 1, 1, 1]
                )
            })
            .collect();
        assert!(symmetric_relations::<4>(marks).contains(&four_slot_rule));
    }
}

// Boundary wires are 0..L, with the E hidden wires numbered after them.
// Count literal assignments; no elimination or incidence matrix is used.
fn interiors<const L: usize, const E: usize>(
    vertices: &[[usize; 3]],
    boundary: [usize; L],
    marks: usize,
    legal: fn([usize; 3]) -> bool,
) -> impl Iterator<Item = [usize; E]> + '_ {
    (0..marks.pow(E as u32))
        .map(move |i| word::<E>(i, marks))
        .filter(move |inside| {
            let mark = |wire| {
                if wire < L {
                    boundary[wire]
                } else {
                    inside[wire - L]
                }
            };
            vertices.iter().all(|vertex| legal(vertex.map(mark)))
        })
}

fn fills<const L: usize, const E: usize>(
    vertices: &[[usize; 3]],
    marks: usize,
    legal: fn([usize; 3]) -> bool,
) -> Vec<usize> {
    (0..marks.pow(L as u32))
        .map(|i| interiors::<L, E>(vertices, word(i, marks), marks, legal).count())
        .collect()
}

const STAR: [[usize; 3]; 1] = [[0, 1, 2]];
const TRIANGLE: [[usize; 3]; 3] = [[0, 3, 5], [1, 3, 4], [2, 4, 5]];
const SQUARE: [[usize; 3]; 4] = [[0, 4, 7], [1, 4, 5], [2, 5, 6], [3, 6, 7]];
const TREE: [[usize; 3]; 2] = [[0, 2, 4], [1, 3, 4]];

fn ternary_views(counts: &[usize], left: usize, right: usize) -> [usize; 9] {
    let mut views = [0; 9];
    for (i, count) in counts.iter().enumerate() {
        let marks = word::<3>(i, 3);
        views[3 * marks[left] + marks[right]] += count;
    }
    views
}

#[test]
fn unnamed_marks_expose_a_triangle_only_with_three_ports() {
    let star = fills::<3, 0>(&STAR, 3, ternary);
    let triangle = fills::<3, 3>(&TRIANGLE, 3, ternary);
    assert_eq!(triangle, [1; 27]);
    for left in 0..3 {
        for right in left + 1..3 {
            assert_eq!(ternary_views(&star, left, right), [1; 9]);
            assert_eq!(ternary_views(&triangle, left, right), [3; 9]);
        }
    }
    let repeated_pair = |counts: &[usize]| {
        counts
            .iter()
            .enumerate()
            .filter(|(i, _)| multiplicities(word::<3>(*i, 3)) == [0, 1, 2])
            .map(|(_, count)| count)
            .sum::<usize>()
    };
    assert_eq!(repeated_pair(&star), 0);
    assert_eq!(repeated_pair(&triangle), 18);
}

#[test]
fn unnamed_marks_can_hide_a_square_even_with_all_ports() {
    let square = fills::<4, 4>(&SQUARE, 3, ternary);
    let tree = fills::<4, 1>(&TREE, 3, ternary);
    assert_eq!(tree.iter().sum::<usize>(), 27);
    for (i, (&square, &tree)) in square.iter().zip(&tree).enumerate() {
        let [a, b, c, d] = word(i, 3);
        assert_eq!(tree, usize::from((a + c) % 3 == (b + d) % 3));
        assert_eq!(square, 3 * tree);
    }
}

#[test]
fn unnamed_marks_anchored_binary_erases_the_odd_cycle_signal() {
    let star = fills::<3, 0>(&STAR, 2, binary);
    let triangle = fills::<3, 3>(&TRIANGLE, 2, binary);
    assert_eq!(star, [1, 0, 0, 1, 0, 1, 1, 0]);
    assert!(star.iter().zip(triangle).all(|(&s, t)| t == 2 * s));

    let square = fills::<4, 4>(&SQUARE, 2, binary);
    let tree = fills::<4, 1>(&TREE, 2, binary);
    for (i, (&square, &tree)) in square.iter().zip(&tree).enumerate() {
        assert_eq!(tree, usize::from(i.count_ones().is_multiple_of(2)));
        assert_eq!(square, 2 * tree);
    }
}

fn cheapest<const E: usize>(
    before: &[usize; E],
    after: impl IntoIterator<Item = [usize; E]>,
) -> Option<usize> {
    after
        .into_iter()
        .map(|inside| before.iter().zip(inside).filter(|&(&a, b)| a != b).count())
        .min()
}

// Check every opening and every nonzero pair of leaf changes. The supplied
// table gives geometric distances; the oracle knows only complete fillings.
fn check_two_edits<const L: usize, const E: usize>(
    vertices: &[[usize; 3]],
    distance: [[usize; L]; L],
) {
    let table: Vec<Vec<[usize; E]>> = (0..3_usize.pow(L as u32))
        .map(|i| interiors(vertices, word::<L>(i, 3), 3, ternary).collect())
        .collect();
    for (i, starts) in table.iter().enumerate() {
        let boundary = word::<L>(i, 3);
        for (a, row) in distance.iter().enumerate() {
            for (b, &d) in row.iter().enumerate().skip(a + 1) {
                for da in 1..3 {
                    for db in 1..3 {
                        let mut target = boundary;
                        target[a] = (target[a] + da) % 3;
                        target[b] = (target[b] + db) % 3;
                        let index = target.into_iter().fold(0, |acc, digit| 3 * acc + digit);
                        let compatible = if d % 2 == 0 { da != db } else { da == db };
                        for opening in starts {
                            assert_eq!(
                                cheapest(opening, table[index].iter().copied()),
                                compatible.then_some(d),
                                "{boundary:?} at ports {a},{b} with changes {da},{db}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn unnamed_marks_edit_bill_separates_a_square_from_the_tree() {
    check_two_edits::<4, 4>(
        &SQUARE,
        [[0, 1, 2, 1], [1, 0, 1, 2], [2, 1, 0, 1], [1, 2, 1, 0]],
    );
    check_two_edits::<4, 1>(
        &TREE,
        [[0, 1, 0, 1], [1, 0, 1, 0], [0, 1, 0, 1], [1, 0, 1, 0]],
    );
}

#[test]
fn unnamed_marks_edit_bill_cannot_identify_the_whole_interior() {
    const K33: [[usize; 3]; 6] = [
        [0, 2, 3],
        [4, 5, 6],
        [7, 8, 9],
        [1, 4, 7],
        [2, 5, 8],
        [3, 6, 9],
    ];
    const CUBE: [[usize; 3]; 8] = [
        // The entries are wire IDs, not vertex IDs.
        [0, 2, 3],
        [1, 4, 5],
        [2, 6, 7],
        [4, 6, 8],
        [3, 9, 10],
        [5, 9, 11],
        [7, 10, 12],
        [8, 11, 12],
    ];
    const CUBE_WIRES: usize = 11;
    assert_eq!(
        fills::<2, 8>(&K33, 3, ternary),
        [27, 0, 0, 0, 27, 0, 0, 0, 27]
    );
    assert_eq!(
        fills::<2, CUBE_WIRES>(&CUBE, 3, ternary),
        [81, 0, 0, 0, 81, 0, 0, 0, 81]
    );
    check_two_edits::<2, 8>(&K33, [[0, 3], [3, 0]]);
    check_two_edits::<2, CUBE_WIRES>(&CUBE, [[0, 3], [3, 0]]);
}

#[test]
fn unnamed_marks_edit_bill_can_pay_for_two_disjoint_odd_cycles() {
    // Wires 14..=18 form the five-edge bridge path, with a leaf at each
    // intermediate vertex. Ports 0 and 1 are each one edge off that path.
    const SEPARATED: [[usize; 3]; 10] = [
        [0, 8, 10],
        [2, 8, 9],
        [9, 10, 14],
        [4, 14, 15],
        [5, 15, 16],
        [6, 16, 17],
        [7, 17, 18],
        [12, 13, 18],
        [3, 11, 12],
        [1, 11, 13],
    ];
    const SEPARATED_WIRES: usize = 11;
    assert_eq!(
        cheapest(&[0; 3], interiors(&TRIANGLE, [1, 0, 0], 3, ternary)),
        Some(3)
    );
    assert_eq!(
        cheapest(
            &[0; SEPARATED_WIRES],
            interiors(&SEPARATED, [1, 1, 0, 0, 0, 0, 0, 0], 3, ternary)
        ),
        Some(6)
    );
}

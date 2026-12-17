//! Signed contact readings on three affine E8 ends for a few ticks.
use super::{IntegerImage, from_fn, smith};
use crate::experimental::cartan::Cartan;
use std::vec::Vec;

type Row = [i128; 28];
const BANK: [usize; 9] = [0, 5, 8, 9 + 2, 9 + 4, 9 + 7, 18 + 2, 18 + 4, 18 + 8];

// Every contact's pairing with the state after each tick, as rows on the
// formal root coordinates: row t of node i is e_i^T A T^t.
fn histories(ticks: usize) -> Vec<Vec<Row>> {
    let ends = Cartan::affine_e8_ends(3).unwrap();
    let lap = ends.coxeter_element().unwrap();
    (0..28)
        .map(|node| {
            let mut row: Row = from_fn(|j| i128::from(ends.rows()[node][j]));
            (0..ticks)
                .map(|_| {
                    let now = row;
                    row = from_fn(|j| (0..28).map(|i| now[i] * i128::from(lap[i][j])).sum());
                    now
                })
                .collect()
        })
        .collect()
}

// Time first, then contacts in the given order.
fn stack(histories: &[Vec<Row>], nodes: &[usize], ticks: usize) -> Vec<Row> {
    (0..ticks)
        .flat_map(|t| nodes.iter().map(move |&i| histories[i][t]))
        .collect()
}

#[test]
fn three_contacts_with_and_without_supplied_poles() {
    // Sorting local masks forgets only the names of the ends. Keep the
    // actual multiplicity, including allocations with empty ends.
    let ends = Cartan::affine_e8_ends(3).unwrap();
    let mut classes = std::collections::BTreeMap::new();
    for a in 0..27 {
        for b in a + 1..27 {
            if ends.rows()[a][b] != 0 {
                continue;
            }
            for c in b + 1..27 {
                if ends.rows()[a][c] == 0 && ends.rows()[b][c] == 0 {
                    let mut masks = [0_u16; 3];
                    for i in [a, b, c] {
                        masks[i / 9] |= 1 << (i % 9);
                    }
                    masks.sort_unstable();
                    classes.entry(masks).or_insert(([a, b, c], 0)).1 += 1;
                }
            }
        }
    }
    assert_eq!(classes.len(), 453);
    assert_eq!(
        classes.values().map(|(_, weight)| weight).sum::<usize>(),
        2349
    );

    fn index(dim: usize, rows: &[impl AsRef<[i128]>]) -> Option<i128> {
        let form = smith(dim, rows).unwrap();
        (form.rank() == dim).then(|| form.image_index().unwrap())
    }
    // Cayley–Hamilton on the integral quotient puts all later readings
    // in the integer span of ticks 0 through 25.
    let read = histories(26);
    let mut full = [0; 3];
    let mut unit = [0; 3];
    let (mut both, mut eleven) = (0, 0);
    for (nodes, weight) in classes.into_values() {
        // Finite roots, first tip w−θ, shared wall f−w form a lattice basis.
        // With u,v given, only the first 24 columns are unknown.
        let rows: [[i128; 26]; 78] = from_fn(|i| {
            let row = &read[nodes[i % 3]][i / 3];
            from_fn(|j| match j {
                24 => row[8],
                25 => row[27],
                _ => row[j + j / 8],
            })
        });
        let positive: [&[i128]; 24] = from_fn(|i| &rows[i][..24]);
        let supplied = index(24, &positive);
        let ninth = index(26, &rows[..27]);
        let ever = index(26, &rows);
        // Sorted nodes: different outer blocks mean at least two ends.
        let long_only = nodes.iter().all(|i| i % 9 >= 4);
        let spread = nodes[0] / 9 != nodes[2] / 9;
        assert_eq!(ever == Some(11), long_only && spread, "{nodes:?}");
        if !spread {
            assert_eq!(ever, None, "{nodes:?}");
        }
        for (i, value) in [supplied, ninth, ever].into_iter().enumerate() {
            if value.is_some() {
                full[i] += weight;
            }
            if value == Some(1) {
                unit[i] += weight;
            }
        }
        if supplied == Some(1) && ninth == Some(1) {
            both += weight;
        }
        if ever == Some(11) {
            eleven += weight;
        }
    }
    assert_eq!(full, [260, 330, 1295]);
    assert_eq!(unit, [76, 210, 990]);
    assert_eq!((both, eleven), (63, 305));

    // One medium leaf and two long tips: two extra rows replace both poles.
    let rows = stack(&read, &[3, 9 + 8, 18 + 8], 9);
    let positive: [[i128; 24]; 24] = from_fn(|i| from_fn(|j| rows[i][j + j / 8]));
    assert_eq!(index(24, &positive), Some(1));
    let unknown = smith(28, &rows[..26]).unwrap();
    assert_eq!((unknown.rank(), unknown.image_index()), (26, Some(1)));
}

// Distinct permutations of three sorted end labels or banks.
fn end_permutations(x: usize, y: usize, z: usize) -> usize {
    match (x == y, y == z) {
        (true, true) => 1,
        (false, false) => 6,
        _ => 3,
    }
}

#[test]
fn three_shared_wall_readings_protect_two_losses_in_nine_snapshots() {
    // The last left Smith rows check the tape. A missing entry needs a
    // nonzero column; two missing entries need distinct column directions.
    fn survives(rows: &[Row]) -> [bool; 3] {
        let matrix = rows.iter().map(|r| r.to_vec()).collect();
        let (form, bases) = super::super::smith_bases(matrix, 28).unwrap();
        if form.rank() != 26 {
            return [false; 3];
        }
        let checks = &bases.rows[26..];
        let mut two = true;
        for i in 0..rows.len() {
            let Some(p) = checks.iter().find(|p| p[i] != 0) else {
                return [true, false, false];
            };
            two = two && (0..i).all(|j| checks.iter().any(|q| p[i] * q[j] != p[j] * q[i]));
        }
        [true, true, two]
    }

    let read = histories(10);
    let mut counts = [[0; 3]; 4];
    let mut protected = Vec::new();
    for x in 0..9 {
        for y in x..9 {
            for z in y..9 {
                let mut rows = stack(&read, &[x, 9 + y, 18 + z], 9);
                rows.extend_from_slice(&read[27][..3]);
                for (h, totals) in counts.iter_mut().enumerate() {
                    let pass = survives(&rows[..27 + h]);
                    for (total, ok) in totals.iter_mut().zip(pass) {
                        if ok {
                            *total += end_permutations(x, y, z);
                        }
                    }
                    if pass[2] {
                        protected.push((h, x, y, z));
                    }
                }
            }
        }
    }
    assert_eq!(
        counts,
        [[330, 0, 0], [458, 96, 0], [485, 349, 0], [485, 430, 24]]
    );
    assert_eq!(
        protected,
        [(3, 1, 5, 6), (3, 2, 4, 6), (3, 2, 5, 6), (3, 4, 5, 6)]
    );

    let mut rows = stack(&read, &[1, 14, 24], 10);
    assert!(!survives(&rows)[2]);
    assert!(!survives(&stack(&read, &[1, 5, 10, 14, 19, 23], 5))[2]);
    rows[27..].copy_from_slice(&read[27][..3]);
    let mut indices = [0; 5];
    for j in 1..30 {
        rows.swap(j, 29);
        for i in 0..j {
            rows.swap(i, 28);
            let form = smith(28, &rows[..28]).unwrap();
            assert_eq!(form.rank(), 26);
            let index = usize::try_from(form.image_index().unwrap()).unwrap();
            indices[index - 1] += 1;
            rows.swap(i, 28);
        }
        rows.swap(j, 29);
    }
    assert_eq!(indices, [401, 26, 5, 1, 2]);
    for i in [13, 6, 1] {
        rows.swap_remove(i);
    }
    assert_eq!(smith(28, &rows).unwrap().rank(), 25);
}

#[test]
fn three_ticks_need_three_perpendicular_contacts_on_every_end() {
    let ends = Cartan::affine_e8_ends(3).unwrap();
    let apart = |i: usize, j: usize| ends.rows()[i][j] == 0;
    let read = histories(3);

    // No pair on one end suffices, even beside every contact of the others.
    for end in 0..3 {
        let others: Vec<usize> = (0..27).filter(|i| i / 9 != end).collect();
        for a in 0..9 {
            for b in a + 1..9 {
                let mut nodes = others.clone();
                nodes.extend([9 * end + a, 9 * end + b]);
                assert!(smith(28, &stack(&read, &nodes, 3)).unwrap().rank() < 26);
            }
        }
    }

    let triples: Vec<[usize; 3]> = (0..9)
        .flat_map(|a| (a + 1..9).flat_map(move |b| (b + 1..9).map(move |c| [a, b, c])))
        .filter(|&[a, b, c]| apart(a, b) && apart(a, c) && apart(b, c))
        .collect();
    assert_eq!(triples.len(), 36);

    // Relabelling the ends commutes with the lap: count each multiset once.
    let (mut total, mut full, mut integral) = (0, 0, 0);
    let mut losses = std::collections::BTreeMap::new();
    for x in 0..36 {
        for y in x..36 {
            for z in y..36 {
                let weight = end_permutations(x, y, z);
                let nodes: Vec<usize> = [x, y, z]
                    .iter()
                    .enumerate()
                    .flat_map(|(end, &t)| triples[t].map(|i| 9 * end + i))
                    .collect();
                let rows = stack(&read, &nodes, 3);
                let form = smith(28, &rows).unwrap();
                total += weight;
                if form.rank() == 26 {
                    full += weight;
                    if form.image_index() == Some(1) {
                        integral += weight;
                        // The zero row of U M V gives the primitive relation
                        // in U. Its entries are the signed deletion minors
                        // up to an overall sign, since their gcd is one.
                        let matrix = rows.iter().map(|r| r.to_vec()).collect();
                        let (_, bases) = super::super::smith_bases(matrix, 28).unwrap();
                        let relation = &bases.rows[26];
                        let recover = relation.iter().filter(|&&x| x != 0).count();
                        let unit = relation.iter().filter(|&&x| x.abs() == 1).count();
                        *losses.entry((recover, unit)).or_insert(0) += weight;
                    }
                }
            }
        }
    }
    assert_eq!((total, full, integral), (46_656, 4_092, 297));
    assert_eq!(
        losses,
        std::collections::BTreeMap::from([
            ((2, 2), 126),
            ((4, 4), 60),
            ((5, 5), 24),
            ((14, 14), 15),
            ((16, 8), 12),
            ((18, 2), 6),
            ((19, 1), 6),
            ((23, 5), 24),
            ((24, 5), 24),
        ])
    );
}

#[test]
fn one_integral_witness_has_a_single_relation() {
    let rows = stack(&histories(3), &BANK, 3);
    let first = smith(28, &rows[..26]).unwrap();
    assert_eq!((first.rank(), first.image_index()), (26, Some(1)));
    // Rank 26 leaves one relation among the 27 readings up to scale; this
    // one is primitive since it has a unit coefficient.
    let relation: [i128; 27] = [
        0, 6, 3, 4, -4, -1, -1, 1, -6, //
        6, 6, 6, 2, -5, -2, 1, 2, -2, //
        0, 6, 6, 3, -6, -3, 0, 3, -1,
    ];
    let combined: Row = from_fn(|j| relation.iter().zip(&rows).map(|(c, row)| c * row[j]).sum());
    assert_eq!(combined, [0; 28]);
    let unprotected: Vec<usize> = (0..27).filter(|&i| relation[i] == 0).collect();
    assert_eq!(unprotected, [0, 18, 24]);
    // The displayed bank attains the lexicographic maximum (24, 5).
    for (lost, &cofactor) in relation.iter().enumerate() {
        let kept: [&Row; 26] = from_fn(|i| &rows[if i < lost { i } else { i + 1 }]);
        let form = smith(28, &kept).unwrap();
        assert_eq!(form.rank() == 26, cofactor != 0);
        if cofactor != 0 {
            assert_eq!(form.image_index(), Some(cofactor.abs()));
        }
    }
}

#[test]
fn five_ticks_correct_one_unmarked_integer_but_four_do_not() {
    let rows = stack(&histories(5), &BANK, 5);
    // e₃ − e₁ on the first end. In four ticks a lone 1 in the first slot
    // is either this history with slot 28 lost or zero with slot 1 changed.
    let honest: [i128; 45] = from_fn(|i| rows[i][3] - rows[i][1]);
    for (i, &value) in honest[..36].iter().enumerate() {
        assert_eq!(value, i128::from(i == 0 || i == 27));
    }

    // Express every check row in the first 26 readings, then append the
    // identity on the check slots. Keep the columns as error signatures.
    let basis = IntegerImage::<28, 26>::new(from_fn(|j| from_fn(|i| rows[i][j]))).unwrap();
    let mut columns = [[0_i128; 19]; 45];
    for (k, &row) in rows[26..].iter().enumerate() {
        let coefficients = basis.lift(row).unwrap();
        for (column, value) in columns.iter_mut().zip(coefficients) {
            column[k] = -value;
        }
        columns[26 + k][k] = 1;
    }

    let locate = |report: &[i128; 45]| {
        let syndrome: [i128; 19] =
            from_fn(|k| columns.iter().zip(report).map(|(c, x)| c[k] * x).sum());
        let k = syndrome.iter().position(|&x| x != 0)?;
        // Compare directions over Q before using divisibility. A second
        // match would be ambiguous for some integer multiple of this error.
        let mut matches = columns.iter().enumerate().filter(|(_, c)| {
            c[k] != 0 && (0..19).all(|j| c[j] * syndrome[k] == c[k] * syndrome[j])
        });
        let (slot, column) = matches.next().unwrap();
        assert!(matches.next().is_none());
        assert_eq!(syndrome[k] % column[k], 0);
        Some((slot, syndrome[k] / column[k]))
    };
    assert_eq!(locate(&honest), None);
    for slot in 0..45 {
        for change in [-7, 4] {
            let mut report = honest;
            report[slot] += change;
            assert_eq!(locate(&report), Some((slot, change)));
        }
    }
}

#[test]
fn perpendicular_centres_stall_at_rank_twenty() {
    let read = histories(12);
    let centres = [0, 9, 18];
    // A pause in rank growth of a fixed bank ends it for good.
    let ranks: Vec<usize> = [9, 10, 11]
        .map(|ticks| smith(28, &stack(&read, &centres, ticks)).unwrap().rank())
        .into();
    assert_eq!(ranks, [19, 20, 20]);

    // The sum reads the whole ten-dimensional diagonal. Each difference
    // repeats every five laps, so it reads only (x − 1)Φ₅ of its block.
    let sum: Vec<Row> = (0..11)
        .map(|t| from_fn(|j| centres.iter().map(|&i| read[i][t][j]).sum()))
        .collect();
    assert_eq!(smith(28, &sum).unwrap().rank(), 10);
    for other in [9, 18] {
        let difference: Vec<Row> = (0..6)
            .map(|t| from_fn(|j| read[0][t][j] - read[other][t][j]))
            .collect();
        assert_eq!(difference[5], difference[0]);
        assert_eq!(smith(28, &difference[..5]).unwrap().rank(), 5);
    }
}

#[test]
fn two_new_contacts_on_different_ends_repair_the_centres() {
    let ends = Cartan::affine_e8_ends(3).unwrap();
    let lap = ends.coxeter_element().unwrap();
    // Opposite alternating modes on two untouched ends.
    let mut hidden = [0_i128; 28];
    for i in [1, 4, 6, 8] {
        hidden[i] = if i == 1 { -1 } else { 1 };
        hidden[9 + i] = -hidden[i];
    }
    let read = histories(11);
    let pair = |i: usize| {
        read[i][0]
            .iter()
            .zip(hidden)
            .map(|(a, b)| a * b)
            .sum::<i128>()
    };
    assert_eq!(pair(1), -2);
    for i in [0, 9].into_iter().chain(18..27) {
        assert_eq!(pair(i), 0);
    }
    for (row, x) in lap.iter().zip(hidden) {
        let moved: i128 = row
            .iter()
            .zip(hidden)
            .map(|(&a, b)| i128::from(a) * b)
            .sum();
        assert_eq!(moved, -x);
    }

    // Upper triangle: zero denotes a plateau below full rank.
    let labels = [3, 5, 6, 7, 8];
    let first = [
        [0, 0, 0, 0, 0],
        [0, 8, 7, 6, 6],
        [0, 0, 7, 6, 6],
        [0, 0, 0, 7, 6],
        [0, 0, 0, 0, 7],
    ];
    for (i, a) in labels.into_iter().enumerate() {
        assert_eq!(ends.rows()[0][a], 0);
        for (j, b) in labels.into_iter().enumerate().skip(i) {
            let rows = stack(&read, &[0, 9, 18, a, 9 + b], 11);
            let mut previous = 0;
            for ticks in 1..=11 {
                let form = smith(28, &rows[..5 * ticks]).unwrap();
                if form.rank() == 26 {
                    assert_eq!(ticks, first[i][j]);
                    assert_eq!(form.image_index(), Some(1));
                    if [a, b] == [5, 7] {
                        assert_eq!(previous, 25);
                    }
                    break;
                }
                if form.rank() == previous {
                    assert_eq!(first[i][j], 0);
                    assert_eq!(previous, if b == 3 { 24 } else { 25 });
                    break;
                }
                assert!(ticks < 11, "no rank certificate for {a}, {b}");
                previous = form.rank();
            }
        }
    }
}

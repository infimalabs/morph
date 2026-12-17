use super::tree_read;
use morph::{experimental::bridge::smith, ring::Plastic};

// A read has six integer coordinates in the basis phi^i rho^j,
// 0 <= i < 2, 0 <= j < 3. The two number-field degrees are coprime.
type Read = [[i128; 3]; 2];

fn measure(edits: impl Iterator<Item = i128>, height: usize, golden_first: bool) -> Read {
    let merge = |depth: usize, [a, b]: Read, [c, d]: Read| {
        if (depth % 2 == 0) == golden_first {
            // Golden left = 2-phi, right = phi-1.
            [
                std::array::from_fn(|i| 2 * a[i] - b[i] - c[i] + d[i]),
                std::array::from_fn(|i| b[i] - a[i] + c[i]),
            ]
        } else {
            // Plastic left = rho^2-rho, right = 1+rho-rho^2.
            [[a, c], [b, d]].map(|[l, r]| {
                let l = Plastic(l).checked_mul(Plastic([0, -1, 1])).unwrap().0;
                let r = Plastic(r).checked_mul(Plastic([1, 1, -1])).unwrap().0;
                std::array::from_fn(|i| l[i] + r[i])
            })
        }
    };
    let mut leaves = edits.map(|v| [[v, 0, 0], [0; 3]]);
    let answer = tree_read(height, [1, 2], 0, &mut leaves, &merge);
    assert!(leaves.next().is_none());
    answer
}

#[test]
fn mixed_tree_integer_kernel_and_minimum_probes() {
    for (height, n, rank, expected_probes, expected_support) in [
        (4, 8, 7, &[5][..], &[2, 5][..]),
        (5, 13, 9, &[5, 8, 9, 11][..], &[2, 3, 4, 5, 7, 8, 9, 11][..]),
        (
            6,
            21,
            11,
            &[5, 8, 9, 11, 13, 14, 15, 18, 19, 20][..],
            &(0..21).collect::<Vec<_>>()[..],
        ),
    ] {
        let mut rows = vec![vec![0; n]; 12];
        let mut basis = Vec::new();
        let mut probes = Vec::new();
        for leaf in 0..n {
            let impulse = || (0..n).map(|i| i128::from(i == leaf));
            let column = [
                measure(impulse(), height, true),
                measure(impulse(), height, false),
            ]
            .into_iter()
            .flatten()
            .flatten();
            for (row, value) in rows.iter_mut().zip(column) {
                row[leaf] = value;
            }
            if let Some(first) = (0..leaf).find(|&j| rows.iter().all(|row| row[j] == row[leaf])) {
                basis.push(vec![(first, -1), (leaf, 1)]);
                probes.push(leaf);
            }
        }
        if height == 6 {
            basis.push(vec![
                (0, 1),
                (1, 1),
                (2, 2),
                (3, 1),
                (4, 1),
                (6, 1),
                (7, 1),
                (10, -1),
                (12, -1),
                (16, -1),
                (17, -2),
                (20, 1),
            ]);
            probes.push(20);
        }
        let support: Vec<_> = (0..n)
            .filter(|i| basis.iter().flatten().any(|(j, _)| i == j))
            .collect();
        assert_eq!(support, expected_support);
        assert_eq!(probes, expected_probes);
        assert_eq!(smith(n, &rows).unwrap().rank(), rank);
        assert_eq!(basis.len(), n - rank);
        for (k, relation) in basis.iter().enumerate() {
            for row in &rows {
                assert_eq!(relation.iter().map(|&(i, v)| v * row[i]).sum::<i128>(), 0);
            }
            for (j, p) in probes.iter().enumerate() {
                let c = relation.iter().find(|(i, _)| i == p).map_or(0, |&(_, c)| c);
                assert_eq!(c, i128::from(j == k));
            }
        }
        // Each integer kernel element's probe values are its basis coefficients.
        // This proves integral spanning, not merely rational independence.
        for probe in probes {
            rows.push((0..n).map(|i| i128::from(i == probe)).collect());
        }
        assert_eq!(smith(n, &rows).unwrap().rank(), n);
        println!("{n} leaves: rank {rank}; kernel basis {basis:?}");
    }
}

use super::certificates::{carried, grow, tree_cartan};
use super::cubic::certify_levels;
use super::polynomial::{Poly, divide, evaluate, multiply, unfolded};
use morph::experimental::cartan::Cartan;
use morph::experimental::star::Reading;

#[test]
fn affine_star_junction_and_singular_readings() {
    let star = morph::experimental::star::Star::new(1, 2, 5).unwrap();
    let affine = [-4, 1];
    let full = star.junction(None).unwrap();
    let reduced = star.junction(Some(&affine)).unwrap();
    assert_eq!(evaluate(&full.numerator, 4), 0);
    assert!(evaluate(&full.denominator, 4) > 0);
    assert_eq!(full.coordinates(&affine), reduced.coordinates(&affine));
    assert_eq!(reduced.norm(&affine).unwrap(), Some((0, 1)));
    // A single bare hub gives the load y/(y-1). At the roots 2,3 the
    // norm is 2 * (3/2); at 1,3 a different component has a pole.
    let load = Reading::simple_connector(&[0]).unwrap();
    assert_eq!(load.norm(&[6, -5, 1]).unwrap(), Some((3, 1)));
    assert_eq!(load.coordinates(&[3, -4, 1]).unwrap(), None);
    assert_eq!(load.norm(&[3, -4, 1]).unwrap(), None);
}

/// The pivot of `v` as an unreduced fraction of polynomials in y: the
/// diagonal, y at a hub and 1 at any other node, less the reciprocal of
/// each child's pivot.
fn pivot_fraction(adjacency: &[Vec<usize>], v: usize, parent: usize, hub: bool) -> Reading {
    let children: Vec<_> = adjacency[v]
        .iter()
        .filter(|&&w| w != parent)
        .map(|&w| (1, pivot_fraction(adjacency, w, v, !hub)))
        .collect();
    Reading::pivot(hub, &children, None).unwrap()
}

/// For the reduced monic z G(z) = U(y)/V(y), y=z², return (leaf count,
/// multiplicity) for each distinct child star. Small exact replay fixtures.
fn depth_two_branches(u: &[i128], v: &[i128]) -> Option<Vec<(i128, i128)>> {
    if u.len() != v.len() || u.last() != Some(&1) || v.last() != Some(&1) {
        return None;
    }
    let mut rebuilt = u.to_vec();
    let mut branches = Vec::new();
    if u.len() > 1 {
        // If every pole is a nonnegative integer, none exceeds their sum.
        let sum = -u[u.len() - 2];
        for e in 0..=sum {
            if evaluate(u, e) != 0 {
                continue;
            }
            let q = divide(u, &[-e, 1])?;
            let slope = evaluate(&q, e);
            let residue_numerator = -evaluate(v, e);
            if slope == 0 || residue_numerator % slope != 0 {
                return None;
            }
            let m = residue_numerator / slope;
            if m <= 0 {
                return None;
            }
            branches.push((e, m));
            for (c, q_i) in rebuilt.iter_mut().zip(q) {
                *c -= m * q_i;
            }
        }
    }
    (rebuilt == v).then_some(branches)
}

#[test]
fn depth_two_response_image_is_not_a_shape_test() {
    assert_eq!(depth_two_branches(&[1], &[1]), Some(vec![])); // isolated mark
    assert_eq!(depth_two_branches(&[0, 1], &[-3, 1]), Some(vec![(0, 3)]));
    let u = [0, -2, 1];
    let v = [2, -4, 1];
    assert_eq!(depth_two_branches(&u, &v), Some(vec![(0, 1), (2, 1)]));
    assert_eq!(depth_two_branches(&u, &[1, -3, 1]), None); // half residues
    assert_eq!(depth_two_branches(&u, &[-2, -3, 1]), None); // negative count
    assert_eq!(depth_two_branches(&[0, 0, 1], &[1, 0, 1]), None); // double pole
    assert_eq!(depth_two_branches(&[-2, 0, 1], &[1, 0, 1]), None); // noninteger poles
    assert_eq!(depth_two_branches(&[0, 1], &[1, 0, 1]), None); // polynomial part

    let mut five = vec![vec![]];
    grow(&mut five, 0);
    let child = grow(&mut five, 0);
    grow(&mut five, child);
    grow(&mut five, child);
    let mut seven = vec![vec![]];
    for _ in 0..2 {
        let a = grow(&mut seven, 0);
        let b = grow(&mut seven, a);
        grow(&mut seven, b);
    }
    assert_eq!((five.len(), seven.len()), (5, 7));
    for tree in [five, seven] {
        let f = pivot_fraction(&tree, 0, usize::MAX, true);
        // zG = y/f. Check polynomial equality, including all cancelled modes.
        assert_eq!(
            multiply(&multiply(&[0, 1], &f.denominator), &v),
            multiply(&f.numerator, &u)
        );
    }
}

#[test]
fn clock_structure_reads_the_whole_law() {
    let census = tree_cartan(&certify_levels(6, 5));
    for tree in [8, 9, 10]
        .map(|n| Cartan::e_series(n).unwrap())
        .into_iter()
        .chain([census])
    {
        let mut lift = unfolded(&tree.squared_law().unwrap());
        if tree.rank() % 2 == 1 {
            lift = multiply(&lift, &[1, 1]);
        }
        let clock = tree.coxeter_law().unwrap();
        assert!(lift.iter().copied().eq(clock.into_iter().map(i128::from)));
        assert_eq!(evaluate(&lift, 1), i128::from(tree.determinant().unwrap()));
    }
}

#[test]
fn clock_structure_has_limits() {
    let triangle = Cartan::new(vec![vec![2, -1, -1], vec![-1, 2, -1], vec![-1, -1, 2]]).unwrap();
    assert_eq!(triangle.coxeter_law().unwrap(), [1, -1, -1, 1]);
    assert!(triangle.squared_law().is_err());
    let weighted = Cartan::new(vec![vec![2, -1], vec![-2, 2]]).unwrap();
    assert_eq!(weighted.coxeter_law().unwrap(), [1, 0, 1]);
    assert!(weighted.squared_law().is_err());

    let e10 = Cartan::e_series(10).unwrap();
    let mut rows = vec![vec![0; 20]; 20];
    for offset in [0, 10] {
        for (i, row) in e10.rows().iter().enumerate() {
            rows[offset + i][offset..offset + 10].copy_from_slice(row);
        }
    }
    let double = Cartan::new(rows).unwrap();
    let lehmer: Poly = e10
        .coxeter_law()
        .unwrap()
        .into_iter()
        .map(i128::from)
        .collect();
    assert_eq!(evaluate(&lehmer, 1), -1);
    assert_eq!(double.determinant(), Some(1));
    assert!(
        multiply(&lehmer, &lehmer).into_iter().eq(double
            .coxeter_law()
            .unwrap()
            .into_iter()
            .map(i128::from))
    );
}

/// The slope of the center pivot at an eigenvalue of A² on the hubs is the
/// squared length of its mode when the center's weight is 1, so the center's
/// share of the unit mode is the reciprocal slope. On a nine-node tree the
/// pivot gives 1/4, 1/3 and 5/12 at 1, 2 and 5; modes normalized by their
/// own lengths agree, and the two modes at 0 never reach the center.
#[test]
fn the_center_pivots_slope_is_the_squared_length_of_the_mode() {
    // Two leaves at the center and one connector to three more hubs: two
    // bare, and one with a connector to a fourth bare hub.
    let mut tree = vec![vec![]];
    grow(&mut tree, 0);
    grow(&mut tree, 0);
    let connector = grow(&mut tree, 0);
    let middle = grow(&mut tree, connector);
    let bare = [grow(&mut tree, connector), grow(&mut tree, connector)];
    let below = grow(&mut tree, middle);
    let hubs = [0, middle, bare[0], bare[1], grow(&mut tree, below)];
    // f = y²(y − 1)(y − 2)(y − 5) / y²(y² − 5y + 5). A bare hub's pivot is
    // y, so the recursion divides by zero at 0, where the reduced f is −2.
    let Reading {
        numerator: n,
        denominator: d,
    } = pivot_fraction(&tree, 0, usize::MAX, true);
    assert_eq!(n, [0, 0, -10, 17, -8, 1]);
    assert_eq!(d, [0, 0, 5, -5, 1]);
    // All three are roots of the marked pivot, but only the top mode has
    // positive lower pivots. The other roots do not invalidate a full law.
    for lambda in [1, 2, 5] {
        assert_eq!(carried(&tree, &[-lambda, 1]), lambda == 5);
    }
    assert!(carried(&tree, &n));

    let slope: Poly = n.iter().zip(0..).skip(1).map(|(c, k)| c * k).collect();
    let modes: [(i128, [i128; 5]); 5] = [
        (5, [5, 4, 3, 3, 1]),
        (2, [-1, 1, 0, 0, 1]),
        (1, [1, 0, -1, -1, 1]),
        (0, [0, 0, -1, 1, 0]),
        (0, [0, -1, 1, 0, 1]),
    ];
    let mut shares = 0;
    for (lambda, u) in modes {
        let weight = |v: usize| u[hubs.iter().position(|&h| h == v).unwrap()];
        // One step sums u over a node's neighbors; two steps return λu, so
        // u is a mode of A² on the hubs.
        let across: Vec<i128> = tree
            .iter()
            .enumerate()
            .map(|(k, near)| {
                if hubs.contains(&k) {
                    0
                } else {
                    near.iter().copied().map(&weight).sum()
                }
            })
            .collect();
        for &v in &hubs {
            let back: i128 = tree[v].iter().map(|&k| across[k]).sum();
            assert_eq!(back, lambda * weight(v));
        }
        let length: i128 = u.iter().map(|x| x * x).sum();
        // The other color class carries λ times that squared length, so a
        // unit adjacency mode at ±√λ keeps half of itself on each class.
        assert_eq!(across.iter().map(|x| x * x).sum::<i128>(), lambda * length);
        if u[0] == 0 {
            assert_eq!((evaluate(&n, lambda), evaluate(&d, lambda)), (0, 0));
        } else {
            // u₀²/|u|² = 1/f′(λ) = D(λ)/N′(λ) at a zero of f where D ≠ 0.
            assert_eq!(evaluate(&n, lambda), 0);
            assert_ne!(evaluate(&d, lambda), 0);
            assert_eq!(
                u[0] * u[0] * evaluate(&slope, lambda),
                length * evaluate(&d, lambda)
            );
        }
        shares += 60 * u[0] * u[0] / length;
    }
    // 25/60 + 1/3 + 1/4: the center's shares over all modes sum to one.
    assert_eq!(shares, 60);
}

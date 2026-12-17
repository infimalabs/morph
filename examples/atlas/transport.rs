//! Exterior transport and the volumes of carried null cells.

use morph::experimental::frame::FrameStep::{PaddedGolden, Plastic};

use super::{
    Even, dot, volume_sq, volume_tape, zorn, zorn_norm,
    zorn_witness::{paired_probes, zorn_automorphism},
};
#[cfg(test)]
use super::{cross, zorn_witness::zorn_probes};

// At the unit area 02, omit its radial axis and, for planes, the
// complementary axis 31. Keep the latter last in the sphere tangent basis.
fn sampling_weights(columns: &[[i64; 6]; 6]) {
    use morph::experimental::cartan::determinant;

    let dot = |a: &[i64; 6], b: &[i64; 6]| a.iter().zip(b).map(|(x, y)| x * y).sum::<i64>();
    let radial = &columns[1];
    let r2 = dot(radial, radial);
    let axes = [0, 2, 3, 5, 4];
    let mut gram = vec![vec![0; 5]; 5];
    for (i, &axis) in axes.iter().enumerate() {
        let a = &columns[axis];
        for (j, &other) in axes.iter().enumerate() {
            let b = &columns[other];
            gram[i][j] = r2 * dot(a, b) - dot(a, radial) * dot(b, radial);
        }
    }
    // Gram is r^4 times the derivative Gram. Dividing the two determinants
    // by r^20 and r^16 respectively gives squared weights r^-12 and r^-8.
    assert_eq!(determinant(&gram), Some(r2.pow(4)));
    gram.pop();
    for row in &mut gram {
        row.pop();
    }
    assert_eq!(determinant(&gram), Some(r2.pow(4)));

    // The inverse is J Aᵀ J, where J swaps the triples. It takes the
    // normalized output to 02/r before renormalization, undoing the stretch.
    let swap = |i| (i + 3) % 6;
    let back: [i64; 6] =
        std::array::from_fn(|i| (0..6).map(|j| columns[swap(i)][swap(j)] * radial[j]).sum());
    assert_eq!(back, [0, 1, 0, 0, 0, 0]);
}

#[test]
fn saturated_area_reveals_phase_on_a_chosen_plastic_tick() {
    type Pair = [i64; 6];
    let read = |[a, b, c, x, y, z]: Pair| {
        let state = [0, a, b, c, x, y, z, 0];
        assert_eq!(zorn(&state, &state), [0; 8]);
        let area = cross([a, b, c], [x, y, z]).map(|v| 2 * v);
        (area, dot(&state, &state))
    };
    let turn = |[a, b, c, x, y, z]: Pair| [x, y, z, -a, -b, -c];
    let start = [1, 0, 0, 0, 0, 1];
    let launches = [start, turn(start)];
    assert_eq!(launches.map(read), [([0, -2, 0], 2); 2]);
    let copies = launches.map(|[a, b, c, x, y, z]| {
        let [a, b, c] = Plastic.vector([a, b, c]).unwrap();
        let [x, y, z] = Plastic.vector([x, y, z]).unwrap();
        read([a, b, c, x, y, z])
    });
    assert_eq!(copies, [([-2, 0, 0], 2); 2]);
    assert_eq!(
        launches.map(|p| read(Plastic.pair(p).unwrap())),
        [([-2, 0, 0], 2), ([-2, 0, -2], 3)]
    );

    // For normal e3 the first tick is blind, the second resolves the line.
    // Use the actual images of the two phase axes, not the Gram matrices.
    for (seed, blind_first) in [
        ([1, 0, 0, 0, 1, 0], true),
        (start, false),
        ([1, 2, 2, 2, 1, -2], false),
    ] {
        let mut axes = [seed, turn(seed)];
        for tick in 1..=2 {
            axes = axes.map(|p| Plastic.pair(p).unwrap());
            for (cos, sin) in [(1, 0), (0, 1), (3, 4), (-4, 3)] {
                let state = std::array::from_fn(|i| cos * axes[0][i] + sin * axes[1][i]);
                let (n, _) = read(state);
                let [first, second] = axes.map(|[a, b, c, x, y, z]| {
                    let project = |p, q, r| p * n[0] + q * n[1] + r * n[2];
                    [project(a, b, c), project(x, y, z)]
                });
                assert_eq!([first, second] == [[0; 2]; 2], blind_first && tick == 1);
                assert_eq!(first.map(|v| cos * v), second.map(|v| -sin * v));
            }
        }
    }
}

// Oriented plane coordinates 01,02,03 and their complements 23,31,12.
// Build the minors of the whole word independently of the dual update.
pub(super) fn exterior_frame() -> [i128; 3] {
    use std::array::from_fn;
    const PLANES: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (2, 3), (3, 1), (1, 2)];
    let mut columns: [[i64; 4]; 4] = from_fn(|j| from_fn(|i| i64::from(i == j)));
    let axes: [[i64; 6]; 6] = from_fn(|j| from_fn(|i| i64::from(i == j)));
    let mut transported = axes;
    let pair = |[a, b, c, x, y, z]: [i64; 6]| a * x + b * y + c * z;
    let word = [Plastic, PaddedGolden, Plastic, Plastic, PaddedGolden];
    for step in word {
        // Form the four-dimensional map without using the six-slot action.
        columns = columns.map(|[t, a, b, c]| match step {
            Plastic => [t, b, c, a + b],
            PaddedGolden => [t, b, a + b, -c],
        });
        transported = transported.map(|area| step.pair(area).unwrap());
        let areas = PLANES.map(|(i, j)| {
            PLANES.map(|(a, b)| columns[i][a] * columns[j][b] - columns[i][b] * columns[j][a])
        });
        sampling_weights(&areas);
        assert_eq!(transported, areas);
        // A simple blade and a primitive sum that is not a single plane.
        for input in [[1, 1, 0, 1, -1, 2], [1, 0, 0, 1, 0, 0]] {
            let moved = from_fn(|i| areas.iter().zip(input).map(|(col, x)| col[i] * x).sum());
            assert_eq!(pair(moved), pair(input));
        }
    }
    for step in word.into_iter().rev() {
        transported = transported.map(|area| step.undo_pair(area).unwrap());
    }
    assert_eq!(transported, axes);
    let plastic = |u| Plastic.vector(u).unwrap();
    let golden = |u| PaddedGolden.vector(u).unwrap();
    assert_eq!(plastic([0, 1, 0]), [1, 0, 1]); // unit edge, squared length two
    // H₂ has u = −e₂, f = e₂. Staying on the compact locus would
    // require the same image under the primal and dual actions.
    assert_ne!(plastic([0, 1, 0]), Plastic.reader([0, 1, 0]).unwrap());
    assert_ne!(plastic(golden([1, 0, 0])), golden(plastic([1, 0, 0])));

    // Signed Hodge imbalance, before cancelling any common scale.
    let imbalance = |area: [i64; 6]| (2 * pair(area), area.iter().map(|x| x * x).sum::<i64>());
    for first in [Plastic, PaddedGolden] {
        let marked = first.pair([1, 0, 0, 1, 0, 0]).unwrap();
        let plane = first.pair([1, 1, 0, 1, -1, 2]).unwrap();
        assert_eq!(imbalance(marked), (2, 3));
        for second in [Plastic, PaddedGolden] {
            let next = second.pair(marked).unwrap();
            assert_eq!(imbalance(next), (2, if first == Plastic { 4 } else { 7 }));
            assert_eq!(imbalance(second.pair(plane).unwrap()).0, 0);
        }
    }
    // Bare golden has determinant −1. Pair it with its inverse transpose,
    // not its negated inverse transpose from the exterior minors.
    let bare = |[a, b, c, x, y, z]: [i64; 6]| [b, a + b, c, y - x, x, z];
    let kept = [Plastic, PaddedGolden].map(|p| zorn_automorphism(|area| p.pair(area).unwrap()));
    assert_eq!(kept, [0, 0]);
    one_handed_clocks();
    for (first, second) in [(Plastic, PaddedGolden), (PaddedGolden, Plastic)] {
        paired_probes(|area| first.pair(area).unwrap());
        paired_probes(|area| second.pair(first.pair(area).unwrap()).unwrap());
    }
    // Exactly the twelve ordered products of two distinct faces or two
    // distinct complements, where a cross product changes sign.
    assert_eq!(zorn_automorphism(bare), 12);
    null_cell_volumes()
}

#[test]
fn split_boosts_transport_the_product_between_three_actions() {
    // Twice diag(2,1/2) and twice its inverse.
    let h = [4, 0, 0, 0, 0, 0, 0, 1];
    let back = [1, 0, 0, 0, 0, 0, 0, 4];
    let axis = |i| std::array::from_fn(|j| i64::from(i == j));
    let relative = |x: &Even| zorn(&h, &zorn(x, &back)); // four times LR⁻¹
    for i in 0..8 {
        let x = axis(i);
        let left = zorn(&h, &x);
        let right = zorn(&x, &h);
        let l = if i < 4 { 4 } else { 1 };
        let r = if i == 0 || (4..7).contains(&i) { 4 } else { 1 };
        assert_eq!(left, x.map(|n| l * n));
        assert_eq!(right, x.map(|n| r * n));
        assert_eq!(zorn(&left, &h), x.map(|n| l * r * n));
        assert_eq!(relative(&x), x.map(|n| l * (4 / r) * n));
        for j in 0..8 {
            let y = axis(j);
            let xy = zorn(&x, &y);
            assert_eq!(zorn(&left, &zorn(&y, &h)), zorn(&zorn(&h, &xy), &h));
        }
    }
    // U₁ U₂ = V₃. The relative action sends this product to V₃/4,
    // while the two transported factors multiply to 16 V₃.
    assert_eq!(relative(&zorn(&axis(1), &axis(2))), axis(6));
    assert_eq!(
        zorn(&relative(&axis(1)), &relative(&axis(2))),
        axis(6).map(|n| 256 * n)
    );
}

#[test]
fn the_volume_slot_selects_the_hand_of_the_exterior_transport() {
    // T(x,y,z) = (δx+y,y,z). Its cofactor action on (f,g,h) is
    // (f,δg−f,δh). Only the paired map needs denominators cleared.
    let basis = zorn_probes();
    for d in [2, -1] {
        let paired = |[a, x, y, z, f, g, h, b]: Even| {
            [
                d * a,
                d * (d * x + y),
                d * y,
                d * z,
                f,
                d * g - f,
                d * h,
                d * b,
            ]
        };
        let exterior = |[a, x, y, z, f, g, h, b]: Even, swap| {
            let (first, last) = if swap { (d * a, b) } else { (a, d * b) };
            [first, d * x + y, y, z, f, d * g - f, d * h, last]
        };
        for &x in &basis[..8] {
            for &y in &basis[..8] {
                let xy = zorn(&x, &y);
                assert_eq!(
                    zorn(&exterior(x, false), &paired(y)),
                    exterior(xy, false).map(|n| d * n)
                );
                assert_eq!(
                    zorn(&paired(x), &exterior(y, true)),
                    exterior(xy, true).map(|n| d * n)
                );
            }
        }
    }
}

#[test]
fn collapsed_transport_forgets_the_lift_but_not_the_kernel_test() {
    let axis = |i| -> Even { std::array::from_fn(|j| i64::from(i == j)) };
    for (m, n) in [(1, 1), (1, 0), (0, 0)] {
        // T(x,y,z) = (m(x+z),n(y+z),0); the first two rows cross to
        // mn(-1,-1,1), the only possibly surviving cofactor row.
        let exterior = |[a, x, y, z, f, g, h, b]: Even, swap| {
            let (first, last) = if swap { (0, b) } else { (a, 0) };
            [
                first,
                m * (x + z),
                n * (y + z),
                0,
                0,
                0,
                m * n * (h - f - g),
                last,
            ]
        };
        let lost = [0, -1, -1, 1, 0, 0, 0, 0];
        assert_eq!(exterior(lost, false), [0; 8]);
        assert_eq!(exterior(zorn(&lost, &axis(6)), false), axis(0));
        assert_eq!(exterior(zorn(&axis(6), &lost), true), axis(7));

        // Parametrize every compatible lower input by Tᵀ(p,q,r).
        for j in 0..8 {
            let [c, x, y, z, p, q, r, d] = axis(j);
            let input = [c, x, y, z, m * p, n * q, m * p + n * q, d];
            for h in [r, r + 1] {
                let lift = [c, m * (x + z), n * (y + z), 0, p, q, h, d];
                for i in 0..8 {
                    let u = axis(i);
                    assert_eq!(
                        zorn(&exterior(u, false), &lift),
                        exterior(zorn(&u, &input), false)
                    );
                    assert_eq!(
                        zorn(&lift, &exterior(u, true)),
                        exterior(zorn(&input, &u), true)
                    );
                }
            }
        }
    }
}

#[test]
fn exterior_memory_depends_on_the_permitted_continuations() {
    let axis = |i| -> Even { std::array::from_fn(|j| i64::from(i == j)) };
    // Each coordinate of X times a fixed right axis reads at most one
    // signed input coordinate. Recover the rows by applying it to the basis.
    let mut rows = [[0u8; 8]; 8];
    for (j, product) in rows.iter_mut().enumerate() {
        for i in 0..8 {
            for (row, entry) in product.iter_mut().zip(zorn(&axis(i), &axis(j))) {
                if entry != 0 {
                    assert_eq!(entry.abs(), 1);
                    assert_eq!(*row, 0);
                    *row = 1 << i;
                }
            }
        }
    }
    // T projects onto the first r axes. The rank-two case also retains V₃.
    for (rank, display, widths) in [
        (2, 0x47u8, [4, 8, 8, 8]),
        (1, 3, [2, 6, 8, 8]),
        (0, 1, [1, 4, 7, 8]),
    ] {
        let mut needed = display;
        let mut state = axis(7);
        for (h, width) in widths.into_iter().enumerate() {
            assert_eq!(needed.count_ones(), width);
            let visible = state
                .iter()
                .enumerate()
                .any(|(i, &v)| v != 0 && display & (1 << i) != 0);
            assert_eq!(visible, h + rank >= 3);
            if h == 3 {
                break;
            }
            state = zorn(&state, &axis(6 - h));
            let previous = needed;
            for (j, product) in rows.iter().enumerate() {
                for (slot, &source) in product.iter().enumerate() {
                    if previous & (1 << slot) != 0 {
                        needed |= source;
                    }
                    if !(4 + rank..7).contains(&j) && display & (1 << slot) != 0 {
                        assert_eq!(source & !display, 0);
                    }
                }
            }
        }
        assert_eq!(state, axis(0));
    }
    assert_eq!(zorn(&axis(7), &zorn(&axis(6), &axis(5))), [0; 8]);
}

/// Each signed swap is three shears. Each shear acts by three actual
/// multiplications, without ever switching hands or dividing.
fn one_handed_clocks() {
    let one = [1, 0, 0, 0, 0, 0, 0, 1];
    for left in [true, false] {
        let apply = |factor: &Even, z: &Even| {
            if left {
                zorn(factor, z)
            } else {
                zorn(z, factor)
            }
        };
        // S_ij(t) adds t times upper j to upper i, with the dual subtraction.
        let shear = |i: usize, j: usize, t: i64, z: Even| {
            let (mut x, mut y, mut undo) = (one, one, one);
            x[i] = t;
            y[j + 3] = 1;
            undo[i] = -t;
            undo[j + 3] = -1;
            assert_eq!([x, y, undo].each_ref().map(zorn_norm), [1; 3]);
            // Collapsing the word gives 1, not the action on z.
            assert_eq!(apply(&x, &apply(&y, &undo)), one);
            let result = apply(&x, &apply(&y, &apply(&undo, &z)));
            let mut expected = z;
            expected[i] += t * z[j];
            expected[j + 3] -= t * z[i + 3];
            assert_eq!(result, expected);
            result
        };
        shear_spans(|n, z| shear(1, 2, n, z));
        let swap = |i, j, z| shear(i, j, 1, shear(j, i, -1, shear(i, j, 1, z)));
        for i in 0..8 {
            let z: Even = std::array::from_fn(|j| i64::from(i == j));
            let common = swap(2, 3, swap(1, 2, z));
            let plastic = shear(3, 1, 1, common);
            let golden = shear(2, 1, 1, swap(2, 3, common));
            assert_eq!(plastic, volume_tape::step(true, z));
            assert_eq!(golden, volume_tape::step(false, z));
        }
    }
}

// Order the edges so the two growing coordinate lengths are exposed first.
// Completing either shear block contributes unit area, not a second length.
fn shear_spans(shear: impl Fn(i64, Even) -> Even) {
    let axes = [2, 4, 0, 7, 3, 6, 1, 5].map(|i| std::array::from_fn(|j| i64::from(i == j)));
    let dot = |x: Even, y: Even| x.into_iter().zip(y).map(|(a, b)| a * b).sum::<i64>();
    let mut edges = axes;
    for (n, square_free, factor) in [(1, 5, 1), (2, 2, 2), (3, 13, 1), (4, 5, 2)] {
        edges = edges.map(|x| shear(1, x));
        assert_eq!(edges, axes.map(|x| shear(n, x)));
        assert_eq!(edges.map(|x| shear(-n, x)), axes);
        let gram = edges.map(|x| edges.map(|y| dot(x, y)));
        let a = 1 + n * n;
        for (i, row) in gram.iter().enumerate() {
            for (j, &entry) in row.iter().enumerate() {
                let expected = match (i, j) {
                    (0, 0) | (1, 1) => a,
                    (0, 6) | (6, 0) => n,
                    (1, 7) | (7, 1) => -n,
                    _ => i64::from(i == j),
                };
                assert_eq!(entry, expected);
            }
        }
        // Both active blocks have roots σ² and σ⁻²; the rational length
        // square lies strictly between them. Clear the square from Δ.
        let trace = gram[0][0] + gram[6][6];
        let det = gram[0][0] * gram[6][6] - gram[0][6].pow(2);
        assert_eq!(det, 1);
        assert!(a * a - trace * a + det < 0);
        assert_eq!(
            trace * trace - 4 * det,
            n * n * factor * factor * square_free
        );
    }
}

// Carry the same four edges through a switch. Rebuilding them from the new
// marker could change their scale and would not measure the transported cell.
fn null_cell_volumes() -> [i128; 3] {
    use volume_tape::step;
    let unit = |j: usize| std::array::from_fn(|i| i64::from(i == j));
    let upper = unit(2);
    let mixed = [1, 1, 1, 0, 1, 0, 1, 1];
    for (z, left, right) in [
        (unit(0), [0, 1, 2, 3], [0, 4, 5, 6]),
        (mixed, [0, 1, 2, 3], [0, 4, 5, 6]),
        (upper, [7, 1, 3, 5], [0, 1, 3, 5]),
    ] {
        assert_eq!(zorn_norm(&z), 0);
        let mut cells = [
            left.map(|i| zorn(&z, &unit(i))),
            right.map(|i| zorn(&unit(i), &z)),
        ];
        let initial = cells.each_ref().map(volume_sq);
        assert!(initial.iter().all(|&v| v > 0));
        let scale = dot(&z, &z).pow(2);
        let mut marker = z;
        for plastic in [true, false, true] {
            marker = step(plastic, marker);
            let stretch = dot(&marker, &marker).pow(2);
            for (edges, before) in cells.iter_mut().zip(initial) {
                for edge in &mut *edges {
                    *edge = step(plastic, *edge);
                }
                assert_eq!(volume_sq(edges) * scale, before * stretch);
            }
        }
    }
    // p = diag(2, 1/2). Store 2A, 2B, 4C so all entries stay integral.
    let twice_p = [4, 0, 0, 0, 0, 0, 0, 1];
    let a = |x: Even| zorn(&twice_p, &x);
    let b = |x: Even| zorn(&x, &twice_p);
    let c = |x| b(a(x));
    let z = [1, 1, 0, 0, 0, 0, 0, 0];
    let w = [1, 0, 1, 0, 0, 0, 0, 0];
    let left = [0, 1, 2, 3].map(|i| zorn(&z, &unit(i)));
    let right = [0, 4, 5, 6].map(|i| zorn(&unit(i), &w));
    for (edges, marker, image, gain, divisor) in [(left, z, a(z), 4, 1), (right, w, b(w), 17, 8)] {
        assert_eq!(zorn_norm(&marker), 0);
        let before = volume_sq(&edges);
        let after = volume_sq(&edges.map(c));
        assert!(before > 0);
        assert_eq!(
            after * divisor * divisor,
            before * 4_i128.pow(8) * gain * gain
        );
        assert_eq!(
            dot(&image, &image) * divisor,
            4 * dot(&marker, &marker) * gain
        );
        assert_eq!(dot(&c(marker), &c(marker)), 16 * 17);
    }
    let length_sq = |x: Even| dot(&x, &x);
    let product = zorn(&z, &w);
    assert_eq!(c(product), zorn(&a(z), &b(w)));
    assert_eq!(4 * length_sq(product), 3 * length_sq(z) * length_sq(w));
    assert_eq!(
        17 * length_sq(c(product)),
        9 * length_sq(a(z)) * length_sq(b(w))
    );
    volume_tape::check()
}

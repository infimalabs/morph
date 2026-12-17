use super::cells::covers;
use crate::experimental::fill::{clip_half_plane, cylinder::repeated, cylinder_radii};
use std::vec::Vec;

/// Each dot's reach on the unrolled strip, trying every other dot and its
/// repeat a whole turn to either side against every corner.
fn reference(shares: &[[f64; 2]]) -> Vec<f64> {
    let strip: Vec<[f64; 2]> = (shares.iter())
        .map(|&[turn, height]| [2.0 * turn - 1.0, 2.0 * height - 1.0])
        .collect();
    let (mut cell, mut spare) = (Vec::new(), Vec::new());
    (strip.iter())
        .map(|&[x, y]| {
            cell.clear();
            cell.extend([
                [x - 1.0, -1.0],
                [x + 1.0, -1.0],
                [x + 1.0, 1.0],
                [x - 1.0, 1.0],
            ]);
            for &[other, level] in &strip {
                for turns in [-2.0, 0.0, 2.0] {
                    // Twice the vector to the other dot, and where the
                    // line midway crosses it.
                    let (dx, dy) = (other + turns - x, level - y);
                    if dx != 0.0 || dy != 0.0 {
                        clip_half_plane(&mut cell, &mut spare, None, |[u, v]| {
                            (u - x) * dx + (v - y) * dy - (dx * dx + dy * dy) / 2.0
                        });
                    }
                }
            }
            (cell.iter())
                .map(|&[u, v]| (u - x).hypot(v - y))
                .fold(0.0, f64::max)
        })
        .collect()
}

// The absolute allowance used by the cell checks in cells.rs, not an
// error bound. Scaling by a power of two does not undo rounding in the
// sheet coordinates or in the intersections of nearly parallel cuts.
const ALLOWANCE: f64 = 1e-12;

fn agree(read: &[f64], reference: &[f64], what: &str) {
    assert_eq!(read.len(), reference.len(), "{what}");
    for (dot, (read, reference)) in read.iter().zip(reference).enumerate() {
        assert!(
            (read - reference).abs() <= ALLOWANCE,
            "{what}: dot {dot}, {read} against {reference}"
        );
    }
}

#[test]
fn a_lone_dot_reaches_half_a_turn_round_to_the_farther_rim() {
    for height in [0.0, 0.25, 0.5, 1.0] {
        for turn in [0.0, 0.3, 1.0] {
            let reach = cylinder_radii(&[[turn, height]]).unwrap()[0];
            let rim = 1.0 + (2.0 * height - 1.0_f64).abs();
            assert!(
                (reach - rim.hypot(1.0)).abs() <= ALLOWANCE,
                "{turn} {height}"
            );
        }
    }
}

#[test]
fn reaches_match_every_dot_tried_against_every_corner() {
    // Dots on the seam from either side, beside it and on both rims.
    let edges = [
        [0.0, 0.0],
        [1.0, 1.0],
        [0.0, 0.5],
        [0.999, 0.4],
        [0.001, 0.6],
        [0.5, 0.0],
        [0.5, 1.0],
        [0.25, 0.75],
    ];
    agree(
        &cylinder_radii(&edges).unwrap(),
        &reference(&edges),
        "edges",
    );
    for count in [2, 3, 32, 257] {
        for (cover, mut shares) in covers(count).into_iter().enumerate() {
            let what = std::format!("{count} of cover {cover}");
            agree(
                &cylinder_radii(&shares).unwrap(),
                &reference(&shares),
                &what,
            );
            shares.extend(edges);
            agree(
                &cylinder_radii(&shares).unwrap(),
                &reference(&shares),
                &what,
            );
        }
    }
}

/// At the same count as the gathered layout below, all three ordinary
/// covers pass the seam check. Keep the quadratic reference near the cutoff.
#[test]
fn the_seam_pass_matches_every_corner() {
    for (cover, shares) in covers(1100).into_iter().enumerate() {
        let near = 32.0 / (shares.len() as f64).sqrt();
        let beside = repeated(&shares, near, 0.5).unwrap();
        assert!(beside.iter().all(|reach| 2.0 * reach <= near), "{cover}");
        assert_eq!(cylinder_radii(&shares).unwrap(), beside, "{cover}");
        agree(&beside, &reference(&shares), &std::format!("cover {cover}"));
    }
}

/// Above 1,024 dots only the dots beside the seam are repeated.
#[test]
fn dots_repeated_beside_the_seam_read_as_all_dots_repeated() {
    for (cover, shares) in covers(4096).into_iter().enumerate() {
        let read = cylinder_radii(&shares).unwrap();
        let near = 32.0 / 64.0;
        assert!(read.iter().all(|reach| 2.0 * reach <= near), "{cover}");
        agree(
            &read,
            &repeated(&shares, 2.0, 0.25).unwrap(),
            "all repeated",
        );
        // Turning every dot half way round moves the seam and no reach.
        let turned: Vec<_> = (shares.iter())
            .map(|&[turn, height]| [(turn + 0.5) % 1.0, height])
            .collect();
        agree(&read, &cylinder_radii(&turned).unwrap(), "half a turn");
    }
}

/// Dots gathered on one side leave cells that reach far past the dots
/// repeated beside the seam, so all are repeated.
#[test]
fn a_cell_that_reaches_past_the_repeated_dots_is_read_with_all() {
    let shares: Vec<_> = (covers(1100)[1].iter())
        .map(|&[turn, height]| [turn / 8.0, height])
        .collect();
    let near = 32.0 / 1100.0_f64.sqrt();
    let beside = repeated(&shares, near, 0.5).unwrap();
    assert!(beside.iter().any(|reach| 2.0 * reach > near));
    agree(
        &cylinder_radii(&shares).unwrap(),
        &reference(&shares),
        "gathered",
    );
}

#[test]
fn shares_off_the_cylinder_are_refused() {
    assert_eq!(cylinder_radii(&[]), Some(Vec::new()));
    for share in [[1.5, 0.5], [-0.1, 0.5], [0.5, 1.5], [0.5, f64::NAN]] {
        assert_eq!(cylinder_radii(&[[0.5, 0.5], share]), None, "{share:?}");
    }
}

/// At 2⁻⁴¹ of a share the middle cell is 2⁻⁴⁰ units wide, just thin
/// enough for joining its corners to erase its outline.
#[test]
fn thin_cells_keep_their_reach_even_without_an_outline() {
    let check = |dots: &[[f64; 2]]| {
        let read = cylinder_radii(dots).unwrap();
        assert!(read.iter().all(|&r| r > 0.0), "{dots:?}");
        agree(&read, &reference(dots), &std::format!("{dots:?}"));
    };
    // On the seam too, where the dot a step before it lies a step below 1.
    for turn in [0.5, 0.0] {
        for step in [0.5_f64.powi(50), 0.5_f64.powi(41), 0.5_f64.powi(40)] {
            let before = (turn - step).rem_euclid(1.0);
            // A dot between two round the cylinder, between two up it, and
            // ringed by all four: a strip from rim to rim, a band all the
            // way round, and a square.
            let row = [[turn, 0.5], [before, 0.5], [turn + step, 0.5]];
            let column = [[turn, 0.5], [turn, 0.5 - step], [turn, 0.5 + step]];
            let ring = [&row[..], &column[1..]].concat();
            check(&row);
            check(&column);
            check(&ring);
            // Several adjacent thin cells and a repeated dot.
            check(&[row[0], row[1], row[2], [turn + 2.0 * step, 0.5], row[0]]);
        }
    }
    for e in [0.5_f64.powi(42), 0.5_f64.powi(41)] {
        check(&[
            [0.3 - e, 0.4 - e],
            [0.3, 0.4],
            [0.3 + e, 0.4 + e],
            [0.8, 0.1],
        ]);
    }
    check(&[[0.3, 0.4], [0.3, 0.4], [0.7, 0.2]]);
    check(&[[0.0, 0.5], [1.0, 0.5], [0.5, 0.5]]);

    // At one float step the move onto the sheet puts all three together.
    let x = 0.5_f64;
    let dots = [[x, x], [x.next_down(), x], [x.next_up(), x]];
    agree(
        &cylinder_radii(&dots).unwrap(),
        &[2.0_f64.sqrt(); 3],
        "rounded together",
    );
}

/// A reach is read before corners are joined, which is for outlines. The
/// first dot's cell comes to its farthest point 0.375 round and 0.25 up
/// from the dot, where the line midway to the dot above meets the line
/// midway to the dot below and beside it. The last dot's line cuts that
/// point off just short of it. The two corners it leaves are 15/16 of
/// 2⁻⁴⁰ units apart up and 15/16 of that round, near enough to join, and
/// one is farther from the dot than the other by more than the allowance.
#[test]
fn a_reach_is_read_before_its_cells_corners_are_joined() {
    let apart = 15.0 * 0.5_f64.powi(44);
    // The last dot, so that its line runs 15 round for 16 up through
    // the corner `apart` short of the point.
    let last = (0.28125 - apart / 8.0) * 256.0 / 481.0;
    // Mirrored too: the corners are then met in the other order.
    for side in [1.0, -1.0] {
        // Places on the strip from the first dot, at its middle.
        let dots = [
            [0.0, 0.0],
            [0.0, 0.5],
            [0.125, -0.125],
            [-0.25, 0.0],
            [last, -last * 15.0 / 16.0],
        ]
        .map(|[x, y]| [(side * x + 1.0) / 2.0, (y + 1.0) / 2.0]);
        agree(
            &cylinder_radii(&dots).unwrap(),
            &reference(&dots),
            &std::format!("side {side}"),
        );
    }
}

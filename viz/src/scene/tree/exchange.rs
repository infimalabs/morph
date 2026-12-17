//! Replay the two-register stroke in docs/research/recursive/ring/transfer.md.
//! Both coordinates are numerators over the same positive plastic integer.

use super::{Plastic, Third, delays};

const ZERO: Plastic = Plastic([0, 0, 0]);
const ONE: Plastic = Plastic([1, 0, 0]);
type Pair = [Plastic; 2];

fn shrink(mut x: Plastic, ticks: usize) -> Plastic {
    for _ in 0..ticks {
        x = x.checked_div_rho().unwrap();
    }
    x
}

fn travel([x, y]: Pair, corner: Plastic, ticks: usize) -> Pair {
    let mut dx = x.checked_sub(corner).unwrap();
    for _ in 0..ticks {
        dx = dx.checked_mul_rho().unwrap();
    }
    let dy = shrink(y.checked_sub(corner).unwrap(), ticks);
    [
        corner.checked_add(dx).unwrap(),
        corner.checked_add(dy).unwrap(),
    ]
}

fn inside(x: Plastic, end: Plastic) -> bool {
    x.signum() >= 0 && x.checked_sub(end).unwrap().signum() < 0
}

fn send(pair: Pair, unit: Plastic, rule: char) -> Option<(Pair, usize)> {
    let (left, right) = delays(rule)?;
    if !pair.iter().all(|&x| inside(x, unit)) {
        return None;
    }
    let (corner, ticks) = if inside(pair[0], shrink(unit, left)) {
        (ZERO, left)
    } else {
        (unit, right)
    };
    Some((travel(pair, corner, ticks), ticks))
}

fn undo([x, y]: Pair, unit: Plastic, rule: char) -> Pair {
    let ([v, u], _) = send([y, x], unit, rule).unwrap();
    [u, v]
}

#[test]
fn receiver_owns_the_cut_but_does_not_name_the_rule() {
    for rule in ['S', 'L'] {
        let (left, right) = delays(rule).unwrap();
        let cut = shrink(ONE, left);
        assert_eq!(send([cut, ZERO], ONE, rule), Some(([ZERO, cut], right)));
        assert_eq!(undo([ZERO, cut], ONE, rule), [cut, ZERO]);
        assert_eq!(send([ONE, ZERO], ONE, rule), None);
        assert_eq!(send([ZERO, ONE], ONE, rule), None);
    }
    let three = Plastic([3, 0, 0]);
    let same = [ONE, ZERO];
    assert_ne!(undo(same, three, 'S'), undo(same, three, 'L'));
    let mut key = Third::START;
    let mut pair = same;
    let schedule = "SLSLLSS";
    for rule in schedule.chars() {
        let (next, delay) = send(pair, three, rule).unwrap();
        assert_eq!(key.split(rule), Some(delay));
        assert_eq!(next[0], key.0);
        pair = next;
    }
    for rule in schedule.chars().rev() {
        pair = undo(pair, three, rule);
    }
    assert_eq!(pair, same);
}

#[test]
fn disjoint_cells_cover_the_same_rectangle_one_tick_in() {
    // Opposite corners of half-open cells. Every branch is increasing in
    // each coordinate: move the upper limits with the SAME rule as the lows.
    let r = |d| shrink(ONE, d);
    let complement = |d| ONE.checked_sub(r(d)).unwrap();
    let paused = [[r(3), r(5)], [r(1), r(1)]];
    let left = [[r(4), r(4)], [r(2), ONE]];
    let right = [[r(2), ZERO], [complement(6), complement(4)]];
    for (cell, corner, remaining, finish) in [
        (left, ZERO, 1, [[r(2), r(6)], [ONE, r(2)]]),
        (right, ONE, 2, [[ZERO, r(2)], [r(2), complement(7)]]),
    ] {
        assert_eq!(cell.map(|p| travel(p, corner, 1)), paused);
        assert_eq!(
            paused.map(|[x, y]| travel([y, x], corner, 1)),
            cell.map(|[x, y]| [y, x])
        );
        assert_eq!(paused.map(|p| travel(p, corner, remaining)), finish);
        assert_eq!(send(cell[0], ONE, 'S'), Some((finish[0], remaining + 1)));
    }
    // Start instead with one connected cell across the cut. The two images
    // touch in y, but the left fragment ends at x=1 and the right starts at 0.
    let cut = r(2);
    let low = travel([r(4), ZERO], ZERO, 2);
    let high = travel([complement(6), ONE], ONE, 3);
    let left = [low, travel([cut, ONE], ZERO, 2)];
    let right = [travel([cut, ZERO], ONE, 3), high];
    assert_eq!(left, [[cut, ZERO], [ONE, cut]]);
    assert_eq!(right, [[ZERO, cut], [cut, ONE]]);
}

#[test]
fn even_the_conserved_product_can_hide_opposite_motions() {
    let r = |d| shrink(ONE, d);
    let paused = [r(2), r(3)];
    for (corner, next) in [(ZERO, [r(1), r(4)]), (ONE, [r(3), r(2)])] {
        assert_eq!(travel(paused, corner, 1), next);
        for [x, y] in [paused, next] {
            let dx = x.checked_sub(corner).unwrap();
            let dy = y.checked_sub(corner).unwrap();
            assert_eq!(dx.checked_mul(dy), Some(r(5)));
        }
    }
}

#[test]
fn one_third_returns_on_both_sides_only_with_the_matching_past() {
    // Common denominator 3(1−ρ⁻¹³). The cursor alone starts at 1/3.
    let third = ONE.checked_sub(shrink(ONE, 13)).unwrap();
    let three = Plastic([3, 0, 0]);
    let unit = third.checked_mul(three).unwrap();
    for (rule, steps, offset, excess) in [('S', 6, 10, 5), ('L', 9, 6, 128)] {
        let lap = |mut pair| {
            let mut elapsed = 0;
            let mut squares = 0;
            for _ in 0..steps {
                let (next, d) = send(pair, unit, rule).unwrap();
                pair = next;
                elapsed += d;
                squares += d * d;
            }
            assert_eq!(elapsed, 13);
            // Equal time per split vs equal time per tick, in units of (ln ρ)²/T.
            assert_eq!(steps * squares - elapsed * elapsed, excess);
            pair
        };
        assert_eq!(lap([third, ZERO]), [third, shrink(unit, offset)]);
        let closed = [third, shrink(three, offset)];
        assert_eq!(lap(closed), closed);
    }
}

#[test]
fn a_periodic_pair_inside_every_three_decision_box() {
    for rule in ['S', 'L'] {
        let (left, right) = delays(rule).unwrap();
        // Three future bits followed by a left step, then three past bits
        // in reverse. Include the box nearest (1,1), but never the endpoint.
        for bits in 0..64 {
            let word = [1, 2, 4, 0, 32, 16, 8].map(|mask| bits & mask != 0);
            let ticks = |bit| if bit { right } else { left };
            let total: usize = word.iter().copied().map(ticks).sum();
            let unit = ONE.checked_sub(shrink(ONE, total)).unwrap();
            let prepend = |x: Plastic, bit| {
                let end = if bit { ONE } else { ZERO };
                end.checked_add(shrink(x.checked_sub(end).unwrap(), ticks(bit)))
                    .unwrap()
            };
            let x = word.into_iter().rev().fold(ZERO, prepend);
            let y = word.into_iter().fold(ZERO, prepend);
            let mut pair = [x, y];
            for bit in word {
                let (next, delay) = send(pair, unit, rule).unwrap();
                assert_eq!(delay, ticks(bit));
                pair = next;
            }
            assert_eq!(pair, [x, y]);
        }
    }
}

// One physical edge, described from either end. A reversed edge has a
// negative displacement; no global zero or ambient coordinate order needed.
fn cut([a, b]: Pair, rule: char) -> Plastic {
    let (ticks, _) = delays(rule).unwrap();
    a.checked_add(shrink(b.checked_sub(a).unwrap(), ticks))
        .unwrap()
}

fn marks([a, b]: Pair) -> [Plastic; 6] {
    [
        a,
        cut([b, a], 'L'),
        cut([b, a], 'S'),
        cut([a, b], 'S'),
        cut([a, b], 'L'),
        b,
    ]
}

#[test]
fn either_end_and_either_first_cut_give_the_same_five_subedges() {
    fn check([a, f]: Pair, depth: usize) {
        let mut reverse = marks([f, a]);
        reverse.reverse();
        let forward = marks([a, f]);
        assert_eq!(forward, reverse);
        let [_, b, c, d, e, _] = forward;
        // Start at d (short), then split only the remaining local edges.
        assert_eq!(b, cut([d, a], 'S'));
        assert_eq!(c, cut([b, d], 'S'));
        assert_eq!(e, cut([f, d], 'S'));
        // Instead start at e (long).
        assert_eq!(c, cut([a, e], 'S'));
        assert_eq!(b, cut([a, c], 'S'));
        assert_eq!(d, cut([e, c], 'S'));
        let span = f.checked_sub(a).unwrap();
        for (&[u, v], ticks) in forward.array_windows().zip([5, 6, 7, 6, 5]) {
            assert_eq!(v.checked_sub(u), Some(shrink(span, ticks)));
            if depth > 1 {
                check([u, v], depth - 1);
            }
        }
    }
    for [a, b] in [[ZERO, ONE], [Plastic([-3, 1, 0]), Plastic([2, 0, 1])]] {
        check([a, b], 3);
        check([b, a], 3);
    }
}

#[test]
fn a_reflected_cut_needs_the_ownership_convention_too() {
    let boundaries = marks([ZERO, ONE]);
    let right = |x: Plastic| {
        boundaries[1..]
            .iter()
            .position(|&end| inside(x, end))
            .unwrap()
    };
    let narrower = |i: usize| {
        let width = |j: usize| boundaries[j + 1].checked_sub(boundaries[j]).unwrap();
        if width(i - 1).checked_sub(width(i)).unwrap().signum() < 0 {
            i - 1
        } else {
            i
        }
    };
    for &x in &boundaries[1..5] {
        let i = right(x);
        let j = right(ONE.checked_sub(x).unwrap());
        assert_eq!(4 - j, i - 1); // two local right owners disagree
        assert_eq!(4 - narrower(j), narrower(i));
    }
}

#[test]
fn a_twisted_triangle_returns_the_interval_after_two_laps_at_a_smaller_scale() {
    let reflect = |[a, b]: Pair| [ONE.checked_sub(b).unwrap(), ONE.checked_sub(a).unwrap()];
    let [a, b, c, d, e, f] = marks([ZERO, ONE]);
    let outer = [a, b];
    for seams in 0u32..8 {
        let lap = |mut edge| {
            for link in 0..3 {
                if seams & (1 << link) != 0 {
                    edge = reflect(edge);
                }
            }
            // One insertion into the central child at each completed lap.
            edge.map(|x| shrink(ONE, 3).checked_add(shrink(x, 7)).unwrap())
        };
        let compatible = (0u32..8).any(|arrows| {
            (0..3).all(|i| {
                let from = arrows >> i;
                let to = arrows >> ((i + 1) % 3);
                (from ^ to ^ (seams >> i)) & 1 == 0
            })
        });
        assert_eq!(compatible, seams.count_ones() % 2 == 0);
        let first = lap(outer);
        let [lo, l, _, _, r, hi] = marks([c, d]);
        assert_eq!(first, if compatible { [lo, l] } else { [r, hi] });
        let offset = |x: Plastic| x.checked_add(x).unwrap().checked_sub(ONE).unwrap();
        for edge in [outer, [e, f], [c, d], first] {
            assert_eq!(
                lap(lap(edge)).map(offset),
                edge.map(|x| shrink(offset(x), 14))
            );
        }
    }
}

#[test]
fn nine_leg_odds_predict_the_turn_but_unlabelled_width_cannot() {
    use morph::cubic::{CubicStep, Orientation};
    use morph::split::{margin, shares};

    let legs: [_; 10] = std::array::from_fn(|i| {
        let orientation = [Orientation::Forward, Orientation::Reciprocal][i % 2];
        CubicStep::new((i / 2) as f64 - 2., orientation)
            .unwrap()
            .scale()
    });
    let start = [-2., 4.];
    let step = |[a, b]: [f64; 2], leg| {
        let shift = shares(leg)[1] * (b - a);
        [a + shift, b - shift]
    };
    let gap = |[a, b]: [f64; 2]| b - a;
    for x in legs {
        for y in legs {
            for z in legs {
                let first = step(step(start, x), y);
                let end = step(first, z);
                let flipped = step(first, z.inverse());
                let gain = margin(x) * margin(y) * margin(z);
                assert!((gap(end) - gain * gap(start)).abs() < 1e-14);
                assert!((gap(end) + gap(flipped)).abs() < 1e-14);
                assert!((end[0] + end[1] - 2.).abs() < 1e-14);
                let twice = step(step(step(end, x), y), z);
                assert!((gap(twice) - gain * gain * gap(start)).abs() < 1e-14);
                if gain == 0. {
                    assert!(gap(end).abs() < 1e-14);
                } else {
                    assert!(gap(end) * gap(flipped) < 0.);
                    let switched = step(step(step(end, x), y), z.inverse());
                    assert!(gap(twice) > 0. && gap(switched) < 0.);
                }
            }
        }
    }
}
